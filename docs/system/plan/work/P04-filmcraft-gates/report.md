## Round 14 by the lead (19:35 UTC)

[CV20](../CV20-gates-confirm.md) and [CV21](../CV21-gates-confirm.md) rejected round 13 and judged the X68 stop condition unmet. Round 14 (PR071 e82cbcdaed7ab864) adds:

- **Every leading strip width.** The adjustment runs with T=(dx,0) for every dx from 1 through 8, so a separate padding path for strips two or more columns wide is exercised (CV20: such a path passed round 13 exactly).
- **Named 8-bit conversion.** The presented frame must equal `Image::over_black_with_alpha_rgba8` of the float capture byte for byte, with the Program monitor paused at Full resolution (CV21: FilmCraft's 12-bit table differs from the row's own `code()` at 2,110–2,380 bytes per variant, so the unnamed conversion could fail a correct host or pass a dithering one).

The joins report on scratch r34 equals the baseline, and seams verify 780. Reviews: CV22 and CV23.

## Round 13 by the lead (19:21 UTC)

[CV18](../CV18-gates-confirm.md) and [CV19](../CV19-gates-confirm.md) rejected round 12, and CV19 judged the X68 stop condition unmet. Round 13 (PR071 f04a2ee7bcf28a9f) adds:

- **Border on a transparent leading column.** The adjustment also runs on P0–P2 at their original strengths with T=(1,0) px, and each top and bottom repeat and reflection substitution must change a compared entry sample by more than 2e-5 there (CV18: mixed padding on a path taken only for transparent leading columns passed).
- **Two-point preview comparison.** FilmCraft's preview delivers and caches 8-bit sRGB only. The float image captured before conversion is compared within 1e-5, and the presented 8-bit frame, hits included, must equal its conversion byte for byte (CV19).

The joins report on scratch r30 equals the baseline, and seams verify 780. Reviews: CV20 and CV21.

## Round 12 by the lead (19:07 UTC)

[CV16](../CV16-gates-confirm.md) and [CV17](../CV17-gates-confirm.md) rejected round 11, and CV17 judged the X68 stop condition unmet. Round 12 (PR071 e4cc9784d3425442) adds:

- **Border padding.** A draw is admitted only if each frame side's zero padding differs from edge repeat and from reflection through the boundary pixel by more than 2e-5 on P0–P2 (CV16: a vertical-reflection guest was exact on both draws, and a top-only repeat erred by 5.1e-9).
- **Compositor provenance.** The preview runs with FILMCRAFT_CPU_COMPOSITE=1 (apps/filmcraft/src/main.rs:658–662). The runner observes the final compositor branch and binds the compared plane and its presentation handoff to one sink, frame and attempt, so a GPU-composited frame behind a CPU receipt fails (CV17 finding 1).

Two of these clauses rest on what the runner itself observes; [RN1](../RN1-runner-observables.md) specifies those observations. The joins report on scratch r26 equals the baseline, and seams verify 780. Reviews: CV18 and CV19.

## Round 11 by the lead (18:55 UTC)

[CV14](../CV14-gates-confirm.md) and [CV15](../CV15-gates-confirm.md) rejected round 10. CV15 judged that after its three one-sentence fixes nothing else lies outside the declared uncredited classes. Round 11 (PR071 cdf8ea8d0699b6e3) adds:

- **Fixed plate-0 values.** The reserved grey is exactly 0.95 in red, green and blue, and the credited range adds blue in [0,0.95], so every endpoint is a fixed plate-0 sample (CV14, CV15 finding 2).
- **Near-zero witness.** One plate-0 impulse has level f32(1 + 1.35e-4/s_0) and no other non-clear sample within Chebyshev distance 2. Its clear neighbours read 1.25e-5 to 1.80e-5 at every allowed strength, so a guest that flushes outputs below 2e-5 fails. Errors that never exceed 2e-5 are uncredited (CV15 finding 1).
- **Alpha witness.** On plate 0 the black sample is admitted only if alpha+(1−alpha)·min(1,h) and min(1,alpha+h) differ there by more than 2e-5 after storage (CV14).
- **Compositor.** Every 1e-5 comparison reads a CPU-composited plane. The preview runs with the CPU compositor, and GPU-composited output (Rgba16Float, gpu/src/lib.rs:54) is compared by decoded codes only (CV15 finding 3).

The joins report on scratch r22 equals the baseline, and seams verify 780. Reviews: CV16 and CV17, which also make the X68 stop-condition call.

## Round 10 by the lead (18:39 UTC)

[CV12](../CV12-gates-confirm.md) and [CV13](../CV13-gates-confirm.md) rejected round 9. Round 10 changes:

- **Endpoints:** plate 0 has red exactly 16 and negative samples exactly −0.5. The above-10 impulse is drawn in [11,16]. Green range [−0.5,0.95].
- **Alpha:** a black sample with alpha in [0.10,0.90] sits beside an impulse.
- **Effect-based admission:** a draw is admitted only if the returned red at the negative-red sample stays below −2e-5 on every plate in every walk state, so a guest that floors output red at 0 fails.

Reviews: CV14 (admitted and weakest legal draws) and CV15 (correctness and the X68 stop condition). Validation on install: joins report unchanged, seams 780, products exit 0.

## Round 9 by the lead (18:29 UTC)

[CV9](../CV9-gates-confirm.md) and [CV11](../CV11-gates-confirm.md) rejected round 8, and [MX2](../MX2-mx1-challenge.md) found an undefined Undo fallback. Round 9 changes:

- **Range and precision:** one level in [9,10] at least 1e-3 from every half-precision value, one impulse per plate in (10,16], and negative-red and negative-green samples beside an impulse. The credited input range is red [−0.5,16], green [−0.5,0].
- **Translation:** two single-axis steps, T to (dx+u,dy) and T to (dx,dy+v).
- **Covering array:** the six edge steps repeat from five more states (110011, 101010, 100101, 011110, 011101 over the other walk classes in list order), so every pair of classes takes all four value pairs. Three-way interactions and edit adjacency are uncredited.
- **Order and return:** the order is redrawn until its last class has a third value. The return pass skips classes already at baseline, and every other return step must change the output.

Reviews: CV12 (admitted draws and the round-9 seed) and CV13 (correctness). Validation on install: joins report unchanged, seams 780, products exit 0.

## Round 8 by the lead (18:14 UTC)

[CV7](../CV7-gates-confirm.md) found a PR071 cached entry plane that is wrong where the mask hides it. [CV10](../CV10-gates-confirm.md) rejected round 7 for three reasons. A host that repaints 1–2 px edge moves in only one direction passes with probability 1. PR071's 0.5-grid levels let a half-precision guest pass. More independent draws cannot catch a fault whose trigger the text never issues. Round 8 (PR071 8c32ab4b07ba99cc) adds fixed witnesses under X67 amendment (9):

- **Lit row:** each plate has a full-width row (red continuous in (1,1.5], alpha 1), at least 3 px from other non-clear samples and witness rows, so every edge move changes every crossed column.
- **Edge steps:** six isolated steps (1, 2 and 3 px, inward and outward), each from the restored baseline, each admitted only if every crossed column changes.
- **Undo and return:** the Undo step applies a third value that the class has not held (or a second Undo where the class has no third value), then a return pass restores each class in reverse drawn order.
- **Levels:** continuous in (1,10], with at least one in (1,1.5) and at least one not exact in half precision. The isolated impulse stays at level 2.
- **Entry planes:** every entry plane, whether dispatched or served from cache, equals R of the plane it consumed within 1e-5 at every pixel (CV7).

Reviews: CV9 (admitted draws and the round-8 seed) and CV11 (adversarial). Validation on install: joins report unchanged, seams 780, products exit 0.

## Round 7 by the lead (17:56 UTC)

[CV8](../CV8-gates-confirm.md) rejected round 6 because a host that refreshes only the first column crossed by an edge move is exact on sparse draws. [RB15](../RB15-tp-review.md) showed that a revision counter restored by Undo can collide. Round 7 changes:

- **Edge step:** an isolated outward 3 px edge step must change each of the three newly included columns of C, and the null now uses the current exclusive edge.
- **After each restore:** the first delivery is compared.
- **End of the walk:** an Undo, then a different drawn value of the undone class.
- **Draws:** the runner executes eight independently admitted draws, and all must pass.

New hash: `da69cf6136864e80`. The manifest names CV9 and CV10.

## Round 6 by the lead (17:49 UTC)

[CV5](../CV5-gates-confirm.md) and [CV6](../CV6-gates-confirm.md) rejected round 5. Round 6 makes these changes:

- **Admission check.** A draw is admitted only if all 448 one-edit transitions of the walk change the independent reference by more than 2e-5.
- **Per-sink restore.** Before each sink, the pre-walk inputs are restored. Receipts name their sink, and no other sink's hit counts.
- **Closed input list.** The row states the seven walk classes as its cached inputs. Every other input is held at a stated value and is uncredited for cache coverage.
- **PR071 specifics.** Both T and (dx,−dy) keep the witness row within rows 1 to 94, and the swap back keeps the grey move.

The new hash is `3b207cb1d7e2e9d1`. The manifest names CV7 and CV8. CV7 supplies the round-6 feasibility seed.

## Round 5 by the lead (17:35 UTC)

[CV4](../CV4-gates-confirm.md) rejected round 4. This was the third round in a row where a cache omitting one untested input passed. Round 5 replaces the enumerated edits with the proposed X67 edit walk. After a primed, receipted warm hit, each sink independently applies seven kept edits, one at a time and in seeded order, with a whole-plane comparison after each. A refusal fails a step, and every reuse binds the SHA-256 of the full current input. The walk edits are strength s′, opacity w′, edge x_m+e, T to (dx,−dy), a sentinel move, a reserved-grey move inside an aligned 2×2 block, and frame n back to P_n. The oracle now reads the clip's current source S_i and uses one composite C with the sentinel. The new hash is `c30fcedf9c8d9ff7`. The manifest names CV5 and CV6.

**Current state (17:25 UTC, round 4 by the lead).** [CV1](../CV1-gates-confirm.md) accepted `662b1913ffc0f1da` as a feasible draw. [CV2](../CV2-gates-confirm.md) rejected it, because three wrong hosts could still pass: a composite that survives an opacity-only mask edit (stale by 7.5e−3, 750 times the tolerance); a mask edge that no case forces; and an export sink the row never names. Round 4 makes four changes. It ties the mask edge x_m in [12,116] to the isolated level-2 impulse, placed at source column x_m−1−dx, so the clear west neighbour inside the mask reads w·s_i/9 and the clear east neighbour at x_m reads 0. It adds a held opacity-only edit to w′ (0.01 grid, [0.20,0.80], |w′−w|≥0.10) and a T→(dx,−dy) edit, applied on every sink (the F2 preview, the F4 blocking CLI export and `export --queue`, `apps/filmcraft-cli/src/main.rs:80–92`). It names both CLI routes in the export case. It adds three null outcomes: a composite that survives a mask-opacity or backdrop-only edit, and a mask that includes column x_m. The new hash is `faf231b6c3efc2aa`. The manifest now names CV3 and CV4, so `--gates filmcraft` fails until both of them accept this hash.

**Current state (17:11 UTC).** The installed PR071 has changed since this report: rounds 5 and 6 here, then the AE029 round 3 and RV9 amendments (off-grid strengths, an impulse on each border, 6–9 impulses, an exact border-neighbour definition). Its current hash is `662b1913ffc0f1da` in [gates/filmcraft.tsv](../../gates/filmcraft.tsv), and its oracle is Coverage v1 with the clamped alpha `a+(1−a)·min(1,h)`. Read the installed row, not the rounds below; the proposal files linked below were removed. The worked draw at the current hash is [CV1](../CV1-gates-confirm.md).

**Installed by the lead (16:16 UTC, 13 December 2026).** PR071 now lives only in [joins/filmcraft.tsv](../../joins/filmcraft.tsv) as `paper+converted`, and its manifest in [gates/filmcraft.tsv](../../gates/filmcraft.tsv) (F2–F5 under FC-R1, hash `ee7ed0a781016d88`). The proposal copies here were removed. After round 4 the lead applied the review fixes directly: round 5 (Coverage v1 alpha clamp, forced border and saturating draws, same-tick stale refusal) after [RB7](../RB7-p04-review.md) and [RB8](../RB8-p04-review.md); round 6 (byte-exact SHA-256 input and plane hashes recomputed by the verifier, in-place source rewrite before warm replay, nonzero Motion, distinct plates, cpu route receipt) after [RC5](../RC5-p04-confirm.md) and [RC6](../RC6-p04-confirm.md); and a final isolated level-2 impulse after [RV6](../RV6-p04-verify.md) found that rounding to 0.01 still passed. That last change was checked by the lead's arithmetic only (h=s/9 lies at least 1.1e−3 from every hundredth at the allowed strengths). No app, guest, codec or runner has executed this row.

# P04 · FilmCraft gate rows for W8 F0–F5

## Round 4 (P04d, 13 December 2026, 15:57–16:02 UTC)

Writer P04d (Opus Medium). Proposal only, not committed. Only PR071 changed. Every other line of [filmcraft.tsv](filmcraft.tsv) equals the installed join (diff checked). [gates-filmcraft.tsv](gates-filmcraft.tsv): the same 4 gates F2–F5/FC-R1, new hash **`ec42fc183191d04f`** (was `d0c39755cdd79b52`). Answers [RB5](../RB5-p04-review.md) and [RB6](../RB6-p04-review.md) with the lead's general fix.

**Validation (measured, 16:01 UTC).** Copy at `~/.cache/p04d-1213/{joins,gates}`, prebuilt xtask. `joins docs` exit 0 and `--gates filmcraft` exit 0 (4 gate rows). Against the installed run the only report changes are filmcraft `distinct_shapes` 94→95, F-10 22→23, F-28 5→6 and F-29 9→10. A hash with one digit changed fails with "stale hash". The installed tree has no `gates/` folder, so the scratch manifest is this proposal's.

### The change

- **One held case replaces both earlier held cases and the fixed pixel cases.** After freeze the attempt seed draws three plates. Each plate has 2–6 red impulses at levels 2–10, anywhere including the border. At least one pair is 1 or 2 px apart (Chebyshev) and one pair is 3 px apart. The plates also hold black pixels at alpha 0.1–0.9 and grey pixels below threshold. The seed also draws distinct strengths 0.33–0.40, a Motion translation of ±8 px, a mask edge, a mask opacity of 0.20–0.80, an upper sentinel and a source-swap plate. **Every pixel** of every entry plane, every writer-input plane and every decoded frame must match the reference model R. The tolerances are 1e−5 for planes and ±8 codes for decoded frames, on both routes.
- **R is defined once, in the held clause** (the N2:74 rule). e(q)=max(0, red−1). h=(s/9)·Σ e over the 3×3 Chebyshev box, with zero outside the frame. R=(red+h, green, blue, α+h(1−α)). This reproduces N2's (s,0,0,s), (10+s,0,0,1) and 0.25+0.75s. The mask uses FilmCraft's own lerp, B+(A−B)·c with c=w (source: `render/src/lib.rs:377–387`, `mask.rs:171–175,234`). Codes use `linear_to_srgb` (source: `color/src/lib.rs:201`).
- **What the fixed cases keep:** (1) per-frame cold dispatch receipts with correct ticks. Output frame 4 is 40,642,560,000 ticks and its source frame 1 is 10,160,640,000 ticks, at 254,016,000,000 ticks/s (source: `time/src/lib.rs:4`, `project/src/track.rs:194–216`). (2) Route receipts for GPU against forced CPU, plus RB6's anchor at mask opacity 0.50. (3) The export: PTS, whole-frame decoded comparison of all 6 frames including RB5's marker, the substitutions and the receipt-to-writer-input hash. (4) Writer refusal at output 4 and at output 5. Output 5 has the same strength, 0.25, as the injected frame. (5) The E8 digests and the warm lineage. F-28 and F-29 are now in the links cell.

### Wrong implementations (paper; nothing was run)

| # | Wrong implementation | Case it fails · expected value |
|---|---|---|
| 1 | Constant gain | Held: R needs h=s_i(L−1)/9 with three distinct s_i. Case 1: (25,24) 137/188/137 ±8. |
| 2 | Baked only | Case 3: output frame 3 (25,24) 137 ±8. Baked-only gives bypass (0 codes). |
| 3 | Pass-through | Held: each box neighbour needs h ≥ 0.33·1/9 = 0.037 (≈54 codes). Pass-through gives 0. |
| 4 | Keyed by frame only | Held: the plates are drawn after freeze, so a table of frozen frames ≠ R(P_i). |
| 5 | Plane keyed by strength | Held: unseen s_i and unseen plates. |
| 6 | Fixed halo position | Held: impulses can be anywhere. Every pixel is compared. |
| 7 | Host-only rebuild | Case 5: digests ≠ E8 even with equal pixels. Cases 1 and 3: no cold guest receipt. |
| 8 | First-plane replay | Held: the second dispatch must equal R(P_1,s_1). Consecutive inputs differ. |
| 9 | One-sided halo | Held: all 9 box samples of every impulse, including border impulses. |
| 10 | Cache keyed by (placement, tick, strength) | Held swap: the plane must be R(Q,s_n) at every pixel. Also a fresh receipt whose input hash is Q's. |
| 11 | Mask weights as booleans (RB6) | Case 2: (25,24) 137 ±8. The boolean gives 188 and a mask applied twice gives 99. Held: c=w in 0.20–0.80. |
| 12 | Maximum of excess (RB6) | Held pair at distance 2, L=10, s=0.35: the midpoint needs 0.70 (218 codes). The maximum gives 0.35 (160). Distance 3 alone cannot separate them, so 1 or 2 is forced. |
| 13 | Writer holds EXR frame 0 into output 2 (RB5) | Case 3: output 2 green at (98,14) 188 ±8, and (92,14) at clear bypass. The hold reverses both. Every other pixel is compared too. |
| 14 | Writer stale guard checks strength only (RB5) | Case 4, second export: refuse at output tick 50,803,200,000 (source 20,321,280,000). Strength 0.25 = 0.25 would pass a strength-only check. |
| 15 | **Lag-by-one guest** (hard counterexample) | Held: dispatches are checked in request order, and consecutive dispatches differ in input or strength. Request j returns R(input j−1) ≠ R(input j). With equal plates, distinct s still differ by ≥ 0.01·1/9 = 1.1e−3 ≫ 1e−5. The first request has no plane to return. Case 1: output 4 (25,24) must be 188 ±8. The lag gives 137. Case 5: the warm replay must repeat. |

**The class, not just the names (paper).** Within the drawn family, R checks every pixel. That also catches: threshold applied as a boolean (levels 2–10), a wrong threshold (grey pixels below 1), "over" instead of the additive red (the centre needs L+h, not h+L(1−h)), wrong alpha (the black α pixels), clamp-to-edge instead of a zero-outside box (border impulses), blur after Motion (the entry plane is compared in source coordinates, and frame edges break equivariance), and a mask mix in the wrong order.

### Decision-changing observation

**Yes. The whole-plane comparison cannot catch six classes. Each is pinned elsewhere (paper):**

| Shortcut with correct pixels | Pinned by |
|---|---|
| Host rebuild of the entry | Case 5: E8 digests. |
| Memoised output served without a cold dispatch | Cases 1 and 3: a cold receipt per output frame. |
| Writer publishes another frame's correct plane (hold or substitution) | Case 3: whole-frame decoded comparison per output frame. Case 4: refusal. |
| PTS skew or packet reorder | Case 3: six packets in order at i/25 s. |
| GPU credit with CPU work | Case 2: route receipts. |
| Correct cold run, broken warm lineage | Case 5: the warm replay names its predecessor and rebinds the input hashes. |

**Residual (hypothesis, not caught by any FC-R1 case).** Inputs outside the drawn family: green or blue impulses, negative RGB, RGB at zero alpha. A guest special-cased to red passes. N2:74 defines only red. Its A-stage checks and the uncredited PR071-wide cases are the only cover. The lead should declare the drawn family as FC-R1's domain or widen R.

**Unverified (hypothesis).** No runner draws plates, dumps writer-input planes (N2:137 names the hash only) or injects stale planes. A zero-feather rectangle mask is assumed to give exactly w and 0 at an integer edge (`mask.rs:228–234`, falloff not traced). Integer Motion translation is assumed to be exact. The codes are uncalibrated arithmetic. No reviewer has rerun this row.

## Round 3 (P04c, 13 December 2026, 15:49–15:55 UTC)

Writer P04c (Opus Medium). Proposal only, not committed. Only PR071 changed. Every other line of [filmcraft.tsv](filmcraft.tsv) equals the installed join (diff checked). [gates-filmcraft.tsv](gates-filmcraft.tsv): the same 4 gates F2–F5/FC-R1, new hash **`d0c39755cdd79b52`** (was `5967b8fd8b8d7699`). Answers [RB3](../RB3-p04-review.md) and [RB4](../RB4-p04-review.md). PR001 stays `partial`.

**Validation (measured, 15:53 UTC).** On a fresh copy in `~/.cache/p04c-1213/`: `xtask joins docs <copy>/joins` exit 0, and `--gates filmcraft` exit 0 with 4 gate rows. The hash came from `--hash filmcraft PR071`. xtask was not rebuilt. The first attempt failed because the validator splits clauses on every `;` (`tools/xtask/src/joins.rs:360`). The new clauses therefore use `.` inside a clause.

### What changed in PR071

| Point | Change |
|---|---|
| 1 One-sided halo (RB4) | Both held cases check the entry plane within 1e-5 at **all nine box samples** and the **16-sample ring** at Chebyshev distance 2. They also check the decoded codes at all 8 neighbours and the ring, on **both routes** (plan and Wasm `Raster::kernels`). |
| 2 Source swap (RB3, RB4) | Held F2 first runs the frozen plate at the drawn n and s. Then `clip.replaceFromBin` with `keepSourceIn` swaps **only the source** in the same session, instance, placement, tick and strength. The halo must move, (33,24) must return to bypass, and the second run needs a fresh dispatch receipt (not a cache hit) whose input hash is the new plate's. **Source:** at FilmCraft `05825bc05f5a`, replace keeps the track item, its effects and keys and changes only `item` and `source_in` (`engine/src/clip_ops/replace.rs:48–86`, command at `clip_ops.rs:268`). No new host feature is needed. Whether plugin placement data survives replace is **hypothesis** and is W8 package 44's `G stamps-FC`. |
| 3 Held strengths | 0.33–0.40 on a 0.01 grid. Oracle codes are 155–170 (my sRGB arithmetic, which reproduces N2's 137 and 188; **paper**). The ±8 bands [147,178], [129,145] and [180,196] are disjoint, so the "8 codes away" clause is gone. Distance is Chebyshev. |
| 4 Masked F3 | Case 5 now runs frames 0–2 and checks 188 ±8 at (29,64), (25,64) and (21,64), and bypass at the copy's partial neighbours (77,64), (73,64) and (69,64). Held F3 draws an integer edge x_m in [36,92] and a row y in [32,80]. It puts impulses at (x_m−2,y) and (x_m+1,y), so every edge is probed on both sides of itself. |
| 5 F4 | Absolute codes 137/188/137 ±8 per segment on each route. A third run hands the writer frame 3's receipted plane for frame 4. It must refuse before publication: a typed failure naming placement and tick 4, no file at the target, and the prior target's bytes unchanged. |
| 6 Cells and routes | Operations `raster.effect,anim@1`. Compute `host-kernel,gpu-plan,wasm`. Case 5 needs a route receipt per run. GPU work is credited only where a receipt names it, because masked adjustments decline the GPU plan (`render/src/plan.rs:338–345`, **source**). |

### Wrong implementations (paper; no app, guest or codec run)

| # | Wrong implementation | First case it fails · expected value |
|---|---|---|
| 1 | Constant gain | F2 translated: (33,24) at frames 0/1/2 is 137/188/137 ±8 and frame 1 ≥ frame 0 + 32. |
| 2 | Baked only | F4: live (33,24) low frame ≥100 codes over a fresh bypass decode, and 137 ±8 absolute. |
| 3 | Pass-through | F2 identity: (25,24) is 188 ±8 and ≥100 over bypass, and plane alpha at (73,24) is 0.625 ±1e-5 (not 0.25). |
| 4 | Keyed by frame only | F3 case 4: frame 1 at strength 0.25 gives 137 ±8 at (33,24) and (81,24). Case 3 at the same frame gives 188. |
| 5 | Plane keyed by strength | F2 translated: green marker at (100,14) on frame 0 and (106,14) on frame 2. Held F2: plane (s,0,0,s) ±1e-5 for s in 0.33–0.40. |
| 6 | Fixed halo position | Held F2 after the swap: (33,24) within 8 codes of bypass, and 155–170 ±8 at all 8 neighbours of (x+8,y), with y ≥ 32. |
| 7 | Host-only rebuild | F5: kit, package and module digests equal the E8 freeze. F4: cold receipt per live frame bound to the consumed plane hash. |
| 8 | First-plane replay | F2 translated, one instance: plane (s,0,0,s) at (25,24) with s 0.25 then 0.50 ±1e-5. Held F2 swap: the second run's plane is (0,0,0,0) at (25,24). |
| 9 | One-sided halo at unseen strengths (RB4) | Held F2: plane (s,0,0,s) ±1e-5 at (x−1,y−1), (x−1,y) and the other left and corner samples, and decoded 155–170 ±8 at (x+7,y). Held F3: the pre-mask plane's nine box samples of both impulses. |
| 10 | Cache keyed by (placement, tick, strength), exact at every strength (hard counterexample) | Held F2 swap: (33,24) at bypass ±8 (the stale halo gives the code for s), (x+9,y) at the code for s ±8 (stale gives bypass), and a non-hit receipt whose input hash equals the new plate's frame n. |

**Compactness.** Case 5 now carries the moving-copy offsets and the route receipts. Case 6 carries the absolute codes and the stale-plane refusal. The two held cases carry the nine-sample boxes, the source swap and the edge-relative probes. No two cases share a discriminator.

**Not credited and open.** These stay outside the credited cases: the PR071-wide spread and intensity cases; the F2 retime, reverse, speed and Hold Filters checks; F3 timed audio; F4 caption order, missing middle exposure, failed tile, sidecar and revocation; and F0/F1 and the preset half of F5. That makes the same 4 gates as round 2.

**Unverified (hypothesis).** No runner exists that can hand the writer an earlier plane. This uses the same driver substitution seam as N2's raw-plate substitution. The route-receipt fields are as specified in N2 and are not yet implemented. Codes 155–170 are uncalibrated arithmetic. No reviewer has rerun this row.

**Decision-changing observation.** None. Every wrong implementation above is defeated with host features the chapters and the pin already have.

## Round 2 (P04b, 13 December 2026, 15:37–15:45 UTC)

Writer B (Opus Medium). Proposal only, not committed. Base `a41ce67`, FilmCraft pin `05825bc05f5a`. Answers [RB1](../RB1-p04-review.md) and [RB2](../RB2-p04-review.md), both of which rejected both rows, and applies X65. [filmcraft.tsv](filmcraft.tsv) is now the installed join with **one row changed (PR071)**. [gates-filmcraft.tsv](gates-filmcraft.tsv) has **4 gate rows**, down from 7.

### Decision: PR001 is dropped and the native preset gate is left uncredited

PR001 goes back to its installed text (`partial`, not converted). Both reviewers say it is the wrong row. Its cells claim `wasm`, guest `document.edit` and no `asset.preset`, but the FC-P1 cases test a host action with zero guest calls (RB1 trace, RB2 coverage). No other FC row carries `asset.preset` (grep of the join). The chapters do support a fair held-out case: personal presets go through the same validator (`persistence.md` §9, line 1086 onward), and `roadmap.md:187–190` defines the disabled-target refusal. **What is missing is a join home.** `xtask joins` rejects IDs outside the 100-row sample (`tools/xtask/src/joins.rs:427–428`). **Decision-changing for the lead:** F0, F1 and the preset half of F5 have no FC credit until W8 names a row or the manifest can point at a non-join test. Ready text for that row (hypothesis):

- **F0.** Install off, then enable only the frozen preset (strength 0.50, pinned to the disabled glow entry). The library shows it with a missing-target marker. Applying it to either placement refuses: pair (0.25,0.25), zero history entries, zero guest calls. Disable it, reopen offline: the preset is hidden.
- **F1.** After Draft, enable the entry separately. Run A selects placement 1: (0.50,0.25). Run B selects placement 2: (0.25,0.50). Cancel and undo each restore (0.25,0.25). Reopen after a reorder keeps the committed pair by placement ID.
- **held.** After freeze, a seed draws N in 2–5 placements, each start strength in [0.05,0.45], a target k and a personal preset value v in [0.05,0.95]. Only k reads v. The others keep their drawn values exactly. Undo restores k. Flat and folder reopen keep the result.
- **Cheats.** The RB1 "always edit the last duplicate" adapter fails run A and the held case whenever k is not N. The RB2 lookup keyed by values 5 and 7 (or 0.50) fails the held v. Editing a disabled target fails F0. The old disabled-target *edit* case, which contradicted the roadmap, is gone.

### PR071 · FC-R1 (hash `5967b8fd8b8d7699`)

| Reviewer point | Change |
|---|---|
| RB1: keep the identity Motion run; translation cannot prove blur order | Case 1 is identity Motion. Case 2 also requires the entry's own output plane to equal the oracle (s,0,0,s) at the untranslated (25,24), so the halo is checked before Motion. |
| RB1: partial alpha 0.625 | Case 1: plane alpha 0.625 ±1e-5 at (73,24) before flattening. The MOV cannot show it, because the writer flattens over black (N2 line 128). |
| RB1: fix the adjustment tick | Cases 3 and 4 are separate runs at the same clip frame 1, with strengths 0.50 and 0.25. A frame lookup gives one answer for both. |
| RB1: two moving sources, half mask, forced CPU | Case 5. Mask x<64, plus a second copy keyed x 4/0/−4 px. The plate's own (81,24) and the copy's (73,64) fall outside the mask. GPU and CPU must agree within 8 codes. FC opacity masks on adjustments exist at the pin (`render/src/lib.rs:377`). |
| RB1/RB2: F4/F5 receipts, both segments, six frames, identities | Case 6: both segments' high−low ≥32 and low−bypass ≥100 codes, i/25 s, each substitution fails only its own segment, plan and Wasm `Raster::kernels` routes, and a cold receipt per live frame bound to placement, tick, strength, route, attempt and plane hash, with E8 digests. Case 7 (F5): repeat, warm replay names its cold predecessor, and a host rebuild fails the digest match. |
| RB1: move the impulse after freeze; RB2: change source at the same frame | Held 1: a seed draws (x,y), y in [32,80], s in [0.32,0.43] and n in {0,1,2}. A fresh one-impulse plate replaces the source at frame n. Held 2: a seed draws the adjustment s and the mask edge. |

At these strengths the codes fall between about 153 and 175. That is my arithmetic with the sRGB curve, which reproduces N2's 137 and 188. It is a hypothesis, not calibrated.

| Cheating plugin (source) | Fails |
|---|---|
| Fixed-position halo at local (25,24) and (33,24) (RB1) | Held 1: y is never 24, so its dots sit more than one sample from (x+8,y) and must be at bypass. It also fails case 1, where (73,24) needs alpha 0.625. |
| Pre-rendered frame keyed by frame number (RB2) | Held 1: same n, new source, so the halo moves and the code is for an unseen s. Cases 3 and 4: one tick, two outputs. Case 6: no attempt receipt. |
| Lookup keyed by strength 0.25 and 0.50 | Held 1 and 2: s is drawn from [0.32,0.43], at least 8 codes from both table values. |
| Constant gain | Case 2: frame 1 must be ≥32 codes above frame 0. Also case 4. |
| Host-specific rebuild (RB1) | Case 7: digests differ from E8 even with equal pixels. |
| Baked-only, bypass or adjustment over the sentinel | Case 6 (live segment ≥100 over bypass) and cases 3 and 4 ((41,60) at bypass). |

**Rejected or deferred.** RB1's decisive repeat (impulse at x=48) is replaced by held 1, which is stronger because nobody knows the position before freeze. RB1's `anim@1` and compute-cell trace: I left the product cells (`host-kernel,gpu-plan`) as they are and put both routes in case 6. Changing them would restate PR071's product claim. Seam F-10 stays added from round 1.

### Not credited by these rows (explicit gaps)

- **F0, F1, F5-preset:** everything above (no row). Also cross-app revocation, historical items, detached checkpoints and unsafe-write refusal (RB2).
- **F2:** Motion scale (no oracle for resampled codes), origin, reverse, speed, Hold Filters, refused growth, two placements before Motion (W8 package 41).
- **F3:** timed audio and preview/monitor branches. The FC064 product row itself has no join ID.
- **F4:** sink inventory beyond MOV, proxies, failed or duplicate tile, stale attempt and draft plane, revocation cuts, sidecar failure, caption order, interrupted switch (W8 package 43, N2 item 4).
- **F5:** the L1 adapter count with its L2 projection (X7), refusal pairs and the N2 timing series.
- **PR071-wide:** spread and intensity (4 uncredited cases).

### Validation (measured, 15:40–15:41 UTC)

The scratch copy is at `~/.cache/p04b-1213/{joins,gates}`, using the prebuilt xtask (not rebuilt).

- `joins docs`: exit 0. Compared with the installed run, the only differences are filmcraft `distinct_shapes` 94→95 and F-10 22→23.
- `joins docs --gates filmcraft`: exit 0. F2, F3, F4 and F5 under FC-R1 have one row each.
- **Falsified:** turning the two `held:` clauses into `case:` fails ("needs a held: case"). A hash changed by one digit fails ("stale hash for PR071").

**Not verified:** no app, render, decode or receipt ran. The seed-drawn codes and the GPU/CPU agreement are predictions. The tags (`[FC-R1, F3]`) are my convention, and no tool checks them. Fresh blind reviews are owed.

---

## Round 1
13 December 2026 UTC, writer B (Opus Medium). Proposal only. Base `9f5e36a`, FilmCraft pin `05825bc05f5a`. Files: [filmcraft.tsv](filmcraft.tsv) (full copy of the installed join, two rows changed) and [gates-filmcraft.tsv](gates-filmcraft.tsv) (manifest, 7 gate rows). No review has run yet.

### Rows chosen

| Row | New status | Gates (manifest) | Why |
|---|---|---|---|
| PR071 | `paper+converted` | F2/FC-R1, F3/FC-R1, F4/FC-R1, F5/FC-R1 | W8 lines 100, 105–106: FC064 (move clip, then adjust below a sentinel) has no join row. PR071 is the related glow control. Packages 41–43 and 45 need two different decoded live results with the upper sentinel fixed. Package 44 is not an F gate. |
| PR001 | `partial+converted` | F0/FC-P1, F1/FC-P1, F5/FC-P1 | W8 line 107: native preset library. Package 38 (F0) shows the marker with the preset enabled alone. Package 40 (F1) refuses a disabled target and undoes one apply. F5 reruns both. |

**Subset IDs live in the gate column, not as join IDs.** Source: `xtask joins` rejects any ID outside the study's 100-row sample (`tools/xtask/src/joins.rs:412–414`). So W8's "give the fixed-radius subset its own IDs" cannot add join rows. Each case in the converted cell starts with its subset tag. `[FC-R1]` and `[FC-P1]` cases are credited to the named gates. `[PR071-wide, uncredited]` cases and PR001's untagged chord cases stay in the row as the product claim, but no gate credits them. This is the W8 narrowing, applied by tag. The hash still covers the whole line, so any change to an uncredited case needs a re-review too.

**Seams.** All present at the pin, source: render `item_layer_ex`:580 and `adjustment_layer`:346, plan `plan_frame`:283, engine `Session`:584 and `edit`:1238, export `frame`:288 (`git --no-lazy-fetch show 05825bc05f5a:<path>`). `xtask seams` reports 780 verified. PR071 gains seam F-10 (`motion_matrix`) because its cases now translate the clip. That one change raises filmcraft `distinct_shapes` from 94 to 95. It is the only other difference in the report.

### Rows left uncredited

- **File parameter (W8 line 108): no FilmCraft gate. Decision-changing.** Its consumers are EffectCraft only (`project/src/props.rs`, `engine/src/cmd/prop.rs`), and its package 25 is E2. F4's broker is export custody, not `FileRef::read`. The FileRef rows PR024, PR082 and PR084 stay plain. A refusal-only form was not the problem: grant range A gives bytes A, range B gives bytes B, deny gives nothing. That makes two distinct outputs. Hypothesis: if the lead wants an FC File-parameter gate, W8 must name an FC seam first.
- **No FC row carries `asset.preset`.** Source, `grep` of the join. PR001 (`tx.apply_preset`, wasm, `document.edit`) is a related control, like PR071. It is not equivalent. PR008 has a `missing:` operation, so I did not use it. The reviewers should confirm the PR001 choice.
- PR064 (transition), PR031 (glow graph), and the PX63 pilots PR024, PR046 and PR047 gate no F0–F5 package. They stay unconverted here.

### Cheapest wrong plugin per row

All of these are hypotheses, reasoned from the fixture. The expected codes come from N2 lines 74 and 139 (137 codes at 0.25, 188 at 0.50, ±8, high minus low ≥32, low minus bypass ≥100). Nothing was rendered.

| Row | Wrong plugin | Fails case |
|---|---|---|
| PR071 | **Constant gain** (one fixed halo, for example the 0.25 halo at every strength). This is the cheapest. | The clip-frame-1 case. Red at (33,24) must reach 188 and be ≥32 above 0.25. It passes frames 0 and 2. |
| PR071 | Baked-only (FilmCraft plays the EffectCraft EXR, and the live entry does nothing) | Clip frame 0. The live (33,24) must be ≥100 codes above bypass. |
| PR071 | Pass-through or do-nothing | Same frame-0 case. It also fails the null. |
| PR071 | Ignores Motion (halo at source coordinates) | Frame 0: (25,24) must stay at bypass, and (33,24) must show the halo. |
| PR071 | Adjustment also applied above the sentinel | The adjustment cases: (41,60) must stay at bypass. |
| PR001 | **Fixed-value apply** (always writes 5). This is the cheapest. | The threshold-7 case needs (2,7). |
| PR001 | Do-nothing | The first case needs (2,5) and the marker. |
| PR001 | Applies without checking enabled state or cancel | The disabled-preset refusal and the cancel case, each needing (2,2). |
| PR001 | Runs guest code for a host apply | Zero guest calls while code is unapproved. |

**Equal-output controls** (RF1 counterexample): PR071 clip frame 2 matches frame 0, because both have strength 0.25. Only the green marker moves. The sentinel pixel is unchanged at both adjustment strengths. Each control sits beside at least two cases with distinct outputs.

**New fixture parts, hypothesis.** Two parts are mine, not N2's: the +8 px translation (N2 line 133 only says "at F2 add a translated case") and the sentinel, an opaque red (10,0,0,1) at (40,60) on an upper track. The sentinel is above threshold, so a wrongly applied adjustment would put a halo on it. The moved coordinates (33,24) and green (106,14) follow from N2's geometry. The undo-after-reopen order is kept separate because FC undo uses in-memory snapshots (seam F-05 "today" text). Whether undo survives a reopen was not checked.

### Validator runs (measured, 15:29–15:30 UTC)

Scratch copy at `~/.cache/p04-1213/{joins,gates}`, with prebuilt `tools/xtask/target/debug/xtask` (not rebuilt).

- `joins docs ~/.cache/p04-1213/joins`: exit 0. The diff against the installed run is only filmcraft `distinct_shapes` 94→95 and F-10 usage 22→23. `repeated_nulls` stays 0.
- `joins docs --gates filmcraft ~/.cache/p04-1213/joins`: exit 0. Counts: F0/FC-P1 1, F1/FC-P1 1, F2–F4/FC-R1 1 each, F5/FC-P1 1, F5/FC-R1 1.
- Hashes: PR071 `f77d2401d2bca508`, PR001 `86a86d184c79eb36`.
- Falsified: dropping PR001 from the manifest fails plain `joins` ("converted row PR001 is not named"). A one-digit hash change fails `--gates` ("stale hash for PR001"). Restoring the file passes.

### Not verified

No app, guest, render, export or decode ran. The text check cannot show that the cases are the right ones. Two blind reviews must try the cheapest wrong plugin on both rows (W8 line 98). The subset-tag convention is mine, and no tool enforces it.
