# AM1 · Shared amendment for host operations and signal identity

> **Integrator note (Fable, 15 December 2026).** Task AM1 (Astra Medium), file written 08:40 UTC. One shared amendment
> for [D41](D41-host-operations.md) and [D42](D42-signal-identity.md), settling the seven conflicts listed by
> [R42](R42-signal-identity-review.md) and proposing host-offered integer finishes. By its own count, refusals on
> default documents fall from 151 to 0 of 300, with 151 placements needing a confirmation. Not reviewed yet; packet
> PK-SIG-R is running. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in
> the [queue](QUEUE.md).

15 December 2026 · task AM1 · plugins-effectcraft 212e73e0a0af · plugins-filmcraft 9a5b06ca4b9f ·
plugins-photocraft f488dbacd4bb · plugins-craft-libs 51a9d4eea55d.
Astra Medium design draft; source reading and arithmetic only; unreviewed; a proposal for both leads.

Dates, pins, names, formats, revisions, vote IDs and locators are identifiers. All cardinalities including
lines, bits, cases, passes and concepts are counts. All other numbers are arithmetic inputs or results.
EC means EffectCraft, FC FilmCraft, PC PhotoCraft. P means associated RGB, S straight RGB.
All colour conventions below including primaries, transfer, matrices, luminance and HDR white are
**to verify against the standard**. These are proposed numerical rules. No editor is qualified here.

## Joint edits

Quotes are literal fragments with draft line numbers. Replace the affected rule in each draft with the
sentence in its column. Apply the same change to examples, fixtures, exclusions and downstream summaries.
The vote IDs below also label the corresponding detailed rules. Both leads can vote independently.

| Vote | D41 text | D42 text | Choose over alternative and why | D41 replacement | D42 replacement |
|---|---|---|---|---|---|
| C1 | “Direct 0, total 4.” (285) | “4 kernel passes + 1 check” (123) | Include validation over kernel-only totals so the cost includes checking private output. | Glow costs four kernel sweeps plus one validation scan, five direct or seven with entry and return conversions. | Report five logical sweeps direct and seven converted for Glow, including one validation scan and excluding separately priced preview reduction. |
| C2 | “source: Image&lt;Linear709&gt;” (258) | “`Image<LinearRgb>` aliases it.” (87) | Bare Image over parallel aliases so authors see one spelling. | Write Image for I in every public signature. | Image alone names the sealed default linear associated 709 profile, with no second public spelling. |
| C3 | “including out-of-bounds taps in denominator” (94) | “clamp spatial edges” (121) | Clear over repeated edges to avoid inventing light beyond the source. | Blur samples transparent black outside the bound rectangle and retains every tap in its denominator. | Print Glow’s clear border, full denominator and clipped halo rectangle. |
| C4 | “integer sink or an unproved round trip” (132) | “The author must allow it” (196) | Host offer over refusal or author opt-in because ordinary documents need a picture. | Every default Image output permits a registered integer finish chosen visibly by the artist at placement. | The host offers the applicable named integer finish by default and saves the artist’s acceptance without an author permission flag. |
| C5 | “Refuse unproved fractional round trips.” (289) | “an explicitly conditional float route with a private per-result check” (186) | Registered rounded return over either equality gate because division changes legitimate words. | Admit PC straight float through the pinned rounded return and preserve native words for unchanged pixels. | Verify changed straight and wide results against the registered return computation, allowing its rounding on reload. |
| C6 | “unit diffuse white” (55) | “HDR anchor 203 cd/m² per unit” (55) | Fixed HDR anchor over unspecified scale so a threshold has units. | Image white is relative one in SDR and one unit represents 203 cd/m² in HDR. | Map HDR reference white at 203 cd/m² to Image one and keep SDR white relative at one regardless of gamut. |
| C7 | “M = scalar F32 [0,1]” (57) | “one finite binary32 scalar” (63) | Named subset over arbitrary Data so masks remain convex weights. | M is Data quantity Mask, a dimensionless finite binary32 weight in [0,1] independent of alpha. | Require Mask for gate and mix and reject out-of-range or differently named Data before use. |

## Write-back rule

1. Bind one complete signal and a host return recipe, offering a labelled interpretation and finish together
   for artist confirmation on unmanaged EC and untagged PC, with direct linear 709 on ordinary FC.
2. Retain the immutable native source and decode to Image, carrying hidden straight paint privately at zero
   alpha while exposing black there and rejecting nonfinite samples, invalid alpha or invalid associated output.
3. Validate the private effect result and apply the outer mask once in linear P before any finish, returning
   the source directly for equal inputs or zero weight and the effect directly for unit weight.
4. If the resulting canonical RGBA words equal the corresponding input, preserve every original native word,
   including signed zeros and hidden paint, without passing through any subsequent requantizer.
5. Otherwise store direct Image exactly, straight or wide float through the default registered rounded return,
   and integer through the accepted finish, verifying each against its specified native store and reload.
6. Publish only the entire validated result after rechecking the binding, or retain the original, show the
   failure and block dependent delivery.

### Binding and arithmetic behind the rule

**B1.** D04r3 lines 227–249 keep `signal: SignalRef` and output `precision: Exact | Lossy(named result semantics)`.
The Image template expands at placement to Exact for direct and Lossy(recipe digest) for rounded or clipped.
A declared Exact-only output still requires a proof before copy. No implicit downgrade. Defer `Working`
(D04r3 line 538). Replace D08r3 lines 264–275 on integer eligibility, float equality and mix order together.
Retain mode, lock and alpha checks. No indexed or unsupported model writes, automatic document edits or
fallback through an unknown ICC transform. A generator has no source bypass unless a destination base is bound.

**B2.** On default EC and untagged default PC propose “Treat this input as sRGB D65 for this placement”
with the actual finish, clipping and assumptions visible in a private preview. Accept once to commit or cancel
unchanged. This assigns meaning to that stage only. Never infer provenance from depth or Working Gamma.
Tagged PC requires an exact supported profile match. A mismatched or unknown tag needs explicit resolution.
For PC linear float require identified linear 709 or an explicit assignment. Reconfirm changed bindings.
EC defaults at plugins-effectcraft/crates/project/src/settings.rs:257 and PC conventions at
plugins-photocraft/crates/compose/src/adjust.rs:59 do not establish a profile for mixed media.

**B3.** Compare canonical positive-zero words after the outer mix, before serialization, at the same coordinate.
Use the immutable original even for in-place and tiled effects. A partial mask with equal endpoints bypasses
arithmetic to avoid drift. Preserve hidden S only on bypass. Changed zero-alpha pixels store black, including
alpha rounded to zero. Reject nonblack P at zero and require explicit Straight for editing hidden RGB.
Reject inability to bypass the native post-effect write. Preview reduction never writes source words to disk.
Validate inputs during read and compare during validation or return. Charge any extra traversal if unfused.
Rebuild expected recipes and seal actual bytes, success, parent order and coverage per D40r2 lines 11–17.
Include native source words even when canonical inputs match, mask, assignment, finish, grid and revisions.
Recheck grants and withdrawal at reuse and handoff. A failed store never yields a successful receipt.

**B4.** Let f round to binary32 as in O6. PC loads code/N, EC loads code·f(1/N), rounding each operation.
For encoded P divide by positive alpha before decoding, then multiply linear RGB by alpha. For S decode
then associate. At zero return canonical black. For changed output reverse this order, dividing only at
positive alpha. Transfer never touches alpha. For integer sRGB use the following fixed scalar maps on [0,1],
saturating straight RGB before encode, mapping endpoints exactly and rounding the real map once to f.

- Decode x≤.04045 as x/12.92, otherwise ((x+.055)/1.055)^2.4.
- Encode x≤.0031308 as 12.92x, otherwise 1.055x^(1/2.4)−.055.
- Q(v,N) = floor(f(f(sat(v)·N)+.5)). No dither. PC straight N=255 or 65535 uses Q independently.
  EC N=255 or 32768 rounds alpha first, associates encoded RGB with the unrounded alpha, caps each at
  reloaded alpha then applies Q. Perform exactly once. Reject unqualified GPU shortcuts or duplicate writes.
  See plugins-photocraft/crates/raster/src/lib.rs:492 and plugins-effectcraft/crates/raster/src/lib.rs:45,
  plugins-effectcraft/crates/render/src/pipeline.rs:948 and plugins-effectcraft/crates/render/src/pipeline.rs:966.

**B5.** PC linear S float stores f(p/a), reloads f(stored·a). Direct linear P copies words. For EC linear
2020 P and FC linear 2020 P apply A on entry and B on return directly to P, alpha untouched, no clipping,
tone mapping or second transfer. FC uses 2020 for HDR **or** wide_gamut, including SDR, per
plugins-filmcraft/crates/color/src/spaces.rs:419 and plugins-filmcraft/crates/color/src/transform.rs:3.
Proposed coefficient inputs by rows, rounded once before O6 dot products, independent of platform libraries.

    A = [ 1.660491  -.587641  -.072850 ]    B = [ .627404  .329283  .043313 ]
        [ -.124550  1.132900  -.008350 ]        [ .069097  .919540  .011363 ]
        [ -.018151  -.100579  1.118730 ]        [ .016391  .088013  .895596 ]

Other encodings need their own complete registered pair. Require exact agreement with recipe words,
including actual downstream reload semantics, never a global epsilon. Overflow or a missing proof refuses.

### Ten round trips

Arithmetic inputs below. Identity means native → Image → unchanged → native. Changed probes start from
black with the indicated alpha unless specified, replace the canonical value, store and reload. Errors are
absolute against the requested changed canonical component, max over RGB for vectors, for these inputs only.
Black stays black in alpha-only probes. Decimal displays are rounded. Float arithmetic used packed binary32
after each primitive. Observations describe the proposed result before monitor mapping.

| Count | Surface and input | Arithmetic and verdict | Artist sees |
|---|---|---|---|
| 1 | PC U8 S red 200, alpha code 1 or 0 | Identity at 1/255 gives P≈.002265 then copies (200,1). At 0 exposes black and copies (200,0). Both exact. | Faint red or invisible paint recoverable on raising alpha. |
| 2 | PC U16 S, alpha 1 → .5 | Q(.5,65535)=32768 → .5000076294, changed ≤.00000763. | Half coverage with U16 finish badge. |
| 3 | PC F32 S red 4.0, a=f(.07) | Identity P≈.28 copies 4 exactly. Change P to f(.03), divide then multiply → .02999999747 vs .02999999933, changed ≤1.87e−9. | Highlight survives identity, edited edge uses rounded float. |
| 4 | EC unmanaged 8 bpc, assign sRGB, alpha 1 → .5 | 128·f(1/255) → .501960814, changed ≤.001961. | Half coverage after accepting the assignment and finish. |
| 5 | EC 16 bpc, assigned sRGB, alpha 1 → .5 | 16384·f(1/32768)=.5 exact. | Half coverage, integer badge still present. |
| 6 | EC 32 bpc linear 2020, opaque, request Image red (1,0,0) | B → (.627404,.069097,.016391), A → (1.0000002384,−4.24e−8,−6.13e−7), changed ≤6.14e−7. | Red with rounded wide return, no gamut clip. |
| 7 | FC HDR opaque, request Image white at 203 cd/m² | 203/203=1, B → (1,1,1), A → (1,1,.9999999404), changed ≤5.97e−8. Native white identity copies exactly. | Reference white, HDR badge. |
| 8 | FC SDR wide_gamut on, opaque, request (.25,.5,.75) | B → (.35397723,.48556650,.71980125), A → (.24999970,.50000006,.75000036), changed ≤3.58e−7. | Blue tint, SDR white, rounded 2020 return. |
| 9 | FC 709 opaque red −.25 | Direct −.25 → −.25 exact. Same changed request on PC U8 clips to 0, error .25. | Float undershoot retained for later grading, integer black with clipping notice. |
| 10 | Any surface, NaN input or output | Refused before quantization, no replacement by 0 or original channel. | Original remains, invalid sample diagnostic and blocked delivery. |

**B6 · recount.** Count only refusals caused by default colour surface admission for an ordinary Image
writer with valid finite inputs, default RGB documents, available recipes and accepted placement choices.
Recount of plugins-home/docs/system/plan/design/cases.tsv:1 at ed2af48 by unique id and kind plugin + suite
gives AE 51+8=59, PC 91+1=92, PR 46+17=63. Thus 214 writers and 300−214=86 outside this test.
Refused after acceptance = 0+0+0 = **0/300**, including 0/70 in R42’s retained slice. Before confirmation
59+92=151 cannot commit. This credits no importer, placement, permissions, non-RGB mode or case functionality.
No claim that all cases run. A user declining both integer routes leaves those 151 without a write.

## Equal demand across editors

Compare equal canonical inputs, clocks, grid, placement and bindings at the graph output. For equality
after storage require identical finish and reload semantics too, otherwise refuse that equality request.
Presentation and deliberately different named finishes have no common display guarantee.

| Vote | Native evidence | Shared rule |
|---|---|---|
| S1 Extent | EC rebases its effect buffer at plugins-effectcraft/crates/render/src/pipeline.rs:803. FC scales a decoded layer at plugins-filmcraft/crates/render/src/lib.rs:652. PC position can follow content at plugins-photocraft/crates/doc/src/comps.rs:76. | Save and print signed full-resolution half-open [x,x+w)×[y,y+h), local origin and canvas transform. EC uses the declared layer source frame before padding or comp frame for adjustments, FC the full clip frame before Motion, PC the document canvas in canvas coordinates for a raster layer. Fill absent pixels clear, crop Halo there. Never derive from tile or ink. Transplant requires the saved rectangle and phase, with explicit padding and mapping or rejection. For equal placements, same picture or a refusal |
| S2 Preview input | FC may request reduced decode at plugins-filmcraft/crates/render/src/lib.rs:615. | Start from full canonical P at this cut. Partition the rectangle into the requested equal rational cells anchored at its top left. Sum P times f(exact overlap area / cell area) in source row order per cell, then operate at that scale. Half on even sizes averages each 2×2 block. Charge one reduction per input plus full upstream work, badge actual scales. No editor proxy. At the same demand, same picture or a refusal |
| S3 Colour keys | EC flattens colours at plugins-effectcraft/crates/effects/src/plugin.rs:614 and tests interpolation at plugins-effectcraft/crates/keyframe/src/tests.rs:493. | Save straight linear Image RGB and separate alpha. Between strictly ordered keys use componentwise (1−t)A+tB with t=f(exact elapsed/span), hold end values outside and use exact knots, associate only for P consumers. Stills require constants. Legacy interpolation needs previewed migration. For the same keys, same picture or a refusal |
| S4 Alpha as data | EC rounds coverage at plugins-effectcraft/crates/raster/src/lib.rs:46 and PC uses 65535 at plugins-photocraft/crates/raster/src/lib.rs:497. | Bind numerical alpha to a named Coverage Data tap before finish with explicit stage and parent digest. Never reconstruct that tap from rounded alpha. A stored-alpha request binds the actual reload and quantizer as a distinct input. Reject substitution even inside a guest reading Image.a when a pre-finish input was promised. For equal taps, same picture or a refusal |
| S5 Mask mix | PC clamps then mixes document channels at plugins-photocraft/crates/plugins/src/apply.rs:210. | For every recipe use validated Mask k and linear associated (1−k)source+k·effect on RGBA once before divide, clip or transfer, with B3 shortcuts. Opaque red to P blue .2 at k=.5 yields (.5,0,.1,.6). Disable legacy remix or decline. For equal masks, same picture or a refusal |
| S6 Depth | FC colour input can decode and map gamut at plugins-filmcraft/crates/color/src/transform.rs:8. | Acquire a raw named plane before colour decode. Pin code normalization, units, camera basis, direction, invalid mask and exact mapping to positive camera Z metres. Code 128/255 enters as .50196 before mapping, never linear grey .21586. Reject footage-only colour paths or missing metadata. For equal depth, same picture or a refusal |
| S7 Picker | EC Working Gamma switches specific unmanaged curves at plugins-effectcraft/crates/project/src/settings.rs:235. This proves no universal picker transfer. | Tag the plugin swatch picker explicitly sRGB D65, decode once at commit. Eyedropper reads the bound pre-display signal and unassociates at positive alpha only. Reject untagged native answers. Gamma changes never reinterpret saved keys. For equal picks, same picture or a refusal |
| S8 Half float | FC has a half-float accumulator at plugins-filmcraft/crates/gpu/src/lib.rs:54. | Require binary32 through graph input, intermediates, validation and return even in preview. Half may present a labelled display copy only. Reject half as a parent since .7999 and .8 collapse to .7998046875. At equal scale, same picture or a refusal |

## Operation definitions

**O1 · cube.** Per straight channel choose u=sat(c) for Clamp or u=c for Extend. Compute r=u·(N−1),
i=min(N−2,max(0,floor(r))), t=r−i. Use indices i,i+1 and fraction t, so r=N−1 gives i=N−2,t=1.
Require 2≤N≤16777216 with checked table size. Lerp R then G then B. Never clamp the table result.

**O2 · ramp.** Interpolate raw vector components as in S3, then normalize per sample. With m=max(|x|,|y|),
reject m=0. Set q=(x/m,y/m), v=q/sqrt(qx²+qy²). No tolerance or last-good direction. Evaluate
sat(.5+(((X−ox)·vx+(Y−oy)·vy)−b)/w) at the absolute full-pixel centre, w>0.

**O3 · blur.** Horizontal then vertical on P RGBA. Each axis z=f(s·σ), s=raster/full rounded by f.
Zero σ copies. Reject positive σ rounding to zero or a zero denominator. For r=ceil(f(3·z)) evaluate
wᵢ=exp(−f(i²)/((2·z)·z)) at integers −r through r, squaring the index exactly before conversion.
Fold D=Σwᵢ including clear taps, then fold Σ((wᵢ/D)·sampleᵢ) in ascending order per component.
Round each normalized coefficient before multiplication. Store the horizontal result before vertical.
PC Gaussian at σ=4 still selects the sampled transparent path, above 4 it selects repeated-edge boxes.
See plugins-photocraft/crates/algo/src/separable.rs:26, plugins-photocraft/crates/algo/src/blur.rs:72,
plugins-photocraft/crates/algo/src/blur.rs:189 and plugins-photocraft/crates/algo/src/blur.rs:314.
Correct PORT1 trace B too. Shared blur agrees on clear edges through 4, deliberately differs above,
and promises no kernel parity even below because PC can correct small-radius variance.

**O4 · edge.** At raster index (i,j) use Y of P RGB with clear exterior. Compute
dx=(Y(i+1,j)−Y(i−1,j))·sx and dy=(Y(i,j+1)−Y(i,j−1))·sy. Return sat(sqrt(dx²+dy²)/h), h>0
in contrast across two full pixels. No factor of half. Same linear slope gives the same interior
contrast at half scale before rounding. Reduction can still erase detail.

**O5 · grid.** All 26 operations use stored full pixel units on both axes. No PAR stretching of distances,
directions, radii, homographies, lattice or stencils. Save exact positive width/height PAR for EC layer
or comp and FC source, PC raster uses stored square grid independent of view correction. Physical circles
may appear elliptical. Reject mismatched grids without an explicit map. Use x=origin+(index+.5)/s per
axis and inverse sampling (x−origin)·s−.5. FC recursively halves before affine sampling when min scale
≤.5 and both dimensions ≥4 at plugins-filmcraft/crates/render/src/image.rs:118. Shared warp deliberately
uses direct bilinear x then y, no implicit prefilter. Preview reduction is a separate input operation.

**O6 · expression trees.** Freeze D41 lines 78–122 with these overrides. Parentheses first, powers next,
then unary signs on powered terms, then multiply/divide left to right including adjacency, then add/subtract
left to right. Round literals once, each primitive and elementary result nearest-even binary32 with gradual
underflow, no contraction, reassociation or reciprocal replacement. Square by multiplication, cube by
left product, general power correctly rounded. Use exact integer indices, checked bounds, D41 wrapping hash
and exact rational clock ratios rounded once. For vectors expand componentwise. Matrix rows and dots fold
products from +0 in written coordinate order, adding bias last. Norm is sqrt(dot(v,v)). Sum taps from +0
in increasing j then i, divide averages once at end except O3. Lerp computes ((1−t)·A)+(t·B).
For curve use the right segment at interior knots, t=(x−x0)/(x1−x0), end segments extrapolate.
For radial inverse round the unique real radius once then use o+(x−o)·(radius/distance), centre fixed.
Reject nonfinite intermediates or invalid domains. Clamp proven coverage roundoff only at logical outputs,
blacken computed zero-alpha P there, normalize zeros to +0 there, preserve bypass bytes separately.
Reject malformed external results before canonicalization. Require exact descriptor and tree digests.

## Revision policy

**V1–V3.** Keep every shipped semantic revision executable for the lifetime of the host product across
major upgrades, except explicit defect withdrawal. A new package build pins the latest compatible active
revision in its declared registry snapshot. Each new placement binds the package’s exact graph, including
old packages. Hash O6, coefficients, support, border, grid, preview sampling, profiles, finish and transitive
dependencies. A preview change revises every affected digest. A faster qualified implementation may retain
a digest only with identical words. Record implementation and cost separately. No silent rebinding on open.

| Event | Required behaviour |
|---|---|
| Routine upgrade or new placement of old package | Resolve the exact active pin and recheck rights and resource limits. Never choose newest installed semantics. |
| Missing revision | Preserve opaque bytes and editable placement, name the missing digest, disable fresh output and dependent delivery. Permit labelled historical display only when authorized. |
| Defect withdrawal | Revoke affected digests and descendants for new use, cache reuse and in-flight handoff. Preserve the document, show the defect and blocked output, suppress unsafe previews. No automatic replacement. |
| Replacement available | Offer a separate preview with changes and an explicit undoable migration. Rebuild descendants. Undo restores the old pin and any block. |

## First plugin

**G1.** Proposed D28r2 scaffold. The author edits the attribute, field and two body lines.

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

Count 13 nonblank, 4 authored, 1 control, 3 operations, 1+2+1=4 kernel passes, 1 validation, 0 guest copies.
AU1 stage count 3 setup + 8 edit + 2 tests + 1 enable + 2 package + 1 installed = **17**.
Edit covers parameters, units including white, profile, graph, Result, purity, development pin and Halo.
The author never writes a converter, finish permission, validity loop, mask wrapper, preview sampler or
revision selector. The template fixes cropping. Threshold units still need teaching. Counting signal meaning
and output validity separately as R42 does yields 19, or 20 if placement eligibility counts too.
No measured learning claim. Glow is closed data at runtime, no guest or network access.

**G2.** Proposed inspect examples for full demand, no mask, example rectangle [0,640)×[0,480).
Short recipe labels stand for exact digest links. Half is an alternate demand with one extra reduction.
Totals assume resident CPU, fused checks at store, no staging. Show split costs if actual routes differ.

```text
EC layer before placement  Bpc8 unmanaged  linearize off  confirm sRGB D65 + EC255 clip
[0,640)×[0,480) PAR 1 stored px  Halo cropped  clear outside  same output
Image linear 709 P f32 white 1  straight Y≥.8  bright 1  Halo gain 1 light 1
blur XY 2  full denominator  sigma 24 [0,200] reach 72  half box input sigma 12 reach 36
encoded P divide/decode/associate in  linear P mix then EC255 out  preserve unchanged
CPU 1 in + 4 kernels + 1 check + 1 out = 7  half 8  guest copies 0  no extra grants
```

```text
FC clip before Motion  SDR 709 wide_gamut off  direct Exact  white 1
[0,640)×[0,480) PAR 1 stored px  Halo cropped  clear outside  same output
Image linear 709 P f32  straight Y≥.8  bright 1  Halo gain 1 light 1
blur XY 2  full denominator  sigma 24 [0,200] reach 72  half box input sigma 12 reach 36
linear P mix  preserve unchanged  HDR white 203 cd/m² or SDR wide uses 2020 A/B rounded
CPU 0 format + 4 kernels + 1 check = 5  half 6  wide full 7  guest copies 0  no extra grants
```

```text
PC raster canvas RGB U8 S  untagged  confirm sRGB D65 + PC255 clip  constant sigma
[0,640)×[0,480) PAR 1 stored px  Halo cropped  clear outside  same output
Image linear 709 P f32 white 1  straight Y≥.8  bright 1  Halo gain 1 light 1
blur XY 2  full denominator  sigma 24 [0,200] reach 72  half box input sigma 12 reach 36
decode/associate in  linear P mix then divide/encode/PC255 out  preserve unchanged
CPU 1 in + 4 kernels + 1 check + 1 out = 7  half 8  guest copies 0  no extra grants
```

## Vote sheet

Each line is one vote on the corresponding rule above. Mark A for the proposal or B for the alternative.

| ID | A · proposal | B · alternative |
|---|---|---|
| C1 | Count validation in 5/7 | Report 4/6 as totals |
| C2 | Bare Image | Expose explicit profile aliases |
| C3 | Clear Glow with full denominator | Repeat border |
| C4 | Host offers integer finish with artist acceptance | Require author opt-in |
| C5 | Registered rounded float return | Require exact canonical reload |
| C6 | HDR 203, SDR relative one | Leave HDR anchor open |
| C7 | Mask subset [0,1] | Accept unrestricted Data |
| B1 | Resolve Exact or named Lossy on fixed Image | Add document-relative Working now |
| B2 | Confirm interpretation and finish together | Require document conversion first |
| B3 | Preserve original words and hidden S on bypass, seal native parent | Reject hidden paint and re-encode identities |
| B4 | Pinned endpoint curves and native integer rounding once, no dither | Common quantizer across editors |
| B5 | Fixed A/B on P and rounded S division | Platform colour transforms and tolerance |
| B6 | Count after acceptance, disclose pending writes | Count pending choices as refusals |
| S1 | Bind full source or canvas rectangle | Use current buffer or ink bounds |
| S2 | Shared area reduction before graph | Accept native proxies |
| S3 | Linear straight keys and independent alpha | Native key interpolation |
| S4 | Pin coverage stage and forbid substitution | Derive numerical alpha from any finish |
| S5 | Linear P outer mix before finish | Native post-clamp mix |
| S6 | Raw depth with explicit mapping | Colour-managed footage as depth |
| S7 | Tagged swatch or bound sample | Infer from Working Gamma |
| S8 | Binary32 through preview computation | Allow half with badge |
| O1 | Clamp coordinate or extend last cell | Clamp output |
| O2 | Normalize sampled ramp vector, reject zero | Require saved unit vectors |
| O3 | Normalize weights first, clear at all radii | Divide final sum or switch to native boxes |
| O4 | Centred difference scaled per axis | Unscaled forward difference |
| O5 | Stored pixel metric and direct warp | Display metric and native prefilter |
| O6 | Frozen binary32 trees | Backend-selected evaluation order |
| V1 | Retain through host product lifetime | Retire on major change |
| V2 | Latest compatible at build, exact package pin at placement | Latest compatible at placement |
| V3 | Withdraw defective digest and block until explicit migration | Keep defective revisions executable |
| G1 | Typed white and explicit Halo in scaffold | Bare scalar and implicit coverage |
| G2 | Print actual binding, extent, checks and preview cost | Generic graph summary |

## Falsifiers and limits

Reject the affected route on any failed observation. These are proposed fixtures, not executed tests.

| Count | Probe and failure |
|---|---|
| 1 | Identity over PC S (3.7734267711639,.6489745378), hidden U8 red, signed zero and wide red. Any native word changes, even under a soft mask. |
| 2 | Change P to .03 at .07 alpha and run the three B5 vector probes above. Any equality veto or one-word departure from the recipe. |
| 3 | Accept, cancel and reopen both default integer offers. Half alpha misses the stated codes, RGB 2 fails to clip, or cancel writes. |
| 4 | Mask red to blue as S5, then request pre-finish .5 coverage after a U16 store. Straight mix, duplicate mix or substituted coverage succeeds. |
| 5 | Place a corner impulse on a tight layer at negative origin with PAR 2. Ink bounds move the crop, tile seams appear or σ stretches. |
| 6 | Half preview of alternating black and white, then uniform .7999 against .8. Either triggers bright or accepts a half-float parent. |
| 7 | Change Working Gamma with saved black/white keys and sRGB swatch 128. Linear midpoint moves from .5 or swatch changes. |
| 8 | Depth code 128 with and without raw access. Decoded grey accepted or missing basis ignored. |
| 9 | Identity cube at 1 and 2, opposite ramp keys at midpoint. Upper neighbour overrun, Extend clips or zero direction succeeds. |
| 10 | Corner impulse at σ=4 and just above, full and half linear slopes, half-size warp. Native boxes, wrong summation, doubled gradient or implicit prefilter. |
| 11 | NaN on last tile or stale native parent with identical canonical words. Partial publish, substitution or stale reuse. |
| 12 | Place old package after upgrade, withdraw during render, migrate and undo. Silent rebind, late delivery or revived invalid receipt. |

Unverified: standard conformity, coefficient accuracy beyond these arithmetic examples, exact ICC coverage,
all adapter hooks including EC bypass and PC mask suppression, raw depth availability, stable layer geometry,
author learning cost, performance, memory limits, exhaustive error distributions and lifetime maintenance cost.
No builds, editor runs, guest execution or web checks. Both leads still need to agree before either draft changes.
