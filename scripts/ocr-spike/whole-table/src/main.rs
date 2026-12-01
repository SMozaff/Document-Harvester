use dh_part1::renderer::{PageRenderer, PdfiumRenderer};
use std::{env, fs, path::PathBuf};
use tesseract::{PageSegMode, Tesseract};

const CROP_LEFT: i32 = 350;
const CROP_TOP: i32 = 150;
const CROP_WIDTH: i32 = 1_850;
const CROP_HEIGHT: i32 = 2_320;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let pdf = PathBuf::from(
        args.next()
            .ok_or("usage: whole-table <pdf> <pdfium> <tessdata> <output-dir>")?,
    );
    let pdfium = PathBuf::from(args.next().ok_or("missing PDFium library")?);
    let tessdata = PathBuf::from(args.next().ok_or("missing tessdata directory")?);
    let output_dir = PathBuf::from(args.next().ok_or("missing output directory")?);
    fs::create_dir_all(&output_dir)?;

    let renderer = PdfiumRenderer::with_library(&pdfium)?;
    let info = renderer.page_info(&pdf, 1)?;
    let width = (info.width_points * 300.0 / 72.0).round() as u32;
    let height = (info.height_points * 300.0 / 72.0).round() as u32;
    let rendered = renderer.render_page(&pdf, 1, width, height)?;
    let page_path = output_dir.join("page-1.png");
    image::ImageBuffer::<image::Rgba<u8>, Vec<u8>>::from_raw(
        rendered.width_px,
        rendered.height_px,
        rendered.pixels_rgba,
    )
    .ok_or("PDFium returned an invalid RGBA buffer")?
    .save(&page_path)?;

    println!(
        "page=1 rendered={}x{} crop=({},{} {}x{})",
        rendered.width_px, rendered.height_px, CROP_LEFT, CROP_TOP, CROP_WIDTH, CROP_HEIGHT
    );
    for (label, mode) in [
        ("psm6", PageSegMode::PsmSingleBlock),
        ("psm11", PageSegMode::PsmSparseText),
    ] {
        let tessdata = tessdata.to_str().ok_or("invalid tessdata path")?;
        let page = page_path.to_str().ok_or("invalid rendered-page path")?;
        let mut engine = Tesseract::new(Some(tessdata), Some("fas+eng"))?;
        engine.set_page_seg_mode(mode);
        let mut engine = engine
            .set_image(page)?
            .set_rectangle(CROP_LEFT, CROP_TOP, CROP_WIDTH, CROP_HEIGHT)
            .recognize()?;
        let text = engine.get_text()?;
        let tsv = engine.get_tsv_text(0)?;
        fs::write(output_dir.join(format!("{label}.txt")), &text)?;
        fs::write(output_dir.join(format!("{label}.tsv")), &tsv)?;
        println!("--- {label} text ---\n{text}--- {label} TSV word boxes ---\n{tsv}");
    }
    Ok(())
}
