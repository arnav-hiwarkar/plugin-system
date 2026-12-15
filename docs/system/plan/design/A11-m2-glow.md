# A11 M2 · replacement guide and inspect
Adopt AM1:19–27 C1–C7 together, including O3/O5/O6. Proposed generated Rust, no compiled claim.
The template maps source to upstream at this cut and return to stable port out. Multiple inputs must
name their bindings. Packaging produces a closed graph or diagnoses a dynamic body. Never call it at Declare.

```rust
use craft_plugin::prelude::*;
#[derive(Params)]
struct Glow {
    #[param(default = 24.0, range = 0.0..=200.0)]
    sigma: Px,
}
fn glow(source: Image, p: &Glow) -> Result<Image> {
    let bright = source.bright(white(0.8));
    Ok(source.light(bright.blur(p.sigma), 1.0, Halo))
}
craft_plugin::plugin! {
    effect "glow" => glow;
}
```

Image means associated linear 709 D65 binary32. Straight Y709 at or above 0.8 white with positive alpha
passes through, otherwise clear. Blur associated RGBA X then Y with AM1:153–158 normalized coefficients,
transparent outside, full denominator. Zero sigma copies the blur input. The final light still adds it.
For base (p,a) and spread (q,b), return (p+q,a+(1−a)b). A clear neighbour inside receives (q,b).
The first pixel outside receives nothing. Freeze signed rectangle, phase, origin and transform before tiling.
Use EC source before padding or composition for adjustments, FC clip before Motion, PC raster canvas.
PAR is width/height, positive rational. Distances use stored pixels even at 2:1. Reject unmapped grid changes.
Preview starts at full canonical input, area averages rational cells from top left in source order before
threshold, never a proxy. Scale sigma per axis. Costs below assume resident CPU, no mask or staging,
fused store verification and identity canvas transform. Half adds one reduction plus full upstream work.
Each short finish label resolves to a pinned recipe. Reject unknown downstream clamps or unproved stores.

```text
EC layer before placement  Bpc8 unmanaged  linearize off  confirm sRGB D65 + EC255 clip
[0,640)×[0,480) PAR 1 stored px  Halo cropped  clear outside  same output
Image linear 709 P f32 white 1  straight Y≥.8  bright 1  Halo gain 1 light 1
blur XY 2  full denominator  sigma 24 [0,200] reach 72  half box input sigma 12 reach 36
encoded P divide/decode/associate in  linear P mix then EC255 out  preserve unchanged
CPU 1 in + 4 kernels + 1 check + 1 out = 7  half 8  guest copies 0  no extra grants
source → out  origin 0,0 identity  preview from full P before bright  no mask  no later clamp
EC255 clips at store only. Unconfirmed assignment refuses. Managed linear 709 P float direct 5.
```

```text
FC clip before Motion  SDR 709 wide_gamut off  direct Exact  white 1
[0,640)×[0,480) PAR 1 stored px  Halo cropped  clear outside  same output
Image linear 709 P f32  straight Y≥.8  bright 1  Halo gain 1 light 1
blur XY 2  full denominator  sigma 24 [0,200] reach 72  half box input sigma 12 reach 36
linear P mix  preserve unchanged  HDR white 203 cd/m² or SDR wide uses 2020 A/B rounded
CPU 0 format + 4 kernels + 1 check = 5  half 6  wide full 7  guest copies 0  no extra grants
source → out  origin 0,0 identity  preview from full P before bright  no mask  no later clamp
Direct float has no clamp. Reject unregistered mappings. Wide rounded return requires verified reload.
```

```text
PC raster canvas RGB U8 S  untagged  confirm sRGB D65 + PC255 clip  constant sigma
[0,640)×[0,480) PAR 1 stored px  Halo cropped  clear outside  same output
Image linear 709 P f32 white 1  straight Y≥.8  bright 1  Halo gain 1 light 1
blur XY 2  full denominator  sigma 24 [0,200] reach 72  half box input sigma 12 reach 36
decode/associate in  linear P mix then divide/encode/PC255 out  preserve unchanged
CPU 1 in + 4 kernels + 1 check + 1 out = 7  half 8  guest copies 0  no extra grants
source → out  origin 0,0 identity  preview from full P before bright  no mask  no later clamp
PC255 clips at store. Linear 709 straight F32 uses verified rounded divide and reload, 7. Unknown tag refuses.
```

PC proof domain is finite registered RGB with valid alpha, exact supported tag or explicit assignment,
available native bypass and verified recipe. Keep locks and mode restrictions. Unchanged canonical words
after optional linear associated Mask mix preserve all native words including hidden straight colour.
Changed clear stores black. Verify changed float against the specified rounded native result, never require
exact re-association except on an explicit Exact route. Integer requires visible saved acceptance.
R42:78 observes 15,890/200,000 discrepancies in a fractional trial, no document prevalence follows.

Recount using R04c:99–115 expanded AU1 rubric, 3 setup + 11 edit + 2 test + 1 enable + 2 package +
1 installed = 20. Edit counts parameters, units, signal, port preset, catalogue body, Result, purity,
development pin, eligibility, Halo and extent. PAR and preview are preset details. AM1:225–234 folds
port, eligibility and extent into defaults for 17. Count 13 nonblank, four authored (attribute, field,
bright, light), three operations, zero guest calls. Independent goldens only. At half a 2×2 opaque block
with one white and three black averages .25 before threshold, so no spread. Test tile seams, 2:1 PAR,
clear neighbour, fractional .03/.07, hidden paint and refused finish. Compare canonical words at equal
demand before different stores. D41:93,101, R41:182–198, AM1:44–98,127–191,208–265.
