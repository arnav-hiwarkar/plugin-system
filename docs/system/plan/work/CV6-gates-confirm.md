# CV6 · Round 5 confirmation of PR071 and AE029

**13 December 2026, 17:35–17:50 UTC · Opus High · blind adversarial review of the row text.** I read [PR071:71](../joins/filmcraft.tsv#L71) and [AE029:30](../joins/effectcraft.tsv#L30) before any report. **Measured** at 17:35 UTC: `tools/xtask/target/debug/xtask joins docs --hash filmcraft PR071` printed `c30fcedf9c8d9ff7`, and `--hash effectcraft AE029` printed `b8ef3828534c7cb1`. Both match the [FilmCraft](../gates/filmcraft.tsv) and [EffectCraft](../gates/effectcraft.tsv) manifests. The rows sit over plugins-home `b53839e`. Arithmetic comes from a dependency-free probe, `~/.cache/cv6-1213/src/main.rs`, run with `cargo run --offline -j 3` and a release build. No app, guest, cache, receipt, CLI, queue, ProRes or EXR ran.

**Result: I reject both rows.** Round 5's walk is the right shape. But in both rows a cache that leaves out one input still passes every case, held clause, walk step and null on a legal draw. In AE029 the CV4 thumbnail host comes back unchanged. Each fix below is one or two sentences of row text.

| # | Row | Wrong host that passes | Clause it slips past | Kind |
|---|---|---|---|---|
| W1 | both | A cache used only by the export sinks, keyed without strength (and, in PR071, without mask, T and sentinel) | "on each sink independently … each alone and kept for later steps" with absolute edit targets | paper, decision-changing |
| W2 | PR071 | The CV4 host: a composite cache keyed without the mask edge | the witness row is forced in frame for T but not for T′=(dx,−dy) | measured, decision-changing |
| W3 | AE029 | The CV4 host: B keyed on a 2×2-mean thumbnail of A | the reserved grey may lie outside the mask x<m, so its move changes nothing | measured, decision-changing |
| W4 | AE029 | A mask cache keyed without the rectangle edge | the edge moves outward into clear columns, which is visible only after the feather step | measured, decision-changing |
| W5 | both | A composite cache keyed without an input class the walk never edits | X67 asks for "every input class the row's operations read"; the rows walk seven | paper, decision-changing under X67 |

## W1 · Both rows · the export sinks replay no-op edits

**Text.** PR071: "on each sink independently (F2 preview, the F4 blocking CLI export and its --queue form …), prime the adjustment frames, verify a receipted warm hit, and apply the seven walk edits one at a time in the drawn order, each alone and kept for later steps". AE029: "on each sink independently (preview, CLI export and queue export), set the Add rectangle to x<m at opacity w with feather 0, prime, verify a receipted warm hit and apply the seven walk edits … each alone and kept for later steps".

**The gap.** Both runs are "in the same session". Edits are kept. Nothing restores the walked inputs before the next sink. Most edits name absolute targets. So on the CLI export and the queue the walk sets values that already hold:

| Row | Edits that are no-ops on sinks 2 and 3 | Edits that still change |
|---|---|---|
| PR071 | strengths to s′, opacity to w′, edge to x_m+e, T to (dx,−dy), sentinel to its new pixel, frame n back to P_n | only the reserved-grey move (it moves back) |
| AE029 | A to a″, B to b″, and the translation if read as absolute | opacity, edge and feather (the mask is reset), the grey move |

**Wrong host (paper).** The export path keeps its own plane cache, separate from preview. EffectCraft and FilmCraft both render exports through separate render calls, so this is a plausible build. Its key leaves out strength. In PR071 it also leaves out mask opacity, edge, T and the sentinel. Preview is correct. On each export sink the prime is cold and correct, the warm hit is genuine, and every later step either sets an unchanged value or moves the grey, which the key covers. Every whole-plane check passes, because nothing it ignores ever changes on that sink. The reuse receipts bind the true input hash. No null fires: "a composite survives any single walk edit on any sink" needs an edit that changes something. The brief's question "does each class reach every sink?" gets the answer **no** under the literal reading.

**Counterexample 3 (a hit served from another sink's entry, with a correct receipt hash).** It **fails** whenever that entry's plane differs from the reference for the current inputs. The 1e−5 whole-plane check after every step catches it. It **passes** when the planes are equal, and then no output is wrong. But the PR071 receipts do not name the sink. So the verifier cannot tell an export's "receipted warm hit" from a preview entry. AE029 says "No earlier hit or dispatch for another sink counts" in C5, but not in the walk.

**Minimal fix (both rows).** After "on each sink independently", insert:

> starting from the primed pre-walk inputs, restored before each sink through the same commands and checked against the reference, so every walk edit changes its input on every sink; each receipt names its sink, and no hit or dispatch from another sink counts as that sink's warm hit

## W2 · PR071 · the T edit can take the edge witness out of frame

**Text.** "an integer mask edge x_m in [12,116], with each plate's isolated level-2 impulse at source column x_m−1−dx and a source row that T keeps within rows 1 to 94". The walk later changes T to (dx,−dy). Nothing keeps the witness in frame under the new T. The draw also places the sentinel and the reserved grey only "after T".

**Legal draw (measured, all constraints asserted by the probe).** RV9 and CV2's plates with these changes: T=(3,8), x_m=26, the isolated level-2 witness at source (22,2) on every plate, and a red-4 impulse at (65,60) to keep a distance-3 pair. Each plate has 9 impulses. The cluster gives h ≥ 1.011 at (61,61). All four borders have a lit clear neighbour. The reserved grey is at (90,80) in an aligned block. Strengths are 0.337, 0.353 and 0.383, with n=1, w=0.50, s′=0.367, w′=0.70, e=1, and the sentinel moving from (41,60) to (41,70). The witness row is 2+8=10 under T, which is legal. Under T′ it is 2−8=−6, off the frame.

| Walk order | Edge step x_m → x_m+1 |
|---|---|
| edge before the T edit | changes 9 px over the three frames, up to 0.021277778 |
| T edit before the edge | changes **0 px** |

**Wrong host.** CV4's composite cache keyed without the rectangle position. With the T edit first, the edge step changes nothing, so the stale composite is exactly correct. Every other step changes a keyed input. So the host passes every clause whenever the seeded order puts T before the edge. That is half of all orders. The same loss of the witness can also make the opacity and strength steps blind. In this draw they stay visible only because the (0,10) border impulse lands inside the mask.

**Walk check (measured).** Over all 5,040 orders: with the witness at source row 2, 2,520 of 5,040 orders contain a step that changes no composite pixel (exactly those with T before the edge). With the witness at row 20, so that both 20+8 and 20−8 lie in [1,94], no order has a blind step, and every step changes at least 6 px.

**Minimal fix.** Replace "a source row that T keeps within rows 1 to 94" with:

> a source row that both T and (dx,−dy) keep within rows 1 to 94

Also, in the sentinel and reserved-grey rules, replace "after T" with "after T and after (dx,−dy)".

## W3 · AE029 · the reserved grey can sit outside the mask, and CV4's thumbnail host passes

**Text.** The grey sits "in an aligned 2×2 block (even x and y) whose other three samples are clear, at Chebyshev distance at least 3 from every other non-clear sample and outside every corner region". The walk runs with "the Add rectangle to x<m", and "X is mask times source once before threshold". Nothing puts the grey inside the mask.

**Measured.** I took CV2's AE029 seed on Pn=P1 (n=1), corner (46,25), and the stack companion at (−2,−1). Then A=a′=0.337, B=b=0.383, w=0.70, a″=0.347, b″=0.393, w″=0.65, e=1, dy=1. CV2's grey is at (90,85), in block (90,84)–(91,85), so it meets every constraint. With m=46 it is masked out.

| First walk step | Samples changed in A / B / composite | A's 2×2 thumbnail |
|---|---|---|
| A to a″ | 30 / 30 / 30 | changes |
| B to b″ | 0 / 30 / 30 | same, and A is the same |
| opacity to w″ | 30 / 30 / 30 | changes |
| feather 2 px | 9 / 12 / 12 | changes |
| translation (−1,1) | 0 / 0 / 39 | same, and A is the same |
| grey to (91,84) | **0 / 0 / 0** | same |
| edge to x<47 (W4) | **0 / 0 / 0** | same |

Moving the grey to (30,85), inside the mask, makes the grey step change 2 samples in A, B and the composite, while A's thumbnail stays the same. That is the case CV4 asked for.

**Wrong host.** CV4's host: B keyed on its own parameters plus a digest of A's 2×2 means. On CV2's seed it never serves a stale B. It passes in all 5,040 orders. With the grey at (30,85) it passes in none, although 2,520 orders still contain a blind step (the outward edge, W4). **CV4's AE029 finding is therefore closed only on draws whose grey happens to lie inside the mask.**

**Minimal fix.** Add to the grey rule:

> with both columns of its block at most m−6, so it keeps full mask weight in every walk state, and in frame after the (−1,dy) translation

## W4 · AE029 · the outward edge step can change nothing

**Text.** "an edge step e in {1,2,3}" and "the edge to x<m+e". The corner region [−4,3]² is clear except the owner at (−1,−1) and the companion. The mask applies before the effect. So columns m to m+e−1 change X only where the source is non-clear in those columns, in any row. Nothing requires that.

**Measured.** On the W3 draw, moving the edge before the feather step changes 0 samples. After the feather step it changes 9 in A, 12 in B and 12 in the composite, because the feathered weight at column m−1 goes from 2/3 to 1. So a mask cache keyed without the rectangle position passes whenever the seeded order puts the edge before the feather. That is half of all orders on this draw.

**Minimal fix.** Replace "the edge to x<m+e" with "the edge to x<m−e". The owner at m−1 then leaves the mask in every state. Its east probe (m,j−1) falls from its current value to zero. With that fix and the grey at (30,85), no order of 5,040 has a blind step. Every step changes at least 2 samples, and the thumbnail host fails in every order.

## W5 · Both rows · input classes the walk never edits

X67 says the walk applies "one kept edit at a time from every input class the row's operations read". The rows walk seven classes. A cache keyed on those seven passes, even if it leaves out any other input in the table below. Each input is read at the pinned source. So under X67's own words each is a finding (hard counterexample 1). Every class in the table is pinned for the whole walk, so the omission is invisible. The pixel check proves nothing about it.

| Class | Read where (pinned source) | PR071 walk | AE029 walk |
|---|---|---|---|
| Clip or layer time map (start, in point, speed) and the anim@1 evaluation time | FilmCraft `adjustment_layer` uses `item.effect_time_at(t)` for effects and masks (`crates/render/src/lib.rs:346–360` at `05825bc05f5a`, line 348); EffectCraft `content_times`, `masked_source` (`crates/render/src/pipeline.rs:1469–1497` at `c365cc90aa69`) | **missing** | **missing** from the walk (C2's shift is on a single preview placement, not the stack, not warm on export) |
| Mask feather | FilmCraft `falloff(sd + m.expansion, m.feather)` (`mask.rs:97,233`) | **missing** | walked |
| Mask expansion, inversion and mode | FilmCraft `coverage_at` (`mask.rs:213–234`); EffectCraft `masks.rs:1,195–199,278` | **missing** | **missing** |
| Layer opacity and blend mode (Normal mixes, other modes scale) | FilmCraft `opacity_blend`, `mix` vs `scale_by` (`lib.rs:374–389,438`) | **missing** | **missing** |
| Motion beyond the dy component (dx, scale, rotation, the adjustment's own Motion region) | FilmCraft `adjustment_region` (`lib.rs:379,396`) | only dy changes | translation only |
| Sentinel value and track order | upper-track composite | position only | not applicable |
| Effect order in the stack | EffectCraft `layer_key` covers earlier effects (`cache.rs:962–998`, cited by CV4) | not applicable | **missing** (A and B never swap) |
| Working colour space, export settings (`--scale`, `--quality`, format), CPU or GPU route | `FxCtx.working` (`lib.rs:360`); CLI export flags (`apps/filmcraft-cli/src/main.rs:80–92`) | **missing** | **missing** |

**Minimal fix (either one).**
1. Add edits so each class above changes once. Cheapest: a one-frame slip of the clip or layer under fixed keys (draw a fourth plate), feather 0→2 px in PR071, layer opacity 100%→w and inversion on and off, and A and B swapped.
2. Or state the closed class list in the row and the rest as uncredited. Use the AE029 custody sentence as the model: "Reuse credit covers only caches keyed on the walked classes. Caches that read time map, expansion, inversion, mode, layer opacity, blend, other Motion, colour space or export settings are not tested." Then X67 must say "every input class the row lists" instead of "every input class the row's operations read".

Option 2 is honest and short. Option 1 is what X67 as written demands.

## The three hard counterexamples

| # | Counterexample | PR071 | AE029 |
|---|---|---|---|
| 1 | Key covers the seven walk classes but omits an input no step changes | **Passes.** The inputs in W5 are read (cited source). This is a finding under X67. | **Passes.** Same, per W5. |
| 2 | Cache-free host: dispatches fresh every time | **Fails.** "prime the adjustment frames, verify a receipted warm hit" needs a hit on each sink. A host that hits once at priming and then flushes on every edit **passes**. It never serves a stale plane, so that is acceptable for correctness. Nothing in the walk requires reuse after an edit. The "consecutive dispatches differ" clause does not force reuse either: frame 2 of one step and frame 0 of the next differ. | **Fails** at "prime, verify a receipted warm hit". The flush-on-edit host **passes**, and that is acceptable for the same reason. |
| 3 | Receipt hash correct, plane served from another sink's entry | **Fails** if the plane differs from C for the current inputs (whole-plane 1e−5 after each step). **Passes** when the planes are equal, with no wrong output. The receipts do not name the sink, so the per-sink warm hit cannot be verified (W1 fix). | Same. C5's "No earlier hit or dispatch for another sink counts" is not in the walk (W1 fix). |

Is cache-free acceptable? A fully cache-free host fails both rows by design. I think that is right: without a forced hit the walk tests nothing about reuse. A host that flushes on edits is correct and passes. The walk then tests only dispatch correctness, which is fine.

## Closure of earlier findings in the row text

| Finding | Current clause | State |
|---|---|---|
| CV4 PR071 · cache omits the edge position | walk "mask edge to x_m+e", whole-plane C after every step | **partial: W2** (blind when T precedes the edge and T′ drops the witness) |
| CV4 PR071 · host refuses every T edit | "every walk edit is valid and in range so a refusal or a missing plane fails that step" | closed |
| CV4 PR071 · post-swap source | "S_i is the clip's current source frame i, Q at frame n after the swap" | closed |
| CV4 PR071 · sentinel missing from one equation | single composite "C is the sentinel over B+(R(B,s)−B)c" | closed |
| CV4 AE029 · B keyed on a 2×2-mean thumbnail of A | reserved-grey move through `layer.replaceSource` | **partial: W3** (grey may be outside the mask) |
| CV2 P1 · opacity-only edit | walk "mask opacity to w′", on each sink | closed on preview; **W1** on export sinks |
| CV2 P1 second form · backdrop-only edit | walk T edit and frame n back to P_n | closed on preview; **W1** on export sinks |
| CV2 P2 · mask edge not forced | x_m tied to the isolated level-2 witness | closed for the initial render; **W2** for the walk |
| CV2 P3 · export sink not named | "the F4 blocking CLI export and its --queue form" in case 3 and the walk | closed |
| CV2 A1 · B ignores A | C2 "change only A to 0.25 => B dispatches afresh"; H "change only A to a′=s_((n+2) mod 3)"; walk "A to a″"; null "a later placement reuses its plane after an upstream-only change" | closed (A-change steps change A's thumbnail too, measured) |
| RB3–RB10, RC5, RC6, RV6–RV9 | CV2 §5 maps all 38 at `662b1913ffc0f1da`. I rechecked that round 5 kept each cited clause: Chebyshev box, 0.001 grid off 0.005, four lit borders, isolated level 2, alpha clamp, nonzero dx and dy, pairwise-distinct plates, same-tick swap refusal, byte-exact SHA-256 and guest echo, in-place rewrite, cpu route receipt, feather and four-direction seams, ring 2 a/9+b(1+2a/9)/9, C4 direct writer faults, C5 per-sink rewrite | closed, except RB10's EXR 1e−5 round trip, which is still **unmeasured** |

## Feasibility

With the W2 and W3/W4 fixes, the probe's draws meet every constraint (asserted in `main.rs`), and every walk order changes the reference at every step (measured over all 5,040 orders per row: PR071 witness at source row 20, at least 6 px per step; AE029 grey at (30,85) and edge x<m−1, at least 2 samples per step). So a complete draw is feasible once the fixes are in. Neither report yet carries a round-5 seed that includes the walk draws (s′, w′, e, sentinel, order; a″, b″, w″, e, dy, order), which X66 asks for.

## Not verified

- No app, guest, cache, receipt, CLI, queue, ProRes or EXR ran. All hosts are paper hosts.
- Whether FilmCraft's preview and its CLI and queue exports share one session cache is a hypothesis. The CLI has a `run <script.jsonl>` mode and headless sessions (`apps/filmcraft-cli/src/main.rs:73–105`), so one session can plausibly span them. W1 holds either way.
- The W5 source lines come from reading the pinned files. I did not trace every caller.
- AE029's mask model follows the row ("averages the three horizontal binary mask taps"). This matches the linear falloff box radius round(2/2)=1 (`masks.rs:109–117`).

## Summary

- **Changed:** this file. Scratch is in `~/.cache/cv6-1213/`.
- **Counts:** 2 rows, 2 rejected. Five wrong hosts (W1–W5): three measured, two paper. 11 CV4 and CV2 findings mapped: 7 closed, 4 partial. The 38 earlier findings stay closed, except one that is still unmeasured.
- **Fixes:** one or two sentences each: W1 restore per sink, W2 the witness row under both T values, W3 the grey inside the mask, W4 an inward edge step, W5 more walk edits or a stated class list.

Verdict PR071: reject c30fcedf9c8d9ff7
Verdict AE029: reject b8ef3828534c7cb1
