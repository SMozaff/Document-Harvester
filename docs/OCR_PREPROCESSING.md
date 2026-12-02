# O2 OCR image acquisition and preprocessing

## O2c scope and base

O2c is based on current `origin/main` at `0c50466` (merge of PR #78). It repairs standard CI after the O2b OCR test dependency was merged into the production workspace. The branch is `fix/o2c-ci-repair`. This stage remains limited to image acquisition/preprocessing evidence; O3 and later stages, UI, parser cleanup, Water-specific fixes, and region-mode selection remain out of scope.

## Production preprocessing defaults

Ruling-line removal is span-relative rather than fixed-length. The public default `RulingLineOptions` is unchanged:

- `span_ratio = 0.85`: a contiguous dark run must cover at least 85% of the crop extent;
- `threshold = 220`: removes the value-190 anti-aliased gray rule while retaining the white background;
- `dilation_px = 2`: whitens the detected line and a two-pixel band around it.

The perpendicular-run guard preserves glyph strokes that touch or cross a detected rule. `remove_ruling_lines(image, dpi)` is the public entry point and exercises these defaults; the DPI argument is retained for compatibility but span-relative detection is DPI-independent.

The selected binding remains `tesseract 0.15.2`, with `fas+eng`, PSM 7 for the cell fixture, explicit tessdata, and D25 normalization (`U+064A → U+06CC`, `U+0643 → U+06A9`). D24, D25, D27 and D28 remain unchanged.

## CI repair

Before O2c, `tesseract` was an unconditional `dh-part2` dev-dependency. Standard CI therefore attempted to build `leptonica-sys` on every runner. The finished main run [46726826230](https://github.com/SMozaff/Document-Harvester/actions/runs/46726826230) failed in all three Clippy jobs at `leptonica-sys v0.4.9`:

```text
failed to run custom build command for leptonica-sys v0.4.9
pkg-config --libs --cflags lept
Package lept was not found in the pkg-config search path.
No package 'lept' found
The system library `lept` required by crate `leptonica-sys` was not found.
```

The same failure was reproduced locally with OCR pkg-config metadata hidden; the command exited 101. O2c makes Tesseract an optional `dh-part2` dependency under `real-ocr-tests` and marks `tests/fixture_ocr.rs` with `required-features = ["real-ocr-tests"]`. The OCR workflow enables the feature after installing its Linux apt or Windows vcpkg native dependencies. `ci.yml` and its triggers were not changed.

The full workspace commands cannot complete in this ARM64 sandbox because the vendored Linux ARM64 PDFium artifact is absent. The exact separate local error is:

```text
Linux ARM64 requires the pinned PDFium library at
vendor/pdfium/linux-arm64/libpdfium.so; stage the chromium/8125 linux-arm64 archive first
```

That limitation is independent of the removed OCR-native dependency. On supported CI, [O2c Rust CI run 46811418520](https://github.com/SMozaff/Document-Harvester/actions/runs/46811418520) finished **successfully** on Ubuntu x64, Ubuntu ARM64 and Windows.

## Default-option fixture test

The ignored test at `crates/dh-part2/tests/fixture_ocr.rs` now calls the public `remove_ruling_lines(&mut image, 300)` entry point. It has no platform-specific dilation constants and no Water-specific tuning. It reports every crop's raw text, D25-normalized text, expected text and confidence before retaining seven non-Water exact-match assertions. Water cells remain report-only.

The O2c OCR evidence run [46811410636](https://github.com/SMozaff/Document-Harvester/actions/runs/46811410636) finished **failure** because the designated production default does not meet all seven non-Water assertions on either supported OCR platform. The failure is evidence, not a test relaxation.

### Linux x64 — Ubuntu 22.04 apt Tesseract 4.1.1

The Linux job used Jammy `libtesseract4`/`libtesseract-dev` `4.1.1-2.1build1`, the pinned fast models, `fas+eng`, PSM 7 and the public defaults.

| Crop | Result | Raw / normalized output | Confidence |
|---|---|---|---:|
| Customer name | **fail** | `"| صنعتی معدنی شهداب یزد-چغارت"` / `| صنعتی معدنی شهداب یزد-چغارت` vs expected `صنعتی معدنی شهداب یزد-چغارت` | 71 |
| Device name | pass | `دامپتراک` | 89 |
| Device producer | pass | `کوماتسو` | 90 |
| Sample port | pass | `موتور` | 93 |
| Job/project | pass | `چغارت` | 91 |
| Oil name | pass | `پارس سوپر پایدار` | 88 |
| Oil producer | pass | `نفت پارس` | 92 |
| Water 1 | report-only | `. ae` | 47 |
| Water 2 | report-only | `+ ae` | 48 |
| Water 3 | report-only | `2.` | 68 |
| Water 4 | report-only | `ae` | 42 |
| **Count** | **6/7 non-Water** | **One default-option mismatch** | — |

The unprocessed Linux baseline in this run was `5/11`.

### Windows x64 — vcpkg Tesseract 5.5.4

The Windows job used `tesseract:x64-windows-static-md@5.5.4`, the pinned fast models, `fas+eng`, PSM 7 and the public defaults.

| Crop | Result | Raw / normalized output | Confidence |
|---|---|---|---:|
| Customer name | **fail** | `"۱ صنعتی معدنی شهداب یزد-چغارت"` / `۱ صنعتی معدنی شهداب یزد-چغارت` vs expected `صنعتی معدنی شهداب یزد-چغارت` | 80 |
| Device name | pass | `دامپتراک` | 89 |
| Device producer | pass | `کوماتسو` | 90 |
| Sample port | pass | `موتور` | 93 |
| Job/project | pass | `چغارت` | 91 |
| Oil name | pass | `پارس سوپر پایدار` | 88 |
| Oil producer | **fail** | empty raw/normalized output vs expected `نفت پارس` | 0 |
| Water 1 | report-only | `ث« ۹ .` after raw engine escaping / `ث« ۹ .` normalized | 51 |
| Water 2 | report-only | `+ ae` | 48 |
| Water 3 | report-only | `2.` | 68 |
| Water 4 | report-only | `ae` | 42 |
| **Count** | **5/7 non-Water** | **Two default-option mismatches** | — |

The unprocessed Windows baseline in this run was `4/11`.

The apt/vcpkg version difference plausibly contributes to the divergence, but version difference alone is not a justification for changing the production default. No Water cell was tuned or asserted.

## Proposed follow-up decision — not adopted in O2c

The measured default-option results show a cross-platform default gap:

- Linux x64: `6/7` non-Water exact; customer name has a leading `|`.
- Windows x64: `5/7` non-Water exact; customer name has a leading `۱`, and oil producer is empty.

No test-specific or platform-specific dilation is introduced in O2c. A production-default change requires a separate owner-approved decision. Before changing `span_ratio`, `threshold`, or `dilation_px`, the follow-up measurement must compare candidate defaults across all 11 crops on both Linux x64 and Windows x64, preserve the seven exact non-Water assertions, report Water only, and explain why the selected value generalizes beyond these 11 crops. The current public default remains `0.85/220/2` until that decision is made.

## Whole-table PSM comparison

The supported-platform harness is `scripts/ocr-spike/whole-table`. It renders `PDF_tests/01.pdf`, page 1, at 300 DPI, applies crop `(350,150)-(2200,2470)`, and records OCR text plus TSV word boxes for PSM 6 (`PsmSingleBlock`) and PSM 11 (`PsmSparseText`). Both supported-platform harnesses completed successfully in the O2b evidence runs and uploaded `page-1.png`, `psm6.txt`, `psm6.tsv`, `psm11.txt`, `psm11.tsv`, and the run log. No region PSM was selected.

The comparison cannot be run locally because this sandbox is `aarch64` while the repository vendors only the Linux x64 PDFium binary. No local PSM result is claimed.

## Run history after PR #78

All public runs found on `fix/o2b-line-removal` and `main` after PR #78 were inspected. No authentication limitation prevented reading jobs or logs.

| Run | Branch/commit | Conclusion | Failed job and step |
|---|---|---|---|
| [46718790204](https://github.com/SMozaff/Document-Harvester/actions/runs/46718790204) | fix/o2b, `aab0e6b` | failure | Windows O2 fixture → `Run ignored O2 fixture test (Windows)`; `oil_producer` empty with 3-pixel override |
| [46723213800](https://github.com/SMozaff/Document-Harvester/actions/runs/46723213800) | fix/o2b, `ab63400` | failure | Windows O2 fixture → same step; 2-pixel run produced leading `۱` on customer name |
| [46725032025](https://github.com/SMozaff/Document-Harvester/actions/runs/46725032025) | fix/o2b, `6210bcf` | failure | Windows O2 fixture → same step; `oil_producer` empty |
| [46726785386](https://github.com/SMozaff/Document-Harvester/actions/runs/46726785386) | fix/o2b, `6210bcf` | failure | Windows O2 fixture → same step; `oil_producer` empty |
| [46726785392](https://github.com/SMozaff/Document-Harvester/actions/runs/46726785392) | fix/o2b, `6210bcf` | failure | Ubuntu x64, Ubuntu ARM64 and Windows standard CI → `Run Clippy`; unconditional OCR native build |
| [46726826230](https://github.com/SMozaff/Document-Harvester/actions/runs/46726826230) | main, `0c50466` | failure | Ubuntu x64, Ubuntu ARM64 and Windows standard CI → `Run Clippy`; missing `lept.pc` |
| [46811418520](https://github.com/SMozaff/Document-Harvester/actions/runs/46811418520) | O2c, `4c5299b` | **success** | No failed jobs; standard workspace CI passed all three runners |
| [46811410636](https://github.com/SMozaff/Document-Harvester/actions/runs/46811410636) | O2c, `4c5299b` | failure | Linux and Windows O2 fixture → `Run ignored O2 fixture test`; default-option evidence above. PSM and aggregate jobs passed |

## Local verification

Passed locally:

```text
cargo fmt --all -- --check
cargo clippy -p dh-part2 --all-targets --locked -- -D warnings
cargo test -p dh-part2 --all-targets --locked
cargo test --workspace --all-targets --locked  [on supported CI; local ARM64 blocked by missing PDFium]
```

The standard workspace Clippy/test commands passed on all three supported CI runners in run 46811418520 without installing OCR native libraries. The feature-enabled local fixture run was executed with Tesseract 5.3.4 and deliberately failed only the default-option customer-name assertion (`6/7` non-Water), matching the documented decision gate. The O2c branch does not claim final OCR acceptance or a production-default change.
