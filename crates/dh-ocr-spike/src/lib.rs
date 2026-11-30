//! Isolated O1 binding spike for the offline Tesseract OCR path.
//!
//! This crate is evidence only. It is intentionally not a dependency of any
//! production crate. Candidate bindings are optional so the workspace can be
//! checked without silently selecting a native OCR deployment route.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Candidate {
    Leptess014,
    TesseractRs043,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapabilityRecord {
    pub candidate: Candidate,
    pub accepts_tessdata_path: bool,
    pub accepts_language_combination: bool,
    pub accepts_grayscale_buffer: bool,
    pub exposes_word_boxes: bool,
    pub exposes_word_confidence: bool,
    pub exposes_tsv: bool,
    pub accepts_page_segmentation_mode: bool,
    pub supports_worker_local_instance: bool,
}

pub const LEPTESS_CAPABILITIES: CapabilityRecord = CapabilityRecord {
    candidate: Candidate::Leptess014,
    accepts_tessdata_path: true,
    accepts_language_combination: true,
    accepts_grayscale_buffer: true,
    exposes_word_boxes: true,
    exposes_word_confidence: true,
    exposes_tsv: true,
    accepts_page_segmentation_mode: true,
    supports_worker_local_instance: true,
};

pub const TESSERACT_RS_CAPABILITIES: CapabilityRecord = CapabilityRecord {
    candidate: Candidate::TesseractRs043,
    accepts_tessdata_path: true,
    accepts_language_combination: true,
    accepts_grayscale_buffer: true,
    exposes_word_boxes: true,
    exposes_word_confidence: true,
    exposes_tsv: true,
    accepts_page_segmentation_mode: true,
    supports_worker_local_instance: true,
};

#[derive(Debug, Clone, PartialEq)]
pub struct TsvWord {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub confidence: f32,
    pub text: String,
}

/// Parse Tesseract's level-5 TSV rows without a third-party CSV dependency.
/// Tabs inside the text field are not expected from Tesseract and are rejected
/// rather than being silently reinterpreted.
pub fn parse_word_tsv(tsv: &str) -> Result<Vec<TsvWord>, String> {
    let mut words = Vec::new();
    for (line_number, line) in tsv.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with("level\t") {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 12 {
            return Err(format!(
                "TSV line {} has {} fields, expected 12",
                line_number + 1,
                fields.len()
            ));
        }
        if fields[0] != "5" || fields[11].is_empty() {
            continue;
        }
        let parse = |name: &str, value: &str| {
            value.parse::<i32>().map_err(|_| {
                format!(
                    "TSV line {} has invalid {}: {:?}",
                    line_number + 1,
                    name,
                    value
                )
            })
        };
        let confidence = fields[10].parse::<f32>().map_err(|_| {
            format!(
                "TSV line {} has invalid confidence: {:?}",
                line_number + 1,
                fields[10]
            )
        })?;
        words.push(TsvWord {
            left: parse("left", fields[6])?,
            top: parse("top", fields[7])?,
            width: parse("width", fields[8])?,
            height: parse("height", fields[9])?,
            confidence,
            text: fields[11].to_owned(),
        });
    }
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_nonempty_word_rows() {
        let tsv = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n5\t1\t1\t1\t1\t1\t10\t20\t30\t40\t97.5\tسلام\n4\t1\t1\t1\t1\t0\t0\t0\t100\t50\t-1\t\n";
        assert_eq!(
            parse_word_tsv(tsv).unwrap(),
            vec![TsvWord {
                left: 10,
                top: 20,
                width: 30,
                height: 40,
                confidence: 97.5,
                text: "سلام".into(),
            }]
        );
    }

    #[test]
    fn rejects_malformed_tsv_instead_of_shifting_columns() {
        let error = parse_word_tsv("5\t1\t1\t1\t1\t1\t10\t20\t30\t40\t90").unwrap_err();
        assert!(error.contains("expected 12"));
    }

    #[test]
    fn records_required_capabilities_for_both_candidates() {
        for record in [LEPTESS_CAPABILITIES, TESSERACT_RS_CAPABILITIES] {
            assert!(record.accepts_tessdata_path);
            assert!(record.accepts_grayscale_buffer);
            assert!(record.exposes_word_boxes);
            assert!(record.exposes_word_confidence);
            assert!(record.exposes_tsv);
            assert!(record.accepts_page_segmentation_mode);
            assert!(record.supports_worker_local_instance);
        }
    }
}
