# RB4 · Reject PR071 / FC-R1 · round 2

**Paper · class a.** A guest can pass all 7 credited cases and both held cases. Keep the box at the frozen strengths. For intermediate strengths add only the left input pixel’s excess times `s/9`, with normal coverage. Every held positive samples exactly one pixel **right** of red 10. It gets `s`. Distant pixels, masked probes and the upper sentinel stay unchanged. Dispatch and hashes are genuine. Yet the held clip at **(x+8,y−1)** is clear instead of `(s,0,0,s)`. The held adjustment at **(32,23)** fails identically for every mask. Check those planes within 1e−5 and all nine box samples on both routes. Repeat a changed source at unchanged placement, tick and strength to expose stale reuse. [Coverage v1](../../../redesign/pair/README.md#coverage-fixture-v1) · [N2](N2-writer-path.md) lines 74, 133–139.

| Wrong implementation | First decisive observation, in row order |
|---|---|
| Constant gain | F2 translated (33,24) needs 137 → 188 → 137 ±8 codes and rise ≥32. |
| Baked only | F4 live low minus fresh bypass is 0 instead of ≥100 codes. |
| Pass-through | F2 identity (25,24) stays dark and (73,24) alpha stays 0.25 instead of 0.625. |
| Frame number alone | F3 frame 1 at (33,24) and (81,24) needs both 188 and 137 ±8 in separate runs. |
| Plane keyed only by strength | F2 at 0.25 needs the green marker at (100,14) on frame 0 and (106,14) on frame 2. |
| Fixed original halo | Held F2 misses (x+9,y) and leaves light at (33,24), outside the new box. |
| Host rebuild or no guest | F4 lacks matching cold consumed-plane evidence or F5 fails E8 digest equality and warm lineage. |
| First plane per placement | F2 translated cannot give both 0.25 and 0.50 red at local (25,24), regardless of request order. |

**Paper arithmetic.** For 0.32–0.43 by 0.01 the red codes are 153, 155, 158, 160, 162, 164, 166, 168, 170, 172, 173, 175. Both holds allow ±8. The clip’s extra separation intersects that band with [145,180], excluding valid 181–183 codes at the top. Use 0.33–0.40 for disjoint endpoint bands. F3 edges 40–72 exclude (81,24), 88 and 96 include it. Define distance by the larger axis offset so box corners count.

**Source · plugins-filmcraft@05825bc05f5a**, under `crates/`. F-10–12,16,27 resolve at engine/src/keyframe_move.rs:43, render/src/lib.rs:346,472,580, render/src/plan.rs:283, render/src/colorman.rs:70 and export/src/pipeline.rs:132,288,378. Transfer at color/src/lib.rs:201,256–277. Masked adjustments decline GPU at plan.rs:338–345. Verify actual routes. Add `wasm` to compute. No b–d contradiction in paper scope, e inapplicable. Bound `raster.effect`, `plan`, `Raster::kernels` need no grant (kinds.md:377–391, compute.md:865, permissions.md:50–52).

**Measured · 13 Dec 2026 UTC.** Row FNV-1a `5967b8fd8b8d7699` matches gates-filmcraft.tsv:2–5. **Paper** · FC064 (filmcraft-workflows.md:110) supports fixed radius only. Held F4/F5 lack explicit MOV consumption and installed replay. Keep wider PR071 and remaining gates open (W8:84–106, roadmap.md:82–85). No app or codec run.
