use std::{io::Cursor, path::Path};

use dh_core::Result;
use dh_ir::{BBox, DhError};
use dh_part1::renderer::{PageRenderer, PdfiumRenderer};
use image::{DynamicImage, GrayImage, ImageBuffer, ImageFormat, Luma, RgbaImage};

pub const DEFAULT_OCR_DPI: u32 = 300;
const DARK_THRESHOLD: u8 = 160;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RulingLineOptions {
    pub span_ratio: f32,
    pub threshold: u8,
    pub dilation_px: u32,
}

impl Default for RulingLineOptions {
    fn default() -> Self {
        Self {
            span_ratio: 0.85,
            threshold: 220,
            dilation_px: 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageAcquisition {
    pub dpi: u32,
    pub deskew: bool,
    pub max_memory_bytes: u64,
}

impl Default for ImageAcquisition {
    fn default() -> Self {
        Self {
            dpi: DEFAULT_OCR_DPI,
            deskew: false,
            max_memory_bytes: 64 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageImage {
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub warnings: Vec<String>,
}

impl ImageAcquisition {
    pub fn page(&self, pdf: &Path, page: u32) -> Result<PageImage> {
        let renderer = PdfiumRenderer::load_bundled()?;
        self.page_with_renderer(&renderer, pdf, page)
    }

    pub fn region(&self, pdf: &Path, page: u32, rectangle: BBox, margin: f64) -> Result<PageImage> {
        let renderer = PdfiumRenderer::load_bundled()?;
        self.region_with_renderer(&renderer, pdf, page, rectangle, margin)
    }

    pub fn page_with_renderer<R: PageRenderer>(
        &self,
        renderer: &R,
        pdf: &Path,
        page: u32,
    ) -> Result<PageImage> {
        let info = renderer.page_info(pdf, page)?;
        let (width, height, dpi, reduced) =
            self.render_dimensions(info.width_points, info.height_points, self.dpi)?;
        let rendered = renderer.render_page(pdf, page, width, height)?;
        let source = rgba_to_gray(&rendered.pixels_rgba, rendered.width_px, rendered.height_px)?;
        let output = self.process_gray(source, false)?;
        self.encode(output, reduced, dpi)
    }

    /// Render and preprocess a page known by the caller to be image-only.
    pub fn page_with_renderer_image_only<R: PageRenderer>(
        &self,
        renderer: &R,
        pdf: &Path,
        page: u32,
    ) -> Result<PageImage> {
        let info = renderer.page_info(pdf, page)?;
        let (width, height, dpi, reduced) =
            self.render_dimensions(info.width_points, info.height_points, self.dpi)?;
        let rendered = renderer.render_page(pdf, page, width, height)?;
        let source = rgba_to_gray(&rendered.pixels_rgba, rendered.width_px, rendered.height_px)?;
        self.encode(self.process_gray(source, true)?, reduced, dpi)
    }

    pub fn region_with_renderer<R: PageRenderer>(
        &self,
        renderer: &R,
        pdf: &Path,
        page: u32,
        rectangle: BBox,
        margin: f64,
    ) -> Result<PageImage> {
        validate_box(rectangle, "OCR region")?;
        if !margin.is_finite() || margin < 0.0 {
            return Err(DhError::InvalidInput(
                "OCR margin must be finite and non-negative".into(),
            ));
        }
        let info = renderer.page_info(pdf, page)?;
        validate_box(info.page_box, "PDF page box")?;
        let clipped = BBox {
            x0: (rectangle.x0 - margin).max(info.page_box.x0),
            y0: (rectangle.y0 - margin).max(info.page_box.y0),
            x1: (rectangle.x1 + margin).min(info.page_box.x1),
            y1: (rectangle.y1 + margin).min(info.page_box.y1),
        };
        validate_box(clipped, "clipped OCR region")?;
        let (page_width, page_height, dpi, reduced) =
            self.render_dimensions(info.width_points, info.height_points, self.dpi)?;
        let rendered = renderer.render_page(pdf, page, page_width, page_height)?;
        let source = rgba_to_gray(&rendered.pixels_rgba, rendered.width_px, rendered.height_px)?;
        let x0 = scale_floor(
            clipped.x0 - info.page_box.x0,
            info.page_box.x1 - info.page_box.x0,
            rendered.width_px,
        );
        let x1 = scale_ceil(
            clipped.x1 - info.page_box.x0,
            info.page_box.x1 - info.page_box.x0,
            rendered.width_px,
        );
        let top = scale_floor(
            info.page_box.y1 - clipped.y1,
            info.page_box.y1 - info.page_box.y0,
            rendered.height_px,
        );
        let bottom = scale_ceil(
            info.page_box.y1 - clipped.y0,
            info.page_box.y1 - info.page_box.y0,
            rendered.height_px,
        );
        let cropped = crop_gray(&source, x0, top, x1, bottom)?;
        let output = self.process_gray(cropped, false)?;
        self.encode(output, reduced, dpi)
    }

    /// Apply deskew and Otsu only to a crop whose source is known to be image-only.
    pub fn preprocess_image_only(&self, image: GrayImage) -> Result<GrayImage> {
        self.process_gray(image, true)
    }

    fn render_dimensions(
        &self,
        width_points: f64,
        height_points: f64,
        dpi: u32,
    ) -> Result<(u32, u32, u32, bool)> {
        if dpi == 0
            || !width_points.is_finite()
            || !height_points.is_finite()
            || width_points <= 0.0
            || height_points <= 0.0
        {
            return Err(DhError::InvalidInput(
                "page dimensions and OCR DPI must be positive".into(),
            ));
        }
        let mut effective_dpi = dpi;
        let mut width = points_to_pixels(width_points, effective_dpi)?;
        let mut height = points_to_pixels(height_points, effective_dpi)?;
        let bytes = u64::from(width).saturating_mul(u64::from(height));
        let reduced = bytes > self.max_memory_bytes.max(1);
        if reduced {
            let scale = (self.max_memory_bytes as f64 / bytes as f64).sqrt();
            effective_dpi = ((effective_dpi as f64 * scale).floor() as u32).max(72);
            width = points_to_pixels(width_points, effective_dpi)?;
            height = points_to_pixels(height_points, effective_dpi)?;
        }
        Ok((width, height, effective_dpi, reduced))
    }

    fn process_gray(&self, mut image: GrayImage, image_only: bool) -> Result<GrayImage> {
        remove_ruling_lines(&mut image, self.dpi);
        let padded = add_white_margin(&image, 2)?;
        let mut output = if self.deskew && image_only {
            deskew(&padded)
        } else {
            padded
        };
        if image_only {
            otsu_binarize(&mut output);
        }
        Ok(output)
    }

    fn encode(&self, image: GrayImage, reduced: bool, dpi: u32) -> Result<PageImage> {
        let width = image.width();
        let height = image.height();
        let mut bytes = Cursor::new(Vec::new());
        DynamicImage::ImageLuma8(image)
            .write_to(&mut bytes, ImageFormat::Png)
            .map_err(|error| DhError::Write(format!("cannot encode OCR image: {error}")))?;
        Ok(PageImage {
            bytes: bytes.into_inner(),
            width,
            height,
            warnings: if reduced {
                vec![format!("ocr_dpi_reduced:{dpi}")]
            } else {
                Vec::new()
            },
        })
    }
}

fn points_to_pixels(points: f64, dpi: u32) -> Result<u32> {
    let pixels = (points * f64::from(dpi) / 72.0).ceil();
    if !pixels.is_finite() || pixels <= 0.0 || pixels > f64::from(u32::MAX) {
        return Err(DhError::InvalidInput(
            "rendered image dimensions are invalid".into(),
        ));
    }
    Ok(pixels as u32)
}

fn rgba_to_gray(bytes: &[u8], width: u32, height: u32) -> Result<GrayImage> {
    let rgba = RgbaImage::from_raw(width, height, bytes.to_vec())
        .ok_or_else(|| DhError::Parse("PDFium returned an invalid RGBA buffer".into()))?;
    Ok(DynamicImage::ImageRgba8(rgba).to_luma8())
}

fn crop_gray(source: &GrayImage, x0: u32, y0: u32, x1: u32, y1: u32) -> Result<GrayImage> {
    let x0 = x0.min(source.width().saturating_sub(1));
    let y0 = y0.min(source.height().saturating_sub(1));
    let x1 = x1.min(source.width());
    let y1 = y1.min(source.height());
    if x1 <= x0 || y1 <= y0 {
        return Err(DhError::InvalidInput(
            "OCR region is outside the rendered page".into(),
        ));
    }
    Ok(image::imageops::crop_imm(source, x0, y0, x1 - x0, y1 - y0).to_image())
}

fn scale_floor(value: f64, span: f64, pixels: u32) -> u32 {
    ((value.max(0.0) / span) * f64::from(pixels)).floor() as u32
}
fn scale_ceil(value: f64, span: f64, pixels: u32) -> u32 {
    ((value.max(0.0) / span) * f64::from(pixels)).ceil() as u32
}

fn validate_box(rectangle: BBox, label: &str) -> Result<()> {
    if ![rectangle.x0, rectangle.y0, rectangle.x1, rectangle.y1]
        .iter()
        .all(|value| value.is_finite())
        || rectangle.x1 <= rectangle.x0
        || rectangle.y1 <= rectangle.y0
    {
        return Err(DhError::InvalidInput(format!(
            "{label} must be finite with positive dimensions"
        )));
    }
    Ok(())
}

pub fn grayscale_from_rgba(bytes: &[u8], width: u32, height: u32) -> Result<GrayImage> {
    rgba_to_gray(bytes, width, height)
}

pub fn remove_ruling_lines(image: &mut GrayImage, dpi: u32) {
    let _ = dpi;
    remove_ruling_lines_with_options(image, RulingLineOptions::default());
}

pub fn remove_ruling_lines_with_options(image: &mut GrayImage, options: RulingLineOptions) {
    assert!((0.0..=1.0).contains(&options.span_ratio));
    let source = image.clone();
    let rows = ruling_rows(&source, options);
    let columns = ruling_columns(&source, options);
    let mut marked = std::collections::HashSet::new();
    for row in rows {
        let start = row.saturating_sub(options.dilation_px);
        let end = (row + options.dilation_px).min(source.height().saturating_sub(1));
        for y in start..=end {
            for x in 0..source.width() {
                if perpendicular_run(&source, x, y, true, options.threshold) < 8 {
                    marked.insert((x, y));
                }
            }
        }
    }
    for column in columns {
        let start = column.saturating_sub(options.dilation_px);
        let end = (column + options.dilation_px).min(source.width().saturating_sub(1));
        for x in start..=end {
            for y in 0..source.height() {
                if perpendicular_run(&source, x, y, false, options.threshold) < 8 {
                    marked.insert((x, y));
                }
            }
        }
    }
    for (x, y) in marked {
        image.put_pixel(x, y, Luma([255]));
    }
}

fn ruling_rows(image: &GrayImage, options: RulingLineOptions) -> Vec<u32> {
    (0..image.height())
        .filter(|&y| {
            longest_run(image, y, true, options.threshold) as f32
                >= image.width() as f32 * options.span_ratio
        })
        .collect()
}

fn ruling_columns(image: &GrayImage, options: RulingLineOptions) -> Vec<u32> {
    (0..image.width())
        .filter(|&x| {
            longest_run(image, x, false, options.threshold) as f32
                >= image.height() as f32 * options.span_ratio
        })
        .collect()
}

fn longest_run(image: &GrayImage, line: u32, horizontal: bool, threshold: u8) -> u32 {
    let length = if horizontal {
        image.width()
    } else {
        image.height()
    };
    let mut longest = 0;
    let mut current = 0;
    for index in 0..length {
        let pixel = if horizontal {
            image.get_pixel(index, line)
        } else {
            image.get_pixel(line, index)
        };
        if pixel[0] <= threshold {
            current += 1;
            longest = longest.max(current);
        } else {
            current = 0;
        }
    }
    longest
}

fn perpendicular_run(image: &GrayImage, x: u32, y: u32, horizontal: bool, threshold: u8) -> u32 {
    let (mut before, mut after) = (0, 0);
    if horizontal {
        for yy in (0..y).rev() {
            if image.get_pixel(x, yy)[0] > threshold {
                break;
            }
            before += 1;
        }
        for yy in y + 1..image.height() {
            if image.get_pixel(x, yy)[0] > threshold {
                break;
            }
            after += 1;
        }
    } else {
        for xx in (0..x).rev() {
            if image.get_pixel(xx, y)[0] > threshold {
                break;
            }
            before += 1;
        }
        for xx in x + 1..image.width() {
            if image.get_pixel(xx, y)[0] > threshold {
                break;
            }
            after += 1;
        }
    }
    before + 1 + after
}

pub fn add_white_margin(image: &GrayImage, margin: u32) -> Result<GrayImage> {
    let width = image
        .width()
        .checked_add(margin.saturating_mul(2))
        .ok_or_else(|| DhError::InvalidInput("image width overflow".into()))?;
    let height = image
        .height()
        .checked_add(margin.saturating_mul(2))
        .ok_or_else(|| DhError::InvalidInput("image height overflow".into()))?;
    let mut output = ImageBuffer::from_pixel(width, height, Luma([255]));
    image::imageops::overlay(&mut output, image, i64::from(margin), i64::from(margin));
    Ok(output)
}

pub fn otsu_binarize(image: &mut GrayImage) {
    let mut histogram = [0u64; 256];
    for pixel in image.pixels() {
        histogram[pixel[0] as usize] += 1;
    }
    let total = u64::from(image.width()) * u64::from(image.height());
    let sum: u64 = histogram
        .iter()
        .enumerate()
        .map(|(value, count)| value as u64 * count)
        .sum();
    let mut background = 0u64;
    let mut background_sum = 0u64;
    let mut best = 0u8;
    let mut best_variance = 0f64;
    for threshold in 0..256u16 {
        background += histogram[threshold as usize];
        if background == 0 {
            continue;
        }
        let foreground = total.saturating_sub(background);
        if foreground == 0 {
            break;
        }
        background_sum += u64::from(threshold) * histogram[threshold as usize];
        let mean_background = background_sum as f64 / background as f64;
        let mean_foreground = (sum.saturating_sub(background_sum)) as f64 / foreground as f64;
        let variance =
            background as f64 * foreground as f64 * (mean_background - mean_foreground).powi(2);
        if variance > best_variance {
            best_variance = variance;
            best = threshold as u8;
        }
    }
    for pixel in image.pixels_mut() {
        pixel[0] = if pixel[0] <= best { 0 } else { 255 };
    }
}

pub fn deskew(image: &GrayImage) -> GrayImage {
    let dark: Vec<(f64, f64)> = image
        .enumerate_pixels()
        .filter(|(_, _, pixel)| pixel[0] < DARK_THRESHOLD)
        .map(|(x, y, _)| (f64::from(x), f64::from(y)))
        .collect();
    if dark.len() < 2 {
        return image.clone();
    }
    let mean_x = dark.iter().map(|point| point.0).sum::<f64>() / dark.len() as f64;
    let mean_y = dark.iter().map(|point| point.1).sum::<f64>() / dark.len() as f64;
    let (mut xx, mut yy, mut xy) = (0.0, 0.0, 0.0);
    for (x, y) in dark {
        let (dx, dy) = (x - mean_x, y - mean_y);
        xx += dx * dx;
        yy += dy * dy;
        xy += dx * dy;
    }
    let angle = 0.5 * (2.0 * xy).atan2(xx - yy);
    if angle.abs() < 0.005 || angle.abs() > 0.35 {
        return image.clone();
    }
    let (sin, cos) = angle.sin_cos();
    let (cx, cy) = (
        f64::from(image.width().saturating_sub(1)) / 2.0,
        f64::from(image.height().saturating_sub(1)) / 2.0,
    );
    let mut output = ImageBuffer::from_pixel(image.width(), image.height(), Luma([255]));
    for y in 0..image.height() {
        for x in 0..image.width() {
            let (dx, dy) = (f64::from(x) - cx, f64::from(y) - cy);
            let source_x = (cos * dx + sin * dy + cx).round() as i64;
            let source_y = (-sin * dx + cos * dy + cy).round() as i64;
            if source_x >= 0
                && source_y >= 0
                && (source_x as u32) < image.width()
                && (source_y as u32) < image.height()
            {
                output.put_pixel(x, y, *image.get_pixel(source_x as u32, source_y as u32));
            }
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    fn blank(width: u32, height: u32) -> GrayImage {
        ImageBuffer::from_pixel(width, height, Luma([255]))
    }
    #[test]
    fn ruling_lines_at_edges_are_removed_but_isolated_glyph_is_preserved() {
        let mut image = blank(100, 60);
        for x in 0..100 {
            image.put_pixel(x, 5, Luma([0]));
            image.put_pixel(x, 6, Luma([0]));
            image.put_pixel(x, 7, Luma([0]));
        }
        for y in 20..35 {
            image.put_pixel(50, y, Luma([0]));
        }
        image.put_pixel(50, 36, Luma([0]));
        remove_ruling_lines(&mut image, 300);
        assert_eq!(image.get_pixel(20, 6)[0], 255);
        assert_eq!(image.get_pixel(50, 36)[0], 0);
    }

    #[test]
    fn glyph_crossing_a_ruling_line_is_preserved() {
        let mut image = blank(100, 60);
        for x in 0..100 {
            for y in 28..31 {
                image.put_pixel(x, y, Luma([0]));
            }
        }
        for y in 18..42 {
            image.put_pixel(50, y, Luma([0]));
        }
        remove_ruling_lines(&mut image, 300);
        assert_eq!(image.get_pixel(50, 29)[0], 0);
        assert_eq!(image.get_pixel(20, 29)[0], 255);
    }
    #[test]
    fn short_lines_inside_cells_are_not_removed() {
        let mut image = blank(100, 100);
        for y in 45..49 {
            for x in 10..90 {
                image.put_pixel(x, y, Luma([10]));
            }
        }
        remove_ruling_lines(&mut image, 300);
        assert_eq!(image.get_pixel(40, 47)[0], 10);
    }

    #[test]
    fn full_height_lines_are_removed() {
        let mut image = blank(50, 100);
        for y in 0..100 {
            image.put_pixel(25, y, Luma([0]));
        }
        remove_ruling_lines(&mut image, 300);
        assert_eq!(image.get_pixel(25, 50)[0], 255);
    }

    #[test]
    fn long_persian_like_connecting_stroke_without_a_rule_is_preserved() {
        let mut image = blank(100, 20);
        for x in 20..80 {
            image.put_pixel(x, 10, Luma([0]));
        }
        remove_ruling_lines(&mut image, 300);
        assert_eq!(image.get_pixel(50, 10)[0], 0);
    }

    #[test]
    fn thin_gray_full_span_rule_is_removed_at_documented_threshold() {
        let mut image = blank(100, 20);
        for x in 0..100 {
            image.put_pixel(x, 0, Luma([190]));
        }
        remove_ruling_lines(&mut image, 300);
        assert_eq!(image.get_pixel(50, 0)[0], 255);
        assert_eq!(image.get_pixel(50, 1)[0], 255);
    }
    #[test]
    fn white_margin_preserves_source_pixels() {
        let mut image = blank(3, 2);
        image.put_pixel(1, 1, Luma([0]));
        let padded = add_white_margin(&image, 2).unwrap();
        assert_eq!((padded.width(), padded.height()), (7, 6));
        assert_eq!(padded.get_pixel(3, 3)[0], 0);
        assert_eq!(padded.get_pixel(0, 0)[0], 255);
    }
    #[test]
    fn otsu_separates_bimodal_image() {
        let mut image = blank(4, 1);
        image.put_pixel(0, 0, Luma([20]));
        image.put_pixel(1, 0, Luma([20]));
        otsu_binarize(&mut image);
        assert_eq!(image.get_pixel(0, 0)[0], 0);
        assert_eq!(image.get_pixel(3, 0)[0], 255);
    }
    #[test]
    fn rgba_grayscale_validates_buffer_length() {
        assert!(grayscale_from_rgba(&[0, 0, 0], 1, 1).is_err());
    }

    #[test]
    fn deskew_rotates_a_skewed_text_stroke_without_promoting_noise() {
        let mut image = blank(80, 50);
        for x in 10..70 {
            let y = 20 + (x - 10) / 5;
            image.put_pixel(x, y, Luma([0]));
            if x % 7 == 0 {
                image.put_pixel(x, 45, Luma([220]));
            }
        }
        let corrected = deskew(&image);
        let source_dark = image.pixels().filter(|p| p[0] < DARK_THRESHOLD).count();
        let corrected_dark = corrected.pixels().filter(|p| p[0] < DARK_THRESHOLD).count();
        assert!(corrected_dark > source_dark / 2);
        assert!(corrected.pixels().any(|p| p[0] == 0));
    }
}
