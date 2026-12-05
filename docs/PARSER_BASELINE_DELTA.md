# Provisional parser baseline delta

## Gate, contradiction, and source

The pre-regeneration checked-in baselines were not current extractor output. The
owner-baseline test `owner_pdf_baselines_match_provisional_pdfium_output`
failed on the supported-platform Rust CI run
[47493707635](https://github.com/SMozaff/Document-Harvester/actions/runs/47493707635)
on Ubuntu x64, Windows x64, and ARM64. The failure occurred at the baseline
comparison after extraction; the unchanged strict hidden-text acceptance test
passed.

`crates/dh-part1/src/text.rs:123` applies `filter_control_text` to each
PDFium character, and the filtered value is stored in `ObservedChar.text` and
then used to construct `PageTextExtraction.runs`. At
`crates/dh-part1/tests/extraction.rs:127`, `serialize_page_text` serializes
`extraction.runs`, so the serialized output is the cleaned pipeline output.
The old fixtures nevertheless contained raw U+001F characters and hidden
`Value` cell text. They were stale provisional artifacts, not output from the
current serializer.

The designated regeneration ran only after unchanged strict acceptance passed,
using `DH_UPDATE_EXTRACTION_BASELINE=1`, on both supported platforms in
[workflow 47494198385](https://github.com/SMozaff/Document-Harvester/actions/runs/47494198385).
The owner-baseline regeneration test and strict acceptance passed on Ubuntu
x64 and Windows x64. The regenerated Linux and Windows files are byte-for-byte
identical.

## Before and after bytes, lines, and hashes

| Fixture | Before bytes | After bytes | Byte delta | Before lines | After lines | Line delta | Regenerated SHA-256 |
|---|---:|---:|---:|---:|---:|---:|---|
| `01.baseline` | 3,057,508 | 2,575,908 | -481,600 | 9,439 | 7,834 | -1,605 | `0e996674c01101fedee23ab1c6a5eeb2ff769298c566379758294b786111dd09` |
| `02.baseline` | 3,346,492 | 1,763,748 | -1,582,744 | 11,455 | 7,197 | -4,258 | `7d03c1282cebaa379e97fc432376a71ad45f0e349692846c12e23e34ffad5a7e` |
| `03.baseline` | 2,464,786 | 1,560,889 | -903,897 | 8,052 | 5,503 | -2,549 | `77f6e2108607d268322afccc42681eb848868ef067b6af1628ee653d818203a7` |
| **Total** | **8,868,786** | **5,900,545** | **-2,968,241** | **28,946** | **20,534** | **-8,412** | — |

The Windows regenerated hashes were identical to the Linux hashes for all
three fixtures. The checked-in files in this commit are those regenerated
bytes.

## Category totals

Counts below compare the old checked-in text with the regenerated text. The
run and record counts are included to make the large provisional-fixture
change auditable; they are not independent ground truth.

| Category | `01.pdf` | `02.pdf` | `03.pdf` | Total |
|---|---:|---:|---:|---:|
| Removed U+001F control characters | 390 | 544 | 380 | **1,314** |
| Removed hidden `Value` occurrences from serialized cell text | 4 | 7 | 5 | **16** |
| Removed generated spaces/newlines | 0 / 0 | 0 / 0 | 0 / 0 | **0 / 0** |
| RUN records before → after | 6,667 → 5,684 | 6,962 → 3,410 | 5,246 → 3,250 | **18,875 → 12,344** |
| WARNING records before → after | 1,553 → 835 | 2,486 → 1,203 | 1,549 → 730 | **5,588 → 2,768** |
| BLOCK records before → after | 31 → 44 | 32 → 47 | 21 → 30 | **84 → 121** |
| CELL records before → after | 1,182 → 1,265 | 1,968 → 2,530 | 1,231 → 1,488 | **4,381 → 5,283** |
| RUN line additions / removals in unified diff | 2,052 / 3,035 | 657 / 4,209 | 896 / 2,892 | **3,605 / 10,136** |
| Same-run-ID text changes | 3,327 | 2,403 | 2,108 | **7,838** |

The regenerated output contains zero U+001F characters and zero `Value`
occurrences. The old `Value` counts are the hidden cell-text occurrences
that the current whole-run hidden cleanup removes; they are not partial
character deletions. No generated spaces or newlines were introduced or
removed by serialization. The run-count changes reflect whole-run cleanup and
current reconstruction; the same-run-ID text changes are reported rather than
silently classified as unrelated changes.

“Anything else” is zero unexplained content: the remaining byte and line delta
is accounted for by the listed control removal, whole-run hidden `Value`
removal, and the resulting run/reconstruction record changes. No thresholds,
strict assertions, or expected acceptance values were changed.

## Remaining owner question

Water remains a known fragile measurement at the unchanged production 300 DPI
value of approximately 2.79%, close to the 3% whole-run threshold. It passed
unchanged strict acceptance on both supported platforms, but the owner should
confirm whether this measured margin is acceptable before treating the
provisional baseline and Water behavior as final.
