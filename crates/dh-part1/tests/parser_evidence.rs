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
    for page_number in [1_u32, 3, 5] {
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
    }
}
