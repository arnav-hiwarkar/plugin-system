# CV2 · Confirmation review 2 of 2 · PR071 and AE029

**2026-12-13 17:10–17:25 UTC · Opus High · blind adversarial review.** I read the installed rows before any report. Both rows hash as the manifests say. **Measured:** `xtask joins docs --hash filmcraft PR071` printed `662b1913ffc0f1da`. `xtask joins docs --hash effectcraft AE029` printed `6b36db4aa635abf7`. Both match all four lines of `gates/filmcraft.tsv` and `gates/effectcraft.tsv`. No app, guest, render, codec or receipt ran. Arithmetic comes from the scratch probe `~/.cache/cv2-1213/src/main.rs`. It has no dependencies and ran with `cargo run --offline -j 3`.

**Result:** I reject both rows. Each has a wrong host that passes every case, every held clause and every null.

- **PR071** fails the hard counterexample. No clause edits the mask opacity, so a cache keyed without it is never tested, on any sink.
- **AE029** passes the hard counterexample. A different stale cache passes it: a later placement's cache that ignores changes to the placement before it.

Both fixes are one or two sentences of row text, given below. Apart from these two holes, every finding from RB3–RB10, RC5, RC6 and RV6–RV9 is closed in the row text itself. Two exceptions are partial: RB3's mask-edge note on PR071 (finding P2) and RB10's unmeasured EXR round trip. A joint seed meets every held constraint of each row (section 4).

## 1. Hard counterexample: the warm cache ignores mask opacity on the CLI export only

| Row | Is there an opacity-only edit? | Outcome |
|---|---|---|
| PR071 | **No.** The held clause draws one mask opacity `w` per attempt and never changes it. The F3 fixed case runs once at opacity 0.50. F5's warm replay and in-place rewrite use the case 3 export, which has no mask. | **Passes (paper).** The host is correct everywhere else, and no case asks it to re-mix after an edit. |
| AE029 | **Yes.** H: "Change only opacity to w drawn on a 0.01 grid in [0.60,0.80] … Render after each edit". C3 exports "C2 and H positives via both N2:109–119 CLI and real queue". C4 injects "the prior plane after each H mask edit" on both C3 paths. C2 also changes "only opacity to 50%". | **Fails.** Measured on my seed (section 4), Q's corner (92,25) must read `(2w−1)s_n/9` = 0.015689 at w = 0.70. A stale plane gives s_n/9 = 0.039222, an error of 0.023533 against a 1e−5 tolerance. On C2 the stale plane gives 0.50 where 2/9 is expected. |

## 2. PR071 findings

### P1 · decision-changing · stale composite after an opacity-only edit (class a)

**Wrong host H_w (paper).** FilmCraft mixes after the entry: `B+(R(B,s)−B)c`, with c = w inside the mask (row text; `render/src/lib.rs:377-387`, `mask.rs:171-175`). So the entry plane may legally be reused after an opacity edit. The composite may not. H_w caches the adjustment's mixed output, or the CLI export's writer-input plane. Its key covers placement, tick, strength and the consumed-input hash, but not the mask opacity. Everything else is correct: dispatch, receipts, refusals, E8 digests, warm lineage and the in-place rewrite.

**What it slips past.** The held clause ("then the same clip without the entry runs under the masked adjustment carrying the entry at strengths s_i below the sentinel track (F3) => … every writer-input linear plane equals the reference composite") uses a single `w`. F5 ("one warm replay of the case 3 export … then one source frame rewritten in place") never reaches the adjustment. No null names a stale composite. "The writer publishes a plane receipted for another output frame" does not apply, because the stale composite belongs to the same output frame.

**Same gap, second form.** No clause changes only the adjustment's backdrop either. Examples are T alone, or the clip under the adjustment alone. So an adjustment-entry cache keyed on (placement, tick, strength) that omits B's consumed-input hash also passes. Every adjustment frame is requested once per session, so that cache never gets a hit.

**Measured.** On the PR071 seed (section 4) with T = (3,−2) and x_m = 100, changing w from 0.50 to 0.70 moves the composite by up to 0.2022 at B(64,57). With the fix-2 layout (x_m = 26), the clear pixel B(24,22) inside the mask reads 0.018722 at w = 0.50 and 0.026211 at w = 0.70. A stale host is off by 7.5e−3, which is 750 times the 1e−5 tolerance.

**Minimal fix text.** In the held clause, after "below the sentinel track (F3)", insert:

> then, in the same session and on every sink the gate runs (F2 preview, the F4 CLI export as N2 runs it, and its --queue form if credited), change only the mask opacity to w′, drawn on a 0.01 grid in [0.20,0.80] with |w′−w| at least 0.10, and render or export the adjustment frames again; then change only T to (dx,−dy) and render again => every writer-input linear plane equals B+(R(B,s_i)−B)c′ within 1e-5 for the current w′ and T, an entry reuse carries a receipt rebinding B's current consumed-input hash, and the T change dispatches afresh with the new hash or refuses

Add to the null: "or a composite survives a mask-opacity or backdrop-only edit".

### P2 · supporting · the draw does not force the mask edge (class a; RB3's edge note, still open)

**Wrong host (measured on a legal draw).** The mask includes column x_m (`x ≤ x_m` instead of `x < x_m`). On the section 4 seed with T = (3,−2) and x_m = 100, no halo touches columns 99–101. The off-by-one composite then equals the correct one at every pixel (max difference 0). The fixed F3 case cannot catch it either. N2's halos sit at columns 23–25 and 71–73, and its edge is at 64. The draw text only says "an integer mask edge x_m in [8,120]", so most attempts never sample the edge.

**Minimal fix text.** Replace "an integer mask edge x_m in [8,120]" with:

> an integer mask edge x_m in [12,116], with each plate's isolated level-2 impulse at source column x_m−1−dx and a source row that T keeps within rows 1 to 94, so after T its clear west neighbour (inside the mask) reads w·s_i/9 and its clear east neighbour at x_m reads 0

**Measured.** With x_m = 26 on the same seed, the off-by-one host is off by 0.018722 at B(26,21).

### P3 · nit · the export sink is not named

FilmCraft has a GUI export, a blocking CLI `export` and `export --queue` (`apps/filmcraft-cli/src/main.rs:80-92` at `05825bc05f5a`). The row says "six-frame ProRes 4444 MOV export" and "F4 export" but never names the sink. N2:126-128 implies the CLI. A host that is wrong on only one sink passes whenever the attempt picks another one. Fix P1's text names the sinks. Add the same words to case 3.

## 3. AE029 finding

### A1 · decision-changing · a later placement's cache ignores upstream-only changes (class a)

**Wrong host H_B (paper).** The kit's warm cache keys each placement on:

- the layer's source content hash;
- its own entry settings and strength;
- the mask;
- the comp, layer and source ticks.

The key leaves out the settings of the placements before it in the stack. H_B dispatches correctly, receipts honestly and refuses every fault in C4 and C5. On a hit, it hands back the plane of B's last cold dispatch, together with that dispatch's true lineage.

**What it slips past.** The stack appears twice.

- **C2:** "run placements A then B at 0.50 then 0.25 and change only B to 0.50". B's own key changes, so H_B misses and dispatches.
- **H:** "two placements A then B at a and b" for each rotation. Each rotation changes the source, so H_B misses again.

No case changes only A while B stays fixed, so H_B never serves a stale B. Three clauses would catch it but never run on an upstream-only change:

- "Require fresh dispatch for changed inputs … on first use"
- "Hits need fresh handoffs tracing … dependencies"
- C5's lineage check "even on hits"

The null names "a uniform halo survives strength changes" and "feather reuses the sharp plane". Neither covers a downstream reuse.

**Measured.**

- N2 frame 1 at (25,24), full mask, A = 0.50 and B = 0.50: B gives (37/36, 55/72).
- Changing only A to 0.25 must give A = (0.25, 0.25) and B = (55/72, 61/96) = (0.763889, 0.635417). H_B keeps 37/36, which is 0.263889 off.
- On the held seed, at the zero rotation with the companion at (−2,−1): changing only A from s_n = 0.353 to s_((n+2) mod 3) = 0.337, with B fixed at 0.383, moves the probe (46,24) from 0.085116 to 0.083187. The whole-plane error of a stale B is 0.056852 at (61,60).

**Minimal fix text.** In C2, after "change only B to 0.50", insert:

> then change only A to 0.25 => B dispatches afresh on A's new returned plane, A reads (0.25,0.25) and B (55/72,61/96) at (25,24)

In H, after the two-placement rotations, insert:

> then at the zero rotation change only A to s_((n+2) mod 3) with B fixed => B dispatches afresh on A's new plane and the probe reads a′/9+b(1+2a′/9)/9

Add to the null: "or a later placement reuses its plane after an upstream-only change". C3 then exports these positives through the CLI and the queue, as it does for the other C2 and H positives.

### Other AE029 attacks that fail (paper, with measured values)

| Attack | Clause that stops it | Value (my seed, s_n = 0.353, w = 0.70) |
|---|---|---|
| Cache ignores opacity, on CLI only | H opacity edit, C3 CLI and queue export of each version, C4 prior plane after each mask edit | 0.039222 instead of 0.015689 |
| Cache ignores feather | H "feather 0→2 px then restore 0" | 0.039222 instead of s_n/27 = 0.013074 |
| Mask edge off by one, either way | H edge x<m, then x<m−1 | inclusive: 0.015689 instead of 0; exclusive: 0 instead of s_n/9 |
| Ring 2 zero-padded in the A→B chain | companion at (−2,−1) with a/9+b(1+2a/9)/9 | 0.085116; RV8 measured the loss at ≥1.4e−3 |
| Edge repeat on any one side | an impulse on each border with a lit clear border neighbour | 0.224667–0.255333 off |
| Strength rounded to 0.01 or 0.005 | 0.001 grid, at least 0.002 from 0.005 multiples | at least 2.2e−4 per unit of excess |

**Residual, not decision-changing (paper).** Every partial mask in AE029 runs on an untransformed layer. The only translated run ("unshifted P translated (−1,dy)") uses a full mask. A host that evaluates the rectangle mask in comp space instead of layer space would pass. I do not count it as a finding. The mask comes from EffectCraft's own `masked_source` (`pipeline.rs:1469–1497`), which the plugin path does not replace. The translated full-mask case already pins the order of effect and transform. Revisit this if the adapter ever builds X itself.

## 4. Worked draws at the current hashes (measured, all constraints checked by the probe)

**PR071** uses RV9's seed, rechecked against the current text.

- **Shared impulses:** (60,60), (61,60) and (62,60) at L = 10; (22,24) at L = 2; (25,24) at L = 4.
- **Border impulses:** (0,10), (127,20), (10,0) and (20,95), with levels 4/5/6/7 on P0, 5/6/7/4 on P1, 6/7/4/5 on P2, and 7/4/5/6 on Q (n = 1).
- **Other samples:** black at (80,80) with α = 0.4; grey at (90,80), linear 0.5.
- **Strengths:** 0.337, 0.353 and 0.383.
- **Measured:** k = 9; cluster h = 1.011, 1.059 and 1.149 at clear (61,61); all four borders have a lit clear neighbour; edge-repeat error 0.225–0.255; isolated halo s/9 lies 7.8e−4 to 2.6e−3 from the 0.01 grid.

The isolated level-2 impulse is (22,24). Its nearest impulse is (25,24), at distance 3. RV9's text names (0,10) instead, but its own table gives (0,10) levels 4–7. That is an error in the report, not in the row.

**AE029** uses a new seed. RW1 finding 4 says none exists at 6b36db4aa635abf7.

- **Tiles and timing:** u = 23, v = 25; strengths 0.337, 0.353 and 0.383; n = 1.
- **Corner owners:** P0 at (23,25), P1 at (46,25), P2 at (69,25), Q at (92,25), P′ at (46,50).
- **Each plate:**
  - border impulses at (0,10), (127,20), (10,0) and (20,95), with levels 4/5/6/7, 5/6/7/4, 6/7/4/5, 7/4/5/6 and 4.5/5.5/6.5/7.5;
  - L = 10 at (60,60), (61,60) and (62,60);
  - L = 3 at (100,80);
  - its own corner's owner at L = 2 and companion at L = 4;
  - black at (80,85) with α = 0.4, and grey at (90,85), linear 0.5.
- **Measured:** k = 10 on every plate; cluster h = 1.011 to 1.149, above 1.001; all four borders pass; every corner's [−4,3]² region is in bounds and clear on the other plates.
- **Corner and seam values:** Q's corner reads 0 → 0.039222 → 0.039222 → 0.013074 → 0.039222 → 0.015689 → 0, and every value matches the row's formula. Probe (46,24) reads one pass 0.039222 = a/9 and two passes 0.085116 = a/9+b(1+2a/9)/9.
- **C2 check:** the stack gives 55/72, 91/144, 37/36 and 55/72 as the row states.

## 5. Closure of earlier findings in the current row text

| Review · finding | Current clause that closes it | State |
|---|---|---|
| RB3 · first-plane or (placement,tick,strength) cache | held "clip.replaceFromBin … fresh dispatch receipt, not a cache hit … consumed-input hash is Q's" | closed |
| RB3 · band 0.32–0.43, distance per axis | "s_i on a 0.001 grid in [0.33,0.40]", "Chebyshev distance" | closed |
| RB3 · masked F3 samples one edge | T nonzero; x_m drawn | **partial: P2** |
| RB3 · F4 absolute codes both routes; refusal of earlier plane | case 3 "every decoded RGB pixel … within 8 codes"; case 4 | closed |
| RB3 · anim@1 | operations `raster.effect,anim@1` | closed |
| RB4 · left-tap-only guest at unseen strengths | held whole-plane 1e-5, both routes | closed |
| RB4 · held F4/F5 MOV and installed replay; wasm | "one session (F2 render, F4 export, F5 in the clean installed builds)"; compute `wasm` | closed |
| RB5 · writer holds EXR frame 0 | case 3 "(98,14) is 188 … (92,14) matches a fresh clear bypass" | closed |
| RB5 · strength-only guard; F-28/F-29; output vs source frame | case 4 second export; seams F-28,F-29; ticks listed | closed |
| RB6 · boolean mask | case 2 opacity 0.50 "(a boolean mask gives 188 … twice gives 99)"; held fractional w | closed |
| RB6 · max of excess; tick 4 | pair at Chebyshev 1 or 2, cluster; ticks | closed |
| RB7 / RB8 · alpha oracle | "alpha+(1-alpha) min(1,h), so alpha never exceeds 1" | closed |
| RB7 / RB8 · output-tick-only guard | case 4 third export, same output tick, "consumed-input hash mismatch" | closed |
| RB7 / RB8 · error only on lit border pixels | "an impulse on each plate border" with whole-plane check | closed |
| RB7 / RB8 · Motion order; swap media; count | T nonzero; "media differing only at that frame"; k_i in 6..9 | closed |
| RC5 · T=(0,0); Q≠P_n; distinct frames | "dx and dy each in [-8,8] and both nonzero"; "pairwise different" | closed |
| RC5 · alpha byte convention; red-only guest | "alpha is checked only in the linear planes"; "red-only plates", FC-R1 scope | closed |
| RC6 · forged consumed-input hash | "SHA-256 of the exact row-major RGBA32F bytes … verifier recomputes … guest echoes" | closed |
| RC6 · rewrite before warm replay; "three"; cpu route | case 5 rewrite in place; "three more plan-route exports"; "reads cpu for the masked adjustment" | closed |
| RV6 · all halos on the hundredth grid | 0.002 from 0.005 multiples; isolated level-2 halo off the 0.01 grid | closed (measured ≥7.8e−4) |
| RV9 · PR071 border-neighbour wording | "in-frame neighbouring border sample whose input is (0,0,0,0) and whose reference red output is above zero" | closed |
| RB9 · feather-blind cache | H "feather 0→2 px then restore 0 … s_n/27 feathered" | closed (measured 0.013074) |
| RB9 · one-direction seams | "each quarter turn including zero … forcing west, north, east and south reads" | closed |
| RB9 · comp clock | C2 shift, "comp Tick 20,321,280,000, layer and source Tick 10,160,640,000" | closed |
| RB9 · gate credit only as subsets | comparison column "Open and not credited here …" | closed |
| RB10 · ring 2 in A→B | companion (−2,−1), "a/9+b(1+2a/9)/9" | closed (measured 0.085116) |
| RB10 · rewrite never exported | C5 "for preview, CLI export and queue export … Replay that sink" | closed |
| RB10 · E7 direct writer, duplicate tile, stale attempt, draft | C4 "direct guarded EXR writer itself … duplicate tile … stale attempt … draft B" | closed |
| RB10 · operations; red-only domain | field 2 `plan,raster::kernels`; "Only red impulses exceed threshold", field 12 | closed |
| RB10 · EXR 1e−5 round trip | ZIP float is lossless on paper | **unmeasured** |
| RV7 · rounding to hundredths | 0.001 grid, 0.002 from 0.005 multiples | closed |
| RV7 · stale direct plane after rewrite | C5 "After the rewrite repeat C4's direct guarded EXR writer faults on frame n" | closed |
| RV7 / RV8 · per-gate open items | comparison column lists E4, E6, E7, E8 open items | closed |
| RV8 · right or bottom edge repeat | impulses on x=127 and y=95 | closed (measured) |
| RV8 · relabelled plane | "Custody is proven only for planes the kit labels itself" | closed as a stated limit |
| RV9 · AE029 count infeasible | "10–12 red impulses" | closed (seed in section 4) |
| RV9 · AE029 border-neighbour wording | same exact wording as PR071 | closed |
| RW1 #4 · no worked draw at current hashes | section 4 of this file | supplied here, not yet in the P04 and P06 reports |

## 6. Not verified

- No app, guest, render, EXR, ProRes, CLI or queue run, and no receipt.
- That FilmCraft's CLI keeps a cache across commands in one script session is a hypothesis. P1 holds without it, because no sink ever sees an opacity edit.
- H_w and H_B are paper hosts. Nobody built them.
- CV1 did not exist when I wrote this, so I did not read it.

## Summary

- **Changed:** this file only.
- **Counts:**
  - 2 rows reviewed, 2 rejected;
  - 2 decision-changing wrong hosts (P1, A1) and 1 supporting one (P2);
  - 38 earlier findings mapped: 35 closed, 1 partial (P2), 1 unmeasured (RB10's EXR round trip), 1 seed supplied here (RW1 #4).
- **Fixes:** one or two sentences each, given above.

Verdict PR071: reject 662b1913ffc0f1da
Verdict AE029: reject 6b36db4aa635abf7
