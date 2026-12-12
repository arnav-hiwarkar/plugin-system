# EffectCraft workflow checks

Each [inventory task and access request](../../../redesign/apps/effectcraft.tsv) has its own check against
the [earlier paired case](../../../redesign/pair/ec.tsv) and [current host plan](../../apps/effectcraft.md).
These are requirements for independent implementations. The 100 IDs, the 56 [product assessments](../../apps/effectcraft.md#checked-product-rows-after-revision-2)
and the 234 [motion operations](../ae-ops.md) have different denominators. No app ran. Only the manual
sections linked below were rechecked here. For EC002–023 each manual link covers the opening description,
inputs or named parameter, never the whole product. EC070, EC087 and EC098 have additional manual checks.
The other 75 IDs rely on earlier evidence for the product behavior. Treat unverified details as test hypotheses.
EC027 is a bundled comparison and EC057 a historical one.

## Where a plausible result would be wrong

- [Feedback, opening and previous brightness](https://borisfx.com/documentation/sapphire/ae/feedback/)
  describes restarting on a repeated frame or jump. Compare the
  [general guide](https://borisfx.com/documentation/sapphire/ae/general-info/) and the
  [two history contracts](motion-contract.md#temporal-history) before interpreting this as a version guarantee. EC008 deliberately requires the same causal result
  on every traversal. A reset that drops a visible trail can match that manual and still fail here.
- [FlickerMatch](https://borisfx.com/documentation/sapphire/ae/flickermatch/) and
  [FlickerRemove](https://borisfx.com/documentation/sapphire/ae/flickerremove/) use opposite reference
  directions. With a saved mean of 0.25 and a current rectangle mean of 0.5, a neutral 0.125 test
  pixel becomes 0.25 for EC009 or 0.0625 for EC010. Use opaque linear grey and unit strength.
  The second test needs a keyable hold level. Smoothing over other frames is a separate option.
- [Retime, variable speed](https://borisfx.com/documentation/sapphire/ae/retime/) uses motion estimation.
  [GetFrame, Interp Frames](https://borisfx.com/documentation/sapphire/ae/getframe/) permits nearest
  or weighted sampling. At 3.25 with values 0 and 1 in adjacent frames, EC012 must distinguish 0 from
  0.25. Neither proves that EC011 moves a feature. [DissolveGlow, automatic and manual timing](https://borisfx.com/documentation/sapphire/ae/dissolveglow/)
  motivates checking both inputs. The host's half-open progress rule governs the proposed slot.
- [Layer and key reversal](https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/time-stretching-and-time-remapping/time-stretching-time-remapping.html)
  distinguishes changing playback from reversing selected keys within each property's own range.
  A frame lookup must leave all authored keys and markers alone. [Rubberhose, Bake and Unbake](https://battleaxe.co/rubberhose/docs/power)
  describes removal of all path keys. EC070's selective restore is an additional design requirement.
- [Templater, batch options](https://support.dataclay.com/templater/content/how_to/output/rendering_versioned_video_in_a_batch_process.htm)
  separates render settings, output format and a shared name prefix. EC087 additionally requires
  evidence per output. [Command-line rendering, start and end](https://helpx.adobe.com/after-effects/desktop/render-and-export/automate-rendering/automated-rendering-network-rendering.html)
  uses an inclusive end. EC098 must convert 7–9 into [7,10) in frame coordinates before conversion to ticks.

At `plugins-effectcraft` `c365cc90aa69`, `crates/render/src/fx_host.rs:35–58,112–120,144–153` picks
only the first light, excludes adjustment-layer self reads and samples a parameter at the original
layer tick. At 150% stretch, layer tick 3 maps to composition start plus 4 and back to layer tick 2
(`crates/project/src/layer.rs:593–595,715–725`). Avoid that round trip for a Hold key. A same-time write
in `crates/keyframe/src/lib.rs:748–775` preserves old easing. EC074 needs a side edit. The row in
`crates/project/src/render_queue.rs:1560–1593` has multiple outputs, while `ItemUpdate` in
`crates/engine/src/render_queue.rs:181–198` has an item id and at most one output name. Distinct
attempts and per-output receipts require new host state.

## Bindings that still need evidence

- **Scene and geometry.** At `045a1a4` the EC offer and [kind table](../../kinds.md) name
  `scene@1` and `geometry@1`. [SDK §§3.6 and 5.1.5](../../sdk.md) lack the corresponding raster
  author calls. The kit still needs typed requests by bound source, stage, space and sample identity,
  with results for a projected camera, identified lights, cubic contours and shaped glyph runs.
  EC must check grants and instance paths, stamp every dependency, and distinguish absent, stale
  and empty geometry. Test this on EC004, EC015, EC031, EC036, EC041–043, EC049, EC053–054,
  EC056–057. An imported mesh, session scene snapshot or viewer pick does not supply those calls.
  See [the revised render verdicts](../../apps/effectcraft.md#checked-product-rows-after-revision-2) for P01–05, P17–18 and P27–28.
- **Draft analysis.** For EC033 (P09), a display preview gives no pixels to the entry. The
  [tap policy](../../permissions.md) excludes private drafts even with M. Test a changed grade
  before OK. A scope on the last committed frame is inadequate. A private scope needs a separate
  host computation or qualified in-plan measurement and a draft-bound display route.
- **Session tools.** Keep [session rows](ae-session.md#4-verdicts-retested) 2, 6, 9–10, 17, 19,
  21–22 and 24–25 distinct from their narrower inventory tasks. In particular, EC077 is the toolbar
  comparison for row 9. For EC078 the host `CodeEditor` still needs an advertised multi-selection
  edit operation to guarantee multiple cursors. For EC083–084 require the EC exporter slot to
  supply a timed document projection or use a separate authorized reader. For EC088, EC090 and
  EC092 a queue submission does not implement a service, worker scheduler or watched inbox.

## Reading the tests

Use the [SDK](../../sdk.md), [permissions](../../permissions.md) and [limits](../../limits.md) on each row.
FX, Gen and TR stand for `raster.effect`, `raster.generator` and `raster.transition`. Page and
Panel are `ui.page` and `ui.panel`. Cmd and Tool are `command` and `tool.pointer`. These are
required actions or proposed slots, including gaps above. The [builder and history tests](motion-contract.md)
supply the exact data and numerical checks for EC002, EC003 and EC008. Split permissions by entry and operation.

- **I** uses supplied effect pixels, generator bounds, paired transition inputs, assigned audio, bundled
  assets or a host-confirmed import or export slot. A slot's file or stage gives no general file access.
  The editor receives display-only host previews. Extra layers and statistics need **M**
  (`media.read` for the exact operation). External paths and scene metadata need **R** (`document.read`).
- **OF** and **OD** mean `common::OwnFrames` on the bound input and `common::OwnData` on the captured
  placement. Neither grants project access. **E** requires `document.edit` on every changed target.
  **Transfer** requires approval in both apps.
  **F** requires `files` for the selected action. **Q** means enqueue with E and a saved destination
  under F. Reading queue rows needs R. Start is confirmed by the host or covered by the exact reviewed batch.
  Observe only the package's own events and receipts. An exporter consumes its assigned streams and
  writes to the host stage. **Host** assigns responsibility to the app. **Refused** has no guest route.
- For each render, compare a crop with full output, then seek, undo and reopen. Preserve placement
  identity, controls, typed data and dependencies. With a missing required entry retain the record,
  mark the preview and block final output without a matching rendition. Check 64 plan inputs,
  512 nodes and 2,048 edges, including nested work. Admit at most 32 ordinary temporal samples per request
  within ±10 seconds of mapped time and four separate anchors per step. No adjustment self reads.
- For each editor or command pin any targets kept across 512-row handle pages. Revalidate revision, scope,
  dependencies and locks. Commit a single edit per accepted gesture or draft. Reject beyond 1,000 steps
  or 8 MiB inline in a command. A View or Tool reply must also fit 2 MiB. A Job can stage 64 MiB per unit. Use 1 MiB pages for large placement
  blobs. Use read-only checkpoints before a single adoption. A checkpoint with edits already commits
  its unit. A cancelled per-row batch must identify completed rows and never expose half of one row.
  Reopen native edits as native content. Recheck grants before file publication and keep receipts separate
  from project undo. No guest network or script execution.

## Rendering and analysis

| ID and inventory name | Proposed entry or required call | Access | Author task and host check |
|---|---|---|---|
| EC001 Boris FX Sapphire | FX + TR + asset.preset | I | Offer glow, distortion, film response and a paired dissolve separately. Missing handles block only the dissolve. Check presets and mattes per entry. The full catalogue remains unchecked. |
| EC002 Sapphire Effect (S_Effect builder) | FX + Page + nest@1 | I OD | Bind a workspace page to an effect. Expose one shared gain over two compatible child fields, save and reopen. Removing a linked node must preserve its keyed control or reject the edit. [Manual](https://borisfx.com/documentation/sapphire/ae/effect/) |
| EC003 Sapphire Transition (S_Transition builder) | TR + Page + nest@1 | I OD | Build a transition with a blur peaking midway. Pair outgoing and incoming once, nest single-input passes per branch and mix in the parent. Reject a preset with two outgoing ports. [Manual](https://borisfx.com/documentation/sapphire/ae/transition/) |
| EC004 Sapphire LensFlare with Flare Designer | FX + Page + scene@1 | I OD R | Edit flare elements on a page and attach a hotspot to the second light. Reorder lights. The flare must follow its ID. Cancel a manual pivot drag without moving the elements. [Manual](https://borisfx.com/documentation/sapphire/ae/lensflare/) |
| EC005 Sapphire Glare | FX + Page | I OD | Preview edited spectral bands and angled streaks. Measure support against the host allocation. A 1,024 × 1,024 input with 1,537 pixels of growth per side exceeds 16,777,216 pixels. Reject full output even if a thumbnail fits. [Manual](https://borisfx.com/documentation/sapphire/ae/glare/) |
| EC006 Sapphire Glow | FX · highlights, blur | I | Threshold a superwhite impulse across a tile edge and vary channel and axis widths. Match full-frame energy at 32 bpc and check native rounding separately at 8 bpc. [Manual](https://borisfx.com/documentation/sapphire/ae/glow/) |
| EC007 Sapphire Rays | FX · radial sampling | I | Map the ray centre through the viewer inverse and sample along rays. Reject a singular transform. Rendering a cropped tile must keep the same vanishing point. [Manual](https://borisfx.com/documentation/sapphire/ae/rays/) |
| EC008 Sapphire Feedback | FX · feedback@1 | I | Keep the unmasked result via feedback, then seek backwards across a checkpoint. An earlier exposure change invalidates the suffix. Repeated presentation cannot advance state. [Manual](https://borisfx.com/documentation/sapphire/ae/feedback/) |
| EC009 Sapphire FlickerMatch | FX + Job · cx.stats | I M OD | Button starts a bound Job. Use approved reference-region statistics and save a baseline once. Resolve the same layer stage during rendering. Replacing the reference must abort capture. [Manual](https://borisfx.com/documentation/sapphire/ae/flickermatch/) |
| EC010 Sapphire FlickerRemove | FX + Job · frame | I OF OD | Measure the bound frame in the Job, write the hold control and animate it. Reject undefined gain at zero mean. A host statistics request would need M instead. [Manual](https://borisfx.com/documentation/sapphire/ae/flickerremove/) |
| EC011 Sapphire Retime | FX · time_map, flow | I | Declare the remap and warp a moving feature using bracketing frames. Reverse through a fractional frame. Invalidate cached flow after a speed change without retiming audio. [Manual](https://borisfx.com/documentation/sapphire/ae/retime/) |
| EC012 Sapphire GetFrame | FX · temporal.around | I | Key a source-frame selector through repeated and descending values. Resolve nearest and blended modes separately. Check bounds before clamping for strict mode at the exclusive end. [Manual](https://borisfx.com/documentation/sapphire/ae/getframe/) |
| EC013 Sapphire Shake | FX · temporal.shutter | I | Integrate seeded jitter across shutter samples with expanded bounds. Reverse tile order and compare. Refuse inverted shutter bounds before accumulation. [Manual](https://borisfx.com/documentation/sapphire/ae/shake/) |
| EC014 Sapphire DissolveGlow | TR · FromTo | I | Glow both sides of a paired dissolve. Test the outgoing endpoint, flash and separate incoming boundary. A trimmed side cannot become a frozen edge. [Manual](https://borisfx.com/documentation/sapphire/ae/dissolveglow/) |
| EC015 Sapphire UltraZap | FX · geometry@1 | I R | Branch along a named Bézier path on another layer with a fixed seed. Deleting it must break the binding. An own mask alone needs I. [Manual](https://borisfx.com/documentation/sapphire/ae/ultrazap/) |
| EC016 Sapphire Aurora | Gen · spline parameters | I | Generate two-colour curtains along a controlled spline and composite over the background in the host. A generator receives no background pixels. Change the seed and verify a new result across tile seams. [Manual](https://borisfx.com/documentation/sapphire/ae/aurora/) |
| EC017 Sapphire LaserBeam | FX · point controls | I | Move a beam over multiple frames between declared point handles, mapping coordinates once. Cancel the second drag and retain the old key and beam. [Manual](https://borisfx.com/documentation/sapphire/ae/laserbeam/) |
| EC018 Sapphire Beauty | FX · layers@1, outputs@1 | I M | Multiply the internal and assigned mattes once, retain edge detail and emit coverage separately. Zero strength is identity. Without M use a supplied mask only. [Manual](https://borisfx.com/documentation/sapphire/ae/beauty/) |
| EC019 Sapphire PixelSort | FX · gpu-compute@1 | I | Segment a full scanline at dark separators and sort each run by hue. Refuse a line that cannot fit its working set. Also test radial and circular ordering across tile splits. [Manual](https://borisfx.com/documentation/sapphire/ae/pixelsort/) |
| EC020 Sapphire FilmEffect | FX + asset.lut | I | Bundle a response table, soften and add frame-seeded grain. Disable colour response independently of grain and crop without moving it. Reject a table with the wrong colour domain. [Manual](https://borisfx.com/documentation/sapphire/ae/filmeffect/) |
| EC021 Sapphire DefocusPrism | FX · aux-channels@1 | I | Blur into distinct colour rings. Treat a depth plane and bundled iris as extra inventory demands. Refuse missing depth or a malformed aperture. External iris bytes require F at import. [Manual](https://borisfx.com/documentation/sapphire/ae/defocusprism/) |
| EC022 Sapphire Halation | FX · linear composite | I | Spread warm light from bright edges in linear space. A uniformly dark patch produces no fringe. Check black transparent edges after reassociation. [Manual](https://borisfx.com/documentation/sapphire/ae/halation/) |
| EC023 Sapphire GrainRemove | FX · temporal@1 | I | Preview retained edges, then smooth. Test temporal denoising separately as an added inventory demand. Cut between two exposure levels and exclude the previous shot. Persistent per-shot analysis additionally needs OF and OD. [Manual](https://borisfx.com/documentation/sapphire/ae/grainremove/) |
| EC024 Sapphire AI masking via Mocha | Job + Tool · mask keys | OF OD E | Track a picked subject in a Job only after model qualification. Fit editable spline keys and distinguish layer mask from placement coverage. A slip that changes the analysis request cancels adoption. One still mask cannot prove propagation. |
| EC025 Boris FX Continuum | FX + Gen + TR · layers@1 | I M | Bind a keyer, repair pass, particle source and wipe independently. Revoke an extra repair source and keep the wipe. Check simulation replay and each learned tool separately. |
| EC026 Boris FX Mocha Pro | Job + FX + Cmd · keys_set | I OF OD E | Track one search region, store the solve and apply a distinct insert quad as four corner tracks or a spline. A collapsed corner rejects all keys. Long clean plates need a bake. |
| EC027 Boris FX Mocha AE | Job + Cmd · contour | I OF OD E | Compare a tracked contour matte with the bundled baseline. Mark lost frames, never hold the last valid contour silently. Editable mask adoption requires a separate draft. |
| EC028 Boris FX Silhouette | FX + Page · placement data | I OF OD | Connect roto, key and pressure strokes on a placement page. Replay stroke pages into a matte. Disconnect its input and reject the new graph. No native brush slot. Native mask edits need E. |
| EC029 Boris FX SynthEyes | Job + Cmd · motion.layer | R M E F | Separate a footage solve from a command reading a picked camera file. Reject low parallax for the solve or a broken file reference on import. Create camera and point layers together. No external app launch. |
| EC030 Boris FX CrumplePop | audio.effect | I | Run dialogue suppression on assigned stereo PCM. Compare a seek with warmed offline output. Reject swapped channels. Test wind and echo separately. A noise profile proves neither. |
| EC031 Trapcode Particular | Gen · feedback@1, scene@1, temporal@1, layers@1 | I R M | Simulate seeded sprites with a chosen light and a bound sprite atlas. Move the light without changing the trajectories. Reject a 33rd atlas time. Cold replay must match a checkpoint hit. |
| EC032 Red Giant Universe | FX + Gen + TR | I | Ship a seeded glitch, generator and related wipe. Offer previews separately. A missing transition slot leaves both single-layer cases available. |
| EC033 Magic Bullet Looks | FX + Page · nest@1 | I OD | Use a raster effect for the nested look and a workspace page to reorder tint and contrast. Cancel restores order. A pointwise colour transform cannot host nesting. Even M excludes a private draft tap. |
| EC034 Red Giant Supercomp | FX · layers@1 | I M | Align foreground and background in composition coordinates and depth-gate light wrap. Remove the background and fail the pass. Extra channels cannot be inferred from alpha. |
| EC035 Red Giant Primatte Keyer | FX · outputs@1 + Tool + Job | I OF OD | Pick a backing colour with the host control and emit a fractional matte. Ignore transparent samples. For P16 sample the original bound input in a Job. Undo one classified stroke without discarding earlier classes. Refuse a stale input. |
| EC036 Red Giant Real Lens Flares | FX + Page · scene@1 | I R OD | Edit lens elements and sample focal length with a named light. Zoom moves reflections. A light behind the camera adds no flare. A first-light-only adapter fails. |
| EC037 Red Giant King Pin Tracker | Job + Cmd · keys_set | OF OD E | Track four points from a drawn search quad, then bake to an insert. Locking the insert before adoption leaves all four curves unchanged. |
| EC038 Red Giant Lens Distortion Matcher | FX + Job · set_placement_data | I OF OD | Solve a calibration grid into stamped coefficients. Compare inverse then forward distortion in the shared valid region. An incomplete grid preserves the previous fit. |
| EC039 Maxon Redshift | io.importer + FX · aux-channels@1 | I | Decode named depth, normal and ID passes of assigned footage. Refuse a missing normal plane. A separate import needs a confirmed draft. No production renderer. |
| EC040 Maxon Cinema 4D (Cineware) | io.importer · scene draft | I | Map a confirmed scene import into animated camera layers. Reject unresolved external dependencies before insertion. No proprietary live renderer bridge or local service. |
| EC041 Video Copilot Element 3D | Gen + Page · draw@1, scene@1, outputs@1 | I OD R | Import a mesh in a confirmed draft, check F for linked textures, preview it through the composition camera and output aligned depth. Reject an invalid index. Test glyph extrusion separately. A depth output grants no shared scene Z buffer. |
| EC042 Video Copilot Optical Flares | FX + Page · layers@1, scene@1 | I M R OD | Bind the flare page to one light and attenuate through a chosen opacity layer. An unavailable occluder must invalidate preview instead of exposing a bright flare. |
| EC043 Video Copilot Saber | FX · geometry@1 | I | Trace a seeded beam over a feathered mask on the same layer and then a shaped glyph outline. Missing glyph geometry cannot fall back to the text bounding box. External outlines require R. |
| EC044 Video Copilot FX Console | Panel + Cmd · catalogue, pixels | R E M F | Search offered effects, apply one in a command, then request pixels and a distinct file save. Denying export leaves the edit intact. No global shortcut or private inventory. |
| EC045 Video Copilot Twitch | FX · temporal.frame | I | Apply seeded time jumps and channel offsets. A requested jump outside the assigned source must never reveal a hidden frame. Key the cache by the resolved tick. |
| EC046 Video Copilot Heat Distortion | FX · warp | I | Displace inside a heat region and compare untouched pixels outside it. Reject displacement beyond declared support before writing a cropped tile. |
| EC047 RE:Vision Twixtor | FX · time_map, interact@1 | I OD | Guide a remap with keyed points and compare a moving feature at half speed. Reject contradictory guides. Audio retime and learned quality need independent routes. |
| EC048 RE:Vision ReelSmart Motion Blur | FX · flow, motion_vectors | I | Integrate vectors over the shutter. Verify direction and units of a supplied plane against the estimated route. Zero shutter is identity. Unknown vector units cannot be guessed. |
| EC049 RE:Vision RE:Flex | FX · geometry@1, layers@1 | I M R | Pair Bézier curves on two admitted portraits, warp, then mix. Refuse a reversed ambiguous pairing or a missing partner before sampling the other layer. |
| EC050 RE:Vision DE:Noise | FX · temporal@1, flow | I | Accumulate five aligned neighbours and compare with a spatial-only result on a moving edge. A missing interior frame cannot silently select the single-frame mode. |
| EC051 RE:Vision FieldsKit | FX · Input::fields | I | Sample both field times with declared dominance and reweave alternating rows. A progressive interpretation cannot erase source parity. Unknown dominance blocks reconstruction. |
| EC052 RE:Vision SmoothKit | FX · layers@1 | I M | Steer blur with an aligned gradient map. Check zero gradient and a rotated edge. Removing the chosen map cannot switch to a different layer. |
| EC053 Rowbyte Plexus | Gen · geometry@1, scene@1, draw@1 | I R F | Bin points from transformed masks, shaped text and a chosen model. Clip facets crossing the near plane. Shared geometry needs the same space and sample identity. A bundled mesh needs no F. |
| EC054 Superluminal Stardust | Gen + Page · feedback@1, scene@1, layers@1 | I R M F OD | Connect emitter, force and mesh renderer on a workspace page. Reject a cycle with no time advance and replay after a force edit. No arbitrary volume reader. Each external model or layer needs its own scope. |
| EC055 Deep Glow 2 | FX · mips | I | Scale glow by resolution, apply the bundled float dirt texture and tone-map. Reject a mismatched digest. Large read support and expanding output must pass different checks. |
| EC056 Mettle FreeForm Pro | FX · draw@1, scene@1 | I R M | Displace a generated mesh by a bound height map and project through the camera. Reject nonfinite heights before depth publication. Separate depth cannot establish mutual occlusion with host geometry. |
| EC057 Mettle SkyBox Studio | FX · scene@1 | I R | Rotate a panorama and blur across the longitude seam. Compare both sides of a polar crop against the full render. Sample the camera at the same tick. No headset device access. |
| EC058 Frischluft Lenscare | FX · aux-channels@1 | I M | Read assigned depth directly or an explicitly bound depth layer under M. Preserve a sharp focus plane. Unknown depth convention fails. This task does not estimate depth. |
| EC059 Neat Video Reduce Noise | FX + Job + Page · temporal@1 | I OF OD | Profile a flat patch in a Job and denoise a five-frame window. Reject a textured patch and invalidate a good profile after source replacement. Refuse a nine-frame 8K device plan over budget even if every tile fits. |
| EC060 FilmConvert Nitrate | FX + asset.lut | I | Bind the exact camera response and film table, then add seeded grain and halation. Refuse an unsupported camera profile. A LUT alone proves neither texture nor spread. |
| EC061 Digital Anarchy Flicker Free | FX · temporal@1, flow | I | Estimate motion and an exposure trend across a flickering timelapse. Insert a cut. The previous shot must stop contributing even if the sample window crosses it. |
| EC062 OTOY OctaneRender | Local approximation only | Host F | A chosen scene could feed a bounded local approximation. No unrestricted native GPU or external production renderer. Cancel before publication and discard unfinished samples. |
| EC063 fnord ProEXR Cryptomatte | FX · IdMatte | I | Use the host ID picker, preserve raw bits and combine fractional coverage across ranks. A missing partner or changed manifest invalidates the matte. |
| EC064 Lockdown | Job + FX · layers@1 | I OF OD M | Track a deforming surface into paged mesh data and warp a separately bound artwork layer. A fold blocks the affected frame. Publishing editable pins additionally needs E. |
| EC065 Newton 4 | Job + Cmd · keys_set | R E | Simulate selected outlines and preview privately. Bake every body in a single key draft. A newly locked body aborts the whole set and undo removes all new keys. |
| EC066 RenderQ | Cmd · queue.patch | R Q | Choose distinct render and output presets for selected compositions. Stage rows together. Reject a destination collision before any row appears. Start remains separate. |
| EC067 Data Glitch 2 | FX · temporal.frame | I | Offset seeded blocks and individual scanlines with bounded time reads. A block at the right edge cannot wrap to the next row. Compare unaffected rows byte for byte at a fixed layout. |
| EC068 GifGun 2 | io.exporter · Streams | I | Export assigned rendered frames as a staged loop. Decode durations across the seam. A failed last frame publishes nothing. GIF and WebP each need a qualified encoder. A repeat outside a reviewed batch requires fresh confirmation. |

## Session tools and delivery

| ID and inventory name | Proposed entry or required call | Access | Author task and host check |
|---|---|---|---|
| EC069 Duik | Cmd · parent, set_expression | R E | Build a parent chain with a controller and bind an IK expression to new targets. Reject a cycle. Move the controller after reopen. A baked pose cannot establish a live rig. |
| EC070 Battle Axe Rubberhose | Cmd · animation.bake, restore | R E | Drive a cubic limb with two controllers. Check coincident endpoints, bake and restore. Reject restore if an edited baked key would be lost. No recovery of arbitrary pre-existing rigs. |
| EC071 Battle Axe Overlord | Cmd · transfer | Transfer E | Review one typed shape and styled text together in both apps. Consume at most 64 MiB once. An expired value inserts neither. A picked file needs F. Live push remains refused. |
| EC072 Joysticks 'n Sliders | Cmd · authored, set_expression | R E | Bind both slider extremes and all five joystick poses to selected properties. A missing member blocks controller insertion. Unbind can restore only captured originals. |
| EC073 Ease and Wizz | Cmd · keys, set_expression | R E | Build a bound easing expression for one selected interval. Preserve endpoints and adjacent intervals. A lone selected key cannot determine a segment. Prevent overwriting unrelated expressions. |
| EC074 EaseCopy | Panel + Cmd · ease_many | R E | Copy facing eases to a longer interval. Compare normalized speed, untouched outer sides and target values. A replacement key at the old time must fail identity validation. |
| EC075 Mt. Mograph Motion Studio | Panel + Cmd · set_many | R E | Bind toolbar actions to align, centre anchors and add nulls. Preserve world placement. A locked member cancels group alignment. Trail and overshoot tools require separate sampled motion tests. |
| EC076 Motion Tools Pro | Panel + Cmd · typed bindings | R E | Create a grid of typed layer edits and expression templates. Recheck every invoked command. A script tile stays disabled, including after importing a saved layout. |
| EC077 KBar3 | Cmd · buttons | R E | Save offered preset and command buttons with typed arguments. Revoke a nested effect operation and reject before edits. No arbitrary plugin calls, menu integers or scripts. |
| EC078 Expressionist | Panel · set_expression | R E | Load the first listed property into a panel editor. Return syntax ranges and retain the working plan on failure. Host highlighting does not promise multiple cursors or replace the native field. |
| EC079 iExpressions 3 | Cmd · tx.child, set_expression | R E | Attach oscillation and create frequency and amplitude controls together. A nonnumeric target leaves no orphan controls. No free-form script evaluation. |
| EC080 Pins & Boxes | Cmd · bounds, set_expression | R E | Bind a background to measured text bounds. Force a wrap after changing font and check the new box. A width dependency back into that text must fail. |
| EC081 TypeMonkey | Cmd · motion.layer, marker | R E | Create timed word layers, markers and a keyed camera using shaped positions. Preserve styled ranges. Empty whitespace makes no layers. Recheck font availability before commit. |
| EC082 Mask & Layer Splitter | Cmd · duplicate_tree, move_to | R E | Split masks and ordered shape groups into layers with matching transforms and stacking. Refuse if a shared clip, paint or repeater would change its input set. |
| EC083 Bodymovin | Cmd or Job · motion projection | R F | Translate the admitted shape subset to local JSON. Compare decoded keys and clocks. Withhold exporter binding without timed paths and operator order. Reject unsupported expressions or review a bake. |
| EC084 LottieFiles for After Effects | Local writer and review | R F | Check the same projection limit as EC083. Preview decoded local animation and stage JSON and the packaged variant. Missing manifest targets block publication. No upload or hosted preview. |
| EC085 Automation Toolkit | asset.macro + Cmd | R E | Store a typed sequence as a button. Expand and validate both edits in one draft. A stale second step must roll back the first. No raw recorder of private actions. |
| EC086 Automation Blocks | Panel + Cmd · project.import-items | R E F | Arrange typed import and bin edits over picked footage. Reject a missing handle before creating bins. Fixed macros cannot run user-authored loops or scripts here. |
| EC087 Dataclay Templater | Job + Cmd · batch@1 | R F Q | Validate picked rows before duplicating a composition. Update text on the copy and enqueue in one draft per accepted row. Reject a missing column. Match each receipt to row, run and output. |
| EC088 Templater Bot | Host + Job · enqueue | Host F Q | Run only an explicitly approved local batch. Replay a submitted row after restart and reconcile its receipt before any retry. Continuous polling and unattended service lifetime remain host work. |
| EC089 nexrender | Host local batch | Host | The app can submit local template jobs. Reject a remote asset before any stage. A guest hook cannot run a network server or silently rewrite a frozen render. |
| EC090 BG Renderer MAX | Panel · motion.queue | Host R | Display progress for an authorized queue snapshot while the user edits. Preserve the pinned output. No process control. An event subscription cannot observe unrelated package jobs. |
| EC091 QueueMaster | Cmd · queue.patch | R F Q | Read chosen settings, select separate preset versions and reserve sibling output names. A competing reservation rejects the conflicting version without replacing an existing file. |
| EC092 pt_OpenSesame Server | Host + Cmd · enqueue | Host F Q | Validate a complete local inbox record and its expected digest before enqueue. Skip an incomplete record. No forwarding or permanent guest watcher. A timer alone grants no file access. |
| EC093 RenderSmith | Panel · motion.runs | R Q | Show separate progress for three compositions. Deliver a stale completion after a retry and keep terminal states attached to the proper run. Reconcile after reconnect. |
| EC094 LAYERQ | Cmd · duplicate_tree, enqueue | R Q | Duplicate into two visibility variants and queue both pinned copies together. A deleted layer aborts the draft. Keep the source unchanged. Removing all copies while retaining outputs needs a separate proof. |
| EC095 PreFlight | doc.checker + hook.check | R | Use a checker and review hook before save and output. Identify missing footage by layer and composition. A stale check cannot clear a newer warning. Fixes need proposal authority. |
| EC096 Pro IO | Cmd · folder.list, enqueue | R F Q | Refresh a chosen bin on demand and queue with the selected export preset. Reject an escaping folder link before any import. Automatic watching needs independent host support. |
| EC097 AWS Thinkbox Deadline | No slot | Refused | Stop farm submission before credentials, network access or a worker request. No remote receipt can be inferred from a successful local file. |
| EC098 After Effects aerender | Headless output host | Host | Render the explicit three-frame CLI span and compare serial and parallel output including history. A missing required effect must fail headless publication without prompting. |
| EC099 Mister Horse Animation Composer | Panel + Cmd · apply_fragment | R E | Show a packaged entrance thumbnail without executing the template, then map keys and expressions to one layer in a single fragment edit. Reject a locked target. A paired transition additionally needs both handles. No online catalogue. |
| EC100 Motion Bro | asset.template + Cmd | R E | Browse bundled template thumbnails and insert a self-contained composition. A missing pack dependency leaves no orphan footage. Data-only installation grants no document edits. |
