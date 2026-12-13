# CV11 · Round 8 confirmation of PR071 and AE029

**13 December 2026, 18:14–18:30 UTC · Review 2 of 2 · Opus High.** Both rows still pass a wrong implementation with high probability. The two findings:

1. **AE029 host (measured).** A plausible host passes eight AE029 draws with probability 0.23. On a sharp mask edge move, it computes the damaged columns in comp space and applies them to the layer-space cache. A feathered mask gets a full rebuild. The fault only shows when the edge moves while the layer is translated and the feather is off. That state comes up only when the drawn order happens to put T before E and F after E.
2. **Guest that clamps out-of-range input (paper, probability 1).** A guest that clamps negative input RGB to zero passes both rows, because no plate holds a negative sample. Coverage v1 requires one. In PR071, a guest that clamps input red at 10 also passes, because no PR071 entry ever sees red above 10.

The three hard counterexamples in the brief all fail, two of them deterministically. CV10's findings, and CV7's, are closed in the row text.

**Sources and hashes.** plugins-home is at `06cec51`. The rows last changed in `37aa37b`. The installed rows are [PR071:71](../joins/filmcraft.tsv#L71) and [AE029:30](../joins/effectcraft.tsv#L30). `tools/xtask/target/debug/xtask joins docs --hash` prints `8c32ab4b07ba99cc` and `ff6034b78c9d4766`. These match [FilmCraft gates:2–5](../gates/filmcraft.tsv#L2) and [EffectCraft gates:2–5](../gates/effectcraft.tsv#L2). Reference: [Coverage v1](../../../redesign/pair/README.md#L39-L50). History: [CV10](CV10-gates-confirm.md), [CV7](CV7-gates-confirm.md), [CV8](CV8-gates-confirm.md) and [RB15](RB15-tp-review.md).

## Finding 1 · AE029 passes a comp-space damage host, p ≈ 0.23 over eight draws (decision-changing for AE029)

**The host.** It keeps the layer-space masked input X in cache, as EffectCraft does today: the layer key leaves out the transform, because the transform is applied later (plugins-effectcraft `c365cc90aa69` `crates/render/src/cache.rs:962-967`). On top of that cache it adds incremental mask invalidation:
- A sharp rectangle whose only change is the edge position repaints only the damaged columns.
- Any feathered mask, and every other edit, gets a full rebuild. Undo restores a snapshot.

The bug is in how the damaged columns are found. The host computes them in comp space, after the layer transform, then applies them to the layer-space cache without mapping them back. At translation (0,0) the two spaces agree, so the result is exact. At the walk's translation (−1,dy), the repainted columns are one column off. Layer column m−1 keeps its old X on an inward move and stays empty on an outward move.

The host is a hypothesis. EffectCraft at the pin has no damage tracking; `crates/render/src` has no dirty-rect code (`git grep` over `dirty` and `damage`). Damage tracking in comp space is a common compositor design, though, and it is the next thing a host would add on top of a whole-layer cache.

**Why every clause misses it.** The fault fires only on a sharp edge move with T applied and feather 0:
- The isolated 1, 2 and 3 px steps all run from the restored baseline. There T is (0,0) and feather is 0, so they are exact.
- The Q sequence moves the edge to x<m−1 with T at zero.
- The translated full-mask control has no mask edge.
- The walk's edge step fires only when T comes before E in the drawn order and F comes after.
- The return pass restores E with T still applied, and F already back at 0, in exactly the same orders.
- Undo plus the third value adds no new orders. With E last, F comes before it. With F last and E sixth, the order is still T<E<F.

So a draw catches the host only when the drawn order puts T before E before F. That happens with probability 1/6. When it does happen, the catch is certain. Admission forces X ≠ 0 at column m−1, because the isolated inward 1 px step must change that column. The host then fails three checks:
- the intermediate-plane comparison;
- the A dispatch input hash;
- the final composite.

**Measured.** The probe models the whole sink protocol: three sinks, restore, the six isolated steps, prime, walk, Undo and third value, then the return pass. It runs the lit row in layer space against an exact reference.

| Host | Per-draw pass | Eight-draw runs passing |
|---|---:|---:|
| Exact (control) | 1.0000 | 20000 / 20000 |
| Comp-space damage | 0.8342 | **4628 / 20000 = 0.2314** ((5/6)⁸ = 0.2326) |
| Same, with feather given a third value | 0.8342 | 0.2314 |

**Minimal fix (both rows, since PR071 has the same exposure with other classes).** Add one sentence after the isolated edge steps:

> Repeat the six isolated edge steps from each of the five further states below, restoring after each. Each state sets every other walk class to its pre-walk value (0) or its walk value (1). Across the six states, including the baseline, every pair of classes takes all four value pairs (a strength-2 covering array). With classes in the row's walk-list order minus the edge, the states are 110011, 101010, 100101, 011110 and 011101. Admit the draw only if each step changes C (PR071) or X (AE029) by more than 2e-5 in every crossed column in every state.

This costs 30 more deliveries per sink. With the sweep, the comp-space host passes 0 of 24000 draws. The feather-blind and primed-opacity edge hosts in AE029, and the primed-opacity host in PR071, also drop from 0.5 per draw to 0. The exact host still passes 24000 of 24000 ([sweep3k.log](/home/ash/.cache/cv11-1213/sweep3k.log)). The probe checked the array: any two columns show 00, 01, 10 and 11.

## Finding 2 · Out-of-range input is never presented (decision-changing for both rows)

**Negative RGB (both rows, probability 1).** Coverage v1 says the fixture must "include negative and over-range RGB" ([README:39](../../../redesign/pair/README.md#L39)). It sets `rgb_out = rgb_in + light`, so a negative sample passes through with the halo added. No sample in either row is negative:
- The N2 plates and the C1–C5 plates are not negative.
- The drawn impulses, lit rows, blacks, greys, sentinels, Q and P′ are not negative.

A guest that clamps its input to [0,∞) before the kernel is exact on every input either row presents. So is a host that clamps negatives on decode before handoff. Both are common sanitising steps. Both are wrong under Coverage v1. PR071's refusal names "display clamping before threshold". A one-sided clamp at zero is exactly that kind of fault, and the row cannot see it.

**Red above 10 (PR071 only, probability 1).** Every PR071 entry input has red at most 10:
- The clip entry consumes S_i, with L in (1,10] and lit samples in (1,1.5].
- The adjustment entry consumes B = T(S_i), with no clip entry applied.
- The N2 and caption fixtures peak at exactly 10 ([N2:74](N2-writer-path.md#L74), [N2:141](N2-writer-path.md#L141)).

So a guest that reads red as min(red, 10) is exact on every PR071 input. Real HDR highlights go well above 10. AE029 catches this guest: in the C2 stack, B consumes A's plane, where the N2 impulse reads 10 + 0.5 = 10.5. B's whole-plane comparison with R then differs by about b/9 × 0.5.

**Minimal fix.** Add to each row's plate rule:

> Each plate also holds one opaque sample with red drawn in [−0.5,−0.05] and one with green drawn in [−0.5,−0.05]. Each sits at Chebyshev distance 1 from an impulse above threshold, so it receives a halo. Its other neighbours follow the existing distance rules.

PR071 also needs:

> One impulse per plate has L drawn in (10,16].

The 16 ceiling keeps the f32 spacing at or below 1.9e-6, so the 1e-5 absolute tolerance still holds. Field 9 of each row should then state the credited input range, red in [−0.5,16] for PR071. That makes clear that saturation above the drawn ceiling is uncredited. Any finite ceiling admits a guest that saturates just above it, so the range has to be stated rather than closed.

## The three hard counterexamples

| # | Implementation | PR071 | AE029 | Deciding clause |
|---|---|---|---|---|
| 1a | Host exact on isolated steps, stale on an edge move made at any point after an opacity change since prime | **Fails, p⁸ = 0** (measured, 0 of 160000 draws pass) | **Fails, p⁸ = 0** (measured) | The return pass. If W comes after E in the walk, the reverse pass restores W before E. Every order therefore moves the edge after an opacity change. |
| 1b | Same, but only when the edge edit comes *immediately* after the opacity edit | **Fails mostly** (measured: 0.594 per draw; 342 of 20000 eight-draw runs pass, 0.017). Triggers are an adjacent W→E in the walk, an adjacent E→W in the walk (because of the return pass), and a first-walked W followed by the next sink's first isolated step. | **Fails** (measured: 0 of 20000 runs pass). AE029's hosts also fail on feathered edge moves, so this host is caught more often. | "After every walk step … equals C" and "each isolated … step … compared". Probability 1.7 %, not deterministic. |
| 2 | Cache keyed on the plate's bounding box of non-clear samples (plus strength and mask) | **Fails, probability 1** (paper) | **Fails, probability 1** (paper) | The key never changes for content edits. The border impulses at x=0, x=127, y=0 and y=95 already fix every plate's box to the full frame, with or without the lit row. So the Q swap at equal strength collides. It fails "the swapped run has a fresh dispatch receipt, not a cache hit … consumed-input hash is Q's" (PR071) and "Require fresh dispatch … including Q" (AE029). The reuse-receipt hash rule and the R comparison fail it as well. The grey move collides too, and admission makes that step visible. In the brief's other reading, damage is clipped to that box. A full-frame box clips nothing, so that host is correct, not wrong. |
| 3 | Guest exact for levels ≤ 4 that saturates the excess above 4 | **Fails, probability 1** (paper). The fixed case 1 impulse is 10. At s = 0.25, h = 0.25 × 3/9 ≈ 0.083 instead of 0.25, so the code is far below 137 ± 8. The held cluster rule (summed excess × s/9 ≥ 1) also fails. | **Fails, probability 1** (paper). C1 requires red = strength at (25,24) from the impulse at 10. | The fixed N2 anchors and the held cluster rule. The same saturation moved to 10 passes PR071 (Finding 2). |

The comp-space host of Finding 1 is not one of these. It passes because the fault needs two other classes in a particular state.

## Closure table

| Earlier finding | Round 8 text | Result |
|---|---|---|
| CV10 F1 · edge repaint correct in one direction | Isolated 1, 2 and 3 px steps, outward and inward, each from the restored baseline. Admission requires every crossed column to change. | **Closed at the baseline state.** The one-direction hosts fail at the opposite step. It is still open in non-baseline states (Finding 1). |
| CV10 F2 · PR071 half-precision or knee guest on 0.5-grid levels | L continuous in (1,10], at least one level in (1,1.5) and one not exact in binary16. The lit row is continuous in (1,1.5]. | **Closed.** CV10 measured a binary16 guest failing 32 of 32 draws under continuous levels. The knee guest culls the whole lit row, so it fails every draw. The "not exact in half precision" wording is weaker than CV10's 2e-5·9/s margin. With 18 to 27 continuous impulses per draw, the distribution carries it (paper). |
| CV10 CE1 · first-column repaint on 1–2 px | Every crossed column must change at all six isolated steps | **Closed**, deterministic at the baseline state |
| CV10 CE2 · (class, value) key | Third value distinct from every value the class has held. Return pass. | **Closed** (paper). The return pass restores E to x_m under a non-baseline state, while the isolated steps already stored (E, x_m) at baseline. A shared key collides, and admission makes the difference visible. |
| CV10 CE3 · cross-sink reuse | Unchanged | **Closed** (paper, as CV10) |
| CV10 RB15 gap · replacement after Undo not drawn or recorded | "a third value of the undone edit's class drawn by its own rule and distinct from every value that class has held … record it, admit it like a walk step" | **Closed.** There is a small ambiguity: AE029's feather has no stated rule for a third value. The probe shows the verdict does not depend on it. Name feather alongside the grey move in the "no third value" list. |
| CV7 · AE029 admission on B's layer-space plane | "final linear composite at frame n, after layer translation and transparent crop", and "each intermediate plane is compared with its own reference" | **Closed** |
| CV7 · sparse plates let a short repaint pass | Full-width lit row, plus every-column admission on all six isolated steps | **Closed** at the baseline state |
| CV7 · PR071 shortened warm entry plane | "every entry plane, dispatched or served from cache, equals R of the plane it consumed within 1e-5 at every pixel" | **Closed** |
| CV8 · first column only, admission after translation, first delivery after restore, null at the current edge | All four remain in the text | **Closed** |
| RB15 · Undo restores a revision counter | Undo step plus a recorded, admitted third value | **Closed** |
| CV5 · draw admission | 448-transition admission, now with every-column edge admission | **Closed** (paper). I did not construct a fully admitted round-8 draw. CV7's worked draws plus one lit row fit the rules on paper: the lit row is at distance ≥ 3 from everything else, and the row bound keeps it in frame under both T signs. |
| CV6 · W1–W5 | Unchanged | **Closed** (paper). W5 stays a declared scope limit. |
| CV4 · edge-blind mix, T refusal, Q identity, sentinel, B thumbnail | Unchanged | **Closed** (paper) |

## The two questions

**1. With fixed witnesses, is any class of stale-cache fault still reachable only by luck?** Yes: **state-conditioned faults**. These are faults in one class's incremental path that fire only when other classes hold particular values.

The fixed witnesses cover the edge at one state only, the baseline. The walk visits other states in a random order, and the return pass revisits them in reverse. Take a fault conditioned on k other classes: j of them must sit at their walk value and k−j at their pre-walk value. The walk and the return pass trigger it in the same draws, so a draw triggers it with probability j!(k−j)!/(k+1)!:

| Condition | Per draw | Escape over 8 draws |
|---|---:|---:|
| one class on | 1/2 | 0.004 (measured 0.004 for "edge repaint with primed opacity") |
| one on, one off | 1/6 | **0.23** (Finding 1, measured) |
| two on, one off | 1/12 | 0.50 |
| three on, one off | 1/20 | 0.66 |

One more luck class is **history adjacency**: a fault that fires only when one edit comes immediately after another, such as counterexample 1b. The sweep does not reach it, because it depends on edit order, not on state. It escapes PR071 in 1.6 % of eight-draw runs (measured, before and after the sweep). Closing it means running each ordered pair of class edits back to back, 42 pairs per sink. I rate it low priority: it needs a host that remembers the previous edit class.

The same holds for any class with a local path, not only the edge. Examples are PR071's grey and sentinel moves, which a damage-tracking host would repaint locally, and AE029's grey move. A strength-2 covering array closes every fault conditioned on at most two other classes, deterministically, with 6 states. Strength 3 needs 12 states for 6 classes. Only enumerating all 64 states for each of the seven edits closes every order. That is the 448 transitions admission already computes in reference, at 448 deliveries per sink per draw. I recommend strength 2 for every class's edit (6 × 7 × 2 = 84 deliveries per sink, counting the restore). Also state in X67 that interactions of order three and above are uncredited.

**2. Which remaining faults live in host-owned compositor caches that no row text can reach without enumerating them?**
- **Damage and invalidation regions that cross coordinate spaces.** Layer space versus comp space (AE029; `cache.rs:962-967` keys the layer without its transform). Source versus sequence space under Motion (PR071). These are state-conditioned, as in Finding 1.
- **Per-sink compositor state.** Preview tiles and textures, the export frame cache, and the encoder or writer reuse. The rows reach these only through the drawn order on each sink, because every sink uses the same order.
- **Caches keyed on the fixed, uncredited inputs.** PR071: clip speed, time remap, clip and track opacity, blend, feather, Motion scale and rotation, colour management. AE029: remap, stretch, layer opacity, blend, expansion, inversion, effect order, colour management. The rows declare these uncredited. No walk can reach them without enumerating them.
- **Cache lifetime and eviction under memory pressure.** No row changes memory budget or eviction order. A fault that serves a stale entry only after an eviction and refill never fires at 128×96 px.
- **GPU texture-pool reuse.** PR071's masked adjustment declines the GPU plan (render/src/plan.rs:338-345, as cited by the row), so on PR071 only the unmasked clip runs reach it. AE029 runs no GPU route.

## Reproduction and limits

**Probe.** [~/.cache/cv11-1213/src/main.rs](/home/ash/.cache/cv11-1213/src/main.rs): dependency-free, no comments. Build and run:

```sh
cd ~/.cache/cv11-1213
TMPDIR=$PWD/tmp cargo build --release --offline -j 3
./target/release/cv11 20000 c111213 > run.log          # about 4 min
./target/release/cv11 3000 c111213 > base3k.log
./target/release/cv11 3000 c111213 sweep > sweep3k.log  # with the covering-array fix
```

Each run reports, for every host, the per-draw pass rate, the triggered fraction, and the fraction of eight-draw runs that pass. Logs: [run.log](/home/ash/.cache/cv11-1213/run.log), [base3k.log](/home/ash/.cache/cv11-1213/base3k.log) and [sweep3k.log](/home/ash/.cache/cv11-1213/sweep3k.log).

**Approximations (hypothesis).**
- The probe models one lit row, not whole plates. That is enough because admission guarantees content in every crossed column at the baseline, and the lit row keeps it in every walk state. Opacity is never zero, and the AE029 grey stays at column m−6 or less.
- AE029's 2 px feather averages three taps, as the row says. The optional 1 px third value is a 1-2-1 average.
- Strengths A and B and the grey move are modelled as full rebuilds. Under the hosts tested, they cannot change the edge columns.
- Undo is a snapshot restore. The same drawn order is used on all three sinks.

**Unverified.** No app, guest, cache, receipt, CLI, queue, EXR or ProRes run took place. Findings 1 and 2 describe hypothetical implementations, checked against independent reference arithmetic. The clamp guests in Finding 2 are argued on paper from the stated plate rules. I wrote only this report and scratch under `~/.cache/cv11-1213/`.

Verdict PR071: reject 8c32ab4b07ba99cc
Verdict AE029: reject ff6034b78c9d4766
