# CV4 · Round 4 confirmation of PR071 and AE029

**13 December 2026 UTC · Paper review and measured reference arithmetic.** Both rows still admit a wrong cache. FilmCraft never moves a warm mask edge. EffectCraft changes A, but every required A change also changes a half-resolution copy. The distinction matters even when every receipt contains the correct full-resolution SHA-256.

I read [PR071:71](../joins/filmcraft.tsv#L71) and [AE029:30](../joins/effectcraft.tsv#L30) before the reports. **Measured** at 17:30 UTC, `tools/xtask/target/debug/xtask joins docs --hash <study> <row>` returned the two hashes below. Each matches lines 2–5 of its [FilmCraft](../gates/filmcraft.tsv) or [EffectCraft](../gates/effectcraft.tsv) manifest. These are workspace rows over plugins-home `e94261a33ff0`. I applied [X66:41](../joins/README.md#L41) to the row text alone.

## PR071 · A position change can reuse the old mask

**Source.** At plugins-filmcraft `05825bc05f5a`, `adjustment_layer` applies the effects to the backdrop before weighting the result (`crates/render/src/lib.rs:346–387`). `mix` interpolates all four channels (`crates/render/src/mask.rs:170–177`). Blocking export and `export --queue` are distinct commands (`apps/filmcraft-cli/src/main.rs:80–92`). The workflow is a live masked adjustment using `raster.effect`, `anim@1`, `plan` or `Raster::kernels` on supplied pixels, scope `none` ([kinds:377–407](../../kinds.md#L377), [compute:204,865](../../compute.md#L865)).

**Hypothesis · passes.** Cache the mixed adjustment by placement, sink, route, tick, strength, exact backdrop hash and opacity. Omit rectangle position. On a miss use the correct strict inequality. Cases 1, 3, 4 and the warm clip in 5 have no adjustment. Case 2 never moves its rectangle. The held run repeated in case 5 draws one edge. Changing opacity misses, and changing T misses. The static east probe is clear and all receipts, writer checks and nulls pass. The separate spread controls need no change. This also works if only the queue has the bug.

**Measured.** At strength 0.353 and T=(3,−2) px, the level-2 impulse at (22,24) lands at (25,22). With edge 26 px, west (24,22) rises from 0.019611111 to 0.027455555 linear red when opacity goes from 0.50 to 0.70. East (26,22) stays zero. Move only the edge to 27 px. Three pixels change. East must now read 0.027455555 in red and alpha. The stale mix leaves both zero, well outside 1e−5.

| Other attack | Outcome under the held clause |
|---|---|
| Include column x_m on initial render | Fails the clear east witness and the explicit inclusive-edge null. Keep the upper sentinel clear of the witnesses. |
| Ignore opacity only | Fails the w′ whole-plane check and the opacity null. This closes CV2 P1 for a primed sink. |
| Ignore the backdrop only on `export --queue` and serve the old mix | Fails. The held text names that sink. At w′=0.70, flipping dy moves the west value from (24,22) to (24,26). The former must become zero. A stale publication also violates the backdrop null and the fresh dispatch requirement. |
| Refuse every T edit, on every sink | Passes the explicit “or refuses”. No writer plane, decode or dispatch exists to compare. A refusal prevents stale delivery but proves no successful edit. T is a valid in-range input. This is insufficient for positive replay credit. |

**Paper · minimal held edit.** “On each sink independently prime the adjustment at w, verify a warm repeat, then apply the w′ edit. Before changing T, move only the edge from x_m to x_m+1 px at w′. Require the former east sample to change from zero to w′·s_i/9 in red and alpha. Keep the sentinel off both probes. Then flip dy with the new edge fixed. Require fresh dispatch on the new B and successful delivery on that sink. Compare the current mix with the sentinel over it at every step.” Delete “or refuses” for this positive T edit. Add “the old composite survives an edge-only edit” to the null. A true entry hit on a mask-only edit remains legal.

**Paper · two oracle details.** RB7 and RB8 asked to restore P or use Q after replacement. The held sequence still says “the same clip” followed by B=T(P_i). The pin actually changes the item (`crates/engine/src/clip_ops/replace.rs:56–76`). At (3,8) the translated P1 and Q red inputs are 5 and 7. Insert “restore the original P sequence before the adjustment”. Also use one writer oracle. The first w′ equation omits the sentinel, while the later composite includes it. At (41,60) the measured underlying plane is clear. An opaque red-10 sentinel there cannot satisfy both equations literally. The cache attack above survives the intended consistent reading.

## AE029 · A thumbnail can decide every tested B lookup

**Source.** At plugins-effectcraft `c365cc90aa69`, `masked_source` and `content_buf_timed` put masks before the effects and check the content cache (`crates/render/src/pipeline.rs:1469–1497,1650–1673`). `layer_key` accounts for properties and earlier effects (`crates/render/src/cache.rs:764,962–998`). `replace_source` keeps layer properties (`crates/engine/src/cmd/layer/replace.rs:50–68`). The test stacks two supplied-pixel effects using the operations above, scope `none`. Dirt access is outside EC-R1. The following host is hypothetical.

**Paper · distinguish two implementations.** Putting a thumbnail digest in the receipt **fails** C1. The verifier recomputes exact hashes. Instead let B use its own parameters, occurrence, clocks, route, grid and a digest of nonoverlapping 2×2 RGBA means of A as its input key. On a hit reuse the stored B without checking full A bytes. Keep every actual dispatch, receipt, handoff and writer guard correct on the requests tested. Single placements use full inputs.

**Measured · passes on the draw below.** C2 changes B's strength first. Then changing A from 0.50 to 0.25 changes the thumbnail. B really dispatches and reads (0.7638889,0.6354167) in red and alpha at (25,24). H's four rotations and zero-turn A edit give five distinct thumbnails. B red at (46,24) moves from 0.085116029 to 0.083186939. For each of four corner parities the probe distinguished all 112 combinations of 28 allowed strengths and four rotations using only whole 2×2 blocks inside [−3,2]². Their source support fits H's clear [−4,3]² patch. No sampled collision is forced by the strength edit.

C1 checks boundary bytes. C3 exports the same positives. C4 injects writer faults after lookup. C5's rewrite and H's Q mask sequence use one placement. Genuine repeats return correct bytes. Neither the upstream-reuse null nor any other null fires. Wide controls can remain correct. CV2 A1's host that ignores A entirely now fails C2 and H. This cheaper input comparison still passes.

**Measured · missing edit.** Keep the zero-turn stack at a′=0.337 and b=0.383. Move only opaque grey 0.50 from (90,85) to clear (91,85). Both pixels are outside all halos. A and B each change two pixels. All 49,152 bytes of A's 64×48 RGBA32F thumbnail remain identical. The old B leaves (0.5,0.5,0.5,1) at the first pixel and transparent black at the second. The correct B reverses them. This is an exact equality before hashing.

**Paper · minimal H edit.** “After the zero-turn A edit, verify a warm A→B hit. Reserve an aligned 2×2 block away from halos and corners with one opaque grey and three clear samples. Use layer.replaceSource to move only the grey between the two bottom pixels of that block at fixed clocks, masks, placements and strengths. Require fresh A and B dispatches, B consuming the exact new A plane, and both pixels exchanged through C3 and C5.” Add “B retains the old grey position” to the null. For a general check, present the old B as a candidate hit and require rejection when its recorded full input digest differs from the independently recomputed current A digest.

## Earlier findings and reproducibility

| Review | Current row evidence and remaining limits |
|---|---|
| RB3–RB6, CV2 P1–P3 | PR071 held same-tick swap, Chebyshev box, off-grid strengths, whole-plane sum, edge impulse, w′, both routes and named sinks. Cases 2–5 cover fractional weighting, CPU receipt, markers, absolute codes, equal-strength substitution, ticks and installed replay. Operations include animation and compute includes Wasm. Warm edge movement and successful T replay remain open above. |
| RB7–RB8, RC5–RC6, RV6, RV9 | PR071 clamps alpha, checks decoded RGB and linear alpha, forces lit borders, saturation, isolated level 2, nonzero dx and dy and distinct plates. Case 1 recomputes byte hashes and checks the guest echo. Case 4 has three refusals including same-tick replacement. Case 5 rewrites in place. The post-swap source needs the clarification above. |
| RB9–RB10, RV7–RV9, CV2 A1 | AE029 C2 shifts clocks and changes each placement. H requires feather, edge, four directions, two rings, 10–12 impulses, four lit borders and off-grid strengths. C4 exercises the direct writer, duplicate, stale and draft faults. C5 repeats faults after per-sink rewrite. Operations, red-only scope, custody limits and open gate items are explicit. The real EXR tolerance remains unmeasured. |

**Measured · dependency-free Rust.** Ran `cargo run --offline -j 3` in `~/.cache/cv4-1213/`. See `src/main.rs:24–91` for [Coverage v1:39–50](../../../redesign/pair/README.md#L39) and plates, lines 92–128 for FilmCraft and 129–240 for EffectCraft. The 128×96 px draw uses strengths 0.337, 0.353, 0.383 and n=1. It follows [CV2 §4](CV2-gates-confirm.md#4-worked-draws-at-the-current-hashes-measured-all-constraints-checked-by-the-probe) with black at (80,85), grey at (90,85), FilmCraft edge 26 px and EffectCraft's extra red-3 at (103,80) for a distance-3 pair even during rotations. The probe tested reference planes and thumbnail bytes. No app, guest, actual cache, receipt, CLI, queue, EXR or ProRes round trip ran.

Verdict PR071: reject faf231b6c3efc2aa
Verdict AE029: reject b27ea5eeedc46c1a
