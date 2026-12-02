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

    let character_count = candidate.text.chars().count().max(1);
    let char_width = width(candidate.bbox) / character_count as f64;
    let mut ratios = Vec::with_capacity(character_count);
    let mut voting = 0usize;
    let mut inked = 0usize;
    for index in 0..character_count {
        let character_box = BBox {
            x0: candidate.bbox.x0 + char_width * index as f64,
            x1: if index + 1 == character_count {
                candidate.bbox.x1
            } else {
                candidate.bbox.x0 + char_width * (index + 1) as f64
            },
            y0: candidate.bbox.y0,
            y1: candidate.bbox.y1,
        };
        let mut total = 0usize;
        let mut dark = 0usize;
        for py in 0..rendered.height_px {
            for px in 0..rendered.width_px {
                if !pixel_in_box(px, py, rendered, page_box, character_box) {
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
            character_index: index,
            ratio,
        });
    }
    HiddenProbeResult {
        candidate: true,
        hidden: voting > 0 && inked * 2 < voting,
        ratios,
    }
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
}
