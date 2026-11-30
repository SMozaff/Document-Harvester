use std::env;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data_path = env::args().nth(1).ok_or("usage: dh-ocr-leptess-probe <tessdata-parent>")?;
    let mut engine = leptess::LepTess::new(Some(data_path.as_str()), "fas+eng")?;
    engine.set_variable(leptess::Variable::TesseditPagesegMode, "11")?;
    let _ = engine.get_tsv_text(0)?;
    let _ = engine.get_component_boxes(leptess::capi::TessPageIteratorLevel_RIL_WORD, true);
    let _ = engine.mean_text_conf();
    assert!(Path::new(&data_path).is_dir());
    println!("leptess 0.14.0 API probe passed");
    Ok(())
}
