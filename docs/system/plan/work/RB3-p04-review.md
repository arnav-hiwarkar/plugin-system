# RB3 · PR071 / FC-R1 · Reject

**2026-12-13 UTC · source, measured hash, hypothesis test outcomes.** Hash `5967b8fd8b8d7699` matches all four manifest entries. Seven fixed cases, two held cases and four uncredited spread/intensity cases. FC064 supports the fixed-radius subset. [Manifest](P04-filmcraft-gates/gates-filmcraft.tsv#L1) · [W8](W8-implementation-order.md#L94) · [FC064](../../needs/checks/filmcraft-workflows.md#L110) · [Original PR071](../joins/filmcraft.tsv#L71)

| Wrong implementation | Exact discriminator |
|---|---|
| Constant gain | F2 translated, frames 0/1 at (33,24) require 137/188 ±8 codes and a rise of at least 32 codes. |
| Baked only | F4 live segment at (33,24) stays at bypass. Its low frame must exceed bypass by at least 100 codes. |
| Pass-through | F2 identity at (25,24) stays at bypass. Expect 188 ±8 codes and at least 100 above bypass. Alpha at (73,24) stays 0.25 instead of 0.625 ±1e−5. |
| Keyed only by frame | F3's two unmasked frame-1 runs require 188 and 137 ±8 codes at (33,24) and (81,24). |
| Keyed only by strength | F2 frames 0/2 at 0.25 require green at (100,14)/(106,14). A strength-only halo laid over live pixels still misses the held clip's relocated halo. |
| Fixed halo position | Held clip example `(x,y,n,s)=(40,40,1,0.40)` needs 170 ±8 codes at (49,40) and bypass ±8 codes at (33,24). |
| Host-only rebuild | F4 needs positive guest dispatch for each consumed live plane on both routes. F5 needs the E8 module digest and a compatible cold predecessor for warm reuse. |
| First plane per placement | In one instance, F2 frames 0/1 require pre-Motion red and alpha 0.25/0.50 ±1e−5 at (25,24). Fresh instances hide the bug. A cache keyed by placement, tick and strength can pass every case. The held replacement starts cold and warm replay repeats the source. |

**Case audit.** Both F2 cases and both unmasked F3 cases fit N2. The masked F3 case samples only zero x offset. Check 188 ±8 codes at (29,64) and (21,64) on frames 0 and 2 at strength 0.50. Held F3's branches at x=81 fit the mask, but five of seven edges sample like edge 64. F4's PTS and substitutions fit N2. Add absolute code checks for both routes and require refusal before publication when fed an earlier plane. F5 repeats E8 and the subset. F2 retime, F3 audio, F4 writer negatives and F5 F0/F1 remain open. [N2](N2-writer-path.md#L74) · [W8 packages 41–45](W8-implementation-order.md#L84) · [Roadmap](../../roadmap.md#L191)

**Held arithmetic and replay.** Over-black sRGB gives 153–175 codes at strengths 0.32–0.43. The 8-code separation clips the band to `[145,180]`. At 0.42 and 0.43, 181 and 183 codes fail despite meeting N2's ±8 tolerance. Use 0.32–0.41 and define box distance per axis. Prime the same instance, placement, tick and strength on the frozen plate, then swap only the source. The example must move the halo from (33,24) to (49,40) with fresh input-bound dispatch and consumption receipts. [N2](N2-writer-path.md#L135) · [X65](../README.md#L51)

**Classes a and c.** Replay can pass, and the keyed cases omit required `anim@1`. No b, d or e finding. `raster.effect`, `plan` and `Raster::kernels` fit supplied pixels with scope `none`. All five seams resolve at FilmCraft `05825bc05f5a` (`keyframe_move.rs:43`, `render/src/lib.rs:346,472,580`, `plan.rs:283,334`, `colorman.rs:70`, `pipeline.rs:288,350`). Masked adjustments fall back to CPU at that pin. A GPU-enabled run needs a route receipt to establish GPU work. The kit pin `7c9c70be34e1` has no runtime. No app, codec calibration or guest ran. [SDK](../../sdk.md#L618) · [Kinds](../../kinds.md#L1753) · [Seams](../joins/seams.tsv#L477)
