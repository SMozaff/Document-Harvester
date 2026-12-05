# Provisional parser baseline delta

## Gate and source

Baselines were regenerated after the unchanged
`sample_pages_hidden_text_cleanup_acceptance` test passed on both supported
platforms in [parser-evidence workflow 47489800684](https://github.com/SMozaff/Document-Harvester/actions/runs/47489800684).
The regenerated artifacts were produced on Linux x64 and Windows x64 in
[workflow 47489971500](https://github.com/SMozaff/Document-Harvester/actions/runs/47489971500).
The platform artifacts had identical SHA-256 hashes for all three fixtures,
and each matched the checked-in baseline exactly.

## Category totals

| Category | 01.pdf | 02.pdf | 03.pdf | Total |
|---|---:|---:|---:|---:|
| Run additions | 0 | 0 | 0 | 0 |
| Run removals | 0 | 0 | 0 | 0 |
| Run text changes | 0 | 0 | 0 | 0 |
| Bounding-box changes | 0 | 0 | 0 | 0 |
| Font/style changes | 0 | 0 | 0 | 0 |
| Reconstruction cell changes | 0 | 0 | 0 | 0 |
| Diagnostic/warning changes | 0 | 0 | 0 | 0 |

“Anything else” is zero: `01.baseline`, `02.baseline`, and `03.baseline`
were byte-identical before and after regeneration. No baseline file content
is changed by this commit. Baselines remain PDFium-derived regression
fixtures, not independent ground truth.
