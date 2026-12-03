# P1 Parser cleanup

## Scope

P1 cleans the PDFium digital-text handoff without OCR and without changing the source text represented by a non-suspect run. The page IR retains ruling evidence and non-fatal parser diagnostics so preview code can explain cleanup decisions.

## Algorithms

- **Generated characters:** discard a character only when both tight-bounding-box width and height are zero. Real spaces remain. The page diagnostic is exactly `N generated line-break/space characters ignored`.
- **Rulings:** inspect stroked PDFium path objects and retain horizontal/vertical line segments whose non-primary dimension is at most 0.25 pt. A vertical ruling is considered between adjacent runs when its x coordinate lies between their boxes (0.25 pt tolerance) and its y span intersects the visual line. Such a ruling forces a cell split; the existing gap threshold is used when no ruling is between the runs.
- **Suspect text:** warn, but do not alter text, for Arabic ranges U+0600–06FF, U+0750–077F, U+08A0–08FF, U+FB50–FDFF, U+FE70–FEFF; Greek U+0370–03FF and U+1F00–1FFF; disallowed C0 controls; U+FFFD; Private Use; or non-ASCII text when `FontIdentity.has_tounicode` is false. The warning reason is `text-layer-suspect` and the message contains `possible misread`.
- **Hidden overlap:** identify candidates only when baseline y differs by less than 1 pt and horizontal overlap is at least 50% of the narrower run. Each page is rendered once at 300 DPI. The IR exposes a text-object/run box, not glyph boxes; therefore the verifier never divides a run by assumed character widths and never deletes a substring. It removes the union of overlapping run boxes from the candidate's exclusive area; pixels darker than gray level 128 count as ink. The whole run is one voting unit at the designated 3% threshold. A candidate is hidden only when it has measurable exclusive area and its vote is below the threshold; fully covered fake-bold duplicates have no vote and are retained. Render failure or no measurable exclusive area retains the run and records `hidden_text_unverified`. Confirmed drops are recorded as `hidden text ignored: TEXT (page N, box ...)`.
- **Control characters:** at run construction, C0 controls U+0000–U+001F except tab are removed, with `N control characters ignored`; runs that become empty are dropped and counted separately. Farsi and other suspect-text warnings remain warn-only.

## Tests and evidence

`dh-part1::hidden` contains synthetic tests for a hidden run beside visible text, a fully covered fake-bold duplicate, and partial overlap. `dh-part1/tests/extraction.rs` contains strict acceptance coverage for pages 1, 3 and 5 of `PDF_tests/01.pdf`, including exact visible values, no `Value`/`lue` fragments, no controls or whitespace-only cells, Method/Unit separation, suspect Farsi warnings, and exactly four page-1 `Value` drops. `.github/workflows/parser-evidence.yml` runs the PDFium-dependent evidence test on Linux x64 and Windows x64 and uploads parser evidence artifacts.

The checked-in page-1 baseline remains PDFium-derived regression evidence, not independent ground truth. On Linux ARM64 the repository currently lacks `vendor/pdfium/linux-arm64/libpdfium.so`, so live PDFium extraction/render acceptance is unverified locally. Synthetic hidden-probe tests and focused compilation/clippy run locally; the real-sample acceptance and ink-ratio tables require the designated CI workflow. No PDFium binary is committed by this stage.
