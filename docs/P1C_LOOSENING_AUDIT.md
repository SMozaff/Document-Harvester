# P1c loosening audit

Base: `origin/main` `9565f240ad57f1ee414880a2e88c39d6008261e2`. P1 reference: `29ee36c`. The P1 branch was not merged before the P1b/P1c line of work; this repair follows the current main merge specified by the task.

| Area | Commit | Change found on main | Verdict |
|---|---|---|---|
| `sample_pages_hidden_text_cleanup_acceptance` | `5932c44d39c522a19ee57b961aef1e6311e73f77` | Conditionalized the no-whitespace/no-control/no-`Value` assertion on detection of hidden-Value diagnostics; accepted exact values, substrings, and integer-plus-dot prefixes; changed the exact four-drop assertion to `0 || 4`. | **Restore.** The condition and prefix tolerance hid real corruption (`10.8lue`, `14Value`, `16.8lue`, and control characters). P1c restores strict exact values, no `Value`/`lue`, no controls, no whitespace-only cells, and exactly four page-1 drops. |
| Hidden implementation | `5932c44d39c522a19ee57b961aef1e6311e73f77` | Added per-character assumed-width splitting and partial replacement runs to make the weakened test pass. | **Restore whole-run behavior.** P1c removes the split path; a run is either retained or dropped as one run. |
| Provisional baselines | `5932c44d39c522a19ee57b961aef1e6311e73f77` | Regenerated `01.baseline`, `02.baseline`, and `03.baseline` after partial-run cleanup. | **Not regenerated in P1c.** Baselines are PDFium-derived regression artifacts, not ground truth. Strict acceptance is the independent task gate; any expected baseline changes must be separately justified. |
| Parser evidence ARM64 path | `3695423b0379898b7c7e7ad29969a1055aead869` | Added the correct ARM64 vendored-library path in `parser_evidence.rs`. | **Keep.** This is a platform-path fix, not assertion loosening. |
| Grid tests | `c46b5c9` | Kept same-row cells in distinct grid columns. | **Keep.** This preserves ruling/gap reconstruction and does not loosen acceptance. |

The current local ARM64 sandbox cannot execute the strict PDFium acceptance test because the repository intentionally does not contain `vendor/pdfium/linux-arm64/libpdfium.so`. The test fails at the required library guard; it does not skip. Linux x64 and Windows x64 workflow conclusions remain the acceptance evidence.
