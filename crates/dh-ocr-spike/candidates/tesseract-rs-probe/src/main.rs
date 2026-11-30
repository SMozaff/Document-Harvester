use std::env;
use std::path::Path;
use tesseract_rs::TesseractAPI;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data_path = env::args().nth(1).ok_or("usage: dh-ocr-tesseract-rs-probe <tessdata-parent>")?;
    let engine = TesseractAPI::new();
    engine.init(&data_path, "fas+eng")?;
    engine.set_variable("tessedit_pageseg_mode", "11")?;
    let image = [255_u8; 16];
    engine.set_image(&image, 4, 4, 1, 4)?;
    let _ = engine.get_tsv_text(0)?;
    let _ = engine.all_word_confidences()?;
    assert!(Path::new(&data_path).is_dir());
    println!("tesseract-rs 0.4.3 API probe passed");
    Ok(())
}
