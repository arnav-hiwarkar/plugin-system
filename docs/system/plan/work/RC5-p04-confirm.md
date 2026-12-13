# RC5 · PR071 confirmation · reject

**Decision — reject the round-5 row as a complete confirmation.** The reference arithmetic is right and the saturation seed is satisfiable, but the seed does not force all stated negatives to distinguish a wrong implementation. In particular, `T=(0,0)` is legal, so applying Motion before the effect is indistinguishable from applying it after; this known wrong implementation can pass. The row also does not require replacement plate `Q` to differ from `P_n`, or the clip frames to differ. **paper:** row `rows5.tsv`, FC-R1 manifest hash `bb17e73cd42bc9d5`. **source:** pinned FilmCraft is `05825bc05f5a`; mask mix is `original + (effect-original)*coverage`, and the clock is 254,016,000,000 ticks/s.

## Reference checks

**paper, recomputed:** Four red-10 impulses in the 3×3 box around clear `p`, at `s=.33`: each excess is 9, so `light=4×9×.33/9=1.32`; expected linear RGBA `(1.32,0,0,1)`, decoded/clamped codes `(255,0,0,255)`. This also satisfies the saturation constraint at every `s∈[.33,.40]`: `light=4s≥1.32`.

**paper, recomputed:** Put red-10 at border `(0,0)` and a black alpha-.25 pixel at `(1,0)`, with no other impulses in its box. Its one sample contributes `light=.33`; expected linear RGBA `(.33,0,0,.25+.75×.33)=(.33,0,0,.4975)`, codes `(155,0,0,187)` using the row’s per-channel transfer rule. (An alpha-linear byte convention would encode alpha as 127; the row must state which decoder it means.)

## Known wrong implementations

| Wrong implementation | Falsifiable row case; wrong result vs expected |
|---|---|
| constant gain | F2, `.33` clear neighbor: fixed `.50` gives 188 vs 155 |
| baked-only | F2/F4 live clip: no fresh dispatch receipt vs required receipt |
| pass-through | F2 clear neighbor: 0 vs `.33` (155) |
| frame-keyed | F2 keyed strength changes: stale `4s_prev` vs `4s_i` at saturated cluster |
| strength-keyed | swap at same strength: `R(P_n,s)` vs required `R(Q,s)`; only if `Q≠P_n` |
| fixed halo | F2 distance-3 clear sample: nonzero halo vs 0 |
| host rebuild | F5: host digest differs vs frozen E8 digest |
| first-plane replay | F2 next distinct request: prior plane vs `R` of consumed plane |
| `(placement,tick,strength)` cache | F4 same-tick swap: old input hash vs required Q hash; only if `Q≠P_n` |
| one-sided halo | F2 clear neighbor on omitted side: 0 vs `.33` |
| binary mask weights | F3 `.50` effect × `.50` mask: 188 vs expected 137 |
| max-of-excess | four-impulse clear center at `.33`: `.33` (155) vs `1.32` (255) |
| writer holds earlier EXR frame | F4 output 2 marker: 188 vs fresh frame-2/bypass marker; red-only held plates need distinct frames |
| strength-only stale guard | F4 same-tick source swap: accepts old plane vs required typed refusal |
| lag-by-one guest | F2: prior source hash/plane vs current request’s source hash/plane |
| output-tick-only writer guard | F4 swap at same output tick: publishes old plane vs required hash-mismatch refusal |
| error only on lit border pixels | F2 border impulse’s clear neighbor: required `.33` (155) plane vs error/refusal |
| Motion in wrong order | **Passes when legal `T=(0,0)`**; same plane either order |
| light rounded to `.01` | F2 one `L=3` impulse at `.33`: `.07` vs exact `.07333…` (plane tolerance fails) |
| omit alpha clamp | saturated clear center: alpha `1.32` vs 1 (whole-plane tolerance fails) |

## Additional passing implementation

**hypothesis:** A guest that applies coverage to red only and ignores green/blue excess passes every FC-R1 red-only seeded plate, although it is wrong for general RGB. That is outside the credited scope by design. The hard counterexample (treat alpha-zero as one for alpha output) does fail: any untouched clear pixel becomes alpha 1 instead of 0, violating the whole-plane check.

**Required correction:** constrain `T≠(0,0)`, `Q≠P_n`, and distinct source planes for the held replay cases, and choose fixtures that force each numerical discriminator. Until then, the row cannot claim every known wrong implementation fails. **Measured:** no app render or build run; review arithmetic and pin-source inspection only. **Date:** 2026-12-13 UTC.
