use std::{
    fs,
    path::{Path, PathBuf},
};

use dh_core::grid::{self, ReconstructionOptions};
use dh_ir::PageTextExtractor;
use dh_part1::text::PdfiumTextExtractor;
use pdfium_render::prelude::Pdfium;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}
fn pdf() -> PathBuf {
    root().join("PDF_tests/01.pdf")
}
fn library() -> PathBuf {
    root()
        .join("vendor/pdfium")
        .join(if cfg!(windows) {
            "win-x64"
        } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
            "linux-arm64"
        } else {
            "linux-x64"
        })
        .join(Pdfium::pdfium_platform_library_name())
}

#[test]
fn emit_parser_evidence_tsv() {
    let output = std::env::var_os("DH_PARSER_EVIDENCE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("dh-parser-evidence"));
    fs::create_dir_all(&output).expect("create evidence output");
    let extractor = PdfiumTextExtractor::with_library(&library()).expect("load vendored PDFium");
    let options = ReconstructionOptions::default();
    let expected = [
        (1_u32, ["10.78", "14", "16.48"]),
        (3, ["7.21", "13.8", "16.17"]),
        (5, ["6.08", "13.9", "14.62"]),
    ];
    let mut summary = String::from("# Parser evidence summary\n\n| Page | Expected | Actual matches | whitespace cells | control cells | Value/lue fragments |\n|---:|---|---|---:|---:|---:|\n");
    for (page_number, expected_values) in expected {
        let extraction = extractor
            .extract_page(&pdf(), page_number)
            .expect("extract page");
        let reconstructed = grid::reconstruct_page_with_rulings(
            page_number,
            &extraction.runs,
            &extraction.rulings,
            &options,
        )
        .expect("reconstruct page");
        let mut before = String::from("run_id\ttext\n");
        for run in &extraction.runs {
            before.push_str(&format!("{}\t{}\n", run.run_id, run.text));
        }
        fs::write(
            output.join(format!("page-{page_number}-before.tsv")),
            before,
        )
        .expect("write before evidence");
        let mut cells = String::from("row\tcolumn\ttext\n");
        for block in &reconstructed.blocks {
            for row in &block.rows {
                for cell in row {
                    let (row_index, column_index) = cell.grid_position.unwrap_or((0, 0));
                    cells.push_str(&format!(
                        "{row_index}\t{column_index}\t{}\n",
                        cell.text.as_deref().unwrap_or_default()
                    ));
                }
            }
        }
        fs::write(output.join(format!("page-{page_number}.tsv")), cells)
            .expect("write cell evidence");
        let ratios: String = extraction
            .diagnostics
            .iter()
            .filter(|line| line.starts_with("ink_ratio:"))
            .map(|line| format!("page\t{page_number}\t{line}\n"))
            .collect();
        fs::write(
            output.join(format!("page-{page_number}-ink-ratios.tsv")),
            ratios,
        )
        .expect("write ink evidence");
        let all_cells: Vec<&str> = reconstructed
            .blocks
            .iter()
            .flat_map(|block| &block.rows)
            .flatten()
            .filter_map(|cell| cell.text.as_deref())
            .collect();
        let actual_matches = expected_values
            .iter()
            .filter(|value| all_cells.iter().any(|cell| cell == *value))
            .count();
        let whitespace = all_cells
            .iter()
            .filter(|cell| cell.trim().is_empty())
            .count();
        let controls = all_cells
            .iter()
            .filter(|cell| cell.chars().any(|character| character.is_control()))
            .count();
        let fragments = all_cells
            .iter()
            .filter(|cell| cell.contains("Value") || cell.contains("lue"))
            .count();
        let dropped = extraction
            .diagnostics
            .iter()
            .filter(|line| line.starts_with("hidden text ignored:"))
            .cloned()
            .collect::<Vec<_>>()
            .join("; ");
        summary.push_str(&format!(
            "| {page_number} | {} | {actual_matches}/3 | {whitespace} | {controls} | {fragments} |\n",
            expected_values.join(", "),
        ));
        fs::write(
            output.join(format!("page-{page_number}-dropped.txt")),
            dropped,
        )
        .expect("write dropped-object evidence");
    }
    fs::write(output.join("summary.md"), summary).expect("write summary");
}
