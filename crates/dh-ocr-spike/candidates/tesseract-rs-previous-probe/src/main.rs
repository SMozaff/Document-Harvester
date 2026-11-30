use std::{env, path::Path};
use tesseract_rs::TesseractAPI;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data_path = env::args().nth(1).ok_or("usage: probe <tessdata-parent>")?;
    assert!(Path::new(&data_path).join("fas.traineddata").is_file());
    let api = TesseractAPI::new();
    api.init(&data_path, "fas+eng")?;
    api.set_variable("tessedit_pageseg_mode", "11")?;
    api.set_variable("tessedit_pageseg_mode", "7")?;
    let image = [255_u8; 16];
    api.set_image(&image, 4, 4, 1, 4)?;
    println!(
        "candidate=tesseract-rs version=0.4.2 psm=11,7 tsv={:?} confidences={:?}",
        api.get_tsv_text(0)?,
        api.all_word_confidences()?
    );
    Ok(())
}
