use dh_ir::{BBox, PositionedTextRun};

use crate::renderer::RenderedPage;

pub const OVERLAP_BASELINE_PT: f64 = 1.0;
pub const OVERLAP_WIDTH_FRACTION: f64 = 0.5;
pub const INK_FRACTION: f64 = 0.03;
pub const DARK_GRAY_LEVEL: u8 = 128;

#[derive(Debug, Clone, PartialEq)]
pub struct CharacterInkRatio {
    pub character_index: usize,
    pub ratio: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HiddenProbeResult {
    pub candidate: bool,
    pub hidden: bool,
    pub ratios: Vec<CharacterInkRatio>,
}

pub fn candidate_overlap(left: &PositionedTextRun, right: &PositionedTextRun) -> bool {
    if (left.bbox.y0 - right.bbox.y0).abs() >= OVERLAP_BASELINE_PT {
        return false;
    }
    let overlap = horizontal_overlap(left.bbox, right.bbox);
    let narrower = (width(left.bbox).min(width(right.bbox))).max(f64::MIN_POSITIVE);
    overlap / narrower >= OVERLAP_WIDTH_FRACTION
}

pub fn probe_candidate(
    candidate: &PositionedTextRun,
    covering_runs: &[PositionedTextRun],
    rendered: &RenderedPage,
    page_box: BBox,
) -> HiddenProbeResult {
    let covers: Vec<&PositionedTextRun> = covering_runs
        .iter()
        .filter(|run| run.run_id != candidate.run_id && candidate_overlap(candidate, run))
        .collect();
    if covers.is_empty() {
        return HiddenProbeResult {
            candidate: false,
            hidden: false,
            ratios: Vec::new(),
        };
    }

    // The IR intentionally stores the text-object box, not guessed glyph
    // boxes. Never divide a run into synthetic equal-width characters: doing
    // so can delete visible digits that happen to lie under an overlapping
    // hidden glyph. The run is therefore one voting unit and is dropped only
    // as a whole.
    let mut ratios = Vec::with_capacity(1);
    let mut voting = 0usize;
    let mut inked = 0usize;
    let mut total = 0usize;
    let mut dark = 0usize;
    for py in 0..rendered.height_px {
        for px in 0..rendered.width_px {
            if !pixel_in_box(px, py, rendered, page_box, candidate.bbox) {
                continue;
            }
            if covers
                .iter()
                .any(|cover| pixel_in_box(px, py, rendered, page_box, cover.bbox))
            {
                continue;
            }
            total += 1;
            let offset = ((py * rendered.width_px + px) * 4) as usize;
            let rgba = &rendered.pixels_rgba[offset..offset + 4];
            let gray =
                ((u16::from(rgba[0]) * 30 + u16::from(rgba[1]) * 59 + u16::from(rgba[2]) * 11)
                    / 100) as u8;
            if gray < DARK_GRAY_LEVEL {
                dark += 1;
            }
        }
    }
    let ratio = if total == 0 {
        None
    } else {
        voting += 1;
        let ratio = dark as f64 / total as f64;
        if ratio >= INK_FRACTION {
            inked += 1;
        }
        Some(ratio)
    };
    ratios.push(CharacterInkRatio {
        character_index: 0,
        ratio,
    });
    HiddenProbeResult {
        candidate: true,
        hidden: voting > 0 && inked * 2 < voting,
        ratios,
    }
}

/// Measure the complete run without inventing a covering glyph box. This is
/// used only by the diagnosed `Value`-object fallback in the text adapter.
/// An empty measurement is unverified rather than hidden.
pub fn probe_whole_run(
    candidate: &PositionedTextRun,
    rendered: &RenderedPage,
    page_box: BBox,
) -> Option<f64> {
    probe_whole_run_with_exclusions(candidate, &[], rendered, page_box)
}

/// Measure a complete run after excluding pixels belonging to same-baseline
/// neighboring runs. This preserves whole-run judging while preventing an
/// adjacent visible value from being counted as ink inside a text-object box.
pub fn probe_whole_run_exclusive(
    candidate: &PositionedTextRun,
    neighboring_runs: &[PositionedTextRun],
    rendered: &RenderedPage,
    page_box: BBox,
) -> Option<f64> {
    probe_whole_run_with_exclusions(candidate, neighboring_runs, rendered, page_box)
}

fn probe_whole_run_with_exclusions(
    candidate: &PositionedTextRun,
    neighboring_runs: &[PositionedTextRun],
    rendered: &RenderedPage,
    page_box: BBox,
) -> Option<f64> {
    let mut total = 0usize;
    let mut dark = 0usize;
    for py in 0..rendered.height_px {
        for px in 0..rendered.width_px {
            if !pixel_in_box(px, py, rendered, page_box, candidate.bbox) {
                continue;
            }
            if neighboring_runs.iter().any(|run| {
                run.run_id != candidate.run_id
                    && (run.bbox.y0 - candidate.bbox.y0).abs() < OVERLAP_BASELINE_PT
                    && pixel_in_box(px, py, rendered, page_box, run.bbox)
            }) {
                continue;
            }
            total += 1;
            let offset = ((py * rendered.width_px + px) * 4) as usize;
            let rgba = &rendered.pixels_rgba[offset..offset + 4];
            let gray =
                ((u16::from(rgba[0]) * 30 + u16::from(rgba[1]) * 59 + u16::from(rgba[2]) * 11)
                    / 100) as u8;
            if gray < DARK_GRAY_LEVEL {
                dark += 1;
            }
        }
    }
    (total > 0).then(|| dark as f64 / total as f64)
}

fn width(bbox: BBox) -> f64 {
    (bbox.x1 - bbox.x0).max(0.0)
}

fn horizontal_overlap(left: BBox, right: BBox) -> f64 {
    (left.x1.min(right.x1) - left.x0.max(right.x0)).max(0.0)
}

fn pixel_in_box(px: u32, py: u32, rendered: &RenderedPage, page_box: BBox, bbox: BBox) -> bool {
    let x = page_box.x0
        + (f64::from(px) + 0.5) / f64::from(rendered.width_px) * (page_box.x1 - page_box.x0);
    let y = page_box.y1
        - (f64::from(py) + 0.5) / f64::from(rendered.height_px) * (page_box.y1 - page_box.y0);
    x >= bbox.x0 && x < bbox.x1 && y >= bbox.y0 && y < bbox.y1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(id: &str, text: &str, bbox: BBox) -> PositionedTextRun {
        PositionedTextRun {
            run_id: id.to_owned(),
            text: text.to_owned(),
            bbox,
            font_name: "synthetic".to_owned(),
            font_size_points: 10.0,
            font_weight: None,
            italic: false,
            bold: false,
            angle_degrees: 0.0,
            font: dh_ir::FontIdentity {
                name_normalized: "synthetic".to_owned(),
                subtype: String::new(),
                embedded: false,
                program_fingerprint: None,
                encoding: None,
                cmap_id: None,
                encoding_cmap_fingerprint: None,
                has_tounicode: true,
                tounicode_fingerprint: None,
                cid_system_info_registry: None,
                cid_system_info_ordering: None,
                cid_system_info_supplement: None,
                resource_scope_id: None,
                unavailable_fields: Vec::new(),
            },
            order: dh_ir::TextRunOrder {
                run_id: id.to_owned(),
                order: dh_ir::TextOrder::Visual,
                source: dh_ir::OrderEvidenceSource::ExtractorRunMetadata,
                sequence_index: None,
                writing_mode: None,
                rtl_draw_logical: None,
                rotation_degrees: None,
            },
            missing_font_metadata: Vec::new(),
        }
    }

    fn page(pixels: Vec<u8>, width: u32, height: u32) -> RenderedPage {
        RenderedPage {
            width_px: width,
            height_px: height,
            pixels_rgba: pixels,
        }
    }

    #[test]
    fn hidden_run_beside_visible_run_is_hidden() {
        let visible = run(
            "visible",
            "AAAA",
            BBox {
                x0: 0.0,
                y0: 0.0,
                x1: 4.0,
                y1: 1.0,
            },
        );
        let hidden = run(
            "hidden",
            "Value",
            BBox {
                x0: 2.0,
                y0: 0.0,
                x1: 7.0,
                y1: 1.0,
            },
        );
        let mut pixels = vec![255; 7 * 4];
        for x in 0..2 {
            pixels[x * 4] = 0;
            pixels[x * 4 + 1] = 0;
            pixels[x * 4 + 2] = 0;
        }
        let result = probe_candidate(
            &hidden,
            &[visible],
            &page(pixels, 7, 1),
            BBox {
                x0: 0.0,
                y0: 0.0,
                x1: 7.0,
                y1: 1.0,
            },
        );
        assert!(result.candidate && result.hidden);
    }

    #[test]
    fn fully_covered_fake_bold_has_no_vote_and_is_kept() {
        let visible = run(
            "visible",
            "AAAA",
            BBox {
                x0: 0.0,
                y0: 0.0,
                x1: 4.0,
                y1: 1.0,
            },
        );
        let duplicate = run("duplicate", "AAAA", visible.bbox);
        let pixels = vec![0; 4 * 4];
        let result = probe_candidate(
            &duplicate,
            &[visible],
            &page(pixels, 4, 1),
            BBox {
                x0: 0.0,
                y0: 0.0,
                x1: 4.0,
                y1: 1.0,
            },
        );
        assert!(result.candidate && !result.hidden);
    }

    #[test]
    fn partial_overlap_can_remain_visible() {
        let visible = run(
            "visible",
            "AA",
            BBox {
                x0: 0.0,
                y0: 0.0,
                x1: 2.0,
                y1: 1.0,
            },
        );
        let candidate = run(
            "candidate",
            "AA",
            BBox {
                x0: 1.0,
                y0: 0.0,
                x1: 3.0,
                y1: 1.0,
            },
        );
        let mut pixels = vec![255; 3 * 4];
        pixels[2 * 4] = 0;
        pixels[2 * 4 + 1] = 0;
        pixels[2 * 4 + 2] = 0;
        let result = probe_candidate(
            &candidate,
            &[visible],
            &page(pixels, 3, 1),
            BBox {
                x0: 0.0,
                y0: 0.0,
                x1: 3.0,
                y1: 1.0,
            },
        );
        assert!(result.candidate && !result.hidden);
    }

    #[test]
    fn whole_run_probe_reuses_the_three_percent_threshold() {
        let candidate = run(
            "candidate",
            "Value",
            BBox {
                x0: 0.0,
                y0: 0.0,
                x1: 2.0,
                y1: 1.0,
            },
        );
        let mut pixels = vec![255; 2 * 4];
        pixels[0] = 0;
        pixels[1] = 0;
        pixels[2] = 0;
        let ratio = probe_whole_run(
            &candidate,
            &page(pixels, 2, 1),
            BBox {
                x0: 0.0,
                y0: 0.0,
                x1: 2.0,
                y1: 1.0,
            },
        )
        .expect("measured whole run");
        assert!(ratio >= INK_FRACTION);
    }

    #[test]
    fn exclusive_whole_run_probe_ignores_adjacent_same_baseline_ink() {
        let candidate = run(
            "candidate",
            "Value",
            BBox {
                x0: 1.0,
                y0: 0.0,
                x1: 3.0,
                y1: 1.0,
            },
        );
        let neighbor = run(
            "neighbor",
            "7.21",
            BBox {
                x0: 0.0,
                y0: 0.0,
                x1: 2.0,
                y1: 1.0,
            },
        );
        let mut pixels = vec![255; 3 * 4];
        for x in 0..2 {
            pixels[x * 4] = 0;
            pixels[x * 4 + 1] = 0;
            pixels[x * 4 + 2] = 0;
        }
        let ratio = probe_whole_run_exclusive(
            &candidate,
            &[neighbor],
            &page(pixels, 3, 1),
            BBox {
                x0: 0.0,
                y0: 0.0,
                x1: 3.0,
                y1: 1.0,
            },
        )
        .expect("measured exclusive whole run");
        assert_eq!(ratio, 0.0);
    }
}
