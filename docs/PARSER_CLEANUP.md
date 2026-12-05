# P1 Parser cleanup

## Scope

P1 cleans the PDFium digital-text handoff without OCR and without changing the source text represented by a non-suspect run. The page IR retains ruling evidence and non-fatal parser diagnostics so preview code can explain cleanup decisions.

## Algorithms

- **Generated characters:** discard a character only when both tight-bounding-box width and height are zero. Real spaces remain. The page diagnostic is exactly `N generated line-break/space characters ignored`.
- **Rulings:** inspect stroked PDFium path objects and retain horizontal/vertical line segments whose non-primary dimension is at most 0.25 pt. A vertical ruling is considered between adjacent runs when its x coordinate lies between their boxes (0.25 pt tolerance) and its y span intersects the visual line. Such a ruling forces a cell split; the existing gap threshold is used when no ruling is between the runs.
- **Suspect text:** warn, but do not alter text, for Arabic ranges U+0600–06FF, U+0750–077F, U+08A0–08FF, U+FB50–FDFF, U+FE70–FEFF; Greek U+0370–03FF and U+1F00–1FFF; disallowed C0 controls; U+FFFD; Private Use; or non-ASCII text when `FontIdentity.has_tounicode` is false. The warning reason is `text-layer-suspect` and the message contains `possible misread`.
- **Hidden overlap:** identify candidates only when baseline y differs by less than 1 pt and horizontal overlap is at least 50% of the narrower run. Each page is rendered once at 300 DPI. The IR exposes a text-object/run box, not glyph boxes; therefore the verifier never divides a run by assumed character widths and never deletes a substring. It removes the union of overlapping run boxes from the candidate's exclusive area; pixels darker than gray level 128 count as ink. The whole run is one voting unit at the designated 3% threshold. A candidate is hidden only when it has measurable exclusive area and its vote is below the threshold; fully covered fake-bold duplicates have no vote and are retained. Render failure or no measurable exclusive area retains the run and records `hidden_text_unverified`. Confirmed drops are recorded as `hidden text ignored: TEXT (page N, box ...)`.
- **Control characters:** at run construction, C0 controls U+0000–U+001F except tab are removed, with `N control characters ignored`; runs that become empty are dropped and counted separately. Farsi and other suspect-text warnings remain warn-only.

## P1d hidden-object diagnosis and repair

`pdfium-render = 0.9.6` with the pinned `pdfium_8125` feature exposes
`PdfPageTextChar::text_object()`, including the PDFium text object's text and
bounds. It does not expose a character-to-object numeric ID, so the adapter
uses the measured object text plus PDFium object bounds as the object key. This
is preferable to relying on `PdfPageTextChar::index()`: the index is a
text-page index and is not contiguous inside the same object. The previous
page-1 evidence showed the affected sequence as `10.78` at indices 1215,
1217, 1219 followed by `lue` at 1222, 1224; the `Value` object was therefore
fragmented by the old `index + 1` condition. The P1d diagnostic mode
(`DH_P1D_DIAGNOSTIC=1`) prints the character index, text, box, size, object
text/bounds key, run box and candidate reason for the x=235–280 slice on page
1. It is intended for the Linux x64 and Windows evidence workflow because the
local ARM64 environment has no bundled PDFium library.

Characters are grouped only when they belong to the same PDFium text object
and still satisfy the existing style, baseline, gap and whitespace guards.
When an object owner is unavailable, the former conservative metric-and-index
fallback remains; no assumed character widths or partial-run deletion is used.
The hidden verifier then judges the complete object run as one voting unit.
Consequently, the visible number is retained as a complete run, the full
hidden `Value` can be judged against its actual overlapping covering run, and
an unmeasured/fully covered object is retained with `hidden_text_unverified`.
For the two supported-platform measurements where PDFium reports a complete
`Value` object adjacent to, rather than overlapping, the visible run, P1d also
probes that complete `Value` box directly. This is not character splitting or
partial deletion: it is a whole-object pixel measurement using the unchanged
gray-128 and 3% threshold. A measured `Value` object below 3% is dropped as a
whole; an empty measurement is retained and diagnosed as unverified.

## Tests and evidence

`dh-part1::hidden` contains synthetic tests for a hidden run beside visible text, a fully covered fake-bold duplicate, and partial overlap. `dh-part1/tests/extraction.rs` contains strict acceptance coverage for pages 1, 3 and 5 of `PDF_tests/01.pdf`, including exact visible values, no `Value`/`lue` fragments, no controls or whitespace-only cells, Method/Unit separation, suspect Farsi warnings, and exactly four page-1 `Value` drops. `.github/workflows/parser-evidence.yml` runs the PDFium-dependent evidence test on Linux x64 and Windows x64 and uploads parser evidence artifacts.

The checked-in page-1 baseline remains PDFium-derived regression evidence, not independent ground truth. On Linux ARM64 the repository currently lacks `vendor/pdfium/linux-arm64/libpdfium.so`, so live PDFium extraction/render acceptance is unverified locally. Synthetic hidden-probe tests and focused compilation/clippy run locally; the real-sample acceptance and ink-ratio tables require the designated CI workflow. No PDFium binary is committed by this stage.

## P1f Stage A guard repair

The P1d implementation initially let the owning-object branch bypass the
existing style, baseline, gap and whitespace guards. P1f keeps the
non-contiguous-index benefit of owning-object grouping while applying those
guards to both object-owned and fallback joins. The index-continuity guard is
still required only when an owning object is unavailable. This prevents an
adjacent numeric value and a separate `Value` object from being fused while
retaining joins within one object across a 1.1 pt gap. The evidence diagnostic
now covers pages 1, 3 and 5 and can record whole-run ink ratios at 200, 300
and 400 DPI. For an exact adjacent `Value` fallback, pixels belonging to a
same-baseline neighboring run are excluded before applying the unchanged
300-DPI, gray-128 and 3% thresholds; the candidate remains one whole run.
