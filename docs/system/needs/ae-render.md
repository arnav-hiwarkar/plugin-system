# After Effects render plugins in EffectCraft

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under [the spine](../00-spine.md)

## 1 Summary

- Nothing in the design is built. These are contract checks for independent implementations.
- 28 teardowns cover 22 named inventory rows and six additional workflows.
- 13 Buildable, 13 Buildable with a named loss, 2 Blocked. A verdict covers the named workflows.
- The EC table accounts for all 100 IDs. Session-only rows stay with the companion study.
- Baked keys preserve rigid-body motion. A tracked mesh needs its vertices again at every requested time.
- A particle's birth frame can affect the current image long after the temporal window has closed.
- A 4K float colour plane already exceeds the default guest span. An 8K one exceeds the GPU allocation budget.
- Twelve gaps below separate a usable small shot from the full workflows. Counts overlap.
- The first five proofs should include a failed render, a seek, a solve, a live pick and a 3D draw.
- No sales census, product parity, binary compatibility or measured performance is implied.

## 2 Inventory check

### Evidence and unit of comparison

Read the [inventory](../../redesign/apps/effectcraft.tsv), its [selection notes](../../redesign/apps/effectcraft.md),
the [older 100](../../AE-PLUGINS.md), [audit](../research/effectcraft-audit.md) and
[hard cases](../research/requirements.md). The H-series is in Part 4 of this copy. Part 5 adds cross-app cases.
Retest H01–H11 against the current registry. In particular the former absence of author shaders, named outputs,
frame viewers and checkpointed simulation no longer describes the proposal. B01, B05, B07, B11 and B14 still
ask whether a look travels, child effects compose, inference binds, results replay and analysis can be reused.

A public discussion names Deep Glow among everyday tools [ma1][src-ma1]. A secondary tally counts mentions in 13 of 15
selected threads [ma0][src-ma0]. Both measure recommendations. Flashback Japan's sale list [bs2][src-bs2] is a narrower
commercial signal. It puts Deep Glow 2 first, Red Giant Complete second, RSMB eighth and Sapphire ninth. A product
appearing across those sources deserves a full test even when a suite has more rows.
The aescripts listing for Quick Depth 3 [ds0][src-ds0] advertises local temporal depth. That category is missing from
EC.
No audited worldwide sales, installed-seat counts or representative survey turned up.

| Inventory decision | Reason and evidence |
|---|---|
| Split EC031 | Particular has births and lifetimes [pg0][src-pg0]. Form can evaluate a mapped lattice and extract five audio bands [fo2][src-fo2] [tg2][src-tg2]. They fail different tests. |
| Split EC035 | A screen-colour picker and a classifier trained by correction strokes require different UI and persistence [ke1][src-ke1] [pr0][src-pr0]. |
| Add AutoFill 2 and Trapcode 3D Stroke | Text coverage, connectivity and path length drive the animation [au0][src-au0] [sh0][src-sh0]. The text automation rows cannot stand in for either. |
| Add Depth Scanner 2 and a second temporal model fixture | Test relative depth, sequence continuity and model budgets [dp0][src-dp0] [ds0][src-ds0]. |
| Add a detail-preserving upscale row | The host reference tests scale, fit and edge behaviour in a saved effect [dz0][src-dz0]. Keep neural enlargement as a separate stress case. |
| Expand EC048 and EC047 | Explicit Z sorting and tracking direction [rs0][src-rs0], embedded sound retiming [tw0][src-tw0]. The inventory's original descriptions omit them. |
| Keep EC057 as historical | Adobe acquired SkyBox in 2017 with an integration plan [sk1][src-sk1]. Do not count it as an independent current seller. |
| Keep EC027 as a bundled baseline | EC026 already covers the external tracker. EC029, 039 and 062 are adjacent stress cases. |
| Reweight the sample | EC002–024 are modules inside EC001. A suite earns one verdict here. Avoid extrapolating coverage percentages to installed seats. |

### Reading a build sheet

The following shorthand is normative for **every** sheet. A short chapter reference applies to the matching
operation on that sheet. Section numbers are local to the linked chapter. D numbers are [lead
decisions](../decisions.md).
Bracketed lower-case codes key the dated pages in §9. P numbers identify products, never inventory rows.

| Reference | What the sheet inherits |
|---|---|
| K [Kinds](../kinds.md) §§1.5–1.7, 2.1–2.2, 3.2 | Bind required extensions and limits per slot. All raster entries are v1. No host calls during plan or compute. Resolve the declared inputs before dispatch. |
| E [EffectCraft](../apps/effectcraft.md) §§2–4 | L1 effect on a layer after masks, generator in New Layer before masks, transition on a paired overlap, colour transform in working space. L2 for session entries. |
| C [Compute](../compute.md) §§2–4, 5, 7, 9–13 | Graph names host operations, Shader means validated WGSL, Kernel means tiled Wasm or bounded CPU work. Jobs run session code under K §2.10. Native is never presumed. |
| U [UI](../ui.md) §§2, 3.5, 4–6, 8 and K §§2.7–2.10 | Effect Controls, tagged values, keys, host handles by default. A page means `ui.page` in `workspace` unless marked dialog. A panel means `ui.panel` in Window. A command goes in the menu or palette. |
| D [Document API](../document-api.md) §§2–5, 7, 9–10 | “None” means only resolved inputs. Common means one snapshot and checked transaction. Family names identify level two. A panel or job may use these, a Processor cannot. |
| A [Permissions](../permissions.md) §§1–4, 9, 13 | R = `document.read` for selected fields, E = `document.edit` on named targets, M = `media.read` on bound channels/time/region, F = `files` via picker. Split grants by operation. No grant for the ordinary bound input, halo, declared own time window or host parameter editing. |
| S [Persistence](../persistence.md) §§2–6, 8–9, 12 | Save the exact binding, stable parameter IDs, values, keys and resource identities. “Data” is D32 versioned placement data written with E, at most 16 MiB. A cache or simulation checkpoint is disposable. |
| Missing | S §4 prefers a matching rendition. Otherwise show badged input for effects, bounds with empty pixels for generators, a hard cut for transitions and identity for colour. Final delivery needs exact covered output with warning or stops. Committed native keys and masks survive. |

“Reads” describes the workflow evidenced, including optional paths. Where no extra dependency is identified,
assume only the stated inputs for the proposed test. Hidden reads, internal state layouts and exact missing-product
behaviour are unverified. “Save” below specifies our minimum durable representation. UI mappings are proposals.
Adobe reports a warning and Missing labels on unloaded effects [ap2][src-ap2]. A paid or bundled product's account rules
are separate from permission to read media. In the proposed ports no render makes an account
request. An unknown licence exchange stays unknown. Section 6 treats online activation as a separate adoption gate.

Maxon's Windows compatibility page [rg1][src-rg1] starts at 4 GB VRAM for supported NVIDIA cards or discrete
Intel/AMD with OpenCL. This suite-wide floor is the “Windows baseline” in the Red Giant sheets, including
Particular, Form, Universe, Looks, Primatte, Lens Distortion Matcher and 3D Stroke. The Maxon App manages
active subscriptions [z21][src-z21]. It is separate from the proposed host. Network behaviour per frame is unknown.

### Size convention

4K means 3840 × 2160 and 8K means 7680 × 4320. Numbers below are **calculated design inputs**, never measured
vendor usage. A sheet's shorthand describes a naive full-frame working set before reuse, alignment, halos, caches,
decoder, application, preview copies, weights or concurrency. A tiled implementation need not keep it resident.

| Symbol | Bytes per pixel | 4K MiB | 8K MiB |
|---|---:|---:|---:|
| I, linear premultiplied RGBA32F | 16 | 126.56 | 506.25 |
| V, XY or one ID/coverage pair | 8 | 63.28 | 253.13 |
| Z, one scalar or ID plane | 4 | 31.64 | 126.56 |
| 2I, source and destination | 32 | 253.13 | 1,012.50 |
| 3I, two endpoints and destination | 48 | 379.69 | 1,518.75 |
| 6I, radius two plus output | 96 | 759.38 | 3,037.50 |

Use width × height × bytes / 1,048,576. Each full colour plane costs four times as much at 8K.
C §§3, 5, 7 limit a guest span to 64 MiB, an instance to 128 MiB, new device allocations to 256 MiB per
placement step by default, each storage array to 64 MiB and input texels to 268,435,456 per step.
Nine 8K input frames alone exceed that last ceiling. Splitting work into tiles cannot clear a cumulative limit.
A 4K or 8K vendor-specific peak was unavailable for every product unless expressly given. Published system
requirements below are machine recommendations or minima. They cannot be subtracted to infer plugin allocations.

## 3 Teardowns

Buildable covers the tested behaviour inside declared limits. A named loss leaves a useful subset. Blocked
means the central action has no substantiated end-to-end path. Unknown model compatibility fails this test.
A vendor could supply a smaller independently trained model. Its quality and fit would need a fresh verdict.

### P01 · Trapcode Particular · EC031

**Anatomy**

- Build an emitter in Designer, assign a sprite, add wind or flocking, then preview and commit. Several systems can
  coexist. A preview orbit must not move the composition camera [pa0][src-pa0] [pa1][src-pa1] [ps1][src-ps1].
- Select a light or layer emitter. Brightness can drive speed and direction. Choose whether each birth keeps its
  original sample or resamples the moving picture [pg0][src-pg0] [pg2][src-pg2].

**Needs**

- Set pre-run and simulation samples. Freeze or reverse the effect clock. A mid-shot seek still needs earlier births,
  forces, deaths and collision outcomes [ps0][src-ps0].
- Reads include sampled transforms, lights, camera, emitter pixels and layer maps. Sprite sources include MOV, PNG and
  PSD. Writes a particle image. Maxon licensing [z21][src-z21].
- Budget I + Z plus live particles, atlases and checkpoints. One million illustrative 64-byte records occupy 61.04 MiB
  before sorting or a second state. Windows baseline [rg1][src-rg1].

**Build sheet**

- K §2.2 `raster.generator` or `raster.effect` with `feedback@1`, `temporal@1`, `scene@1`, `layers@1`, `geometry@1`,
  `gpu-compute@1` and `draw@1`. Require `outputs@1` only for a separate depth result.
- C §§4–7 Graph particles and sprites for drag. Kernel or Shader for neighbours. Checkpoint birth attributes, age and
  RNG counters. Sample fractional shutter views without advancing.
- U §§3.5,8 `ui.page` workspace with Preview, point controls and `asset.preset` blocks. D common plus scene, R for
  lights, M for maps, E for system data and F for outside sprites. Save emitter links, curves and seed. Missing
  generator is empty, missing effect shows input.

**Verdict** · **Buildable with a named loss.** Bounded emitters and replay fit. Dense fluid and flock interactions lack
a scalable, qualified neighbourhood pass. A host checkpoint alone cannot solve those interactions. G-AER-02.

### P02 · Trapcode Form · Add, formerly folded into EC031

**Anatomy**

- Start from a grid, sphere or imported model. Displace points with a grayscale layer and vary colour, scale and
  dispersion. Move the result relative to the AE camera [fo2][src-fo2] [f20][src-f20].
- Choose a sound layer, define up to five frequency bands and extract loudness to animation. Scrub after extraction.
  Replace the source and repeat extraction [tg2][src-tg2].

**Needs**

- Reads a current map and camera, optional light for shading, model vertices at the requested time and an analysis span
  of audio. Writes particle imagery and potentially keys.
- A model can be OBJ or C4D, static or sequential [f20][src-f20]. Preserve the frame index and topology per sample.
  Windows GPU minimum and subscription manager [rg1][src-rg1] [z21][src-z21].
- Budget I + Z and point tables. A lattice evaluated from current inputs needs no history. A moving sequence can change
  vertex count without changing image dimensions.

**Build sheet**

- K §2.2 `raster.generator` with `geometry@1`, `layers@1`, `scene@1` and `draw@1`. C §§4–5 Kernel transforms the grid.
  Shader shades instances. Graph sprites handles a flat field.
- D §§7.1,7.7,10 job reads audio with M, does band analysis and stages keys with R E. F for chosen sequences. Avoid
  pretending that audio sidechain is a raster extension.
- U §§2,3.5 `ui.page` workspace with Preview and curve rows. Save grid settings, map links, extracted keys and model
  reference. Missing source shows generator bounds.

**Verdict** · **Buildable with a named loss.** Static OBJ and extracted controls fit. No negotiated animated mesh
sequence resolver or C4D decode. A series of unrelated file picks cannot guarantee headless frame selection. G-AER-03.

### P03 · Video Copilot Element 3D · EC041

**Anatomy**

- Assign a text or mask layer, open Scene Setup, extrude it or choose a model. Change bevels, textures and materials,
  group objects, then animate copies in the host [e30][src-e30] [eo2][src-eo2].
- The older manual describes static environment maps and an animated layer override. V2 adds shadows, occlusion and
  dynamic reflection maps [e30][src-e30] [e20][src-e20]. Use the later feature statement.

**Needs**

- Read current camera, lighting, shape contours, model, normals, UVs, texture and environment samples [v30][src-v30]
  [e41][src-e41]. The plugin renders its private scene into layer pixels.
- Budget I + Z per main view plus geometry, material maps, shadow and reflection views. Six 2048² RGBA16F faces alone
  cost 192 MiB. Texture pressure matters [e31][src-e31]. Account installation [v20][src-v20].
- Depth precision, per-material blend order and transforms under nested composition matter. A geometry picker does not
  by itself preview the final shading.

**Build sheet**

- K §§2.2,3.2 `raster.generator` with `geometry@1`, `scene@1`, `layers@1`, `draw@1`, `gpu-compute@1` and optional
  `outputs@1`. C §§4–5 Kernel tessellates, Shader instances and shades. Keep depth separate.
- D §§7.4,7.9,10 R E F for chosen models and scene edits, M for texture layers. Save scene data plus managed mesh and
  texture references. Missing generator shows bounds.
- U §§3.5,8 `ui.page` workspace with Viewer3d for picks and Preview for the actual material. Use projected handles. EC
  does not advertise `view3d@1`. No direct device or private window.

**Verdict** · **Buildable with a named loss.** Small supplied meshes fit. Full scenes with large material sets and many
reflection views lack a qualified path. `asset.model` is reserved for inference in K §2.13. G-AER-02, G-AER-03.

### P04 · Video Copilot Optical Flares · EC042

**Anatomy**

- Choose a preset, edit individual lens elements and their response to the frame edge. Drag the source or select AE
  lights. Add a custom texture and preview the result [op0][src-op0].
- A foreground object can obscure the flare by alpha or luminance. A bright region in footage can drive emission.
  Compare with the texture animated and a light moving off screen.

**Needs**

- Read current light positions and intensity, view projection, selected occluder and texture layers, or a current
  bright-pixel map. No solve or previous-frame dependency identified.
- Outputs up to 32 bpc imagery. GPU use is optional [op0][src-op0]. Budget 2I + Z for composite and visibility plus
  texture atlas. Account-generated licence file documented on Mac [pp0][src-pp0].
- Keep flare design separate from scene bindings so a reusable preset can prompt for a new source. An empty hotspot list
  should produce no new light.

**Build sheet**

- K §2.2 `raster.effect` with `scene@1`, `layers@1` and `interact@1`. C §§3–5 Graph threshold, components and reduction,
  then Shader ghosts and streaks. Bound the hotspot count before drawing.
- U §§2,5,8 `ui.page` workspace with Preview. Project source and radius back through the current view. Host drag owns
  one undo. A dock is unnecessary.
- D common and scene, R for lights, M for selected peers, E for the ordered lens data. Save texture links and trigger
  curves. On missing effect show the plate.

**Verdict** · **Buildable.** A finite lens stack and scene-driven occlusion have a complete route. Check that cancelling
a half-resolution drag restores the exact source and that transparent occluders do nothing.

### P05 · Video Copilot Saber · EC043

**Anatomy**

- Begin with two endpoints or switch the contour to a mask or live text. Pick a style, tune glow and distortion and
  animate the visible length [sa1][src-sa1]. Composite the beam over the plate.
- Changing source text or reshaping a hole must invalidate the luminous outline. A blur of the filled glyph cannot
  distinguish a stroke drawn along that hole.

**Needs**

- Read current contours and transforms or explicit points, time, seed and optionally source pixels. No tracked history,
  camera or light set is needed in the tested mode.
- Output emissive pixels and alpha. Budget 2I + Z for distance plus blur levels. The free release lists 50 presets
  [sa1][src-sa1]. No account exchange established.
- Test thin contours, a ligature with a counter, empty text, reversed paths and a negative padded origin. Preserve light
  outside the original mask.

**Build sheet**

- K §2.2 `raster.effect` with `geometry@1`, optional `layers@1` for a referenced layer. C §§2–4,16 Kernel trims paths by
  arc length, Graph path_mask, distance, fractal, blur and add_light.
- U §2.9 declarative endpoint handles, native mask editing and `asset.preset`. No custom workspace. D none for own
  geometry. R on external text or paths, M only if sampling peer pixels.
- Save stable path or glyph source bindings, trim keys, seed and colour parameters. Missing effect leaves badged source.
  Do not serialize sampled outlines as the authoritative text.

**Verdict** · **Buildable.** The host can supply evaluated glyphs and masks. The archived Plasma Beam is a useful
two-point and mask fixture, with live text still to prove.

### P06 · Boris FX Sapphire · EC001, builder and transition

**Anatomy**

- Apply the effect builder or transition builder. Open its editor, wire nodes, connect an optional mask, publish
  selected controls, preview motion and save a reusable preset [sb1][src-sb1] [sp2][src-sp2].
- An editable graph has separate source and mask dependencies. A transition starts from the current foreground and
  finishes on the chosen background [sp2][src-sp2]. Other modules can require history.

**Needs**

- Return a composite or a transition. Preserve connections, parameter exposure and animated values through preset
  changes. A still preview is available under playback memory pressure [sb1][src-sb1].
- Read current endpoints, paths or masks, child-declared times and prior state for feedback. Subject extraction is a
  separate analysis case, EC024 [ms1][src-ms1]. No universal camera dependency.
- Budget 3I plus child intermediates. CPU rendering is supported without a GPU. Recommended system memory starts at 8
  GB. Node-locked, floating and subscription options exist [sr1][src-sr1].

**Build sheet**

- K §§2.2,3.2 `raster.effect` and `raster.transition` with `nest@1`. Add `layers@1`, `temporal@1` and effect-only
  `feedback@1` when used. C §§3–7 Graph and Shader per child. K §2.10 job with `inference@1` and `asset.model` for
  masking.
- U §§3.5,8 `ui.page` workspace, NodeGraph and Preview, `asset.preset`. D common R E to edit child graph data, M for
  extra imagery and E for mask data. Keep per-child fallback and block an invalid final dependency.
- Pair adjacent layers under E §4. Save source bindings, child identities, edge order and published paths. Missing
  effect shows input, transition cuts. A fixed suite can flatten known graphs.

**Verdict** · **Buildable with a named loss.** Basic effects fit. Arbitrary republishing of animated child controls
lacks a stable remapping contract. No assumed model coverage for the subject-mask module. G-AER-01, G-AER-05.

### P07 · Boris FX Continuum · EC025, Particle Illusion stress case

**Anatomy**

- Start with a sprite emitter preset, enter the particle editor, place the emitter and modify its trail. Link its path
  to a light, 3D layer, text or mask. Add deflection or fluid motion [bc0][src-bc0].
- The editor has its own stage and camera controls. Mocha tracking and masking can move the effect relative to footage.
  Render the particles into the host composite [bc0][src-bc0].

**Needs**

- Read earlier emitter, force and obstruction values, camera and path samples, sprite or model assets and current plate.
  A tracked path can be solved separately over a clip.
- Budget 2I + Z and state per live sprite, with additional field grids for fluids. Continuum warns that 4K or larger
  clips can trigger CPU fallback [qm1][src-qm1]. Activation [bb2][src-bb2].
- Do not infer that all suite filters simulate particles. Keying, repair and transitions exercise other slots. Preserve
  the chosen emitter and path binding independently of cached frames.

**Build sheet**

- K §§2.2,2.10 `raster.effect` or `raster.generator` with `feedback@1`, `scene@1`, `geometry@1`, `layers@1` and
  `draw@1`. C §§4–7 Graph sprites, Kernel integration and Shader meshes. Separate `raster.transition` for wipes.
- U §§3.5,8 `ui.page` workspace with Preview, path handles and `asset.preset`. D motion and scene, R E for edited
  emitter data, M for tracking job or extra images. F for chosen sprites.
- Persist seed, curves, collisions and any committed track. Missing effect leaves source. Missing generator shows
  bounds. Replay once per simulation step, even when several views ask.

**Verdict** · **Buildable with a named loss.** Basic sprite systems fit. Dense fluid interaction has the same neighbour
and state cost as Particular. A suite-wide L1 rating misses the separate editor and tracking job. G-AER-02.

### P08 · Red Giant Universe · EC032

**Anatomy**

- For Glitch Transition, apply to the outgoing layer, select the other picture and key the mix. Browse Dashboard
  presets, change the seed or corruption amount and save a variation [un0][src-un0].
- The related single-input Glitch stylises compressed-video failures. The vendor cautions about text and shape layers
  [un1][src-un1]. Use a rasterized title as a separate test.

**Needs**

- Reads the two current endpoints, exact mix, seed and time. The single-input version needs only its plate. No decoded
  bitstream, private 3D scene or motion solve is evidenced.
- Writes a transition or a damaged frame. Budget 3I for the pair plus any displacement. Windows GPU baseline and licence
  manager [rg1][src-rg1] [z21][src-z21]. No per-filter timing claim.
- Test paired layers with a third unrelated layer. A displaced crop must sample the same source as a full render. Keep
  both exact endpoint identities.

**Build sheet**

- K §2.2 `raster.transition` for an adjacent pair. For arbitrary independent B use `raster.effect` with `layers@1`, M
  and explicit mix. C §§2,4–5 Graph warp and Shader block offsets.
- K §§2.8,2.13 `ui.panel` in Window with `asset.preset` and Preview. U §§2,3.4–3.5 gallery and seed field. No custom
  viewport controls. D none for direct placement, common R E for applying from browser.
- Save mix keys, seed, clip references and chosen style. Missing pair falls to hard cut, single plate to input. Avoid
  accidental double composition of the second layer.

**Verdict** · **Buildable.** The two documented glitch workflows fit. This verdict does not certify every Universe
module or require arbitrary layers to be valid transition pairs.

### P09 · Magic Bullet Looks · EC033

**Anatomy**

- Enter the designer from the effect, hover looks, choose a starting point and change the left-to-right tool chain.
  Check the scope pane and accept the grade [lo1][src-lo1] [lo2][src-lo2] [ml1][src-ml1].
- A user must see the same transform in the editor and stack. Reordering two nonlinear operations changes the result. An
  exposure adjustment before clipping is different from one after it.

**Needs**

- Read the current tagged image and its colour interpretation. A scope needs the relevant preview samples. No extra comp
  layer, prior frame, scene or original camera file is assumed.
- Write graded pixels. Save ordered tools and values plus any chosen LUT identity. Budget 2I and scope reductions plus
  spatial intermediates. Maxon installation and Windows baseline [z21][src-z21] [rg1][src-rg1].
- Separate display conversion from the creative transform. Test negative linear values, transparent edges and superwhite
  highlights with the same preset in two hosts.

**Build sheet**

- K §2.2 `color.transform` for pixel-only grading or `raster.effect` for spatial work. C §4 Graph colour_space, lut3d
  and tone_map. `nest@1` only when independently addressable tools are required.
- U §§3.5,4.6,8 `ui.page` workspace with Preview, ordered controls and `taps@1` for scopes with M. D common R E for
  chain data. F for optional external LUT. K §2.13 `asset.lut`.
- Save parameter bindings and exact tool order. Missing colour transform falls to identity. A private fixed tool list
  can compile directly to a Graph without nested plugins.

**Verdict** · **Buildable.** The documented internal chain fits. Use a fixed tool vocabulary and keep the ordered stack
as data. Publishing external child controls is a separate builder requirement in P06.

### P10 · Deep Glow 2 · EC055

**Anatomy**

- Choose a threshold and roll-off, tune the radius, then choose an exponential falloff or an image-defined iris. Adjust
  channel separation, tone mapping and quality [de0][src-de0] [de1][src-de1].
- Use a second layer as lens dirt. Change the content of that layer without changing the glow source. A cached result
  must change even when the old and new images share dimensions.

**Needs**

- Reads current linear highlights, optional iris and dirt layer samples at the same time. No earlier pixels, camera or
  light list required for this test. Outputs light and coverage.
- Budget 2I plus downsampled levels. An ideal half-size pyramid below the base adds about I/3 per chain. FFT padding for
  a large iris can cost more. GPU acceleration documented [de0][src-de0] [bs2][src-bs2].
- The sale listing establishes a commercial release [bs2][src-bs2]. Activation transport unknown. Keep HDR energy
  distinct from the matte, especially where the original alpha is zero.

**Build sheet**

- K §2.2 `raster.effect`, `layers@1` and M for user images. C §§2,4,16 Graph brightness_curve, mips, blur,
  frequency_convolve, add_light. Use tiled convolution when full padding exceeds admission.
- U §§2.2–2.9 sliders, gradient, choice and layer fields. No private workspace or custom handle required. D none. Save
  quality mode, radius, tint and texture references.
- Missing effect leaves its plate. Model short and long reaches separately. An off-frame source can contribute light to
  a visible crop and must enter its dependency set.

**Verdict** · **Buildable.** There is a path for the tested float glow and finite iris. Compare tiled and full output
around a single bright pixel before claiming any match to a commercial falloff.

### P11 · RE:Vision Twixtor Pro · EC047

**Anatomy**

- Set a speed or remapped time. Inspect overlaps, add point or spline guidance, and supply or export vectors if needed.
  V8 includes a neural estimator [tw2][src-tw2].
- The AE release notes for 8.3 describe retiming embedded sound [tw0][src-tw0]. Do not infer that the Premiere-specific
  speed editor is also an AE window.

**Needs**

- Reads source brackets at the mapped instant, field order, alpha, optional matte, guide positions at both times or an
  external vector pass. No camera required. Returns a new picture and optionally motion.
- GPU processing is documented [tw2][src-tw2]. Budget 3I + 2V plus confidence and flow pyramids. Key-based offline
  activation uses another machine to exchange files [t21][src-t21].
- A speed ramp may request a point far from the playhead. A hold needs one source. Reverse must swap the appropriate
  vector direction. An unmarked scene cut must not reuse history.

**Build sheet**

- K §2.2 `raster.effect` with `temporal@1`, `geometry@1`, `aux-channels@1`, `layers@1` and `outputs@1`. C §§2–4 Graph
  flow in each direction, frame_blend, custom Kernel for guide constraints.
- U §§2,5 `interact@1` for guide points. D motion R for external paths, M for peer mattes. Save clock curve, field
  policy and guide links. Missing effect shows unretimed input.
- Optional `inference@1` with `asset.model` must pass C §9. A distinct `audio.effect` does not make the visual placement
  and its embedded audio share a sample-accurate retime map.

**Verdict** · **Buildable with a named loss.** Local guided interpolation fits. Wide source excursions, a qualified
neural flow model and coupled sound retiming remain unproved or outside the contract. G-AER-01, G-AER-04, G-AER-10.

### P12 · RE:Vision ReelSmart Motion Blur Pro · EC048

**Anatomy**

- Choose image-derived blur or supply a 3D vector pass. Separate foreground and background with a matte, adjust tracking
  points and inspect fast crossing edges [r21][src-r21].
- V7 adds a previous/next tracking choice and depth ordering for the vector variant [rs0][src-rs0]. A zero vector and an
  invalid vector must yield distinguishable diagnostics.

**Needs**

- Automatic mode reads the current image and the chosen neighbour. Vector mode can use a current XY plane, Z and
  validity without estimating motion. Optional peer matte and guide keys.
- Writes integrated pixels. GPU supported [r21][src-r21]. Budget 2I + V + Z for supplied vectors, add I and a pyramid
  for estimation. Key-based offline flow [t21][src-t21]. No camera solve.
- Keep vector coordinate system, interval, direction, shutter and pixel aspect explicit. An RGB visualization is
  unsuitable as a displacement field without a decoding rule.

**Build sheet**

- K §2.2 `raster.effect` with `temporal@1`, `aux-channels@1` and optional `layers@1`. C §§2,4 Graph motion_vectors, flow
  and motion_blur. Shader compares depth per tap where Graph lacks Z.
- U §§2,5 `interact@1` for point guidance. D none using native keyed points. M only for a selected extra vector, depth
  or matte layer. Save source interpretation and amount.
- Fallback to badged input. Refuse an absent required external vector pass. Never silently switch a saved
  external-vector job to an estimated one.

**Verdict** · **Buildable.** Both finite modes have a route. Test known displacement through a half-resolution crop,
opposite signs on two moving layers and an occlusion where a near edge hides a far streak.

### P13 · Neat Video Reduce Noise · EC059

**Anatomy**

- Choose a noisy representative frame. Select a uniform patch, build the profile, then switch to the preview and change
  the temporal radius. Apply to return to the host [ne2][src-ne2].
- Store the noise description separately from filtering preferences so another shot can reuse a setting without assuming
  identical sensor noise [av0][src-av0]. Demo restrictions are distinct from missing media.

**Needs**

- Read a picked patch during setup and earlier and later frames in the stack during rendering. Radius two is the current
  picture and two on each side [n61][src-n61]. No other layer or scene needed.
- Output filtered pixels. Budget 6I plus detail and motion bands at radius two. For AE on Windows [ns1][src-ns1]
  recommends 24 GB RAM and 8 GB VRAM at 4K, 96 and 24 GB at 8K.
- Minimums there are 12/4 and 48/8 GB. Apple silicon recommendations are 32 and 128 GB unified [ns1][src-ns1]. CPU and
  optional GPU support do not establish actual peaks. Licence settings [n20][src-n20].

**Build sheet**

- K §§2.2,2.10 `raster.effect` with `temporal@1`. C §§4,7 Graph statistics, flow, FFT and bilateral plus Kernel
  frequency shrinkage. Clip edge treatment must be explicit.
- U §§3.5,8 `ui.page` dialog with Preview and selection rectangle. D §§5,10 common job M for the patch and E to commit
  profile data. R when inspecting the source, F to exchange presets.
- Store sampled profile, acquisition context and filter controls, discard intermediate spectra. Missing effect shows
  noisy input. Test a changed radius after reopening and cancel during profiling.

**Verdict** · **Buildable with a named loss.** Five-frame processing fits the texel count at 8K. A nine-frame 8K test
crosses it. Exclude wider high-resolution windows until a staged reduction is specified. No vendor radius maximum
assumed. G-AER-04.

### P14 · Boris FX Mocha Pro as an effect · EC026

**Anatomy**

- Launch from the effect, draw an enclosing spline and track across a range. Correct drift and key shapes. Save and
  close. The project stays in the host effect [mg0][src-mg0].
- Return a matte or stabilised view, warp an insert layer, or solve a mesh. An insert can come from a file sequence or
  timeline. Removal can require other clean frames [mg0][src-mg0] [mo0][src-mo0] [mz2][src-mz2].

**Needs**

- Reads analysis frames in either direction, spline and occlusion order, surface coordinates, lens settings, optional
  clean plates and insert timing. A camera solve can become native scene data [w20][src-w20].
- Budget 3I + V plus pyramid and track tables. Mocha Pro 2025 lists 16 GB or more RAM [w21][src-w21]. ML has separate
  GPU requirements [w20][src-w20]. Node-locked activation [bb2][src-bb2].
- Planar transforms are small. A deforming surface needs persistent vertex correspondence, topology and corrections. A
  recomputable cache must never be the only copy of hand work.

**Build sheet**

- K §§2.7–2.10 `ui.page` workspace with FrameViewer, `tool.pointer` splines, job and command. D §§5,7.1,7.4,7.9,10 R M E
  for solve and baking pins, shapes or camera. F for picked plates.
- K §2.2 `raster.effect` with `layers@1`, `outputs@1` and `temporal@1` for removal. C §§4,7 Kernel solve, Graph
  transform and warp. C §9 `inference@1` with `asset.model` on job only for admitted ML assistance.
- Save ordered shapes, tracks, lens and insert bindings as data. Missing effect shows source. Baked masks survive.
  Delete the tracked layer before job completion and require zero writes.

**Verdict** · **Buildable with a named loss.** Short planar inserts fit. Large editable solves, durable source validity
and remote-in-time removal frames need more. No promise of automatic subject extraction for arbitrary vendor models.
G-AER-01, G-AER-04, G-AER-06, G-AER-07.

### P15 · Keylight-class screen key · Add, comparison for EC035

**Anatomy**

- Pick the backing colour. Inspect the screen matte and adjust gain and clip points. Use inside and outside protection
  masks. Return to the composite [k21][src-k21] [ke1][src-ke1].
- Review the matte before downstream edge cleaning and spill suppression. Adobe documents that order [ke1][src-ke1].
  Those effects need not be folded into the keyer.

**Needs**

- Read current plate and alpha, sampled colour and optional mask coverage. A background underneath is a compositing
  input to the host. No previous or future frame or camera is required.
- Return foreground and alpha, diagnostic monochrome views and optionally an independently bound matte. Budget 2I + Z
  with separate coverage. Bundled in AE [ke1][src-ke1]. Backend unverified.
- Neutral or transparent picks need an explicit unchanged result. A hard foreground core and a partly covered hair
  should not be clipped to the same value.

**Build sheet**

- K §2.2 `raster.effect` with `geometry@1` and `outputs@1`. C §§2,4 Graph screen_key, matte_levels, mask and despill,
  Kernel for the classifier or edge model.
- U §§2.2,2.9 host colour eyedropper, diagnostic choice and native path controls. D none for own masks and generated
  parameters. R for an external path if enabled.
- Store tagged colour and key settings. Missing key shows badged original plate. A bound matte consumer needs the exact
  matte rendition.

**Verdict** · **Buildable.** A screen key with editable holds and despill fits. No claim of numerical equivalence to
Keylight. Compare the matte consumed downstream with the diagnostic output before display.

### P16 · Red Giant Primatte Keyer · EC035

**Anatomy**

- Try automatic background detection. For a supervised result choose backing samples, clean remaining background,
  restore foreground, then sample reflected spill [pr0][src-pr0].
- The user can click or drag across several pixels. A correction class and a new screen colour are different edits. Undo
  one stroke without resetting previous examples.

**Needs**

- Read the current original image at selected coordinates, a distribution for automatic classification and current
  alpha. The replacement background may sit beneath. No temporal or scene dependency found.
- Write the recovered foreground and a diagnostic matte. Budget 2I + Z and a bounded table of colour samples. Maxon
  management [z21][src-z21] and GPU baseline [rg1][src-rg1].
- Do not take samples from the displayed, already despilled result. Anchor them to the inspected input stage and
  revision. A transient preview must not train the next stroke.

**Build sheet**

- K §§2.2,2.9 `raster.effect` with `outputs@1` and `tool.pointer` for classified strokes. C §§3–4,7 Graph histogram and
  despill, Kernel or Shader for a fitted colour volume.
- U §5 tool strip and compositing viewer. D §§5,10 common M for session pixel reads and E for committed classifier data.
  R for target inspection. No separate editor window needed.
- Persist the sample classes or fitted coefficients, version and diagnostic mode. Missing key shows source. A cancelled
  stroke contributes zero samples.

**Verdict** · **Buildable.** The correction loop fits using a bounded original-image sample request. The existing
single-colour picker alone would lose the ordered foreground and spill corrections.

### P17 · Rowbyte Plexus · EC053

**Anatomy**

- Create geometry from layers, paths or OBJ files. Add effectors and arrange point, line or facet renderers in the
  object panel. Modify the camera and shutter [pl0][src-pl0] [pl2][src-pl2] [la1][src-la1].
- A sound effector can sample a waveform and drive vertex attributes [la1][src-la1]. A depth image can reject fragments
  behind other objects. File sequences supply changing geometry [pl2][src-pl2].

**Needs**

- Read current geometry and map inputs at shutter times, camera, optional audio samples and external depth. Connectivity
  depends on positions, even when the point count stays fixed.
- Writes a projected network with depth of field. OpenGL acceleration is documented for that blur [pl2][src-pl2]. Budget
  I + Z, vertices, candidate neighbours and visible edges. Serial or watermark [pl0][src-pl0].
- For 10,000 points there are 49,995,000 distinct unordered pairs. Build spatial bins and cap output explicitly. A
  complete all-pairs edge list is not a safe default.

**Build sheet**

- K §2.2 `raster.generator` with `geometry@1`, `scene@1`, `aux-channels@1`, `layers@1`, `temporal@1`, `gpu-compute@1`
  and `draw@1`. C §§4–7 Kernel adjacency and Shader projected triangles.
- K §2.8 `ui.panel` in Window for the object list and Preview. D vector, scene and audio R M E, F for OBJ. Save ordered
  object data, shutter mode and references. Missing generator is empty.
- A job can bake waveform keys. Static linked modules can use native tracks. Neither recreates a live audio port and
  arbitrarily added keyed effectors on one editable graph.

**Verdict** · **Buildable with a named loss.** Small static networks fit. Timed OBJ streams, live sound, republished
controls and dense adjacency need contracts beyond the basic mesh draw. G-AER-02, G-AER-03, G-AER-05, G-AER-09.

### P18 · Superluminal Stardust · EC054

**Anatomy**

- Wire emitter, particle, field, model and renderer nodes. Choose light, text or mask sources, connect a collision
  setup, enable simulation and scrub backward [st0][src-st0].
- Automatic cache regeneration can revisit earlier frames. A separate volume cache has a frozen mode. Volumes can be
  generated from particles or read from VDB [st0][src-st0] [st1][src-st1].

**Needs**

- Read graph connections, historical seeds and forces, mesh and footage sources, lights, transforms and view samples.
  Write a composited image. Keep simulations and volume derivations separate.
- The guide describes CPU and GPU options for some particles and cache folders beside projects [st0][src-st0]. Budget I
  + Z and particle tables. One dense 512³ f32 channel alone is 512 MiB.
- OBJ and image references can accompany presets [st0][src-st0]. Licence exchange unknown. A frozen volume is an
  authored dependency if it intentionally ignores later source changes.

**Build sheet**

- K §§2.2,2.8 `raster.generator` with `feedback@1`, `geometry@1`, `scene@1`, `layers@1`, `gpu-compute@1` and `draw@1`. C
  §§4–7 Kernel solver, Graph sprites, Shader material.
- U §§3.5,8 `ui.panel` in Window with NodeGraph, Preview and Viewer3d. D common and scene R M E, F for selected assets.
  Save topology, exposed parameters and resource identities.
- C §§7,10 checkpoint only completed steps. S §8 explicit Freeze for final pictures. An intermediate frozen volume needs
  its own validated format. Missing generator shows bounds.

**Verdict** · **Buildable with a named loss.** Bounded sprite graphs fit. Large simulations, editable module bindings,
animated assets and sparse volume interchange do not. No writable project-adjacent cache is necessary. G-AER-02,
G-AER-03, G-AER-05, G-AER-11.

### P19 · Motion Boutique Newton 4 · EC065

**Anatomy**

- Choose the composition command. Set rigid-body types, friction and gravity, connect joints and run an interactive
  preview. Send the simulation back as standard AE keys [nw0][src-nw0].
- Kinematic and hybrid bodies depend on evaluated animation. A handoff at the last key changes the subsequent
  simulation. Optional contacts can also become keyed values [nw0][src-nw0].

**Needs**

- Read the selected composition's 2D layers, masks, text and shape outlines, transforms over time and initial body
  settings. No video frames, depth or lights in this contour workflow.
- Output native motion. The guide identifies an OpenGL preview [nw0][src-nw0]. Solver state scales with bodies, contacts
  and constraints. A 4K or 8K full-colour simulation buffer is unnecessary.
- Keep the setup separately from results to allow another solve. Registration details unverified. Missing command leaves
  applied keys available, including on machines without the simulator.

**Build sheet**

- K §§2.7–2.10 command with `preview@1`, `ui.page` workspace and job. D §§5,7.1,7.4–7.5 motion, vector and text with R
  E. Read evaluated transforms before staging edits.
- CPU solver in bounded job units. U §§3.5,4,8 use a diagram for joints, host preview for transformed layers and Cancel.
  No live raster entry, Native tier or independent swapchain.
- S §10 keep setup in bounded document data where offered. Group keys per curve, check 1,000-step and 8 MiB draft
  limits, commit once or leave every original untouched.

**Verdict** · **Buildable.** A moderate bake fits. Simulate beyond the selected end only by explicit range. Test a
locked body on the last write and verify no other layer changed.

### P20 · Lockdown · EC064

**Anatomy**

- Set an analysis range, track a few reliable points and refine poor ones. Interpolate, link guides and expand the mesh
  beyond its original patch. The author describes automatic and manual tools [ld0][src-ld0] [ld1][src-ld1].
- For a painted correction, set the mesh reference in the popout timeline, flatten the surface, work on it, then apply
  the inverse deformation to return the edit to the plate [ss0][src-ss0] [lb2][src-lb2]. Keep reference-frame edits
  separate from forward tracking.

**Needs**

- Read a sequence of plate images, keyed corrections, topology and reference position. Read the artwork at composition
  time. The author links a separate depth module [ld0][src-ld0].
- Write warped imagery and retain editable tracks. A track is a time series of persistent vertex IDs, positions and
  constraints. Budget 3I + V and track pages. GPU peak unknown.
- Free-mode instruction exists [ld0][src-ld0]. Entitlement checks unverified. A lost estimator should not discard
  manually placed points. A deleted insert should remain a broken reference.

**Build sheet**

- K §§2.8–2.10 `ui.page` workspace with FrameViewer and `tool.pointer` mesh edits. D §§5,7.1,7.4,10 job R M E, motion
  and vector. C §9 `inference@1` with `asset.model` only on a qualified solve.
- K §2.2 `raster.effect` with `layers@1` and `draw@1`. C §§4–5 Kernel solves correspondence, Shader draws UV triangles
  in each direction. Detect foldovers and define visibility.
- Save the reference tick, editable track data and artwork link, discard derived flow. Missing effect leaves original.
  Cancel during solve must retain the previous complete mesh.

**Verdict** · **Buildable with a named loss.** Short guided meshes fit. A dense corrected sequence needs durable pages
and source validity. Automatic model compatibility is unknown. Do not silently flatten an editable track. G-AER-01,
G-AER-06, G-AER-07.

### P21 · Blace Depth Scanner 2 · Add

**Anatomy**

- Choose a model and base resolution, infer depth, then choose raw, normalized or guided mapping. Key near and far
  control points. Inspect edge detail and flicker [dp2][src-dp2].
- The video mode processes multiple frames together. Per-frame normalization can introduce variation. Preserve
  predictions before remapping. The vendor pairs depth with blur and relighting [dp0][src-dp0].

**Needs**

- Read one frame or an undisclosed temporal set, guide positions and model assets. No physical scene camera, lights or
  sensor depth required. Write a depth image or a false-colour display.
- Processing is local. Windows lists at least 8 GB GPU memory and model restrictions on non-NVIDIA cards. Apple silicon
  lists 16 GB RAM and Sequoia or newer [dp0][src-dp0]. Commercial upgrades exist.
- Budget nI + Z plus feature tensors. Never label relative image depth in metres. Interleave an abrupt edit and a static
  near object to test temporal coherence and guide mapping.

**Build sheet**

- K §§2.2,2.13 `raster.effect` with `inference@1`, `temporal@1` and `outputs@1`, `asset.model`. C §§2,9 require a static
  supported model and explicit output space. Graph guided filtering after inference.
- U §2.9 two native point handles, sliders and model choice. D none for own window. Save digest, guides and mapping. A
  downstream depth consumer must refuse a missing plane.
- Fallback is a badged input only for the display branch. Keep invalid depth separate. An unrelated luminance conversion
  cannot stand in for the solver.

**Verdict** · **Blocked.** The requested temporally coherent model has no confirmed executable contract. Frame count,
operators and live tensor cost are unknown. A small single-image predictor would prove only transport. G-AER-01,
G-AER-04.

### P22 · fnord ProEXR Cryptomatte · EC063

**Anatomy**

- Render object or material IDs into OpenEXR, set up the passes in AE and select the effect. Click objects in the
  composition to construct a matte [ct0][src-ct0]. Multiple picks are reported [c30][src-c30].
- A blurred or partly transparent pixel can represent more than one object. The matte should retain partial coverage.
  The same interchange role appears in other compositors [cm0][src-cm0].

**Needs**

- Read current named EXR channels, their manifest and each ranked ID/weight pair. No live camera, adjacent frames or
  original scene access. The renderer already resolved lens and motion samples.
- Write coverage or isolated colour. Budget Z + rV for r ranks, plus colour when requested. Three pairs occupy 189.84
  MiB at 4K and 759.38 MiB at 8K. Processing backend unverified.
- Save channel namespace, selected identities and add/remove intent. Never interpret hash bits as linear or display
  colour. Header and channel reuse matter in sequences [ct0][src-ct0]. Activation unknown.

**Build sheet**

- K §2.2 `raster.effect` with `aux-channels@1` and `outputs@1`. C §§2,4,7 Kernel compares exact integers and accumulates
  selected weights. Graph applies the resulting matte.
- U §5 `tool.pointer` or `interact@1` and a `ui.param` selection row. D §§5,10 common R M E for named channel lookup and
  saved selection. A colour eyedropper would return the wrong type.
- Preserve selected IDs when a frame contains no match. An absent manifest differs from a valid zero coverage. Missing
  effect displays source. A missing auxiliary output blocks its consumer.

**Verdict** · **Buildable with a named loss.** Numeric mattes fit. A reliable name-aware viewer pick across EXR ranks
and parts lacks a defined manifest query. Do not require permission to read the original file just to click a pixel.
G-AER-08.

### P23 · Red Giant Lens Distortion Matcher · EC038

**Anatomy**

- Trace straight features on a distorted plate. Refine the knots, choose standard or fisheye and solve for distortion
  with or without optical centre [le0][src-le0].
- Either keep the current crop or make a larger working composition. Insert the new imagery there and apply the inverse.
  The guide warns that editing one correction requires updating its mate [le0][src-le0].

**Needs**

- Read current plate, line coordinates and grid. The solve can use line geometry alone. No required metadata from a
  physical lens, extra frames, scene or other layers.
- Write rectified pixels or a pair of nested compositions. Budget 2I + V plus any overscan. At twice the width and
  height each expanded plane has four times the samples.
- Cap requested width before allocation. Save traced constraints, coefficients, optical centre, crop and inverse
  direction. Maxon manager and Windows baseline [z21][src-z21] [rg1][src-rg1].

**Build sheet**

- K §§2.2,2.7 `raster.effect` with `interact@1` and command with `preview@1`. C §4 Graph lens and warp, Kernel or Shader
  for other radial laws. Preserve invalid inverse pixels explicitly.
- U §§5,8 line overlay and host preview. D §§5,7.1–7.2 motion and timeline R E to save line data, build the pair and
  resize via a transaction. No `extent@1` inside the saved effect.
- Retain created compositions on missing command. Missing warp shows its local input. Compare forward and inverse grid
  marks away from the undefined border. Fail a singular fit.

**Verdict** · **Buildable.** The split between solving, changing the working grid and sampling the image is sufficient.
It also supports a same-size crop when the user declines the extra compositions.

### P24 · FilmConvert Nitrate with Halation · EC060

**Anatomy**

- Select the shooting profile, install its camera pack and choose film stock. Adjust grain response by exposure and
  colour. Use the halation map to isolate highlights [fi0][src-fi0] [lf0][src-lf0] [fi2][src-fi2].
- Export a LUT for the grade if desired [lf0][src-lf0]. A single LUT cannot reproduce a spatial halo or frame-varying
  grain. Keep those components live on the picture.

**Needs**

- Read the current colour-managed plate, chosen camera profile and grain resources, neighbouring highlights and time for
  the proposed moving grain. No live scene camera or other layer.
- Write graded colour, texture and reflected highlight glow. Budget 2I + Z plus blur levels and stock tables. The add-on
  and standalone halation licences are separate [fi2][src-fi2].
- The vendor describes a camera profile download [fi0][src-fi0]. Our test uses explicitly installed local profiles.
  Account protocol and whether any network is required during rendering are unknown.

**Build sheet**

- K §§2.2,2.13 `color.transform` with `asset.lut` for colour, `raster.effect` for spatial work. C §4 Graph colour_space,
  lut3d, noise and blur plus Shader to weight grain.
- U §2 choices, response curve and preview mode. No external editor needed. D none for packaged profiles, F for an
  optional selected table or staged LUT output via command.
- Save exact profile and stock digest, response, seed and halo settings. Missing grade is identity, missing texture
  falls to source. Do not use a default camera when a profile is absent.

**Verdict** · **Buildable.** An offline paired grade and texture fit. Confirm that changing the time varies the noise
while freezing a frame preserves its grain through crop and export.

### P25 · Rowbyte Data Glitch · EC067

**Anatomy**

- Choose whole-image or strip scan, count, seed, compression quality and channels. Vary scan errors and offsets and
  compare alpha modes on antialiased type [gl0][src-gl0].
- Working in luma and chroma changes how a displaced channel looks. Apply a moving seed for a burst. Return to a fixed
  seed to reproduce a particular damaged frame.

**Needs**

- Read current pixels and alpha. A scan can affect later rows within one frame. The manual describes simulated damage.
  It supplies no evidence that this effect rewrites inter-frame codec packets.
- Write a distorted image. Budget 2I plus a small per-strip event table. AE supports float compositions. Serial
  registration removes a watermark [gl1][src-gl1]. GPU implementation unknown.
- Make strip identity depend on global coordinates. Testing only square tiles at the origin would miss a discontinuity
  where one event crosses two tiles.

**Build sheet**

- K §2.2 `raster.effect`. C §§2,4,7 Graph matrix for colour channels and Shader or Kernel for seeded event evaluation,
  block transforms and alpha policy. No `temporal@1` just for a seed.
- U §2 inspector, choices and seed. D none, no permissions. No private window or custom handles needed. Store channel
  choices, seed and amount keys. Missing effect leaves clean source.
- Compare scan damage above a requested crop against the same region in a full image. Check the transparent border on
  both forced and preserved alpha modes.

**Verdict** · **Buildable.** The visual glitch fits. Actual codec datamoshing would need a different compressed-stream
workflow. This finding makes no claim about that process.

### P26 · Blace Neural Enhancement Suite, Superresolution · Add

**Anatomy**

- Select the superresolution task, choose the processing profile and inspect recovered edges. Two models are advertised
  for up to sixteen times the pixel count [u30][src-u30] [u20][src-u20].
- Compare the same frame with different acceleration and memory options [ri0][src-ri0]. The reference-image controls for
  colourisation are unrelated to this task. No other layer is presumed.

**Needs**

- Read a low-resolution frame, its native grid, selected weights and requested output extent. A temporal window is
  unconfirmed. Output a denser image. Preserve the original sample phase.
- Local C++ processing, paid product, Windows 8 GB GPU and Apple silicon 16 GB system thresholds [u30][src-u30]. A 4×
  linear enlargement from 1080p to 8K needs 506.25 MiB just for float output.
- Tile weights and activations separately. A model with global context cannot be split solely because the destination is
  tiled. CPU/GPU options [u20][src-u20] do not imply model portability.

**Build sheet**

- K §§2.2,2.13 `raster.effect` with `inference@1` and `asset.model`. C §§4,9 Graph infer and resample only for admitted
  shapes and halo. No Native access to a vendor GPU runtime.
- U §2 model and quality choices. D none for fixed grid. D §§5,7.1,10 command R E for a larger composition and bound
  original, M if reading extra media. Preview through host widgets.
- Save source identity, grid, model digest, quality and crop. Missing model stops enhancement. Source is only a badged
  preview. A user-confirmed bake could survive.

**Verdict** · **Blocked.** A guaranteed model at the new size is blocked. EC offers no `extent@1`, and a bigger canvas
alone does not guarantee pre-resample native input. Adobe's non-neural fit controls [dz0][src-dz0] are a separate
baseline. G-AER-01, G-AER-12.

### P27 · Plugin Everything AutoFill 2 · Add

**Anatomy**

- Start a reveal from a growth origin inside the artwork. Add mask bridges across disconnected letters, select a speed
  map and layer several fill styles [au0][src-au0] [au1][src-au1].
- Animate the age or repeat a pass. Style Builder can combine up to five layers inside one instance [au0][src-au0]. They
  are internal styles. Do not assume five independently readable AE layers.

**Needs**

- Read the rasterized text or shape, alpha connectivity, optional bridge paths, timing and speed data. No font code or
  scene camera needed. A changed outline invalidates arrival times.
- Write a moving colour and alpha reveal. Budget 2I + Z for arrival time plus intermediate styles. Legacy release
  advertises GPU use [au1][src-au1]. Paid upgrades [au0][src-au0]. V2 internals unknown.
- A Euclidean distance can jump a narrow gap in a letter. A constrained propagation must follow valid paths and cross an
  invisible bridge only where the author placed one.

**Build sheet**

- K §2.2 `raster.effect` with `geometry@1`. C §§4–5 Graph path_mask, components and flood_fill, Kernel weighted arrival
  times or `gpu-compute@1` iterative relaxation.
- U §§2,3.5 native origin and gradient, grouped style controls, `asset.preset`. D none for own paths, R for external
  geometry. Add `layers@1` and M for a peer speed image. Save seed, speed, bridge bindings and style settings.
- Cache a derived arrival field by shape, scale and speed. Missing effect leaves artwork. Compare partitions crossing a
  thin spiral and a disconnected island with a tiny bridge.

**Verdict** · **Buildable with a named loss.** Small fields fit. Large weighted propagation lacks a bounded global
frontier primitive. A binary flood fill or per-tile distance loses the leading edge on winding text. G-AER-02.

### P28 · Trapcode 3D Stroke · Add

**Anatomy**

- Pick one current-layer mask or enable all. Sequence their start and end for a handwriting reveal. Change offset,
  gradient anchoring, taper and 3D orientation [sh0][src-sh0].
- A moving ramp can follow the visible segment or stay attached to the complete path. Switching modes must preserve path
  ordering and handle a zero-length segment safely.

**Needs**

- Read current evaluated cubic contours in authored order, transforms, visible fraction and projection. Use internal
  zoom or the comp camera. Negative shutter phase can require a camera starting one frame earlier [sh0][src-sh0]. No
  earlier plate needed.
- Output projected stroke imagery. Budget I + Z plus tessellated vertices. An animated path invalidates lengths before
  trimming. Subscription management and Windows minimum [z21][src-z21] [rg1][src-rg1].
- The manual distinguishes Premiere SVG loading from AE mask selection [sh0][src-sh0]. No external SVG picker is
  necessary in this AE test. The native path editor remains the authoring surface.

**Build sheet**

- K §2.2 `raster.effect` with `geometry@1` and `draw@1`. C §§4,5,7 Kernel integrates lengths and builds a tapered strip.
  Shader draws it. Add `temporal@1` for shutter samples, `scene@1` and R for the host camera.
- U §§2.2,2.9 path selector, gradient, start and end values, built-in handles. D none, no permission for own mask. K
  §2.13 `asset.preset` for predefined shapes.
- Save mask references, order mode, trim keys, ramp and projection settings. Missing effect shows source. Keep native
  masks editable even when the renderer is absent.

**Verdict** · **Buildable.** The finite sequential stroke fits. Compare two contours of unequal length and confirm the
correct one is partly revealed at the transition between them.

## 4 The rest of the inventory

Numbers below are EC suffixes. Each appears once. The first rows index teardowns. Other verdicts assess only the
TSV workflow, using E §§2–4,8 and K §§2–3.2. In the handoffs, “session” is an ownership marker. These rows get
their full verdict in [the companion study](ae-session.md). EC065 also sits on that boundary. Count its physics bake
once across both reports. Adjacent audio and external rendering are boundary checks.

| Class | Rows | Kinds and extensions | Verdict | Gap IDs |
|---|---|---|---|---|
| Builders, particles | 001,025,031,053,054 | P06, P07, P01, P17, P18 | With loss | G-AER-01–03, 05, 09, 11 |
| Tracking, retime and cleanup | 026,047,059,064 | P14, P11, P13, P20 | With loss | G-AER-01, 04, 06–07, 10 |
| Scene and ID | 041,063 | P03, P22 | With loss | G-AER-02, 03, 08 |
| Effects, transition, grading and physics | 032,033,035,038,042,043,048,055,060,065,067 | P08, P09, P16, P23, P04, P05, P12, P10, P24, P19, P25 | Buildable | — |
| Compound effect and transition | 002–003 | `raster.effect`, `raster.transition`, `nest@1`, `ui.page` | With loss | G-AER-05 |
| Lens and glare editors | 004–005,036 | `raster.effect`, `interact@1`, `ui.page` | Buildable | — |
| Finishing filters | 006–007,013,015–023,046,052 | `raster.effect`, `geometry@1` for paths, `temporal@1` for shutter, Kernel row sort | Buildable within reach and span limits | — |
| Prior output | 008 | `raster.effect`, `feedback@1` | Buildable | — |
| Capture and hold levels | 009–010 | `raster.effect`, `layers@1` for peer, command for sampled level | Buildable | — |
| Time mapping and offsets | 011–012,045 | `raster.effect`, `temporal@1` | With loss for arbitrary distant reads | G-AER-04 |
| Two clips | 014 | `raster.transition` | Buildable | — |
| Automatic subject spline | 024 | job, `inference@1`, `tool.pointer`, command | Blocked pending model | G-AER-01 |
| Planar matte and insert | 027,037 | job, `raster.effect`, `layers@1`, `outputs@1` | Buildable on short plates | G-AER-06, 07 at scale |
| Roto and paint graph | 028 | `ui.page`, `tool.pointer`, `raster.effect`, `nest@1`, `outputs@1` | With loss for graph edits and long tracks | G-AER-05, 06 |
| Offline camera solve | 029 | job, command, D §7.9 | Buildable as a local solve | — |
| Dialogue cleaning | 030 | `audio.effect` | Adjacent, bounded DSP buildable | — |
| Multi-layer composite | 034 | `raster.effect`, `layers@1`, `outputs@1` | Buildable with explicit peers | — |
| Production renderer or live bridge | 039–040,062 | `raster.effect`, `aux-channels@1` for pass consumption only | Blocked for external engine, E §8 | G-AER-02, 03 for local subset, external execution refused |
| Shape correspondences | 049 | `raster.effect`, `layers@1`, `geometry@1`, `interact@1` | Buildable | — |
| Denoise and deflicker | 050,061 | `raster.effect`, `temporal@1` | With loss at wide windows | G-AER-04 |
| Interlaced processing | 051 | `raster.effect`, `temporal@1`, C §2 field | Buildable for declared parity | — |
| Displaced surfaces | 056 | `raster.generator`, `layers@1`, `scene@1`, `draw@1` | Buildable on bounded grids | G-AER-02 at scale |
| Spherical remap | 057 | `raster.effect`, Shader | Buildable, historical label | — |
| Depth defocus | 058 | `raster.effect`, `aux-channels@1` or `layers@1` | Buildable | — |
| Launch, rig, edit, expressions | 044,069–070,072–082,085–086 | command, `ui.panel`, `vector.generator`, expr.function | Session | — |
| Transfer, export, queue, templates, host services | 066,068,071,083–084,087–098 | command, job, io.exporter, data.connector, doc.checker as applicable | Session | — |
| Preset packs | 099–100 | `asset.preset`, `ui.panel` | Session | — |

The older scorecard has a different denominator. Its classes are historical comparisons only.

| Old numbers | Closest test | Verdict and boundary |
|---|---|---|
| 2,7,37,56–57,85 | P02, P28, P15, P26, P21, P27 | Two blocked neural cases and losses in sequence reads and weighted propagation. G-AER-01–04, 12 |
| 1,3–4,8–15,63,71,76,80–82 | P01–03, P17–19, `scene@1` and `draw@1` | With loss, G-AER-02, 03, 11. External engine excluded |
| 5–6,16–23,64–66,68,70,72–74 | P04–05, P08, P10, P23, `raster.effect` | Buildable for local image operations |
| 24–29,77–79 | P09, P13, P24, `color.transform` and `raster.effect` | Wide temporal loss G-AER-04 |
| 30–36,40,52,59 | P11–14, P20, job and `temporal@1` | With loss, G-AER-01, 04, 06–07 |
| 38–39,75 | P15–16 and EC034, `layers@1`, `outputs@1` | Buildable with explicit plate bindings |
| 42–43,60–61,67,69 | `motion.modifier`, `vector.effect`, job or `raster.effect` | Live waveform loss G-AER-09. Simulated damage fits. Compressed edits outside raster |
| 58,62,99–100 | Audio, remote or model-dependent processing | Local DSP possible. Model fit G-AER-01. Remote requests refused A §9 |
| 41,44–51,53–55,83–84,86–98 | Authoring and automation | Session handoff |

## 5 Capability matrix

Read P numbers as the product keys in §3. Each row names the supplying contract or residual gap.
The budgets in §2 and the following matrix apply together. A CPU implementation remains an option only if
its span and work budgets admit the algorithm.

| Need | Products | Source or missing contract |
|---|---|---|
| Layer, source and adjustment ordering | All pixel sheets | E §4, K §2.2. No temporal adjustment backdrop |
| Explicit pair, independent clocks and progress | 06,08 | E §4, C §2. Reject ambiguous pair |
| Raw, masked or processed peer and cycle guard | 01–04,06–08,10–12,14,17–18,20 | K §3.2 `layers@1`, E §4, A §2 |
| Time, seed, rational brackets, subframe shutter | 01,07–08,11–14,17–18,21,24–25,28 | C §§2–3, SDK §5.1.5, G-AER-04 |
| Ordered state, pre-roll and backward seek | 01,06–07,18 | `feedback@1`, C §§7,10. Buffer API needs alignment |
| Simulation neighbours and dynamic worklists | 01,03,07,17–18,27 | C §§4–5, G-AER-02 |
| Paths, mask coverage, glyphs and holes | 01,03,05–07,11,15,17–19,27–28 | `geometry@1`, D §§7.4–7.5, C §4 |
| Per-element native animation vs raster output | 05,19,27–28 | K §2.4 `motion.modifier` for native values only. K §2.2 for rendered light |
| Sampled camera, lights and world matrices | 01–04,07,17–18,28 | `scene@1`, E §§3–4, D §7.9 |
| Mesh sequence, textures and topology identity | 02–03,17–18 | `geometry@1`, D §10, G-AER-03 |
| Draw, occlusion and depth plane | 01–03,07,17–18,20,28 | `draw@1`, C §§4–5. No guest vertex stage |
| Sparse volume, frozen intermediate | 18 | D22, G-AER-11 |
| Live waveform vs extracted keys | 02,17 | D §§7.1,7.7,10 and G-AER-09 |
| Joined sound and picture remap | 11 | G-AER-10 |
| Vector units, confidence, depth sorting | 11–12,14,17,20 | `aux-channels@1`, E §4, C §§2,4–5 |
| Motion estimation and interpolation | 11–14,20 | C §4 flow, frame_blend, warp and motion_blur |
| Nonlocal clean frame and temporal reduction | 11,13–14,21 | `temporal@1`, G-AER-04 |
| Ranked IDs and discrete weighted selection | 22 | C §2, E §4, G-AER-08 |
| Reusable matte, depth or motion result | 11,14–16,21–22 | `outputs@1`, D11/D46, C §3. At most 16 |
| Classifier examples and region profiling | 13,15–16 | U §§2,5, D §§5,10, C §§3–4 |
| Inference, operator profile and tiling | 06,11,14,20–21,26 | `inference@1`, C §9, G-AER-01 |
| Lens fit and inverse sampling | 14,23 | C §4 lens, warp and transform. D §7.1 for larger comp |
| Original grid and scale phase | 26 | D12, K §3.2, G-AER-12 |
| Linear light, working profile and premultiplication | 04–10,15–16,24–25 | C §2, E §4. Respect integer quantization barriers |
| FFT, pyramid, convolution, padding | 05,10,13,24 | C §§2,4,16 |
| Global connectivity and arrival cost | 04,27 | C §4 components and flood_fill, G-AER-02 for weighted growth |
| Profile, LUT and preset resources | 01,04–10,13,24,27–28 | K §2.13, D §10, S §9 |
| Graph design and editable published lanes | 06,09,17–18 | U §3.5 NodeGraph, G-AER-05 for exposed children |
| Own controls, pick, pointer capture, drag cancel | 04–05,11–16,19–23,27–28 | U §§2,5, K §§2.8–2.9, `interact@1`, D42 |
| Editor with transport, split preview or orbit | 01–04,06–07,09,13–14,17–20 | U §§3.5,6,8. Host surface only |
| Playback scopes | 09 | `taps@1`, U §4.6, M. Not a full-quality solver input |
| Job progress, draft, cancellation, key bake | 02,13–14,19–20,23 | K §§2.7,2.10, D §§5,7, SDK §5.14 |
| Durable track corrections and source binding | 14,20 | D32, S §§2,12, G-AER-06, 07 |
| Device loss, budget refusal, deterministic replay | All | C §§7,10–15, A §13, D38, D48 |
| Grant withdrawal and missing dependencies | All | A §§4,8, S §§4–8. No cached success after revocation |
| Account, licence, downloads | Commercial sheets | A §§6,9, U §10. No network or account management in render |

## 6 Ranked gaps

Count direct losses or unresolved admission gates among the 28, once per product per gap. Affected does not mean
the whole product is blocked. Rank by reach, then importance to an editable production shot. The two model-led
products count as blocked on evidence, without claiming knowledge of their private graphs.
Size estimates are relative implementation scope. Owner means a change visible to authors or users, a new limit
policy or a change to permissions. Proposals are not registered extension names.

| Rank and affected products | Breakage | Smallest proposed change and owner chapter | Size | Owner |
|---|---|---|---|---|
| G-AER-01 · 6 · P06,11,14,20,21,26 | No qualified path for the requested learned model. Masks, neural flow and tracking assistance drop out. Depth and upscale lose their core. | C §9, K §2.13. Publish model admission by operators, shape, memory and overlap, with a reference temporal and enlargement model. Extend only the first failing operator based on a fixture. | Large | Yes |
| G-AER-02 · 6 · P01,03,07,17,18,27 | Bounded GPU storage and no shared work queues leave particle neighbours, weighted fronts and multi-view geometry without a scalable schedule. | C §§3–5,7. Add host count, prefix allocation and stable bucket ranges for neighbourhoods. Expose costed draw batches with scratch reuse and an admission report. Keep work and total output bounded. | Large | Yes |
| G-AER-03 · 4 · P02,03,17,18 | A static mesh read or file handle leaves timed model sequences, linked textures and topology changes underspecified. | D §10, E §4 and K §3.2 `geometry@1`. Resolve a managed mesh at a tick with topology digest, frame map, submesh ranges, material references and explicit missing state. Start with OBJ. | Medium | Yes |
| G-AER-04 · 4 · P11,13,14,21 | Distant source reads, wide filtering and clean-plate searches can exceed the time, texel or call limits even with tiled output. Model window unverified for P21. | C §§2–3, K §3.2 `temporal@1`. Budget source-map anchors separately from local support. Add a host reduction over bounded frame batches under the original total budget. | Large | Yes |
| G-AER-05 · 3 · P06,17,18 | Editing a nested graph can orphan animated parameters or reattach them to another child. A node canvas only edits connections. | K §§2.1,3.2 `nest@1`, C §3 and S §§2–3. Define a child-plan reference and stable instance ID plus parameter ID. Reject cycles and preserve retired tracks on disconnect. | Medium | Yes |
| G-AER-06 · 2 · P14,20 | Large hand-corrected mesh sequences can exceed one durable placement value. Generic caches can be evicted. | D §§5,10 and S §2. Stage immutable, typed pages by time range. Commit one checked index and dependency set. Bound decoded pages, undo retention and portable total. | Large | Yes |
| G-AER-07 · 2 · P14,20 | A committed solve can silently outlive a trim, media replacement, topology edit or upstream warp. Cache invalidation alone replays old data against new pixels. | D §5, C §10 and S §§2,5. Attach input-stage fingerprints, clock map and coverage to analysis data. Host compares before use and offers retrack or explicit rebind. | Medium | Yes |
| G-AER-08 · 1 · P22 | An RGBA click drops identity and a raw ID alone lacks its namespace. | U §§2,5, E §4. Add a host auxiliary picker returning part, layer, manifest digest, name if available, raw ID and ranked coverage at the source sample. | Small | Yes |
| G-AER-09 · 1 · P17 | A raster effect cannot bind live sample windows and waveform echoes through an audio-only bus. | K §3.2 `layers@1` and E §4. Offer a bounded audio representation with channel layout, sample clock and M. Charge repeated reads. Permit extracted keys instead by choice. | Medium | Yes |
| G-AER-10 · 1 · P11 | Separate audio and visual entries can disagree at a hold, reversal or speed key. | D §7.2 and E §4. Define one host-owned output-to-source map for both placements, with sample rounding and explicit hold policy. Keep decoding in the host. | Medium | Yes |
| G-AER-11 · 1 · P18 | Frozen sparse fields cannot be interchanged or sampled as typed volumes. D22 defers them. | C §§2,9 and S §8. Prove a bounded host volume reader with brick bounds, background value, voxel transform and a frozen intermediate digest before adding operations. | Large | Yes |
| G-AER-12 · 1 · P26 | Enlarging a composition may feed an already resampled picture to inference. EC has no export-only size-changing slot. | E §§2–4 and C §2. Bind original source grid and sample phase to an explicitly sized destination created by command. Keep D12. Offer export-only `extent@1` separately if requested. | Medium | Yes |

### Budget witnesses

- Six million expanded triangles exceed C §5's 4,194,304 after-instancing limit even if the model was uploaded once.
  The default draw profile also limits instances to 1,048,576 and sampled textures to eight. Split only under a
  stated total cap. No raw atomics, barriers, shared variables or indirect access to the device.
- A 10,000-vertex mesh at two f32 coordinates per vertex over 240 frames uses 19,200,000 bytes, about 18.31 MiB.
  That excludes stable IDs, connectivity and artist corrections. This is a constructed shot, not vendor storage.
  A 16 MiB data ceiling, an 8 MiB draft and a 64 MiB aggregate document payload are three separate tests.
- A five-frame 8K window needs 165,888,000 input samples. Nine frames need 298,598,400. Before GPU execution
  C §3 rejects the latter at default limits. A 4 MiB session tile stream also consumes the job's 4,096-call
  allowance quickly. Decode reduced pyramids in the host before transporting whole analysis frames.
- C §9 starts with static dense f32 up to rank four, 128 MiB weights, 512 operators, 64 MiB per tensor,
  256 MiB live and eight billion multiply-adds per invocation. A single 3840 × 2160 × 3 f32 tensor is
  94.92 MiB. Lower base resolution or a proven finite halo is necessary even before the first feature map.
- C §7 limits replay to 32 steps per interactive slice and 4,096 per offline unit. With simulation at two steps
  per frame a cold seek to 2,500 frames from origin needs more than one offline unit. Test the exhaustion result.
  Cache a verified prefix or show unavailability. Never initialize at the requested frame.

### Alignment before author trials

| Chapters checked | Consequence and proposed reading |
|---|---|
| [Decisions](../decisions.md) D39, K §§2.1,3.2, C §5, [SDK](../sdk.md) §§3.6,6.3 | Core is fragment only. Some examples still include compute in core. Require `gpu-compute@1` for storage and compute. `draw@1` alone authorizes the host draw. |
| D42, E §5, SDK §5.1.8 | Map the Processor overlay function to `interact@1`. Reserve `ui.overlay` for independent guides. |
| D43, K §3.2, U §2.6 | The registry snapshot lacks the animation extension the decision requires. Keyed sheets assume D43 at a keyable slot. Add the row before generating offers. |
| K §3.2, SDK §5.1.5, C §3 | The registry says 64 temporal samples. The latter two start at 32 within ±10 seconds. Treat 64 as an upper bound and advertise the tighter actual limit. |
| SDK §5.1.5, K §§1.6,3.2, C §§3,7 | The sample feedback API only keeps an image. Expose the typed stream state the compute plan already describes. Stateful emitters need more than the previous rendered picture. |
| SDK §§5.14,7.6, A §2, D §5, K §4 rows 2 and 7, E §8 | The SDK lists own-data writes and own-frame reads under no permission. A and D explicitly require E for a session write. Define exactly which bounded reads count as own input. These sheets budget M for session frame requests and E for writes. K omits the write grant for the profiler, E omits its media grant. |
| E §8, K §2.13 and D §10 | Element's mesh cannot be an inference asset. Bind a managed mesh through `geometry@1`. |
| K §3.2, C §3, D38 | A GPU result feeding a later planning request needs an explicit crossing, size charge and matching probe round. It cannot imply general readback between shader passes. |
| K §3.2, E §§2,8, U §§6,8 | The app lists preference and render pages. Include workspace and dialog explicitly in its offer for designers. A docked inspector alone cannot host the full editor. |

The SDK and [the spine](../00-spine.md) describe pooled compute. Processor authority stays with the dependency
it consumes. D47 permits shared session state within a package and profile, while the gate still checks each
entry separately. A job that saw pixels cannot convert its earlier approval into a broader render read.
D48 also excludes session calls on web workers unable to block. All verdicts assume a qualified desktop offer.

**Commercial adoption outside the ranking.** A §§6,9 allow no general account, entitlement or download route
inside these effects. Maxon-managed products, Boris activations, Video Copilot accounts and FilmConvert packs
demonstrate why a vendor may ask. Require an offline entitlement or host-installed assets for this trial.
Any future account broker, third-party Native policy or network use needs owner approval. A contained Native
kernel under [the spine](../00-spine.md) §§4–5 and SDK §6.5 does not provide a GUI, a GPU driver or an external
renderer. [Engine](../engine.md) §§2.4,6 separates bindings, session authority and compute instances.

## 7 Author experience

These are engineering estimates for experienced teams with rights to their algorithms. No vendor was interviewed.
“Large” means a subsystem port with independent parity tests. “Very large” means replacing several coupled
subsystems. Calendar estimates would require profiling and a source audit beyond this study.

| Product and cost | Straightforward | Awkward rewrite | Likely refusal point |
|---|---|---|---|
| Particular, very large | Seeded emitters, age curves, sprite atlas | Replace private lifetime and cache with ordered steps. Capture animated birth attributes without retaining every plate. | No proof of a dense neighbour solve or a seek after eviction. Reject if preview and final produce different births. |
| Element 3D, very large | Basic mesh import, transformations, material rows | Replace custom renderer with validated draw and shader passes. Split asset preview from image preview. Budget shadow views and texture lifetimes. | A representative production scene cannot bind or loses material ordering. A native CPU helper cannot reuse an existing graphics engine. |
| Sapphire, very large | Scalar filters, preset data, paired endpoints | Decompose the suite into separately validated nodes. Migrate linked parameters, nested presets, tracking and partial failure. | A saved animated control targets the wrong node after editing, or export silently renders a partial chain. |
| Mocha Pro, very large | Splines, plate viewer, host pin and key transactions | Stream pyramids into cancellable jobs. Page corrections, handle reverse solves and distinguish rebind from retrack. | Artist corrections disappear after save or a late solve overwrites a newer one. A stable planar demo is insufficient. |
| Stardust, very large | Graph UI and bounded sprite playback | Preserve parameter identities and deterministic physics while replacing project-side cache files and volume processing. | No frozen intermediate, only final pixels, or a scene that exceeds device limits without a diagnosis before render. |

## 8 What we should build first to prove this ecosystem

Use independent fixtures. The archive's [17-package audit](../research/effectcraft-audit.md) records earlier
approaches, including CPU-only paths, private replay and hard-coded assets. None proves a current slot.
Preserve E §9's early feedback and flare checks as prerequisites inside the corresponding proofs.

1. **Float glow with an iris.** Start from the Lumen Glow impulse in E §9. Test odd tiles, negative origin,
   keyed radius, peer dirt and a failed tile in viewer, CLI, still and queue. Reopen and run the same package
   in FilmCraft. Add Halo's projected light drag to check scale, cancellation and cursor capture.
2. **ID matte.** Supply two ranked objects in a partly transparent moving pixel, with different manifests on
   two parts. Pick at half zoom. Change selection and compare the downstream coverage and named-plane identity.
   Assert a single upload per plane, then remove a part and require explicit failure.
3. **Planar insert.** Extend the archived Tracker's point test to a known quadrilateral and stabilised inverse.
   Insert a moving checkerboard and bake keys. Retarget the source during analysis, revoke M and cancel once.
   No stale publish. Repeat with a corrected mesh above the page threshold and compare undo and reopen.
4. **Stateful emitter.** First prove the simple EC008 prior-frame mix. Then reproduce Ember's alpha emission
   with two moving lights, a disappearing emitter and a frozen birth colour. Compare sequential, cold reverse and
   parallel renders. Change an early key. Only the affected suffix may change. Kill the device during a step.
5. **Extruded title.** Replace Forge-3D's bundled mesh with a selected model plus animated glyph contours.
   Include a hole, animated environment, moving light, overlapping depth and a material pick. Inspect before
   and after a cache purge. Demand either the same visible result or a preflight refusal at the draw cap.

## 9 Sources

Each code links to the public material used. Dates are access dates. Some facts come from indexed manual
excerpts or tutorial chapter descriptions. Product availability, exact versions and limitations are qualified
in §10. Local references are linked in §§2, 4, 6 and 8.

| Key | Source | Read |
|---|---|---|
| [ap2](https://helpx.adobe.com/in/after-effects/desktop/apply-effects-and-animation-presets/effects-and-animation-presets/effects-animation-presets-overview.html) | Effects and animation presets in After Effects | 2026-12-12 |
| [au0](https://www.plugineverything.com/autofill) | AutoFill 2 — Plugin Everything | 2026-12-12 |
| [au1](https://www.plugineverything.com/autofill-legacy) | AutoFill — Plugin Everything | 2026-12-12 |
| [av0](https://www.neatvideo.com/user-guides/nv6/NVAEUG.pdf#page=36) | Neat Video v6 user guide | 2026-12-12 |
| [bb2](https://support.borisfx.com/hc/en-us/articles/11195563372813-License-Instructions-Nodelocked-Licenses) | License Instructions - Nodelocked Licenses – Boris FX | 2026-12-12 |
| [bc0](https://borisfx.com/documentation/continuum/bcc-particle-illusion/) | BCC Particle Illusion · Boris FX | 2026-12-12 |
| [bs2](https://flashbackj.com/november-sale-2025-top-10) | Flashback Japan · 2025 autumn sale top ten | 2026-12-12 |
| [c30](https://lesterbanks.com/2018/08/cryptomatte-redshift-c4d-fusion/) | Working With Cryptomatte in Redshift C4D and Fusion - Lesterbanks | 2026-12-12 |
| [cm0](https://docs.blender.org/manual/de/3.0/compositing/types/matte/cryptomatte.html) | Cryptomatte Node — Blender Manual | 2026-12-12 |
| [ct0](https://fnordware.blogspot.com/2018/11/proexr-20.html) | fnord software blog: ProEXR 2.0 | 2026-12-12 |
| [de0](https://www.plugineverything.com/deep-glow) | Deep Glow — Plugin Everything | 2026-12-12 |
| [de1](https://www.plugineverything.com/releases) | releases — Plugin Everything | 2026-12-12 |
| [dp0](https://blaceplugins.com/product/depth-scanner-2/) | Depth Scanner 2 – Blace Plugins | 2026-12-12 |
| [dp2](https://docs.blaceplugins.com/branches/aimb/depthscanner2.html) | Depth Scanner 2 — Blace Plugins Documentary 1.0 documentation | 2026-12-12 |
| [ds0](https://aescripts.com/quick-depth/) | Quick Depth 3 - aescripts.com | 2026-12-12 |
| [dz0](https://helpx.adobe.com/after-effects/desktop/apply-effects-and-animation-presets/list-of-effects/detail-preserving-upscale-effect.html) | Using the Detail-preserving Upscale effect in After Effects | 2026-12-12 |
| [e20](https://www.videocopilot.net/blog/2014/12/element-3d-v2-now-available) | Video Copilot · Element 3D V2 release | 2026-12-12 |
| [e30](https://www.videocopilot.net/assets/public/misc/Element_Help_Files.pdf#page=2) | Element manual · scene setup, models and extrusion | 2026-12-12 |
| [e31](https://www.videocopilot.net/assets/public/misc/Element_Help_Files.pdf#page=9) | Element manual · GPU resources | 2026-12-12 |
| [e41](https://www.videocopilot.net/assets/public/misc/Element_Help_Files.pdf#page=7) | Element manual · camera, model normals and early limitations | 2026-12-12 |
| [eo2](https://www.videocopilot.net/assets/public/misc/Element_Help_Files.pdf#page=1) | Element manual · interface and troubleshooting | 2026-12-12 |
| [f20](https://help.maxon.net/rg/en-us/Content/html/18-Form-base-form-obj.html) | 18 - Base Form > 3D Model/OBJ | 2026-12-12 |
| [fi0](https://www.filmconvert.com/tutorials?Product=nitrate) | Tutorials - FilmConvert | 2026-12-12 |
| [fi2](https://www.filmconvert.com/purchase?product=halation) | Buy FilmConvert - FilmConvert | 2026-12-12 |
| [fo2](https://help.maxon.net/rg/en-us/Content/html/04-Form-summary-of-ui.html) | 04 - Summary of UI | 2026-12-12 |
| [gl0](https://docs.rowbyte.com/tv-distortion-bundle/data-glitch/) | Rowbyte Documentation - Data Glitch | 2026-12-12 |
| [gl1](https://docs.rowbyte.com/tv-distortion-bundle/) | Rowbyte Documentation - TV Distortion Bundle | 2026-12-12 |
| [k21](https://thefoundry.s3.amazonaws.com/products/keylight/ae/documentation/Keylight_1.2v12_AE.pdf#page=63) | Foundry · Keylight for After Effects, masks | 2026-12-12 |
| [ke1](https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/keying/keying.html) | Keying in After Effects | 2026-12-12 |
| [la1](https://www.rowbyte.com/blog/plexus-3-available-now/) | Rowbyte - Plexus 3 is Available Now! | 2026-12-12 |
| [lb2](https://www.youtube.com/watch?v=U2BbVizwIws) | Lockdown · editing a stabilised mesh, tutorial description | 2026-12-12 |
| [ld0](https://www.youtube.com/watch?v=u1ukkn-Apaw) | Getting Started with Lockdown - YouTube | 2026-12-12 |
| [ld1](https://www.chrisvranos.com/plugins) | Vranos · Lockdown and manual controls | 2026-12-12 |
| [le0](https://help.maxon.net/rg/en-us/Content/html/Lens-Distortion-Matcher.html?TocPath=VFX%7CLens+Distortion+Matcher%7C_____2) | Lens Distortion Matcher | 2026-12-12 |
| [lf0](https://www.filmconvert.com/nitrate) | FilmConvert Nitrate - FilmConvert | 2026-12-12 |
| [lo1](https://help.maxon.net/rg/en-us/Content/html/03-MBL-overview-of-looks-interface.html) | 03 - Overview of Looks Interface | 2026-12-12 |
| [lo2](https://help.maxon.net/rg/en-us/Content/html/01-MBL-magic-bullet-looks.html) | 01 - Magic Bullet Looks | 2026-12-12 |
| [ma0](https://mouzeclick.com/best-after-effects-plugins-reddit/) | Best After Effects plugins: what Reddit recommends (2026) | 2026-12-12 |
| [ma1](https://www.reddit.com/r/MotionDesign/comments/1vg2p3y/whats_your_must_use_plugins_for_ae/) | Whats your must use plugins for AE? | 2026-12-12 |
| [mg0](https://borisfx.com/documentation/mocha/2026.5.0/) | Mocha(R) 2026.5 User Guide · Boris FX | 2026-12-12 |
| [ml1](https://help.maxon.net/rg/en-us/Content/html/14-MBL-tool-chain.html) | 14 - Tool Chain | 2026-12-12 |
| [mo0](https://borisfx.com/products/mocha-pro/?collection=mocha-pro&product=mocha-pro) | Boris FX · Mocha modules and compositing | 2026-12-12 |
| [ms1](https://borisfx.com/products/sapphire/) | Boris FX · Sapphire masking and linked controls | 2026-12-12 |
| [mz2](https://borisfx.com/videos/mocha-pro-5-object-removal-clean-plating/) | Mocha · object removal and clean-frame search | 2026-12-12 |
| [n20](https://www.neatvideo.com/features/version-history/nv6ae) | History · Neat Video v6 plug-in for After Effects | 2026-12-12 |
| [n61](https://www.neatvideo.com/user-guides/nv6/NVAEUG.pdf#page=18) | Neat Video v6 AE · temporal radius, p. 18 | 2026-12-12 |
| [ne2](https://www.neatvideo.com/support/quick-start-guides/nv6/ae) | After Effects · Quick Start Guide · Neat Video | 2026-12-12 |
| [ns1](https://www.neatvideo.com/features/compatibility) | Compatibility · Neat Video | 2026-12-12 |
| [nw0](https://www.motionboutique.com/files/newton4/) | Newton 4.0 - User Guide | 2026-12-12 |
| [op0](https://www.videocopilot.net/products/opticalflares/) | Video Copilot · Optical Flares | 2026-12-12 |
| [pa0](https://help.maxon.net/rg/en-us/Content/html/08-Trapcode-Particular-blocks-in-designer.html?TocPath=Particles+and+3D%7CTrapcode+Particular%7C_____8) | 08 - Blocks in the Designer | 2026-12-12 |
| [pa1](https://help.maxon.net/rg/en-us/Content/html/07-Trapcode-Particular-preview-pane.html?TocPath=Form%7CTrapcode+Particular%7C_____7) | 07 - Preview Pane in the Designer | 2026-12-12 |
| [pg0](https://help.maxon.net/rg/en-us/Content/html/19-Trapcode-Particular-emitter-layer-emitter.html) | 19 - Emitter > Layer Emitter Subgroup | 2026-12-12 |
| [pg2](https://help.maxon.net/rg/en-us/Content/html/15-Trapcode-Particular-emitter.html?TocPath=Particles+and+3D%7CTrapcode+Particular%7C_____16) | 15 - Emitter Group | 2026-12-12 |
| [pl0](https://docs.rowbyte.com/plexus/) | Rowbyte Documentation - Plexus | 2026-12-12 |
| [pl2](https://www.rowbyte.com/plexus/) | Rowbyte - Plexus | 2026-12-12 |
| [pp0](https://www.videocopilot.net/assets/public/ckfinder/userfiles/files/Install%20Guides/Optical%20Flares%20Install_MAC.pdf#page=4) | Optical Flares · Mac installation and licence file | 2026-12-12 |
| [pr0](https://help.maxon.net/rg/en-us/Content/html/Primatte-Keyer.html?TocPath=Unmult%7CPrimatte+Keyer%7C_____0) | Primatte Keyer | 2026-12-12 |
| [ps0](https://help.maxon.net/rg/en-us/Content/html/48-Trapcode-Particular-global-controls.html?TocPath=Form%7CTrapcode+Particular%7C_____48) | 48 - Global Controls Group | 2026-12-12 |
| [ps1](https://help.maxon.net/rg/en-us/Content/html/30-Trapcode-Particular-physics-simulations.html) | 30 - Physics Simulations Group | 2026-12-12 |
| [qm1](https://borisfx.com/products/continuum/) | Boris FX · Continuum requirements | 2026-12-12 |
| [r21](https://revisionfx.com/products/rsmb/after-effects/) | ReelSmart Motion Blur for After Effects · RE:Vision Effects | 2026-12-12 |
| [rg1](https://support.maxon.net/hc/en-us/articles/23987275556764-Red-Giant-Compatibility) | Red Giant Compatibility – Knowledge Base | 2026-12-12 |
| [ri0](https://docs.blaceplugins.com/branches/mp3/neural-enhancement-suite.html) | Neural Enhancement Suite — Blace Plugins Documentary 1.0 documentation | 2026-12-12 |
| [rs0](https://revisionfx.com/downloads/reelsmart-motion-blur-v5-after-effects-premiere-pro-copy-copy/release-notes/) | ReelSmart Motion Blur V7 – After Effects, Premiere Pro Release Notes · RE:Vision Effects | 2026-12-12 |
| [sa1](https://www.videocopilot.net/blog/2016/03/new-plug-in-saber-now-available-100-free) | Video Copilot · Saber release and tutorial | 2026-12-12 |
| [sb1](https://borisfx.com/documentation/sapphire/ae/general-info/) | Sapphire Plug-ins for After Effects · Boris FX | 2026-12-12 |
| [sh0](https://help.maxon.net/rg/en-us/Content/html/04-3D-Stroke-interface-overview.html) | Trapcode 3D Stroke · interface overview | 2026-12-12 |
| [sk1](https://blog.adobe.com/en/publish/2017/06/21/adobe-acquires-mettles-skybox-plug-ins) | Adobe Acquires Mettle’s Skybox Plug-ins for 360-video and VR | 2026-12-12 |
| [sp2](https://borisfx.com/documentation/sapphire/ae/transition/) | Sapphire Plug-ins for After Effects: Transition · Boris FX | 2026-12-12 |
| [sr1](https://support.borisfx.com/hc/en-us/articles/10056252649741-What-are-the-System-Requirements-for-Sapphire) | What are the System Requirements for Sapphire? – Boris FX | 2026-12-12 |
| [ss0](https://www.youtube.com/watch?v=eV_TXLhyugE) | Lockdown 2 · mesh reference, UV editing and popout | 2026-12-12 |
| [st0](https://superluminal.tv/user-guide) | Superluminal · Stardust Tutorial | 2026-12-12 |
| [st1](https://superluminal.tv/downloads/stardust) | Superluminal · Stardust | 2026-12-12 |
| [t21](https://revisionfx.com/faq/key-install-no-internet/) | Key-based activate/deactivate on a machine without internet · RE:Vision Effects | 2026-12-12 |
| [tg2](https://help.maxon.net/rg/en-us/Content/html/28-Form-audio-react.html) | 28 - Audio React Group | 2026-12-12 |
| [tw0](https://revisionfx.com/downloads/twixtor-v6-after-effects-premiere-pro-copy-copy/release-notes/) | Twixtor V8 – After Effects, Premiere Pro Release Notes · RE:Vision Effects | 2026-12-12 |
| [tw2](https://revisionfx.com/products/twixtor/after-effects) | Twixtor - RE:Vision Effects | 2026-12-12 |
| [u20](https://docs.blaceplugins.com/neural-enhancement-suite.html) | Neural Enhancement Suite — Blace Plugins Documentary 1.0 documentation | 2026-12-12 |
| [u30](https://blaceplugins.com/product/neural-enhancement-suite/) | Neural Enhancement Suite – Blace Plugins | 2026-12-12 |
| [un0](https://help.maxon.net/uni/en-us/Content/html/glitch-transition.html) | Glitch Transition | 2026-12-12 |
| [un1](https://help.maxon.net/rg/en-us/Content/html/Stylize_glitch.html) | Glitch | 2026-12-12 |
| [v20](https://www.videocopilot.net/support/category/plugins/) | Video Copilot · product activation and reinstallation | 2026-12-12 |
| [v30](https://www.styleframe.ai/blog/after-effects-element-plugin) | Element 3D · models, lighting and After Effects | 2026-12-12 |
| [w20](https://borisfx.com/products/mocha-pro) | Boris FX · Mocha Pro requirements and tracking | 2026-12-12 |
| [w21](https://support.borisfx.com/hc/en-us/articles/10056748534285-Mocha-Pro-Tech-Specs) | Mocha Pro Tech Specs – Boris FX | 2026-12-12 |
| [z21](https://support.maxon.net/hc/en-us/articles/4402060524818-Which-products-are-compatible-with-the-Maxon-App) | Which products are compatible with the Maxon App? – Knowledge Base | 2026-12-12 |

## 10 Unverified

- No installed binaries, proprietary SDKs, implementations, projects or private account systems were examined.
  No tests ran inside AE or any Craft app. The old kit audit is evidence about the archive alone.
- No global sales ordering or seat share. The Japanese sale is one campaign. Community recommendations
  are self-selected. Acquisition does not establish a removal date for every standalone SkyBox version.
- No measured per-product 4K or 8K allocations, driver timings, interactive frame rates, render-farm parity
  or maximum practical shot sizes. The footprint formulas exclude memory reuse and vendor-specific compression.
- The published licensing mechanisms apply to described editions. Offline duration, seat transfer, watermark
  behaviour beyond cited cases, render-time contact and per-version vendor recovery are unknown. Adobe's
  warning [ap2][src-ap2] gives no per-effect guarantee about output pixels or preserved private metadata.
- P01–03, P07, P17–18 and P27 have no verified internal particle stride, solver, clock interpolation, worklist,
  volumetric layout, reflection allocation or vendor cache serialization. Sample sizes here are constructed.
  The Element manual predates V2. Its old feature exclusions cannot describe the current renderer.
- P04–10, P15–16, P23–25 and P28 are workflow comparisons. Exact profiles, alpha arithmetic, hidden reads,
  random generators, keyer classifier and camera models remain unknown. Suites were sampled, not exhausted.
- P11–14 and P20–21 have no verified exact learned temporal support, model graphs, scene-cut decisions,
  occlusion rules or proprietary vector encodings. P20's stabilised editing sequence uses secondary tutorial
  evidence. The window mapping is proposed. Its exact private project format remains unknown.
- P19 solver precision, licensing and setup interchange were not established. P22 modifier keys and EXR
  namespace precedence can vary by version. A name-aware pick remains a design requirement.
- P26's exact AE output-grid negotiation, scales per model, weights and execution graph were unavailable.
  The advertised factor is pixel count. Neither blocked verdict asserts that a port is mathematically impossible.
- Section 4 uses the inventory descriptions for unsampled rows. The handoffs make no independent claim about
  script execution or remote workflows. All refusal predictions in §7 are estimates.

[src-ap2]: https://helpx.adobe.com/in/after-effects/desktop/apply-effects-and-animation-presets/effects-and-animation-presets/effects-animation-presets-overview.html
[src-au0]: https://www.plugineverything.com/autofill
[src-au1]: https://www.plugineverything.com/autofill-legacy
[src-av0]: https://www.neatvideo.com/user-guides/nv6/NVAEUG.pdf#page=36
[src-bb2]: https://support.borisfx.com/hc/en-us/articles/11195563372813-License-Instructions-Nodelocked-Licenses
[src-bc0]: https://borisfx.com/documentation/continuum/bcc-particle-illusion/
[src-bs2]: https://flashbackj.com/november-sale-2025-top-10
[src-c30]: https://lesterbanks.com/2018/08/cryptomatte-redshift-c4d-fusion/
[src-cm0]: https://docs.blender.org/manual/de/3.0/compositing/types/matte/cryptomatte.html
[src-ct0]: https://fnordware.blogspot.com/2018/11/proexr-20.html
[src-de0]: https://www.plugineverything.com/deep-glow
[src-de1]: https://www.plugineverything.com/releases
[src-dp0]: https://blaceplugins.com/product/depth-scanner-2/
[src-dp2]: https://docs.blaceplugins.com/branches/aimb/depthscanner2.html
[src-ds0]: https://aescripts.com/quick-depth/
[src-dz0]: https://helpx.adobe.com/after-effects/desktop/apply-effects-and-animation-presets/list-of-effects/detail-preserving-upscale-effect.html
[src-e20]: https://www.videocopilot.net/blog/2014/12/element-3d-v2-now-available
[src-e30]: https://www.videocopilot.net/assets/public/misc/Element_Help_Files.pdf#page=2
[src-e31]: https://www.videocopilot.net/assets/public/misc/Element_Help_Files.pdf#page=9
[src-e41]: https://www.videocopilot.net/assets/public/misc/Element_Help_Files.pdf#page=7
[src-eo2]: https://www.videocopilot.net/assets/public/misc/Element_Help_Files.pdf#page=1
[src-f20]: https://help.maxon.net/rg/en-us/Content/html/18-Form-base-form-obj.html
[src-fi0]: https://www.filmconvert.com/tutorials?Product=nitrate
[src-fi2]: https://www.filmconvert.com/purchase?product=halation
[src-fo2]: https://help.maxon.net/rg/en-us/Content/html/04-Form-summary-of-ui.html
[src-gl0]: https://docs.rowbyte.com/tv-distortion-bundle/data-glitch/
[src-gl1]: https://docs.rowbyte.com/tv-distortion-bundle/
[src-k21]: https://thefoundry.s3.amazonaws.com/products/keylight/ae/documentation/Keylight_1.2v12_AE.pdf#page=63
[src-ke1]: https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/keying/keying.html
[src-la1]: https://www.rowbyte.com/blog/plexus-3-available-now/
[src-lb2]: https://www.youtube.com/watch?v=U2BbVizwIws
[src-ld0]: https://www.youtube.com/watch?v=u1ukkn-Apaw
[src-ld1]: https://www.chrisvranos.com/plugins
[src-le0]: https://help.maxon.net/rg/en-us/Content/html/Lens-Distortion-Matcher.html?TocPath=VFX%7CLens+Distortion+Matcher%7C_____2
[src-lf0]: https://www.filmconvert.com/nitrate
[src-lo1]: https://help.maxon.net/rg/en-us/Content/html/03-MBL-overview-of-looks-interface.html
[src-lo2]: https://help.maxon.net/rg/en-us/Content/html/01-MBL-magic-bullet-looks.html
[src-ma0]: https://mouzeclick.com/best-after-effects-plugins-reddit/
[src-ma1]: https://www.reddit.com/r/MotionDesign/comments/1vg2p3y/whats_your_must_use_plugins_for_ae/
[src-mg0]: https://borisfx.com/documentation/mocha/2026.5.0/
[src-ml1]: https://help.maxon.net/rg/en-us/Content/html/14-MBL-tool-chain.html
[src-mo0]: https://borisfx.com/products/mocha-pro/?collection=mocha-pro&product=mocha-pro
[src-ms1]: https://borisfx.com/products/sapphire/
[src-mz2]: https://borisfx.com/videos/mocha-pro-5-object-removal-clean-plating/
[src-n20]: https://www.neatvideo.com/features/version-history/nv6ae
[src-n61]: https://www.neatvideo.com/user-guides/nv6/NVAEUG.pdf#page=18
[src-ne2]: https://www.neatvideo.com/support/quick-start-guides/nv6/ae
[src-ns1]: https://www.neatvideo.com/features/compatibility
[src-nw0]: https://www.motionboutique.com/files/newton4/
[src-op0]: https://www.videocopilot.net/products/opticalflares/
[src-pa0]: https://help.maxon.net/rg/en-us/Content/html/08-Trapcode-Particular-blocks-in-designer.html?TocPath=Particles+and+3D%7CTrapcode+Particular%7C_____8
[src-pa1]: https://help.maxon.net/rg/en-us/Content/html/07-Trapcode-Particular-preview-pane.html?TocPath=Form%7CTrapcode+Particular%7C_____7
[src-pg0]: https://help.maxon.net/rg/en-us/Content/html/19-Trapcode-Particular-emitter-layer-emitter.html
[src-pg2]: https://help.maxon.net/rg/en-us/Content/html/15-Trapcode-Particular-emitter.html?TocPath=Particles+and+3D%7CTrapcode+Particular%7C_____16
[src-pl0]: https://docs.rowbyte.com/plexus/
[src-pl2]: https://www.rowbyte.com/plexus/
[src-pp0]: https://www.videocopilot.net/assets/public/ckfinder/userfiles/files/Install%20Guides/Optical%20Flares%20Install_MAC.pdf#page=4
[src-pr0]: https://help.maxon.net/rg/en-us/Content/html/Primatte-Keyer.html?TocPath=Unmult%7CPrimatte+Keyer%7C_____0
[src-ps0]: https://help.maxon.net/rg/en-us/Content/html/48-Trapcode-Particular-global-controls.html?TocPath=Form%7CTrapcode+Particular%7C_____48
[src-ps1]: https://help.maxon.net/rg/en-us/Content/html/30-Trapcode-Particular-physics-simulations.html
[src-qm1]: https://borisfx.com/products/continuum/
[src-r21]: https://revisionfx.com/products/rsmb/after-effects/
[src-rg1]: https://support.maxon.net/hc/en-us/articles/23987275556764-Red-Giant-Compatibility
[src-ri0]: https://docs.blaceplugins.com/branches/mp3/neural-enhancement-suite.html
[src-rs0]: https://revisionfx.com/downloads/reelsmart-motion-blur-v5-after-effects-premiere-pro-copy-copy/release-notes/
[src-sa1]: https://www.videocopilot.net/blog/2016/03/new-plug-in-saber-now-available-100-free
[src-sb1]: https://borisfx.com/documentation/sapphire/ae/general-info/
[src-sh0]: https://help.maxon.net/rg/en-us/Content/html/04-3D-Stroke-interface-overview.html
[src-sk1]: https://blog.adobe.com/en/publish/2017/06/21/adobe-acquires-mettles-skybox-plug-ins
[src-sp2]: https://borisfx.com/documentation/sapphire/ae/transition/
[src-sr1]: https://support.borisfx.com/hc/en-us/articles/10056252649741-What-are-the-System-Requirements-for-Sapphire
[src-ss0]: https://www.youtube.com/watch?v=eV_TXLhyugE
[src-st0]: https://superluminal.tv/user-guide
[src-st1]: https://superluminal.tv/downloads/stardust
[src-t21]: https://revisionfx.com/faq/key-install-no-internet/
[src-tg2]: https://help.maxon.net/rg/en-us/Content/html/28-Form-audio-react.html
[src-tw0]: https://revisionfx.com/downloads/twixtor-v6-after-effects-premiere-pro-copy-copy/release-notes/
[src-tw2]: https://revisionfx.com/products/twixtor/after-effects
[src-u20]: https://docs.blaceplugins.com/neural-enhancement-suite.html
[src-u30]: https://blaceplugins.com/product/neural-enhancement-suite/
[src-un0]: https://help.maxon.net/uni/en-us/Content/html/glitch-transition.html
[src-un1]: https://help.maxon.net/rg/en-us/Content/html/Stylize_glitch.html
[src-v20]: https://www.videocopilot.net/support/category/plugins/
[src-v30]: https://www.styleframe.ai/blog/after-effects-element-plugin
[src-w20]: https://borisfx.com/products/mocha-pro
[src-w21]: https://support.borisfx.com/hc/en-us/articles/10056748534285-Mocha-Pro-Tech-Specs
[src-z21]: https://support.maxon.net/hc/en-us/articles/4402060524818-Which-products-are-compatible-with-the-Maxon-App
