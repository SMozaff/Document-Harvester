use std::{env, fs, path::PathBuf};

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
    assert!(data.join("fas.traineddata").is_file() && data.join("eng.traineddata").is_file());
    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(fixtures.join("crops.json"))?)?;
    let mut engine = leptess::LepTess::new(Some(data.to_str().unwrap()), "fas+eng")?;
    engine.set_variable(leptess::Variable::TesseditPagesegMode, "11")?;
    engine.set_variable(leptess::Variable::TesseditPagesegMode, "7")?;
    println!(
        "candidate=leptess version=0.14.0 psm=11,7 tessdata={}",
        data.display()
    );
    for crop in manifest["crops"].as_array().unwrap() {
        let file = fixtures.join(crop["image"].as_str().unwrap());
        let expected = crop["expected_text"].as_str().unwrap();
        engine.set_image(&file)?;
        let raw = engine.get_utf8_text()?.to_owned();
        let tsv = engine.get_tsv_text(0)?;
        println!(
            "crop={} raw={:?} normalized={:?} expected={:?} exact={} conf={} tsv={:?}",
            file.display(),
            raw.trim(),
            normalize(&raw),
            expected,
            normalize(&raw) == normalize(expected),
            engine.mean_text_conf(),
            tsv
        );
    }
    Ok(())
}
