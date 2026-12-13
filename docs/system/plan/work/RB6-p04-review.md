# RB6 · PR071 · FC-R1 · Reject (class a)

**Paper · 2026-12-13 15:55 UTC.** Cases numbered in row order. **Measured** · `rows3.tsv:1` has 12 fields. FNV-1a matches `d0c39755cdd79b52` on all four manifest lines (2–5, `tools/xtask/src/joins.rs:631–636`). No app or codec run.

**Hypothesis · survives every case.** Suppose the FilmCraft adapter treats adjustment mask weights as booleans. Both F3 masks select whole columns at integer edges. Every seed gives the same 0 or 1 weights as correct mixing. Unmasked adjustments, pre-mask planes, upper sentinel, clip exports, receipts and E8 stay correct. F5 repeats the same blind spot. Repeat F3 case 5 with mask opacity 0.50. At (33,24), strength 0.50 must give linear red 0.25 and 137 ±8 codes. Boolean inclusion gives 188. Applying the mask twice gives 99. Repeat held F3 with weight 0.50 and expect red s/2. See `docs/redesign/pair/queue.md:47` and `pair/README.md:41–50`.

| Wrong implementation | Paper prediction and distinguishing check |
|---|---|
| Constant gain | F2 #2 at (33,24) cannot hit both 137 and 188 ±8 codes. |
| Pass-through or baked only | F2 #1 misses 188 and ≥100 codes over bypass. F4 #6 live frame 3 misses 137. |
| Frame-only output | F3 #3–4 require 188 then 137 at (81,24) on frame 1. |
| Fixed halo, strength-only output, first-plane replay or (placement,tick,strength) cache | Held F2/F4/F5 swap requires red s→0 at (25,24), red 10+s at the new center and fresh dispatch on changed input. |
| One-sided at unseen strengths | Both held cases require all eight neighbors at s within 1e−5 before masking on both routes. |
| Host rebuild without guest | F4 #6 lacks cold guest evidence. F5 #7 requires E8 digests and a warm predecessor. |
| Maximum instead of sum of excess | Survives all specified FC pixels. Held F3 centers are 3 px apart. Add a pair 2 px apart inside the mask. At s=0.35 the midpoint requires 0.70 (218 codes), maximum gives 0.35 (160). |

**Paper** · For s=0.33…0.40 by 0.01, rounded sRGB gives 155, 158, 160, 162, 164, 166, 168, 170 codes respectively, each ±8. F2 partial alpha 0.625 is correct. F4’s 8-code bands guarantee ≥35 codes separation. Keep N2’s identity export alongside translation. Require cold attempt and output binding on held exports too (X65). FC-R1 is a subset only. Spread stays uncredited (`N2-writer-path.md:74,133–139`, `W8-implementation-order.md:84–88,100–106`, `roadmap.md:82–85,170–175`).

**Source · FilmCraft 05825bc05f5a**, under `crates/*/src`. Fix “tick 4”. At 25 fps sequence frame 4 is 40,642,560,000 ticks and source frame 1 is 10,160,640,000 ticks. Convert held n likewise (`time/lib.rs:4`, `project/track.rs:202–216`). F-10/11/12/16/27 match `engine/keyframe_move.rs:43`, `render/{lib.rs:346–387,580–663,plan.rs:283,338–345,colorman.rs:70,image.rs:227–238,mask.rs:171–175,234}`, `export/pipeline.rs:132,288–316,378`. Bin replacement keeps clip and In for ordinary media (`engine/clip_ops/replace.rs:35,56–82`). No b–d defect. Supplied input needs no scope, `raster.effect,anim@1` fits (`kinds.md:377–407,1753`). No plugin GPU credit. Class e inapplicable.
