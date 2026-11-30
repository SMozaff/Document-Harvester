use std::{env, fs, path::PathBuf, thread};
use tesseract::{PageSegMode, Tesseract};

fn normalize(s: &str) -> String {
    s.replace('\u{064a}', "ی")
        .replace('\u{0643}', "ک")
        .trim()
        .to_owned()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = PathBuf::from(
        env::args()
            .nth(1)
            .ok_or("usage: probe <tessdata> <fixture-dir>")?,
    );
    let fixtures = PathBuf::from(
        env::args()
            .nth(2)
            .ok_or("usage: probe <tessdata> <fixture-dir>")?,
    );
    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(fixtures.join("crops.json"))?)?;
    assert!(data.join("fas.traineddata").is_file() && data.join("eng.traineddata").is_file());
    let mut psm_engine = Tesseract::new(Some(data.to_str().unwrap()), Some("fas+eng"))?;
    psm_engine.set_page_seg_mode(PageSegMode::PsmSparseText);
    psm_engine.set_page_seg_mode(PageSegMode::PsmSingleLine);
    println!(
        "candidate=tesseract version=0.15.2 psm=11,7 tessdata={}",
        data.display()
    );
    drop(psm_engine);
    let mut handles = Vec::new();
    for crop in manifest["crops"].as_array().unwrap() {
        let file = fixtures.join(crop["image"].as_str().unwrap());
        let expected = crop["expected_text"].as_str().unwrap().to_owned();
        let data = data.clone();
        handles.push(thread::spawn(move || -> Result<(), String> {
            let mut local = Tesseract::new(Some(data.to_str().unwrap()), Some("fas+eng"))
                .map_err(|e| e.to_string())?;
            local.set_page_seg_mode(PageSegMode::PsmSingleLine);
            let mut local = local
                .set_image(file.to_str().unwrap())
                .map_err(|e| e.to_string())?
                .recognize()
                .map_err(|e| e.to_string())?;
            let raw = local.get_text().map_err(|e| e.to_string())?;
            let tsv = local.get_tsv_text(0).map_err(|e| e.to_string())?;
            println!(
                "crop={} raw={:?} normalized={:?} expected={:?} exact={} conf={} tsv={:?}",
                file.display(),
                raw.trim(),
                normalize(&raw),
                expected,
                normalize(&raw) == normalize(&expected),
                local.mean_text_conf(),
                tsv
            );
            Ok(())
        }));
    }
    for handle in handles {
        handle
            .join()
            .map_err(|_| std::io::Error::other("worker panicked"))?
            .map_err(std::io::Error::other)?;
    }
    Ok(())
}
