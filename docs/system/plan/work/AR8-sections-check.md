# AR8 · Consistency check of the entry page's owner sections

13 December 2026, 23:04–23:10 UTC (from `date -u`). Reviewer AR8 (Haiku, high). Read-only: no probe, no build, no
cargo, no joins run. Checks were made by reading the files and by `git --no-lazy-fetch show` and `ls-tree` at the pins.

**Scope.** `docs/system/plan/README.md` as it stands in the working tree. `git status` lists that file as unmodified.
Other files in the working tree (P07, P08, P19 and RB186b) belong to other writers and were not touched.

**Question.** Do the entry page's implementation order, parallel assignments, gates, benchmarks, rejection criteria,
blocked capabilities and per-app sections agree with their sources?

**Short answer.** Mostly yes. The batch arithmetic, the gate-to-batch map, the critical path and the pins all agree
with their sources. Seven items need a fix. Two matter most: the craft-libs push timing (M3) and the unlabelled
"pass their gates" (M7).

## 1. Section table

Line numbers are in `docs/system/plan/README.md` unless a file is named.

| Section the brief names | Heading or location | Line | Exists |
|---|---|---:|---|
| Summary of state | `## At a glance` | 9 | yes |
| Terms (batch, gate, seam) | `## Terms` | 31 | yes |
| Owner decisions before batch 1 | `## Before batch 1 (owner)` | 69 | yes |
| Gates in order | `## Gates in order` | 696 | yes |
| Gate table (E0 to F5, 23 gates) | table inside `## Gates in order` | 704–708 | yes |
| Blocked capabilities | `## Blocked capabilities` | 715 | yes |
| Objections carried into gates | `## Objections carried into gates` | 737 | yes |
| Per-app changes (what each host retires) | bullet `What each host retires` inside `## Per-host changes, order and parallel work` | 757, 760 | yes |
| Implementation order | bullet `Order.` (773); bullet `Implementation order, 45 packages` (814) | 773, 814 | yes |
| Parallel assignments | bullet `Agents.` (802); bullet `Parallel pairs` (818); bullet `Work split` (829) | 802, 818, 829 | yes |
| Benchmarks | `## Benchmarks and rejection criteria` | 836 | yes |
| Rejection criteria | no separate heading; the decision rule sits under `## Benchmarks and rejection criteria` | 836–848 | yes (inline) |
| Reuse examples | no heading; bullet `Reuse beyond parity…` inside the per-host section | 827 | yes (inline) |

Sources cited by the sections, and whether each exists: `work/W8-implementation-order.md`,
`docs/decisions/0003-api4-first-kit.md` (the entry's `../../decisions/` resolves to `docs/decisions/`, so the link is
right), `work/W09-runtime.md`, `work/M2-runtime.md`, `work/B2-runtime.md`, `work/BM1-benchmarks.md`,
`work/F1-acceptance.md`, `work/AL1-adapter-lines.md`, `roadmap.md`, `docs/goals.md`, `sdk.md`, `limits.md`,
`permissions.md`, `decisions.md`, `00-spine.md`, `STATUS.md`. All exist.

## 2. Checked numbers and gate names

| Entry claim | Entry line | Source checked | Result |
|---|---:|---|---|
| 45 packages, 30 batches | 37, 814 | `work/W8-implementation-order.md:44–88` (rows 01–45) | agrees: 45 rows; batches 1–30 each used |
| Critical path of 30 packages | 814 | `work/W8-implementation-order.md:90` | agrees: the path lists 30 IDs and each listed `Needs` is met |
| 15 parallel pairs (01+02 … 43+44) | 818 | `work/W8-implementation-order.md:90` and the batch column | agrees: same 15 pairs; every other batch has one package |
| 23 gates through F5 | 704–708 | `roadmap.md` gate table (Base, E0, D-read, R, A, Kit, Preserve, Trust, Draft, E1–E8, F0–F5); `W8:9` | agrees: 1+4+4+8+6 = 23 |
| Gate batches: E0 b4, D-read b4, R b3, A b5, E1 b12, E2 b14 and b17, E3 b18, E4 b19, E5 b19, E6 b20, E7 b21, E8 b22, F0 b24, F1 b26, F2 b27, F3 b28, F4 b29, F5 b30 | (gate table, inferred) | `W8:85` (row 42, F3 b28); rows 05, 07, 08, 09, 23, 25, 29, 30–45 | agrees. Rows 01 and 03 both carry gate `Base`, which the entry does not mention. |
| ADR 0003 owner list: File cap, consent, format breaks, rule exceptions | 69–141 | `docs/decisions/0003-api4-first-kit.md:55–65` | agrees: items 1–5 at lines 55–65; item 3 holds the cap, consent, formats and exceptions |
| Goals step rows: step 1 `:30`, step 2 `:31`, step 3 `:32`, step 4 `:33`, step 5 `:34`; non-goals `:41–43` | 110–125 | `docs/goals.md:30–34, 41–43` | agrees |
| The 3 December owner decision holds steps 0 and 6, with no date | 101, 116 | `ADR 0003:59` | agrees |
| `scene@1` withheld at `sdk.md:421` | 723 | `docs/system/sdk.md:421` | agrees: row "Withheld · `scene@1`" |
| X24 at `c365cc90aa69`: `crates/render/src/pipeline.rs:906–916` | 731 | `git --no-lazy-fetch show c365cc90aa69:crates/render/src/pipeline.rs`, lines 904–918 | agrees: 906–916 is the `stack` filter that drops unresolved definitions |
| X24 at `c365cc90aa69`: `crates/effects/src/plugin.rs:725–732` | 731 | same commit, `crates/effects/src/plugin.rs` 723–734 | agrees: the `Err` branch returns `before`, the prior buffer, at 725–728 |
| EffectCraft pin `c365cc90aa69` has no `plugins/` folder and no `run-gate.yml` | 128–131 | `git ls-tree` at the pin (no `plugins` entry; `run-gate.yml` count 0) | agrees |
| Clean kit `7c9c70be34e1` has only `ext-core` and `ext-store` | 131 | `git ls-tree crates/` at the pin | agrees |
| File cap: W8 package 25 leaves the cap to the owner | 103 | `work/W8-implementation-order.md:119` ("the owner-set File-param size cap"); `limits.md:191` (no size cap on the file) | agrees |
| Consent: `permissions §7`, `decisions.md O16` | 107 | `permissions.md:1153` (`## 7. Consent and review`); `decisions.md:250` (O16) | agrees |
| Spine §12 and STATUS 12 December restart | 120 | `00-spine.md:445`; `STATUS.md:296` ("2026-12-12 · Design restart") | agrees |
| Adapter cap 2,500 lines, complete-and-simple verdict | 836–848 | `work/BM1-benchmarks.md:12` (rule 2: `adapter.lines ≤2,500`) | agrees |
| BM1 rule order: correct, then complete, then fast | 836–848 | `work/BM1-benchmarks.md:11–13` | agrees |
| K1 has 22 permission tests | 836–848 | `work/BM1-benchmarks.md:118` (`K1 T01–T22`) | consistent. `K1-permissions.md` was not opened, so the count of 22 is unverified. |
| Live audio max 2.870 ms against 100 µs | 722, 731 | `work/B2-runtime.md:10, 212` | agrees: measured on archbox |
| FilmCraft adapter estimate 2,515 lines, 15 over the cap | 809 | `work/AL1-adapter-lines.md:51` (S2 projection); `work/AR4-entry-audit.md:105` | agrees. It is a projection, labelled "estimate" on the page. |
| F1 missing operations: 74 occurrences, 50 rows, 47 tags | 724 | `work/F1-acceptance.md:176` | agrees |
| 12 EffectCraft rows need camera or light | 723–724 | `work/F1-acceptance.md:176` family count | not re-counted; RV2 not opened |
| Question 4: per-case ceiling ≤ 1.10× | 183, 846 | entry only | consistent with itself; the threshold is a proposal |
| Gate rows AE029 round 17 and PR071 round 16 | 720 | `README.md:387, 395` | agrees on the round numbers (see M7 for the label) |
| W09 and M2 measured | 13 | `work/W09-runtime.md:1–12` ("measured"); `work/M2-runtime.md:22, 73, 122` | agrees (see section 3) |

## 3. Statements that a benchmark or gate "ran" or "passed"

| Entry line | Statement | Document check or measured run? | Stated in the entry? |
|---:|---|---|---|
| 13 | "Separate runtime and decoder benchmarks ran outside the apps (W09, M2)" | Measured on archbox (`W09:1–12`, `M2:22, 122`) | Source says measured; the entry does not say "measured". Low. |
| 21 | "all seven installed converted rows pass the document validator" | Document check | Yes |
| 26, 369 | "Round 19 (PX19) adds …" | Document row, not a run | Yes |
| 336–352 | "Every pass below is a document check… No host delivery gate has passed." | Document checks | Yes, explicitly (351–352) |
| 697 | "None has passed." | Not run | Yes |
| 720 | "AE029 round 17 and PR071 round 16 pass their gates" | Document checks (`--gates`), not delivery gates | **No.** This is M7. |
| 722, 731 | Live audio 2.870 ms max against 100 µs | Measured (`B2:10, 212`) | Yes |
| 725 | "Hosts without a local checkout: … 97 paper rows and 3 blocked rows" | Joins output, paper | Yes ("paper"). Not re-run here. |
| 836–848 | "No host qualifies for cutover today." | Verdict from BM1 | Yes |

Nothing in the owner sections says a delivery gate passed. The only unlabelled "pass" is line 720.

## 4. Mismatches

Each row gives the entry line, the source line, and a one-line fix.

| # | Entry (file:line) | Source (file:line) | Mismatch | Fix |
|---|---|---|---|---|
| M1 | `README.md:95` "W8 lines 20–29 need … three consecutive exact-SHA Tier 2 greens before landing" | `W8-implementation-order.md:20–29` has no "three consecutive" text (grep empty). The rule is in `goals.md:30` (step 1 closing gate) and `ADR 0003:59` ("keep three green Tier 2 runs at exact revisions"). The page's own line 124 cites goals step 1 correctly. | Wrong attribution at line 95. The W8 cite is for the named workflow only (`W8:22`). | Cite `goals.md:30` and `ADR 0003:59` for the three greens; cite `W8:22` for the named workflow. |
| M2 | `README.md:128` "W8 accepts an authorized equivalent of the old gate (line 27)" | `W8:22` ("restore a targeted gate workflow on the forks or name its replacement; until then each exit … records \"CI owed\"") and `W8:27` ("Use an authorized Mac or targeted CI for actual artifacts and hardware") | Line 27 says where artifacts run, not that a replacement is accepted. The acceptance is line 22. | Replace "(line 27)" with "(line 22)". Drop line 27 from the support list at `README.md:124–128`. |
| M3 | `README.md:133` "Ask separately about craft-libs push scope…"; `README.md:140` "craft-libs push scope is due before batch 1 (W8 lines 22–23)" | `W8:22` asks for push authority for the K, EC, FC **and L** forks before batch 1. `ADR 0003:63–65` (item 5) asks for pushes to K, EC and FC before batch 1, and "the writable craft-libs fork and its base before batch 5". `README.md:132` says "scoped pushes for the three forks; craft-libs separately" | Two sources disagree on whether craft-libs push authority is due before batch 1 (W8) or only the fork and base before batch 5 (ADR). The page follows W8 at 140 and the ADR elsewhere. | Owner decision: state both sources and pick one. Then align `ADR 0003` item 5 or `W8:22` to match. |
| M4 | `README.md:802` "At most three agents per batch: two writers … and one independent reviewer" | `W8:24` adds a rotation: for joins, authority, unsafe boundaries, recovery and real-time work, "rotate in a second independent high-effort model … after the first leaves", and "An operator occupies the review slot during a run" | The entry omits the second-reviewer rotation and the operator slot. | Add the `W8:24` rotation and operator rule to the Agents bullet. |
| M5 | `README.md:706–707` Gate table: "F3 clip and adjustment" | `roadmap.md:83` (F3: "Test the adjustment, mask and sentinel below…"); `W8:85` (row 42: "render lib, plan, mask, preview, GPU and monitor") | The F3 label drops the mask and sentinel scope that the source requires, and says "clip" where the source does not. | Change F3 to "adjustment, mask and sentinel below (roadmap.md:83)". |
| M6 | `README.md:809` "FilmCraft's adapter estimate is about 2,515 lines, 15 over the cap" | `W8:3` ("X7 2,485 is a target, not a saving") and `W8:65` (row 22: `2,500 vs 2,501`) | Not wrong: the page cites the projection and omits the 2,485 target that RW8 set. | Add "target 2,485 (W8:3)" beside the projection. |
| M7 | `README.md:720` "AE029 round 17 and PR071 round 16 pass their gates" | `README.md:351–352` ("Every pass below is a document check, not a delivery gate") and `README.md:387, 395` (rounds) | The row does not say the pass is a document check. A reader can take "gates" as delivery gates. | Change to "pass the document gate (`--gates`), not a delivery gate". |

Notes on the rest:
- `README.md:827` "Reuse beyond parity … [O1]" has no heading of its own. `work/O1-originals.md` exists. I did not check its claims.
- Blocked row "EffectCraft capability backlog" (`README.md:723–724`): the 12 camera-or-light count matches `F1:176`'s families only in part; I did not recount the rows.

## 5. What I could not verify

- `work/K1-permissions.md`: the 22-test count is taken from BM1, not from K1.
- ADR 0003 "21 December serial 4 clause dropped on 13 December" (`README.md:101`): not checked against ADR history.
- "LoopCraft 97 paper and 3 blocked" (`README.md:725`): taken from AR1 (`work/AR1-evidence-audit.md:85`). I did not run `xtask joins`.
- RV2 counts (14 rows, 12 camera or light): not opened.
- `research/engine-perf.md` thresholds: the file exists; its content was not read.
- Dates in the entry header (`plugins-home 9142d80`) against W8 (`Home revision 36e6e520d0ae`): not reconciled.

## 6. Summary

- Sections: all 13 requested sections exist. Two are inline (rejection criteria, reuse examples).
- Numbers and gate names: every checked number agrees except the items above.
- Mismatches: 7 (M1–M7). M3 changes an owner decision. M7 could mislead a reader.
- Pins checked at source: `c365cc90aa69` (EffectCraft) and `7c9c70be34e1` (kit). Other app pins were not re-read.
- No probe was run. No file other than this one was written. Nothing was committed.
