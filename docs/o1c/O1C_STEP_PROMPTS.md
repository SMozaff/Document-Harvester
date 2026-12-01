# Document Harvester — O1c Step-by-Step Prompts for Open Code

How to use: start a fresh agent session per step. Paste the SHARED PREAMBLE, then the step prompt. Do not start the next step until the previous report is reviewed. Also give the agent `O1c_agent_brief.md` (Part 3 has the ground truth).

Order: STEP 0 → 1 → 2 → 3 → 4 → 5 → 6.

---

## SHARED PREAMBLE (paste at the top of every step)

You are a senior Rust / CI / native-build engineer working on https://github.com/SMozaff/Document-Harvester (offline Slint desktop app that extracts PDF tables to Excel). Required platforms: Windows x64 and Linux x64. ARM64 is informational only.

Rules:
- Branch: `stage/o1c-ocr-binding-evidence` (create from current `origin/main` in Step 0; reuse afterwards). Push only to this branch. Open/keep a DRAFT PR. Never push to main, force-push, merge, or mark ready.
- Scope: `.github/workflows/ocr-spike.yml`, crate `dh-ocr-spike`, native build scripts, pinned-input manifests, `docs/OCR_BINDING_SPIKE.md`, `docs/DEPENDENCIES.md`, `docs/TEAM_IMPLEMENTATION_PLAN.md`. Do NOT touch `dh-mvp`, parser, writer, UI, Stage 3 fixtures, release packaging.
- Offline rule: models and native inputs are pinned (URL + SHA-256) and bundled. No install-time or runtime downloads. `tesseract-rs` stays REJECTED; do not vendor or fork it.
- Evidence rule: never claim a result without exact command output or a workflow run URL. Write NOT RUN for anything not run. A green workflow is not candidate acceptance.
- Do not invent Persian ground truth; use only `O1c_agent_brief.md` Part 3.
- D27 is NOT recorded by you unless the full gate in the brief passes with real evidence.
- If an essential fact is missing or a hash can't be verified, STOP and ask.
- End every step with the report format given in that step. No effort summaries.

---

## STEP 0 — Preflight (read-only, no code changes)

Goal: establish facts before touching anything.

Do:
1. `git fetch --all`; record `origin/main` SHA.
2. Using GitHub, record state of PR #69 and PR #70 (open/merged, head SHA). Check whether commit `0f1a7156243280b8a7d9e026d8861fbddcb1ae95` is on main; state exactly where it is.
3. Create branch `stage/o1c-ocr-binding-evidence` from current `origin/main` (do not push yet).
4. Read `.github/workflows/ocr-spike.yml`. List the matrix: platform × candidate × mode, every artifact name uploaded, and how the aggregate job downloads them.
5. Download the artifacts of run 46476053601 and list them. State how many artifacts existed vs how many result rows the summary showed.
6. Check whether the two owner PDFs (Lab ID 65040196 and 65040200) exist in the repo. If not, say so.
7. Read `docs/OCR_BINDING_SPIKE.md`.

Report: bullet list of facts with SHAs, URLs and counts. Flag anything contradicting the brief. No changes made.

---

## STEP 1 — Fix artifact aggregation (WP1)

Goal: every matrix result is uniquely retained and the summary fails if any expected combination is missing.

Do:
1. Give each matrix cell a unique artifact name: `ocr-result-<os>-<arch>-<candidate>-<mode>` and a unique result filename.
2. Replace `merge-multiple` flattening in the aggregate job: download with `pattern: ocr-result-*` into per-artifact directories.
3. Define the EXPECTED matrix explicitly (in the workflow or a checked-in manifest file), including rows for: windows system-package = N/A, `tesseract-rs` 0.4.3/0.4.2 = REJECTED, ARM64 = informational.
4. Aggregate job must FAIL when an expected non-N/A, non-REJECTED combination has no result file. N/A and REJECTED rows appear as explicit rows with reasons.
5. Output a table to `$GITHUB_STEP_SUMMARY` and upload `ocr-summary.json`.
6. Keep `continue-on-error` on candidate jobs if needed, but the aggregate must still report each cell's own outcome.
7. Pin any new/changed action by commit SHA.
8. Push to the branch, open a DRAFT PR, trigger the workflow, wait for it to finish.

Acceptance: summary row count equals expected matrix count; each row links to its artifact.

Report: workflow run URL, expected vs actual row count, the summary table, files changed, commit SHA. If it fails, give the exact error.

---

## STEP 2 — Windows x64 native build diagnosis (WP2)

Goal: understand and fix why Windows self-built candidates fail (`Could NOT find PkgConfig` / `Leptonica`), proving a clean-runner build with no machine-installed Tesseract/Leptonica.

Do:
1. Read the exact build scripts of `leptess 0.14.0`, `tesseract 0.15.2` and their `-sys` crates (leptonica-sys, tesseract-sys). For each, record what it needs: pkg-config, vcpkg, CMake, environment variables, link mode (static/dynamic). Do not assume one crate's integration applies to the other.
2. Evaluate a pinned vcpkg manifest (pin the baseline commit) for leptonica + tesseract. Compare triplets `x64-windows` and `x64-windows-static-md`; recommend one with reasons. Binary caching must not break pinning.
3. Fix discovery (e.g. `VCPKG_ROOT`, `VCPKGRS_TRIPLET`, `PKG_CONFIG_PATH`, pinned pkgconf source). Record the exact cause of each earlier failure.
4. On a clean `windows-latest` runner, build each viable candidate and run the probe with an explicit pinned tessdata path. Confirm no Tesseract/Leptonica is pre-installed on the runner (print `where` / registry evidence).
5. Run `dumpbin /dependents` on the built binary. List every non-system DLL. If dynamic: copy them next to the binary and re-run the probe from a directory with no vcpkg tree on PATH.
6. If a candidate cannot be made to build, mark FAILED with the exact error. Do not hide it.
7. Pin everything with SHA / SHA-256. Push, run the workflow, link the runs.

Report: per candidate — build result, probe result, dependency list, root cause of earlier failures, run URLs, commit SHA.

---

## STEP 3 — Linux x64 parity and offline proof (WP3)

Goal: same configuration, same fixtures, on Linux x64, proven offline.

Do:
1. Build the same candidates/configuration as Windows (self-built pinned plus system-package for comparison).
2. Run the probe with network access blocked (`unshare -n` or equivalent) and an explicit tessdata path. Show command and output.
3. Run `ldd` on the binary; list shared libs that would need bundling for .deb/AppImage.
4. Confirm no download occurs during build or run (show evidence, e.g. network-blocked build of the pinned-source path where feasible, or logs).
5. Push, run workflow, link runs.

Report: per candidate — build, offline run, `ldd` list, run URLs.

---

## STEP 4 — Fixture assertions with owner ground truth (WP4)

Goal: strict, identical OCR assertions on both platforms using the owner-confirmed strings.

Do:
1. Locate the two PDFs (Lab ID 65040196, 65040200). If absent from the repo, STOP and ask the owner to supply them and to confirm whether they may be committed as fixtures (they contain customer names).
2. Render page 1 with PDFium at 300 dpi. Crop the regions: Customer Name, Device Name/Producer/SamplePort/JobProject, Oil Producer, Oil Name (blank), Water cells, Advice, Observation. Document crop coordinates in a checked-in file.
3. OCR each crop with Persian (`fas`) pinned tessdata. Apply D25 normalization (U+064A→U+06CC, U+0643→U+06A9) to OCR output and to expected strings from brief Part 3.
4. Per field report: exact-match PASS/FAIL, character error rate, mean confidence, warn/no-warn. Blank Oil Name must produce empty output. Water must come from OCR, never from the garbled text layer.
5. Do not invent pass thresholds beyond exact match on short fields; report CER for long paragraphs.
6. Run on Linux x64 and Windows x64 in CI. Link runs.

Report: field-by-field table per platform, differences between platforms, run URLs.

---

## STEP 5 — Docs and D27 gate review (WP5)

Goal: record evidence; decide whether D27 can be recorded.

Do:
1. Update `docs/OCR_BINDING_SPIKE.md`, `docs/DEPENDENCIES.md`, `docs/TEAM_IMPLEMENTATION_PLAN.md` with: results matrix, run URLs, exact failure causes, pinned inputs with hashes, dependency inventories (Windows + Linux).
2. Fill the D27 checklist with a link or output for each item:
   - Windows x64 clean-runner build
   - Linux x64 build
   - Offline run on both with pinned tessdata
   - All inputs pinned and hash-verified, no unpinned downloads
   - Non-system DLLs/libs inventoried and bundlable
   - Strict fixture assertions pass on both
   - Per-matrix results retained in summary
3. If every box is checked for ONE configuration, propose the D27 text (binding, version, configuration) but leave the final recording to the owner. Otherwise leave D27 OPEN and state which box failed and why.

Report: checklist with evidence links, files changed, commit SHA, draft PR URL.

---

## STEP 6 — Final report

Produce the final report: (1) preflight facts, (2) matrix PLATFORM × CANDIDATE × MODE → BUILD / RUN / OFFLINE / FIXTURE with PASS / FAIL / NOT RUN / N/A and run URLs, (3) root cause per failure, (4) dependency inventories, (5) D27 gate checklist, (6) files changed, branch, head SHA, draft PR URL, (7) items needing the owner. Evidence only.
