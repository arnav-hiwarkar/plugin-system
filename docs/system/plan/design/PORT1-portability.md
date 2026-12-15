# PORT1 · One plugin, three editors

> **Integrator note (Fable, 15 December 2026).** Task PORT1 (Astra 6.3 Medium, Archbox), returned 08:01 UTC. Six
> plugins traced unchanged through the three editors on paper: 10 cells the same, 4 refused, 4 differing silently, all
> four in an 8-bit PhotoCraft document where integer write-back loses the result. Checked on receipt: no private
> paths, line lengths, links. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch
> is in the [queue](QUEUE.md).

15 December 2026 · task PORT1 · plugins-effectcraft 212e73e0a0af · plugins-filmcraft 9a5b06ca4b9f ·
plugins-photocraft f488dbacd4bb · plugins-home design/three-editor/medium-ed2af48 · w4 drafts.
Astra Medium, not reviewed; source reading and arithmetic only.

**The unchanged package claim fails at the return trip.** Even if a host decodes every input correctly,
a key can produce exactly half coverage. A U8 surface cannot return that coverage to the next effect.
A successful match on “float, premultiplied, tagged” also lets different primaries reach the same function.
No common installer, adapter, execution or output equality has been demonstrated.

Dates, pins, format names, section and line locators, case names and versions are identifiers.
All cardinalities and native rates below are counts. All formulae, sample values, coordinates, ratios,
test vectors and pass/copy totals are arithmetic, including chosen inputs. There are no timing estimates.

## What is compared

One unchanged Wasm package per row. Compare the canonical RGBA words re-read at the next stack boundary,
before outer blend, display transform or codec. Include alpha. Compare the guest output separately to localize
loss. Same inputs means equal source colours and coverage, grid, ordered support, parameters, stage and quality.
A matching filename or timestamp proves none of these. A still can supply Current to a time-independent entry.
A generator's inputs are its parameters and demand. No editor name, clock or implicit seed enters static math.

Use the proposed slots in D06-effectcraft-r2.md §4, D07-filmcraft.md §§1,4 and D08-photocraft-r2.md §§3,11.
Apply D35-common-foundation.md §§1,3,4.1 literally, including its advertised RGB round trip. Use D38-simple-base.md
§4's linear interpretation and D13a-temporal.md “Sampling rules”. Assume readable packages, grants, sufficient
budget and a deterministic scalar guest. A listed slot is a paper assumption. No offer means refuse.
D04-contract.md §1 places resolution before admission and checks before handoff. Refusals below are proposed UI.

**Comparison inputs.** EC linearized sRGB Bpc32 and FC Rec709 linear working planes, equal reference white,
PC tagged sRGB U8 RGB with straight alpha. Original, full, square, coextensive, untransformed pictures,
matching origins, no selection, masks, opacity change or downstream grade. Both timelines at 25 frames/s,
constant forward speed, aligned, exact samples, simple prefix. Use black, white, green and transparent black
so even PC can supply the same endpoints. The arithmetic reference is linear Rec.709 primaries, D65, unit
diffuse white, premultiplied RGBA32F. The draft does not enforce that reference.

## Portability table under those inputs

Same means direct arithmetic agreement on this case only. Differs-silently means the draft permits a successful
binding with wrong pixels. It does not predict that every implementation will take the bad path.
Refusal is per placement. Inspecting or installing the package cannot establish a document-specific match.

| Entry | EffectCraft | FilmCraft | PhotoCraft |
|---|---|---|---|
| B Gaussian | same | same | differs-silently · B |
| K chroma key | same | same | differs-silently · K |
| C curves | same | same | differs-silently · C |
| D displacement | same | refused · Processed peer unavailable. Bake the map and use a source-map entry. | differs-silently · D |
| M temporal median | same | same | refused · Needs adjacent timeline frames. Apply in a timeline editor. |
| G gradient | refused · Needs an independent source. Import a rendered gradient. | same | refused · No generator placement here. Import a rendered gradient. |

Counts over 6 × 3 = 18 cells. Same 10, same-after-conversion 0, refused 4, differs-silently 4.
FC G assumes D07-filmcraft.md §1's proposed independent float output. Sending it through today's byte generator would
instead lose precision. EC G requires a source slot, so even a solid plus an effect fails the declared kind.
PC D grants the draft its strongest reading, a static peer at the exact requested stage. If the stage is absent,
refuse with “Map needs filtered layer content. Supply a flattened map to the source-map entry.”
FC withholds that stage in D07-filmcraft.md §4. Do not infer availability from a native track read.

**Cost and corrected outcomes.** Count extra format passes over planes and distinct full-plane copies.
Assume CPU tiles copied directly into and out of guest memory with conversion fused into each transfer.
No extra staging, GPU, cache or kernel work in these counts. A pass counts even when fused with a copy.
For n input planes the copy count is n + 1. Direct B/K/C use 0 passes and 2 copies, D 0 and 3,
M 0 and 4, G 0 and 1. PC B/K/C would spend 2 passes and 2 copies, D 3 and 3, yet still lose precision.
Under the rules below all four U8 cases refuse before copies. Show “Requires float results. Use a linear
float RGB document or choose the quantized edition.” No automatic conversion of the user's document.

On a **linear Rec.709 F32** PC surface with opaque inputs or transparent black, B/K/C/D
below can instead be same-after-conversion for these vectors. Multiply straight RGB by alpha on ingress,
divide on return where nonzero. Black at zero. Use white impulses, half-keyed green and an opaque map.
Check exact re-read on the actual output domain. Same pass/copy counts as PC above, no intermediate plane.
General fractional RGB × alpha needs proof or refusal. A separate validation scan would add a pass.
This count treats one tile set including its halos as one plane transfer. With disjoint tiles, count
each copied overlap again in bytes. For example a B tile w × h at reach r writes (w+2r)(h+2r) input pixels
and wh output pixels across the boundary. Here r is halo width, distinct from sigma.
See D14-gpu-memory.md §B for why a resident-device route needs a different accounting.

## Source key for every cell

Each row below inherits its editor's complete record here, with overrides in the row trace.
These are current native seams and legacy calls. None supplies the proposed contract today.

**E · layer before placement.** Row-major premultiplied RGBA f32, including over-range in float projects.
The environment knows the optional working space, linear flag and float status. Default is Bpc8,
no working space, linearization off. Blend-linear alone leaves effects encoded. Bpc16 uses 32768 levels
as the quantizer denominator. CPU requantizes after the effect where enabled.
plugins-effectcraft/crates/effects/src/plugin.rs:15, plugins-effectcraft/crates/project/src/settings.rs:120,
plugins-effectcraft/crates/project/src/settings.rs:203, plugins-effectcraft/crates/project/src/settings.rs:257,
plugins-effectcraft/crates/color/src/space.rs:197, plugins-effectcraft/crates/render/src/pipeline.rs:900,
plugins-effectcraft/crates/render/src/pipeline.rs:961.

Layer buffer width, height, offset and scale can differ from composition bounds. Masking precedes the stack.
Native sampling offers transparent or clamped borders. Legacy Wasm gets buffer dimensions, scale and layer
seconds, no universal halo, PAR or space argument. Comp PAR and rate live separately. Reduced resolution,
proxy substitution and resampling are distinct. Use actual buffer scale.
plugins-effectcraft/crates/effects/src/plugin.rs:724, plugins-effectcraft/crates/plugin/src/wasm.rs:184,
plugins-effectcraft/crates/raster/src/lib.rs:119, plugins-effectcraft/crates/raster/src/lib.rs:141,
plugins-effectcraft/crates/render/src/pipeline.rs:1475, plugins-effectcraft/crates/project/src/comp.rs:54,
plugins-effectcraft/crates/project/src/comp.rs:83, plugins-effectcraft/crates/render/src/pipeline.rs:1065,
plugins-effectcraft/crates/render/src/pipeline.rs:1105.
Native 254016000000 ticks/s. Stretch maps comp to layer time. Source remap is a separate step.
plugins-effectcraft/crates/time/src/lib.rs:17, plugins-effectcraft/crates/project/src/layer.rs:715,
plugins-effectcraft/crates/render/src/eval.rs:144, plugins-effectcraft/crates/render/src/pipeline.rs:898.

**F · clip before Motion and opacity.** No common guest call. CPU layer is row-major linear premultiplied
RGBA f32 in sequence primaries. Default Rec.709, also Rec.2100 PQ or HLG settings with BT.2020 primaries.
PQ/HLG output encoding is distinct from the linear layer. Some native grades move to display encoding.
plugins-filmcraft/crates/engine/src/settings/schema.rs:578, plugins-filmcraft/crates/color/src/lib.rs:5,
plugins-filmcraft/crates/color/src/spaces.rs:157, plugins-filmcraft/crates/color/src/spaces.rs:323,
plugins-filmcraft/crates/color/src/spaces.rs:356, plugins-filmcraft/crates/render/src/effects.rs:3,
plugins-filmcraft/crates/render/src/image.rs:1.

Full decoded layer for this stack. Sampling has transparent and clamped variants. Source PAR enters Motion
relative to sequence geometry. Decoded width / stored width sets pixel scale subject to a cap, distinct from
output scale, mask scale and proxy choice. A proxy can change the picture before the stack.
plugins-filmcraft/crates/render/src/image.rs:67, plugins-filmcraft/crates/render/src/image.rs:88,
plugins-filmcraft/crates/render/src/lib.rs:613, plugins-filmcraft/crates/render/src/lib.rs:652,
plugins-filmcraft/crates/engine/src/media_pool.rs:1190, plugins-filmcraft/crates/render/src/lib.rs:480.
Native 254016000000 ticks/s. Effect tick, clip-relative seconds and sequence rate coexist. Held media can
keep animating effects. Reverse subtracts a tick. Keyed speed is ignored by this source mapper.
plugins-filmcraft/crates/time/src/lib.rs:4, plugins-filmcraft/crates/project/src/track.rs:193,
plugins-filmcraft/crates/render/src/lib.rs:661. See R07-d07-review.md §§5a–5b.

**P · smart filter below the placement.** Placed document surface, straight alpha last, document mode and
U8/U16/F32 depth. Legacy bands expose interleaved f32 in stored channel encoding. RGB can have an ICC
profile or none. Linear profiles exist. Mode/depth alone establish neither primaries nor transfer.
Indexed editing expands to RGB with palette and sometimes separate indices.
plugins-photocraft/crates/doc/src/lib.rs:1056, plugins-photocraft/crates/doc/src/lib.rs:1090,
plugins-photocraft/crates/color/src/lib.rs:94, plugins-photocraft/crates/plugins/src/apply.rs:12,
plugins-photocraft/crates/plugins/src/apply.rs:167, plugins-photocraft/crates/engine-core/src/display_color.rs:493,
plugins-photocraft/crates/raster/src/lib.rs:492.

Legacy output is canvas or grown content inside canvas union content, intersected with selection bounds.
Overlap repeats extent edges. Coverage mixes after filtering. Smart filter mask mixes after the stack.
Full placed document pixels in the stack. Reduced live command preview divides pixel parameters by reduction.
View PAR choices exist, with no PAR or timeline clock in the band metadata. Treat this as a still.
Video layer edits use playhead indices and fps separately.
plugins-photocraft/crates/plugins/src/apply.rs:48, plugins-photocraft/crates/plugins/src/apply.rs:79,
plugins-photocraft/crates/plugins/src/apply.rs:207, plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:74,
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:610,
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:647,
plugins-photocraft/crates/ui-egui/src/menu_catalog.rs:678, plugins-photocraft/crates/doc/src/video.rs:78,
plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:73.

## Six traces

In each trace E/F/P include the source key above. The guest gets only declared planes on the requested
absolute rectangle, static parameters and the projected metadata it needs. For B/K/C/D use Current,
BeforePlacement for main, the placed surface below in P. Write the same rectangle. No implicit expansion.
For point operations there is zero reach, hence no outside read. “Common” denotes host work required by
the existing design. “Choice” belongs to the author. “Requirement” fails closed. “Silent” is a finding.

### B · Gaussian

- E native Gaussian can repeat edges or drop contributions outside a bounded buffer. F also offers repeat
  and approximates with boxes. P repeats at extent and changes small-radius weights.
  plugins-effectcraft/crates/raster/src/blur.rs:187, plugins-filmcraft/crates/render/src/effects.rs:838,
  plugins-photocraft/crates/algo/src/blur.rs:34, plugins-photocraft/crates/engine-core/src/filters.rs:188.
- Choice. Radius r is sigma in full raster pixels per axis. Use a pinned separable normalized Gaussian,
  horizontal then vertical, reach ceil(3r), zero outside the full picture, transparent black included in
  the fixed denominator. Common. Supply halo even across tiles. Never dispatch by native effect name.
- Arithmetic. For r = 1 and an isolated opaque white pixel on clear, weights exp(−i²/2), i = −3…3,
  sum ≈ 2.50594988. Centre alpha ≈ 1/sum² ≈ 0.15924113. E and F agree with identical guest rounding.
  Silent B. P's first unmatched fact after input conversion is integer writeback, 41/255 ≈ 0.16078431.
  Reusing P's legacy halo would diverge earlier at the boundary even on float surfaces.

### K · chroma key producing alpha

- E uses max channel distance with optional edge processing. F uses a BT.709 YCbCr key reference.
  P's Color to Alpha computes in stored channels. None defines a portable key.
  plugins-effectcraft/crates/effects/src/keying.rs:121, plugins-filmcraft/crates/render/src/effects.rs:569,
  plugins-photocraft/crates/algo/src/color_to_alpha.rs:12.
- Choice. Pointwise straight linear green excess g = max(0,G−max(R,B)) after safe unassociation.
  Multiply all premultiplied channels including alpha by 1−clamp(strength × g,0,1). Zero alpha emits black.
  Common. Supply associated float pixels, including correct conversion of the key colour if artist-selected.
- Opaque pure green at strength 1/2 yields (0,1/2,0,1/2) in E and F. Silent K. P first loses alpha on
  return, round(255/2) = 128, 128/255 ≠ 1/2. Unassociating colour cannot repair coverage.

### C · curves

- E parses natural curves, F has a LUT builder and P can route smart curves to an adjustment.
  plugins-effectcraft/crates/effects/src/color2.rs:194, plugins-filmcraft/crates/render/src/effects.rs:1267,
  plugins-photocraft/crates/engine-core/src/filters.rs:229.
- Choice. Pointwise straight linear RGB, knots (0,0), (1/2,1/4), (1,2), linear segments and end-slope
  extrapolation. Preserve alpha and reassociate. Common. Deliver floats without display mapping.
- Opaque white produces RGB = (2,2,2) in E and F. Silent C. P's first incompatible fact is the bounded
  integer output domain. Clamping gives white. A perfect inverse for every input code would still fail.

### D · displacement

- E can read layer content or source. Its native map can fall back to self, center, stretch, tile or wrap.
  F track reads render in sequence space. That is a different stage from isolated processed clip content.
  P's native map can stretch or tile, repeat source edges and skip a missing map.
  plugins-effectcraft/crates/render/src/fx_host.rs:70, plugins-effectcraft/crates/effects/src/distort2.rs:177,
  plugins-filmcraft/crates/render/src/vfx.rs:153, plugins-filmcraft/crates/render/src/lib.rs:480,
  plugins-photocraft/crates/algo/src/distort2.rs:146, plugins-photocraft/crates/engine-core/src/filters.rs:239.
- Choice. Required second picture is PeerContent after filters before outer blend, aligned Current or static,
  same absolute grid. Use opaque linear red as data, offset x by R/2 full pixel, unchanged y. Map reach zero,
  main reach one, bilinear premultiplied taps, clear outside. No auto-fit or colour correction of raw data.
- E receives both planes. Requirement. F fails first at peer stage. P can project a static filtered peer
  in the assumed offer. White map at white beside clear yields alpha 1/2. Silent D. P first loses it at
  writeback as in K. D35-common-foundation.md §3 also permits mismatched origins or transfers.
  An encoded mid-grey map would change displacement before sampling. Require a declared relationship.

### M · temporal median

- E legacy neighbours step on layer time then invert stretch. F re-evaluates at shifted sequence time,
  resizes, skips earlier temporal effects and reuses timecode. P has a displayed frame, no neighbour lease.
  plugins-effectcraft/crates/plugin/src/wasm.rs:342, plugins-effectcraft/crates/render/src/fx_host.rs:112,
  plugins-filmcraft/crates/render/src/vfx.rs:122, plugins-filmcraft/crates/render/src/lib.rs:726,
  plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:73.
- Choice. Pointwise component median of premultiplied RGBA at LocalFrame(−1,0,+1), BeforePlacement,
  same grid, RepeatBoundary at legal occurrence ends. Common. Resolve each full prefix at containing-clock
  phase, retaining exact returned samples. No substitution for decode failure. At 25 frames/s the offsets
  are ±254016000000/25 = ±10160640000 native ticks. E and F agree for the admitted aligned triple.
- Requirement. P fails first at timeline support. At 50% stretch, E's legacy step would move 20 ms
  instead of 40 ms on the comp. F's first incompatible fact on a temporal prefix is the skipped effect.
  Reject unsupported prefixes, ramps and unproved decoded identity per D13a-temporal.md “Native owners”
  and “Edges, prefixes and cache”. A held source does not imply a held parameter clock.

### G · gradient without a picture

- E native ramp keeps layer alpha. P render filters use object bounds and a surface. Neither gives this
  entry an independent output slot. F native source advertises square PAR, straight sRGB RGBA8, rate and
  duration. Frame time snaps to source index and scale rounds to steps of 1/64 before dimensions round.
  plugins-effectcraft/crates/effects/src/generate.rs:24, plugins-effectcraft/crates/effects/src/generate.rs:44,
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:230,
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:250,
  plugins-filmcraft/crates/media/src/generators.rs:95, plugins-filmcraft/crates/media/src/generators.rs:154,
  plugins-filmcraft/crates/frame/src/lib.rs:117.
- Choice. No read, no edge, no time variation. Opaque black to white in linear light. For absolute column
  x, left L and full width W, RGB = (x−L+1/2)/W. Request only the output tile plus full extent and grid.
  Requirement. E and P fail first at kind. F's proposed float source agrees with this reference.
  Silent risk outside the table. At W = 1 the result is 1/2. A byte sRGB intermediary cannot preserve
  arbitrary linear samples. Require float delivery or refuse with “Float generator output unavailable.”
  D07-filmcraft.md §1 and D08-photocraft-r2.md §11 leave these as independent host decisions.

## Where the fixed comparison stops

- Silent across B/K/C/D/M/G wherever offered. D35-common-foundation.md §1 tags the working space without fixing the
  target.
  EC's first change can be encoded project transfer or project quantization. FC's can be sequence primaries
  or reference luminance. P's can be document TRC or ICC interpretation. Linearizing alone cannot align
  gamuts. A component key or curves operation need not commute with a matrix. Even where blur commutes
  mathematically, rounding order can differ. No credit for treating assumed sRGB as known.
- Silent for spatial operations. E may start with a translated buffer, F with a proxy at rounded dimensions,
  P with a reduced document and parameters already divided. A generic scale cannot locate the first centre.
  A raster-pixel radius and a display-circle radius on PAR 2:1 require different x reach. Choice. Name units.
  Common. Map the actual grid once. Requirement. Withhold unavailable final originals and unknowable geometry.
- Common for declared clocks, stages, temporal edges and stale work under D04-contract.md §1 and D13a. Silent if saved
  meaning changes because a newly preferred offer wins or cached output omits the exact colour/grid binding.
  A proxy or linked flattened document also needs actual rendition identity, as in D34-cross-editor-footage.md
  §6. A changed input is a new evaluation, never evidence that identical inputs diverged.

## Minimum normative delta

Add these clauses to the raster family and binder. Keep native slot discovery, colour policy, clock mapping,
permissions and document commits in their present owners. Reuse D04 tickets and D13a support.

**Signal.** “Each input and output shall bind a versioned complete signal. The exact linear preset is
row-major RGBA binary32, Rec.709 primaries, D65, linear, diffuse white 1, finite signed RGB including HDR,
coverage in [0,1], premultiplied, transparent black at zero. Hidden colour requires a different preset.
Specify data versus colour, reference luminance for absolute transforms, channel order and profile identity.
Indexed ports shall distinguish indices from expansion and bind ordered palette bytes, transparency and
index identity including duplicates. Refuse missing required facts. Never infer a profile from depth.”

**Conversion and equality.** “Bind each direction separately to a named transform, rounding, range and
checked domain. Prove or check that writing and re-reading every accepted result preserves its canonical
words. Reject violations before publication. Quantization, clipping, tone mapping and hidden-colour loss
require separately chosen result semantics. Exact kernels shall fix operation order, coefficients, sampling,
rounding and zero handling across routes. No unqualified native substitution, contraction or precision change.”
For these entries use top-left, x right, y down, centres at integer + 1/2, nearest-even binary32 per operation,
positive zero, preserved subnormals and no contraction. B stores normalized coefficient words with the kernel
and accumulates taps in increasing offset order. At zero radius copy the input. D interpolates x before y.

**Grid and support.** “Bind full half-open extent, origin, orientation, centre convention, PAR, raster or
display units, actual per-axis scale and phase, quality and original or proxy identity per port. Bind output
extent even without inputs. State cross-port mapping, interpolation, reach, spatial outside value and legal
temporal edge separately. Apply scale once. A tile, selection or missing decode is never a picture boundary.
Use D13a exact occurrence, stage, clocks and ordered support. Refuse any unrepresentable relation.”

**Binding.** “Validate the package registry floor first. Jointly solve all required ports, operations, sink
and budget constraints in stable preference order. Only result-neutral options may disappear. Save the exact
variant and realization with the pin. Verify that realization on reopen or paste without reranking. Keep
resolved samples separate. Include binding and resolved dependencies in reuse checks. Recheck current authority.
Preserve unavailable records opaque on every save and copy. Refuse lossy transfers. Name the entry, failed
fact and feasible remedy before execution or at the first failed value check. Never deliver fallback pixels.”

**Author surface.** Confirm all 14 items in D38-simple-base.md §7. Keep profile, read clock, both edge
rules, peer stage, reach and typed units visible. Add output precision/loss, working white and transfer,
data interpretation, grid relation, zero-alpha policy, exactness and source extent. Named presets can carry
these facts. Keep permission reasons and Enable, state versus result, replay opt-in, terminal errors, pin,
per-editor inspection, cost opt-ins and atomic undo. The last group is workflow or inspection policy, with
no need for extra arguments on a pure pixel function. Reject §4's bare LinearRgb as sufficient for equality.

Confirm all three R35-foundation-review.md “Three changes required before freezing” requirements.
Keep opaque preservation as an independent release gate, including old writers and cross-host copying.
Reject none of those requirements. Reject a per-port greedy match and an input-only round trip as proofs.
No audio, text or foreign writer qualification follows from this raster exercise.

## Prospective conformance fixtures

Run every offered case at the actual preview and final handoffs, including cache hits and each advertised
backend. Compare the guest plane and re-read next-stage words with an independent scalar oracle at equal
demand. On refusal assert reason, actionable remedy and no new output. No fixture has run.

| ID | Input and required observation | Cheapest wrong adapter rejected |
|---|---|---|
| F1 | B white impulse above, then asymmetric border, Transparent vs Clamp, split across a tile and a selection. Compare halo and centre. | Reuses PC clamped bands or clips at the tile. |
| F2 | K half coverage and partially covered green, hidden red at zero. Check all channels, U8 refusal and declared hidden-colour policy. | Treats premultiplied RGB as straight or rounds alpha. |
| F3 | C white → 2, negative ramp, tagged primary patches in linear 709, encoded sRGB and linear 2020, then remove tag. Convert exactly or refuse. | Checks only the linear flag or clamps HDR. |
| F4 | D shifted origin, filtered white peer over raw black, unequal grid, opaque mid-grey data and missing peer. Check half-step and stage refusal. | Auto-stretches a track, colour-manages data or substitutes self. |
| F5 | M at 25 fps, 50% stretch, hold with animated prefix, reverse variable intervals, first frame and missing decode. Compare sample IDs and median. | Steps on layer time, picks nearest PTS or repeats a failed decode. |
| F6 | G odd width, shifted tiles and empty backing layer. Compare absolute ramp across partitions and re-read float midpoint. | Restarts per tile, borrows layer alpha or uses byte generator. |
| F7 | B and D on PAR 2:1, half preview with odd dimensions, translated crop and changed proxy. Check mapped centres and final original. | Divides radius twice or promotes a proxy hit. |
| F8 | Duplicate indexed colours with distinct indices and transparency, reorder palette. Require exact identity or refuse RGB-only entries. | Infers RGB from expanded storage. |
| F9 | Save, reorder offers, change profile, remove pin, revoke grant, copy through old writer and reopen across hosts. Compare opaque bytes, reuse and binding. | Reranks on open, trusts stale pixels or drops unknown state. |
| F10 | Jointly incompatible preferred ports with a feasible lower pair, then exceed budget or registry floor. Verify exact pair or scoped refusal. | Greedy matcher or reader skipping an unknown schema. |

F9 must test the real writer and copy routes, including PC stage reuse after duplicate and save
(R08b-d08r2-recheck.md §10). A foreign carrier lacking preservation must decline the transfer.
FOUNDATIONS.md “Proposed fourth-host exercise” asks for a declared tolerance. This exact variant uses
zero tolerance on canonical words. Any perceptual variant needs its own claim and acceptance test.
