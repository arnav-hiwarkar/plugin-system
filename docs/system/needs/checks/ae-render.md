# Check of ae-render.md

12 December 2026 · Independent check of [ae-render.md](../ae-render.md) · Review of research, not a plan of record

## 1 Verdict on the research file

- Trust the product anatomy. 17 of 22 product claims I checked hold. One is wrong, three are unsupported.
- Trust the arithmetic. Every footprint and limit I recomputed (4K and 8K planes, 298,598,400 texels) is right.
- Trust most citations. 32 of 38 "the design provides this" claims are confirmed. Five are weak, one is wrong.
- Do not trust the scope of several losses. The file finds the right gaps but sizes six losses too small.
- The largest misses are cross-cutting limits: the 1 GiB outstanding-work pool, the 256 MiB device cap per step,
  whole-value placement data writes under the 2 MiB tool and 8 MiB draft caps, and a 64 MiB document total.
- `nest@1` is cited as if it were a contract. It is one registry row with no plan op, SDK type or saved form.
- No verdict category changes. 13 Buildable, 13 with loss, 2 Blocked still stand, with six losses widened.
- Five of the twelve gaps need restating. I add five gaps. The two Blocked verdicts are correct.
- The nine reported contradictions: seven confirmed, one confirmed only as a naming mismatch, one not a contradiction.
  I add two.
- Use it as a map of where AE products hit the design. Do not use its Buildable lines as admission promises above 4K.

## 2 Product facts checked

Read on 2026-12-12 for every row. "Line" is the line in ae-render.md. Sources are in §7 by key.

| # | Claim in the file | Line | Verdict | Source |
|---|---|---|---|---|
| 1 | Particular has pre-run and simulation sampling; Particular motion blur samples position over the shutter | 118 | Confirmed. Pre Run is a global control in seconds. Motion Blur Samples default to 16 | [w1], [w2] |
| 2 | Particular offers flocking | 111 | Confirmed. Particular 5 added Attract, Separate, Align and Meander behaviours | [w3], [w4] |
| 3 | Element 3D V2 adds shadows, occlusion and dynamic reflection maps | 175 | Confirmed, incomplete. V2 shadows and AO are **ray-traced on the GPU through OpenCL**, with a shadow-map option | [w5] |
| 4 | Element texture pressure matters | 182 | Confirmed. Maps are capped at 2048² by default, up to 8192². Oversized textures render black | [w6] |
| 5 | Element imports OBJ and C4D models | 172 | Confirmed. Models of 1M+ faces load slowly; C4D needs Melange saving | [w6] |
| 6 | Optical Flares outputs up to 32 bpc; GPU optional | 211 | Confirmed. Custom textures can be still or animated layers | [w7] |
| 7 | Saber lists 50 presets | 242 | Confirmed for the current page. The 1.0 release listed 25 | [w8] |
| 8 | Sapphire: "Recommended system memory starts at 8 GB" | 273 | **Wrong.** 8 GB is the minimum. 16 GB or more is preferred | [w9] |
| 9 | Sapphire renders on CPU without a GPU | 273 | **Unsupported.** The requirements I found do not say so | [w9] |
| 10 | Continuum warns that 4K or larger clips can trigger CPU fallback | 303 | Confirmed | [w10] |
| 11 | Deep Glow: choose "an exponential falloff" | 383 | **Unsupported.** The vendor describes inverse-square falloff | [w11] |
| 12 | Deep Glow: "GPU acceleration documented" | 393 | Confirmed, understated. The vendor says it needs a GPU and does not run on CPU-only render nodes | [w11] |
| 13 | Twixtor V8 includes a neural estimator | 414 | Confirmed. DNN mode, AE build 8.0.3 (third-party changelog, vendor beta notice) | [w12], [w13] |
| 14 | RSMB V7 adds previous/next tracking and depth ordering | 445 | Confirmed | [w14] |
| 15 | Neat Video radius two is the current frame and two each side | 481 | Confirmed. The v6 AE default radius is 2. Secondary sources give 5 as the maximum | [w15], [w16] |
| 16 | Neat Video on AE Windows: 4K min 12/4 GB, rec. 24/8 GB; 8K min 48/8, rec. 96/24 GB | 482 | Confirmed from the vendor's AE guide summary. Apple figures not checked | [w17] |
| 17 | Mocha Pro 2025 lists 16 GB or more RAM | 513 | **Unsupported.** The tech-spec page I reached lists GPUs and OS, not 16 GB | [w18] |
| 18 | Mocha ML has separate GPU requirements | 513 | Confirmed. NVIDIA compute 6.0+ or AMD PRO; CPU fallback much slower | [w18] |
| 19 | The Mocha project stays in the host effect | 505 | Confirmed. Several sessions can live in one AE project | [w19] |
| 20 | Primatte: automatic detection, backing samples, clean background, restore foreground, spill | 565 | Confirmed (Auto-Analyze, Clean BG and FG Noise, Spill Sponge) | [w20] |
| 21 | Plexus 3 has a sound effector and OBJ file sequences | 597 | Confirmed. The OpenGL link to depth of field (line 604) is not established; OpenGL is the renderer requirement | [w21] |
| 22 | Stardust: CPU and GPU options, cache folders beside projects, frozen mode, volumes from particles or VDB | 627 | Confirmed. Volume cache modes are Off, On and Freeze | [w22], [w23] |
| 23 | Red Giant Windows baseline 4 GB VRAM | 74 | Confirmed. A separate page asks 4 GB for 4K output | [w24] |
| 24 | AutoFill 2 Style Builder combines up to five layers in one instance | 903 | Confirmed | [w25] |
| 25 | ProEXR 2.0 brings Cryptomatte to AE | 749 | Confirmed. Click-to-pick behaviour not found in what I read | [w26] |

Not checked, and so not counted: Depth Scanner 2 requirements (line 727) and Neural Enhancement Suite thresholds
(line 879). My searches did not reach the vendor pages. Treat both as unverified by this check.

Count: 25 rows, 22 distinct products and versions. Wrong 1 (row 8). Unsupported 3 (rows 9, 11, 17). Two rows are
confirmed but understate a fact that matters for a verdict: row 3 (ray tracing) and row 12 (GPU required).

## 3 Design citations checked

"Confirmed" means the cited section states the capability as a contract. "Weak" means it only mentions it.
"Wrong" means the section does not provide it. "Missed" means another section changes the reading.
Paths are relative to `docs/system/`.

### "Our design provides this" claims

| # | Claim in the file (line) | Verdict | What I relied on |
|---|---|---|---|
| 1 | `temporal@1` reads other times and shutter (127, 429) | Confirmed | kinds.md:1842 "Reads of the bound input at other times … shutter interval and samples" |
| 2 | `feedback@1` carries causal state with checkpoints (127, 1021) | Confirmed for images, weak for records | kinds.md:1843; sdk.md:744 gives only "the output of the previous local frame" |
| 3 | `gpu-compute@1` gives storage and compute (127, 1099) | Confirmed | compute.md:452 "`gpu-compute@1` adds compute passes and storage buffers" |
| 4 | `draw@1` draws host buffers with depth; the plugin never holds the device (193) | Confirmed | kinds.md:1853; spine 00-spine.md:239–242 |
| 5 | Host `particles` and `sprites` graph nodes (129) | Confirmed | compute.md:410–411 |
| 6 | Checkpoint birth attributes and replay on seek (129–130) | Confirmed | compute.md:903–921 "Seek to step n by finding the greatest valid checkpoint" |
| 7 | Replay limits 32 interactive and 4,096 offline steps (1091) | Confirmed | compute.md:918 |
| 8 | Draw limits: 1,048,576 instances, 4,194,304 triangles, 8 textures (1079–1081) | Confirmed | compute.md:617, 621 |
| 9 | No raw atomics, barriers or shared variables (1081) | Confirmed | compute.md:631 "Ban raw sampling, stores, atomics, barriers, shared variables" |
| 10 | Guest span 64 MiB, instance 128 MiB, 256 MiB device per step, 64 MiB per storage array, 268,435,456 texels (95–96) | Confirmed | compute.md:303, 619, 856; permissions.md:1036 |
| 11 | `ui.page` workspace with Preview, FrameViewer, Viewer3d (131, 192, 520) | Confirmed in kinds and ui, **missed** in EC | kinds.md:1448; ui.md:781; but apps/effectcraft.md:92 offers `ui.page` only for "preferences or render settings" |
| 12 | Viewer3d for picks and Preview for the actual material (192) | Confirmed, with a limit the file underplays | kinds.md:1889 "Picks only"; Viewer3d shows host-drawn meshes, not the plugin's shading |
| 13 | EC does not advertise `view3d@1` (193) | Confirmed | kinds.md:1877 offered by MC, TC, SO, CC |
| 14 | `asset.model` is for inference only (196, 1105) | Confirmed | kinds.md:1794 "A model file for the host inference service" |
| 15 | `outputs@1` typed extra outputs, at most 16 (1035) | Confirmed | kinds.md:1848; compute.md:300 |
| 16 | `aux-channels@1` for vectors, depth, IDs (429, 459, 765) | Confirmed | kinds.md:1846 |
| 17 | `scene@1` gives camera and lights at sample times (1025) | Confirmed for Processors, weak for sessions | kinds.md:1847; document-api.md:929–930 offers `camera` and `mesh` reads but no light read |
| 18 | `geometry@1` gives masks, glyphs, meshes (248, 917) | Confirmed | kinds.md:1845 |
| 19 | `layers@1` reads peer layers with M (399) | Confirmed | kinds.md:1844; sdk.md:742 "`Layers` derives the `media.read` permission" |
| 20 | `interact@1` for on-canvas session code (218, 431) | Confirmed | kinds.md:1851; D42 |
| 21 | Host `flow`, `frame_blend`, `motion_blur`, `motion_vectors` (430, 460) | Confirmed | compute.md:355, 398–400 |
| 22 | Host `frequency_convolve`, `mips`, `brightness_curve`, `add_light` (400) | Confirmed | compute.md:402, 386, 345, 375 |
| 23 | Host `screen_key`, `despill`, `matte_levels` (552) | Confirmed | compute.md:391–393 |
| 24 | Host `components`, `flood_fill`, `path_mask` (917) | Confirmed | compute.md:405–407 |
| 25 | Host `lens`, `warp`, `transform` (797) | Confirmed | compute.md:340, 384–385 |
| 26 | `nest@1` hosts nested children with exposed parameters (278, 1068) | **Weak** | kinds.md:1855 is one registry row. compute.md:239 plan `Op` has no child-entry form. sdk.md has no `Nest` marker. kinds.md:2266 leaves cross-package nesting open |
| 27 | Placement data D32, at most 16 MiB, written with E (64) | Confirmed, with a missed tighter limit | persistence.md:371 "Charge applicable smaller transaction and invocation limits on writes"; 994 whole-value rule |
| 28 | Job with progress, cancel, frozen reads, one final transaction (520, 1048) | Confirmed | kinds.md:1526 |
| 29 | `tool.pointer` with staged transaction and one undo (581, 703) | Confirmed | kinds.md:1496–1517 |
| 30 | `command` with `preview@1` (672, 796) | Confirmed | kinds.md:1871 |
| 31 | `taps@1` for scopes, needs M (371) | Confirmed for the app viewer, weak for a Preview widget | ui.md:611–617 taps "the app's viewer output"; no tap of a page's own Preview |
| 32 | `inference@1` admission: ONNX subset, 128 MiB weights, 8 billion MACs (1088) | Confirmed | compute.md:1016–1025 |
| 33 | `extent@1` only in export-only slots, absent from EC (893) | Confirmed | kinds.md:1849 offered by LC and FC export stages |
| 34 | `asset.preset`, `asset.lut` (131, 372) | Confirmed | kinds.md:1780–1781 |
| 35 | Missing-generator and missing-effect fallbacks (65) | Confirmed | kinds.md:447, 472 |
| 36 | A §9: no network or account route inside an effect (1114) | Confirmed | permissions.md:830–832 "Plugins have no network access until the owner decides otherwise" |
| 37 | S §8 explicit Freeze for final pictures (645) | Confirmed | persistence.md:810–847 |
| 38 | S §10 "keep setup in bounded document data" for Newton (676) | **Wrong citation** for a command's setup. Weak fit | persistence.md:883, 895–896 is the DataBag (64 KiB per value, 8 MiB per package). It fits a small setup, so the claim survives, but the cited cap is 64 KiB per value, not "bounded document data" generally |

Count: 38 claims. Confirmed 32, of which row 11 hides a missed contradiction with EC §2 and row 27 misses a
tighter limit. Weak 5 (rows 2, 12, 17, 26, 31). Wrong 1 (row 38).

### Citations behind the gaps

| Gap | Cited section | Verdict | Note |
|---|---|---|---|
| G-AER-01 | C §9, K §2.13 | Confirmed | compute.md:1020–1021 names the exact operator list. Missing: Softmax, Sigmoid, Exp, Div, Sub, layer normalisation, transposed convolution, depth-to-space, rank above 4 |
| G-AER-02 | C §§3–5, 7 | Confirmed | compute.md:487 "No arbitrary contested stores" and 631 ban atomics. No host sort, bin or neighbour op in §4 |
| G-AER-03 | D §10, E §4, K §3.2 | Confirmed, partly missed | kinds.md:1845 already includes "mesh assets … at a time"; document-api.md:929 reads a mesh by id. What is missing is a frame map and topology change, as the file says |
| G-AER-04 | C §§2–3, K §3.2 | Confirmed | compute.md:302 "32 distinct temporal samples within ±10 local seconds"; 303 texel cap |
| G-AER-05 | K §§2.1, 3.2, C §3, S §§2–3 | Confirmed, understated | See citation 26: nothing defines `nest@1` beyond its row |
| G-AER-06 | D §§5, 10, S §2 | Confirmed, understated | persistence.md:378 caps all placement data in a document at 64 MiB; 994 whole-value writes |
| G-AER-07 | D §5, C §10, S §§2, 5 | Confirmed | document-api.md:547–551 revalidates a job against the current revision, not against changed media under a committed solve |
| G-AER-08 | U §§2, 5, E §4 | Confirmed | apps/effectcraft.md §4 keeps manifest hashes and rank pairs but no picker returns them |
| G-AER-09 | K §3.2, E §4 | **Missed, partly** | apps/effectcraft.md §4 table lists "Sound … bound sample span, rate and channels" as a plan input, but no registry extension carries audio into a raster kind. It is a registry gap, not an absent idea |
| G-AER-10 | D §7.2, E §4 | Confirmed | document-api.md:694 time map is per clip; no shared map with an audio placement |
| G-AER-11 | C §§2, 9, S §8 | Confirmed | D22 and compute.md:980 "Volume buffers wait for a fixture" |
| G-AER-12 | E §§2–4, C §2 | Confirmed | kinds.md:307 output grid rule; kinds.md:1849 |

## 4 Verdicts retested

### The five cases the lead asked about

**Particular and Stardust with `feedback@1`, `gpu-compute@1` and `draw@1`.** The route exists and is complete for
bounded systems. It does not reach production counts with history and motion blur as stated.

- State size. One storage array is at most 64 MiB (compute.md:619), so about 1,048,576 records of 64 bytes.
  Four author storage buffers raise that to about four million if the state splits cleanly.
- Device memory per step. A 1M-particle ping-pong state (two 61 MiB arrays) plus a 4K colour output (126.56 MiB)
  and depth (31.64 MiB) is about 280 MiB. That is above the 256 MiB default for new device allocations per placement
  step (compute.md:619) unless the draw is tiled with scissor. So "1M particles at 4K in one pass" is at the cap.
- History. Evictable compute memory starts at a quarter of the 1 GiB pool (compute.md:1055–1057), about 256 MiB.
  A 64 MiB state keeps about four checkpoints resident. Private disk cache is 64 MiB per entry (compute.md:1058).
  A long shot therefore seeks by replay, bounded by 32 steps per interactive slice. Particular itself re-simulates on
  seek, so this is near parity for Particular and a loss for Stardust, which keeps a simulation cache on disk.
- Motion blur. Particular samples position and rotation 16 times per frame by default [w2]. The design evaluates
  fractional times "against immutable bracketing states" and never advances on a shutter sample
  (compute.md:913–914). That gives linear motion between steps. Curved motion inside a frame needs a higher step
  rate, which multiplies replay cost. 16 draws of 1M sprites also need splitting under 64 million covered sample
  visits per submission (compute.md:621).
- Flocking. Particular 5's Attract, Separate and Align need neighbour queries [w3]. Atomics, barriers, shared
  memory and contested stores are banned (compute.md:487, 631), and the host library has no sort or bin op. So
  flocking at scale is unbuildable, as G-AER-02 says.
- Sprite time sampling (not in the file). Particular's default sprite mode, Random - Loop, and the Split Clip modes
  give each particle a different frame of the sprite layer [w1]. `layers@1` resolves a layer "at a time"
  (kinds.md:1844) and a plan admits 32 distinct temporal samples (compute.md:302). A split clip of 100 frames cannot
  be read live. A packaged sprite atlas works. This is a new loss for P01 (G-AER-16).
- Stardust volumes. A dense 256³ f32 channel is exactly 64 MiB, so small volumes ray-march under `gpu-compute@1`.
  512³ does not fit, VDB import waits for D22, and the frozen volume cache has no home. The file's loss is right.

Verdicts: P01 and P18 stay **Buildable with a named loss**. P01's loss widens to sprite time sampling and to
practical counts near one million at 4K.

**Element 3D without the plugin holding the device.** The renderer core can be built: forward or deferred passes
with `draw@1`, shadow maps by drawing from a light, SSAO in fragment passes, instancing up to 1,048,576 per draw.
The file misses four concrete things the product does.

- V2 shadows and AO are ray-traced through OpenCL [w5]. The host `ray_cast` is CPU only (compute.md:413). A WGSL
  BVH traversal runs into 4,096 loop entries and 65,536 weighted operations per invocation (compute.md:615–616).
  Only shadow maps and screen-space AO are available. That changes the look (G-AER-17).
- Materials need several maps each (diffuse, specular, normal, reflection, illumination) plus environment and
  shadow maps. Eight sampled textures per pass and 16 custom shader nodes per plan (compute.md:617, 300) force
  atlasing or a deferred G-buffer. A 4K G-buffer of four `rgba16f` targets plus depth is about 285 MiB, above the
  256 MiB step cap, so it must be tiled.
- Scene Setup is an interactive 3D editor with live material shading and object manipulation. Viewer3d is "Picks
  only" and shows host meshes (kinds.md:1889). Preview re-runs the plan on each change. EC offers no `view3d@1`.
  There is no plugin-shaded orbit view (G-AER-15).
- Element 2.2 renders multi-pass motion blur [w5]. The sheet (line 188) omits `temporal@1` for shutter samples.
  A generator may take `temporal@1` for shutter (kinds.md:470), so this is a sheet error, not a design gap.
- Model storage. kinds.md:1910 puts imported models "into placement data". A 1M-face model [w6] with positions,
  normals and UVs is about 28 MB, above 16 MiB. It must be a managed asset read through `geometry@1`, as the sheet
  says. The kinds example is the one that is wrong.

Verdict: P03 stays **Buildable with a named loss**. The loss now includes ray-traced shading, the editor viewport and
large material sets.

**Mocha with its own window, spline tools and large data.** A short planar track fits. The data limits are tighter
than the file says.

- Placement data is replaced whole (persistence.md:994), and writes are charged to "applicable smaller transaction
  and invocation limits" (persistence.md:371). A tool delivers at most 2 MiB per call and a command 8 MiB of draft
  (permissions.md:1037, 1040). So a spline drag that rewrites the blob can only commit a blob up to about 2 MiB.
  Only a job (64 MiB per chunk) can write the full 16 MiB.
- All placement data and frame payloads in a document share 64 MiB (persistence.md:378). Four full Mocha instances
  fill a project. AE users keep several Mocha sessions in one project [w19].
- A job defaults to 10 minutes elapsed and 4,096 host calls, 256 per unit (permissions.md:1041, 1049). Session media
  chunks default to 4 MiB (document-api.md:1223). Tracking a long 4K shot needs reduced, cropped reads and a
  `batch@1` resume, or it hits those caps.
- Mocha's ML tools need NVIDIA compute 6.0 or AMD PRO GPUs [w18]. They are outside the C §9 operator set.
- The Remove module needs clean frames from anywhere in the shot. That is beyond ±10 s and 32 samples.

Verdict: P14 stays **Buildable with a named loss**. G-AER-06 must say 2 MiB per interactive write and 64 MiB per
document, not 16 MiB.

**Twixtor and Neat Video in the temporal limits.**

- Twixtor's speed mode reads source time `s × t`. At 25 % speed the offset `0.75 t` leaves the ±10 s window once
  output time passes 13.3 s, that is after only 3.3 s of source. The window is the plan limit (compute.md:302;
  sdk.md:741). This is the product's central workflow, not an edge case, so G-AER-04 ranks too low for AE.
  DNN mode [w12] needs operators outside C §9.
- Neat Video radius 2 is five frames; secondary sources give radius 5 as the maximum [w16]. Radius 4 at 8K is
  nine frames and crosses the texel cap; radius 5 at 4K is eleven frames, 91,238,400 texels, inside the cap. But
  eleven 4K float frames are 1.39 GiB, above the 1 GiB pool, so the plan must tile. Motion compensation uses `flow`,
  a global pass (compute.md:355) that cannot tile. At 8K one luma pyramid pair is about 338 MiB, above the
  256 MiB step cap for shader work.

Verdicts: P11 and P13 stay **Buildable with a named loss**. Both losses widen.

**Sapphire's effect builder on `nest@1`.** The sheet's route does not exist yet. `nest@1` has a registry row
(kinds.md:1855) and nothing else: the plan wire form has `Host`, `Shader` and `Kernel` ops only (compute.md:239),
the SDK has no marker, and persistence has no child identity. The builder's published controls also need
placement-specific names and counts, but parameters are a static schema written at build time (ui.md:168; D1).

A rescue exists without `nest@1`. One entry interprets its own package's effect library as a node graph stored in
placement data, edited in a `ui.page` with NodeGraph, and exposes a fixed pool of generic animatable parameters
shown with `show_if`. That loses user-named published controls, third-party children and graphs larger than
128 plan nodes and 16 custom shader nodes (compute.md:298–300).

Verdict: P06 stays **Buildable with a named loss**, by that rescue, not by the sheet's `nest@1` route.

**Machine-learning products.** P21 and P26 are rightly Blocked. Depth and super-resolution networks in common use
need Softmax, Sigmoid, normalisation, division or learned upsampling. C §9 admits Conv, Add, Mul, Relu, Clip,
Concat, Reshape, Transpose, MaxPool, MatMul and bilinear Resize up to rank 4 (compute.md:1020–1021). Native
plugins for third parties are a non-goal, so no vendor runtime can stand in. A job bake does not help: the model is
the block. A vendor-trained network restricted to that operator set would be a new product, as the file says.

### Every verdict

"Break" names something the real product does that the sheet cannot do. "Held" means I could not break it.

| P | Product | File verdict | Retest | Result |
|---|---|---|---|---|
| 01 | Particular | Loss | Sprite time sampling, ~1M at 4K per pass, curved sub-frame motion | Loss, widened |
| 02 | Form | Loss | Held. Static OBJ and baked audio keys fit | Loss |
| 03 | Element 3D | Loss | Ray-traced shadows and AO, editor viewport, materials over 8 textures | Loss, widened |
| 04 | Optical Flares | Buildable | Held. Animated texture layers are `layers@1` at current time | Buildable |
| 05 | Saber | Buildable | Held. Live text outlines come from `geometry@1` | Buildable |
| 06 | Sapphire | Loss | Sheet route via `nest@1` unspecified; rescue as single entry | Loss, route replaced |
| 07 | Continuum | Loss | Held. Same state limits as P01 | Loss |
| 08 | Universe | Buildable | Held | Buildable |
| 09 | Looks | Buildable | Scopes of the designer's own Preview have no tap. Weak, not a break: the app viewer shows the draft | Buildable |
| 10 | Deep Glow | Buildable | Held at 4K. At 8K a full plane exceeds the 256 MiB shader step cap; `mips` and FFT are global | Buildable to 4K |
| 11 | Twixtor | Loss | ±10 s cuts the central speed-mode workflow; DNN mode | Loss, widened |
| 12 | RSMB | Buildable | Held at 4K. 8K `flow` pair exceeds device cap and pool | Buildable to 4K |
| 13 | Neat Video | Loss | 1 GiB pool and global flow at wide radius | Loss, widened |
| 14 | Mocha Pro | Loss | 2 MiB interactive write, 64 MiB per document, job caps | Loss, widened |
| 15 | Keylight-class | Buildable | Held | Buildable |
| 16 | Primatte | Buildable | Held. The input-stage sample read for a tool is implied, not named | Buildable |
| 17 | Plexus | Loss | Held | Loss |
| 18 | Stardust | Loss | Held; disk simulation cache also lost | Loss |
| 19 | Newton 4 | Buildable | Held. Bake fits draft and key limits | Buildable |
| 20 | Lockdown | Loss | Held; same write caps as P14 | Loss |
| 21 | Depth Scanner 2 | Blocked | No rescue: operator set | Blocked |
| 22 | Cryptomatte | Loss | Held | Loss |
| 23 | Lens Distortion Matcher | Buildable | Held | Buildable |
| 24 | FilmConvert | Buildable | Held. Scanned grain plates, if large, would be outside assets (unverified) | Buildable |
| 25 | Data Glitch | Buildable | Held | Buildable |
| 26 | Neural Enhancement | Blocked | No rescue: operator set; no `extent@1` in EC | Blocked |
| 27 | AutoFill 2 | Loss | Held | Loss |
| 28 | 3D Stroke | Buildable | Held | Buildable |

Changed: 0 down, 0 up. Losses widened: 6 (P01, P03, P11, P13, P14, plus P06's route). Bounded to 4K: 2 (P10, P12).
Rescued Blocked: 0. Final count: 13 Buildable, 13 Buildable with a named loss, 2 Blocked.

The section 4 inventory rows inherit these findings: 002–003 and 028 depend on the `nest@1` rescue; 027 and 037
on the Mocha write caps; 050 and 061 on G-AER-04 and G-AER-13.

## 5 Gaps: confirmed, corrected, rejected, added

### The file's twelve

| Gap | Real | Precise | Smallest change | Conflicts | Owner | Finding |
|---|---|---|---|---|---|---|
| G-AER-01 models | Yes | No | No | None | Yes | Correct. C §9 already publishes admission. The gap is the operator set. Name the missing operators and add them by fixture |
| G-AER-02 neighbours | Yes | Yes | Yes | None | Yes | Confirmed. Add that the ban on atomics and contested stores is what forces a host op |
| G-AER-03 mesh sequences | Yes | Yes | Yes | None | Yes | Confirmed. Also fix kinds.md:1910, which stores models in 16 MiB placement data |
| G-AER-04 temporal reach | Yes | Yes | Yes | None | Yes | Confirmed. Rank higher: it cuts Twixtor's main mode. Also settle 32 vs 64 samples |
| G-AER-05 nested graphs | Yes | No | No | None | Yes | Correct. `nest@1` needs a whole contract: plan op, SDK type, child identity, saved form, plus dynamic published controls. Large, not Medium |
| G-AER-06 large track data | Yes | No | Yes | None | Yes | Correct. State the real caps: 2 MiB tool, 8 MiB command, 64 MiB per document |
| G-AER-07 stale solves | Yes | Yes | Yes | None | Yes | Confirmed |
| G-AER-08 ID picker | Yes | Yes | Yes | None | Yes | Confirmed |
| G-AER-09 live audio | Yes | Yes | Yes | None | Yes | Confirmed as a registry gap; EC §4 already lists sound reads |
| G-AER-10 joined retime | Yes | Yes | Yes | None | Yes | Confirmed |
| G-AER-11 volumes | Yes | Yes | Yes | None | Yes | Confirmed. It is a deferral D22 already made |
| G-AER-12 original grid | Yes | Yes | Yes | None | Yes | Confirmed. Low value while P26 stays blocked on G-AER-01 |

None of the proposals adds network, in-process native code, a second gate or code run at open.
None conflicts with a decision. G-AER-12 explicitly keeps D12. Rejected: none.

### Added

- **G-AER-13 · Large-frame admission.** A single 8K RGBA32F plane is 506.25 MiB. The shader step cap is 256 MiB
  (compute.md:619) and outstanding work is the smaller of 1 GiB and one eighth of RAM (compute.md:1055).
  Global host ops (`flow`, `mips`, `fft`, `frequency_convolve`, `distance`, `components`)
  cannot tile. The chapters do not say whether host graph nodes count against the shader cap. The file states the
  8K fact (line 13) but never applies it to a verdict.
- **G-AER-14 · Stream checkpoint retention.** About 256 MiB of evictable compute memory and 64 MiB of private disk
  per entry (compute.md:1055–1058) keep only a few checkpoints of a large simulation. Stardust keeps a disk cache
  today [w22].
- **G-AER-15 · Plugin-shaded 3D editor view.** Viewer3d shows host meshes and picks only; Preview re-runs the plan;
  EC offers no `view3d@1`. Element's Scene Setup, Stardust's model view and Plexus's object view need an orbit view
  of the plugin's own render.
- **G-AER-16 · One layer at many times.** Particle sprites with per-particle time offsets need many frames of one
  layer per evaluation. `layers@1` resolves at a time and a plan admits 32 samples.
- **G-AER-17 · GPU ray queries.** `ray_cast` is CPU only and shader loops stop at 4,096 entries. Ray-traced shadows
  and AO in Element V2 have no route.

### The gap list I stand behind

| Rank | Id | Statement | Products blocked or reduced | Proposed change | Owning chapter | Size | Owner |
|---|---|---|---|---|---|---|---|
| 1 | G-AER-02 | No scalable neighbour or worklist schedule without atomics or contested stores | P01, P03, P07, P17, P18, P27 | Host sort, bin, prefix-count and stable bucket ops with costed admission | compute.md §§4–5, 7 | Large | Yes |
| 2 | G-AER-04 | Temporal reads stop at ±10 s and 32 samples, and texel and pool caps stop wide windows | P11, P13, P14, P21 | Separate source-map anchors from local support; host reduction over bounded frame batches; one sample limit in all chapters | compute.md §§2–3, kinds.md §3.2, sdk.md §5.1.5 | Large | Yes |
| 3 | G-AER-01 | The C §9 operator set cannot run common depth, flow or upscale networks | P06, P11, P14, P20, P21, P26 | Add Softmax, Sigmoid, Exp, Div, Sub, normalisation, transposed convolution and depth-to-space by fixture | compute.md §9 | Large | Yes |
| 4 | G-AER-05 | `nest@1` has no contract, and parameters cannot be published per placement | P06, P17, P18; EC002–003, 028 | Plan op for a child entry, child id plus parameter id, saved form, cycle rules; a bounded pool of placement-labelled parameters | kinds.md §3.2, compute.md §3, sdk.md, ui.md §2, persistence.md §§2–3 | Large | Yes |
| 5 | G-AER-13 | 8K planes and global ops do not fit the device cap and work pool | P10, P11, P12, P13, P27, P01, P03 | Say whether graph nodes count against 256 MiB; tiled pyramid and FFT variants or a measured larger offer; or state 8K is out of v1 | compute.md §§4–5, 10; permissions.md §13 | Medium | Yes |
| 6 | G-AER-06 | Placement data is rewritten whole under 2 MiB tool and 8 MiB command caps, and shares 64 MiB per document | P13, P14, P20 | Paged, typed placement data with per-page writes, its own document quota and undo retention rule | persistence.md §2, document-api.md §5 | Large | Yes |
| 7 | G-AER-14 | Large simulation state keeps only a few checkpoints | P01, P07, P18 | A declared, user-visible checkpoint disk quota per placement, disposable | compute.md §§7, 10; permissions.md §6 | Medium | Yes |
| 8 | G-AER-03 | No timed mesh sequence with topology change and materials | P02, P03, P17, P18 | Managed mesh at a tick with frame map and topology digest; start with OBJ | kinds.md §3.2, document-api.md §10 | Medium | Yes |
| 9 | G-AER-15 | No interactive view of a plugin's own 3D render | P03, P17, P18 | Preview with a host-owned orbit camera override; EC offers `view3d@1` in its workspace | ui.md §3.5, apps/effectcraft.md §2 | Medium | Yes |
| 10 | G-AER-07 | A committed solve can outlive the media it was made from | P14, P20 | Input fingerprints and clock map on analysis data; host compares before use | document-api.md §5, persistence.md §§2, 5 | Medium | Yes |
| 11 | G-AER-16 | One layer cannot be read at many times per evaluation | P01, P02 | Host layer-to-atlas node over a bounded frame range, charged once | kinds.md §3.2, compute.md §3 | Medium | Yes |
| 12 | G-AER-17 | No GPU ray queries | P03 | Host GPU BVH and bounded ray batch node, twin of `ray_cast` | compute.md §4 | Medium | Yes |
| 13 | G-AER-08 | A click on an ID matte loses its namespace | P22 | Host auxiliary picker returning manifest, name, raw id and ranked coverage | ui.md §5, apps/effectcraft.md §4 | Small | Yes |
| 14 | G-AER-09 | No registry extension carries live audio into a raster kind | P17, P02 live | Bounded audio input on `layers@1` or a new extension, with M | kinds.md §3.2 | Medium | Yes |
| 15 | G-AER-10 | Picture and embedded sound can retime differently | P11 | One host output-to-source map shared by both placements | document-api.md §7.2 | Medium | Yes |
| 16 | G-AER-11 | No typed sparse volumes or frozen intermediates | P18 | Bounded host volume reader, as D22 already plans | compute.md §§2, 9 | Large | Yes |
| 17 | G-AER-12 | No original-grid binding for enlargement | P26 | Command-created destination bound to source grid; export-only `extent@1` separately | apps/effectcraft.md §§2–4 | Medium | Yes |

## 6 Confirmed contradictions between chapters

The file reports nine. Its sixth row (own data, own frames, kinds §4 rows 2 and 7, EC §8) is split here into rows 5–7.
Rows 1–11 are the reported nine; rows 12 and 13 are added.

| # | Files and sections | What each says | Status |
|---|---|---|---|
| 1 | decisions.md D39; kinds.md:291 and :1852; sdk.md:1793 vs compute.md:452 and 00-spine.md:239 | D39 and compute: core is fragment only, compute needs `gpu-compute@1`. kinds §2.1 says the core has "full-screen fragment and compute passes"; the kinds registry says `gpu-compute@1` is "beyond the core compute passes"; sdk §6.3 lists `craft_compute` under the `image` interface with no extension | Confirmed (reported). Listed in decisions.md pending fixes |
| 2 | decisions.md D43 vs kinds.md §3.2 | D43 makes `anim@1` a registry extension. The 40-row list (kinds.md:1842–1881) has no `anim@1`; ui.md:253 relies on it | Confirmed (reported). Listed in pending fixes |
| 3 | kinds.md:1842 and the §1.5 offer example vs compute.md:302 and sdk.md:741 | Registry: ≤ 64 samples per plan; the offer example has `max_samples: 64`, `max_distance_frames: 120`. Compute and SDK: 32 samples within ±10 s | Confirmed (reported) |
| 4 | sdk.md:735–746 vs compute.md:1317 and kinds.md §1.6 | SDK `Feedback` returns only the previous output image. Compute uses `history_array` typed records; kinds calls Stream state "a state buffer" | Confirmed (reported) |
| 5 | sdk.md:2047 vs permissions.md:146 and document-api.md:536–537 | SDK: `common::OwnData` needs no permission. Permissions and document API: placement data writes need `document.edit` | Confirmed (reported) |
| 6 | sdk.md:2047 and sdk.md §5.14 vs document-api.md:1215 and kinds.md §2.10 | SDK: a job reads its placement's input frames under `media::OwnFrames`, no grant. Document API: `media.read` gates each extra frame; kinds: jobs typically need `media.read` | Confirmed (reported) |
| 7 | kinds.md:1914 vs apps/effectcraft.md EC059 row | Kinds product 7 gives Neat's profile job `media.read` and no `document.edit`, though it writes placement data. EC gives EC059 "R E" and no `media.read` | Confirmed (reported) |
| 8 | apps/effectcraft.md:92 vs ui.md:781, 809 and kinds.md:1448 | EC offers `ui.page` for preferences and render settings only. ui.md: every app with views offers `workspace`; kinds names the Particular designer and Mocha workspace. EC §8 also uses `ui.panel` for designers (EC002, EC033, EC054) | Confirmed (reported) |
| 9 | apps/effectcraft.md:549 vs kinds.md:1794 | EC041 Element 3D lists `asset.model`; kinds defines it as a model for the host inference service | Confirmed (reported) |
| 10 | sdk.md §5.1.8 vs ui.md §2.9 item 2 and D42 | SDK: `overlay` is data the host draws and drags "with no call to the plugin". ui.md and D42: the overlay function runs in the session as `interact@1` | Confirmed as a naming and model mismatch (reported as D42 alignment) |
| 11 | kinds.md:1852 and D38 | The file reads the 64 KiB GPU-result-to-planning rule as a tension with "no readback". compute.md:899 makes it one budgeted crossing, consistent with D38 | Not a contradiction |
| 12 | kinds.md:1855 vs compute.md:239 and sdk.md §3.6 | Registry: `nest@1` gives other entries as plan nodes with exposed parameters. The plan wire `Op` has no child-entry form and the SDK has no marker | Confirmed (added) |
| 13 | apps/effectcraft.md §4 table vs kinds.md §3.2 | EC lists "Sound" as a Processor plan input. No registry extension offers audio to a raster kind, and kinds.md:1838 says an extension missing from §3.2 cannot be offered | Confirmed (added) |

## 7 Sources

Product sources, all read 2026-12-12. Secondary sources are marked.

| Key | Source |
|---|---|
| w1 | [Maxon · Trapcode Particular sprite controls](https://help.maxon.net/rg/en-us/Content/html/24-Trapcode-Particular-particle-sprite-controls.html) |
| w2 | [Maxon · Trapcode Particular render motion blur](https://help.maxon.net/rg/en-us/Content/html/57-Trapcode-Particular-render-motion-blur.html) and [global controls](https://help.maxon.net/rg/en-us/Content/html/48-Trapcode-Particular-global-controls.html) |
| w3 | [Maxon · Trapcode Particular physics simulations](https://help.maxon.net/rg/en-us/Content/html/30-Trapcode-Particular-physics-simulations.html) |
| w4 | [CG Channel · Trapcode Suite 16 (secondary)](https://www.cgchannel.com/?p=121304) |
| w5 | [CG Channel · Element 3D V2 (secondary)](https://www.cgchannel.com/2014/12/video-copilot-unveils-element-3d-v2/) and [Digital Production · Element 3D 2.2 (secondary)](https://digitalproduction.com/2015/06/22/element-3d-v-2-2-draussen.md) |
| w6 | [Video Copilot · Element 3D object troubleshooting](https://video-copilot.gitbook.io/element2/importing-3d-objects-into-element/3d-object-troubleshooting) and [preferences](https://video-copilot.gitbook.io/element2/user-interface-scene-setup/preferences) |
| w7 | [Video Copilot · Optical Flares](https://www.videocopilot.net/products/opticalflares/) and [B&H listing (secondary)](https://www.bhphotovideo.com/c/product/761102-REG/Video_Copilot_OF_Optical_Flares_Plug_in.html) |
| w8 | [Video Copilot · Saber release](https://videocopilot.net/blog/2016/03/new-plug-in-saber-now-available-100-free) and [Toolfarm v1.0 listing (secondary)](https://www.toolfarm.com/?p=16183) |
| w9 | [Boris FX · Sapphire](https://borisfx.com/products/sapphire/) |
| w10 | [Boris FX · hardware acceleration support article](https://support.borisfx.com/hc/en-us/articles/11229507747085-Is-my-graphics-card-supported-with-hardware-acceleration) |
| w11 | [aescripts · Deep Glow listing](https://aescripts.com/deep-glow/) |
| w12 | [Softpedia · Twixtor AE changelog (secondary)](https://mac.softpedia.com/progChangelog/Twixtor-Changelog-9573.html) |
| w13 | [CG Channel · Twixtor 8 beta (secondary)](https://www.cgchannel.com/2024/03/revision-effects-releases-twixtor-8-in-beta/) |
| w14 | [CG Channel · ReelSmart Motion Blur 7 (secondary)](https://www.cgchannel.com/?p=179022) |
| w15 | [Neat Video · AE quick start guide v6](https://www.neatvideo.com/support/quick-start-guides/nv6/ae) |
| w16 | [PremiumBeat · Using Neat Video (secondary)](https://www.premiumbeat.com/blog/using-neat-video) |
| w17 | [Neat Video · v6 AE user guide](https://www.neatvideo.com/user-guides/nv6/NVAEUG.pdf) and [compatibility](https://www.neatvideo.com/features/compatibility) |
| w18 | [Boris FX · Mocha Pro tech specs](https://support.borisfx.com/hc/en-us/articles/10056748534285-Mocha-Pro-Tech-Specs) |
| w19 | [Boris FX · opening Mocha Pro from After Effects](https://borisfx.com/faq/how-do-i-open-mocha-plus-or-mocha-pro-from-after-effects-instead-of-mocha-ae) and [Adobe community thread (secondary)](https://community.adobe.com/t5/after-effects-discussions/mocha-in-2019-saves-quot-nowhere-quot/m-p/12455142) |
| w20 | [Maxon · Primatte Keyer](https://help.maxon.net/rg/en-us/Content/html/Primatte-Keyer.html) |
| w21 | [80.lv · Plexus 3 (secondary)](https://80.lv/articles/rowbyte-reveals-plexus-3) |
| w22 | [Superluminal · Stardust user guide](https://superluminal.tv/user-guide) |
| w23 | [CG Channel · Stardust 1.1 (secondary)](https://www.cgchannel.com/2020/07/superluminal-releases-stardust-1-1-for-after-effects/) and [Toolfarm · VDB volumes (secondary)](https://www.toolfarm.com/tutorial/render-vdb-volumes/) |
| w24 | [Maxon · Red Giant minimum requirements](https://support.maxon.net/hc/en-us/articles/23987275556764) and [Red Giant requirements](https://maxon.net/requirements/red-giant-requirements) |
| w25 | [aescripts · AutoFill v2](https://aescripts.com/autofill) |
| w26 | [aescripts · ProEXR 2 with Cryptomatte (secondary)](https://aescripts.com/learn/ProEXR-2-with-Cryptomatte) |

Design sources: [decisions.md](../../decisions.md), [00-spine.md](../../00-spine.md), [kinds.md](../../kinds.md),
[compute.md](../../compute.md), [ui.md](../../ui.md), [document-api.md](../../document-api.md),
[permissions.md](../../permissions.md), [persistence.md](../../persistence.md), [sdk.md](../../sdk.md) and
[apps/effectcraft.md](../../apps/effectcraft.md), all at the working tree of 12 December 2026. Line numbers refer to
that tree. decisions.md gained D51–D55 during this check; none changes a finding here.

Not checked: vendor requirement pages for Depth Scanner 2 and Neural Enhancement Suite, Newton 4's user guide,
Form's five audio bands, FilmConvert grain plate sizes and Apple silicon figures for Neat Video.
