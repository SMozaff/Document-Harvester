# Decision status

> **Implementation snapshot (25 November 2026; main `87830b0f72b184d78a5122b8c130ad7971df93d0`):** PR #24 merged Stage 4 preview/approval; PR #27 merged owner-approved D17 per-table selection; PR #28 merged literal text safety; PR #29 merged plain-data unsupported-PDF diagnostics; PR #30 merged history/undo app orchestration. A follow-up verification branch supplies the missing Slint history/undo presentation and fixes compile/test blockers. Local Linux fmt/check/test/clippy pass there; owner/platform acceptance and Windows CI remain pending. The previously recorded CI run [45351689306](https://github.com/SMozaff/Document-Harvester/actions/runs/45351689306) is for an older commit. See [REPOSITORY_STATUS.md](REPOSITORY_STATUS.md).

The decision table below records each decision's individual status. Historical proposal text is retained for traceability and labelled where superseded.

**Stage 4 implementation record (25 November 2026):** D14, D16 and D17 above remain **Owner-approved**. PR #24 added the preview/approval UI and app workflow, partial-cell blanking, unassigned-text Review records, stale identity checks and retry through the existing capture-list journal transaction; PR #27 added D17 per-table selection. The follow-up verification branch passes all four required local Linux checks, but no Stage 4 or Stage 5 acceptance is claimed. Owner review, real lock checks and Windows CI remain gates.


| ID | Subject | Status | Scaffold consequence |
|---|---|---|---|
| D1 | PDF column → Excel A | Owner-resolved | `ColumnOrder` required per job, no default; included in `state_key` |
| D2 | Numeric cells are real numbers; digit conversion only in numeric cells | Owner-resolved | `dh-core::numeric` keeps text cells untouched |
| D3 | ي/ك vs ی/ک | Decided | Normalization must preserve PDF form by default; opt-in Persian normalization |
| D4 | Review presentation | Owner-resolved | Batch and region-mode unassigned-text records: `Review` worksheet in the output workbook; region warnings also remain visible in the GUI. No `.review.csv` or in-cell markers |
| D5 | Deployment shape | Decided | Part 1 single executable; Part 2 sibling `models/`; viewer must respect Part 1 constraint |
| D6 | Reference workbook workflow | Workflow resolved; corpus/evidence gate open | Reference `.xlsx` is read-only comparison input; never fills extracted values |
| D7 | Stored-text normalization | Proposed | `NormalizationTable` exists; mapping and comparison-copy policy unapproved |
| D8 | Cross-page stitching default | Proposed | `StitchMode` has no `Default` |
| D9 | `pdfsink-rs` fast path | Proposed | No fast path in scaffold |
| D10 | OCR runtime, no Python | Proposed; scope approved by D24 | No backend selected; packaging spike required |
| D11 | Statistical acceptance | Proposed | No thresholds recorded as accepted; no rare-error claims |
| D12 | Wrapped cells as displayed | Extraction resolved; comparison rule pending | LF preserved in IR; comparison rule not encoded |
| D13 | Numeric grammar and formatting | Proposed | Conservative "stay text" behavior; open sub-questions unimplemented |
| D14 | Region-mode partial/unassigned-text policy | Owner-approved (24 Nov 2026) | Partial cells require explicit confirmation and are blank in the workbook; unassigned text does not block after confirmation and is recorded in the `Review` sheet with page, coordinates and reason |
| D15 | Batch review artifact | Resolved | `Review` worksheet inside output `.xlsx`; no review sidecar |
| D16 | Preview identity, freshness and approval | Owner-approved (24 Nov 2026) | Explicit approval is mandatory; preview is stale if page, region or workbook hash changes and must be regenerated before commit |
| D18 | Stage 5 writer literal-text safety | Owner-approved (25 Nov 2026) | Every text cell is written as a string, never a formula, including values beginning with `=`, `+`, `-` or `@`. The writer rejects text above 32,767 UTF-16 code units without truncation and accepts exactly 32,767. It performs no trimming, Unicode normalization or character substitution; text is written exactly as received. Numeric conversion occurs only upstream during numeric classification; the writer receives the decided type and never converts a string to a number |
| D27 | OCR binding and native packaging selection | Owner-approved (1 Dec 2026) | Select `tesseract 0.15.2` under the relaxed Linux system-package / Windows vcpkg static-md gate; bundle Linux runtime libraries in AppImage and declare exact `.deb` package dependencies; retain installed-artifact offline testing as an O7 release gate |
| D28 | OCR warnings and possible-misread policy | Owner-approved (1 Dec 2026) | Every OCR cell warns; `ocr_possible_misread` warns when Arabic-script text-layer input yields empty/non-Persian OCR; confidence threshold remains unset until O6; warnings never block; Water-cell misses are not special-cased |

## Historical proposal — rebuild the workbook from private capture data on each commit (superseded by implementation)

**Status update (Stage 5 writer core, 23 November 2026): implemented on `main`; Stage 5 acceptance remains pending.** The design recorded below was implemented through the Stage 5 writer core: `dh-writer` now uses `rust_xlsxwriter =0.104.0` for the full rebuild, writes to a temporary file, reopens it with the independent `calamine` reader, verifies every value and type, and atomically replaces the target; the external-change check compares the on-disk workbook SHA-256 with the hash of the last committed capture list; private state (state version 2) stores the committed capture list and workbook hash. Evidence for the candidate came from the Stage 5 task 5.1 audit and spike characterization; owner/platform acceptance of workbook fidelity and the recorded feature-loss consequences remains pending.

**Status update (Stage 5 recovery, history and undo, 24 November 2026): implemented on `main`; Stage 5 acceptance remains pending.** On top of the writer core, `dh-writer` now journals each rebuild (`TransactionJournal`, `JournalEntry`, `JournalOutcome`, `write_capture_list_with_journal`, `resolve_pending`), resolves a pending entry on restart by comparing its recorded post-commit SHA-256 with the on-disk workbook (adopt when equal, otherwise roll back to the last valid workbook), probes the target for a lock before any state change, and performs latest-capture undo through the same verified rebuild (`undo_capture_list`). `dh-project` exposes `capture_history`, `journal_path` and `undo_last_capture`. The lock-detection mechanism is implemented as a write-open probe, but its behavior with real Excel/LibreOffice processes and supported OS combinations remains to be verified. The journal payload protocol is owner-approved; other unresolved policy items remain listed below.

**Owner-approved protocol (Stage 5 journal payload, 24 November 2026): capture-list payload is written before the workbook write.** The full ordered capture list for the transaction — for a commit, the existing captures plus the new one; for an undo, the remaining captures — is stored in the pending journal entry before the workbook write begins. That journal entry is the recovery source of truth until the private-state write completes. On restart, a pending or committed journal entry whose recorded workbook hash matches the on-disk workbook restores the private capture list and workbook hash from the stored payload; an entry whose hash matches nothing is rolled back. The payload is versioned (`JOURNAL_PAYLOAD_VERSION`), stored per entry in the append-only journal, and compaction is out of scope. This resolves the earlier "transaction boundary" note for the journal/capture-payload protocol; it does not approve any other open decision below.

**Owner-approved protocol (Stage 5 project-open recovery, 24 November 2026): recovery runs on every project open, before the workspace is shown.** `dh_project::ProjectStore::open_project` is the single open entry point and always runs `recover_pending_transaction`. On success it returns `Ready`. If recovery fails it returns `ReadOnly { project, reason }` with a plain message; the project still opens so the workbook and error are visible, but commit, undo and import are disabled through the navigation availability model (`dh_app::navigation::WorkspaceAccess::ReadOnly`). Recovery is never skipped and never runs after the workspace is shown. Launch restore and create-project both route through this entry point. An unreadable private-state record still prevents opening at all; only recovery failure produces read-only.

**Historical status at recording (before production adoption):** proposed, owner approval pending; evidence only. The implementation and adoption are documented in the status update above and in `DEPENDENCIES.md`. Recorded for Stage 5 task 5.1 because `rust_xlsxwriter 0.104.0` can create workbooks but cannot open or modify an existing one.

**Problem at proposal time.** The app must append approved captures directly below previous ones in one workbook. The then-provisional `umya-spreadsheet 3.1.1` could reopen and append, but it pinned `zip ^8.6.0`, which cargo-deny reported as affected by eight advisories with no patched 8.x release. The alternative `rust_xlsxwriter` had a clean runtime advisory result but was write-only; the rebuild-from-private-capture-data design was subsequently implemented and adopted.

**Proposed flow at that time (subsequently implemented in the writer core):**
1. Keep the authoritative capture data in the existing private OS application-data state; it is already the source of truth for history, integrity and undo.
2. Before any write, verify workbook identity/content and refuse to proceed if the workbook was externally modified; require Excel to be closed before commit or undo, and keep the pending preview retryable while locked.
3. Rebuild the complete workbook from the ordered capture records with `rust_xlsxwriter`, writing into a temporary file.
4. Verify the temporary workbook with an independent reader and an independent content oracle, then replace the committed workbook atomically. Never silently drop, truncate or convert text to formulas.
5. Continue to use one workbook per project, no sidecar state and no hidden state inside the XLSX. (The earlier "no separator row" between captures is superseded by D23.)

**Consequences that need an owner decision:** any Excel-added feature not represented in capture records (charts, images, conditional formatting, data validation, defined names, comments, hyperlinks, tables, sheet protection) is lost on the next commit; [fidelity evidence](MVP_PHASE0_FINDINGS.md#5b-stage-5-task-51--rust_xlsxwriter-fidelity-and-resource-characterization) records this explicitly. Rebuild cost grows with total capture rows, not with the size of the new capture; [resource evidence](MVP_PHASE0_FINDINGS.md#5b-stage-5-task-51--rust_xlsxwriter-fidelity-and-resource-characterization) is measurement only, with no accepted threshold. The journal/capture-payload and project-open recovery protocols are owner-approved above; the exact integrity check details, undo representation and treatment of externally added features are **not decided** here.

**Historical open questions:** whether to replace `umya-spreadsheet`, accept feature loss, and use a rebuild path. The production writer and journal/recovery APIs have since been implemented. Remaining acceptance questions include real spreadsheet-app fidelity, lock behavior, supported-platform recovery and measured performance limits.

## Owner-approved Stage 4 decisions (24 November 2026)

The following Stage 4 policies were explicitly approved by the product owner and are binding for implementation:

**D14 — Partial cells and unassigned text.**

**Status: Owner-approved — 24 November 2026.** A region crossing a cell boundary may be committed only after explicit user confirmation. The affected partial cell is left blank in the workbook; partial text is never written. Unassigned text does not block commit after confirmation. Each unassigned item is recorded in the workbook `Review` worksheet with its page number, coordinates and reason. The preview must still show the corresponding warnings so the user can make an informed decision. This updates the earlier D4 region-mode GUI-only/clean-sheet presentation: the `Review` worksheet is now required for unassigned-text records in region mode, with GUI warnings retained as well.

**D16 — Preview identity, freshness and explicit approval.**

**Status: Owner-approved — 24 November 2026.** Commit requires an explicit user approval of the preview. A preview is invalid if the selected region, page or workbook hash changes after preview generation; refuse commit and regenerate the preview. The preview must not mutate the workbook. Its identity should also retain source identity/content hash and the applicable extraction/policy version so the result can be traced and reproduced.

**Existing commit constraints reaffirmed for Stage 4.** Excel must be closed before commit. A locked workbook leaves the pending preview intact and retryable. Stage 4 must call the existing `dh_project::ProjectStore::commit_capture_list` path and must not change the established rebuild-from-private-capture-data, transaction journal, independent verification or replacement semantics. Digital PDF only; no OCR; no new dependencies.



**D17 — Per-table selection within a selected region.**

**Status: Owner-approved — 24 November 2026; complete policy recorded.** When a selected region contains more than one reconstructed table, the preview lists each table with its own checkbox. Every table starts unchecked. Commit writes only checked tables, in their original reading order, each as its own block in the same capture. Unchecked tables are neither written nor reported. Commit is disabled when no table is checked, and a backend commit request with no checked tables is refused. The checked table ID set is part of preview/approval identity; changing it after approval makes the approval stale and requires a newly generated preview and a new approval. Destination rows are computed from checked tables only, with no separator row between tables of the same capture (one blank row between captures: see D23). Partial-cell confirmation and unassigned-text reporting apply only to checked tables.

**Unassigned-text attribution:** each RegionResult.unassigned_text item belongs to the table whose bounding box contains the item's bounding box. If no table contains it, attribute it to the nearest table by bounding-box distance; ties are resolved by original table reading order. An item attributed to an unchecked table is neither written to the Review worksheet nor reported in the preview. Attribution is implemented in dh-app/the preview model, not in dh-ui.

No D17 implementation-policy details remain unresolved.

**Implementation record (25 November 2026):** per-table selection is implemented on `main` by PR #27: stable IDs, unchecked initial state, checked-only capture projection, containing/nearest-table unassigned-text attribution, selection-aware partial confirmation and approval invalidation. The existing capture-list journal/recovery/replacement path is retained. A follow-up verification branch corrected an invalid upstream test assertion that forbade checking a second table, made diagnostics unit tests bind the committed vendored PDFium directly, supplied the missing Stage 6 Slint history/undo presentation, and passed all four required local Linux checks. Owner acceptance and Windows CI remain pending. This implementation record does not change the approval status of D14, D16 or D17.

## D21 — Unsupported-PDF diagnostics

**Status: Owner-approved — 25 November 2026.** The Part 1 PDF open path returns diagnostics as plain data. The following rules are binding:

1. **Digital PDF only.** OCR is never invoked.
2. **PDFium load failures:** `PdfiumInternalError::PasswordError` maps to stable code `encrypted`. Every other PDFium load failure maps to `corrupt`. Classification uses the typed PDFium error variant only; message text is never inspected to infer a cause.
3. **Page classification:** a page with image objects and no positioned digital text runs receives `image_only` with its one-based page number and is unsupported. A page with neither positioned text runs nor image objects receives `no_text` with its one-based page number; it is reported separately and is not classified as image-only. A page with positioned text runs receives no diagnostic.
4. **Measurements:** successfully opened PDFs return measured file size in bytes and page count. No size or page-count threshold is defined, and no limit error is raised.
5. Every diagnostic has a stable code and plain message; page-scoped diagnostics include the one-based page number.
6. Diagnostics and measurements are returned to the caller as data only. They are not displayed or written to disk by Part 1.
7. Supported files retain their existing behavior. No OCR backend or new dependency is introduced.

The diagnostic codes are `encrypted`, `corrupt`, `image_only` and `no_text`. The measurements record is informational and is not a fifth diagnostic code.

**Implementation record (25 November 2026):** PR #29 added the plain-data diagnostics. The follow-up verification branch changed the diagnostics unit-test helper to bind the committed vendored PDFium directly instead of relying on the built executable directory; the six diagnostics tests then passed in the full local workspace run. No OCR, new dependency or UI persistence behavior was introduced.

## Prohibitions

- Do not promote a proposed decision without explicit owner approval recorded in this decision log; record the approval date and exact policy.
- Do not treat a dependency as adopted until identity, version, license, API capability and deployment route are recorded.
- Do not claim corpus accuracy, bake-off results, or Definition of Done before the evidence exists.
- Do not add implicit defaults to D1, D8, D11 or other decisions still marked Proposed in the scaffold.


## D19 — Workbook lock detection

**Status: Owner-approved — 25 November 2026.** A workbook is treated as locked only when the write-open probe fails. Lock files (Excel `~$` files and LibreOffice `.~lock` files) are not checked. When the write-open probe fails, commit and undo are refused before any state change. The pending preview is retained, and retry is allowed.

## D20 — Release distribution format

**Status: Owner-approved — 25 November 2026.** The release distribution is an installer per platform: MSI for Windows, and `.deb` or AppImage for Linux. Plain archives are not a release format.

## D22 — Deterministic workbook document timestamp

**Status: Owner-approved — 26 November 2026.** Every rebuilt workbook carries the fixed document creation time `1980-01-01T00:00:00Z` (the ZIP epoch) instead of the current UTC time. This makes rebuilding the same ordered capture list byte-identical across wall-clock ticks, so the workbook SHA-256 recorded in private state and the transaction journal stays consistent when a committed capture list is replayed. Cell values, the journal payload protocol, recovery outcomes, lock probing and capture ordering are unchanged.

**Evidence (26 November 2026):** a `dh-writer` regression test rebuilds the same capture list twice with a 1.1 s gap and compares the file bytes; the `dh-project` replay test passed with the same deliberate delay that previously reproduced the time-dependent failure.

## D23 — Workbook placement: start at A1, one blank row between captures

**Status: Owner-approved — 29 November 2026.** The exported workbook must be compact and start at `A1`:

1. Each captured table block is written as its occupied rectangle. Grid rows and columns that hold no written value (page-grid offsets, cells with empty text) are not carried into the workbook, so the first capture starts at `A1`. Relative positions inside the block are preserved; blank rows or columns inside the table are not removed.
2. Captures are separated by exactly one blank row. A capture that occupies no rows adds no separator.
3. Tables of the same capture (D17) stay contiguous with no separator row.
4. This supersedes the earlier "no separator row between separate approved selections" rule (MVP-08, AGENTS.md product constraints, D17 destination rows) for the gap between captures only.
5. Cleanup of stray whitespace/line-break cells and of fused or corrupted cell text (for example method and unit fused, or hidden "Value" text mixed into numbers) is **not** part of this decision and remains open.

**Implementation record (29 November 2026):** `dh-writer` uses one shared layout for cell planning and `capture_row_spans`, so history and undo ranges agree with the written rows. Unit tests cover page-grid offsets, the single blank row, an empty capture, and the existing Excel limits. No dependency was added.

## D24 — OCR is in scope (Arabic-script cells with an unreliable text layer, and full OCR of image-only and scanned pages)

**Status: Owner-approved — 29 November 2026.** The earlier "no OCR" rule was a deferral so other work could finish first, not a prohibition. Reason: in the sample report the PDF's Farsi text layer is broken (wrong characters such as Greek letters, dropped letters, a Farsi value fused with its row label), while the rendered page is correct.

1. OCR is permitted for text runs and cells that contain Arabic-script characters, or characters that show a broken text-layer mapping (Greek letters, control characters), inside a region the user selected and later approves. Latin text and numbers keep coming from the PDF text layer.
2. Offline only: the engine and model are bundled with the installers; nothing is downloaded at install or run time.
3. The original text-layer value is preserved in `raw_run_texts`; the OCR confidence is stored in `raw_confidence`. OCR is never silent: every OCR cell is flagged on the review screen.
4. A low-confidence OCR cell **warns only** and does not block the commit (consistent with D14). The confidence threshold is not chosen yet; it is set from corpus evidence and approved separately.
5. **Full OCR is in scope** (owner confirmation, 30 November 2026): image-only and scanned pages are recognized in the user's selected region with the same OCR engine and flow. Blank pages (no text and no images) are still reported as `no_text`. Automatic raster table-detection models are not part of this decision; the user selects regions.
6. Engine: Tesseract with `fas` and `eng` models is the working candidate. The Rust binding (candidates `leptess`, `tesseract-rs`) and Windows packaging are chosen only after a spike with Linux and Windows evidence (D10), and the dependency is recorded in `docs/DEPENDENCIES.md` before adoption. The fast and best models are compared on the corpus before one is chosen.
7. Accuracy claims come only from measurements against human-typed ground truth.

**Informal evidence (29 November 2026, not a corpus measurement):** Tesseract 5.3.4 with the `fas` fast model read the customer, device and oil name cells of page 1 of the sample report as shown on the rendered page; a too-narrow crop of the Water cell lost its first letter, and run bounding boxes of broken text runs were unusable for locating cells.

## D25 — OCR output uses Persian letter forms

**Status: Owner-approved — 29 November 2026.** Text produced by OCR is normalized to Persian letter forms: Arabic yeh (U+064A) becomes Persian yeh (U+06CC), and Arabic kaf (U+0643) becomes Persian keheh (U+06A9). This applies only to OCR-produced text, because no PDF letter form exists to preserve. D3 is unchanged for text taken from the PDF text layer.

**Implementation record:** none yet (documentation only).

## D26 — Designated OCR implementation plan

**Status: Owner-approved by the implementation task — 30 November 2026.** The designated OCR designs in the task are binding for the staged implementation: OCR augmentation produces the same IR as digital extraction; page classification distinguishes digital, image-only, blank and mixed pages; Arabic-script and broken-mapping runs are suspect while reliable text-layer runs win; PDFium is the sole renderer; page images use the selected DPI, crop margin, ruling-line removal, and image-only preprocessing rules; Tesseract LSTM with `fas+eng`, sparse-text PSM 11, bundled offline models and worker-local engine instances is the recognition target; OCR words map back to PDF user space and preserve OCR provenance, confidence and replaced text-layer text; D25 applies only to OCR text; low confidence warns only; existing warnings, approval, writer, i18n, cache and background-thread paths are reused; self-test, CI, installer and serialization compatibility are required; and ML table detection, batch mode, UI redesign, multi-engine merging and parser cleanup remain out of scope. The implementation is staged O1 through O7, with each stage verified before the next begins.

**O1 binding-spike criteria:** compare `leptess 0.14.0` and `tesseract-rs 0.4.3` plus the previous tesseract-rs release; require Linux x64, Linux ARM64 and Windows x64 build evidence, explicit bundled tessdata without system fallback, word boxes and confidences, configurable PSM and tessdata path, worker-local usability and acceptable licensing. Prefer a release at least 14 days old when the evidence is otherwise equivalent. No candidate is adopted until the criteria evidence and a D27 selection record exist.

## D27 — OCR binding and native packaging selection

**Status: Owner-approved — 1 December 2026; selected by criteria with a relaxed gate.** The owner relaxes the O1 self-built-native requirement and selects `tesseract 0.15.2` (MIT binding) for the staged OCR implementation. Linux x64 uses the system `libtesseract-dev`, `libleptonica-dev`, `pkg-config` and build-time `clang` route; the native runtime libraries are bundled into the AppImage and declared as exact package dependencies in the `.deb`. Windows x64 uses the pinned vcpkg manifest route with baseline `f116e96adc14724101579838bd227b6ebb766d4a` and triplet `x64-windows-static-md`. Linux ARM64 remains informational.

The selection is supported by the O1c evidence in [OCR_BINDING_SPIKE.md](OCR_BINDING_SPIKE.md): Linux x64 system `tesseract` passed with 5/11 exact draft-fixture matches in [run 46495590440](https://github.com/SMozaff/Document-Harvester/actions/runs/46495590440), and Windows x64 vcpkg `tesseract` passed with 4/11. The Windows executable dependency inventory found no Tesseract or Leptonica DLL imports, only Windows/MSVC runtime libraries. The same run records the Linux self-built bindgen blocker and the rejected `tesseract-rs` routes; those are not requirements under this relaxed gate. The candidate's license and native/model pins are recorded in [DEPENDENCIES.md](DEPENDENCIES.md).

Unverified items are explicit: Linux network-isolated execution was not demonstrated because hosted-runner `unshare` was denied or unavailable, and Windows execution was source-audited rather than run under an outbound-block rule. O7 therefore has a release gate: test the installed Linux artifact in a network-less namespace, using `sudo unshare -n` or `docker run --network none`, and test the installed Windows executable with an outbound-block firewall rule applied to that executable. No release is accepted without both results.

## D28 — OCR warnings and possible-misread policy

**Status: Owner-approved — 1 December 2026.** Every OCR-produced cell receives the `OCR applied` warning. A stronger `ocr_possible_misread` warning is added when the cell's text layer contained Arabic-script text but the OCR result is empty or contains no Persian letters in the ranges U+0600–06FF, U+0750–077F, U+08A0–08FF, U+FB50–FDFF or U+FE70–FEFF. The confidence threshold remains unset until the O6 corpus run. Warnings only inform review and never block approval or commit, consistent with D24.

The Water cell is accepted as a possible OCR miss for now and is covered by the general rule above. It is not special-cased, and no closed-vocabulary matcher or deeper Water-specific fix is introduced at this stage.

## D29 — P1 digital parser cleanup thresholds
**Status: Owner-approved 2 December 2026 by approval of the P1 prompt (designated items), repaired on `fix/p1c-hidden-text-repair` and refined in P1d.** Generated PDFium characters are ignored only when both tight-box width and height are zero, with an exact count diagnostic. Stroked PDFium path segments are retained as horizontal or vertical rulings when their non-primary dimension is at most 0.25 pt; a ruling between adjacent runs forces a cell split, otherwise the existing gap threshold applies. Suspect text warns only for the designated Arabic and Greek ranges, disallowed C0 controls, U+FFFD, Private Use, or non-ASCII text without ToUnicode. Suspect warnings never change text. Hidden candidates require same-baseline overlap (`|Δy| < 1 pt`, at least 50% of the narrower run width); each page is rendered once at 300 DPI, but the verifier never invents glyph boxes by dividing a run uniformly. A candidate is dropped only as a whole run when its measurable exclusive-area ink vote is below the 3% threshold; no-vote and render-failure cases retain the run and record `hidden_text_unverified`. C0 controls except tab are removed at run construction with counted diagnostics, and empty results are counted. P1d uses PDFium's exposed owning text object to prevent non-contiguous text-page indices from fragmenting one object. For the measured adjacent `Value` objects whose boxes do not satisfy the overlap predicate, the complete object box is additionally probed as one voting unit; this reuses gray level 128 and the 3% threshold and never splits a run. See [PARSER_CLEANUP.md](PARSER_CLEANUP.md). Linux ARM64 local live-PDFium acceptance remains unverified because the pinned vendored ARM64 library is absent. Baseline regeneration and its category totals remain gated on strict supported-platform acceptance and will be recorded in a separate commit.
