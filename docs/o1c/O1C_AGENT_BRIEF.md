# Document Harvester — Stage O1c Agent Brief

Repo: https://github.com/SMozaff/Document-Harvester
Context source: Open Context item 6b0d423013a162c9537a1def (30 Nov 2026)
Branch to create: `stage/o1c-ocr-binding-evidence`
PR type: DRAFT only.
Executor: Open Code (coding agent). Owner decisions below are FINAL for this run (1 Dec 2026).

---

# PART 1 — AGENT PROMPT

## Role
You are a senior Rust / CI / native-build engineer. Your job is to produce **verifiable evidence** about OCR binding candidates for Document Harvester. You are NOT choosing the product architecture. You do not record decision D27 unless the acceptance gate in Part 2 is fully met with real workflow evidence.

## Mission
Close the evidence gaps left by O1b (PR #70, commit `0f1a7156243280b8a7d9e026d8861fbddcb1ae95`):
1. The OCR workflow's aggregate step loses results.
2. Windows x64 self-built candidates fail native configuration.
3. No candidate has been proven on both required platforms with identical checks.

## Product facts (do not violate)
- Offline desktop app, Rust workspace, Slint 1.19.0. Required platforms: **Windows x64 and Linux x64**. ARM64 is optional/informational only.
- D24: OCR is for Arabic-script cells with unreliable text layers and for image-only pages in a user-selected region. Offline only. Low confidence warns, never blocks. Never silent.
- D25: normalize OCR output U+064A→U+06CC, U+0643→U+06A9.
- Models and native inputs must be pinned, hash-verified, and bundled. **No install-time or runtime downloads.**
- **Owner decision:** `tesseract-rs` (0.4.3 and 0.4.2) stays REJECTED (its build script downloads unpinned inputs without hash verification). Do NOT vendor or fork it. Keep it only as documented-rejected rows.
- **Preferred direction:** `leptess 0.14.0` or `tesseract 0.15.2`, linked against Tesseract + Leptonica built from pinned, hash-verified sources (pinned vcpkg baseline on Windows; system or self-built on Linux), with all non-system libs/DLLs bundled. This is a default to be proven by evidence, not assumed: inspect each crate's build script before relying on it.
- **Water cell / unreadable Farsi:** if the PDF text layer is broken or unreadable (it is, for all Farsi in the owner's sample PDFs), the expected behavior is to OCR the visible Farsi from the page image. Never keep garbled text-layer output as the result.

## Hard rules
1. Verify current `origin/main` and the state of PR #69/#70 before acting. Do not infer PR state from ancestry alone.
2. Work only on the branch above. Draft PR. **Never** push to main, force-push, merge, or mark ready.
3. Scope: `.github/workflows/ocr-spike.yml`, OCR spike crate (`dh-ocr-spike`), native build scripts, pinned-input manifests, `docs/OCR_BINDING_SPIKE.md`, `docs/DEPENDENCIES.md`, `docs/TEAM_IMPLEMENTATION_PLAN.md`. Nothing else.
4. Do NOT touch: `dh-mvp` (locked), Stage 3 extraction/fixtures, parser, writer, UI, dormant components, release packaging.
5. Never claim a result without exact command output or a workflow run URL. Mark anything not run as **NOT RUN**. Never infer runtime success from compilation.
6. A green workflow conclusion is not candidate acceptance. Report per-candidate, per-platform outcomes.
7. Do not invent Persian ground truth. Use ONLY the owner-confirmed values in Part 3. Any field not listed there is **PENDING OWNER GROUND TRUTH** — do not assert it.
8. Pin every new action by commit SHA, every download by URL + SHA-256. If a hash cannot be obtained from a trustworthy source, stop and report.
9. If an essential fact is missing, ask. Do not guess.
10. Follow the task's testing requirement; don't claim tests you didn't run.

## Preflight (report results before changing anything)
- `git fetch`; record `origin/main` SHA.
- Confirm PR #69 and #70 state (merged/open) via GitHub.
- Confirm `0f1a715…` is on main or state where it is.
- List the current `ocr-spike.yml` matrix (platform × candidate × mode) and the artifact names it uploads.
- Download and list actual artifacts of run `46476053601`. State how many existed vs. how many rows the summary showed.

## Work packages

### WP1 — Fix artifact aggregation
- Give every matrix cell a unique artifact name (e.g. `ocr-result-<os>-<arch>-<candidate>-<mode>`) and a uniquely named result file.
- In the aggregate job, download without `merge-multiple` collisions (use `pattern:` + per-artifact directories).
- Define the **expected matrix** explicitly in the workflow (or a manifest file). The aggregate job must **fail** if any expected combination has no result, and must include rejected/not-applicable combinations as explicit rows with reason.
- Output: a summary table in `$GITHUB_STEP_SUMMARY` plus an uploaded `ocr-summary.json`.
- Acceptance: a run whose summary row count equals the expected matrix count, with each row traceable to its artifact.

### WP2 — Windows x64 native build diagnosis
- Read the exact build scripts of `leptess 0.14.0`, `tesseract 0.15.2` (and the leptonica/tesseract `-sys` crates they use). State what each needs: pkg-config, vcpkg, CMake, env vars.
- Evaluate a **pinned vcpkg manifest** (baseline commit pinned, triplet `x64-windows` or `x64-windows-static-md` — compare and justify) for Leptonica + Tesseract. Binary caching must not break pinning. Do not assume one crate's integration applies to the other.
- Fix PkgConfig/Leptonica discovery (e.g. `PKG_CONFIG_PATH`, `VCPKG_ROOT`, `VCPKGRS_TRIPLET`, `pkgconf` from a pinned source). Document the exact cause for each failure.
- Prove on a clean `windows-latest` runner with **no machine-installed** Tesseract/Leptonica: build, then run the probe with explicit tessdata path.
- Run `dumpbin /dependents` on the produced binary; list every non-system DLL; if dynamic, copy them next to the binary and re-run the probe from a directory without the vcpkg tree on PATH.
- If a candidate cannot be made to build, record the exact error and mark FAILED. Do not hide it.

### WP3 — Linux x64 parity
- Same candidate/configuration, same fixtures, same assertions as Windows.
- Offline proof: run the probe with network access blocked (e.g. `unshare -n` or equivalent) and the explicit tessdata path; show it succeeds.
- Inventory runtime dependencies (`ldd`) and state what would need bundling for a .deb/AppImage.

### WP4 — Fixture assertions
- Reuse the PDFium-rendered OCR fixtures from O1b.
- Source PDFs are the owner's two oil-analysis reports (Lab ID 65040196, 65040200, page 1). Check whether they exist in the repo. If not, STOP and ask the owner to supply them and to say whether they may be committed as fixtures (they contain customer names). Do not fabricate substitute images.
- Render page 1 via PDFium (300 dpi), crop the regions listed in Part 3, OCR each with `fas` (Persian) tessdata, apply D25 normalization, then compare with the Part 3 expected strings (also D25-normalized).
- Per field report: exact-match PASS/FAIL, character error rate, mean confidence, and warn/no-warn. Thresholds are not decided: report them, do not invent pass limits beyond exact-match for short fields. Long paragraphs: report CER and a diff; mark exact-match result separately.
- Report confidence values and whether the low-confidence path warns.
- Record elapsed time and peak memory per probe if cheaply available (informational).

### WP5 — Docs
Update `docs/OCR_BINDING_SPIKE.md`, `docs/DEPENDENCIES.md`, `docs/TEAM_IMPLEMENTATION_PLAN.md` with: the results matrix, run URLs, exact failure causes, pinned inputs with hashes, and the D27 gate status. D27 stays **OPEN** unless the gate below passes.

## D27 acceptance gate (all required, same configuration)
- [ ] Builds on Windows x64 clean runner, no pre-installed Tesseract/Leptonica
- [ ] Builds on Linux x64
- [ ] Runs offline on both with explicit pinned tessdata
- [ ] All native inputs pinned and hash-verified; no runtime/build-time unpinned downloads
- [ ] Non-system DLLs/shared libs inventoried and bundlable
- [ ] Strict fixture assertions pass on both (owner-verified values only)
- [ ] Per-matrix results retained and shown in the summary
If any box is unchecked: do **not** record D27. Report which box and why.

## Stop and ask if
- Owner approval is needed (vendored `tesseract-rs`, changing acceptance platforms).
- A hash can't be verified from a trustworthy source.
- Required work falls outside the scope list.
- Ground truth is needed to proceed with an assertion.

## Final report format
1. Preflight facts (SHAs, PR states)
2. Matrix table: platform × candidate × mode → BUILD / RUN / OFFLINE / FIXTURE (PASS / FAIL / NOT RUN / N/A + run URL)
3. Root cause for each failure
4. Dependency inventory (Windows + Linux)
5. D27 gate checklist with evidence
6. Files changed, branch, commit SHA, draft PR URL
7. Open items needing the owner
No summaries of effort. Evidence only.

---

# PART 2 — MANIFEST

## A. Expected result matrix (initial; agent may refine, must keep explicit)
| Platform | Candidate | Mode | Expected handling |
|---|---|---|---|
| linux-x64 | leptess 0.14.0 | system-package | build+run |
| linux-x64 | tesseract 0.15.2 | system-package | build+run |
| linux-x64 | leptess 0.14.0 | self-built (pinned) | build+run |
| linux-x64 | tesseract 0.15.2 | self-built (pinned) | build+run |
| windows-x64 | leptess 0.14.0 | vcpkg-pinned | build+run (WP2) |
| windows-x64 | tesseract 0.15.2 | vcpkg-pinned | build+run (WP2) |
| windows-x64 | any | system-package | N/A (explicit row) |
| windows-x64 | tesseract-rs 0.4.3 / 0.4.2 | any | REJECTED (unpinned downloads) |
| linux-x64 | tesseract-rs 0.4.3 / 0.4.2 | any | REJECTED (owner decision) |
| linux-arm64 | leptess, tesseract | system-package | informational |

## B. Files in scope
- `.github/workflows/ocr-spike.yml`
- OCR spike crate `dh-ocr-spike` (and its scripts/manifests)
- pinned-input manifest (URLs + SHA-256 for tessdata, vcpkg baseline, tools)
- `docs/OCR_BINDING_SPIKE.md`, `docs/DEPENDENCIES.md`, `docs/TEAM_IMPLEMENTATION_PLAN.md`

## C. Out of scope
`dh-mvp`, parser cleanup, writer, UI/Review popup, viewer hotkeys, MSI/.deb/AppImage packaging, O2–O7, Stage 3 fixtures.

## D. Required deliverables
- Draft PR from `stage/o1c-ocr-binding-evidence`
- Workflow run URL(s) at the exact PR head SHA
- `ocr-summary.json` artifact with the full matrix
- Updated docs with D27 gate checklist
- Final report in the Part 1 format

## E. Owner decisions (resolved 1 Dec 2026)
1. Persian ground truth confirmed — see Part 3. Pages 2–10 of report 65040200 are NOT covered; do not assert on them.
2. Unreadable text layer → OCR the visible Farsi word.
3. `tesseract-rs` is not vendored; stays rejected. Use `leptess` / `tesseract` with pinned native builds.

Still open: acceptance thresholds for OCR accuracy (report values only).

## F. Follow-on (not for this agent run)
O2 image acquisition/preprocessing in `dh-part2` (300 dpi PdfiumRenderer render, ruling-line removal, deskew for image-only pages only) — only after D27 is recorded.

---

# PART 3 — OWNER-CONFIRMED GROUND TRUTH (page 1 of each report)

Printed text uses Arabic ي/ك in places. Compare AFTER D25 normalization (U+064A→U+06CC, U+0643→U+06A9) applied to both OCR output and expected strings. Strings below are as transcribed and confirmed by the owner (1 Dec 2026).

## Report Lab ID 65040196
- Customer Name: صنعتی معدنی عمرانی تاشک کانساران یزد-آنومالی
- Device Name: بیل مکانیکی
- Device Producer: کوماتسو
- SamplePort: موتور
- JobProject: آنومالی شمالی
- Water (Crackle Test), all four columns: منفی
- Advice: ادامه کار روغن و دستگاه فعلا مانعی نداشته ولی دستگاه تحت مراقبت باشد. دلیل غیرعادی بودن حجم سرریز بررسی شود.
- Observation: براساس مشاهده نتایج تستهای انجام شده بروی نمونه روغن ارسالی ،میزان کیفیت ، گرانروی روغن و میزان آلاینده ها قابل قبول ولی میزان عنصر سرب کمی بالاتر از حد قابل قبول می باشد. حجم سرریز روغن بالا بوده که این موضوع دقت ارزیابی را تحت تاثیر قرار خواهد داد.

## Report Lab ID 65040200
- Customer Name: صنعتی معدنی شهداب یزد-معدن سه چاهون
- Device Name: بیل مکانیکی
- Device Producer: کوماتسو
- SamplePort: موتور
- JobProject: معدن سه چاهون
- Oil Producer: کوماتسو
- Oil Name: (blank — must remain blank, no OCR hallucination)
- Water (Crackle Test), all four columns: منفی
- Advice: با توجه به نتایج آزمایش ادامه کار روغن و دستگاه بلامانع است.
- Observation: با توجه به نتایج آزمایشهای انجام شده ، میزان مواد افزودنی ، عناصر و مواد آلاینده ( سیلیسیوم ، آب ، خنک کننده) ، عناصر فرسایشی و همچنین گرانروی روغن در محدوده قابل قبول قرار دارند

## Notes
- The PDF text layer for all Farsi above is garbled (e.g. Water extracts as ‘ن’/‘نم’). It must NOT be used as the oracle. The oracle is the strings above.
- Latin/numeric table cells are readable from the text layer and are out of scope for OCR assertions.
- The blank Oil Name cell must produce no OCR text (empty-region handling check).

---

# PART 4 — OPEN CODE RUN INSTRUCTIONS
1. Read this whole file first. Restate the mission and the D27 gate in your own words before editing.
2. Do the Preflight and post its results before any change.
3. Commit per work package (WP1…WP5) with clear messages; push only to `stage/o1c-ocr-binding-evidence`; open a DRAFT PR.
4. After each workflow run, record the run URL and the per-cell outcomes; do not summarize green as pass.
5. If blocked (missing PDFs, unverifiable hash, scope breach), stop and report exactly what is needed.
6. Finish with the Part 1 final report.
