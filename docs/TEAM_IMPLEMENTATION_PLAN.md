

### P1d — Hidden text object repair (5 December 2026)

P1d continues on `fix/p1c-hidden-text-repair`. `pdfium-render 0.9.6` exposes the owning PDFium text object through `PdfPageTextChar::text_object()`. The adapter now groups characters by that object (using its text and bounds as the stable exposed key), so non-contiguous text-page indices cannot fragment one hidden `Value` object. Hidden decisions remain whole-run decisions with the existing baseline, overlap, 3% ink, gray-level 128 and voting thresholds; no assumed glyph widths or partial deletion was added. An environment-gated diagnostic prints the page-1 x=235–280 character/object data, run boxes and candidate reasons on supported PDFium platforms. Strict sample acceptance and baseline regeneration are separate gates; the provisional baselines are not regenerated until strict acceptance passes.
