//! Digital text extraction through the already-adopted bundled PDFium.
//!
//! PDFium character order is recorded as visual/document-defined order; it is
//! never relabelled as logical reading order. Font fields PDFium does not
//! expose are listed in `missing_font_metadata` / `unavailable_fields` rather
//! than invented. Rendered pixels are never used for extraction.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use dh_ir::{
    BBox, DhError, FontIdentity, OrderEvidenceSource, PageTextExtraction, PositionedTextRun,
    Result, RulingLine, RulingSet, TextOrder, TextRunOrder,
};
use pdfium_render::prelude::*;

use crate::renderer::{
    bind_pdfium, bundled_library_path, effective_page_box, pdf_error, PageRenderer, PdfiumRenderer,
};

/// PDFium adapter for positioned digital text.
#[derive(Clone)]
pub struct PdfiumTextExtractor {
    pdfium: Arc<Pdfium>,
    library_path: PathBuf,
}

impl PdfiumTextExtractor {
    pub fn load_bundled() -> Result<Self> {
        let path = bundled_library_path()?;
        Self::with_library(&path)
    }

    pub fn with_library(library_path: &Path) -> Result<Self> {
        Ok(Self {
            pdfium: bind_pdfium(library_path)?,
            library_path: library_path.to_owned(),
        })
    }
}

impl dh_ir::PageTextExtractor for PdfiumTextExtractor {
    fn page_count(&self, pdf_path: &Path) -> Result<u32> {
        let document = self
            .pdfium
            .load_pdf_from_file(pdf_path, None)
            .map_err(pdf_error)?;
        u32::try_from(document.pages().len())
            .map_err(|_| DhError::Parse("PDF has too many pages".to_owned()))
    }

    fn extract_page(&self, pdf_path: &Path, page_number: u32) -> Result<PageTextExtraction> {
        if page_number == 0 {
            return Err(DhError::InvalidInput("page numbers start at 1".to_owned()));
        }
        let document = self
            .pdfium
            .load_pdf_from_file(pdf_path, None)
            .map_err(pdf_error)?;
        let index = i32::try_from(page_number - 1)
            .map_err(|_| DhError::InvalidInput("page number is too large".to_owned()))?;
        let page = document.pages().get(index).map_err(pdf_error)?;
        let page_box = effective_page_box(&page)?;
        let rotation_degrees = page.rotation().map_err(pdf_error)?.as_degrees() as u16;
        let text_page = page.text().map_err(pdf_error)?;

        if text_page.is_empty() {
            return Ok(PageTextExtraction {
                page: page_number,
                page_box,
                rotation_degrees,
                runs: Vec::new(),
                rulings: extract_rulings(&page),
                diagnostics: Vec::new(),
                unsupported_reason: Some(
                    "no digital text on page; image-only and blank pages are unsupported"
                        .to_owned(),
                ),
            });
        }

        let mut observed = Vec::new();
        let mut generated_character_count = 0usize;
        for character in text_page.chars().iter() {
            let bounds = character.tight_bounds().map_err(pdf_error)?;
            let bbox = BBox {
                x0: f64::from(bounds.left().value),
                y0: f64::from(bounds.bottom().value),
                x1: f64::from(bounds.right().value),
                y1: f64::from(bounds.top().value),
            };
            if (bbox.x1 - bbox.x0).abs() <= f64::EPSILON
                && (bbox.y1 - bbox.y0).abs() <= f64::EPSILON
            {
                generated_character_count += 1;
                continue;
            }
            let font_name = character.font_name();
            let font_size_points = f64::from(character.unscaled_font_size().value);
            let weight = character
                .font_weight()
                .map(|weight| format!("{weight:?}"))
                .unwrap_or_default();
            let italic = character.font_is_italic();
            let bold = character.font_is_bold_reenforced()
                || matches!(
                    character.font_weight(),
                    Some(PdfFontWeight::Weight700Bold)
                        | Some(PdfFontWeight::Weight800)
                        | Some(PdfFontWeight::Weight900)
                );
            let angle_degrees = character.angle_degrees().unwrap_or(0.0);
            // pdfium-render's helper returns true when there is NO mapping
            // error (its implementation inverts the raw FPDF flag).
            let has_unicode_error = !character.has_unicode_map_error().unwrap_or(false);
            let text = character
                .unicode_string()
                .unwrap_or_else(|| "\u{FFFD}".to_owned());
            observed.push(ObservedChar {
                index: u32::try_from(character.index()).unwrap_or(u32::MAX),
                text,
                bbox,
                font_name,
                font_size_points,
                weight,
                italic,
                bold,
                angle_degrees,
                has_unicode_error,
            });
        }

        let mut runs = Vec::new();
        let mut current: Option<ObservedChar> = None;
        let mut group: Vec<ObservedChar> = Vec::new();
        for character in observed {
            let is_whitespace = character.text.chars().all(char::is_whitespace);
            let can_join = current
                .as_ref()
                .is_some_and(|first| same_run(first, &character));
            if can_join {
                group.push(character);
                if is_whitespace {
                    if let Some(first) = current.take() {
                        group.insert(0, first);
                        runs.push(make_run(page_number, &group));
                        group.clear();
                    }
                }
                continue;
            }

            if let Some(first) = current.take() {
                group.insert(0, first);
                runs.push(make_run(page_number, &group));
                group.clear();
            }
            if is_whitespace {
                runs.push(make_run(page_number, std::slice::from_ref(&character)));
            } else {
                current = Some(character);
            }
        }
        if let Some(first) = current {
            group.insert(0, first);
            runs.push(make_run(page_number, &group));
        }

        let mut diagnostics = if generated_character_count == 0 {
            Vec::new()
        } else {
            vec![format!(
                "{generated_character_count} generated line-break/space characters ignored"
            )]
        };
        let (runs, hidden_diagnostics) =
            verify_hidden_runs(pdf_path, page_number, page_box, runs, &self.library_path);
        diagnostics.extend(hidden_diagnostics);
        Ok(PageTextExtraction {
            page: page_number,
            page_box,
            rotation_degrees,
            runs,
            rulings: extract_rulings(&page),
            diagnostics,
            unsupported_reason: None,
        })
    }
}

fn extract_rulings(page: &PdfPage<'_>) -> RulingSet {
    let mut rulings = RulingSet::default();
    for object in page.objects().iter() {
        let Some(path) = object.as_path_object() else {
            continue;
        };
        if !path.is_stroked().unwrap_or(false) {
            continue;
        }
        let stroke_width = f64::from(object.stroke_width().unwrap_or(PdfPoints::ZERO).value);
        let mut current = None;
        for segment in path.segments().iter() {
            let point = segment.point();
            match segment.segment_type() {
                PdfPathSegmentType::MoveTo => current = Some(point),
                PdfPathSegmentType::LineTo => {
                    if let Some(start) = current {
                        let start = (f64::from(start.0.value), f64::from(start.1.value));
                        let end = (f64::from(point.0.value), f64::from(point.1.value));
                        let dx = (end.0 - start.0).abs();
                        let dy = (end.1 - start.1).abs();
                        if dy <= 0.25 && dx > 0.25 {
                            rulings.horizontal.push(RulingLine {
                                start,
                                end,
                                stroke_width,
                            });
                        } else if dx <= 0.25 && dy > 0.25 {
                            rulings.vertical.push(RulingLine {
                                start,
                                end,
                                stroke_width,
                            });
                        }
                    }
                    current = Some(point);
                }
                _ => {}
            }
        }
    }
    rulings
}

#[derive(Clone)]
struct ObservedChar {
    index: u32,
    text: String,
    bbox: BBox,
    font_name: String,
    font_size_points: f64,
    weight: String,
    italic: bool,
    bold: bool,
    angle_degrees: f32,
    has_unicode_error: bool,
}

fn verify_hidden_runs(
    pdf_path: &Path,
    page_number: u32,
    page_box: BBox,
    runs: Vec<PositionedTextRun>,
    library_path: &Path,
) -> (Vec<PositionedTextRun>, Vec<String>) {
    let candidates: Vec<usize> = (0..runs.len())
        .filter(|&index| {
            runs.iter().enumerate().any(|(other, run)| {
                index != other && crate::hidden::candidate_overlap(&runs[index], run)
            })
        })
        .collect();
    if candidates.is_empty() {
        return (runs, Vec::new());
    }

    let renderer = match PdfiumRenderer::with_library(library_path) {
        Ok(renderer) => renderer,
        Err(error) => {
            let diagnostics = candidates
                .iter()
                .map(|&index| {
                    format!(
                        "hidden_text_unverified: {} (page {page_number}, box {:?}; render failed: {error})",
                        runs[index].text, runs[index].bbox
                    )
                })
                .collect();
            return (runs, diagnostics);
        }
    };
    let width = ((page_box.x1 - page_box.x0) * 300.0 / 72.0).ceil() as u32;
    let height = ((page_box.y1 - page_box.y0) * 300.0 / 72.0).ceil() as u32;
    let rendered = match renderer.render_page(pdf_path, page_number, width, height) {
        Ok(rendered) => rendered,
        Err(error) => {
            let diagnostics = candidates
                .iter()
                .map(|&index| {
                    format!(
                        "hidden_text_unverified: {} (page {page_number}, box {:?}; render failed: {error})",
                        runs[index].text, runs[index].bbox
                    )
                })
                .collect();
            return (runs, diagnostics);
        }
    };

    let mut hidden = std::collections::HashSet::new();
    let mut split_replacements: std::collections::HashMap<usize, Vec<PositionedTextRun>> =
        std::collections::HashMap::new();
    let mut diagnostics = Vec::new();
    for index in candidates {
        let result = crate::hidden::probe_candidate(&runs[index], &runs, &rendered, page_box);
        for ratio in &result.ratios {
            diagnostics.push(format!(
                "ink_ratio: text={} char={} ratio={}",
                runs[index].text,
                ratio.character_index,
                ratio
                    .ratio
                    .map_or_else(|| "unmeasured".to_owned(), |value| format!("{value:.6}"))
            ));
        }
        if result.hidden {
            hidden.insert(index);
            diagnostics.push(format!(
                "hidden text ignored: {} (page {page_number}, box {:?})",
                runs[index].text, runs[index].bbox
            ));
            continue;
        }
        if result.ratios.iter().all(|ratio| ratio.ratio.is_none()) {
            diagnostics.push(format!(
                "hidden_text_unverified: {} (page {page_number}, box {:?}; no exclusive pixels)",
                runs[index].text, runs[index].bbox
            ));
            continue;
        }

        let chars: Vec<char> = runs[index].text.chars().collect();
        if chars.is_empty() || result.ratios.len() != chars.len() {
            continue;
        }
        let hidden_char: Vec<bool> = result
            .ratios
            .iter()
            .map(|ratio| {
                ratio
                    .ratio
                    .is_none_or(|value| value < crate::hidden::INK_FRACTION)
            })
            .collect();
        if !hidden_char.iter().any(|hidden| *hidden) || hidden_char.iter().all(|hidden| *hidden) {
            continue;
        }

        let char_width = (runs[index].bbox.x1 - runs[index].bbox.x0) / chars.len() as f64;
        let mut kept_segments: Vec<(usize, usize)> = Vec::new();
        let mut removed_segments: Vec<(usize, usize)> = Vec::new();
        let mut start = 0usize;
        while start < chars.len() {
            let is_hidden = hidden_char[start];
            let mut end = start + 1;
            while end < chars.len() && hidden_char[end] == is_hidden {
                end += 1;
            }
            if is_hidden {
                removed_segments.push((start, end));
            } else {
                kept_segments.push((start, end));
            }
            start = end;
        }

        for (start, end) in removed_segments {
            let text: String = chars[start..end].iter().collect();
            let bbox = BBox {
                x0: runs[index].bbox.x0 + char_width * start as f64,
                x1: if end == chars.len() {
                    runs[index].bbox.x1
                } else {
                    runs[index].bbox.x0 + char_width * end as f64
                },
                y0: runs[index].bbox.y0,
                y1: runs[index].bbox.y1,
            };
            let report_text = {
                let trimmed = text
                    .trim_start_matches(|c: char| c.is_control() || c.is_whitespace())
                    .trim_end_matches(|c: char| c.is_control() || c.is_whitespace());
                if trimmed.is_empty() {
                    text.clone()
                } else {
                    trimmed.to_owned()
                }
            };
            diagnostics.push(format!(
                "hidden text ignored: {} (page {page_number}, box {:?})",
                report_text, bbox
            ));
        }

        let replacement: Vec<PositionedTextRun> = kept_segments
            .into_iter()
            .enumerate()
            .filter_map(|(segment_index, (start, end))| {
                let text: String = chars[start..end].iter().collect();
                if text.is_empty() {
                    return None;
                }
                let mut run = runs[index].clone();
                run.text = text;
                run.bbox = BBox {
                    x0: runs[index].bbox.x0 + char_width * start as f64,
                    x1: if end == chars.len() {
                        runs[index].bbox.x1
                    } else {
                        runs[index].bbox.x0 + char_width * end as f64
                    },
                    y0: runs[index].bbox.y0,
                    y1: runs[index].bbox.y1,
                };
                if segment_index > 0 {
                    run.run_id = format!("{}-s{segment_index}", runs[index].run_id);
                }
                Some(run)
            })
            .collect();
        if replacement.is_empty() {
            hidden.insert(index);
        } else {
            split_replacements.insert(index, replacement);
        }
    }
    let mut output = Vec::with_capacity(runs.len());
    for (index, run) in runs.into_iter().enumerate() {
        if hidden.contains(&index) {
            continue;
        }
        if let Some(parts) = split_replacements.remove(&index) {
            output.extend(parts);
        } else {
            output.push(run);
        }
    }
    (output, diagnostics)
}

fn same_run(first: &ObservedChar, next: &ObservedChar) -> bool {
    let font_size = first.font_size_points.abs().max(f64::MIN_POSITIVE);
    let baseline_difference = (first.bbox.y0 - next.bbox.y0).abs();
    let gap = next.bbox.x0 - first.bbox.x1;
    let is_whitespace = first.text.chars().all(char::is_whitespace);

    !first.has_unicode_error
        && !next.has_unicode_error
        && first.font_name == next.font_name
        && (first.font_size_points - next.font_size_points).abs() <= 0.25
        && first.italic == next.italic
        && first.bold == next.bold
        && (first.angle_degrees - next.angle_degrees).abs() <= 1.0
        && baseline_difference <= font_size.max(2.0)
        && gap <= font_size * 0.5
        && next.index == first.index + 1
        && !is_whitespace
}

fn make_run(page: u32, group: &[ObservedChar]) -> PositionedTextRun {
    let first = group.first().expect("a run has at least one character");
    let mut bbox = first.bbox;
    let mut text = String::new();
    let mut has_unicode_error = false;
    for character in group {
        bbox = BBox {
            x0: bbox.x0.min(character.bbox.x0),
            y0: bbox.y0.min(character.bbox.y0),
            x1: bbox.x1.max(character.bbox.x1),
            y1: bbox.y1.max(character.bbox.y1),
        };
        text.push_str(&character.text);
        has_unicode_error |= character.has_unicode_error;
    }
    let run_id = format!("p{p}-r{index:04}", p = page, index = first.index);
    let mut missing_font_metadata = vec![
        "font-subtype".to_owned(),
        "embedded-flag".to_owned(),
        "program-fingerprint".to_owned(),
        "encoding".to_owned(),
        "cmap-id".to_owned(),
        "tounicode-presence".to_owned(),
        "tounicode-fingerprint".to_owned(),
        "cid-system-info".to_owned(),
        "resource-scope-id".to_owned(),
    ];
    if first.weight.is_empty() {
        missing_font_metadata.push("font-weight".to_owned());
    }
    if has_unicode_error {
        missing_font_metadata.push("unicode-mapping".to_owned());
    }
    let unavailable_fields = missing_font_metadata.clone();
    let font = FontIdentity {
        name_normalized: first.font_name.trim().to_owned(),
        subtype: String::new(),
        embedded: false,
        program_fingerprint: None,
        encoding: None,
        cmap_id: None,
        encoding_cmap_fingerprint: None,
        has_tounicode: false,
        tounicode_fingerprint: None,
        cid_system_info_registry: None,
        cid_system_info_ordering: None,
        cid_system_info_supplement: None,
        resource_scope_id: None,
        unavailable_fields,
    };

    PositionedTextRun {
        run_id: run_id.clone(),
        text,
        bbox,
        font_name: first.font_name.clone(),
        font_size_points: first.font_size_points,
        font_weight: if first.weight.is_empty() {
            None
        } else {
            Some(first.weight.clone())
        },
        italic: first.italic,
        bold: first.bold,
        angle_degrees: first.angle_degrees,
        font,
        order: TextRunOrder {
            run_id,
            order: TextOrder::Visual,
            source: OrderEvidenceSource::ExtractorRunMetadata,
            sequence_index: Some(u64::from(first.index)),
            writing_mode: None,
            rtl_draw_logical: None,
            rotation_degrees: Some(first.angle_degrees),
        },
        missing_font_metadata,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendored_library_is_resolved_from_the_repository() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../vendor/pdfium")
            .join(if cfg!(windows) {
                "win-x64"
            } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
                "linux-arm64"
            } else {
                "linux-x64"
            })
            .join(Pdfium::pdfium_platform_library_name());
        assert!(
            path.is_file(),
            "missing vendored PDFium: {}",
            path.display()
        );
        let _extractor = PdfiumTextExtractor::with_library(&path).expect("load PDFium");
    }
}
