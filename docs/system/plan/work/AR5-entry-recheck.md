# AR5 · P5 entry-point recheck

13 December 2026 UTC. Review of the 2e28e4a corrections, rechecked against plugins-home
`3c2672e` (23:06:40 UTC) after MaterialCraft round 5 landed during the audit. All line
references use that committed snapshot.

**Verdict · usable after listed fixes.** The page gives the owner a sound first-proof order and
enough evidence to discuss scope. It needs a single, consistent approval packet before the owner
can release batch 1. All seven installed rows passed the document validator at the audited
snapshot. All 14 cited reviews accept their manifest's exact row and hash. The strength-credit
gap is a separate issue. Full-range credit and all host delivery proofs remain open.

## Findings

### High

| ID | Page and claim | Contradicting evidence | One-sentence fix |
|---|---|---|---|
| H1 | README:72–87, 90–109, 124–134 and 219–232 ask for approval before batch 1, but give two dates for approving the File cap and consent text and no concrete CI gate to authorize. | ADR 0003:55–67 puts cap, wording, format breaks and required exceptions before batch 1. W8:22–29 requires a named replacement workflow before batch 1 and preserves three consecutive green Tier 2 runs at exact SHAs before landing. W8:117–119 needs prior-reader evidence for format reservations and assigns the cap to the owner. Git tree checks found 1 kit, 18 EffectCraft and 15 FilmCraft workflow files at the clean pins, none named `run-gate.yml`. | Give one approval sequence with a named CI proposal and exact-SHA receipt, explicit batch-1 and landing holds, and an explicit ADR amendment for any choices the owner moves to interface review. |
| H2 | README:719 and 822–833 call **all** W8 implementation blocked and present all 45 packages as upcoming work. | README:301–314 already describes the landed package 02 command. ADR 0003:80–83 and LEDGER:891–892 explicitly record package 02 landed at `5c92776`, LEDGER:245 and 1046/1066 record the first host conversions in home, and LEDGER:246 records package 22's adapter-budget tool landed at `f019614`. Those home artifacts do not release native controls, kit or app changes. | State which home packages have landed, which exits are still owed, and where the remaining authorized W8 work would resume. |
| H3 | README:23–26, 363–370, 432–433 and 720, STATUS:10–16, and NEXT-WORK:7–12 give different strength-credit and candidate states. | The validator accepts the installed AE029 and PR071 on their recorded hashes regardless of scope. AX4:37–59, 98–109 finds **three** readings: 30 tested strengths, the interval [0.33,0.40] plus named controls, and the product's [0,1]. A 0.5 cap is distinguishable only under the full range, and the interval reading already admits the near-grid fault. CV30 and CV31 split on the round-18 hashes (LEDGER:553–554, 1115–1117). PX19 was dispatched at 22:51 UTC, delivered at 23:03 UTC, and is in review (LEDGER:555–557, 1125). The 23:06 UTC update fixes NEXT-WORK's round-18 lag and updates STATUS, but STATUS:14–15 still presents the narrow scope as instructions for interpreting the pass, and README:363 and 720 still say round 18 is writing. | Use the same dated wording on all three pages: seven document checks pass, installed strength credit remains unstated, the lead requires [0,1], round 18 split, and candidate round 19 awaits two accepts. |
| H4 | README:492 calls off-grid strengths historical, while the ADR it asks the owner to approve makes them an invariant. | ADR 0003:41 literally requires held strengths off the 0.01 and 0.005 grids. README:354–370 and 432 say to remove the fault-targeted bands. LEDGER:1088 records the [0,1] ruling. Round 19 keeps unrestricted base strengths and adds a separate warm strength pair (LEDGER:555). | Amend ADR 0003 to preserve the fixed rounding controls and require a declared strength domain with reference-only admission, then link that wording from the owner packet. |

### Medium

| ID | Page and claim | Contradicting evidence | One-sentence fix |
|---|---|---|---|
| M1 | README:354–359, 492, 652–658 and 967–970 treat the audit's draw-domain reading and X70r's 0.95 exception as if LEDGER X70 already states both. | LEDGER:748 records fixed kills and no catalogue filtering. X70r:178–185, 208 adds the eight-draw, at-least-0.95 alternative. AX1 supplied the pixel examples and AX2:86–115 confirmed the ten counts, reclassified MN112's resampling clauses, found its separate band and did not reread the pixel rows. LEDGER:1076 and 1088 distinguish the method defect from reject grounds and set the [0,1] scope. | Cite X70r for the exception, credit AX1 for the pixel bands, and attribute the reference-only interpretation and reject threshold to the paired audits and lead ruling. |
| M2 | README:358–359 and 378–379 differ in scope and the second overstates AX4's negative result as a finding that MN112's band “confines no credited fault.” | AX4:120–168 refutes one specific mutant, the pinned Switch snapping opacity, and explains why it is outside the credited arithmetic. AX2:90–103 reports no known escape, within its text-audit limits. RB185:14, 162 confirms the band removal in round 5. | Say AX4 refuted the named Switch escape, AX2 found no other one, and round 5 removed the band. |
| M3 | README:249–250, 259–260, 382–387, 788, 894–900 and 961–965 carry candidate states at different cutoffs, sometimes without a date. | The committed ledger and reviews establish the replacements in the candidate table below. The README table already missed P21b's dispatch, RB165's accept and RB147's accept at the 22:27 UTC swap (LEDGER:1095–1096). The 23:06 UTC update changed only MaterialCraft among the installed rows. | Keep the installed evidence dated on the page and give candidate states one explicit checkpoint or link each row to the live ledger. |
| M4 | README:964–965 uses a 22:31 UTC cutoff and then adds RB162 separately, while STATUS:18–20 gives an undated generalization. | RB164 returned at 22:31 UTC (LEDGER:251, 1101); RB162's review mtime is 22:32 UTC and lead integration is 22:33 UTC (LEDGER:566, 1102). The seven initial correctness reports all have domain-specific findings (ledger RB150, RB162, RB164, RB95, RB97, RB89, RB101), but this does not establish seven mutually distinct fault classes. | Credit domain-specific findings after the final first-round review returned at 22:33 UTC, with the seven report IDs and a separate label for uninstalled candidates. |
| M5 | LEDGER:753–760 calls its progress table “At 16:51,” labels the second column “Now,” and lists three installed and one passing. | Its converted-row entry cites SC038's 19:04 UTC installation and pixel round 14, which CV22/CV23 described later. LEDGER:1087 and 1096 and the live commands give seven installed passing rows by P5. | Date the old numbers at their actual cutoffs or replace the stale “Now” row with the 22:23 UTC seven-row baseline and a link to the current commitments. |
| M6 | README:18–20, 361–363, 400–403, 429 and 720 use language that can imply an app or writer executed, even though 351–352 denies a delivery pass. | M1:5,79 describes the future second-host proof. CV24:3–17 documents pinned conversion models. CV27:93–104, CV28:121–123 and CV29:124–136 give explicit execution limits. | Use future tense for the writer proof, call the scheduled inputs and failing controls paper models, and say “passes the document validator” in the blocked-capabilities row. |
| M7 | README:710–713 and 836–848 compress rejection criteria into “correct, complete, fast enough” and use K1's 22 permission checks as the reference for everything that must fail on a no-op. | BM1:8–19, 26–29 and 109–124 distinguishes wrong, incomplete, design proposal, and inconclusive measurement, with distinct native, previous-build and retired-path comparisons. ADR 0003:69–76 also stops a package on an inability to get the intended red test or on unresolved file ownership. | State the stop conditions at the point of authorization and cutover, including the right-red check, independent retirement win, and withheld credit for missing or inconclusive evidence. |
| M8 | README:338–352 dates the gate exits at 22:23 UTC, but 376–381 lists MaterialCraft round 5 among those passes. | At 22:23 UTC the installed MN112 hash was round 4's `ce17b55c2be46448`. Round 5's `c8b61a3775d459bf` first installed at 23:06 UTC (LEDGER:1126); both revisions independently pass with their own two accepting files. | Date the current table at 23:06 UTC and keep the 22:23 UTC P5 baseline explicitly historical. |

### Low

| ID | Page and claim | Contradicting evidence | One-sentence fix |
|---|---|---|---|
| L1 | README:338–339 asserts the existing validator was built from `2d3742b`. | `git log -1 -- tools/xtask` identifies the last source commit at 21:32:37 UTC, and `stat` dates the existing executable at 21:31:55.584696580 UTC. The run agrees with the source, but the executable has no build receipt in RI3:58–76. | Name the observed executable and last source revision separately or give a reproducible build receipt. |
| L2 | README:388–390 cites FilmCraft's 20:50 installation when reporting the pass, while 430 calls the whole mixed-result round installed. | `7d34edb` installed both candidate lines at 20:50:04 UTC and the FilmCraft check was still red (LEDGER:1033). The first FilmCraft pass was 21:12 UTC (LEDGER:1046); AE029 round 16 remained rejected by both confirmations. | Give FilmCraft's installation and first validator pass separately, and identify which row in that round failed review. |
| L3 | README:384–385 gives 23.9% without defining the experiment, and 397–398 labels CV28's counts as generic words, replays and lines. | RB105:35–45 gives a stored-word model over 200,000 unconditioned attempts. CV28:13–15, 33–48, 58–60 gives 3,123 RGB words, 8,793 modeled history replays per input set, and a 72-entry sample across 36 sources. | Add the model and denominator to TG174 and name all three scopes in the CV28 citation. |
| L4 | README:934–936 gives a 20:12 UTC CT1 count without a reconstructible commit. | CT1:106 says 120 verdicts, 86 files, 19 accepts. The actual 20:11:56 UTC report commit `9229bb5` yields 119 verdicts across 85 files. The missing reject is RB77, committed in `07c98d0` at 20:14:12 UTC. The author's exact working inputs are unverified. | Name `07c98d0` as the first committed snapshot that reproduces CT1's totals and keep the report time separate. |
| L5 | README:45 omits PC-R1 from the listed manifest groups, describes a slash as universal, and 682–686 could be read as a current complete list of one-command history hosts. | `gates/photocraft.tsv:2` uses `P5/PC-R1` and `gates/texturecraft.tsv:2` uses the bare `TC-S1`. X71r checked seven pins; RB105:27–30 adds a source check for TextureCraft's counted Undo/Redo. | Include PC-R1 and the bare label example, and keep the seven-pin X71r sample distinct from the later TextureCraft check. |
| L6 | LEDGER:961 claims SC038 took 14 reviews, a number the README correctly dropped. | The same ledger sentence names 13 assignments, including lost RB27; FR1-readme-review:22 reports six pairs plus one replacement, and only 12 files contain their verdicts. | Say six rounds, 12 delivered reviews and one replacement dispatch. |

### Candidate rows at the committed cutoff

These are uninstalled candidates except for the recorded MaterialCraft transition.

| README line | Candidate | Evidence at `3c2672e` | Fix |
|---|---|---|---|
| 25–26, 363–370, 433, 720 | AE029 and PR071 | Round 18 split. Round 19 is delivered (`ddbad7eb8b945dba` and `aa0eaa01db33d838`, LEDGER:555) and CV32/CV33 are dispatched at 23:03 UTC (LEDGER:1125). | Replace “writing round 18” and use 22:51 UTC for dispatch and 23:03 UTC for round 19 delivery and review. |
| 249–250 | VC010 | Round 8 split after RB167 and RB166b at 22:27 and 22:39 UTC (LEDGER:1097, 1108). Round 9 `0618a8287af04f19` split RB198/RB197 (LEDGER:1122, 1124; RB197:58). | Give the round-9 split and keep question 12 open. |
| 259–260 | FG062 | Round 7 split RB175/RB176 (LEDGER:1104–1105), round 8 split RB195/RB196 (1117, 1120), then round 9 `510bf6679ef7fd3d` was delivered with RB216 accepting and RB215 pending (1124, 1126; RB216:62). | Replace the round-7 writing state with the round-9 review state and retain the override dependency. |
| 376–381 | MN112 | Round 5 `c8b61a3775d459bf` replaced round 4 at 23:06 UTC after RB185 and RB186b accepted. AD1 adjudicated the earlier RB186 reject (LEDGER:1121, 1123, 1126). | Keep the corrected status and narrow the AX4 claim as in M2. |
| 385–387 | TG174 | Rounds 6 and 7 split (LEDGER:1096, 1099, 1113, 1114); round 8 `86720260e7117aff` split RB209/RB210 (RB209:44, RB210:91; LEDGER:1122, 1124, 1126). | Replace the round-6 review state and keep round 4 as the installed row. |
| 788, 961–963 | WC002 and DC063 | Both round-11 reviews rejected by 22:24 UTC, round 12 split RB183/RB184, and round 13 was dispatched (LEDGER:1093, 1110, 1113, 1120). | Name the round-13 rewrite or link to the ledger. |
| 961–963 | LC082 | Round 8 split (LEDGER:1100). Round 9 split RB191/RB192 and the round-10 writer did not start (LEDGER:1118, 1121, 1124). | Replace generic “under review” with the round-9 split and queued next step. |
| 894 | DK001 | Round 2 `1915f2fed343b511` split RB181/RB182; round 3 briefed and held at the checkpoint (LEDGER:560–562, 1120, 1124). | Replace “P21b brief ready” with the round-2 split and held round 3. |
| 895 | NC095 | Round 1 split RB162/RB163 (LEDGER:1102); round 2 `63d56d1de2f7f190` split RB199/RB200 (RB199:52, RB200:30; LEDGER:1124–1125). | Record the round-2 split. |
| 896 | CC125 | Round 1 split RB164/RB165 (LEDGER:1095, 1101); round 2 `22b00e43f5ce4bfa` split RB193/RB194 (RB193:203; LEDGER:1121, 1124). | Record the round-2 split. |
| 897 | PD034 | Round 5 split (LEDGER:1111, 1113); round 6 `64d995b7e7aac41d` split RB207/RB208 (RB207:142, RB208:26; LEDGER:1125–1126). | Record the round-6 split. |
| 898 | MA119 | Round 4 drew two rejects (LEDGER:1094, 1100). Round 5 split RB189/RB190 and P19f round 6 was dispatched (LEDGER:1116, 1120–1121). | Replace the pending round-4 review with the round-6 writer status. |
| 899 | SO121 | Round 5 split RB177/RB178. Round 6 `42b429b8db1486c6` has RB206's accept with RB205 pending (LEDGER:1109, 1113, 1124, 1126; RB206:39). | Record the round-6 review state. |
| 900 | GC102 | Round 3 split (LEDGER:1107, 1112); round 4 `1fc9f593309707c8` split RB201/RB202 (RB201:66, RB202:25; LEDGER:1124–1125). | Record the round-4 split. |

## Installed gates and exact review verdicts

From plugins-home, `tools/xtask/target/debug/xtask joins docs` and `products docs` both exited 0.
Both found 24 studies of 100 rows. The products report gives zero shortfall and the joins report
gives zero repeated nulls across the studies. The required `seams docs/system/plan/joins ..`
command exited 0 and printed `seams<TAB>780<TAB>verified`. All seven `joins docs --gates <study>`
commands exited 0 before and after MaterialCraft round 5 was installed. The last printed line names
one row in the last group, while the manifest can name the same row under several groups.

I read the installed manifests, join rows and cited reviews from Git at both `ee3e6ef` and
`3c2672e`. The only change was MN112: old round 4 `ce17b55c2be46448` matched RB91:154
and RB92:59, and the new round 5 result is below.
I computed 64-bit FNV-1a on the complete TSV row excluding the line ending, checked every
manifest entry and read each exact verdict for its row. All 15 entries match the installed hashes.
Twelve of 14 files end with the accepted line. The two FilmCraft reviews each end with an
AE029 reject for a different row, after an unambiguous PR071 accept. The validator uses exactly
one row-specific verdict per file (tools/xtask/src/joins.rs:728–764). No mismatch counterexample
was found.

| README line | Study and installed round | Hash and install commit | Exact accept lines | Validator exit and last label |
|---|---|---|---|---|
| 372 | SoundCraft SC038 r6 | `ad79817586c4d2b6` · `7629e66` 19:04 UTC | RB48:44 (recomputation), RB49:106 (correctness) | 0 · SO1/SC-R1 1 |
| 376 | MaterialCraft MN112 r5 | `c8b61a3775d459bf` · `3c2672e` 23:06 UTC | RB185:189 (correctness), RB186b:115 (recomputation) | 0 · MG2/MC-R1 1 |
| 382 | TextureCraft TG174 r4 | `68afe32bc9dc5a7c` · `07978d0` 20:57 UTC | RB105:64 (correctness), RB106:39 (recomputation) | 0 · TC-S1 1 |
| 388 | FilmCraft PR071 r16 | `872123ef68256186` · `7d34edb` 20:50 UTC | CV26:114 and CV27:103 (both correctness) | 0 · F5/FC-R1 1 |
| 392 | AniCraft AC116 r6 | `35da3956aac887f6` · `27e92f9` 21:27 UTC | RB127:140 (correctness), RB137:50 (recomputation) | 0 · AG2/AC-T1 1 |
| 396 | EffectCraft AE029 r17 | `3422376312644699` · `0dcbf3b` 21:40 UTC | CV28:123 and CV29:136 (both correctness) | 0 · E8/EC-R1 1 |
| 404 | PhotoCraft PC035 r8 | `058e9b93f51f9e7b` · `f55044d` 22:15 UTC | RB154:138 (correctness), RB174:223 (recomputation) | 0 · P5/PC-R1 1 |

## AR4 disposition

| AR4 # | Status | Current README and remaining work |
|---|---|---|
| 1 · Strength credit | Partly fixed | 21–26 and 366–369 now distinguish paper validation and the narrow and full readings. 720 and STATUS:14–15 still need the same wording, and AX4's intermediate reading is missing. H3 and H4. |
| 2 · Concrete CI gate | Partly fixed | 90–97 separates the batch-1 and landing holds. 87 and 229–232 still leave the actual workflow and jobs unspecified. H1. |
| 3 · Owner choices before batch 1 | Partly fixed | 90–97 distinguishes the ADR amendment and craft-libs timing. 103–109 still directs the cap and wording to interface review without a single adopted sequence. H1. |
| 4 · Snapshot time | Fixed | 3–7 and 338–339 state the 22:27 UTC swap and 22:23 UTC gate snapshot. Git and LEDGER:1096 agree. |
| 5 · Off-grid rule history | Partly fixed | 492 uses past tense and names the band escape. ADR 0003:41 still requires the original rule. H4. |
| 6 · X70 attribution | Still open | 354–359, 652–658 and 967–970 still merge the exact ledger text, X70r and audit interpretation. M1. |
| 7 · First-round findings before review | Partly fixed | 964–965 now names the late reviews. It mixes the 22:31 UTC cutoff with a later addendum, and STATUS:18–20 still generalizes. M4. |
| 8 · Candidate-state lag | Still open | 249–260, 382–387, 788, 894–900 and 961–965 remain stale or mixed-date. MN112 updated at 23:06 UTC. M3 and the candidate table. |
| 9 · Live-run wording | Still open | 18–20, 361–362, 400–403, 429 and 720 still need model and document language. M6. |
| 10 · FilmCraft installation and first pass | Still open | 388 and 430 omit the 21:12 UTC first validation pass. L2. |
| 11 · TextureCraft scope and denominator | Still open | 384–385 still gives bare 23.9%. L3. |
| 12 · Recompute role requirement | Fixed | 328–334 and 941–943 identify AR2's proposed one-of-each rule and the validator's weaker actual rule. Both video manifests use two correctness files. |
| 13 · Binary provenance | Still open | 338–339 still asserts the executable was built from the source commit. L1. |
| 14 · CV28 scope | Still open | 397–398 still uses generic words, replays and lines. L3. |
| 15 · MX3 findings vs classes | Fixed | 1026–1031 says 13 findings, 12 unique, 11 classes and preserves MX3r's disclosure. MX3:18–34 and MX3r:5–29 agree. |

## Owner section check

| Required section | Heading and line | Current at the cutoff |
|---|---|---|
| Decision log | Decision log · 443 | Partly. Base decisions and proposed X67–X70 versus adopted X71 are identifiable. Reconcile X70's rule sources and ADR 0003's older requirement. |
| Blocked capabilities | Blocked capabilities · 715 | Partly. Key blockers and owners are present, but the strength entry is pre-split and the W8 row obscures landed home work. |
| Per-app changes | Per-host changes, order and parallel work · 757, and Second track · 858 | Partly. Native retire/keep scope and four groups are present. Exact seams, exit examples and size assumptions still need M1. The new-app candidate table is stale. |
| Reuse examples | Per-host changes, order and parallel work · 782–790, 827–828 | Present. The frozen writer guest and paragraph checker are examples, and O1 supplies named follow-ons. For an owner reading only this page, add one named follow-on and the scope it reuses. |
| Implementation order | Gates in order · 696, and Per-host changes, order and parallel work · 773–833 | Partly. First path and W8 batch order reproduce. State which home work has already landed and what the remaining first batch must deliver. |
| Parallel assignments and gates | Gates in order · 696, and Per-host changes, order and parallel work · 802–833 | Present. The 15 pairs, writer slots, reviewer and path conflicts are identified. CI workflow ownership and exact release condition still need H1. |
| Benchmarks | Benchmarks and rejection criteria · 836, and Q4 · 183–190 | Present as proposed limits and measured isolated results. The E8 cold-start bound is correctly open. Cite the three BM1 comparison baselines with their roles. |
| Rejection criteria | Benchmarks and rejection criteria · 836, and Gate-runner rules · 501 | Partly. Rejection ordering and X70/X71 are legible, but the concise owner section omits the explicit operational stops in BM1 and ADR 0003. M7. |
| Open questions | Before batch 1 · 69 and Open questions for the owner · 142 | Partly. All 14 questions have timing and advice. Deadline and approval dependencies need H1 and the candidate evidence in Q12 and Q13 needs updating. |

## Recounts and limits

I enumerated the files directly under `docs/system/plan/work` in each committed tree. I read every
`RB*.md` and `CV*.md` from that tree and counted lines matching
`^Verdict (\S+): (accept|reject) ([0-9a-f]{16})[ \t]*$`. The broader file globs and the README's
`RB*-review.md` and `CV*-gates-confirm.md` found the same files in these snapshots. Splits count
unique row/hash pairs with both verbs. The scratch counter SHA-256 is
`5f8a8cbe8e9ccf6bde6fd853784a64fb0d59a2dd348c19716d2656ff2527a317`.

| Committed snapshot | RB files | CV files | Files with a verdict | Accept | Reject | Verdict lines | Row/hash splits |
|---|---:|---:|---:|---:|---:|---:|---:|
| `2d5ac0d` · 19:30 UTC | 53 | 18 | 59 | 13 | 74 | 87 | 11 |
| `9229bb5` · 20:11:56 UTC | 75 | 22 | 85 | 19 | 100 | 119 | 17 |
| `07c98d0` · 20:14:12 UTC | 76 | 22 | 86 | 19 | 101 | 120 | 17 |
| `21622b3` · 22:25 UTC | 162 | 28 | 178 | 59 | 165 | 224 | 45 |
| `2765fab` · 22:27 UTC | 164 | 28 | 180 | 61 | 165 | 226 | 45 |
| `2e28e4a` · 22:54 UTC | 188 | 30 | 206 | 75 | 181 | 256 | 59 |
| `ee3e6ef` · 23:03 UTC | 203 | 30 | 221 | 81 | 190 | 271 | 68 |
| `3c2672e` · 23:06 UTC | 208 | 30 | 226 | 85 | 191 | 276 | 70 |

- The 19:30 UTC split distribution is two pixel pairs, three SC038 pairs, one each for AC116,
  PC035, MN112 and FG062, and two text pairs. Each CV-reviewed pixel round 3–15 rejects both
  rows at least once. Round 16 accepts PR071 twice and rejects AE029 twice. Round 17 accepts
  AE029 twice. Round 18 has one accept and one reject for each row. CV3 was cancelled and CV9
  reviewed round 8. The 14 CV-reviewed FilmCraft rounds are 3–16.
- The 15 W8 pairs reproduce from its package table. The Needs graph has a 30-package longest
  path across 45 packages and the schedule has 30 batches. Planned batch numbers include
  deliberate scheduling choices, for example package 08 is in batch 4 but its dependency alone
  would allow batch 3. Do not infer earliest dates from the batch numbers.
- Counts checked against the current tables: 24 studies across 22 hosts, 2,400 selected rows,
  123 graph products, EffectCraft 41 paper rows, FilmCraft 42, AniCraft 35, and LoopCraft 97
  paper plus 3 blocked. EffectCraft has 74 occurrences of missing operation tags in 50 rows
  and 47 distinct tags. RV2:13–24 accounts for the older 89, 85 and 90 totals with different
  criteria and cases.
- Paper arithmetic checked: 2,260 and 2,515 proposed desktop L2 adapter lines, 15 over the cap
  for FilmCraft, 54.5946 L-seam lines at the unchanged assumptions, and 2,701 lines in P22's
  external-wiring fixture. AL1:36–51 gives six old seam samples averaging 35.5 M and 43.25 L
  lines. W8:16 gives the 1,398 and 1,502 locked package counts as historical metadata only.
- X70r's 31 findings, 27 distinct, 12 images, 3/3/4/2/2/1 new mechanisms, 288 translations
  and 25 grids agree with its classification and enumeration. X71's 448 PR071 transitions
  and +14/+204 comparison estimates are attributed to the ledger and X71r. RN2r:57–60 gives
  11, 2 and 14 closures with zero live passes. MX3:18–34 and MX3r:5–29 support 45 findings,
  44 unique, 24 covered (17 + 7), 8 trace-only, 13 residual and 14 of 15 agreement.
- The AX4 lattice has 28 tick residues 2 or 3 modulo 5 in the 71 ticks from 0.330 to 0.400.
  Taking a subset of 3, 4 or 5 distinct ticks gives eight-draw miss probabilities of
  `4.72464e-6`, `6.77295e-8`, `8.92681e-10` under AX4's full-lattice assumptions.
- For interpretation review totals, AR4 already recounted the underlying TSVs. R10's
  14 of 20 agreements and 7 versus 13 wrong yield kappa 0.44954. The other historical sampled
  counts were checked against the cited reports. W09:44–56,95–98 supports 3.59%, 7.01%, 14.79×
  and 7.09×. B2:8–11 supports 1.71×, 2.870 ms and +126.6%. M2 and BM1:27 support the 1.39–2.14×
  isolated ratio and the proposed 1.10× ceiling respectively. None is end-to-end delivery evidence.
- Gate and verdict counts were independently reproduced. Benchmark binaries, historical and
  candidate draw probes, app execution, public inventory sources and the full proof oracles
  were outside the rerun. Their underlying results remain attributed to the cited reports.
