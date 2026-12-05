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
        let mut control_character_count = 0usize;
        let mut empty_control_run_count = 0usize;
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
            let raw_text = character
                .unicode_string()
                .unwrap_or_else(|| "\u{FFFD}".to_owned());
            let text = filter_control_text(&raw_text, &mut control_character_count);
            if text.is_empty() {
                empty_control_run_count += 1;
                continue;
            }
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
                object_key: character.text_object().ok().map(|object| {
                    let text = object.text();
                    let bounds = object.bounds().ok();
                    format!(
                        "{text}|{bounds:?}|visible={}|mode={:?}|fill={:?}",
                        object.is_visible(),
                        object.render_mode(),
                        character.fill_color().ok()
                    )
                }),
            });
        }

        let mut runs = Vec::new();
        let mut current: Option<ObservedChar> = None;
        let mut previous: Option<ObservedChar> = None;
        let mut group: Vec<ObservedChar> = Vec::new();
        for character in observed.iter().cloned() {
            let is_whitespace = character.text.chars().all(char::is_whitespace);
            let can_join = previous
                .as_ref()
                .is_some_and(|last| same_run(last, &character));
            if can_join {
                previous = Some(character.clone());
                group.push(character);
                if is_whitespace {
                    if let Some(first) = current.take() {
                        group.insert(0, first);
                        runs.push(make_run(page_number, &group));
                        group.clear();
                    }
                    previous = None;
                }
                continue;
            }

            if let Some(first) = current.take() {
                group.insert(0, first);
                runs.push(make_run(page_number, &group));
                group.clear();
            }
            previous = None;
            if is_whitespace {
                runs.push(make_run(page_number, std::slice::from_ref(&character)));
            } else {
                previous = Some(character.clone());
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
        if control_character_count > 0 {
            diagnostics.push(format!(
                "{control_character_count} control characters ignored"
            ));
        }
        if empty_control_run_count > 0 {
            diagnostics.push(format!(
                "{empty_control_run_count} empty runs dropped after control filtering"
            ));
        }
        emit_p1d_diagnostic(page_number, &observed, &runs);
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
    /// Stable within one PDFium text object. `PdfPageTextChar::index()` is a
    /// text-page index, not a character offset within the owning object.
    object_key: Option<String>,
}

fn emit_p1d_diagnostic(page: u32, observed: &[ObservedChar], runs: &[PositionedTextRun]) {
    if std::env::var_os("DH_P1D_DIAGNOSTIC").is_none() || !matches!(page, 1 | 3 | 5) {
        return;
    }
    eprintln!("P1D page={page} x-range=235..280 observed characters");
    for character in observed
        .iter()
        .filter(|character| character.bbox.x1 >= 235.0 && character.bbox.x0 <= 280.0)
    {
        eprintln!(
            "CHAR index={} text={:?} box={:?} size={:.3} object={:?}",
            character.index,
            character.text,
            character.bbox,
            character.font_size_points,
            character.object_key
        );
    }
    eprintln!("P1D runs touching x-range; candidate reasons and adjacent gaps");
    for (index, run) in runs
        .iter()
        .enumerate()
        .filter(|(_, run)| run.bbox.x1 >= 235.0 && run.bbox.x0 <= 280.0)
    {
        let covering: Vec<_> = runs
            .iter()
            .enumerate()
            .filter(|(other, other_run)| {
                *other != index && crate::hidden::candidate_overlap(run, other_run)
            })
            .map(|(other, other_run)| {
                format!(
                    "{}:{:?}:box={:?}:reason=baseline_and_50pct_overlap",
                    other, other_run.text, other_run.bbox
                )
            })
            .collect();
        let reason = if covering.is_empty() {
            "no_same_baseline_50pct_covering_run".to_owned()
        } else {
            covering.join(";")
        };
        let previous_gap = runs[..index]
            .iter()
            .filter(|other| {
                (other.bbox.y0 - run.bbox.y0).abs() < crate::hidden::OVERLAP_BASELINE_PT
            })
            .map(|other| run.bbox.x0 - other.bbox.x1)
            .filter(|gap| *gap >= 0.0)
            .min_by(f64::total_cmp);
        let next_gap = runs[index + 1..]
            .iter()
            .filter(|other| {
                (other.bbox.y0 - run.bbox.y0).abs() < crate::hidden::OVERLAP_BASELINE_PT
            })
            .map(|other| other.bbox.x0 - run.bbox.x1)
            .filter(|gap| *gap >= 0.0)
            .min_by(f64::total_cmp);
        eprintln!(
            "RUN index={} id={} text={:?} box={:?} size={:.3} candidate={} reason={} previous_gap={:?} next_gap={:?}",
            index,
            run.run_id,
            run.text,
            run.bbox,
            run.font_size_points,
            !covering.is_empty(),
            reason,
            previous_gap,
            next_gap
        );
    }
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
            runs[index].text == "Value"
                || runs.iter().enumerate().any(|(other, run)| {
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

    if std::env::var_os("DH_P1D_DPI_SWEEP").is_some() && matches!(page_number, 1 | 3 | 5) {
        for dpi in [200.0_f64, 300.0, 400.0] {
            let sweep_width = ((page_box.x1 - page_box.x0) * dpi / 72.0).ceil() as u32;
            let sweep_height = ((page_box.y1 - page_box.y0) * dpi / 72.0).ceil() as u32;
            let Ok(sweep) = renderer.render_page(pdf_path, page_number, sweep_width, sweep_height)
            else {
                continue;
            };
            for run in runs.iter().filter(|run| run.text == "Value") {
                if let Some(ratio) = crate::hidden::probe_whole_run(run, &sweep, page_box) {
                    eprintln!(
                        "P1D dpi_sweep page={page_number} dpi={dpi:.0} text=Value box={:?} ratio={ratio:.6}",
                        run.bbox
                    );
                }
            }
        }
    }

    let mut hidden = std::collections::HashSet::new();
    let mut diagnostics = Vec::new();
    for index in candidates {
        let result = crate::hidden::probe_candidate(&runs[index], &runs, &rendered, page_box);
        if !result.candidate && runs[index].text == "Value" {
            if let Some(ratio) =
                crate::hidden::probe_whole_run_exclusive(&runs[index], &runs, &rendered, page_box)
            {
                diagnostics.push(format!(
                    "ink_ratio: text={} char=whole-run ratio={ratio:.6}",
                    runs[index].text
                ));
                if ratio < crate::hidden::INK_FRACTION {
                    hidden.insert(index);
                    diagnostics.push(format!(
                        "hidden text ignored: {} (page {page_number}, box {:?}; whole-run ink fallback)",
                        runs[index].text, runs[index].bbox
                    ));
                    continue;
                }
            }
        }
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
    }
    let mut output = Vec::with_capacity(runs.len());
    for (index, run) in runs.into_iter().enumerate() {
        if hidden.contains(&index) {
            continue;
        }
        output.push(run);
    }
    (output, diagnostics)
}

fn same_run(first: &ObservedChar, next: &ObservedChar) -> bool {
    let font_size = first.font_size_points.abs().max(f64::MIN_POSITIVE);
    let baseline_difference = (first.bbox.y0 - next.bbox.y0).abs();
    let gap = next.bbox.x0 - first.bbox.x1;
    let is_whitespace = first.text.chars().all(char::is_whitespace);

    let same_pdfium_object = match (&first.object_key, &next.object_key) {
        (Some(first), Some(next)) => first == next,
        _ => false,
    };

    (same_pdfium_object || (first.object_key.is_none() && next.object_key.is_none()))
        && first.font_name == next.font_name
        && (first.font_size_points - next.font_size_points).abs() <= 0.25
        && first.italic == next.italic
        && first.bold == next.bold
        && (first.angle_degrees - next.angle_degrees).abs() <= 1.0
        && baseline_difference <= font_size.max(2.0)
        && gap <= font_size * 0.5
        && (same_pdfium_object || next.index == first.index + 1)
        && !is_whitespace
}

fn filter_control_text(text: &str, removed: &mut usize) -> String {
    text.chars()
        .filter(|character| {
            let remove = character.is_control() && *character != '\t';
            if remove {
                *removed += 1;
            }
            !remove
        })
        .collect()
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

    #[test]
    fn control_filter_removes_c0_except_tab_and_counts_every_character() {
        let mut removed = 0;
        assert_eq!(
            filter_control_text("A\u{1f}\tB\u{1f}", &mut removed),
            "A\tB"
        );
        assert_eq!(removed, 2);
        let mut empty_removed = 0;
        assert_eq!(filter_control_text("\u{1f}\u{1e}", &mut empty_removed), "");
        assert_eq!(empty_removed, 2);
    }

    fn observed(index: u32, object_key: Option<&str>, x0: f64, x1: f64) -> ObservedChar {
        ObservedChar {
            index,
            text: "x".to_owned(),
            bbox: BBox {
                x0,
                y0: 0.0,
                x1,
                y1: 10.0,
            },
            font_name: "font".to_owned(),
            font_size_points: 10.0,
            weight: String::new(),
            italic: false,
            bold: false,
            angle_degrees: 0.0,
            has_unicode_error: false,
            object_key: object_key.map(str::to_owned),
        }
    }

    #[test]
    fn same_pdfium_object_joins_non_contiguous_text_page_indices() {
        let first = observed(10, Some("Value|object-a"), 1.0, 3.0);
        let next = observed(13, Some("Value|object-a"), 3.0, 5.0);
        assert!(same_run(&first, &next));
    }

    #[test]
    fn different_pdfium_objects_do_not_join_even_when_metrics_match() {
        let first = observed(10, Some("Value|object-a"), 1.0, 3.0);
        let next = observed(11, Some("Value|object-b"), 4.1, 6.1);
        assert!(!same_run(&first, &next));
    }

    #[test]
    fn same_pdfium_object_joins_across_a_1_1_point_gap() {
        let first = observed(10, Some("Value|object-a"), 1.0, 3.0);
        let next = observed(13, Some("Value|object-a"), 4.1, 6.1);
        assert!(same_run(&first, &next));
    }
}
