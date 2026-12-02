# O2 OCR image acquisition and preprocessing

## O2c scope and base

O2c is based on current `origin/main` at `0c50466` (merge of PR #78). It repairs standard CI after the O2b OCR test dependency was merged into the production workspace. The branch is `fix/o2c-ci-repair`. This stage remains limited to image acquisition/preprocessing evidence; O3 and later stages, UI, parser cleanup, Water-specific fixes, and region-mode selection remain out of scope.

## Production preprocessing defaults

Ruling-line removal is span-relative rather than fixed-length. The public default `RulingLineOptions` is unchanged:

- `span_ratio = 0.85`: a contiguous dark run must cover at least 85% of the crop extent;
- `threshold = 220`: removes the value-190 anti-aliased gray rule while retaining the white background;
- `dilation_px = 2`: whitens the detected line and a two-pixel band around it.

The perpendicular-run guard preserves glyph strokes that touch or cross a detected rule. `remove_ruling_lines(image, dpi)` is the compatibility/public entry point and exercises these defaults; the DPI argument is retained for compatibility but span-relative detection is DPI-independent.

The selected binding remains `tesseract 0.15.2`, with `fas+eng`, PSM 7 for the cell fixture, explicit tessdata, and D25 normalization (`U+064A → U+06CC`, `U+0643 → U+06A9`). D24/D27/D28 remain unchanged.

## CI repair

Before O2c, `tesseract` was an unconditional `dh-part2` dev-dependency. Consequently, standard CI's `cargo clippy --workspace --all-targets --locked -- -D warnings` attempted to build `leptonica-sys` on every runner. The finished main run [46726826230](https://github.com/SMozaff/Document-Harvester/actions/runs/46726826230) failed in all three Clippy jobs at `leptonica-sys v0.4.9`:

```text
failed to run custom build command for leptonica-sys v0.4.9
pkg-config --libs --cflags lept
Package lept was not found in the pkg-config search path.
No package 'lept' found
The system library `lept` required by crate `leptonica-sys` was not found.
```

The reproduction on this ARM64 sandbox, with OCR pkg-config metadata hidden, exited 101 with the same `leptonica-sys`/missing `lept.pc` failure. The host also cannot complete the full workspace command because the vendored Linux ARM64 PDFium artifact is absent; its exact separate error is:

```text
Linux ARM64 requires the pinned PDFium library at
vendor/pdfium/linux-arm64/libpdfium.so; stage the chromium/8125 linux-arm64 archive first
```

O2c makes Tesseract an optional `dh-part2` dependency under the `real-ocr-tests` feature and marks `tests/fixture_ocr.rs` with `required-features = ["real-ocr-tests"]`. The OCR workflow enables that feature after installing its Linux apt or Windows vcpkg native dependencies. `ci.yml` was not changed.

## Default-option fixture test

The ignored test at `crates/dh-part2/tests/fixture_ocr.rs` now calls the public `remove_ruling_lines(&mut image, 300)` entry point. It has no platform-specific dilation constants and no Water-specific tuning. It reports every crop's raw text, D25-normalized text, expected text, and confidence before asserting that all seven non-Water cells match. The four Water cells remain report-only.

A local ARM64 run with system Tesseract 5.3.4 and the default options produced:

| Crop | Default result | Output / note |
|---|---|---|
| Customer name | fail | `۱ صنعتی معدنی شهداب یزد-چغارت` vs `صنعتی معدنی شهداب یزد-چغارت` |
| Device name | pass | `دامپتراک` |
| Device producer | pass | `کوماتسو` |
| Sample port | pass | `موتور` |
| Job/project | pass | `چغارت` |
| Oil name | pass | `پارس سوپر پایدار` |
| Oil producer | pass | `نفت پارس` |
| Water 1 | report-only | `. ۹ OO`, confidence 52 |
| Water 2 | report-only | `+ ae`, confidence 54 |
| Water 3 | report-only | `2.`, confidence 70 |
| Water 4 | report-only | `ae`, confidence 35 |
| **Count** | **6/7 non-Water** | **Customer remains a measured default-option failure** |

This is not a basis for changing the production default. Any proposed default change requires an owner-approved separate decision and measurements across all 11 crops on both supported platforms; this branch does not tune the test to the fixture.

## Tesseract versions

The finished O2b workflow logs provide the native versions used by the previous non-default fixture runs:

- Linux x64 `ubuntu-22.04`: apt Jammy `libtesseract4`/`libtesseract-dev` `4.1.1-2.1build1`.
- Windows x64 `windows-latest`: vcpkg `tesseract:x64-windows-static-md@5.5.4`.
- Local sandbox measurement: Tesseract 5.3.4; this is ARM64 and is not a supported CI result.

The native-engine version difference is a plausible explanation for OCR divergence, but it is not sufficient to justify changing the production default. The O2c default-option CI run is the required supported-platform measurement.

## O2b run history after PR #78

All public runs found on `fix/o2b-line-removal` and `main` after PR #78 were inspected. No authentication limitation prevented reading the jobs or logs.

| Run | Branch/commit | Conclusion | Failed job and step |
|---|---|---|---|
| [46718790204](https://github.com/SMozaff/Document-Harvester/actions/runs/46718790204) | fix/o2b, `aab0e6b` | failure | `O2 preprocessing / windows-latest` → `Run ignored O2 fixture test (Windows)`; `oil_producer.png` was empty with 3-pixel fixture dilation |
| [46723213800](https://github.com/SMozaff/Document-Harvester/actions/runs/46723213800) | fix/o2b, `ab63400` | failure | Same job/step; with 2-pixel Windows fixture dilation, `customer_name.png` returned `۱ صنعتی معدنی شهداب یزد-چغارت` |
| [46725032025](https://github.com/SMozaff/Document-Harvester/actions/runs/46725032025) | fix/o2b, `6210bcf` | failure | Same job/step; `oil_producer.png` was empty because the per-crop exception had not yet reached this run |
| [46726785386](https://github.com/SMozaff/Document-Harvester/actions/runs/46726785386) | fix/o2b, `6210bcf` | failure | Same Windows fixture failure; the Linux O2 job passed |
| [46726785392](https://github.com/SMozaff/Document-Harvester/actions/runs/46726785392) | fix/o2b, `6210bcf` | failure | `Check` on Ubuntu x64, Ubuntu ARM64, and Windows → `Run Clippy`; unconditional Tesseract native build |
| [46726826230](https://github.com/SMozaff/Document-Harvester/actions/runs/46726826230) | main, `0c50466` | failure | `Check` on Ubuntu x64, Ubuntu ARM64, and Windows → `Run Clippy`; same `leptonica-sys` missing `lept.pc` error |

The previous O2b whole-table PSM 6/11 harness passed on both supported platforms in the failed fixture runs. Its artifacts were uploaded, but the O2c default-option fixture evidence is a separate gate.

## O2c supported-platform evidence

The O2c workflow continues to install native OCR dependencies only in the OCR-specific workflow and runs the fixture with `--features real-ocr-tests`. The replacement run for this branch is not yet available at the time of this commit, so the following tables deliberately distinguish measured results from unverified cells:

| Crop | Linux x64, apt Tesseract 4.1.1, defaults | Windows x64, vcpkg Tesseract 5.5.4, defaults |
|---|---|---|
| Customer name | pending O2c run | expected to require measurement; prior 2-pixel run had leading `۱` |
| Device name | pending O2c run | pending O2c run |
| Device producer | pending O2c run | pending O2c run |
| Sample port | pending O2c run | pending O2c run |
| Job/project | pending O2c run | pending O2c run |
| Oil name | pending O2c run | pending O2c run |
| Oil producer | pending O2c run | prior 2-pixel run reached empty only when using the earlier 3-pixel override; default result pending |
| Water 1–4 | report-only; pending O2c outputs | report-only; pending O2c outputs |

No default-option supported-platform accuracy claim is made until the O2c workflow finishes. The whole-table harness remains PSM 6 versus PSM 11 with TSV word boxes and text; no region PSM is selected.

## Local checks and remaining gates

Passed locally without the real-ocr-tests feature:

```text
cargo fmt --all -- --check
cargo clippy -p dh-part2 --all-targets --locked -- -D warnings
cargo test -p dh-part2 --all-targets --locked
```

The full workspace Clippy/test commands are blocked locally only by the missing vendored ARM64 PDFium library; the feature-gated OCR dependency no longer causes the failure. The exact x64 standard CI commands must pass in the finished O2c run:

```text
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
```

Unverified until CI completes: standard workspace Clippy/tests on Linux x64, Windows x64, and Linux ARM64 with the optional OCR dependency excluded; default-option fixture outputs on both supported OCR platforms; and the final CI artifact links for all 11 crop reports. No owner question is closed by this branch: the measured customer-name default failure requires a separate decision if a production default change is desired.
