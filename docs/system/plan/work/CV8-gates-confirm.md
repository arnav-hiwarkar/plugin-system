# CV8 · Round 6 confirmation of PR071 and AE029

**13 December 2026 UTC · Review 2 of 2.** Both rows can pass a host that repaints too few columns when a sharp mask moves. Even drawing the maximum step of 3 px can miss the bug. The admission test asks for a change somewhere. It can come entirely from the part the host does repaint.

**Source and measured hashes.** I read the installed rows before the reviews. At plugins-home `2848746`, [PR071:71](../joins/filmcraft.tsv#L71) and [AE029:30](../joins/effectcraft.tsv#L30) have the hashes in the verdicts. I ran `tools/xtask/target/debug/xtask joins docs --hash <study> <row>` twice. They match [FilmCraft:2–5](../gates/filmcraft.tsv#L2) and [EffectCraft:2–5](../gates/effectcraft.tsv#L2). I used [X66 and proposed X67](../joins/README.md#L41), [the amended proposal](../LEDGER.md#L389) and [Coverage v1](../../../redesign/pair/README.md#L39-L50).

## Two passing hosts

**Source.** The user moves a mask on a warm preview or export. Both rows use supplied pixels with `raster.effect`, `anim@1` and `plan` or `Raster::kernels` ([SDK:175,412,806](../../sdk.md#L175), [compute:865](../../compute.md#L865)). Permission for those pixels is `none`. Dirt is outside this check. FilmCraft `05825bc05f5a`, `crates/render/src/lib.rs:346–387`, `adjustment_layer`, mixes with the backdrop after effects. EffectCraft `c365cc90aa69`, `crates/render/src/pipeline.rs:1469–1483,1650–1673`, `masked_source` and `content_buf_timed`, applies masks before the effect stack. The two caches below are hypothetical. The pins establish the order of operations.

**PR071 · passes on the sparse draw below.** When only the existing sharp rectangle edge moves right, refresh just the first newly included column of the cached mix. Store the new rectangle. Rebuild fully on other changes. At x_m = 32 and e = 3 the level-2 impulse lights column 32. Neither 33 nor 34 receives any halo. There the previous mix already equals the new one. This slips past the held “at some sample” admission rule, every whole-plane C comparison and the null about a surviving composite. The composite really changes. The input to the entry is unchanged on this edit, so the full reuse hash is genuine. Case 2 never moves the edge. Cases 1, 3, 4 and the extra warm export in 5 use the clip. Repeating held in 5 on the same draw gives the same result. The initial mask excludes column x_m. After expansion the strict comparison must use the **current** edge, including in the null.

**AE029 · passes on the same reading of delivery as C3.** On an inward edge-only edit of an existing sharp rectangle, update the cached masked source X for just the first two removed columns. Compute the new geometry correctly, then dispatch A and B afresh on X. Rebuild X fully for other edits, including a feathered edge. At m = 46 and e = 3, columns 45 and 44 contain the two stack impulses. Column 43 is clear throughout. The correct and faulty X are identical. H's full input checks, C1's hashes, C3's exports and H's null all pass. The separate Q edit moves 1 px. C2 has no such wide edge edit. C4's injected faults still refuse and C5 repeats valid output. Both hosts can implement all other controls, routes, sinks and wide cases correctly. Neither needs to forge a receipt. A do-nothing entry still leaves the bypass probes clear.

**Measured.** Each draw passed all 448 transitions in all 5,040 orders per row when AE029 admission uses the translated composite. The minimum is the smallest over transitions of the largest absolute linear RGBA difference. PR071 uses three frames, with the source change confined to n. AE029 uses n. I tested the narrow update on every edge transition where that path runs. Other transitions use the correct full update.

| Draw | Minimum PR071 | Minimum AE029 | PR071 narrow mix exact | AE029 narrow sharp X exact |
|---|---:|---:|---:|---:|
| Sparse, e = 1, 2 and 3 px separately | 0.020111111 | 0.004046033 | 64/64 each | 32/32 each |
| Exposed, e = 3 px | 0.037500000 | 0.004046033 | 0/64 | 0/32 |

**Measured negative control.** On the exposed draw the wrong PR071 composite misses by 0.060333333–0.089366667. The wrong AE029 delivered plane misses by 2.946868244–3.214480545 when the edge moves before feather. The seeded AE029 order moves the edge first. These are legal inputs to the same operations. The hosts pass the sparse draw for every order, not every possible draw.

**Minimal held addition for both rows.** “On each sink also run an isolated sharp edge edit of 3 px from the restored warm baseline, outward in PR071 and inward in AE029. Admit only if each crossed column changes by more than 2e-5 at some sample of frame n in the independent linear reference, C in PR071 and masked X in AE029. Check those planes and the full delivered result on that sink, then restore before the seeded walk.” The exposed draw gives column maxima of 0.019611111, 0.058833333 and 0.058833333 in C, and 2.8, 1.4 and 1.4 in X, in increasing x order. Requiring a visible change somewhere for each step size alone still lets both hosts through.

## Which plane AE029 admits

**Paper and measured.** H says “plane delivered by B” but later checks inputs and results in layer space, then the composite after translation. Taken literally at B's return, **no draw can qualify**. Translation changes neither X nor the two strengths. B returns the identical layer plane. The probe found zero change there on all 64 translation transitions per draw, with a visible change on all 64 after translation. The null “a plane survives any single walk edit” also rules out correct reuse of A when only B changes. The host above passes under the stronger feasible interpretation that checks both intermediate planes and tests visibility on the delivered composite.

**Minimal replacement.** “Measure admission and the unchanged-output null on the final linear composite after layer translation and transparent crop at frame n. Compare each intermediate plane with its own reference. An unchanged intermediate may be reused with a checked handoff.” For PR071 replace “includes column x_m” in the null with “includes the column at the current exclusive edge”.

## Other requested attacks

| Hypothesis | Pass or fail and deciding clause |
|---|---|
| Serve the last walk state on the first request after restoring, then repair it before the warm repeat | **Fails** on both tested draws at the first checked delivery. PR071 held covers every writer-input plane and decode. AE029 H covers every RGBA sample, requests in order against cold repeats and C3 exports of H positives. Last versus restored maxima were 10.760200000 and 5.371273684 respectively. **Gap for an unobserved prime** — neither sequence explicitly demands a delivered plane on the first request before the warm hit. A discarded prime, especially PR071 preview with no writer, can hide this. Add “Compare the first delivered preview or export immediately after restore, before any retry or warm repeat. A missing first plane fails.” |
| Key omits a genuinely fixed input such as layer opacity | **Passes within the stated limit.** Both held clauses explicitly withhold credit. No automatic change of that input between steps was established at the pins. A different effective setting would violate the fixed-input premise. |
| Fixed width invalidation on e = 3 versus e = 1 | **Passes both sparse runs, fails the exposed e = 3 control** as measured above. The admission witness can be entirely in the refreshed strip. |

**Source on fixed values.** FilmCraft `05825bc05f5a`, `apps/filmcraft-cli/src/main.rs:559–569,760–770`, clones the parameters and sets queue start separately from the time bounds. `crates/engine/src/export_tools.rs:661–675,1008–1042` resolves settings on both paths. `crates/engine/src/clip_ops/replace.rs:56–78` can clamp source in and clears frame hold. The draw uses matching ranges and no hold. EffectCraft `c365cc90aa69`, `crates/export/src/pipeline.rs:347–385,552–575`, applies switches and depth to a job clone and skips the HDR step for EXR. `crates/project/src/render_queue.rs:295–303,363–382` defaults depth, blending and effect switches to current. A job override can differ from preview. With the same [N2 settings](N2-writer-path.md#L115) on every request on that sink I found no per-step drift. Effective settings in real jobs remain unverified.

## Earlier findings in the rows

| Finding | Round 6 clause and result |
|---|---|
| [CV5:115–117](CV5-gates-confirm.md#L115) cropped swap, cropped grey and hidden sentinel | PR071 tests every subset, including after T flips. It checks the source switch on n and carries the grey move through the switch. The three old zero-change examples fail admission. |
| [CV5:118–120](CV5-gates-confirm.md#L118) clear edge, invisible feather, masked grey | AE029 moves inward, tests both edge and feather orders, limits both grey columns to m−6 or less and requires different full A with equal means. Closed with the composite interpretation above. |
| [CV6 W1–W2](CV6-gates-confirm.md#L15) repeated absolute targets and lost witness | Both restore pre-walk inputs per sink and require a sink-specific hit. PR071 bounds the witness row under both signs of dy. Old no-op edits closed. First-request wording discussed above. |
| [CV6 W3–W5](CV6-gates-confirm.md#L55) grey, edge, omitted keys | AE029 forces the grey collision and an inward edge. Both rows restrict credit to seven classes. W5 is a scope limit. Neither row proves that every input read is in the key. |
| [CV4:7–38](CV4-gates-confirm.md#L7) edge-blind mix, T refusal, Q identity, sentinel and B thumbnail | PR071 requires a visible edge edit, successful T delivery, current S_i including Q until switch-back, and one C with sentinel. AE029's moved grey preserves A's aligned means and changes B's full input. A thumbnail-only hit fails. |
| [CV2 P1–P3](CV2-gates-confirm.md#L21) opacity, backdrop, boundary and export | PR071 walks w′, T and source separately on preview, blocking CLI and queue. The isolated level-2 impulse forces the initial east probe. Both sinks are named in case 3 and held. |
| [CV2 A1](CV2-gates-confirm.md#L53) B ignores A | AE029 C2 and H require fresh B after changing only A. H walks A separately on each sink. |

## Reproduction and limits

**Measured.** I copied the [CV5 draw and shuffle](CV5-gates-confirm.md#L7) into [scratch Rust](/home/ash/.cache/cv8-1213/src/main.rs) and ran `TMPDIR="$PWD/tmp" cargo run --offline -j 3` in `~/.cache/cv8-1213`. No dependencies. See lines 576–596 and 734–761 for rendering, 1028–1109 for traversal and 1130 onward for both faulty updates and controls. [Output](/home/ash/.cache/cv8-1213/output.log) lines 1–4 reproduce earlier zero changes, 7–87 cover all three widths and 88–116 the exposed control.

**Recorded values.** Use [CV5 PR071](CV5-gates-confirm.md#L7) unchanged except for e. Use [CV5 AE029](CV5-gates-confirm.md#L31) with inward e, common extra red 4 at (42,70) instead of (46,70), and grey (14,84) moving to (15,85). In the exposed variant only, move PR071's red 4 from (25,24) to (31,24) and its black from (24,25) to (31,25) on every plate. Add AE029 red 4 at (43,80) on every plate. Order seeds are `0xc50711213` for P U W T G E S and `0xc50291213` for E A T F G B W. The seeds shuffle the recorded values' edit order only. [P04:10](P04-filmcraft-gates/report.md#L10) and [P06:12](P06-effectcraft-gates/report.md#L12) assign the joint feasibility witness to CV7. This check establishes arithmetic feasibility under the composite reading and does not verify a runner's recorded input hashes.

**Unverified.** No app, actual cache, guest, receipt, CLI, queue, EXR or ProRes round trip ran. The measurements are independent reference arithmetic. The two hosts are paper counterexamples. Only this report and scratch were written.

Verdict PR071: reject 3b207cb1d7e2e9d1
Verdict AE029: reject b21247b945ff9a0e
