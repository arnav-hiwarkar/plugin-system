# CV13 · Round 9 confirmation of PR071 and AE029

**13 December 2026, 18:29–18:40 UTC · Review 2 of 2 · Opus High.** Both rows are rejected, each on a one-sentence text fault. AE029: a correct guest on the pinned EffectCraft host fails every EXR export delivery, because round 9's negative-green sample meets the writer's floor at 0. Both rows: the stated credited input range ends at drawn bounds, so a guest that clamps inside it, near an end, passes with probability up to 0.70 over eight draws. PR071 also never requires a partly transparent pixel to receive halo; that guest is caught only through E8 across rows. The three wrong implementations in the brief all fail. CV9's and CV11's findings are closed in the row text.

**Sources and hashes.** plugins-home is at `e7cd687`. The rows last changed in `10c5b67`. The installed rows are [PR071:71](../joins/filmcraft.tsv#L71) and [AE029:30](../joins/effectcraft.tsv#L30). `tools/xtask/target/debug/xtask joins docs --hash` prints `65859fdeee1b5a42` and `7aadbbfcc67f5d3d`, the hashes in the brief. Reference: [Coverage v1](../../../redesign/pair/README.md#L39-L50), [N2 fixture](N2-writer-path.md#L74). App pins: plugins-effectcraft `c365cc90aa69`, plugins-filmcraft `05825bc05f5a`, read with `git --no-lazy-fetch show`. History: [CV11](CV11-gates-confirm.md), [CV9](CV9-gates-confirm.md), [CV10](CV10-gates-confirm.md), [CV7](CV7-gates-confirm.md), [CV8](CV8-gates-confirm.md), [RB15](RB15-tp-review.md), [CV5](CV5-gates-confirm.md), [CV6](CV6-gates-confirm.md), [CV4](CV4-gates-confirm.md), [MX2](MX2-mx1-challenge.md).

## Finding 1 · AE029 cannot be passed by a correct implementation on the pinned writer (decision-changing for AE029)

**The clash (source, measured arithmetic).** Round 9 adds to every AE029 plate an opaque sample with green drawn in [−0.5,−0.05]. Coverage v1 adds halo to red only, so that sample's reference output keeps its negative green. AE029 then requires, on every sink including the CLI and queue EXR exports:
- "After every walk step on every sink every RGBA sample matches the untiled reference for the current inputs within 1e-5";
- C3: "Independently decode closed files and compare all channels to H".

The pinned EffectCraft EXR writer floors colour at zero before writing: `let lin3 = |c: [f32; 3]| dec.apply(c.map(|v| v.max(0.0)));` with the source comment "Colour is floored at 0 but not capped at 1" (plugins-effectcraft `c365cc90aa69` `crates/export/src/lib.rs:435-440`). N2 records the same fact and, for that reason, checks the EXR bridge only as a "nonnegative bridge plate", with "the full signed input case … checked at the kernel boundary" ([N2:76](N2-writer-path.md#L76), [N2:133](N2-writer-path.md#L133)).

So with an exact guest and an exact host, the decoded EXR green at the negative-green sample is 0 where the reference is between −0.5 and −0.05. The error is at least 0.05, which is 5,000 times the 1e-5 tolerance. Every export delivery in every draw fails. The negative-red sample fails too whenever red plus its halo stays below zero. The probe reproduces the arithmetic: reference green −0.300000, written 0.000000.

**Why it matters.** The brief allows accept only if an admitted draw exists that a correct implementation can pass. As written, none can on the export sinks. A runner would report AE029 failed for the right software. The row would push someone to "fix" the writer's documented floor, or to drop the export sinks.

**Minimal fix (AE029 only).** Add one sentence after "The credited input range runs from −0.5 …":

> On the EXR export sinks the reference is the same composite with each un-premultiplied RGB channel floored at 0 before re-premultiplying, as the writer does (export/src/lib.rs:435-440). The signed comparison holds on every layer-space plane, every handoff and the preview.

The preview half of that sentence is **unverified**: I did not trace whether EffectCraft's preview path keeps negative values. If it does not, the signed comparison belongs only on the layer-space planes and handoffs, which the row already hashes and compares.

**PR071 is not affected as far as I traced.** PR071 compares the writer-input linear plane, which sits before the over-black conversion. Its decoded comparison already clamps through code(). The held runs use only the live clip, not the EffectCraft EXR handoff. I found no floor in FilmCraft `crates/render/src/lib.rs` at `05825bc05f5a`. I did not trace FilmCraft's EXR import decoder for a floor on negative input (**unverified**). If that decoder floors, PR071 has the same problem at the source.

## Finding 2 · PR071 never requires a partly transparent pixel to receive halo (gap, not decision-changing on my reading)

**The guest.** It computes alpha as `min(1, a + h)` ("additive light") instead of Coverage v1's `a + (1 − a)·min(1, h)`. This is a natural way to write a glow. The two agree when a is 0 or 1. They differ only at a partly transparent pixel with 0 < h < 1, by a·h.

**Why PR071's own clauses mostly miss it.**
- The only partly transparent samples in PR071's held plates are the one to three blacks with alpha in [0.1,0.9]. No rule puts one next to an impulse above threshold. The lit row must stay at least 3 px from every other non-clear sample, so a black never gets halo from it.
- The cluster may reach h ≥ 1 "at a clear or black pixel". At h ≥ 1 both formulas give alpha 1, so even a black there sees no difference.
- The negative samples, greys, impulses and the lit row are all opaque.
- In the fixed N2 cases, PR071 checks red anchors and decoded RGB. "Alpha is checked only in the linear planes", but no fixed case compares a linear plane with R. N2's black at (73,24), with alpha 0.25 beside the level-10 impulse, would catch the guest: 0.4375 against 0.5 at s = 0.25. PR071 never reads it.

**Measured (probe, hypothesis model).** With random placement under the row's rules, 3.4 % of draws put a black beside an impulse above threshold, across P0, P1, P2 and Q. **The guest passes 3,795 of 5,000 eight-draw runs (0.759).**

**Why I do not reject PR071 on it.** The guest is the frozen module. PR071 binds the live entry to the E8 freeze's module digest, and case F5 reruns "E8, cases 1 to 4 and the held clause" in clean installed builds. AE029's C1 is one of E8's positives and checks "At (73,24) alpha at 0.50 is 0.625". The additive guest gives 0.75 there, so it fails deterministically, on the same module digest. A guest that behaves differently in each host, with identical bytes, would be contrived. So the catch depends on a cross-row reference, not on PR071's own text.

**Minimal fix (PR071).** In the held plate rule, add: "one black sample sits at Chebyshev distance 1 from an impulse above threshold, at a pixel where 0 < h < 1." Or state in F4 that each live frame's writer-input linear plane equals R of the N2 plate within 1e-5 in all four channels.

## Finding 3 · The stated credited ranges end at draw bounds, not at fixed witnesses (decision-changing for PR071, and for AE029 at its lower end)

PR071 says "the credited input range is red in [−0.5,16] and green in [−0.5,0]". Both ends are drawn bounds. A guest that saturates or clamps inside the stated range, but close to an end, is rarely presented with an input that reaches it:

| Guest | PR071 pass, eight draws (32 samples) | AE029 pass, eight draws (40 samples) |
|---|---:|---:|
| min(red, 15.5) | 0.062 | n/a: AE029's ceiling is "the largest level the row presents" |
| min(red, 15.75) | 0.256 | n/a |
| max(red, −0.48) | 0.233 | 0.162 |
| max(red, −0.495) | 0.699 | 0.640 |

These guests are contrived: they clamp at a value no real pipeline picks. Still, each is wrong inside the range the row credits and passes eight draws with non-negligible probability, which is the brief's reject rule. This is the only reason PR071 is rejected. The fix is cheap. Either put a fixed endpoint witness on one plate per draw (one impulse at exactly 16, and the negative-red and negative-green samples at exactly −0.5), or state the credited range per draw as the hull of the values presented, as AE029 already does at the top. Monotone saturation and clamping are then closed exactly. A guest that is wrong only on an inner sub-interval is a backdoor, which no finite draw closes.

**Also in PR071's range sentence:** "green in [−0.5,0]" understates what is tested. The opaque greys present green in [0.1,0.95], and the entry-plane comparison checks them. It should read "green in [−0.5,0.95]", and blue likewise in [0,0.95].

## The three wrong implementations in the brief

| # | Implementation | PR071 | AE029 | Deciding clause |
|---|---|---|---|---|
| 1a | Guest clamps negative red to 0, not green | **Fails, p = 1** | **Fails, p = 1** | PR071: "every entry plane … equals R of the plane it consumed within 1e-5 at every pixel". AE029: "Compare every RGBA sample against independent untiled Coverage v1 … within 1e-5". Every plate has a red sample in [−0.5,−0.05] next to an impulse. The guest's error there is \|red\| ≥ 0.05 (probe: 0.200 at red −0.2). In AE029 the full-mask runs present X equal to the source. |
| 1b | Guest clamps negative green, not red | **Fails, p = 1** | **Fails, p = 1** | The same clauses, through the negative-green sample. Its reference green stays negative because halo adds to red only (probe: error 0.300). |
| 2 | Host with stale feather fringe only when feather is on and the layer is translated | **Uncredited.** PR071 fixes feather at 0 ("mask feather 0 with no expansion or inversion"). | **Fails, p = 1** | AE029's covering array. With classes A B W F T G, F and T sit in columns 4 and 5. The states give (F,T) = (0,1) in 110011 and 101010, (1,0) in 100101 and 011101, (1,1) in 011110, and (0,0) at the baseline. In state 011110 the six edge steps run at 2 px feather with the layer at (−1,dy). Admission forces "each of these steps changes X by more than 2e-5 in every column it crosses in every state", and "each is compared". The stale fringe differs by the weight change times the lit-row red, at least 1/3. The probe checked all 15 column pairs of the array: each shows all four value pairs. |
| 3 | Guest exact up to red 16 that saturates above 16 | **Uncredited, as declared.** No PR071 input exceeds 16: the drawn impulse tops out at 16, the lit row at 1.5, and the fixed N2 plates at 10. The adjustment entry consumes T(S_i) with no clip entry applied. The row says "Saturation or clamping outside it is uncredited". No clause contradicts this: the refusal names "display clamping before threshold", which the (1,1.5] samples and the (10,16] impulse catch. | **Uncredited** above the largest presented level, also stated. | PR071's credited-range sentence. Finding 3 covers saturation just below 16. |

## Closure table

| Earlier finding | Round 9 text | Result |
|---|---|---|
| CV11 F1 · comp-space damage host (AE029 0.23) | Edge steps repeated from five covering states | **Closed.** All pairs present in both rows' arrays (probe). (F,T)=(0,1), which is the comp-space host's trigger, appears in two states. |
| CV11 F2 · no negative sample; PR071 never above 10 | Negative-red and negative-green samples per plate; one PR071 impulse in (10,16]; credited range stated | **Closed for clamping guests**, but it opened Finding 1 in AE029. Range wording: Finding 3. |
| CV9 · near-binary16 legal draw (PR071) | One level in [9,10] at least 1e-3 from every binary16 value | **Closed.** L−1 is on the same 2⁻⁷ grid, so the excess also errs by at least 1e-3. At s = 0.33 every neighbour's halo errs by at least 3.67e-5, and the impulse pixel itself by at least 1e-3 (probe). |
| CV9 · AE029 short steps only on sharp masks | Six edge steps repeated at 2 px feather, each admitted on every column whose weight changes | **Closed** |
| CV9 · translation axes paired one fixed way | Two single-axis translation steps from the baseline in both rows | **Closed.** PR071 (dx+u,dy) and (dx,dy+v); AE029 (−1,0) and (0,dy). A cache keyed on one axis collides at the step that keeps it fixed. |
| CV9 · return step finds its class at baseline | Return pass skips classes already at baseline; order redrawn until its last class has a third value | **Closed**, together with MX2's undefined Undo branch |
| CV10 · one-direction repaint; 0.5-grid levels; fixed witnesses | Isolated 1, 2 and 3 px steps both ways from baseline, now also from five states; continuous levels | **Closed** |
| CV7 · AE029 admission on B's layer-space plane; reused PR071 entry plane hidden by the mask | Admission on the final composite after translation and crop; whole-plane entry comparison | **Closed** |
| CV8 · first column only; admission after translation; first delivery after restore; null at the current edge | All four still in the text | **Closed** |
| RB15 · Undo restores a revision counter | Undo step, then a recorded and admitted third value | **Closed** |
| CV5 · draw admission | 448 transitions, every-column edge admission, now in every covering state | **Closed (paper).** I did not build a fully admitted round-9 draw. The new constraints are local (two negatives beside impulses, one impulse in (10,16], one level in [9,10]) and fit CV9's worked draws on paper. |
| CV6 · W1–W5 | Unchanged | **Closed (paper)**; W5 stays a declared scope limit |
| CV4 · edge-blind mix, T refusal, Q identity, sentinel, B thumbnail | Unchanged | **Closed (paper)** |

## The two questions

**1. Are the remaining faults exactly the declared uncredited classes?** **Not yet, but close.** Three items lie outside the declared classes (three-way interactions, edit adjacency, the fixed inputs, host compositor caches):
- AE029's export comparison contradicts the pinned writer's floor (Finding 1). This is a reference error, not a missed fault.
- PR071's alpha formula is checked at partial alpha only by luck within its own text, and by E8 across rows (Finding 2).
- Both rows' credited-range endpoints are drawn, not fixed (Finding 3).

All three are one-sentence fixes. None needs a new walk, state or delivery class. After them, I found nothing outside the declared classes. CV11's state-conditioned faults of order three and above, edit adjacency, the fixed inputs and host compositor caches are declared in both rows.

**2. Executable by a person, or only by a runner?** **Only by a runner.** Counting compared deliveries per sink, per route, per draw:

| Step | PR071 | AE029 |
|---|---:|---:|
| First delivery after restore | 1 | 1 |
| Isolated edge steps, each with its restore | 6 × 2 = 12 | 12 × 2 = 24 |
| Translation steps, each with its restore | 2 × 2 = 4 | 2 × 2 = 4 |
| Five covering states: set state, six steps, restores | 5 × 13 = 65 | 5 × 13 = 65 |
| Restore, prime, warm hit | 3 | 3 |
| Seven walk edits, Undo, third value | 9 | 9 |
| Return pass (at most) | 7 | 7 |
| **Total** | **about 101** | **about 113** |

Over 3 sinks, 2 routes and 8 draws that is about 4,800 compared deliveries for PR071 and 5,400 for AE029. PR071's export deliveries are three-frame ProRes exports, each decoded and hashed. Before any run, each draw also needs 448 reference transitions plus the edge admission in six states. A person cannot do this; a runner can, at 128×96 px.

## Reproduction and limits

**Probe.** [~/.cache/cv13-1213/src/main.rs](/home/ash/.cache/cv13-1213/src/main.rs): dependency-free Rust, no comments. Output: [run.log](/home/ash/.cache/cv13-1213/run.log).

```sh
cd ~/.cache/cv13-1213
TMPDIR=$PWD/tmp cargo build --release --offline -j 3
./target/release/cv13 40000
```

```text
covering array: 15 column pairs, 0 missing a value pair
AE029 F,T columns 3 and 4: 4 of 4 value pairs
PR071 W,T columns 1 and 2: 4 of 4 value pairs
PR071 additive-alpha guest: 1389 of 160000 plates expose it, 1375 of 40000 draws expose it (p=0.0344), eight-draw runs passing 3795 of 5000 (0.7590); (1-p)^8=0.7559
N2 (73,24) black alpha 0.25 at s=0.25: exact 0.437500, additive 0.500000
N2 (73,24) black alpha 0.25 at s=0.5: exact 0.625000, additive 0.750000
PR071 guest min(red,15.5): pass over 8 draws x 4 plates = 0.0618
PR071 guest min(red,15.75): pass over 8 draws x 4 plates = 0.2562
guest max(red,-0.48): pass PR071 (32 samples) 0.2334, AE029 (40 samples) 0.1623
WI1: negative-red sample ref red -0.040000, red-clamping guest 0.160000 (err 0.200000); negative-green ref green -0.300000, green-clamping guest 0.000000 (err 0.300000)
AE029 EXR writer floor v.max(0.0): reference green -0.300000 written as 0.000000, error 0.300000 > 1e-5
PR071 [9,10] level at least 1e-3 from binary16: smallest excess error 0.001000, smallest halo error at s=0.33 3.667e-5
```

**Approximations (hypothesis).** The plate model places 6 to 9 impulses, four of them on the borders, plus a three-impulse cluster, the isolated level-2 impulse and one to three blacks, all uniformly. It leaves out the pair-distance, lit-row and grey rules. The lit-row rule only pushes blacks further from halo, so the 0.759 is if anything an underestimate of the guest's pass rate. Q counts as a fourth plate. Translation does not add exposure, because B = T(S) keeps each neighbourhood.

**Unverified.**
- No app, guest, cache, receipt, CLI, queue, ProRes or EXR run took place.
- Finding 1 rests on the pinned writer source and N2, not on an export run.
- I did not trace EffectCraft's preview path or FilmCraft's EXR import decoder for negative-value handling.
- Finding 2's cross-row closure assumes F5's "rerun E8" includes AE029's C1 positives on the same module digest.

I wrote only this report and scratch under `~/.cache/cv13-1213/`.

Verdict PR071: reject 65859fdeee1b5a42
Verdict AE029: reject 7aadbbfcc67f5d3d
