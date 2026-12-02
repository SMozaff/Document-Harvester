# P1 Parser cleanup

## Scope

P1 cleans the PDFium digital-text handoff without OCR and without changing the source text represented by a non-suspect run. The page IR retains ruling evidence and non-fatal parser diagnostics so preview code can explain cleanup decisions.

## Algorithms

- **Generated characters:** discard a character only when both tight-bounding-box width and height are zero. Real spaces remain. The page diagnostic is exactly `N generated line-break/space characters ignored`.
- **Rulings:** inspect stroked PDFium path objects and retain horizontal/vertical line segments whose non-primary dimension is at most 0.25 pt. A vertical ruling is considered between adjacent runs when its x coordinate lies between their boxes (0.25 pt tolerance) and its y span intersects the visual line. Such a ruling forces a cell split; the existing gap threshold is used when no ruling is between the runs.
- **Suspect text:** warn, but do not alter text, for Arabic ranges U+0600–06FF, U+0750–077F, U+08A0–08FF, U+FB50–FDFF, U+FE70–FEFF; Greek U+0370–03FF and U+1F00–1FFF; disallowed C0 controls; U+FFFD; Private Use; or non-ASCII text when `FontIdentity.has_tounicode` is false. The warning reason is `text-layer-suspect` and the message contains `possible misread`.
- **Hidden overlap:** identify candidates only when baseline y differs by less than 1 pt and horizontal overlap is at least 50% of the narrower run. Each page is rendered once at 300 DPI. For each candidate character, the union of overlapping run boxes is removed from its box; pixels darker than gray level 128 count as ink. A character is inked at 3% or more dark pixels. A candidate is hidden only when fewer than half of characters with measurable exclusive area are inked. Fully covered fake-bold duplicates have no voting characters and are retained. Render failure or no measurable exclusive area retains the run and records `hidden_text_unverified`. Confirmed drops are recorded as `hidden text ignored: TEXT (page N, box ...)`.

## Tests and evidence

`dh-part1::hidden` contains synthetic tests for a hidden run beside visible text, a fully covered fake-bold duplicate, and partial overlap. `dh-part1/tests/extraction.rs` contains designated acceptance coverage for pages 1, 3 and 5 of `PDF_tests/01.pdf`, including exact visible values, no `Value` fragments, Method/Unit separation, suspect Farsi warnings, and exactly four page-1 `Value` drops. `.github/workflows/parser-evidence.yml` runs the PDFium-dependent evidence test on Linux x64 and Windows x64 and uploads page cell TSVs and per-character ink-ratio TSVs.

The checked-in page-1 baseline remains PDFium-derived regression evidence, not independent ground truth. On Linux ARM64 the repository currently lacks `vendor/pdfium/linux-arm64/libpdfium.so`, so live PDFium extraction/render acceptance is unverified locally. Synthetic hidden-probe tests and focused compilation/clippy run locally; the real-sample acceptance and ink-ratio tables require the designated CI workflow. No PDFium binary is committed by this stage.
