## A · One author file

```rust
use craft_plugin::prelude::*;
#[derive(Params)]
struct Glow {
    #[param(default = 1.0, range = 0.0..=1.0)]
    strength: f32,
}
fn glow(source: Image, p: &Glow) -> Result<Image> {
    let bright = source.bright(white(0.8));
    Ok(source.light(bright.blur(Px(24.0)), p.strength, Halo))
}
craft_plugin::plugin! {
    effect "glow" => glow;
}
```

13 nonblank, nine generated, four authored lines (attribute, field, bright, return), one control.
Delta from X:38–50 and A11-m2-glow.md:7–19 by request. Fixed sigma, unitless gain limited here to 0–1.
Px constructor and scalar syntax illustrative. Result is closed recipe construction pseudocode only.
Packaging rejects dynamic bodies. Runtime failures belong to the host. No guest callback or catchable error.
D41-host-operations.md:83,93,101–102 gives zero gain identity. Positive gain scales light only.
At a clear neighbour with spread (.4,.4,.4,.5), strength .5 yields (.2,.2,.2,.5), zero yields clear.
Show that coverage discontinuity in details. Never use a clipped white centre to judge the slider.
The earlier sigma template is a different schema. Do not reinterpret a saved sigma as strength.

## A · Six shared guarantees, one veto each

1. **Kit validates the closed recipe** (X:34–57,219–236). One stable ID, entry, strength, source → out,
   static operation versions and allowed finishes. Refuse unknowns before access or equal bytes can mean
   different effects. Host kernels only, zero guest execution. No general-purpose module loader needed here.
2. **Editor freezes intent** (D04-contract.md:24–31, X:153–161). Capture immutable target, occurrence,
   effect-time value, actual upstream decode, generation, demand and recipient. Enable exact package and
   approval epoch. Reinstall starts Off. No ambient capabilities. Otherwise a second clip can use the first.
3. **Editor binds the visible offer** (X:463–473, V:14–27). One exact cut, grid, profile and verified return
   or named refusal. Integer finishes require declared opt-in and policy approval even to offer. Otherwise
   .5 linear becomes code 128 instead of sRGB 188. Exact-only refuses these integer routes.
4. **Kit admits all work first** (D04-contract.md:107–140, PK-PERF-final.md:28–42,94–103). Bound full
   parent, halo, scratch, transfers, checks, worker count, total work and peak live bytes against host limits.
   Refuse over budget with need and limit. A small preview could otherwise hide a full decode.
5. **Kit evaluates and checks privately** (X:464–470,498–499, R:43). Require finite associated linear
   Rec.709 D65 binary32, exact layout, valid alpha, each demanded interior once, unchanged native words
   preserved and registered store/reload checked. Otherwise even a partial frame could look successful.
6. **Editor guards actual use** (D04-contract.md:33–55, X:161–174 amended by R:53–59). Compare expected
   ordered parents independently against production and re-resolve target, demand, binding and live rights
   at lookup, submission, insertion and every transfer including warm hit, conversion, queued Apply and swap.
   Only opaque private leases cross waits. At each recipient serialize fresh single-use comparison and
   send/swap with invalidation. Refuse unguardable exits. Otherwise revocation can lose in the queue.
   One terminal reason per occurrence/generation/route. Revoked beats cancelled beats stale. Initial denial
   is Denied. Fence now, retire after work stops, clear affected views, stop dependent output. No stale pixels.

Use AM1-operations-signal-amendment.md:142–149,161–165,177–195 (read fb92963b3bb7059e).
S1/2/8 and O3/5/6 apply. Signed fixed crop, origin, phase, transform and positive PAR, stored px.
Full parent first, area before straight Y≥.8 at positive alpha. Clear outside, full denominator.
S5 once on associated RGBA before finish where admitted. Hold disputed PC selections. S3/4/6/7 and
O1/2/4 wait for keys, numerical coverage, depth, picker, cube, ramp and edge respectively.
Four lines max per offer (verdict, action, target/crop, binding). Expand for the above, locks, digests,
clamps, grants and cost. Fused CPU estimates without mask or staging per T:210–232, V:25 follow.
Full/half sweeps EC and PC 7/8, FC 5/6 (four kernels + scan, two conversions where needed, one reduction
at half). Sigma/reach 24/72 → 12/36 px. Zero guest copies. Show additional actual work and peak bytes.
FC UHD full 3840×2160×16 = 132,710,400 B before half output 33,177,600 B. No speed claim.

