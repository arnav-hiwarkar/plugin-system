# D05a · The 33 partial cases with no named missing operation

> **Integrator note (Fable, 15 December 2026).** Task CA2, Opus 5.5 High on Archbox, fetched 07:10 UTC. An audit of
> the 33 partly-covered cases that named no missing operation. The original grades stand. Each case now has a named
> limit or evidence gap in [the table](D05a-partial-audit.tsv). Public quality claims come from search excerpts, not
> full pages. Two findings opened new work: no qualified learned model is named for any model-backed case (task D29),
> and the image edit family cannot write things PhotoCraft already stores (task PX1). It also found that all 21
> PhotoCraft evidence cells in the joins cite an older commit than the pin.

15 December 2026 · task CA2 · design revision 66db6e5 (plugins-home, ref design/three-editor/quality-66db6e5) · app pins
plugins-effectcraft 212e73e0a0af, plugins-filmcraft 9a5b06ca4b9f, plugins-photocraft f488dbacd4bb (each HEAD verified,
clean tree) · independent audit; original grades unchanged.

Every grade below is a recommendation. The join tables keep their current status until the leads and a further
reviewer act. No row is upgraded because a host editor ships the feature natively.

## 1. The set, reproduced

Selection: in `docs/system/plan/joins/{effectcraft,filmcraft,photocraft}.tsv` at 66db6e5, rows whose `status` is
exactly `partial` and whose `operations` cell does not contain `missing:`.

| Table | Rows | partial | partial without `missing:` |
|---|---|---|---|
| effectcraft.tsv | 100 | 54 | 9: AE013 AE014 AE015 AE037 AE059 AE064 AE084 AE096 AE097 |
| filmcraft.tsv | 100 | 44 | 3: PR001 PR014 PR077 |
| photocraft.tsv | 100 | 42 | 21: PC002 PC005 PC010 PC012 PC015 PC038 PC052 PC053 PC056 PC057 PC059 PC061 PC063 |
| | | | PC068 PC080 PC082 PC083 PC084 PC107 PC112 PC122 |
| All | 300 | 140 | 33 |

The counts match the brief and QUALITY.md (9, 3, 21; 33 of 140).

## 2. Method and evidence rules

- Inputs read only by commit: the three joins, `design/cases.tsv`, `00-spine.md`, `document-api.md`, `sdk.md`,
  `compute.md`, `kinds.md`, `limits.md`, `permissions.md` and the three `apps/*.md` chapters. Host source read
  read-only at the pins, only where a row depends on host behaviour (cited as `repo:path`).
- Every credited operation name was checked against the chapters. All 33 rows name only defined operations,
  sometimes under a short alias (`image.write_mask` is `write_mask` in document-api §7.3). The gap is never an
  undefined name. It is a defined name that the target app does not offer, or a workflow step no name covers.
- Quality claims come from public product pages, manuals, forums and reviews. All were read on 15 December 2026
  through a web search engine's indexed excerpts, one query at a time. No page was loaded in full. Treat each as
  "excerpt read", not "page read". No SDK, header or source of another product was opened.
- "Cheapest wrong" is the least work that passes the row's own acceptance text. "Catch" is a reference comparison or
  counterexample that would fail it.
- Several limits were already named in the app chapters' checked-product tables (effectcraft.md §8, filmcraft.md §8,
  photocraft.md §8.2) but were not carried into the joins as `missing:`. Those are cited as "chapter names it".

### Defects found outside individual rows

1. All 21 PhotoCraft evidence cells cite source `@6f2c920b2f23`, an ancestor of the pin f488dbacd4bb. The rows
   do not show that their seams were re-checked at the pin.
2. photocraft.md §8.3 uses `PC107` for "Focus stacking", while cases.tsv uses PC107 for PiXimperfect Compositing.
   Two inventories share one ID.
3. Two rows credit kinds that photocraft.md says PhotoCraft does not host or offers read-only: `asset.source` (PC122;
   "not hosted, confirmed") and `tx.vector` edits (PC112; vector family "read-only ... with no edits", G-PHO-18).

## 3. Summary tables

Cause codes: SDK = SDK operation, HOST = host change, POL = policy, LIC = licensing, EXT = external dependency,
INFO = missing information. No row is hardware.

### EffectCraft (9)

| ID | Product | First missing step | Cause | Rec. grade |
|---|---|---|---|---|
| AE013 | Goodbye Greenscreen | Admit the model: BiRefNet needs `DeformConv`, outside `craft-nn-1` | EXT | partial |
| AE014 | Blace | No named, qualified face detector; a live comp effect is policy-blocked | EXT | partial |
| AE015 | Depth Scanner 2 | Only DA-V2 Small is redistributable; no temporal model | LIC | partial |
| AE037 | Neat Video | Radius 4–5 at 8K exceeds `device.texels`; no multi-step window | SDK | partial |
| AE059 | Ease and Wizz | Live curve that follows later key edits: self key access undefined | INFO | partial |
| AE064 | Un-PreCompose | Remap expressions that name layers when children change comp | SDK | partial |
| AE084 | Animation Composer | Preview personal comps from another project: no library render | HOST | partial |
| AE096 | GifGun 2 | One-action repeat needs fresh confirmation; palette quality untested | POL | partial |
| AE097 | Templater | Text substitution and row-named media never exercised | INFO | partial |

### FilmCraft (3)

| ID | Product | First missing step | Cause | Rec. grade |
|---|---|---|---|---|
| PR001 | Excalibur | Search and bind any host command: only exposed commands, no enumeration | POL | partial |
| PR014 | Easify | Ramped retime with linked audio is refused; ease transfer untested | HOST | partial |
| PR077 | CrumplePop | Learned cleanup in a live block: no inference in an audio processor | SDK | partial |

### PhotoCraft (21)

| ID | Product | First missing step | Cause | Rec. grade |
|---|---|---|---|---|
| PC002 | Gigapixel | Admit a learned upscaler; fit to `craft-nn-1` unproven | EXT | partial |
| PC005 | DxO ViewPoint | Read focal length and lens: `image` family has no capture metadata | SDK | partial |
| PC010 | NoNoise AI | Denoise before demosaic: `raw@1` sensor point not credited or qualified | HOST | partial |
| PC012 | Exposure | Painted mask per stage inside one placement | SDK | partial |
| PC015 | Portraiture | Qualified automatic skin estimator | EXT | partial |
| PC038 | HDRFactory | Read bracket exposure values: no capture metadata on layers | SDK | partial |
| PC052 | Lumenzia | Write a live Blend If gate; host has it, `image` family does not | SDK | partial |
| PC053 | TK9 | Same Blend If output; "no editable split tonal gate" | SDK | partial |
| PC056 | Infinite Color | `AdjustmentSpec` lacks colour balance, selective colour, mixer | SDK | partial |
| PC057 | Infinite Retouch | Capture a user's layer group as a reusable template | SDK | partial |
| PC059 | Beauty Retouch | Host AI auto-selections need a packaged model | EXT | partial |
| PC061 | Retouching Toolkit | Map any host menu item to a button: only exposed commands | POL | partial |
| PC063 | MagicPicker | Pointer-anchored HUD summoned by a held key: no slot | SDK | partial |
| PC068 | Lazy Nezumi Pro | Stroke-stage release flush and time-driven emission undefined | INFO | partial |
| PC080 | WebPShop | Per-frame durations: host timeline is fixed-rate, no frame op | HOST | partial |
| PC082 | TinyPNG | No quality evidence; refusal tests an unused service URL | INFO | partial |
| PC083 | Layer Exporter Pro | Clipped layer with an outside base cannot be isolated | HOST | partial |
| PC084 | Cutterman | Scaled `cx.pixels`: re-render of vector and text layers undefined | INFO | partial |
| PC107 | PiXimperfect Comp. | Perspective handles and cutout model not credited; no edit scope | INFO | partial |
| PC112 | SVG Layers | PhotoCraft offers no vector edits, so `tx.vector` is unavailable | HOST | partial |
| PC122 | Infinite Texture | Online 70,000-file library with account and AI match needs network | POL | blocked |

## 4. EffectCraft rows

### AE013 · Goodbye Greenscreen 2
- Workflow (cases.tsv): "Isolate people in ordinary footage without a screen and return a soft foreground matte".
- Claim: aescripts.com/goodbye-greenscreen/ (excerpt read 15 Dec 2026): AI matting of people "without manual
  masking or keyframing", automatting or clean-plate modes; a listing names the BiRefNet segmentation model. A forum
  user reports garbage matting and fine roto still needed (anecdotal).
- Credits: `command, job, asset.model, inference@1, infer, cx.media.frames, cx.raster_writer, cx.files.create`;
  `common::OwnFrames`, `Derived::People`, a reviewed matte write; host-kernel. Refusal: missing graph or unreviewed
  release. Saved: model and shot configuration only, "no derived subject mask in project".
- Limit: step 1, admitting the model, fails for the named model. compute.md §9 lists `DeformConv` among excluded
  operators: "The native opset 19 BiRefNet export needs a decomposition". Step 3 also fails: the product returns a
  matte live in the composition, while the row ships it only as a reviewed file release. permissions.md treats
  people data as cache-only. Whether a non-identifying coverage matte counts as people data is not stated.
- Cheapest wrong: a binary person segmenter, or a hand-drawn shape, gives interior >0.9 and arm gap <0.1; a hard
  matte passes, though the task asks for a soft one.
- Catch: a held-out clip with hair against a busy background; compare against a reference alpha on the hair band
  (SAD or gradient error) and require fractional values in a band the binary matte cannot fill; add temporal flicker
  (frame-to-frame alpha change on a static subject).
- Remedy: name an admitted matting graph (decomposed BiRefNet or another `craft-nn-1` model); policy ruling on
  whether a person matte is people data; if not, credit a live `raster.effect` with an `inference.infer` node and
  `outputs@1` coverage. Owner: model jobs; gap resolver for the policy.
- Deciding test: hair-band alpha error against a reference matte below a stated bound on held-out footage.
- Rec.: partial, with `missing:admitted-human-matting-model` and `missing:live-person-matte-in-comp`.

### AE014 · Blace
- Workflow: "Detect faces or bodies locally and obscure each region in video".
- Claim: aescripts.com/blace/ and toolfarm.com/buy/blace_ai_face_detection_and_blurring (excerpts read 15 Dec 2026):
  AI face detection and blurring with detection areas, exclusion of detections, styles and sizes. No "Blace 2" found.
- Credits: the AE013 operation set with a reviewed redaction export; refusal of unavailable detector or checkpointed
  boxes; saved detector digest and blur policy only.
- Limit: no detector model is named or qualified (the row says "native detector", which does not exist in the
  pinned EffectCraft). Then policy: the product is a live comp effect with exclusion masks. The row only allows a
  reviewed file export, and boxes may not persist, so an exclusion cannot follow a person across frames.
- Cheapest wrong: blur fixed rectangles where the synthetic fixture's faces are known, or blur all skin-hued
  pixels. The "equal unmasked pattern" check stops whole-frame blur but not a fixture-tuned ROI.
- Catch: recall on a held-out set (profiles, small faces, occlusion, crossing subjects) with a missed-face rate
  bound per frame; an excluded person must stay sharp across a crossing.
- Remedy: name and qualify a detector; define a transient per-run track that is not retained (permissions.md
  allows transient scratch) so exclusions survive one render. Owner: model jobs; policy owner for exclusions.
- Deciding test: missed-face rate on held-out footage under a stated bound, with an exclusion held through a crossing.
- Rec.: partial, with `missing:qualified-face-detector` and `missing:exclusion-track-within-run`.

### AE015 · Depth Scanner 2
- Workflow: "Estimate depth from a sequence and use the result to drive a fog pass".
- Claim: aescripts Depth Scanner Lite listing and toolfarm.com/buy/depth_scanner_lite (excerpts read 15 Dec 2026):
  Depth Anything models, an extra temporal stability model in the full version, up to 16 multisamples. Licence:
  github.com/DepthAnything/Depth-Anything-V2 README (excerpt): Small is Apache-2.0; Base/Large/Giant are
  CC-BY-NC-4.0.
- Credits: `raster.effect, temporal.around, inference.infer, asset.model, outputs@1, job`; OwnFrames, OwnData.
  Acceptance supplies reference depths 4 and 8 and checks the fog value. The chapter names it: "Only a model that
  fits craft-nn-1 and model.pack (4 GiB). No vendor weights".
- Limit: the first step is a redistributable depth model. Only the Small variant may ship commercially; the larger
  ones the product uses for quality cannot. No temporal stability model is named. Relative depth also needs a
  per-shot normalisation the row only refuses when stale.
- Cheapest wrong: ignore the model and read the supplied reference depth, or map luminance to depth tuned to the
  plate; both give 0.50 and 0.75.
- Catch: a held-out moving shot with ground-truth depth; require ordinal agreement and a temporal flicker bound
  with the model active, and fail if output is unchanged when the depth asset is removed.
- Remedy: pin an Apache-licensed model plus a temporal stage, qualify its fit. Owner: model jobs.
- Deciding test: ordinal depth accuracy and flicker on a held-out clip with the admitted model, no supplied depth.
- Rec.: partial, with `missing:redistributable-temporal-depth-model`.

### AE037 · Neat Video Reduce Noise
- Workflow: "Profile sensor noise in a flat patch and denoise across an adjustable temporal window".
- Claim: neatvideo.com/features and the AE quick start guide (excerpts read 15 Dec 2026): temporal radius up to 5
  frames each side; profile from featureless areas or Auto Profile; spatial filter after the temporal pass.
- Credits: `job, cx.media.frames, tx.set_placement_data, raster.effect, temporal.at`; gpu-plan. Refusal: "nine 8K
  reads over the visit cap". The chapter names it: "No complete wider-window plan".
- Limit: radius 5 is an 11-frame window. At 8K (33.2 Mpx) nine reads are 299 M texel visits against
  `device.texels` 268,435,456 per step (limits.md), so radius 4 and 5 are refused at 8K and nothing splits the window
  across steps. The window is "adjustable" only up to resolution-dependent caps.
- Cheapest wrong: a 3×3 spatial blur under the "temporal strength" knob cuts flat variance well over 50% and a
  symmetric blur does not move an edge centroid; an unaligned five-frame mean also keeps the centroid for constant
  motion.
- Catch: vary radius 1–5 across a scene cut and on accelerating motion; require no contribution from frames past
  the cut, edge width (not centroid) within a bound, and output that differs between radii on static grain.
- Remedy: a multi-step temporal accumulation plan or a feedback buffer that keeps the window under the per-step cap.
  Owner: GPU and memory.
- Deciding test: radius 5 at 8K accepted, with no cross-cut leakage and edge width bounded on moving edges.
- Rec.: partial, with `missing:temporal-window-beyond-device-step`.

### AE059 · Ease and Wizz
- Workflow: "Apply reusable bounce or elastic interpolation to existing property keys".
- Claim: aescripts forum and provideocoalition.com/ease_and_wizz (excerpts read 15 Dec 2026): it applies
  expressions that take over key interpolation and recalculate every frame; users report elastic limits with more
  than two keys and differences between expression and baked forms.
- Credits: `command, motion.keys, set_expression, tx.keys_set`; segment scope; wasm. Refusal: "Rebind if final
  pair changes".
- Limit: the product's value is a live expression that follows later key edits. `ExpressionPlan` bindings
  (document-api §7.1) take inputs with declared sample times; nothing states that a plan can read its own property's
  key list (count, times, values) at evaluation time. The refusal admits a rebind, so the curve does not follow keys.
- Cheapest wrong: insert one extra key worth 9 at u = 0.75, or bake samples; the single sample passes.
- Catch: sample the reopened curve densely against the documented elastic formula, then move the last key and
  require the curve to follow without re-running the command.
- Remedy: define self key access in the expression grammar or declare bake-only and rename the case. Owner:
  EffectCraft host designer.
- Deciding test: after moving a key, the elastic curve matches the reference at 16 times without a rebind.
- Rec.: partial, with `missing:expression-self-key-access`.

### AE064 · Un-PreCompose
- Workflow: "Lift layers from a nested composition into its parent with transforms, timing and effects intact".
- Claim: aescripts forum thread "Un-PreCompose" (excerpt read 15 Dec 2026): extract all layers into the parent
  "while maintaining all the effects and other properties"; a user reports wrong positions for a scaled precomp.
- Credits: `command, duplicate, move_to, tx.set_many, parent`; parent and child comps. Refusal: nonlocal precomp
  effect or many-to-one remap.
- Limit: transforms and timing are expressible (duplicate into the destination composition, shift keys, parent to
  a null). The first gap is expressions that reference layers by name: once a layer leaves its comp, `thisComp`
  references change meaning. The chapter (session rows 13–14) says name-only references are not traced. The pinned
  host's own `layer.unprecompose` refuses scaled instances, effects and expressions unless forced
  (plugins-effectcraft:crates/engine/src/cmd/layer/timing.rs).
- Cheapest wrong: write the computed world x = 16 as a static value on the lifted child; animation and parenting are
  lost but the single marker passes.
- Catch: an animated, rotated child under a scaled, offset instance, with an expression naming a sibling; compare
  rendered frames before and after at many times.
- Remedy: typed expression-reference remap across compositions, or refuse expressions by name. Owner: EffectCraft
  host designer.
- Deciding test: frame-exact render equality at 12 times for that fixture.
- Rec.: partial, with `missing:expression-reference-remap-across-comps`.

### AE084 · Mister Horse Animation Composer
- Workflow: "Browse personal compositions and animation previews, then apply an editable in or out animation".
- Claim: aescripts.com/animation-composer/ (excerpt read 15 Dec 2026): adjustable presets with video previews; the
  Pro add-on loads a project file and shows previews for each composition. The listing marks the product
  discontinued in favour of a subscription.
- Credits: `ui.panel, command, asset.source, asset.preset, tx.apply_fragment, ui.preview`; local library read.
  The chapter names it: "No live template render or online acquisition (D67)".
- Limit: step 1 for personal compositions: rendering a preview of a composition in another project file. No
  operation renders a library item outside the open document. Packaged thumbnails cover only shipped presets.
  "Editable" in the product means controls that keep adjusting after apply. The row applies static keys.
- Cheapest wrong: write fixed keys at t = 4 and 8 per clip; the decoded opacities pass with no editable control.
- Catch: after apply, change the clip's out point and a duration control; require the exit to re-time.
- Remedy: a host render of a library composition into a preview, and a controls entry for post-apply edits. Owner:
  EffectCraft host designer; UI.
- Deciding test: preview of a composition from a second project file, and the exit tracks a trimmed out point.
- Rec.: partial, with `missing:library-composition-preview-render`.

### AE096 · GifGun 2
- Workflow: "Turn a selected work area into an optimized looping GIF with one action".
- Claim: aescripts forum (GifGun) and schoolofmotion.com/blog/gif-in-after-effects (excerpts read 15 Dec 2026):
  palette and dithering chosen by its own algorithms, with colour count and compression controls.
- Credits: `command, tx.enqueue, io.exporter, streams, batch@1`. The chapter names it: "One-click unattended repeat
  needs a reviewed batch or fresh confirmation".
- Limit: "one action" fails by policy for every repeat after the first. "Optimized" is not tested at all.
- Cheapest wrong: a fixed web-safe palette, no dithering, full frames; frame IDs, loop and timing still pass.
- Catch: perceptual error at the same byte size against a reference quantiser (for example a median-cut plus
  Floyd–Steinberg baseline), and a byte-size bound at equal quality.
- Remedy: accept the policy as the stated loss; add a quality-at-size check. Owner: runtime (policy); EffectCraft
  host designer (test).
- Deciding test: size and colour error against the reference at equal frame count.
- Rec.: partial, with `missing:unconfirmed-repeat-export` named as a policy loss.

### AE097 · Dataclay Templater
- Workflow: "Substitute rows of text and footage into a template and render separately named versions".
- Claim: support.dataclay.com versioned batch article and dataclay.com landing (excerpts read 15 Dec 2026): Google
  Sheets, TSV, JSON files or remote feeds; job prefix naming; text, image and footage replacement; Bot daemon.
- Credits: `data.connector, command, duplicate_tree, tx.enqueue, batch@1`; rows and media read; staged outputs. The
  chapter names "No network data sources and no unattended daemon" for the product, not for this local-file case.
- Limit: no operation is missing for the local case. The evidence is missing: both rows share one title, so text
  substitution is never exercised, and the test does not resolve media named inside a row against a granted folder.
- Cheapest wrong: duplicate the comp and swap footage by row order, ignoring all text fields.
- Catch: two rows with distinct titles of different lengths and media named by relative file name in a granted
  location; decode both titles and confirm a missing file name refuses that row only.
- Remedy: extend the acceptance. Owner: EffectCraft host designer.
- Deciding test: distinct decoded titles and per-row media resolution from names.
- Rec.: partial until that test exists; then a candidate for full for local data.

## 5. FilmCraft rows

### PR001 · Knights of the Editing Table Excalibur
- Workflow: "Search actions and bind a chain of effect and preset operations to a shortcut".
- Claim: knightsoftheeditingtable.com/excalibur and its manual (excerpts read 15 Dec 2026): search and apply
  effects, presets and transitions from the keyboard; shortcuts for everything; a "shortcut presser" for actions the
  host API lacks.
- Credits: `command, asset.keymap, tx.apply_fragment, tx.apply_preset`. The chapter names it: "Only exposed
  commands. No enumeration of every host command, by design".
- Limit: step 1, searching every host effect and command, fails by policy; only commands exposed to guests can be
  listed or dispatched, and keystroke synthesis is out of scope.
- Cheapest wrong: hard-code one preset and one key write behind the chord; the pairs (2,5), (2,7) pass.
- Catch: search for a host built-in effect not in the exposed list and apply it to two clips; the row must refuse it,
  and an exposed one must apply.
- Remedy: keep as a declared policy loss; publish the exposed-command coverage per release. Owner: FilmCraft host
  designer.
- Deciding test: coverage report of exposed vs total commands with the refusal case.
- Rec.: partial, with `missing:enumerate-all-host-commands` as a policy loss.

### PR014 · Easify
- Workflow: "Transfer speed curves between keys, apply a bounce and edit a clip speed ramp".
- Claim: aescripts.com/easify-pro and its learn article (excerpts read 15 Dec 2026): copy an easing curve from
  a key pair and paste it; Back, Elastic and Bounce presets made by inserting keys. No public claim of speed-ramp
  or time-remap editing was found, so part three of the case is unsupported by the product's material.
- Credits: `ui.panel, tx.motion, tx.keys_set, tx.timeline, command, doc.timeline`. Refusal: map that breaks linked
  audio.
- Limit: easing copy and bounce are expressible (FilmCraft keys carry ease in and out). The first failure is a
  ramped retime with linked audio, which the row refuses; document-api §7.2 requires a supported solution for every
  stream. The pinned FilmCraft keeps ramps in the `time_remap` intrinsic effect
  (plugins-filmcraft:crates/project/src/effect.rs), not in the time map the row edits.
- Cheapest wrong: copy key values with linear interpolation; 12 px at frame 23 passes while the ease is lost.
- Catch: copy an eased pair and compare 8 interior samples with the source curve; bounce sampled against its
  formula; a ramp on a clip with linked audio must report the audio outcome, never pass silently.
- Remedy: route ramp edits through the native time-remap effect keys or declare video-only ramps. Owner: FilmCraft
  host designer.
- Deciding test: interior ease samples match, and the linked-audio case is explicit.
- Rec.: partial, with `missing:ramped-retime-with-linked-audio`; correct the case text against the product.

### PR077 · Boris FX CrumplePop
- Workflow: "Clean speech by reducing room noise, plosives and clothing rustle on a clip".
- Claim: borisfx.com/products/crumplepop/, /popremover/, /rustleremover (excerpts read 15 Dec 2026): AI removal of
  plosives and lav rustle, hiss and hum; real-time inserts in NLE hosts.
- Credits: `audio.effect, clip@1, job, tx.placement_blob`; job and wasm. The chapter names the sister case:
  "No host model service in a live block. The insert must qualify its own DSP".
- Limit: learned cleanup inside a live audio processor. Processors cannot call inference; a model must run inside
  the instance at audio rate, unqualified. The row moves analysis to a Job ("prepared filtering").
- Cheapest wrong: a fixed 150 Hz high-pass; the 80 Hz plosive halves and the 1 kHz tone is untouched.
- Catch: a male voice with fundamentals near 100 Hz plus a real plosive and lav rustle; require voice band energy
  kept within a bound and rustle reduced against a clean reference (SI-SDR or similar).
- Remedy: an in-instance qualified model path, or an inference service for prepared offline passes named as such.
  Owner: runtime; model jobs.
- Deciding test: held-out speech with real plosive and rustle, improvement over a high-pass baseline.
- Rec.: partial, with `missing:live-audio-inference`.

## 6. PhotoCraft rows

### PC002 · Topaz Gigapixel
- Workflow: "Enlarge an image 2-6x before print".
- Claim: topazlabs.com/topaz-gigapixel and petapixel.com 2024-10-28 review (excerpts read 15 Dec 2026): upscale
  "almost any image 6x"; Face Recovery Gen2; a Redefine model that adds natural detail; Creative mode relies more on
  generation, Realistic on existing pixels.
- Credits: `command, job, asset.model, inference@1, cx.private_image, image::adoptnew`; job and host-kernel.
  The chapter names it: "Fit of the vendor's models to craft-nn-1 is unproven".
- Limit: step 1, admitting a learned upscaler. No model is named or qualified; `inference@1` is not on the web offer.
- Cheapest wrong: bilinear resample at 6×; corners align and width is sixfold (the owner's example).
- Catch: downscale held-out photographs by 6, upscale, compare with the originals on detail bands (LPIPS or
  band-limited error) and require improvement over Lanczos; bound invented detail by comparing against the original
  on text and faces (no new glyph strokes or facial features beyond a threshold).
- Remedy: qualify a named SR graph; split Realistic and Creative claims. Owner: model jobs.
- Deciding test: held-out detail error below Lanczos, with an invented-detail bound.
- Rec.: partial, with `missing:admitted-learned-upscaler`.

### PC005 · DxO ViewPoint
- Workflow: "Correct keystone and volume deformation in architecture and wide-angle shots".
- Claim: dxo.com/dxo-viewpoint/ and digitalcameraworld ViewPoint 4 review (excerpts read 15 Dec 2026): exclusive
  Volume Deformation for stretched subjects at frame edges; automatic and manual perspective; horizon tool.
- Credits: `raster.effect, interact@1, ui.page, command, g.transform, cx.private_image, image::adoptnew`.
  The chapter names it: "No lens metadata binding or single re-editable correction and crop placement".
- Limit: volume deformation depends on the capture's focal length and projection. The `image` family metadata
  (document-api §7.3) lists extent, profile and blend, not focal length or lens; capture fields exist only in the
  LightCraft `catalog` projection.
- Cheapest wrong: a homography that makes two marked lines parallel; it passes and never touches volume deformation.
- Catch: wide-angle shots with spheres or faces at the edge and known focal length; require edge-subject aspect
  within a bound of the centre subject, plus parallel verticals.
- Remedy: offer capture metadata (focal length, lens, sensor size) on image layers. Owner: PhotoCraft host designer.
- Deciding test: edge sphere aspect ratio corrected using read focal length.
- Rec.: partial, with `missing:image-capture-metadata`.

### PC010 · ON1 NoNoise AI
- Workflow: "Remove luminance and colour noise with live before/after".
- Claim: on1.com/products/nonoise-ai/features/ and fstoppers review (excerpts read 15 Dec 2026): works best on raw,
  run before exposure and colour adjustments; removes luminance and colour noise "while maintaining the details";
  "ultra-fast" live previews.
- Credits: `raster.effect, ui.param, asset.model, inference@1`; scopes none; host-kernel and gpu-plan.
- Limit: the product's quality comes from raw input. PhotoCraft offers `raw@1` at the sensor and balanced points
  "only where qualified" (photocraft.md §2), and the row credits neither `raw@1` nor a model. The row runs after
  demosaic on rendered pixels.
- Cheapest wrong: a chroma blur; chroma variance drops and split view matches export.
- Catch: held-out raw pairs (high ISO and base ISO of a static scene); compare detail retention against the
  base-ISO reference and against a chroma-blur baseline.
- Remedy: credit and qualify `raw@1` with an admitted model, or restate the case as post-demosaic. Owner:
  PhotoCraft host designer; model jobs.
- Deciding test: detail error against base-ISO reference beats the chroma-blur baseline.
- Rec.: partial, with `missing:qualified-raw-sensor-point`.

### PC012 · Exposure
- Workflow: "Film stock looks with bokeh, light leaks and grain".
- Claim: exposure.software presets and digitalcameraworld X7 review (excerpts read 15 Dec 2026): 500+ presets with
  "accurate film looks"; bokeh with focus region and emulated lenses; movable light effects; grain by film format
  and tonal range.
- Credits: `raster.effect, ui.page, asset.preset, g.kernel`; refusal "No per-stage paint surface". The chapter
  names it: "No per-stage native target inside one placement".
- Limit: a painted mask per stage (bokeh region, leak placement) inside one placement does not exist.
- Cheapest wrong: Gaussian blur after clipping; highlights spread into blobs and count as "visible bokeh".
- Catch: an HDR point light above 1.0; require a disc with the lens shape and conserved energy before the final
  clip, compared against a reference convolution in linear light.
- Remedy: per-stage coverage inputs within a placement. Owner: PhotoCraft host designer.
- Deciding test: disc shape and energy match the reference kernel on the HDR fixture.
- Rec.: partial, with `missing:per-stage-painted-mask`.

### PC015 · Imagenomic Portraiture
- Workflow: "Skin smoothing with auto skin-tone mask".
- Claim: imagenomic.com and imaging-resource.com Portraiture 3 review (excerpts read 15 Dec 2026): smoothing where
  needed, AI masks for hair, eyes and skin; the reviewer found the auto mask fails under unusual lighting colours.
- Credits: `raster.effect, outputs@1, command, tx.image, image.write_mask`. Refusal: picker revision mismatch.
  The chapter names the picker binding gap.
- Limit: the automatic skin estimator. The same need is already `missing:qualified-automatic-skin-estimator` on
  FilmCraft PR042 (filmcraft.md P11), but not here.
- Cheapest wrong: a hue-range threshold; a grey background of equal luminance is excluded.
- Catch: skin-hued backgrounds (wood, sand), several skin tones, coloured light; compare coverage against labelled
  masks, and require hair and eyelashes outside the mask.
- Remedy: name the estimator as missing, as on PR042. Owner: model jobs.
- Deciding test: labelled-mask IoU on a held-out set with skin-hued backgrounds.
- Rec.: partial, with `missing:qualified-automatic-skin-estimator`.

### PC038 · AKVIS HDRFactory
- Workflow: "Single-image and bracket HDR tone mapping".
- Claim: akvis.com/en/hdrfactory/ and the manual (excerpts read 15 Dec 2026): merge brackets with alignment and
  ghost removal (advanced licences), single-image "pseudo-HDR", tone mapping.
- Credits: `raster.effect, layers@1, job, cx.pixels, tx.image`; brackets read.
- Limit: a radiometric merge needs each bracket's exposure. Image layers carry no capture metadata (see PC005), so
  the plugin must estimate it from pixels. Alignment and ghost removal are not tested.
- Cheapest wrong: average the layers and apply a global curve; highlights compress.
- Catch: brackets with a 2 px shift and a moving person; require no doubling at edges and no ghost against a
  reference merge, plus a linear patch ratio matching the known EV steps.
- Remedy: capture metadata on layers, or state pixel-based exposure estimation and test it. Owner: PhotoCraft host
  designer.
- Deciding test: EV-step ratios within tolerance and ghost-free merge on the moving fixture.
- Rec.: partial, with `missing:image-capture-metadata`.

### PC052 · Lumenzia
- Workflow: "Build luminosity, zone and colour masks with live preview".
- Claim: gregbenzphotography.com/lumenzia and its FAQ (excerpts read 15 Dec 2026): orange preview layers that show
  and adjust the mask; zone picker; colour masks; Live selection mode.
- Credits: `ui.panel, job, tx.image, command, ui.preview`. The chapter names "A panel cannot read its staged
  composite to stamp the next result".
- Limit: a live, editable tonal gate (Photoshop's Blend If) on a layer. The pinned PhotoCraft has it natively
  (plugins-photocraft:crates/doc/src/blend_if.rs, `BlendRange`), but `set_layer_props` and `AdjustmentSpec` do not
  write it, so every mask is a static plane.
- Cheapest wrong: threshold luminance into a hard plane at the zone bounds; one zone, one interval, passes.
- Catch: change the underlying image after masking; a live gate must follow, a static plane must not.
- Remedy: expose Blend If ranges in the `image` family. Owner: PhotoCraft host designer.
- Deciding test: mask follows an edit beneath it.
- Rec.: partial, with `missing:image-blend-if-write`.

### PC053 · TK9
- Workflow: "Generate luminosity, hue, saturation and edge masks plus actions".
- Claim: goodlight.us/writing/tk9/tk9.html and v4 release notes (excerpts read 15 Dec 2026): masks by luminosity,
  zone, hue, saturation and Blend If; output as layer mask, selection or Blend If settings.
- Credits: `ui.panel, job, tx.image, command, tx.apply_preset, ui.preview, asset.macro, image.new_channel,
  image.new_adjustment`. The chapter names "L35–36 have no editable split tonal gate".
- Limit: Blend If output, as PC052.
- Cheapest wrong: a Sobel threshold for "edge pixels selected".
- Catch: compare each mask type against a reference formula on a gradient chart; Blend If output must round-trip.
- Remedy and owner: as PC052.
- Deciding test: Blend If output round-trips, and the edge mask matches its formula.
- Rec.: partial, with `missing:image-blend-if-write`.

### PC056 · Infinite Color
- Workflow: "Randomised colour-grade stacks of adjustment layers".
- Claim: fstoppers.com review 619724 (excerpt read 15 Dec 2026): Create makes semi-random adjustment layers that
  stay editable; a listing names curves, colour balance and selective colour.
- Credits: `ui.panel, command, image.new_adjustment`. The chapter names it: "No balance, selective or mixer payload".
- Limit: `AdjustmentSpec` offers curves, levels, hue/saturation, gradient map and lookup. The pinned PhotoCraft has
  ColorBalance, ChannelMixer and SelectiveColor (plugins-photocraft:crates/doc/src/adjust.rs).
- Cheapest wrong: two curves layers with a seeded offset; "two adjustment rows" passes.
- Catch: require a colour balance and a selective colour layer with seeded values that reopen exactly.
- Remedy: add those payloads. Owner: PhotoCraft host designer.
- Deciding test: seeded colour balance and selective colour round-trip.
- Rec.: partial, with `missing:adjustment-balance-selective-mixer`.

### PC057 · Infinite Retouch
- Workflow: "Configurable retouch workflow buttons".
- Claim: diyphotography.net Infinite Retouch article and fstoppers review 610653 (excerpts read 15 Dec 2026): save a
  group of layers and reuse it on every Create; auto-select a layer and brush per step.
- Credits: `ui.panel, command, tx.apply_preset, asset.macro`. The chapter (3.24) names "No transient settings edit or
  named subaction branch with a return point".
- Limit: capturing the user's own layer group (any adjustment type, styles, blend modes) as a template and
  recreating it. The `image` family has no group serialise and instantiate, and `AdjustmentSpec` covers five types.
- Cheapest wrong: a fixed two-step macro; disabling step two removes both edits only because neither ran.
- Catch: save a user group with colour balance, a layer style and a Blend If range; recreate in a new document and
  compare layer records.
- Remedy: image-group template capture. Owner: PhotoCraft host designer.
- Deciding test: record-equal recreation of a captured group.
- Rec.: partial, with `missing:image-group-template-capture`.

### PC059 · Beauty Retouch panel
- Workflow: "Frequency separation, dodge & burn setups and visual aids".
- Claim: retouchingacademylab.com/br-uxp/ (excerpt read 15 Dec 2026): auto-selections, built-in beauty brushes, AI
  tools needing Photoshop 2024 or later.
- Credits: `command, tx.image, ui.panel, image.write_mask, cx.set_app_state, g.kernel`. The chapter names it: wide
  median beyond `kernel.*` radius is an author kernel; the AI skin step depends on a model.
- Limit: the AI selection steps rely on the host's own subject or skin selection. PhotoCraft offers no such
  service; the package must carry a model.
- Cheapest wrong: a hidden empty layer above a duplicate; "detail layer editable" passes with no separation.
- Catch: low plus high must recombine to the source within 1/255, at a stated radius.
- Remedy: package a model or a host selection service. Owner: model jobs.
- Deciding test: exact recombination, plus subject-selection IoU on held-out portraits.
- Rec.: partial, with `missing:host-subject-selection-service`.

### PC061 · Retouching Toolkit
- Workflow: "Retouch helpers for skin, colour and checks".
- Claim: fstoppers review 260323 and diyphotography 3.0 review (excerpts read 15 Dec 2026): map almost any
  Photoshop menu item to a button; frequency separation, dodge and burn, selective saturation.
- Credits: `ui.panel, command, tx.apply_preset`.
- Limit: arbitrary menu items: only exposed commands (708 literal ids in PhotoCraft, classified), as PR001.
- Cheapest wrong: an empty group; "helper group created" passes.
- Catch: map one exposed and one unexposed menu command; check the help layers' exact contents.
- Remedy: declared policy loss plus exposed-command coverage. Owner: PhotoCraft host designer.
- Deciding test: coverage report and refusal case.
- Rec.: partial, with `missing:enumerate-all-host-commands`.

### PC063 · MagicPicker
- Workflow: "Colour wheel and HUD picker for painting".
- Claim: cgchannel.com MagicPicker 7.0 and 10 articles (excerpts read 15 Dec 2026): a HUD under the cursor on a
  shortcut or pen button, sticky mode, harmonies.
- Credits: `ui.panel, cx.set_app_state`. Refusal: "HUD at pointer unavailable. Docked picker only."
- Limit: a pointer-anchored surface summoned by a held key has no slot (photocraft.md 3.15).
- Cheapest wrong: set the foreground colour from a fixed swatch; the next dab adopts it.
- Catch: summon at the pointer with a key, pick, release; measure time to dab against the docked baseline.
- Remedy: a pointer HUD slot. Owner: UI.
- Deciding test: HUD opens at pointer under a held key.
- Rec.: partial, with `missing:pointer-hud-slot`.

### PC068 · Lazy Nezumi Pro
- Workflow: "Stabilise and shape brush strokes (smoothing, rulers, perspective)".
- Claim: polycount threads and ctrlpaint.com video (excerpts read 15 Dec 2026): pull-string, moving-average and
  inertia smoothing; straight, ellipse, perspective and fisheye rulers; pressure smoothing; scripting.
- Credits: `paint.brush, tool.pointer, ui.overlay`. The chapter names "Guides are edited with a second tool".
- Limit: the stroke stage receives sample batches and keeps stroke state (kinds.md `paint.brush@1`). Nothing
  defines a release flush or emission while the pen is still, which a pull-string stabiliser needs to catch up.
- Cheapest wrong: project every sample onto the ruler line with no smoothing; batch-invariant and "smoother".
- Catch: pull-string with the pen held still 300 ms, then release; compare the catch-up tail with a reference path.
- Remedy: define end-of-stroke flush and timed ticks, or state the loss. Owner: runtime.
- Deciding test: trailing segment after release matches the reference.
- Rec.: partial, with `missing:stroke-release-flush`.

### PC080 · WebPShop
- Workflow: "Open and save WebP including animation".
- Claim: developers.google.com/speed/webp/docs/webpshop and github.com/webmproject/WebPShop (excerpts read
  15 Dec 2026): animation from layers with durations in layer names; quality 0 to 100 lossless; unmaintained since
  Photoshop 23.2 added WebP.
- Credits: `io.importer, io.exporter, io.codec`.
- Limit: the pinned PhotoCraft timeline is fixed-rate (plugins-photocraft:crates/doc/src/video.rs), and the
  `image` family has `set_frame` but no frame creation or per-frame duration. The product's own route, durations in
  layer names, is expressible through `set_layer_props`, but the row does not say which route it uses.
- Cheapest wrong: write each frame at the original timing read from the file and ignore the document on export;
  re-export of an edited document then loses edits.
- Catch: import, change one frame's duration in the document, export, decode the changed duration.
- Remedy: state the layer-name route or add frame durations. Owner: PhotoCraft host designer.
- Deciding test: an edited duration survives export.
- Rec.: partial; a candidate for full once the layer-name route and that test are in the row.

### PC082 · TinyPNG for Photoshop
- Workflow: "Compress PNG/JPEG on export".
- Claim: tinypng.com/photoshop/support (excerpt read 15 Dec 2026): compresses "offline, on your own computer",
  no internet needed; discontinued, works to Photoshop 24.6. The engine is "smart lossy" (no algorithm published).
- Credits: `io.exporter, job, io.codec`. Refusal: "Service URL or unsupported alpha".
- Limit: no step is missing. The evidence is: nothing tests quality at size, and the refusal targets a service the
  product never used.
- Cheapest wrong: re-encode JPEG at a lower quality, or naive 256-colour quantisation; the file is smaller.
- Catch: perceptual error at equal bytes against a reference quantiser on held-out images with alpha.
- Remedy: add the quality-at-size check; drop the service refusal. Owner: PhotoCraft host designer.
- Deciding test: equal-bytes error no worse than the reference.
- Rec.: partial; a candidate for full with that evidence.

### PC083 · Layer Exporter Pro
- Workflow: "Batch-export layers and groups to PNG, JPEG, WebP, AVIF, PDF".
- Claim: akmia51.gumroad.com/l/layerep (vendor excerpt read 15 Dec 2026): batch export of layers and artboards to
  JPEG, PNG, PSD, TIFF, WebP, AVIF, PDF, BMP with per-format settings. No independent review found.
- Credits: `io.exporter, job, batch@1, ui.panel, cx.pixels, cx.files.stage_folder`. The chapter names "A clipped
  export requiring an outside base cannot retain that dependency in isolation".
- Limit: a clipped layer exported in isolation loses its base. AVIF and PDF encoders would be package code;
  `encode_image` formats are not listed.
- Cheapest wrong: write every file as PNG with the right names; formats are not checked.
- Catch: decode each output with an independent reader per format, including a clipped layer.
- Remedy: isolate with the clipping base; state which encoders are in-package. Owner: PhotoCraft host designer.
- Deciding test: per-format decode and the clipped layer matches its in-document look.
- Rec.: partial, with `missing:isolated-clipping-base-export`.

### PC084 · Cutterman
- Workflow: "Slice and export UI assets at multiple scales".
- Claim: juejin.cn post 6844903473813684231 (excerpt read 15 Dec 2026): multiple scales, formats, multi-layer
  export, fixed sizes; account registration required. The vendor site was not reachable through the search.
- Credits: `io.exporter, job, batch@1, ui.panel, cx.pixels, cx.files.stage_folder`.
- Limit: `cx.pixels(..., RenderSpec { scale })` says "Scale on the requested grid" (compute.md §9) but not whether
  vector and text layers are re-rendered at the scale or resampled from pixels. Crisp @3x assets need re-rendering.
- Cheapest wrong: nearest-neighbour upscale from 1×; slice boundaries stay adjacent.
- Catch: a shape-layer edge at 3× against a reference re-render; edge transition width under 1 px.
- Remedy: define scaled render semantics. Owner: PhotoCraft host designer.
- Deciding test: 3× shape edge matches the reference re-render.
- Rec.: partial, with `missing:vector-aware-scaled-render` pending the definition.

### PC107 · PiXimperfect Compositing
- Workflow: "Match a cutout's perspective, colour and contact shadow to a background".
- Claim: picture-instruments.com/products/?id=46 (excerpt read 15 Dec 2026): align and place on the background,
  generative fill in high resolution, perspective corrections, background removal and masking, colour, highlights
  and shadows, depth of field; free account required.
- Credits: `raster.effect, layers@1` only; read-only scopes. Refusal: "ungeoreferenced perspective".
- Limit: the row gives no way to state the background's perspective (no `interact@1` handles credited) and refuses
  without it, so step 1 is undefined. Background removal needs a model and generative fill needs a service.
- Cheapest wrong: draw a shadow at the background's darkest row under the cutout; it "moves" with the background.
- Catch: a background with known vanishing lines and light direction; compare cutout corners with the reference
  homography and the shadow direction with the light.
- Remedy: credit `interact@1` handles or an estimator; name the model and service losses. Owner: PhotoCraft host
  designer.
- Deciding test: homography corner error and shadow direction within bounds.
- Rec.: partial, with `missing:background-perspective-input`.

### PC112 · SVG Layers
- Workflow: "Round-trip an SVG as individually editable vector shapes".
- Claim: pngexpress.gumroad.com/l/svglayers (vendor excerpt read 15 Dec 2026): open, edit and save SVG without
  rasterising; import as editable vector layers; forum users report most but not all SVG features.
- Credits: `io.importer, io.exporter, tx.vector`; `document.edit (native shapes)`.
- Limit: photocraft.md §3 offers the `vector` family "read-only at L2 ... with no edits (G-PHO-18)". An importer
  cannot create native shape layers through `tx.vector` in PhotoCraft. The row credits an edit the app does not offer.
- Cheapest wrong: rasterise each SVG element to a pixel layer named after it; "editable SVG children" by name passes.
- Catch: after reopen, require each child to be a shape layer whose path edits change the export.
- Remedy: offer vector edits in PhotoCraft or regrade. Owner: PhotoCraft host designer.
- Deciding test: reopened children are native shapes and a path edit round-trips.
- Rec.: partial, with `missing:photocraft-vector-edit-offer`.

### PC122 · Infinite Texture
- Workflow: "Browse similar high-resolution textures and place one in a composite".
- Claim: picture-instruments.com/products/?id=81 and fstoppers review 621094 (excerpts read 15 Dec 2026): over
  70,000 high-resolution files; an AI visualiser of 35 similar textures; free account required; a reviewer found
  it stalls offline.
- Credits: `asset.source, command, tx.image`; files of an approved asset.
- Limit: the library and the similarity match are online, which needs `network` (refused, D67). photocraft.md also
  says `asset.source` is "not hosted, confirmed" in PhotoCraft. The row credits a kind the app lacks.
- Cheapest wrong: place any picked local image; the first layer receives a texture.
- Catch: require similarity browsing over a library of at least the product's scale without network.
- Remedy: grade blocked for the product as stated; a local-library variant would be a separate case. Owner: gap
  resolver.
- Deciding test: refusal of the online library; for the variant, similarity ranking against labelled pairs.
- Rec.: blocked (network). Under README rules a row needing network must be blocked.

## 7. Findings

### Limits by cause

| Cause | Rows |
|---|---|
| SDK operation (11) | AE037, AE064, PR077, PC005, PC012, PC038, PC052, PC053, PC056, PC057, PC063 |
| External dependency (5) | AE013, AE014, PC002, PC015, PC059 |
| Host change (6) | AE084, PR014, PC010, PC080, PC083, PC112 |
| Policy (4) | AE096, PR001, PC061, PC122 |
| Missing information (6) | AE059, AE097, PC068, PC082, PC084, PC107 |
| Licensing (1) | AE015 |

### Recurring missing operations (highest value)

1. Admitted learned models for named tasks (matting, face detection, depth, upscaling, skin, subject selection,
   live audio): AE013, AE014, AE015, PC002, PC015, PC059, PR077, partly PC010. No row names a qualified graph;
   BiRefNet needs a `DeformConv` decomposition; Depth Anything quality tiers are non-commercial.
2. `image` family gaps against what PhotoCraft already stores: Blend If (PC052, PC053), colour balance, selective
   colour and channel mixer (PC056, PC057), capture metadata (PC005, PC038), group templates (PC057), vector edits
   (PC112). Each is a host-exposure change, not engine work.
3. Every host command: Excalibur and Retouching Toolkit (PR001, PC061) by policy.
4. Live effects that the people-data policy turns into file exports (AE013, AE014).
5. Live behaviour after apply: expressions that follow keys (AE059), controls that re-time (AE084).

### Acceptance texts too weak to mean anything

PC002 (bilinear passes), PC010 (chroma blur passes), PC012 (Gaussian blur passes), PC015 (hue threshold passes),
PC052 and PC053 (static threshold passes), PC056 (two curves pass), PC057 and PC061 (empty actions pass), PC063
(fixed swatch passes), PC068 (ruler projection passes), PC082 (lower JPEG quality passes), PC083 (all-PNG passes),
PC084 (nearest-neighbour passes), PC107 (darkest-row shadow passes), PC112 (named raster layers pass), PC122 (any
local image passes), AE015 (supplied depth passes), AE037 (spatial blur passes), PR077 (high-pass passes), AE096
(fixed palette passes). The PhotoCraft acceptances are one sentence each with a null that only excludes doing
nothing. Six of these rows (PC005, PC010, PC012, PC015, PC038, PC107) share one comparison cell,
"Native smart stack, cold tiles and final encode", which 38 PhotoCraft rows use.

### Five rows that most misstate coverage

1. PC122: credits `asset.source`, which PhotoCraft does not host, for a product whose library is online. Should be
   blocked.
2. PC112: credits `tx.vector` edits, which PhotoCraft offers read-only. The central step is unavailable.
3. AE013: the named model needs an excluded operator, and the product's live matte becomes a reviewed export; a
   binary mask passes.
4. PC002: the learned claim is the whole product, no model is admitted, and bilinear passes.
5. PC107: two operations, read-only scopes and a refusal of the input the workflow needs; a heuristic shadow passes.

Runners-up: PR077 (a high-pass filter passes a learned cleanup row) and AE037 (a spatial blur passes a temporal
denoiser, and the window cap is resolution-bound).

### What this audit could not determine

- Whether a person segmentation matte counts as `Derived::People` data; the row assumes it does.
- Whether `ExpressionPlan` inputs can read their own key list at evaluation time (AE059).
- Whether `paint.brush` stroke stages get a final call at release (PC068).
- Whether scaled `cx.pixels` re-renders vector and text layers (PC084).
- Cutterman's current feature list; its site did not appear in search, and only a third-party post was read.
- Whether Easify edits Premiere speed ramps at all; no public source said so (PR014).
- All web claims are search-engine excerpts, not full page reads.
