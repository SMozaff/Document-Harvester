# P1 Parser cleanup

## Scope

P1 cleans the PDFium digital-text handoff without OCR and without changing the source text represented by a non-suspect run. The page IR retains ruling evidence and non-fatal parser diagnostics so preview code can explain cleanup decisions.

## Algorithms

- **Generated characters:** discard a character only when both tight-bounding-box width and height are zero. Real spaces remain. The page diagnostic is exactly `N generated line-break/space characters ignored`.
- **Rulings:** inspect stroked PDFium path objects and retain horizontal/vertical line segments whose non-primary dimension is at most 0.25 pt. A vertical ruling is considered between adjacent runs when its x coordinate lies between their boxes (0.25 pt tolerance) and its y span intersects the visual line. Such a ruling forces a cell split; the existing gap threshold is used when no ruling is between the runs.
- **Suspect text:** warn, but do not alter text, for Arabic ranges U+0600–06FF, U+0750–077F, U+08A0–08FF, U+FB50–FDFF, U+FE70–FEFF; Greek U+0370–03FF and U+1F00–1FFF; disallowed C0 controls; U+FFFD; Private Use; or non-ASCII text when `FontIdentity.has_tounicode` is false. The warning reason is `text-layer-suspect` and the message contains `possible misread`.
- **Hidden overlap:** identify candidates only when baseline y differs by less than 1 pt and horizontal overlap is at least 50% of the narrower run. Pixel verification is intentionally conservative: the run is retained and a `hidden_text_unverified` diagnostic is emitted when the renderer cannot be used by the extraction adapter. No geometry-only deletion is permitted.

## Evidence

The checked-in page-1 baseline remains PDFium-derived regression evidence, not independent ground truth. On Linux ARM64 the repository currently lacks `vendor/pdfium/linux-arm64/libpdfium.so`, so live PDFium extraction/render acceptance is unverified locally. Core/IR/Part 1/Part 3 compilation and synthetic reconstruction tests run successfully; PDFium-dependent tests fail at the documented missing-library guard.
