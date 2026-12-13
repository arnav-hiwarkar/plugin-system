# AR1 · Evidence audit of the P5 entry point

**Reject the candidate as written.** Of 77 checks, 48 passed and 29 failed. The 25 edits below group related failures. The original four document passes reproduce. The live set grew to five during review. Two further findings affect the decision even if the page is frozen at its earlier date. CV27 explicitly disclaims the recomputation attributed to it. The validator can count one file twice. No evidence here qualifies an app.

**Scope.** 13 December 2026 UTC, 21:19–21:30 by `date -u`. R means `work/RI2-README.md` as committed in `94c0481`, unchanged at audit baseline `208ea19`. I measured 866 lines, 87,236 bytes, SHA-256 `e3a48c6c97d8eeec51edc626981898f7c559dbabdaacefd7735fdc1738b11646`. RI2-report:5 describes different bytes. Use the line numbers below. Paths start in `docs/system/plan/`, except repo-root paths starting with `docs/`, `tools/` or a root filename. Short work IDs refer to `work/` reports. Chapter names refer to `docs/system/`. ADR 0003 is `docs/decisions/0003-api4-first-kit.md`. Ledger line numbers use `208ea19` unless marked otherwise.

## Hard counterexample · measured

From plugins-home I ran `tools/xtask/target/debug/xtask` with the following arguments. At baseline, `joins docs docs/system/plan/joins` and `joins docs` exited 0. The 24 studies each have 100 rows, zero verified and zero repeated nulls. `products docs` exited 0. `products docs --sample` printed 2,400 data lines plus the header. `seams docs/system/plan/joins ..` exited 0 with 780 verified. I copied xtask sources, tests, manifest and lock into isolated scratch, linked the docs and home Git tree for the read-only fixtures, and ran offline nextest with three build jobs and three test threads. **75 passed, 0 skipped.** This checks planning tools.

I enumerated every status ending in `+converted` across the joins. For each raw TSV line without the line ending I started at hex `cbf29ce484222325`, XORed each byte, multiplied by hex `100000001b3` modulo 2⁶⁴ and printed 16 lowercase hex digits. I matched every manifest occurrence and its named files, roles and unique trimmed verdict for that row. Independently I ran `joins docs --gates <study> docs/system/plan/joins` for every manifest.

| Study and join line | Row and computed FNV-1a | Manifest lines | Review lines and roles | Exit and last result |
|---|---|---|---|---|
| soundcraft:2 | SC038 ad79817586c4d2b6 | 2 | RB48:44 recomputation, RB49:106 correctness, both accept | 0 SO1/SC-R1 1 |
| materialcraft:40 | MN112 ce17b55c2be46448 | 2–3 | RB91:154 correctness, RB92:59 recomputation, both accept | 0 MG2/MC-R1 1 |
| texturecraft:95 | TG174 68afe32bc9dc5a7c | 2 | RB105:64 correctness, RB106:39 recomputation, both accept | 0 TC-S1 1 |
| filmcraft:71 | PR071 872123ef68256186 | 2–5 | CV26:114 and CV27:103 correctness, both accept | 0 F5/FC-R1 1 |
| effectcraft:30 | AE029 1ec24ce3855d8b69 | 2–5 | CV26:115 and CV27:104 correctness, both reject | 1 CV27 does not accept 1ec24ce3855d8b69 |
| anicraft:65, added during audit | AC116 35da3956aac887f6 | 2–3 | RB127:140 correctness, RB137:50 recomputation, both accept | 0 AG2/AC-T1 1 |

At `208ea19` the first five manifests held 12 entries, eight with accepted rows. Grouping every CV and RB exact verdict by row and hash independently gave the same four accepting pairs. At 21:26 UTC the working tree also had AniCraft (committed in 27e92f9 at 21:27 UTC), giving 14 entries, ten accepted, six converted rows, five passing rows. I reran all six commands. A candidate in a worker directory alone never counted. X70 compliance, owner credit and delivery are separate.

**Control.** In scratch I copied `joins/{seams,materialcraft}.tsv`, the MaterialCraft manifest and its reviews into sibling directories. The original passed. Removing MG2 passed. I copied RB91 to `work/a/r.md` and changed the remaining review field to `a/r.md=correctness,a/./r.md=correctness`. That also passed, printing `MG1/MC-R1 1`. Repeating `a/r.md` literally twice exited 1. The map keys are strings. Both paths open the same file. See `tools/xtask/src/joins.rs:682–735`. None of the real pairs above uses that alias.

## Claim checks

Pass means supported at the stated planning or reported measurement level. Fail includes stale present-tense claims. The numbered edits below give the evidence and replacement for each failure.

| # | R lines | Result | Claim and evidence |
|---|---|---|---|
| 1 | 3–5 | Pass | No host delivery. ADR 0003:3–8, W8:5, docs/NEXT-WORK.md:3–10. |
| 2 | 9–10 | Fail | Unqualified claim that no guest or codec ran across the engagement. W09:175–184 and M2:22–27 describe executions outside apps. |
| 3 | 11–13, 607 | Pass | Owner questions 2, 5, 9, 10 before batch 1. ADR 0003:55–67. |
| 4 | 14–17, 791–792, 810–817 | Fail | Current four-pass list omits AC116. See six-study recount above. |
| 5 | 19–20, 241–243 | Pass | X67–70 remain proposals. X71 adopted at 20:40, applies from 20:30. LEDGER:602–606,883 and ffac4fd. |
| 6 | 27 | Fail | Base and native controls precede guest execution. Roadmap:63–74. |
| 7 | 32, 77–82 | Fail | A manifest can carry rejects. Distinct path spellings pass the same file twice. See control. |
| 8 | 35 | Fail | A post-freeze draw does not guarantee a lookup fails. MX1:26, X70r:198. |
| 9 | 51, 668 | Pass | Tier 2 is historical. EffectCraft fd39adc29 workflow:40–41. Git tree query found no run-gate.yml on the three clean pins, as RW8:56–59 says. |
| 10 | 52, 192–193, 612, 628–630 | Fail | D48 limits calls conditionally. The broader hold is a recommendation. Decisions:56,179. |
| 11 | 74–76, 85–86 | Pass | Sample coverage, seam literals and chapter vocabulary checks exist. joins.rs:70–88,456–479,543–595 and tools/xtask/tests/products.rs. |
| 12 | 81–84 | Pass | Role requirement and earlier two recomputation controls. 222a43b, AR2:38–45, LEDGER:899. |
| 13 | 88–95 | Pass | MG2 removal still passes. Independently reproduced above. |
| 14 | 97–103 | Fail | Neither reviewer independence nor numerical replay follows from role labels. CV27:96 expressly denies replay. |
| 15 | 107–119 | Pass | All five historical exits and last-result excerpts reproduced. See table. |
| 16 | 121–125 | Pass | SC038 first pair at round 6. CT1:46–51, LEDGER:818, RB48:5–15,42 and RB49:28–54. RB48 used synthetic files. |
| 17 | 126–130 | Fail | Correct hash and four residuals, wrong priority claim. PX15 predates P12d. LEDGER:339,367,863,865, RB91:3. |
| 18 | 131–138 | Pass | TG174 has matching accepts despite the rounding filter. RB105:38–45 reports 23.9% of 200,000 attempts in a stored-word model only. P15 report:73–87 shows draw 6 at attempt 2. |
| 19 | 139, 153–154, 451 | Fail | P15e and PX17 have delivered drafts. See de85f1a LEDGER:916–917. |
| 20 | 140–147 | Pass | PR071 has four entries, two correctness accepts and no recomputation role. CV26:7 and CV27:14,95–98. The 20:50 timestamp is placement in joins, not acceptance. LEDGER:890,903. |
| 21 | 148–153 | Pass | CV26:9,101–104 reports the one-word shift on its target. CV27:16–18,90–91 distinguishes one decisive sibling escape from four conditional findings. |
| 22 | 156–173 | Pass | 14 distinct CV hashes per pixel row, rounds 3–16. Each earlier hash has a reject. CV1:75–76 accepts the first pair. CV24:122–123 and CV25:110–111 reject round 15. Only PR071 passes round 16. |
| 23 | 170 | Fail | Five findings across CV20 and CV21 have one overlap, not two. X70r:42–46. |
| 24 | 175–178 | Fail | Fixed witnesses alone omit the exception in R389–391 and the host distinction. X70r:178,208. |
| 25 | 18, 184–189 | Fail | R18 omits partial and specified statuses. The summary groups several different ledger resolutions as Decided. LEDGER:538–606. |
| 26 | 200 | Pass | Projected first-call shares 135 × 11.100 or 21.643 µs over 41.7 ms round to 3.59% and 7.01%. Both dirty cases exceed 500%. W09:44–63, engine:2420. |
| 27 | 201 | Fail | Native multiples do not establish the Wasmtime range in parentheses. W09:89–98. |
| 28 | 202–204 | Pass | Qualified reuse, open budget and host-native graphs. LEDGER:540,542,544. AL1:45,51 gives six samples and assumed rates. P22:7 and the adapter tests cover the second count. |
| 29 | 205–206, 209 | Pass | Finite replay policy, 126.6% overhead, 22 hosts and 1.707× tiled graph. LEDGER:545,547,558 and B2:8,11–12. Cross-target replay remains untested. |
| 30 | 207 | Fail | 18/30 is binary agreement. Exact row IDs agree twice. S13 and S13V TSVs:2–31. |
| 31 | 207 | Pass | Recount of NC144–146, ST163–166 and CA134–144 yields 3, 4 and 11 additions. The three reserves.tsv lists hold 18 IDs. J13-rows/rebalance.md:3–25. |
| 32 | 208, 210–212 | Pass | Clip and tick restriction, Job interruption, enqueue snapshots and exclusive consent are settled design choices. LEDGER:553,561,566,568. |
| 33 | 213 | Fail | X40 is a design rule. Backticked vocabulary matching cannot establish that a chapter defines an operation. joins.rs:70–88,456–466. |
| 34 | 214–215 | Pass | X42 adopted, Rule K still open. LEDGER:577–578,766 and sdk.md:719–727,4268–4273. Four negative and three positive tests are reported. |
| 35 | 216–219 | Pass | Confirmed clean-store auto-enable at 7c9c70be34e1 crates/ext-store/src/store.rs:200–202. X46 narrows the Kit test. LEDGER:581–584 records X47–49 dispositions. |
| 36 | 220–221 | Pass | X54 keeps tests draft. X55 keeps native fixes. LEDGER:589–590 and S4:3,40 support the 540–870 line hypothesis. |
| 37 | 222–225 | Pass | Installed data protection is decided, licences provisional. Graph proof deferred. Block and decoder rules adopted. LEDGER:592–596, engine:431–434, C4:7,19 and M2:26–27. |
| 38 | 226–229 | Pass | X62–65 adopted. S6:49–51 narrows the evidence. PX64:99–109 keeps control host-owned. joins.rs:360–394 checks clause structure. LEDGER:597–600. |
| 39 | 230 | Pass | Whole-plane rule and line-only hash boundary. LEDGER:601, RB12:27, joins.rs:631–636. Both rows specify the off-grid strengths. |
| 40 | 231, 253 | Fail | X67 trials already ran on paper at round 5. LEDGER:777, P04 report:94–96. |
| 41 | 236–237 | Pass | First profile set is proposed. Carrier remains specified. ADR 0003:17–20, W8:53, LEDGER:529. |
| 42 | 276–279 | Pass | Four wrong implementations enumerated, including direction Undo. RB52:7–14. |
| 43 | 285–286 | Fail | The baseline is necessary for all pairs. CV11:45 and both pixel rows. |
| 44 | 330–334 | Pass | Summed 19 MX1:26–44 classes to 127 findings. MX1:9 counts 35 reports plus CV10. MX2:7–10 gives 9/10 blocked and 2/10 fully covered on paper. |
| 45 | 358–361, 805–808 | Pass | RN1r:7,13 gives seven in-host observations. RN2:7 starts at 11/3/13. RN2r:25,30,57,60 moves #1 and blocks #6, giving 11/2/14 across 27. |
| 46 | 369–373 | Pass | 17² minus one gives 288 translations. Five odd dimensions per side give 25 grids. X70r:81–85. |
| 47 | 397–401 | Pass | X70r:21–69 lists 31 findings, four duplicates, 12 images, 15 new mechanisms. Its table:109–134 reports 143,198 samples, nine structural failures detected and 10,112/20,224 ties. Ceiling of 143,198/12,288 is 12 plates. |
| 48 | 401–402 | Fail | The 1,470 figure assumes independent kills and estimated probabilities. X70r:172, CV23:46,139. |
| 49 | 407–416 | Pass | Removing quote markers and joining lines with spaces yields an exact substring of LEDGER:606. |
| 50 | 418–421 | Fail | AniCraft has multi-entry History panel travel. Pair coverage alone gives no triple guarantee. See edits. |
| 51 | 422–423 | Pass | Gross history budgets are 7 × 2 and 6 × 2 × 17 comparisons. Seven binary classes give 7 × 64 edges. X71r:40–48. Other axis pairs cost extra. |
| 52 | 435–440, 501–515 | Pass | Native controls precede the paired frozen guest. Text follows F5. Roadmap:63–87, W8:88, ADR 0003:5–7,25–28. |
| 53 | 442–444 | Fail | Roadmap and BM1 alone do not source the new review-role rule. 222a43b and LEDGER:899 do. |
| 54 | 453–454, 456 | Pass | B2:10 reports 2,870.101 µs against 100 µs. sdk.md:420–421 withholds both reads. Joins output gives LoopCraft 97 paper and 3 blocked. |
| 55 | 455 | Fail | Occurrences differ from operations. The 11-row family is broader than masks and glyphs. F1:176–189. |
| 56 | 458, 491–498 | Fail | Theme scope and guest loader claims exceed kinds.md:1671 and M1:17–38. |
| 57 | 462–465 | Fail | Second source range is in a different file at the pin. See edit. |
| 58 | 516–527 | Pass | Four groups match M1:97–100. R9:1 gives 91 minus 6 or 9, yielding 85 or 82. W8:23 limits concurrent staffing. |
| 59 | 528–536 | Pass | Recounted 41, 42, 35 paper rows. RV2:15–24 gives prior 89, 85, 90 under different criteria. 2,515 minus 2,500 is 15 lines. |
| 60 | 539–545 | Pass | W8:44–88 gives 45 unique packages, 15 listed pairs and 30 batches. Assigning depth one plus maximum predecessor depth gives 30 at package 45. RW8:13–18. |
| 61 | 546–558 | Pass | LEAD-base-resolution:9–12 reports 1,398 and 1,502 packages. Clean kit tree has only ext-core and ext-store under crates. W10:22,35 locates the archive. |
| 62 | 562–579, 667–676 | Fail | The hold is real but the linked approval still specifies a deadline. ADR names craft-libs too. STATUS.md:274–282, ADR 0003:3,55–67. |
| 63 | 583–593 | Pass | BM1:9–15,100 orders the verdicts and names three conflicting claims. K1:5 proposes 22 parameterized tests. |
| 64 | 597–599 | Fail | FR1 is dated 15:24 and integrated 15:28. LEDGER:219,750. |
| 65 | 605–615 | Pass | All 14 numbered questions appear once in the timing table. The schedule is expressly proposed. |
| 66 | 686–696, 703–712 | Pass | Checked scale_effect early return at 98524ed58d7e crates/effects/src/params.rs:344–347. P16 report:512,734 describes the missing override. P13 report:508,641–643 distinguishes old ordinal from stable ID. |
| 67 | 701–702, 714–715 | Fail | P16e left the queue. RB137 replaced RB128. The AC116 pair now accepts. |
| 68 | 737–754, 760–762 | Pass | AP3 has 40 cases. AP4–AP12 have 20 per host across 20 hosts. AP13 adds 20 for SoundCraft. AP11 summary:21 gives seeds. Decisions:142–144,153 confirms all four mappings. |
| 69 | 768–769 | Fail | R3 and R4 fall outside the given range. R2 distinguishes pass-through from any error. |
| 70 | 769–773 | Pass | R5 TSV recount gives 25/40 and 14/20. Checked null presence on all unblocked rows. All 24 repeated-null counts are zero. joins.rs:516–535 enforces the threshold. |
| 71 | 775–782 | Pass | R6–R9 TSV sampled rows give 58/100, 6/30, 8/44, 13/40, 6/30. Exclude R7’s extra correction and R9’s five extra checks. K2 applied 91 and Q29 resolved seven. LEDGER:177–178,193. |
| 72 | 778–780 | Pass | Rehashed R10:study:id without newline and sorted ascending. Lowest 20 match. Wrong counts 7 and 13, five shared class-b, 14 agreements. κ = (0.70 − 0.455)/(1 − 0.455) = 0.4495. R10:15–31 and TSV. |
| 73 | 784–789 | Pass | At 2d5ac0d counted 18 CV and 53 RB files, 87 verdicts in 59 files, 13 accepts and 74 rejects. CT1:70,106 includes RB77. Commit 9229bb5 alone has 119 in 85. Adding RB77:132 at 07c98d0 yields 120 in 86 with 19 accepts and only SC038 paired. CT1:11–34 maps 12 to 14. |
| 74 | 795–801 | Pass | RB96:103–123 needed scratch for two draws. P15 report:77–87 contains eight full records, distinct from the executable model. |
| 75 | 803–804, 812–816 | Fail | The trend and split count overstate what the underlying files show. See edits. |
| 76 | 825–852 | Fail | RC1:11–14 and RW1:29–32 support registration and inventory checks. Universal offers contradict the unconditional extension claim. |
| 77 | 861–866 | Pass | MX3:112–156,169–176,239 has 17 + 7 + 8 + 13 = 45 marks with #9 duplicating #3. Excluding four leaves 20 of 45. MX3r:29–39 agrees on 14/15 after exposure. |

**Source and measurement limits.** I resolved 133 distinct relative targets from the intended plan directory, including 24 with fragments. I checked heading text with normalized slugs, without a renderer. For the historical counts I enumerated `work/CV*-gates-confirm.md` and `work/RB*-review.md` at the indicated commits and counted whole lines matching `^Verdict (\w+): (accept|reject) ([0-9a-f]{16})$`. For the split count I grouped by row and hash and required both outcomes. I used source, reported measurements and paper arithmetic. I did not rerun historical app, guest, codec, numerical or random-draw probes, reopen public sources or certify any oracle. Source digests alone cannot restore scratch evidence. The last gate snapshot here is `27e92f9`. Its gates and joins were unchanged at `f2fcac0`. Run the manifest enumeration again at swap.

Verdict P5-AR1: reject

1. **R14–17, 63–67, 107–119, 701–702, 714–715, 791–793, 810–817.** “At 21:27 UTC five of six converted rows pass the document check. SC038, MN112, TG174, PR071 and AC116 have two matching accepts. AE029 round 16 has two rejects. AC116 round 6 (`35da3956aac887f6`) passed AG1 and AG2 with RB127 and RB137. Its ordinary-placement policy still needs question 14. No delivery gate passed.” Add `tools/xtask/target/debug/xtask joins docs --gates anicraft` and the result `0 AG2/AC-T1 1`. Move AC116 out of the draft list. “P16e was dispatched at 21:17. RB137 superseded RB128.” See the measured table and 27e92f9 LEDGER:910–911,914,919. Keep the 21:14 results dated if retained.
2. **R32, 77–82, 97–103.** “A manifest lists candidate rows, hashes and review paths with roles. A pass requires at least two distinct path strings per entry, at least one labeled correctness and exactly one matching verdict for that row in every cited file. Check that the paths identify different reviews and that the reviewers worked independently. Two correctness reviews can pass without a recomputation review. CV26 checked numerical controls. CV27 modeled history and recomputed no PX16 report figures.” Delete the unsupported reason attributed to the lead. Evidence in the alias control above, CV26:92–105, CV27:95–98 and LEDGER:899. The gate checks recorded roles only.
3. **R9–10, 118–119, 816–817.** “No converted row ran through an app, guest, writer, reader, codec or gate runner. Separate runtime and decoder benchmarks ran outside the apps.” W09:175–184, M2:22–27. The unrestricted claim in the opening spans those benchmarks too.
4. **R27, 35.** “A delivery gate is a roadmap checkpoint with its own exit test. Base and native controls precede guest execution. A held input is drawn after freeze to challenge a plugin tuned to known fixtures. A finite family can still be recognized.” Roadmap:63–74, MX1:26.
5. **R52, 192–193, 612, 628–630.** “D48 requires a worker that can block for web session entries that make host calls. X22 recommends keeping web sessions closed through F5 pending deployed wait and suspension tests.” Decisions:56,179, LEDGER:557. Preserve the question as an owner choice.
6. **R129–130.** “MN112 took four rounds and was the first row to gain two accepts under amended X70 enumeration.” PX15 already delivered amended rows at 20:15, before P12d at 20:18. LEDGER:339,367,850,863,865,884. SC038 predates the amendment.
7. **R16–17, 139, 153–154, 451.** “P15e submitted TG174 round 5 (`84f313be8fb7a933`) without the admission filter. PX17 submitted AE029 round 17 (`3422376312644699`) to CV28 and CV29. The gate results above refer to TG174 round 4 and AE029 round 16.” At 27e92f9 see P15 report:3–13, PX17 report:1–5, LEDGER:916–919 and the unchanged two installed manifests.
8. **R170, 803–804.** “Round 13 had four distinct findings. Both reviews identified the tile-direction gap. X70r counts 5, 5, 5, 3, 4 and 5 distinct findings in rounds 9–14, including repeats of earlier mechanisms. Round 15 added two positive-control failures and an untested Redo path. Round 16 gave PR071 its first two CV accepts.” X70r:21–51 marks #25 as a duplicate of #23. CV20:16–18,31–33, CV21:111–117, CV24:5–13, CV25:11 and the hash recount support this narrower description.
9. **R176–178.** “Fixed witnesses must catch each plate mutant unless eight unconditioned draws catch it with probability at least 0.95. Host mutants become historical runner controls. Never filter admission on the catalogue.” X70r:178,208 and R389–391. This also resolves the conflict between the summary and the detailed proposal.
10. **R18, 184–189.** “The log groups accepted design choices as Decided. X3 is partial, X57 is decided only for installed data, and Q16 is specified but unbuilt. Proposed rules and owner choices are labeled separately.” LEDGER:529,538–547,581,592,602–606 uses terms including supported, narrowed and resolved. The exact X71 adoption and X67–70 proposal distinction hold. I found no basis to promote any of those four proposals.
11. **R201.** “In W09, unfueled wasmi took 14.79× native time for glow and 7.09× for biquad. Keep it off those measured interactive paths and qualify other workloads separately.” W09:89–103,144–152. The separate median times give 5,566,694 / 462,642 ≈ 12.03 and 1,989.10 / 415.06 ≈ 4.79 against Wasmtime epoch. These ratios illustrate the denominator error. They are not paired medians. LEDGER:539 repeats the unsupported comparison.
12. **R207.** “The two readers agreed on mapped versus unmapped for 18 of 30 cases, counting refusals as unmapped. They chose the same existing row ID in two cases.” Join the two S13 TSVs:2–31 by host and case. Twelve mapped in both, six in neither, twelve disagreed. Only NC042 and CA127 match. Four additional literal matches say `new`.
13. **R74–75, 213.** “X40 requires a defined operation or a `missing:` tag. The validator checks normalized terms extracted from backticks and extension offers. Reviewers confirm meaning.” joins.rs:70–88,101–132,456–479. A textual match alone establishes no API definition.
14. **R231, 253, 285–286.** “X67 entered trial at round 5. Round 14 carried amendments 1–18. Repeat the isolated steps from baseline and five additional states. Together these six states cover all four level pairs for every pair of the six other binary classes.” P04 report:94–96, LEDGER:777,835, CV11:45. I enumerated the 15 column pairs of `000000,110011,101010,100101,011110,011101` in PR071:71 and AE029:30. Without baseline six pairs lack a combination.
15. **R401–402.** “Assuming independent kills at the estimated rates, X70r projects about 1,470 attempts per admission.” X70r:172 computes 1 / (0.070 × 0.156 × 0.25²) ≈ 1,465. CV23:46,139 limits the extrapolation from fixed fixtures. No joint rate was measured.
16. **R418–421.** “X71r found one-command multi-step history in the EffectCraft and GridCraft command registries. The other five registry checks found single-step commands. AniCraft also exposes a single History panel click that can move several steps. Pairwise coverage alone cannot guarantee coverage of three-axis faults.” At AniCraft 3466648aa806, src/panels.rs:832–837 calls crates/engine/src/lib.rs:1181–1196. P13 report:94–103,330 tests both directions. X71r:17–23,31 shows a missed triple, not that every such array misses it. Adding 111 to its example retains pair coverage and catches that fault.
17. **R442–444.** “This combines roadmap delivery gates, BM1 cutover criteria and the plan’s converted-row review rule.” BM1:9–15 covers delivery, parity, size and speed. The role requirement comes from 222a43b and LEDGER:899.
18. **R455.** “F1 counts 74 missing-operation occurrences across 50 rows and 47 distinct tags. Eleven rows need sampled masks, contours, guides, glyphs, painted bounds or tracking points.” F1:176–189. Recounted the operations column of joins/effectcraft.tsv. Only four rows contain sampled-mask or sampled-glyphs.
19. **R458, 495–498.** “UI colour tokens in asset.theme are scoped to seven linked hosts. Document themes follow each app plan. StencilCraft must audit its embedded pin and remove any reachable old registry once qualified. M1 found no independent guest loader in the remaining hosts it searched. Check custom dispatch before retirement.” kinds.md:1671, M1:17–38. A transitive wasmi dependency does not establish reachability.
20. **R462–463.** “At c365cc90aa69 EffectCraft filters out unresolved definitions in crates/render/src/pipeline.rs:906–916. A failed render returns the prior buffer in crates/effects/src/plugin.rs:725–732.” Checked both pinned blobs. The cited pipeline.rs:725–732 creates a canvas and checks recursion depth.
21. **R562–579, 667–676.** “The 3 December owner hold takes precedence. ADR 0003 still says to keep the 21 December deadline. Exclude that clause from approval unless the owner reopens step 0. The ADR names craft-libs, but its push request covers only the kit and two app forks. W8 also requests separate craft-libs push scope before batch 1 and its fork and base before batch 5.” STATUS.md:274–282, ADR 0003:3,58–67, W8:21–25,53,56–57.
22. **R597–599.** “The handover review is dated 15:24 UTC. The lead integrated its amendments at 15:28 UTC.” FR1-handover-review.md:3 and LEDGER:219,750. The other FR1 at LEDGER:442 is a different review.
23. **R768–769.** “Before rewrites R1 found 8/40 rows wrong, R3 found 7/40 and R4 found 20/40. R2 found 9/19 rows with any wrong check, including 7/19 with pass-through acceptance failures.” Recount the named worksheets by distinct ID, excluding the out-of-sample AE019 at R2 TSV:83. See R2:3,19–22, R3:20 and R4:30. The 20–37% range drops both extremes.
24. **R812–816.** “At 2d5ac0d eleven row/hash pairs had both a rejection and an acceptance. These include FG062 round 1, AC116, PC035 and MN112 round 2, and both text rows. Review scopes differed.” Grouping the 87 verdicts gives two pixel pairs, three SC038 pairs, one each for AC116, PC035, MN112 and FG062, plus WC002 and DC063. RB54:68 and RB55:49 already split on `5bcbf5e5ba63c1a3` at that commit. See also FR1-readme-review.md:48.
25. **R829–831.** “Register the study in STUDIES and map a second study to its host. Check every §3.2 offer. Add the host code to applicable explicit lists and audit universal lists separately. Withheld and reserved entries stay unavailable.” joins.rs:118–127,136–148,552–566. The literal ‘All 22’ branch includes all registered host codes, for example preview@1 in kinds.md:1771.
