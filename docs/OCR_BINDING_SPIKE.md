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

## O1b rerun — CI evidence branch

**Branch:** `stage/o1b-ocr-binding-ci` from `origin/main` at `6e4edcf`
**Status:** workflow and fixtures added; no O1b GitHub Actions run is claimed until the pushed branch is observed.

O1b evaluates `leptess 0.14.0`, the system-linked `tesseract 0.15.2` binding, and `tesseract-rs 0.4.3` with its immediately previous `0.4.2` comparison manifest. Candidate C is audited in CI and recorded as rejected rather than built through its default feature: its `build.rs` downloads native sources and training data from URLs without a recorded hash-verification path. This is a bounded rejection of the designated build mode, not a D27 decision.

The dedicated workflow `.github/workflows/ocr-spike.yml` reuses the repository runner labels `ubuntu-22.04`, `ubuntu-22.04-arm`, and `windows-latest`. Linux runs cover system packages and the pinned self-built mode; Windows runs cover the self-built mode. Every matrix job uploads its log and JSON result, including failures and explicit rejected/not-applicable outcomes, and the aggregate job writes a Markdown table to the workflow summary. The existing `ci.yml` is not changed.

The checked-in fixtures are PNG crops rendered from `PDF_tests/01.pdf`, page 1, at 300 DPI with the repository's `dh-part1::renderer::PdfiumRenderer` and PDFium 8125. The source-render utility is `scripts/ocr-spike/render-fixtures/`; crop boxes were selected from the rendered page rather than broken text-layer runs and were visually inspected before commit. `crates/dh-ocr-spike/fixtures/crops.json` records the page, PDF-point box, 300-DPI pixel box, and draft expected text. The expected Persian strings remain explicitly marked for owner verification; probes report both raw output and D25-normalized output and do not derive expectations from OCR.

Pinned Mode 2 sources and model hashes are recorded in `docs/DEPENDENCIES.md`. Product runtime remains offline: the workflow's downloads are build-time only, `TESSDATA_PREFIX` points at the job-local model directory, and the probes require both explicit model files before initialization. Linux jobs additionally run the probe in a network-less namespace when `unshare` is available; Windows records source-audit evidence because a network namespace equivalent is not assumed.

No D27 record is made by O1b unless one candidate and build mode passes every required probe check on all three platforms. CI run URLs, exact outputs, native dependency inventories, and remaining blockers must be appended here after the branch workflow is observed.

## O1c corrective run — Windows native dependency discovery

The pushed O1b workflow was observed in runs [46469556621](https://github.com/SMozaff/Document-Harvester/actions/runs/46469556621) and [46476053601](https://github.com/SMozaff/Document-Harvester/actions/runs/46476053601). Both workflow-level conclusions were `success` because the matrix uses `continue-on-error`, but the matrix evidence contains two real failures: `windows-latest / leptess / self-built` and `windows-latest / tesseract / self-built`. The Windows system rows are explicitly `not-applicable`; the two `tesseract-rs` rows are explicit `reject` records.

The exact failure was in the O1b PowerShell source-build path, not in either Rust binding. The script passed unexpanded `$leptPrefix` and `$tessPrefix` text to native CMake. Leptonica therefore installed under a literal path containing `$leptPrefix`, and the subsequent Tesseract configure step reported `Could NOT find PkgConfig`, `Could NOT find Leptonica (missing: Leptonica_DIR)`, and `Cannot find required library Leptonica. Quitting!`. Because the native step failed before the probe step, the O1b workflow also failed to create a result directory for those jobs, so their diagnostic artifact upload reported no files.

O1c keeps the source-build script corrected and adds a separate reproducible Windows manifest-mode route. `vcpkg.json` pins the vcpkg builtin baseline to `f116e96adc14724101579838bd227b6ebb766d4a`, requests the `tesseract` port with default features disabled, and the workflow installs it for `x64-windows-static-md`. That built-in triplet uses static library linkage with the dynamic MSVC runtime; `VCPKGRS_DYNAMIC` is deliberately not set. The workflow caches the installation and binary cache with runner architecture, baseline, triplet and manifest hash in the key, then exposes `VCPKG_ROOT` and `VCPKG_DEFAULT_TRIPLET` to the Rust build. This route is candidate discovery evidence only until the corrective run proves compilation, probe execution, explicit model loading and native dependency inventory.

The corrective workflow makes probe and artifact steps `always()` so a native setup failure produces a classified JSON result and logs instead of disappearing. Windows jobs additionally run `dumpbin /dependents` or `llvm-readobj --needed-libs` when available. The Windows result remains source-audited for offline execution unless a network-disabled execution mechanism is demonstrated. Linux x64 results in run 46476053601 had successful job conclusions for both candidates in both modes, but their per-probe results and accuracy counts are not used as D27 evidence until the artifacts are inspected alongside the corrective Windows results. D27 remains open.

The O1c artifacts showed that the vcpkg Windows builds and probes completed for both `leptess` and `tesseract`, with 4/11 exact draft-fixture matches for each. The initial O1c Linux self-built probes failed before compilation because bindgen saw Leptonica's `atomic_int` declaration without a visible `stdatomic.h`; the system probes passed with 5/11 exact draft-fixture matches. The first O1c native-dependency records were incorrectly `not-applicable` because the inspection step did not receive its candidate/mode environment. O1c follow-up corrects both issues by exporting `BINDGEN_EXTRA_CLANG_ARGS=-include=stdatomic.h` for Linux self-built jobs and passing the matrix metadata into Windows inspection. The Windows probe runs remain source-audited for offline execution, and D27 remains open until the corrected native dependency inventories and runtime packaging evidence are observed.


## O1c final corrective evidence — run 46495590440
The follow-up commits are `a9103f8` (artifact documentation and metadata export), `2649150` (correct bindgen flag form and Windows candidate executable paths), `586c826` (target-specific bindgen environment names), and `65965a7` (direct bindgen environment on the Unix probe step). The final workflow run [46495590440](https://github.com/SMozaff/Document-Harvester/actions/runs/46495590440) completed with workflow conclusion `success`; matrix jobs remain individually classified in artifacts because `continue-on-error` is intentional.

Final primary-platform results were:

| Platform | Candidate | Mode | Result | OCR exact draft matches |
|---|---|---|---|---:|
| Ubuntu 22.04 x64 | `leptess 0.14.0` | system | pass | 5/11 |
| Ubuntu 22.04 x64 | `tesseract 0.15.2` | system | pass | 5/11 |
| Ubuntu 22.04 x64 | `leptess 0.14.0` | self-built | fail, exit 101 | not reached |
| Ubuntu 22.04 x64 | `tesseract 0.15.2` | self-built | fail, exit 101 | not reached |
| Windows x64 | `leptess 0.14.0` | vcpkg `x64-windows-static-md` | pass | 4/11 |
| Windows x64 | `tesseract 0.15.2` | vcpkg `x64-windows-static-md` | pass | 4/11 |

The Linux self-built blocker is now isolated to `leptonica-sys v0.4.9` bindgen: Leptonica's `environ.h` reports `unknown type name 'atomic_int'`. The workflow tried generic, target-specific, and direct `BINDGEN_EXTRA_CLANG_ARGS` exports; the final artifact still records this failure on both x64 and optional ARM64. The Linux system route is executable and uses explicit model paths, but its network isolation was `not-verified (unshare unavailable or denied)` on the hosted runner. Windows has no assumed network namespace equivalent, so its offline behavior remains source-audited.

The corrected Windows native inspection is valid. Both executables are COFF x86-64 and list only Windows/MSVC runtime libraries: `KERNEL32.dll`, `MSVCP140.dll`, `VCRUNTIME140.dll`, `VCRUNTIME140_1.dll`, `WS2_32.dll`, the `api-ms-win-core-synch-l1-2-0.dll` and `api-ms-win-crt-*` family, and `ntdll.dll`. No Tesseract or Leptonica DLL is listed, consistent with static OCR library linkage. The remaining MSVC runtime DLLs are operating-system/runtime prerequisites, not a separate OCR installation; package-size impact is therefore the static OCR payload plus the existing MSVC runtime deployment policy. No native dependency inventory is claimed for rejected `tesseract-rs` rows or Windows system/not-applicable rows.

The probes preserve explicit `fas`/`eng` tessdata paths, PSM 11/7 behavior, raw and normalized output, TSV word boxes, confidence values, fixture annotations, and worker capability tests. The candidate compatibility conclusion is unchanged: both `leptess` and `tesseract` are technically compatible with the probe API and pass Windows vcpkg and Linux system checks, but neither has a complete reproducible self-built Linux x64 plus Windows runtime record. `tesseract-rs` 0.4.3 and 0.4.2 remain rejected because their native/model download route is not pinned and hash-verified.

**D27 status: OPEN / not recorded.** The required adoption bar is not met because Linux x64 self-built probes fail at bindgen, Linux system network isolation is not verified in this runner, and Windows offline execution is source-audited rather than network-disabled. No candidate is adopted and O2 should not treat this spike as a D27 record.
