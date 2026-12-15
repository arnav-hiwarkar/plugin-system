# R42 · Review of signal identity on ports

> **Integrator note (Fable, 15 December 2026).** Task R42, returned by 08:27 UTC. Independent review of
> [D42](D42-signal-identity.md). Section 5 blocked; three required changes; seven conflicts with
> [D41](D41-host-operations.md). **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md);
> dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R42 · plugins-effectcraft 212e73e0a0af · plugins-filmcraft 9a5b06ca4b9f ·
plugins-photocraft f488dbacd4bb · plugins-craft-libs 51a9d4eea55d · plugins-home design/three-editor/medium-ed2af48
(cases.tsv, D04-contract.md). Pins confirmed by command before reading. Opus Medium independent review; source
reading and arithmetic only. Nothing was built or run except scratch arithmetic in IEEE binary32 (each primitive
rounded through a 4-byte pack; sRGB curve through libm pow, **to verify against a pinned decode**).

**Headline.** D42's single meaning for Image is right, and its refusals are honest. But §5 "exact write-back
by default" refuses or fails almost everything outside FC Rec.709 and linear EC 32 bpc. That covers 151 of the 300
cases at default settings. On float straight and wide surfaces the per-result check fails on ordinary soft-edged
or saturated content. It also accepts an identity effect that changes stored PhotoCraft words. D42 and D41
conflict in seven places.

## 1. What the editors supply

| Claim in D42 §1 | Verdict | Source |
|---|---|---|
| EC: premultiplied RGBA f32 at every depth; default 8 bpc unmanaged; CPU requantises after each effect at 255/32768, none at 32 | **Confirmed, two omissions** | plugins-effectcraft/crates/effects/src/plugin.rs:15, crates/project/src/settings.rs:122, :257, :259, crates/render/src/pipeline.rs:966, crates/raster/src/lib.rs:38 |
| FC: premultiplied linear f32; 709, or 2020 for PQ/HLG; 1.0 = 203 cd/m² in HDR | **Partly refuted** | plugins-filmcraft/crates/render/src/image.rs:1, crates/color/src/transform.rs:3, :45, crates/color/src/spaces.rs:405, :419 |
| PC: normalised f32 band in document model, straight alpha last, integer and alpha clamped, nonfinite → original, clamp → selection mix → store | **Confirmed, one nuance** | plugins-photocraft/crates/plugins/src/apply.rs:12, :207, :211, :215, crates/raster/src/lib.rs:492, :497, crates/color/src/lib.rs:161 |

EC details. Alpha is associated in the *encoded* working values, not in linear light (crates/render/src/color.rs:3).
Requantisation is `round_half_up(clamp(p,0,a)·N)`, with colour capped at the rounded alpha. N is 255 at 8 bpc and
32768 at 16 bpc (settings.rs:124-125, raster/src/lib.rs:44-55). **Omission 1:** `quantize_levels` maps NaN to 0
(raster/src/lib.rs:41). The Wasm return `read_pixels` has no finiteness check (crates/plugin/src/wasm.rs:299). So
today a NaN silently becomes black at 8/16 bpc and survives at 32. **Omission 2:** a GPU run of effects returns
at pipeline.rs:948 before the CPU quantise at :966. D42 excludes the GPU, but its "requantise once" premise is
CPU-only.

FC details. The working primaries are 2020 whenever `working.is_hdr() || wide_gamut` (spaces.rs:419). The
`wide_gamut` flag at :405 makes a **Rec.709 SDR sequence composite in 2020**. D42's table and §5 recipe cover only
HDR sequences. An SDR wide-gamut sequence falls on the matrix route of round trip 7 below without being named.
No RGB clamp at the effect seam was found. I did not search every operator.

PC details. The band header carries mode, depth and an alpha flag only (apply.rs:12-16). The document carries
an optional ICC (crates/doc/src/lib.rs:1057). D42 says there is "no universal transfer". The compositor does have
a fixed convention: F32 documents are linear and integer RGB uses the sRGB curve
(plugins-photocraft/crates/compose/src/adjust.rs:59-66). It is not in the band header. Integer decode is
`code/255` or `code/65535` (color/src/lib.rs:161, :166). Encode is `(clamp(v)·N+0.5) as uN`, i.e. round half up
(raster/src/lib.rs:492, :497). F32 copies words. New documents default to 8-bit
(crates/ui-egui/src/dialogs/new_doc_ui.rs:284).

## 2. Ten round trips, identity effect

Input: native storage. Next: decode to Image (linear 709 D65, associated f32). Then an identity effect. Then
store. Then reload. The draft's rule (§5) is decode(store(y)) = y word for word at the next read. Separately, the
draft refuses at admission any route it cannot prove for a general float entry ("never gamble on integer
representability").

| # | Surface and value | Arithmetic | Exact by D42's rule? | What D42 does |
|---|---|---|---|---|
| 1a | PC U8 sRGB straight, α = 1/255 | a = 0.003921568859; code 200 → y = 0.002265021438 → divide, encode → code 200 → same y. Exhaustive: 0 mismatches in 256×255 (code, α>0) pairs | Yes, every code | **Refuses at admission** (integer surface, §4 "precision refusals"), unless the author allowed a finish and the artist picks it |
| 1b | PC U8, α = 0 | RGB 0: y = 0, exact. RGB ≠ 0: nonblack zero-alpha input | Exact only when RGB = 0 | Refuses: integer surface. With hidden colour it also refuses the input (§2). Nothing changes |
| 2 | PC U16 | 0/65 536 opaque codes and 0/200 000 random (code, α) pairs mismatch | Yes | **Refuses at admission**, as in 1a |
| 3 | PC F32 straight, 4.0 | α = 1: 4.0 → 4.0. α = f(.07): y = 0.2800000012 → stored 4.0. α = f(1/3): y = 1.3333333731, exact | Yes for 4.0 | Admits on the conditional route, but see the note under this table |
| 4 | EC 8 bpc unmanaged | No interpretation | n/a | **Refuses** (§1 "require explicit interpretation"). With sRGB assigned plus finish: 0/32 895 valid (c ≤ a) pairs mismatch |
| 5 | EC 16 bpc | Same as 4 with N = 32768: 0/200 000 mismatch | Yes after assignment | Refuses by default. Needs interpretation and finish |
| 6 | EC 32 bpc managed, linear 2020 working | Derived f32 matrices from §2 primaries: random identity pixels fail next-read in **79 537/100 000**. 2020 red 1 → (1.66049, −0.12455, −0.01815). Neutral 2.0 is exact | **No**, except neutrals | Matrix pair fails the return check → "discard the whole result, stop dependent output" (§5). In practice a refusal, but **at run time, per frame, depending on content** |
| 7 | FC HDR, 203 anchor | Units match (transform.rs:45). Primaries 2020: same 79.5 % failure | No | Same as 6. A Wide entry is the only working route |
| 8 | FC SDR Rec.709 | Direct, 0 passes | Yes | Admits. If `wide_gamut` is on, this becomes case 7 |
| 9 | Negative, −0.25 linear | F32 PC, EC32, FC: kept, exact. PC U8 and EC 8/16: clamped to 0 | Float yes. Integer no | Float admits. Integer refuses, or the finish recipe records the clip |
| 10 | NaN | Image rejects nonfinite input | n/a | **Refuses the whole placement at use.** Native PC replaces with the original (apply.rs:207). Native EC 8/16 writes 0 |

**Note on 3: the rule passes while stored words change.** Take a random straight source s with fractional α. The
next read is exact in 200 000/200 000 trials. But the stored straight word changes in **22 845/200 000 (11.4 %)**.
Example: s = 3.7734267711639, α = 0.6489745378 gives y = 2.4488577843 and stores 3.7734265327. D42 accepts it:
the check is on canonical words, not native words. So an identity plugin rewrites one in nine
fractional-coverage pixels of a PC float document, silently. A later straight-domain consumer, such as PSD export
or a native PC filter, sees new values.

**Arbitrary results on PC F32 fail the check.** With random associated results y ≤ a, `f(f(y/a)·a) ≠ y` in
**15 890/200 000 (7.95 %)** of trials. D42's own .03/.07 example reproduces (0.029999997466802597). A UHD layer
with only 1000 fractional-alpha pixels then fails with probability 1 − 0.92^1000, which is effectively 1. The
"conditional float route" is therefore a refusal for any soft-edged PC float layer, found only after the work.

**Endpoint.** Code 255 decodes to 0.99999988 through f32 `pow`, not 1.0. "SDR white at one" (§2) needs a
pinned decode that hits 1.0 exactly at the top code. Otherwise an effect testing Y ≥ 1 diverges from an FC
table decode.

## 3. Refusal count for exact-by-default

Rule, stated before counting. Load cases.tsv at ed2af48: 300 unique IDs. AE → EC, PR → FC, PC → PC. A case writes
pixels if its kind is `plugin` or `suite`. Each runs on the editor's default new project or document: EC Bpc8
unmanaged (settings.rs:257-259), PC 8-bit RGB with straight alpha (new_doc_ui.rs:284, apply.rs:14). Panel,
script and integration rows are excluded.

| Group | Rows | Default surface | Outcome under D42 |
|---|---:|---|---|
| AE plugin + suite | 51 + 8 = 59 | EC 8 bpc unmanaged, integer | Refused. Needs an artist interpretation *and* an author-allowed finish |
| PC plugin + suite | 91 + 1 = 92 | PC U8 straight, integer | Refused unless the author allowed a finish. Partial selection refused even then (§5 "full coverage only") |
| PR plugin + suite | 46 + 17 = 63 | FC 709 float associated | Admitted directly |
| **Refused at defaults** | **151/300** | | 151 of the 214 pixel-writing rows (71 %) |

On D41's own basic slice of 70 retained pixel rows (F, G, L, T), 18 are AE, 28 PC and 24 PR. **46 of 70** refuse
at defaults. That includes **all 28 PhotoCraft rows**.

So yes: for most PhotoCraft users the default is a refusal. Here is what they see, per D42 §3 and §8. Inspect
and the placement badge read "BLOCKED". If the author did not allow a finish, the only named repair is a
document-mode change to 32-bit. That is a separate, explicit, undoable edit. On the 32-bit document the plugin
admits. Then any feathered edge fails the per-result check (7.95 % per fractional pixel). The result is
discarded and dependent output is blocked. A soft selection refuses even with a finish. The user meets two
different refusals, the second after waiting for the render.

## 4. Conversion cost and UHD memory

The counting follows D42 §4: format passes / guest copies. Guest copies are n + 1. A conversion fused into a
copy counts once. Glow is a host graph with 4 kernel sweeps, 1 validation scan and no guest. The return check is
fused where the draft allows. Add 1 traversal where it cannot fuse (stateful or unknown downstream).

| Effect | Compatible A | Straight S | Wide W |
|---|---|---|---|
| Single input | 0 / 2 | 2 / 2 (3 / 2 unfused check) | 2 / 2 (3 / 2) |
| Two-input blend | 0 / 3 | 3 / 3 (4 / 3) | 3 / 3 (4 / 3) |
| Glow | 0 fmt + 4 + 1 = **5 sweeps**, 0 copies | 2 + 5 = **7**, 0 copies | 2 + 5 = **7**, 0 copies |

These match D42's table for B and for Glow (2/0). D42's blend is not listed. D's 1/3 on A comes from its map
extraction, not from blending. The Glow totals **disagree with D41**, which gives "Direct 0, total 4" and
"Convert 2, total 6" (§8, conflict C1).

UHD = 3840×2160 = 8 294 400 px. One Image plane at 16 B/px is 132 710 400 B (132.7 MB). One U8 RGBA plane is
33.2 MB, one U16 plane 66.4 MB, one M or Data plane 33.2 MB. Peak live bytes, step by step:

- Single input, A (FC). Resident input 132.7. Guest copy-in +132.7 = 265.4. Guest output +132.7 = 398.1.
  Copy to the private host output +132.7 = **530.8 MB** peak. If the guest writes in place, as the EC ABI does
  (wasm.rs:180-192), the peak is 398.1.
- Single input, S (PC F32) with fused conversions: the same **530.8 MB**. Unfused, plus a converted input plane:
  663.6. If the check needs a real reread with the reference retained: **796.3 MB**.
- Single input, PC U8 with finish: native 33.2 + guest 132.7 + 132.7 + native output 33.2 = **331.8 MB**.
- Blend, A: 2 resident (265.4) + 2 guest inputs (265.4) + guest output + private output (265.4) = **796.3 MB**.
  S/W unfused: plus 2 converted planes = **1 061.8 MB**.
- Glow, A: source + 2 scratch + private output = 4 planes = **530.8 MB**. S/W: plus the converted input, kept
  while live, = 663.6. At the return conversion, plus the native output = **796.3 MB**. PC U8 with finish:
  33.2 + 132.7 + 265.4 + 132.7 + 33.2 = **597.2 MB**.

These are within wasm32 limits. EC ABI 2 at UHD needs 3 × 132.7 = 398.1 MB < 2^31 (wasm.rs:216). Neither
draft states these figures. D42 §4 should print them, because S/W adds 25–50 % to peak memory.

## 5. Six attempts at a different picture without a refusal

| Attempt | Result under D42 | Evidence |
|---|---|---|
| Transparent pixels carrying colour | **Refused**, not silent. Nonblack zero-alpha input or output is rejected. Data-dependent: a PC layer whose erased area kept RGB refuses, while a cleanly erased one runs | D42 §2. 1b above |
| Effect reading alpha as data | **Differs silently under finish recipes.** "Half coverage" is stored as EC16 16384/32768 = 0.5 but PC16 32768/65535 = 0.5000076 (or 32767 → 0.4999924). A guest testing α ≥ 0.5 splits differently. D42 records the recipe but never shows this divergence | settings.rs:125, raster/src/lib.rs:497 |
| Mask port | **Differs silently on the PC float route.** PC mixes the selection after the guest, in straight stored values (apply.rs:215). EC/FC masks combine associated values. Original opaque red, guest output blue at α .2, k = .5: PC straight gives (.5,0,.5,.6), associated (.3,0,.3,.6). An associated mix gives (.5,0,.1,.6). D42 binds mix order only for the integer finish (§5), not for float routes | apply.rs:207-215 |
| Depth port, other near/far convention | **Refused** when units or polarity are missing (§7). **Silent across editors** when a depth image arrives as footage: FC decodes it by its tag (managed provenance, no interpretation demanded), so grey 128 becomes linear 0.21586. On PC or EC the artist assigns "data", giving 0.50196. Each editor follows D42; the pictures differ | D42 §1 "Unmanaged EC", §7 |
| Colour parameter picked in UI space | **Silent on EC unmanaged.** "Convert from an identified picker space" does not name EC's picker space, which depends on Working Gamma. 0x80 decodes to 0.21586 (sRGB, 2.2), 0.19125 (pure 2.4) or 0.21952 (2.2 power). Re-interpolating existing keyframes in linear also moves every midpoint of a saved project | settings.rs:235-250, D42 §6 |
| Preview at reduced bit depth | **Silent.** D42 excludes the GPU and requires a badge only for scale (D41). On a half-float preview, f16(.7999) = f16(.8) = 0.7998047, so a pixel at .7999 passes Glow in preview and fails in the f32 final. No reduced-precision badge is required | D42 §4 "No GPU", D41 Glow |

Silent: 4 of 6 (alpha-as-data under finish, mask on PC float, depth via footage decode, EC picker), plus preview
as a fifth if previews count. Refused: transparent colour, and depth without units.

## 6. Simplicity

D42 §3 implies zero new concepts ("Image needs no annotation"). Here is my count of author-facing concepts for
the first plugin (Glow) that D42 adds, under the AU1 rubric D41 uses (17 there).

1. Image values are linear, associated, white 1 (HDR 203). The author needs this to write a correct threshold.
2. Output validity: finite, α in [0,1], black at α = 0. Otherwise the whole result is discarded.
3. Finish permission. Without it the plugin is unusable on 151 default-surface cases (§3).

Artist-facing, not counted: interpretation, recipe choice, BLOCKED badges. The total is **+3, so 20**, not 17.
Item 3 is pure cost to the author. Items 1-2 are inherent to any honest contract.

Can "profile" be one enum the author never writes for the default case? **Yes.** Use a sealed default type
parameter `Image<P: Profile = Scene>` with `Profile ∈ {Scene, Data, Straight, Wide}`. The default case is
`Image`. This needs one name. D42 uses `Image` with the alias `Image<LinearRgb>`; D41 writes
`Image<Linear709>` (conflict C2).

## 7. What the deferral actually blocks

Searched cases.tsv names and tasks for EXR, deep, channel, multilayer, Cryptomatte, ID, pass, view, palette,
indexed and GIF.

- **Blocked outright: only PC077 and PC078.** D42's claim holds.
- **Partly blocked, through input acquisition.** AE031 and PR057 (Lenscare depth pass) are typically fed a Z
  channel inside a multichannel EXR. Reading that channel is an "arbitrary channel-set file round trip". The
  effect itself fits a flat named Data port only if depth arrives as its own file or layer. Not verified in
  either editor's importer.
- **Touched, not blocked.** PR049 (stereo views) works as two flat ports, not a view set. AE096 (looping GIF)
  quantises to a palette at export, which is file I/O, already outside raster effects (§7 last line). AE029
  "Deep Glow" and PC109 "deep-sky" are not deep samples. PR058 "multichannel" means RGB shine.
- **The bigger silent block is the mode refusal.** D41 refuses PC non-RGB (CMYK, Lab, Multichannel, Duotone) for
  all PC cases. Neither draft counts this.

## 8. Verdicts, required changes, D41 agreement

| Section | Verdict | Exact change |
|---|---|---|
| §1 Native boundaries | Revise | Add the FC `wide_gamut` SDR → 2020 case (spaces.rs:419), EC NaN→0 at 8/16 (raster lib.rs:41), the EC GPU run skipping the CPU quantise (pipeline.rs:948/966), and PC's compositor transfer convention (compose adjust.rs:59-66) |
| §2 One signal | Accept with change | Require the pinned decode to map the top code to exactly 1.0. Add "positive zero" to the D41 store rule (D41 says +0, consistent) |
| §3 Binding | Revise | Use one sealed default-parameter enum. Fix the Glow inspect line "clamp spatial edges" to D41 blur's clear edge (C3) |
| §4 Cost | Revise | Count the validation scan in totals (Glow 5/7/7). Add peak memory per route (§4 above) |
| §5 Output | **Block** | Missing: a default route that real content passes. The per-result check fails 7.95 % of fractional PC float pixels and 79.5 % of wide pixels. Identity rewrites 11.4 % of stored straight words |
| §6 Colour params | Revise | Bind EC picker space from Working Gamma/working space explicitly. Make keyframe re-interpolation a named migration |
| §7 Channels | Accept | Note AE031/PR057 input acquisition. Count the PC non-RGB refusal |
| §8 Save meaning | Accept | None |
| §9 Fixtures | Revise | Add: a soft-edged PC F32 layer, identity preserving native words, the selection-mix domain, an f16 preview threshold, FC SDR `wide_gamut` |
| §10 Amendments | Revise | Re-issue after C1-C7 are settled |

**Three required changes.**

1. **§5: replace "exact next-read word" with two checkable obligations.** (a) Pass-through: every output pixel
   whose canonical words equal its input words keeps its native stored words. Compare against the input, at no
   extra traversal. (b) Changed pixels on S and W surfaces store through a *registered float return recipe*
   (divide or matrix, nearest-even, named revision). The host offers it by default and shows it in inspect.
   Exact equality stays mandatory on A surfaces. This removes the run-time content-dependent failure and the
   silent 11.4 % rewrite.
2. **Finish eligibility moves from author to host.** Every Image entry may store through registered integer
   recipes. The artist chooses visibly once per placement, as D42 already specifies. The author may opt out.
   The same recipe must bind the selection or mask mix domain on every route, float included, to close the
   PC mask divergence. This turns the 151/300 default refusals into one visible choice and drops concept 3.
3. **Reconcile with D41 before freeze**, on the list below, in one shared amendment.

**D42 vs D41 conflicts.**

- C1 **Glow totals.** D41: direct total 4, convert total 6. D42: "4 kernel passes + 1 check", validation additional
  everywhere, so 5 and 7.
- C2 **Type name.** D41 Glow source uses `Image<Linear709>`. D42 uses bare `Image` with the alias `Image<LinearRgb>`.
- C3 **Glow edges.** D42 §3 inspect says "clamp spatial edges". D41 blur uses a zero edge with out-of-bounds taps
  in the denominator ("clear borders").
- C4 **Integer sinks.** D41 §Admission refuses an "integer sink" and puts any bounded edition outside its set.
  D42 §5 offers registered integer finishes, and its Glow inspect says "choose integer finish".
- C5 **PC float straight.** D41 admits only proven domains (opaque in and out) and refuses unproved fractional
  round trips statically. D42 admits a conditional route with a per-result check at run time.
- C6 **Reference scale.** D41 I says "unit diffuse white" without the 203 cd/m² anchor. D42 adds the anchor. D41 must
  adopt it or the HDR witnesses (PR031, AE030) are unanchored.
- C7 **Mask domain.** D41 M is a scalar in [0,1]. D42 Data is any finite named quantity with no domain. Register M
  as a Data profile with domain [0,1], or D41's `gate`/`mix` accept out-of-range Data.

Consistent: the zero-alpha black rule, the luminance coefficients and their left-fold order, nearest-even and
+0 on store, and EC default refusal.
