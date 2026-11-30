use dh_ocr_spike::{CapabilityRecord, LEPTESS_CAPABILITIES, TESSERACT_RS_CAPABILITIES};

fn print_record(record: CapabilityRecord) {
    println!("candidate={:?}", record.candidate);
    println!(
        "tessdata_path={} language_combination={} grayscale_buffer={}",
        record.accepts_tessdata_path,
        record.accepts_language_combination,
        record.accepts_grayscale_buffer
    );
    println!(
        "word_boxes={} word_confidence={} tsv={} psm={} worker_local_instance={}",
        record.exposes_word_boxes,
        record.exposes_word_confidence,
        record.exposes_tsv,
        record.accepts_page_segmentation_mode,
        record.supports_worker_local_instance
    );
}

fn main() {
    print_record(LEPTESS_CAPABILITIES);
    print_record(TESSERACT_RS_CAPABILITIES);
}
