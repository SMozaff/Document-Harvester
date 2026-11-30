use dh_part1::renderer::{PageRenderer, PdfiumRenderer};
use image::{ImageBuffer, Rgba};
use std::{env, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let pdf = PathBuf::from(
        args.next()
            .ok_or("usage: render-fixtures <pdf> <pdfium-library> <output-png>")?,
    );
    let library = PathBuf::from(args.next().ok_or("missing PDFium library")?);
    let output = PathBuf::from(args.next().ok_or("missing output PNG")?);
    let renderer = PdfiumRenderer::with_library(&library)?;
    let info = renderer.page_info(&pdf, 1)?;
    let width = (info.width_points * 300.0 / 72.0).round() as u32;
    let height = (info.height_points * 300.0 / 72.0).round() as u32;
    let rendered = renderer.render_page(&pdf, 1, width, height)?;
    let image: ImageBuffer<Rgba<u8>, Vec<u8>> =
        ImageBuffer::from_raw(rendered.width_px, rendered.height_px, rendered.pixels_rgba)
            .ok_or("PDFium returned an invalid RGBA buffer")?;
    image.save(output)?;
    println!(
        "rendered page 1 at {}x{} pixels",
        rendered.width_px, rendered.height_px
    );
    Ok(())
}
