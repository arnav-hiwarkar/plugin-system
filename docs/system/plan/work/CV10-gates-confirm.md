# CV10 · Round 7 confirmation of PR071 and AE029

**13 December 2026, 17:55–18:11 UTC · Review 2 of 2 · Opus High.** Both rows still pass a wrong host with probability 1 over eight draws. The host repaints a small edge move correctly in one direction only. Each row moves the edge in one direction only. PR071 also passes a guest that stores the excess plane in half precision, or that ignores excess below 0.5. That also holds with probability 1, because every impulse level sits on a 0.5 grid. The three hard counterexamples in the brief fail with high probability. The CV8 and RB15 findings are closed in the text, apart from one gap in the Undo wording.

**Sources and hashes.** plugins-home is at `80f4207`. The installed rows are [PR071:71](../joins/filmcraft.tsv#L71) and [AE029:30](../joins/effectcraft.tsv#L30). `tools/xtask/target/debug/xtask joins docs --hash` prints `da69cf6136864e80` and `7bf3958da60c03da`. These match [FilmCraft:2–5](../gates/filmcraft.tsv#L2) and [EffectCraft:2–5](../gates/effectcraft.tsv#L2), which name this file. I also used [X67](../LEDGER.md#L390), [Coverage v1](../../../redesign/pair/README.md#L39-L50), [CV8](CV8-gates-confirm.md) and [RB15](RB15-tp-review.md). For the order of operations I rely on CV8's source trace. FilmCraft `05825bc05f5a` mixes an adjustment with its backdrop after effects. EffectCraft `c365cc90aa69` applies masks before the effect stack. I did not reread those pins.

## Finding 1 · Direction-blind edge repaint passes both rows (decision-changing)

**The host.** On a sharp mask change that moves only the edge, by 1 or 2 px, the host repaints the cached composite (PR071) or masked input X (AE029) incrementally. Moves of 3 px and every other edit get a full rebuild. Undo restores the previous snapshot, as RB15 found Undo does. The bug is the repaint range:
- **PR071:** `old_edge..new_edge`. It is correct for every outward move. An inward move gives an empty range, so the columns that left the mask keep their mixed values.
- **AE029:** the mirror case, `new_edge..old_edge`. It is correct for every inward move. An outward move gives an empty range, so the columns that entered the mask keep zero.

Both hosts give wrong output in real use. On every PR071 draw, an inward 2 px move leaves the witness halo at x_m−2 stale (measured below). In AE029, an outward move leaves X at zero wherever the source has content in the new columns.

**Clause it slips past.** X67 covers every input *class*, but each row fixes the *direction* of the edge edit:
- PR071 walks the edge outward, and its isolated step is outward.
- AE029 walks the edge inward, and its isolated step is inward.

The opposite small move is never delivered in either row:
- Restoring after the isolated step is a 3 px move, which takes the full path.
- Undo restores a snapshot.
- The restore before each sink changes up to seven classes at once.
- The replacement value after Undo moves from the restored edge in the walk's direction.
- AE029's Q sequence moves the edge inward by 1 px only.

Opacity, strength and dy flip sign across draws, so their directions get covered by chance. The edge direction is fixed in the text, so eight draws cannot reach the other direction.

**Pass probability.**
- **PR071, measured:** 96 of 96 admitted draws pass, so all 12 batches of eight pass, and p⁸ = 1. The inward 2 px control, run from the same baseline, is stale on 96 of 96 draws.
- **AE029, paper:** probability 1 by the text reading above.

One case could catch it: a preview render between single restore edits, with the edge restored last. The rows require neither, and the export sinks never deliver between restore edits.

**Minimal fix text (both rows).** Replace the isolated-step sentence with this:

> From the restored baseline on each sink, run isolated sharp edge steps of 1, 2 and 3 px, both outward and inward, restoring after each. Admit the draw only if each step changes C (PR071) or X (AE029) by more than 2e-5 in every crossed column at frame n. Check the delivered result after each step.

This also closes counterexample 1 below deterministically. For PR071 an inward 3 px step needs content at x_m−3, which raises the redraw rate. I did not measure by how much.

## Finding 2 · PR071 passes a half-precision or knee bright pass (decision-changing for PR071)

**The guest.** Two variants:
- It stores the excess plane max(0, red−1) in binary16 and does the rest in f32.
- Or it treats red below 1.5 as zero excess, a pre-cull knee.

**Why it passes PR071.** Every red input above threshold is an impulse on a 0.5 grid in [2,10]. The N2 impulse is 10. Every excess is a multiple of 0.5 up to 9, and every nine-sample sum is a multiple of 0.5 up to 81. Binary16 holds all of these exactly. No input red lies in (0.95, 2).

**Measured.** On all 96 admitted draws the worst difference from R on the clip planes and on the translated adjustment inputs is 5.035e-7 for both guests. That equals the exact f32 guest, so the 1e-5 check never fires. With continuous levels in (1,10] the result changes:
- The binary16 guest fails 32 of 32 draws (worst 1.552e-4).
- The knee guest fails 20 of 32 draws (worst 0.0211).

**AE029 closes this.** B consumes A's plane, so its input is off the grid. On 200 simplified AE029 stacks, B's 1e-5 check catches binary16 on 200 of 200 and the knee on 196 of 200. Paper caveat: those plates follow AE029's level, cluster and border rules only loosely.

**Clause it slips past.** The held plate rule "L on a 0.5 grid in [2,10]". The row puts strengths off-grid to defeat rounding, but it does not do the same for levels.

**Minimal fix text (PR071).** Replace "L on a 0.5 grid in [2,10]" with:

> L drawn as an f32 uniformly in (1,10], except the isolated witness at exactly 2. At least one impulse has L in (1,1.5). At least one has an excess whose nearest binary16 value differs by more than 2e-5·9/s_i. The verifier checks both.

Do the same in AE029 for symmetry.

## The three hard counterexamples

| # | Host | PR071 | AE029 | Deciding clause |
|---|---|---|---|---|
| 1 | Repaints all crossed columns on a 3 px step but only the first on 1 or 2 px | **Fails mostly.** Measured: 82 of 96 draws pass (0.854). p⁸ = 0.28, and 3 of 12 batches of eight all pass. e = 2 came up 27 times and escaped 13 times. All 14 failures were at the walk edge step. | **Fails mostly.** Paper: probability 0.233 over eight draws. The host fails only when e = 2 and the edge moves before the feather: 1/3 × 1/2 per draw, and (5/6)⁸ = 0.233. Admission forces X ≠ 0 at m−2, and no walk class except the edge changes that column of X. A host that also repaints feathered edges partially fails more often. | "After every walk step … equals C" (PR071). "Each intermediate plane is compared with its own reference", plus the input hash on A's dispatch (AE029). A 1-in-4 escape at eight draws. Finding 1's fix makes this deterministic. |
| 2 | Undo is correct, but the cache key is (edit class, value) | **Fails with high probability.** Measured: 60 of 96 draws pass (0.625), so p⁸ = 0.023. Every failure is an incidental key repeat. The walk's edge step with e = 3 reuses the isolated step's (edge, x_m+3) plane (34 draws). A replacement edge value of 3 after Undo does the same (2 draws). | **Fails, probability 1 (paper).** Both repeat a key from the Q sequence in the same session under the Q state: the walk's feather to 2 px, and the walk setup's opacity w. | The comparison after the colliding step. The row's own Undo step never re-applies an earlier value. It applies a *different* value, so the brief's scenario is never exercised. Detection is incidental. |
| 3 | Queue export reuses the blocking export's file when the settings hash matches | **Fails, probability 1 (paper).** The sinks run preview, then blocking, then queue. The queue's first export after restore receives blocking's final walk state. The restored state differs from it in all seven classes. The sentinel move alone changes two pixels by at least 1, and the smallest admitted transition is 8.2e-4. | **Fails, probability 1 (paper)**, with the same order and argument. | "Compare the first delivered preview or export immediately after the restore". Also "every receipt names its sink, and no hit or dispatch on another sink counts". A version keyed on a document hash that omits one class also fails: in blocking's history the two states either side of that class's step share a key, and either pick serves one of them stale. |

**Optional hardening for 2:**

> After the Undo step, run a return pass. Restore each walk class to its pre-walk value in a second drawn order, then re-apply the walk values in a third drawn order, comparing after each edit.

Each (class, value) then recurs under a different state of the other inputs. This also puts every ordered class through both directions, which backs up the fix for Finding 1.

## Closure table

| Earlier finding | Round 7 text | Result |
|---|---|---|
| CV8 · PR071 first-column partial invalidation on sparse draws | Isolated outward 3 px step, admitted only if C changes in each of the three new columns at frame n | **Closed.** The CV8 host, which repaints the first column on every edge move, fails the isolated step on 96 of 96 draws (measured). Size variants and direction variants remain open (rows 1 and Finding 1). |
| CV8 · AE029 inward partial X | Isolated inward 3 px step on X | **Closed** for the CV8 host (paper; X ≠ 0 in all three columns by admission). |
| CV8 · AE029 admission plane | "final linear composite at frame n, after layer translation and transparent crop"; "Each intermediate plane is compared with its own reference" | **Closed** (paper). |
| CV8 · first delivery after restore | Both rows: "compare the first delivered preview or export immediately after the restore … (a missing first plane fails)" | **Closed** (paper). It also decides counterexample 3. |
| CV8 · null at the current edge | PR071 null: "the mask includes the column at the current exclusive edge" | **Closed.** |
| RB15 · Undo restores a revision counter | Both rows: "Undo once, then apply a different drawn value of the undone edit's class" | **Closed with a gap.** A counter-keyed cache serves the undone step's plane for the replacement value. That fails whenever the two states differ. The text does not say how the replacement value is drawn, recorded or checked for a visible change. PR071's source class has only Q as an alternative, which is the pre-walk value. The grey move has no second "diagonally opposite" sample, and neither does AE029's (−1,dy) translation. Fix: "Draw the replacement like the walk value, distinct from it and from the pre-walk value, and record it. Admit the draw only if the replacement state's reference differs from the undone state's by more than 2e-5." |
| CV5 · draw admission | 448-transition admission | **Closed.** My generator admitted every draw after 35.4 candidates on average. The smallest admitted transition over 96 draws is 8.2e-4 (measured, under my approximation of the plate rules). |
| CV6 · W1–W5 | Pre-walk restore per sink, sink-named receipts, witness rows kept under both T signs, AE029 grey at m−6 or less, closed list of seven classes | **Closed** (paper). W5 stays a declared scope limit. |
| CV4 · edge-blind mix, T refusal, Q identity, sentinel, B thumbnail | Unchanged from round 6, as CV8 checked | **Closed** (paper). |

## Has the template converged?

**No. The multi-draw rule cannot end the stale-cache class by itself.**

**The structural reason.** Eight draws turn a per-draw escape probability p into p⁸. That helps only when a fault is detectable on a fixed fraction of draws. A cache fault shows up only when the run *issues* the edit that triggers it, *and* the stale region happens to hold content.

- **Direction (Finding 1).** The text never issues the other direction, so p = 1 and p⁸ = 1.
- **Region shape (counterexample 1).** Plates are sparse, so whether the stale region holds content is up to the draw. p stays near 0.85, so p⁸ ≈ 0.28.
- **Level grid (Finding 2).** The fault lies in values the distribution never produces, so p = 1.

All seven rounds found faults of these three kinds.

**What would end it.** Close each fault family with a deterministic witness, not with draw luck:
1. **Region:** use dense plates. Every sample above threshold with continuous levels makes every column change: 128 of 128 measured, against 3 columns forced by today's admission. Any stale region on any delivered edit then fails.
2. **Direction and size:** every ordered class moves both ways. Small discrete domains are enumerated: edge steps of 1, 2 and 3 px.
3. **Keys:** a return pass revisits each (class, value) under another state.
4. **History counters:** Undo, then a replacement that is recorded and checked for a visible change (already present).
5. **Values:** continuous levels with stated witnesses.

The template can then claim completeness against that written fault model, not against "every reviewer so far". No finite walk proves a cache correct.

## Reproduction and limits

**Measured.** The scratch Rust is at [~/.cache/cv10-1213/src/main.rs](/home/ash/.cache/cv10-1213/src/main.rs): dependency-free, no comments, 812 lines. I built it with `cargo build --release --offline -j 3` and ran `./target/release/cv10 96 c101213`. The output is in [run96.log](/home/ash/.cache/cv10-1213/run96.log); the full run takes 71 s.

Where things are in the probe:
- **Plate rules and admission** (`plate`, `admitted`). The admission check covers all 448 transitions plus the isolated 3 px step.
- **Hosts** (`repaint`, `run_host`, `class_value`, `inward_control`).
- **Guests** (`f16`, `guest`, `guest_check`).
- **AE029 stack** (`ae_stack`) and the **dense control** (`dense`).

The first three admitted draws are printed with every value and their order.

**Approximations (hypothesis).**
- **PR071 plates are fuller than the rule requires.** They always carry 9 impulses: 4 border, the witness and a cluster of 4. The cluster sits 3 px from a border impulse. More impulses means more halo, so counterexample 1's measured pass rate is if anything low.
- **The replacement edge value after Undo** is drawn uniformly from the other two steps.
- **AE029 is mostly paper.** Only the guest-on-stack check ran, on simplified plates.
- **Counterexample 2** assumes one cache shared by every delivery in a session, keyed on the last edit.

**Unverified.** No app, cache, guest, receipt, CLI, queue, EXR or ProRes round trip ran. The hosts are paper counterexamples checked against independent reference arithmetic. CV7's feasibility witness was not used. I wrote only this report and scratch under `~/.cache/cv10-1213/`.

Verdict PR071: reject da69cf6136864e80
Verdict AE029: reject 7bf3958da60c03da
