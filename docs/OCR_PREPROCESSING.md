# O2 OCR image acquisition and preprocessing

## Scope and base

This document records the O2 implementation on branch `stage/o2-image-preprocessing`, based on O1d commit `b6a1dca1a98dfb43acd650156ddf1fdaf9e35de8`. The implementation is intentionally limited to acquisition and preprocessing; it does not finalize OCR backend integration, table reconstruction, warning plumbing, Water handling, or release packaging.

## Implemented behavior

`crates/dh-part2/src/image.rs` renders through the existing `PageRenderer`/bundled PDFium path. It computes 300-DPI dimensions from PDF points, maps lower-left PDF `BBox` coordinates to top-left rendered-pixel coordinates, clamps a region plus margin to the page box, converts RGBA to grayscale, adds a white border, and emits PNG bytes. A configurable memory cap reduces the render DPI and records an `ocr_dpi_reduced:<dpi>` warning in the returned `PageImage`.

Ruling-line removal detects dark horizontal and vertical runs at a kernel corresponding to approximately 40 pixels at 300 DPI. A perpendicular-run guard preserves glyph strokes that cross a rule. Deskew and Otsu binarization are exposed through explicit image-only entry points and are not applied by ordinary digital-page/cell acquisition.

## Synthetic evidence

The `dh-part2` image module has seven focused tests covering RGBA-buffer validation, white padding, bimodal Otsu separation, edge and interior rules, a glyph crossing a ruling line, and a skewed text-like stroke with sub-threshold noise. Focused command and result:

```text
cargo fmt --all && cargo test -p dh-part2 image --lib
7 passed; 0 failed
```

These are deterministic behavior tests, not OCR accuracy evidence. The skew test asserts that deskew produces a rotated result retaining dark text pixels; the noise pixels are below the dark threshold and are not promoted by deskew.

## Not yet verified in O2

The ignored real-engine test over the 11 fixture crops, exact seven-cell assertions, four Water-cell report-only results, baseline unprocessed count, whole-table PSM 6 versus PSM 11 word-box/text comparison, and Linux/Windows OCR-preprocessing CI job are not yet present on this branch. Consequently, there is no O2 before/after OCR count and no CI URL/result to claim. Those remain explicit follow-up work rather than inferred acceptance.

The `PageRenderer` interface does not expose image-only diagnostics, so the implementation uses explicit `page_with_renderer_image_only` and `preprocess_image_only` entry points. Callers must pass the image-only classification from Part 1; normal acquisition remains unbinarized and un-deskewed.

## Limitations and questions

The current rule detector is deterministic and conservative but has no independent fixture-level precision/recall measurement. The covariance deskew is intended for small skew angles and returns the source unchanged for near-horizontal or extreme orientations. Memory reduction is based on the rendered grayscale pixel budget and records the effective DPI, but the final OCR/engine memory footprint is not measured. Real-engine OCR counts, fixture crop provenance, and cross-platform CI evidence must be added before O2 can be marked complete.
