# RB5 · PR071 / FC-R1 · 2026-12-13 15:56 UTC

**Reject, class a (paper).** Hold EXR handoff frame 0 into output frame 2 at 0.08 s on both exports. Keep its PTS and the entire live segment correct. Both EXRs have 137 ± 8 red codes at (25,24). Raw substitution still fails the handoff, and the live receipt, stale-plane, held and warm checks all pass. Add the N2 marker check to F4. At frame 2, green at (98,14) must be 188 ± 8 codes and (92,14) must match clear bypass. The held picture reverses those results. [N2:74,137–139](N2-writer-path.md)

| Wrong implementation (paper) | First discriminating check |
|---|---|
| Constant gain or halo amplitude | F3 same frame 1 at (33,24) requires disjoint ranges, 129–145 and 180–196 red codes. |
| Baked-only or pass-through | F4 live output frame 3 at (33,24) needs 137 ± 8 red codes and ≥100 above bypass. |
| Output keyed only by frame number | F3 same frame 1 needs both 137 and 188 ± 8 red codes at (81,24). |
| Output keyed only by strength, fixed-position halo, first-plane replay or cache keyed by placement/tick/strength without source invalidation | Held clip swap keeps those keys fixed. New ring needs `(s,0,0,s)`, old (25,24) needs zero, and fresh dispatch must bind the changed input hash. |
| Correct at frozen strengths, one-sided at unseen strengths | Either held case needs all eight ring taps. An omitted pre-mask tap gives zero red and alpha where each must equal `s` within `1e-5`. |
| Host-only rebuild without guest execution | F4 lacks a genuine cold dispatch receipt for live frame 3. At F5 a rebuilt guest also fails the E8 digest comparison. |
| Writer checks only strength when accepting a plane | **Passes.** Frame 3 into 4 changes strength from 0.25 to 0.50. Also inject frame 3 into 5 at 0.25. Require refusal at output frame 5, source frame 2, before publication. |

**Paper / measured arithmetic.** F2 identity gives partial alpha `0.25 + 0.75×0.50 = 0.625`. Translation moves the neighbor +8 px. Both unmasked F3 strengths follow N2. The moving mask case keeps the upper sentinel and outside taps intact. The held F3 boxes are disjoint and only the left ring is inside the mask. Held strengths 0.33–0.40 give 155, 158, 160, 162, 164, 166, 168, 170 red codes, each ±8, from the pinned sRGB transfer. F4 exercises the two export routes, F5 repeats the pair and names the warm predecessor. These are W8 subsets. F3 still needs cached-vs-forced-CPU evidence, and independent spread stays uncredited. The 12-column row hashes to `d0c39755cdd79b52` for all four manifest entries. Codec and runtime unverified. [W8:84–106](W8-implementation-order.md) · [Roadmap:82–85,170–212](../../roadmap.md)

**Source.** No b–e finding. At FilmCraft `05825bc05f5a` the anchors resolve: F-10 `keyframe_move.rs:43` and `render/lib.rs:472`, F-11 `render/lib.rs:346,655–663`, F-12 `render/plan.rs:283,338–345`, F-16 `render/colorman.rs:70`, F-27 `export/pipeline.rs:288,368–378`. `clip_ops/replace.rs:48–86` keeps the ordinary clip ID and source In. `color/lib.rs:201` gives the transfer. `raster.effect`, `anim@1`, no guest scope and `Raster::kernels` fit. Cite F-28/F-29 for publication and distinguish output frame 4 from source frame 1 (`project/track.rs:210–216`). [Kinds:377–405,1753](../../kinds.md) · [Compute:863–867](../../compute.md) · [Seams:477–496](../joins/seams.tsv)
