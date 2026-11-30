

### Final O1c dependency evidence — run 46495590440
The final corrected run compiled and executed both Windows vcpkg candidates with `x64-windows-static-md`. `llvm-readobj --needed-libs` found no Tesseract or Leptonica DLL imports in either executable; only Windows system/API-set libraries and the MSVC runtime (`MSVCP140.dll`, `VCRUNTIME140.dll`, `VCRUNTIME140_1.dll`) were required. Linux x64 system probes passed at 5/11 exact draft matches, while Linux x64 self-built probes still fail in `leptonica-sys` bindgen on Leptonica's `atomic_int` declaration. No OCR binding is adopted and D27 remains open.
