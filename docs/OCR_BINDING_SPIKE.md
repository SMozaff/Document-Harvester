# O1 OCR binding spike

**Stage:** O1 — isolated binding spike
**Branch:** `stage/o1-ocr-binding-spike`
**Base:** `origin/main` at `2c5274a`
**Status:** implementation scaffolded; binding selection blocked pending platform and real-engine evidence

## Scope

`crates/dh-ocr-spike` is an isolated workspace member. It is not a dependency of `dh-part2` or any other product crate. Each native candidate is probed from its own standalone manifest under `crates/dh-ocr-spike/candidates/` because Cargo rejects a single dependency graph containing both native crates: `leptess` reaches `tesseract-sys` with `links = "tesseract"`, while `tesseract-rs` declares the same native link name.

The default workspace check does not download an OCR engine, models, or system data. The spike host includes a small TSV level-5 parser. The two standalone probes exercise the APIs needed by the planned backend: explicit tessdata path, `fas+eng`, grayscale input where supported, page segmentation mode 11, word boxes, TSV output, and confidence values.

## Candidate evidence

`leptess 0.14.0` is MIT-licensed and was published on 21 February 2023. Its documented API accepts an optional tessdata path and language combination, can set page-segmentation configuration, returns TSV, exposes word-level component boxes, and reports mean confidence. Its in-memory image method documents TIFF input and has a Windows-specific limitation, so the production backend would need either a TIFF conversion or a file-based route if this binding were selected.

`tesseract-rs 0.4.3` is MIT-licensed and was published on 29 November 2026. Its API accepts a tessdata path and language combination, accepts raw grayscale buffers, exposes typed page segmentation mode and TSV, and returns all word confidences. Its repository documents built-in C/C++ compilation and optional data embedding, but also documents automatic training-data downloads in the built-in route. That behavior is incompatible with the product's offline-only install/run requirement unless a no-download, explicitly bundled route is proven. Version 0.4.2 was published on 26 November 2026 and version 0.4.0 on 31 July 2026; 0.4.0 is the first candidate release in this line older than 14 days at the time of this spike.

The engine and model licenses are compatible in principle: Tesseract is Apache-2.0, and `tessdata_fast` is Apache-2.0. This is not an adoption decision. The exact dependency and source evidence is recorded in `docs/DEPENDENCIES.md`.

## Criteria matrix

| Criterion | leptess 0.14.0 | tesseract-rs 0.4.3 | Evidence status |
|---|---|---|---|
| Ubuntu 22.04 x64 build | API and crate metadata inspected | API and crate metadata inspected | not run in this sandbox |
| Ubuntu ARM64 build | not run | not run | requires CI |
| Windows x64 build | Windows image-input caveat documented | Windows support documented by project, not independently run | requires CI |
| Bundled traineddata, no system fallback | API accepts explicit path | API accepts explicit path; built-in route may download | real offline run required |
| Word boxes and confidences | component boxes + mean confidence; TSV | TSV + all word confidences | API docs inspected |
| PSM 11 | variable API | typed setter or variable API | API docs inspected |
| One worker-local engine | `LepTess` is `Send` and not `Sync` | API is cloneable/thread-oriented; worker isolation still needs a test | real test required |
| Sample Persian crops | not run | not run | blocked by missing Rust/native toolchain and fixture harness |
| License acceptable | MIT binding; Tesseract/Leptonica permissive | MIT binding; Tesseract/Leptonica permissive | source metadata inspected |

## Verification run

Rust 1.100.1 was installed in the disposable sandbox for the host-crate verification. The standalone probes then produced these concrete results:

- `leptess-probe`: failed while building `leptonica-sys 0.4.9` because `pkg-config` could not find the system `lept.pc` development entry.
- `tesseract-rs-probe`: failed to compile with `default-features = false` because the generated FFI symbols were unavailable. Enabling the native build feature was not attempted: its documented built-in route downloads training data, which cannot be accepted for the offline-only product until an explicit no-download bundled route is proven.

The following remain **not verified** here:

- Ubuntu 22.04 x64, Ubuntu ARM64, and Windows x64 builds;
- offline recognition with bundled `fas` and `eng` traineddata;
- the owner-provided Persian crops from `PDF_tests/01.pdf`;
- one-engine-per-worker-thread behavior;
- CI run links.

No binding is selected and no D27 adoption record is made. The next O1 execution must run the candidate probes in dedicated Linux x64, Linux ARM64, and Windows x64 CI jobs, with a committed model directory and a disposable `XDG_DATA_HOME`/equivalent, then record the exact run links and the selected binding before O2 begins.

## Sources

- [1] [leptess 0.14.0 API](https://docs.rs/leptess/0.14.0/leptess/struct.LepTess.html)
- [2] [leptess 0.14.0 crate metadata](https://crates.io/api/v1/crates/leptess/0.14.0)
- [3] [tesseract-rs repository](https://github.com/cafercangundogdu/tesseract-rs)
- [4] [tesseract-rs 0.4.3 API](https://docs.rs/tesseract-rs/0.4.3/tesseract_rs/struct.TesseractAPI.html)
- [5] [tesseract-rs 0.4.3 crate metadata](https://crates.io/api/v1/crates/tesseract-rs/0.4.3)
- [6] [Tesseract command-line and TSV documentation](https://tesseract-ocr.github.io/tessdoc/Command-Line-Usage.html)
- [7] [Tesseract installation and license documentation](https://tesseract-ocr.github.io/tessdoc/Installation.html)
- [8] [tessdata_fast](https://github.com/tesseract-ocr/tessdata_fast)
