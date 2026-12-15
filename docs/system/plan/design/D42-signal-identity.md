# D42 · Signal identity on ports

> **Integrator note (Fable, 15 December 2026).** Task D42 (Astra co-lead seat), returned by 08:16 UTC. Signal identity
> stated once per pixel port: a default of linear Rec.709, premultiplied float; exact write-back by default. Reviewed
> in [R42](R42-signal-identity-review.md): section 5 is blocked. By the reviewer's count the default refuses 151 of
> 300 cases on default documents, and four of six attempts still differ silently. Seven conflicts with
> [D41](D41-host-operations.md) need one shared amendment. A proposal. **Delivered, not accepted.** Findings are
> tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D42 · B2 and B5 · plugins-effectcraft 212e73e0a0af · plugins-filmcraft 9a5b06ca4b9f ·
plugins-photocraft f488dbacd4bb · plugins-craft-libs 51a9d4eea55d · plugins-home ed2af48 (D04, D14, cases.tsv)
plus the named working drafts. Astra lead draft, a proposal, not reviewed; source reading and arithmetic only.

**Give Image one meaning.** A half-keyed green must still have half coverage when the next effect reads it.
Offer a separate, visible integer finish for artists who want it. Never pick one just because the document
is eight-bit. Keep arbitrary file channels outside the first release. No implementation or parity claim.

## 1. Native CPU boundaries

R = read in the pinned source. I = inference limited to that path. The letters in each cell refer to
the source groups immediately below. No common guest interface is assumed. PAR means pixel width / height.

| Editor and stage | Samples and depth | Space and transfer | Alpha and range | Grid and PAR | Return |
|---|---|---|---|---|---|
| EC R E1 layer effect | R E1 top-down RGBA f32 even at 8/16/32 bpc | R E2 default 8, unmanaged, linearize and blend-linear off. Managed uses working curve or linear | R E1/E3 associated. Integer steps bound RGB by rounded alpha. Float can exceed one | R E1/E4 scaled padded layer, comp PAR defaults to 1, absent from legacy Wasm arguments. I buffer scale alone cannot identify PAR | R E3 same buffer form, CPU requantizes after effect at 255 or 32768, no such step at 32 |
| FC R F1 standard clip effect before Motion | R F1 row-major RGBA f32, independent of source precision | R F2 linear sequence RGB, default 709 or 2020 for PQ/HLG sequences. HDR unit 203 cd/m² | R F2 associated, highlights above one. I no universal RGB clamp at this seam, individual operators can clamp | R F1 decoded layer and pixel scale, source PAR used by Motion. I must bind it separately | R F1 mutates working layer, mask wrapper. R F2 monitor mapping and export transfer downstream |
| PC R P1 legacy filter band | R P1 normalized interleaved f32 in document model, U8/U16/F32 backing | R P1/P2 mode plus optional document ICC. I stored codes, no universal transfer or profile in band header | R P1 optional straight alpha last. Integer channels and alpha clamped, finite float colour can exceed one | R P1/P3 canvas coordinates, overlap, view PAR choices absent from band header. I no proof of physical square pixels | R P1/P4 same channels, trim overlap, replace nonfinite by original, clamp then selection mix then storage |

- E1 plugins-effectcraft/crates/effects/src/plugin.rs:15, plugins-effectcraft/crates/plugin/src/wasm.rs:184,
  plugins-effectcraft/crates/plugin/src/wasm.rs:244.
- E2 plugins-effectcraft/crates/project/src/settings.rs:206, plugins-effectcraft/crates/project/src/settings.rs:257,
  plugins-effectcraft/crates/render/src/color.rs:47, plugins-effectcraft/crates/color/src/space.rs:197.
- E3 plugins-effectcraft/crates/render/src/pipeline.rs:963, plugins-effectcraft/crates/render/src/color.rs:3,
  plugins-effectcraft/crates/raster/src/lib.rs:38, plugins-effectcraft/crates/raster/src/lib.rs:73.
- E4 plugins-effectcraft/crates/project/src/comp.rs:83, plugins-effectcraft/crates/project/src/comp.rs:185,
  plugins-effectcraft/crates/render/src/pipeline.rs:802.
- F1 plugins-filmcraft/crates/render/src/image.rs:1, plugins-filmcraft/crates/render/src/lib.rs:613,
  plugins-filmcraft/crates/render/src/lib.rs:652, plugins-filmcraft/crates/render/src/lib.rs:673.
- F2 plugins-filmcraft/crates/color/src/lib.rs:5, plugins-filmcraft/crates/color/src/spaces.rs:157,
  plugins-filmcraft/crates/color/src/spaces.rs:323, plugins-filmcraft/crates/color/src/transform.rs:3.
- P1 plugins-photocraft/crates/plugins/src/lib.rs:16, plugins-photocraft/crates/plugins/src/apply.rs:12,
  plugins-photocraft/crates/plugins/src/apply.rs:167, plugins-photocraft/crates/plugins/src/apply.rs:207.
- P2 plugins-photocraft/crates/doc/src/lib.rs:1055, plugins-photocraft/crates/doc/src/lib.rs:1090.
- P3 plugins-photocraft/crates/ui-egui/src/menu_catalog.rs:678.
- P4 plugins-photocraft/crates/raster/src/lib.rs:492.

**Unmanaged EC.** No project conversion brings ordinary tagged media into one space. Preserve RGB can
also bypass managed input conversion. Working Gamma 2.2 selects the sRGB curve for specific jobs, 2.4
selects a power curve. Float footage and Interpret As Linear Light have encoding paths, with a possible
footage profile override. Linear blending acts after effects. An auxiliary curve hint therefore cannot
certify the provenance of a mixed buffer. Read plugins-effectcraft/crates/render/src/color.rs:14,
plugins-effectcraft/crates/render/src/color.rs:61, plugins-effectcraft/crates/render/src/color.rs:89,
plugins-effectcraft/crates/render/src/pipeline.rs:900. Require an explicit interpretation even at 32 bpc.

## 2. One required signal per role

Keep D35-common-foundation.md §1 Shape. Put one immutable registered ID and revision in Signal.
No free combinations of flags. Define the proposed scene-rgba revision before freeze. If the loose
definition has shipped, allocate a new incompatible major. Never upgrade an old tag by spelling.

- **Image** means linear relative RGB, R (.640,.330), G (.300,.600), B (.150,.060), D65 (.3127,.3290),
  diffuse white (1,1,1), HDR anchor 203 cd/m² per unit, SDR white at one. Relative comparisons only.
  This is a numerical convention. Standard colourimetry and suitability across viewing conditions **to verify**.
  Scene reflectance, log, display code and absolute luminance require explicit mappings to these units.
- Top-left, interleaved RGBA binary32 little-endian per logical pixel. Alpha is linear opacity/coverage
  in [0,1]. RGB is multiplied by alpha in linear light. Allow finite negatives and values above alpha
  and one. At zero alpha require black. Reject nonfinite values, invalid alpha and nonblack zero-alpha
  input or output. A source with hidden straight colour needs a preserving path or explicit discard edit.
  Neither emission at zero nor hidden paint can ride this default. Positive zero for every zero.
- **Data** means one finite binary32 scalar, no transfer, no alpha, no colour management. The named port
  fixes quantity, units, domain and invalid-value rule. No implicit channel extraction. Additional named
  profiles must define equally exact semantics. A byte stride, tile pitch or device layout is a checked
  lease property. It cannot change the logical sequence of words.
- Host records each native endpoint by content-addressed descriptor. Include channel roles/order, sample
  representation and code range, primaries/white/curve or exact ICC bytes and transform settings, reference
  scale and light interpretation, alpha presence, association domain and zero rule. Include native bounds,
  quantizer and any palette or plane table. A profile name alone cannot establish these facts.
- Keep the grid on the existing raster demand. Bind full and valid bounds, signed origin, axes, pixel
  centres (i+1/2,j+1/2), PAR, actual per-axis scale and sample phase as exact rationals, plus requested
  region. Preserve native floating transforms by exact bits where required. Default equal grids, no fit.
  Require explicit mapping, filter, border, support and stage for other relations. Refuse unknown required
  geometry. A PC stored-pixel operation can ignore view correction by contract, never infer physical PAR.
  Bind temporal sample identities, order and end policy separately. D04-contract.md §1, PORT1-portability.md
  “Six traces”. Equal signals alone establish neither equal reads nor equal computations.

**Arithmetic contract.** Round each primitive to nearest binary32, ties even, gradual underflow, no
contraction or reassociation. Reject nonfinite intermediates. Normalize signed zero at boundaries.
Pin coefficient words, evaluation order, table bytes and interpolation for nonlinear conversions.
No platform pow or ambient ICC defaults as a reference. Compare exact normalized words. A different
backend must meet the same contract or withhold the route. HOPS1 owns operator math and reach.

## 3. Binding and author experience

`Image` needs no annotation. `Image<LinearRgb>` aliases it. `Image<Data>` is the one-word switch for
a scalar map. A named parameter or port supplies the quantity. `Image<Straight>` may request the same
linear RGB straight, retaining hidden RGB, only for entries explicitly defined on it. No automatic
substitution in Glow. A specialized 2020 operation can request `Image<Wide>` with fixed linear 2020
D65 and the same anchor, association and range. These are separate declared meanings, never host guesses.
Ship only registered profiles with qualified routes. A caller cannot request “whatever is fastest”.

1. Resolve the first complete legal tuple in declared order across reads, output, kernel and document.
   Include stages, grids, parameter units, access, budgets and final consumer. Prefer identity within
   equivalent routes, then fixed converter ID order. Never greedily accept an input the output cannot match.
2. **Silent** only for proven representation changes preserving every semantic value, including alpha,
   hidden data and parameter meaning over the declared domain. Examples include stride repacking and
   exact widening. Still itemize them in inspect. Identity does not authorize a different sampling stage.
3. **Visible** means show both directions, costs and consequences before applying, require deliberate
   selection and save that choice. Keep a placement badge, no prompt per frame. A qualified decode can
   deliver the exact specified input even when its inverse cannot encode an arbitrary effect output.
   Any change of interpretation, precision, clipping or discarded data needs its own declared result.
4. **Refuse** unknown, unqualified, ambiguous or unrepresentable required paths. A warning cannot satisfy
   an exact requirement. Validate the actual snapshot again at use. Keep all writes private until checked.

For a colour change, unassociate in the declared source domain when associated and alpha is positive,
decode straight components, transform primaries and reference scale, then associate as required.
Reverse with a separately specified encoder in destination order. Never transfer alpha. Skip identity
steps including divide/multiply on identical associated inputs. No automatic tone mapping or gamut clamp.
An associated linear matrix may operate directly on associated RGB only if its specified rounding matches.
Zero alpha follows the profile rule. No epsilon cutoff. Missing alpha means opaque only on a declared
opaque source. An alpha-less destination needs an opaque-output guarantee.

Proposed `inspect --cost` output for D38-simple-base.md §4 after expansion, with document context.
Without context print conditional requirements. Real output includes exact profile and converter revisions,
grid, sample support, kernel ID, output policy and first failing fact per rejected route.

```text
Glow  Current BeforePlacement -> Image -> Image  linear 709 D65  white 1  associated f32
highlights  straight relative Y >= 0.8  zero alpha contributes zero  clamp spatial edges
EC  unmanaged 8 bpc  BLOCKED  assign interpretation and choose integer finish or change project
FC  linear 709 float  direct  0 format passes  0 guest copies  4 kernel passes + 1 check
PC  linear 709 straight float  conditional  associate in / unassociate out  2 format passes
    exact return check required  hidden colour at zero unsupported  0 guest copies
```

See R38-simple-base-review.md §6, AU1-author-walk.md “Threshold colour space” and
R28-ladder-review.md “Threshold meaning changes with the document”.

## 4. Cost and the alternative

Count format traversals / full-plane guest boundary copies. Inputs are resident CPU planes including
halo, one private output. One fused conversion during a transfer counts once in each column of the pair.
Reference guest reads n planes and writes one, hence n+1 copies. No staging copies. Count repeat halo
bytes per tile. Glow follows D39-astra-r3-position.md “One project, three steps” as a host graph.
Its four kernel passes and one validation scan are additional in every column, with two scratch planes
and private output. Format passes for Glow here are standalone, reserving converted planes while live.
No GPU, decode, composition, cache, selection or timing inference. D14-gpu-memory.md §B applies separately.

A = canonical float associated input/output (PORT1 EC and FC). S = same linear RGB but straight float.
W = linear 2020 associated float at the same anchor. S and W are conditional arithmetic comparisons,
including hypothetical slots. For D count an additional RGBA map extracting opaque linear red directly
during transfer. For W the map is still raw red, never transformed. For G there is no input.
“Native” is the lower bound if authors write a version for each exact endpoint. It excludes arithmetic
moved inside a kernel. “Negotiated same” keeps the seven entries unchanged with the default semantics.

| Entry and inputs | Fixed A | Fixed S | Fixed W | Native A / S / W | Negotiated same A / S / W |
|---|---|---|---|---|---|
| B Gaussian 1 | 0/2 | 2/2 | 2/2 | 0/2 each | 0/2 · 2/2 · 2/2 |
| K chroma key 1 | 0/2 | 2/2 | 2/2 | 0/2 each | 0/2 · 2/2 · 2/2 |
| C curves 1 | 0/2 | 2/2 | 2/2 | 0/2 each | 0/2 · 2/2 · 2/2 |
| D displacement 2 | 1/3 | 3/3 | 3/3 | 0/3 each | 1/3 · 3/3 · 3/3 |
| M median 3 | 0/4 | 4/4 | 4/4 | 0/4 each | 0/4 · 4/4 · 4/4 |
| G gradient 0 | 0/1 | 1/1 | 1/1 | 0/1 each | 0/1 · 1/1 · 1/1 |
| Glow 1 | 0/0 | 2/0 | 2/0 | 0/0 each | 0/0 · 2/0 · 2/0 |

For D a ready scalar map subtracts one pass from fixed and negotiated counts. PORT1 counted the full
map as direct on A. Native here lets the operation read that full map. S/W G can elide the conversion
only with a proof for its opaque neutral output. Fuse the return check by simulating exact destination
store and reload per pixel during conversion. Charge inverse math too. If a real plane reread is needed,
add one traversal and retain the reference output. Stateful or unknown downstream encoding cannot use
the simulation. Validation scans that cannot fuse are additional. Refusal at match costs 0/0.

The attractive native column changes the question. Straight blur weights transparent colour differently.
K, C and Glow depend on axes or luminance. D needs associated taps. Component median need not commute
with a matrix. Even a neutral G needs a specified white. A native variant may fold conversions into
these operations with exact proof, also possible under the fixed contract. Negotiation without that
proof buys no portable savings. Choose one meaning, allow optimization behind it.

**PORT1 repeat on paper.** Under its stated endpoints and slot assumptions, ten eligible candidates
(including D with explicit raw map extraction), four slot refusals (FC D, PC M, EC G, PC G) and four
new precision refusals (PC B/K/C/D). Thus 10 + 4 + 4 = 18, none silently accepted with known loss.
This is a prediction conditional on complete source identity and qualified routes. PC integer D needs
a separately declared normalized data map even for an integer edition. FC G must bypass its native byte
generator, see plugins-filmcraft/crates/media/src/generators.rs:95 and PORT1-portability.md “G”.
For tagged encoded PC U8 with an explicit integer finish, B/K/C cost 2/2, D 3/3, Glow 2/0.
An explicitly interpreted encoded EC Glow also costs 2/0 plus the graph. Default unmanaged EC refuses.

## 5. Output is a separate promise

**Exact by default.** For every permitted input, the adapter owes the specified canonical decode.
For every permitted result y, require decode(store(y)) = y word for word at the next stack read,
before outer blend or display. Check all channels and geometry. Proving store(decode(x)) = x for source
codes proves neither obligation for intervening effects. Preserve unrelated document data independently.
Admit a universally proven route or an explicitly conditional float route with a private per-result check
and visible failure policy. Never gamble on integer representability for a general float entry.
On failure discard the whole result, identify the placement and stop dependent final output.

For example, let f round to binary32. With associated red f(.03) and alpha f(.07), straight red
f(red/alpha) = 0.4285714030265808. Multiplying back yields 0.029999997466802597 instead of
0.029999999329447746. A PC straight float destination alone proves too little. Offer a separate
straight entry or a visibly rounded result, or keep a qualified associated float stage through the
next read. No such stage is assumed today.

**Optional declared finish.** The author must allow it, the editor offers only registered recipes,
the artist chooses once per placement. Record the result as that recipe, never exact float. No
implicit document conversion. Include transfer, alpha, quantization point, clipping and dither in
the recipe. Initial integer recipes use no dither. A later dither needs its own revision, seed,
absolute coordinates, frame policy and tile-independent order. These choices cannot vary by preview.

- PC RGB U8/U16. Convert to straight document encoding. For parity with the legacy band, clamp each
  component to [0,1] before any selection mix in stored channels, then apply the surface quantizer
  floor(f(f(clamp(v,0,1) × N) + .5)), N = 255 or 65535. Require f(code/N) on reload.
  Verify against the actual reader. P1/P4.
  Only offer the full-coverage case until mask order and rounding are independently fixed. For K,
  .5 × 255 = 127.5, stored 128, reread 128/255 ≈ .50196078. B at .15924113 becomes 41/255.
  C at 2 clips to 1. D at half coverage has K's loss. Black at zero applies before storage.
- EC. Require managed provenance or an artist-assigned interpretation of this exact stage, shown
  as an assumption, including primaries, curve and units. Never infer it from Working Gamma.
  Encode back to the assigned space before native association in that domain. At 8/16 use E3:
  N = 255/32768 respectively, inv = f(1/N), round alpha with the PC formula, a = f(code × inv),
  cap each associated component at a before rounding its code, reload with f(code × inv).
  Require the actual stack to perform that quantization once. At 32 test the actual float return.
- FC HDR. Keep the linear 2020 workspace and 203 anchor at the native seam. A visible pinned matrix
  pair to/from Image must preserve signed wide values and pass the return check. Otherwise offer a
  declared rounded float conversion or a Wide entry, else refuse. Never apply a PQ/HLG decode to
  this layer, absorb the grade's HDR White, tone-map, or pass through RGBA8 to get back to the stack.
- Indexed. Refuse picture writes. Do not select nearest colour or invent indices from expanded RGB.
  PC edits expanded RGB
  and can retain separate indices (P2,
  plugins-photocraft/crates/color/src/lib.rs:94). Changing document mode is a separate edit. See §7.

These recipes aim at the cited CPU storage steps on the stated domains. They do not establish
built-in effect equality. Native thresholds, blur kernels, masks and grades differ. Compare native
storage on the same pre-store words separately from operation goldens. No device parity inferred.

## 6. Colour parameters

The following are consumers read at the pins, with inferences marked. No universal picker-to-effect
conversion is established across all controls.

- EC exposes RGBA 0–1 from evaluated properties without a space field at this call (E1,
  plugins-effectcraft/crates/render/src/pipeline.rs:790, plugins-effectcraft/crates/effects/src/plugin.rs:614).
  Treat the picker transfer as unproven here. Native Glow divides percent by 100 and thresholds alpha
  or straight buffer luminance with a ramp. Apply Color LUT takes straight buffer RGB.
  plugins-effectcraft/crates/effects/src/misc.rs:242, plugins-effectcraft/crates/effects/src/misc.rs:268,
  plugins-effectcraft/crates/effects/src/utility.rs:466.
- FC key takes the colour parameter directly to BT.709 YCbCr against sRGB-encoded straight samples
  (inferred encoded picker expectation). Luma Key compares sRGB-encoded linear luma to a percentage.
  Grade input LUT uses the grading signal, SDR sRGB or HDR transfer normalized to HDR White, with
  unit-range handling. plugins-filmcraft/crates/render/src/effects.rs:64,
  plugins-filmcraft/crates/render/src/effects.rs:359, plugins-filmcraft/crates/render/src/effects.rs:569,
  plugins-filmcraft/crates/render/src/effects.rs:685, plugins-filmcraft/crates/color/src/grade.rs:3.
- PC picker answers use Srgba, with separate CMYK ink/profile state. Color to Alpha distances use stored
  channels. Composite Threshold uses depth-specific 30/59/11 weighting. Color Lookup samples composite
  RGB with optional dither. Display RGB is the compositor's documented baseline, no common ICC promise
  in legacy JSON. plugins-photocraft/crates/ui-egui/src/lib.rs:522,
  plugins-photocraft/crates/algo/src/color_to_alpha.rs:15, plugins-photocraft/crates/compose/src/lib.rs:12,
  plugins-photocraft/crates/compose/src/adjust/channels.rs:45, plugins-photocraft/crates/compose/src/adjust.rs:327.

**Proposed.** A colour literal or picker answer stores straight linear Image RGB plus independent alpha,
including keyframes. Convert from an identified picker space at commit. Interpolate in declared space.
The display transform only presents it. A threshold names a quantity. For Glow propose to HOPS1
Y = (.2126 R + .7152 G) + .0722 B on straight linear Image RGB, coefficients rounded to f32 first,
operations in written order. Include Y >= f(.8), zero contribution at zero alpha. This is a proposed
metric, colour-science interpretation **to verify**. Preserve source alpha per D39 “One project, three steps”.
Print the agreed HOPS1 revision and predicate, withhold Glow until they agree. A LUT binds immutable
table bytes, axis order, size, input/output profiles, domain, interpolation, extrapolation or clipping,
precision and alpha policy. Default straight Image RGB in/out, alpha preserved. Reject ambiguous imports.

## 7. Named channels and deep data

First release offers a bounded list of uniquely named flat ports, one sample per grid point. Bind
by exact stable ID, never array position, localized label or a suffix such as .R. A depth port can be
Data with positive metres along camera Z, a named camera basis and separate validity mask. Normalized
defocus maps use a different quantity with explicit near/far polarity. Reject absent units, mismatched
grid, missing validity or ambiguous peer stage. Never gamma-correct depth. Extra host planes may remain
outside a placement only with proven unchanged identity, geometry and preservation. Refuse otherwise.

**Exclude arbitrary channel-set file round trips, indexed editing, multisample and deep surfaces.**
No silent flatten, resolve, channel drop or float cast of IDs. In cases.tsv at ed2af48 (300 unique IDs),
withhold PC077 Exr-IO and PC078 ProEXR for layered file exchange. Neither task explicitly requires deep
samples. No separate deep-only row identified. AE015, AE031 and PR057 can describe flat depth through
named ports, pending stage and operation support. AE029 Deep Glow 2 is a glow task.

Reopening this decision requires a single atomic set with part/view/channel byte names, order, exact
sample types and roles, per-channel sampling and windows, metadata and opaque untouched payloads.
Indexed needs ordered palette bytes, transparency, profile and actual index plane including duplicate
colours. Deep needs bounded per-pixel counts, checked offsets, shared sample correspondence, front/back
Z units, ordering and ties, association and explicit resolve policy. Fixed multisampling needs positions,
weights and coverage. Preserve or refuse every component. No claim that a raster effect grants file I/O.
See R35-foundation-review.md §“Shapes exercised”, “Deep image with named channel sets”.

## 8. Save meaning once

Persist the package digest, entry and operation revisions, parameter words/curves and immutable assets,
registered directed profiles, assigned interpretation, conversion recipe revisions and result policy,
grid and stage relations, typed peer edges and sampling rules. Bind profile bytes and LUTs by digest
with available immutable contents. Include reference scale, arithmetic, association and zero policy.
Store only through native lanes, registered profiles, explicit edges and the existing placement stub.
If two choices would serialize identically or a required fact cannot survive, withhold durable binding.
No hidden choice map. D39-astra-r3-position.md “Saved placement verdict” keeps D19 write gates closed.

Reconstruct and verify the same meaning on load and before use. Missing bytes, changed defaults,
different converter math or unsupported route leave the placement inert with a named repair. Never
auto-rebind. A changed meaning requires an explicit undoable edit. Keep grants separate. The request
receipt adds actual source content, decode, ordered samples, grid, quality, evaluated parameters and
transitive dependencies. Recompute after edits. Verify cache and linked rendition bytes against that
receipt per D34-cross-editor-footage.md §6. A fresh byte preview still fails a float requirement.
Different monitors may display differently. Identical upstream words and qualified math must give
identical pre-display words. A display setting enters the key only for an explicitly display-bound result.

## 9. Proposed conformance fixtures

Compare input words, private result, native storage and next read separately. Failures must publish
neither successful output nor a reusable success cache. All are paper tests.

| # | Inputs and required observation | Cheapest wrong adapter rejected |
|---|---|---|
| 1 | EC default plus tagged ordinary media and float footage. Toggle blend-linear. Both refuse absent interpretation | Treat Working Gamma as proof |
| 2 | Glow straight neutral 1 at alpha .25 passes, opaque red 1 fails, clear contributes zero. Compare encoded .8 and linear .8 using pinned decode | Threshold associated max RGB |
| 3 | PC straight hidden red at zero refuses. Associated f(.03), f(.07) from §5 fails exact return. Reject NaN and alpha 1.01 | Accept every F32 surface |
| 4 | PORT1 B/K/C/D on PC U8 reject exact. Explicit finish gives §5 codes. Compare EC16 vs PC16 opaque white codes 32768 vs 65535 | Round everything as U16 |
| 5 | FC HDR neutral 2 survives Wide. Distinguish 709 and 2020 saturated red at equal codes. Change grading white only | Reuse display LUT or clamp |
| 6 | D raw red .5 gives .25 pixel offset. Shift map origin one pixel or change PAR, reject. Missing peer stage refuses | Auto-fit or decode map as RGB |
| 7 | M requires ordered equal-grid triple. Change middle decode only. G width 1 yields .5 on float, refuse byte-only route | Cache by time or accept byte generator |
| 8 | Indexed duplicate reds at indices 3 and 7, extra ID plane, two deep samples in one pixel. Reject unsupported writes. Swap named Z and validity order without changing meaning | Expand palette, take first sample or bind by order |
| 9 | Input prefers Image then Wide, output Wide only, equality required. Choose Wide pair. Replace same-name ICC or LUT bytes on reopen, refuse. Change monitor only, preserve result | Greedy match or filename cache |
| 10 | Same linked composite filename, changed bytes. Reject stale receipt. Valid preview receipt still cannot feed exact float. Repeat through export | Trust a fresh thumbnail |

## 10. Exact amendments

D04-contract.md revision 3, insert under “Raster tiles, pull evaluation” after Capture in the D39 replacement.

> Bind each directed raster signal, grid relation, sample rule and result policy together before use.
> Charge conversion and return checks. Validate the declared result at the next consumer boundary,
> including native storage. An unproved interpretation, lost plane or failed return check bars publication.

D35-common-foundation.md §§1, 3 and 4.1, replace the loose scene description, conversion rule and RGB offer.

> Image denotes the registered linear 709 D65 associated binary32 profile in D42 §2. Data is a named
> scalar quantity. Choose a complete legal tuple across ports and operations. Require separate proofs
> for delivery to the operation and delivery of its result. Source round trip alone grants nothing.
> RGB documents are conditional on both proofs. Quantized results require an explicitly chosen recipe.
> Reopen only the exact saved meaning. Refuse ambiguous durable bindings.

D06-effectcraft-r2.md §4, layer offer.

> Report working space, effective curve, provenance, depth, association and actual layer grid.
> Unmanaged input requires explicit interpretation. Blend-linear supplies no effect-space guarantee.
> Include post-effect quantization in the result contract on every route or refuse.

D07-filmcraft.md §§1 and 4, clip and generator offers.

> Bind linear sequence primaries and reference units before Motion. Keep grading and output encoding
> separate. Require a qualified return to the sequence and a float generator route for exact Image.
> A track composite cannot stand in for an isolated processed peer.

D08-photocraft-r2.md §§3 and 11, smart and destructive offers.

> Bind document model, profile contents, depth, straight alpha and coverage order. Verify the actual
> return even on float surfaces. Offer integer finish only by explicit choice. Refuse indexed writes,
> hidden-colour loss and unpreserved extra channels. Apply the same tests to cached smart results.

**Independent review.** Try a managed EC layer with Preserve RGB, an FC log source mixed with PQ,
a PC selection crossing tile boundaries, and a subnormal alpha on a flushing device. Look for two
distinct wire meanings saved alike. Try to pass all fixtures while changing a LUT axis, the order
of quantization and masking, the map's stage or the display on a second machine. Recount fused work
with overlap and private output retained. Challenge the proposed Y predicate against HOPS1 before freeze.
