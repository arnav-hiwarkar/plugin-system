# F1 · EffectCraft acceptance audit

The [candidate join](F1-joins/effectcraft.tsv) covers all 100 AE IDs. It gives each of the 95 unblocked rows a positive test with an explicit null output and retains the five blocked refusal checks. The join keeps 41 paper, 54 partial and five blocked statuses. A partial row can have a discriminating test for its bounded route while the full source workflow remains open.

The [canonical join](../joins/effectcraft.tsv) last changed at plugins-home `d34a90c8e9d0`. The [seam copy](F1-joins/seams.tsv) matches the canonical table from `150e2e8d4bd7` byte for byte and retains the EffectCraft pin `c365cc90aa69`. The baseline includes the [R2 review](R2-effectcraft-review.md), the [AE workflows and source URLs](../../video/ae.tsv), the [product studies](../../products/README.md) and the [SDK](../../sdk.md).

The test values specify small independent fixtures. Decode linear pixels before display transforms unless the test specifies encoded colours. Inspect committed document records or final files at the public boundary. Use the same fixture for a matched bypass, a parameter or ordering mutant, and the candidate. A generator or exporter can produce no artifact in the bypass. A blocked route requires an observable denial as well as the absence of side effects.

## Workflow coverage and acceptance changes

Each row below lists its changed acceptance cell and the reason for that change. “Covered on paper” refers to the sampled workflow in the AE inventory. The partial and blocked entries identify constraints on completing that workflow. Broader suite features are relevant where the revised operation list names them.

| ID and product | Coverage in revised operations | Why change acceptance |
| --- | --- | --- |
| AE001 · Boris FX Sapphire | Partial. `child-feedback`, `sampled-mask`. | Tests execution and child order across saved edits. Square before gain yields (0.375,0.125). This branch does not prove suites of temporal or masked children. |
| AE002 · Boris FX Continuum | Partial. `live-contour`, `sampled-camera`, `sampled-light`. | Tests effective localized restoration with a moving mask, including outside-mask leakage. The live contour emitter remains a gap. |
| AE003 · Red Giant Universe | Covered on paper for the sampled workflow. | Makes analog-treatment order and transition progress measurable. A dissolve that ignores the treatment yields (0.35,0.65). |
| AE004 · Boris FX Mocha Pro | Partial. `fifth-anchor`, `solved-camera-writeback`. | Tests successful track write-back and removal on the supported donor count. The refusal cell still carries the donor limit. |
| AE005 · Boris FX Silhouette | Covered on paper for the sampled workflow. | Tests spline-guided paint output. A stale-coordinate clone fails both target and old-coordinate samples. |
| AE006 · Red Giant King Pin Tracker | Covered on paper for the sampled workflow. | Uses asymmetric landmarks to catch corner permutation, absent insertion and stale track evaluation. |
| AE007 · Red Giant Spot Clone Tracker | Covered on paper for the sampled workflow. | Isolates donor edits from target tracking, and detects a fixed donor. |
| AE008 · Red Giant Lens Distortion Matcher | Covered on paper for the sampled workflow. | A straight post-warp insert or an undo of the lens correction at the wrong stage fails the line check. |
| AE009 · Red Giant Primatte Keyer | Covered on paper for the sampled workflow. | Requires an actual key and a positive response to protection, on the coverage output. |
| AE010 · Red Giant Supercomp | Covered on paper for the sampled workflow. | Tests the scope and order of a regional adjustment from rendered output. |
| AE011 · Lockdown 4 | Covered on paper for the sampled workflow. | Couples visible attachment to decoded vertex motion and stable UV. |
| AE012 · Composite Brush | Covered on paper for the sampled workflow. | Checks source exclusion and the actual recolor strength. |
| AE013 · Goodbye Greenscreen 2 | Conditional. The local command covers the route. The labelled subject fixture depends on an admitted segmentation graph and reviewed output. | Counts a labelled hole as output evidence and rejects opaque passthrough. Qualified model and suitable fixtures are required. |
| AE014 · Blace 2 | Conditional. The local job covers the route with an admitted detector and short-lived region data. | Uses a consenting or synthetic detection fixture with distinguishable face and background content. Blur over the entire frame fails. |
| AE015 · Depth Scanner 2 | Conditional. Needs a qualified depth graph and shot calibration. Per-frame estimates alone do not establish a fixed depth scale. | Checks the admitted depth plus fog calibration on a known fixture. Per-frame rescaling and ignored far range fail. |
| AE016 · Trapcode Particular | Partial. `sampled-camera`, `timed-peer`. | Tests positive evolving state, birth rate and cold replay within the private scene. The live scene projection remains unsupplied. |
| AE017 · Trapcode Form | Partial. `sampled-camera`. | Tests the declared audio input and deformation gain before claiming live camera support. |
| AE018 · Trapcode 3D Stroke | Partial. `sampled-mask`, `sampled-camera`. | Test requires ordered reveal and rejects a static fully drawn stroke as well. |
| AE019 · Video Copilot Element 3D | Partial. `sampled-light`, `sampled-camera`. | Positive test for private projection. Native scene@1 remains withheld and a live-camera request must fail. Private camera parameters use authored keys, which cannot follow later composition-camera changes. |
| AE020 · Rowbyte Plexus | Partial. `sampled-glyphs`, `live-contour`, `sampled-camera`, `sampled-light`. | Tests threshold-dependent connectivity on supported own points rather than live glyph input. |
| AE021 · Superluminal Stardust | Partial. `sampled-camera`, `sampled-light`, `sampled-mask`, `sampled-glyphs`. | Checks wiring feeds the simulation and cached state actually changes. |
| AE022 · Mettle FreeForm Pro | Partial. `sampled-camera`, `sampled-light`. | Uses an occlusion probe that rejects a flat displacement path or a draw that ignores depth. |
| AE023 · Nebulosity | Partial. `sampled-camera`, `sampled-light`. | Tests ray integration and a density control using a uniform no-noise preset. |
| AE024 · Video Copilot Orb | Partial. `sampled-light`. | Catches a static light or swapped textures on the supported private-light route. |
| AE025 · Newton 4 | Covered on paper for the sampled workflow. | Measures actual motion and collision settling on saved keys. Gravity-only falls below the floor after t=1. |
| AE026 · Video Copilot Optical Flares | Partial. `sampled-light`. | Tests source identity, reordering and driven flare placement on documented local handles. |
| AE027 · Red Giant Real Lens Flares | Partial. `sampled-light`. | Pins the direction and lens-space stability. A direct flare following the source fails. |
| AE028 · Video Copilot Saber | Partial. `sampled-outlines`. | Checks current outlined energy and direction independently of alpha on the input. |
| AE029 · Deep Glow 2 | Covered on paper for the sampled workflow. | A no-op at HDR white and grayscale glow both fail the annular energy check. |
| AE030 · Red Giant Optical Glow | Covered on paper for the sampled workflow. | Tests the falloff rather than only invocation and detects clipping or zero halo. The falloff is an independent control specification. |
| AE031 · Frischluft Lenscare | Covered on paper for the sampled workflow. | Checks that the depth-driven focal plane actually moves, and rejects uniform defocus. |
| AE032 · Magic Bullet Looks | Partial. `draft-statistic`. | Uses asymmetric controls and a positive committed image check despite the precommit histogram gap. |
| AE033 · Magic Bullet Colorista | Covered on paper for the sampled workflow. | Tests a guided numeric correction and catches a no-op or ignored black anchor. |
| AE034 · FilmConvert Nitrate | Covered on paper for the sampled workflow. | Isolates a main grain control from profile changes and detects blanket grain. Fixture requires a pinned stock/profile digest. |
| AE035 · Digital Anarchy Beauty Box Video | Covered on paper for the sampled workflow. | Checks color-conditioned texture smoothing, rather than global defocus. |
| AE036 · Digital Anarchy Flicker Free | Covered on paper for the sampled workflow. | Fixes a quantitative response to periodic fluctuation at matched motion. |
| AE037 · Neat Video Reduce Noise | Conditional. Five bounded frames fit the proposed path. The nine-frame 8K case exceeds the read budget. | Checks actual denoising while disallowing edge motion from an unregistered average. |
| AE038 · RE:Vision Twixtor | Partial. `timed-peer`, `sampled-track-points`, `linked-audio-retime`. | Catches nearest-frame and two-dot blends as well as a fixed time map. This fixture tests the base retime route. |
| AE039 · RE:Vision ReelSmart Motion Blur | Covered on paper for the sampled workflow. | Tests shutter-size response using length²/12 and avoids thresholding an antialiased streak. |
| AE040 · RE:Vision RE:Flex | Partial. `live-mask-pairs`. | A plain crossfade has two separated cores and fails. Live native mask sampling remains absent. |
| AE041 · RE:Vision DE:Noise | Covered on paper for the sampled workflow. | Requires usable denoise in a disocclusion region without substituting a prior card or blurring the letters flat. |
| AE042 · RE:Vision FieldsKit | Partial. `output-cadence-edit`. | Distinguishes reconstruction from field-order metadata alone. The cadence edit remains a separate gap. |
| AE043 · RE:Vision SmoothKit | Covered on paper for the sampled workflow. | Checks signed settings and an interior response without relying on a proprietary smoothing kernel. |
| AE044 · RE:Vision REZup | Partial. `tx.add_asset`, `live-output-extent`. | Uses a discriminating reference fixture instead of counting output dimensions alone. The independent graph digest and reference must be set before implementation verification. |
| AE045 · ScaleUp | Partial. `tx.add_asset`, `live-output-extent`. | Requires a model and parameter-specific independent reference on the current derivative route. Original in-comp behaviour still lacks extent. |
| AE046 · Neural Enhancement Suite | Partial. `tx.add_asset`, `live-output-extent`. | Distinguishes both model stages from a size-only or cleanup-only fallback. Reference values and graph digests are fixture obligations. |
| AE047 · Video Copilot Twitch | Covered on paper for the sampled workflow. | Requires a channel-specific burst and editable signed amount while sampling the same tick. |
| AE048 · Video Copilot Heat Distortion | Covered on paper for the sampled workflow. | Separates actual advection from an imposed stationary ripple or no effect. |
| AE049 · Rowbyte Data Glitch 2 | Covered on paper for the sampled workflow. | Checks nonidentity source remap, the seed and tile invariance. Seed-to-block mapping belongs to the independent fixture. |
| AE050 · AutoFill 2 | Partial. `sampled-bridges`. | Uses the bridge-disabled control to catch passthrough despite the bridged frame matching source alpha. |
| AE051 · loopFlow | Partial. `sampled-guides`. | Tests directional flow and the loop seam with a periodic fixture rather than merely comparing equal endpoints. |
| AE052 · Bendio | Covered on paper for the sampled workflow. | Tests the raster and constraint against a shared geometric reference. The 90° arc has radius 4 px and displaces the start of the trailing end by (4,4). |
| AE053 · Duik | Partial. `click-order`. | Uses the analytic intersections of the two unit circles. Compensated parenting without IK cannot meet the wrist target and side switch together. |
| AE054 · Battle Axe Rubberhose 3 | Partial. `animation.bake`, `animation.restore`. | Proves positive conversion to independent path animation. Restore after external edits remains a separate refusal. |
| AE055 · Joysticks 'n Sliders | Covered on paper for the sampled workflow. | Checks axis, ordering and weights independently of playhead placement. |
| AE056 · Limber 2 | Partial. `click-order`. | Tests actual coupling of editable artwork to mesh pins and excludes rigid translation. |
| AE057 · Flow | Covered on paper for the sampled workflow. | Tests normalized timing and signed amplitudes on unequal segment lengths. |
| AE058 · EaseCopy | Covered on paper for the sampled workflow. | Tests separate ease-only and value-only edit modes on the same target. |
| AE059 · Ease and Wizz | Conditional. The expression route covers the selected numeric track. End-only rebinding or arbitrary track types remain bounded by the motion contract. | A non-bouncing or ignored preset misses the overshoot. The importer contract must supply the independent reference curve. |
| AE060 · Rift | Covered on paper for the sampled workflow. | Checks one clock conversion instead of offsetting a local key by a composition tick count. |
| AE061 · Ray Dynamic Color 2 | Covered on paper for the sampled workflow. | Proves persisted live linkage and stable identity through equal original values. |
| AE062 · Explode Shape Layers 3 | Covered on paper for the sampled workflow. | Tests structural extraction, transform compensation and independent editability rather than unchanged image alone. |
| AE063 · True Comp Duplicator | Covered on paper for the sampled workflow. | Separates one-copy remapping from either retained original aliases or two separate copied children. |
| AE064 · Un-PreCompose | Conditional. Affine extraction fits. Grouped blending, nonlocal effects and noninvertible time maps can defeat extraction. | Pixel parity alone passes a null extraction. Incorrect compensation with translation alone places the lifted child at x=13. |
| AE065 · Auto Crop 3 | Partial. `time-addressed-isolation`. | Requires the full time union, inclusion of partial alpha and compensation across uses. |
| AE066 · Zorro | Covered on paper for the sampled workflow. | Tests exact recalled members, switching groups and restoring an unrelated pre-existing solo. |
| AE067 · Mask & Layer Splitter | Partial. `composite-aware-split`. | Proves independent editability, crop compensation and staggered timings. Subtractive composition remains a separate gap. |
| AE068 · Workflower 2.5 | Covered on paper for the sampled workflow. | Adopts R2's discriminating fixture. Squaring the composite is 0.09 and squaring both layers also changes the control. |
| AE069 · Pins & Boxes | Partial. `live-painted-bounds`. | Checks the supported regeneration route and distinguishes paint bounds from fixed point size. Live reflow remains withheld. |
| AE070 · TypeMonkey | Covered on paper for the sampled workflow. | Separates marker retiming from both no rig and baked fixed timing. |
| AE071 · Font Manager | Covered on paper for the sampled workflow. | Checks pair kerning and line reset. Ignored kerning gives (0,60) on both lines. |
| AE072 · TextDelay | Partial. `incoming-unit-history`. | Tests delayed evaluation at an interior sample with eased values. Live incoming history remains unavailable. |
| AE073 · Digit Fiddler | Partial. `live-styled-formatter`. | Tests carry across the minute boundary. A plain number formatter produces 59 and 60. |
| AE074 · pt_ImportSubtitles | Covered on paper for the sampled workflow. | Tests boundaries, overlaps and a genuinely empty gap; truncating times or replacing A with B at overlap fails. |
| AE075 · Subtitle Pro | Partial. `remote-subtitles`. | Checks the positive local editing route while avoiding the blocked retrieval feature. |
| AE076 · Motion Studio | Partial. `script-action`. | Retains R2's correct affine compensation and makes the primary ease operation observable. |
| AE077 · Motion Tools Pro | Partial. `executable-widget`. | Proves configured action and live parameter binding on the new selection. An ignored layout/action or stale selected layer cannot pass. |
| AE078 · MoBar | Partial. `script-file`. | Tests successful execution of a stored button identity rather than only refusing a missing target. |
| AE079 · Video Copilot FX Console | Covered on paper for the sampled workflow. | Checks that the gallery exports saved content. Reusing the latest snapshot yields blue. |
| AE080 · KBar3 | Partial. `script-button`. | Requires the valid configured action to edit the selected target and distinguishes display names from IDs. |
| AE081 · Expressionist | Partial. `multi-cursor`, `script-action`. | Tests positive atomic application, both targets, and live evaluation. Locked-target refusal remains in its own cell. |
| AE082 · Automation Toolkit Free | Partial. `user-loop`. | Tests successful bounded automation and includes exact evidence of all three edits. Prefix execution cannot satisfy the tuple. |
| AE083 · Automation Blocks | D94/O4 excludes a user-script runtime from core. Local typed block interpretation is a deferred design capability. | Retains the refusal and names the current policy. A bounded visual interpreter is a separate design gap. |
| AE084 · Mister Horse Animation Composer | Conditional. Admitted local fragments fit. General project parsing, universal live previews and web library use are outside the selected route. | Tests out-point anchoring across differing durations. Copying identical absolute key times fades the long clip too early. |
| AE085 · Motion Bro | Partial. `pair-insertion`. | Tests a preset on an already paired placement and checks the B clock independently. Creating the pair remains a gap. |
| AE086 · AEJuice Pack Manager | Partial. `account-download`. | Proves pinned local placement identity and placement time without remote service claims. |
| AE087 · Maxon Studio | Covered on paper for the sampled workflow. | Requires positive typed replacement of both slots and title and catches a master-wide edit. |
| AE088 · Battle Axe Overlord | D67 closes the third-party peer channel. A separately approved local import is usable. | Retains the refusal and editable offline control, and names the prohibited authority. |
| AE089 · Wander | D67 closes provider lookup, downloads and credential-dependent discovery. | Retains the empty-index refusal and makes its network cause explicit. |
| AE090 · Boombox Studio | Partial. `panel-audition`, `remote-stream`. | Aligns the clip by its internal cue, and detects naive start-at-playhead placement (42,54). |
| AE091 · GEOlayers 3 | D67 closes remote geocoding and tile fetch. Supplied local data can render the route. | Retains the offline positive control and the provider refusal. |
| AE092 · Autokroma Influx | Partial. `demux-refill`. | Tests positive host-packet decode and variable-rate seek. Guest-owned range/refill remains withheld. |
| AE093 · Bodymovin | Covered on paper for the sampled workflow. | Tests effective export and independent timing. A joined approximation with lengths (2,2) fails. |
| AE094 · LottieFiles for After Effects | Partial. `target-player-preview`. | Tests positive editable round trip and catches export of the wrong selected animation. Integrated target-player preview remains a gap. |
| AE095 · Autokroma AfterCodecs | Covered on paper for the sampled workflow. | Discerns actual encoding and synchronized tail drain. Equal duration alone would permit silent or reordered output. |
| AE096 · GifGun 2 | Conditional. An approved one-shot export fits. Repeat needs reviewed batch authority or fresh consent. | Tests the selected work area, frame timing and actual output, and distinguishes default full-clip export. |
| AE097 · Dataclay Templater | Conditional. Typed substitution and enqueue fit in separate commits. A draft duplicate cannot be queued by live ID. | Tests row substitution, output naming and immutable enqueue snapshots at the saved writer boundary. |
| AE098 · BG Renderer MAX | Guest process allocation and remote callbacks are withheld. Host-owned background scheduling is a distinct integration gap. | Retains the denial and distinguishes guest process allocation from host-controlled background work. |
| AE099 · QueueMaster | Partial. `label-slot-id`. | Checks that label-specific settings actually route jobs rather than only rejecting a collision. Equal display colours remain ambiguous. |
| AE100 · PreFlight | Covered on paper for the sampled workflow. | Requires reachable-object discovery, correct switch semantics and a real typed fix. |

## Other changed cells

| ID | Cell | Change | Reason |
| --- | --- | --- | --- |
| AE001 | `comparison` | native graph control with identical pinned child kernels, plane formats, sampling and dissolve | Hold algorithm, inputs and output quality fixed instead of timing graph shape alone. Native arm availability remains unverified. |
| AE001 | `operations` | Add `layers.layer`, `temporal.at`, `temporal.atlas`, `job`, `interact@1`, `asset.preset`, `missing:sampled-mask`. | Add aux image ports, temporal samplers, planar fitting/handles and preset browsing. A dynamically selected tracked mask inside a processor child is still missing. |
| AE001 | `scopes` | common::OwnData, common::OwnFrames, media.read(Layers)[matte-and-background] | The fit needs placement frames and bound external images need a media grant. |
| AE001 | `ui` | Builder and flare-design workspace + inspector + viewer handles + preset browser | Separate Builder, flare editing and preset workflows exist in the vendor product. |
| AE002 | `operations` | Add `ui.page`, `ui.preview`, `asset.preset`, `missing:sampled-light`. | Particle Illusion uses a designer and preset libraries. Its host-native light emitter requires the same scene port family as its camera. |
| AE002 | `scopes` | common::OwnFrames, common::OwnData, media.read(Layers)[holdout], document.read[contour-and-camera], document.read[camera-and-light] | Marks the scene inputs the full case would require, with sampled rendering still withheld. |
| AE002 | `ui` | tracked restoration workspace + particle designer with preset preview + inspector | The particle designer is a separate authoring surface behind the effect. |
| AE004 | `comparison` | independent planar-warp and clean-plate control using identical anchors, donor count and contours | Existing native comparison has no demonstrated equal-quality reconstruction arm at the pin. |
| AE004 | `operations` | Add `command`, `tx.keys_set`, `create`, `motion.mask`, `motion.contour`, `missing:solved-camera-writeback`. | Project corner-pin properties and typed spline keys using existing plans. The host-specific solved-camera creation and key mapping is described but has no complete public write-back contract in the checked chapter. |
| AE004 | `scopes` | common::OwnFrames, common::OwnData, media.read(media::Frames)[optional-external-donors], document.edit[track-keys-and-masks] | The separate write-back action requires authority on the selected native destination. |
| AE011 | `comparison` | independent mesh solve plus warp and serialization on the same features, UVs and sample ticks (reference required) | Corrects the R2 wrong comparison judgment. No native EffectCraft mesh tracker is evidenced. |
| AE011 | `operations` | Add `ui.page`, `interact@1`. | Add the interactive viewer mesh placement and correction before the solved mesh is written. |
| AE011 | `ui` | mesh-edit workspace with viewer handles + inspector + export command | Corrects the R2 wrong UI judgment. Mesh point authoring precedes render and export. |
| AE019 | `operations` | Add `io.importer`, `anim@1`, `missing:sampled-camera`. | Mesh ingest and private keyed projection fit the design. The live composition camera central to track integration needs scene@1. |
| AE019 | `refusal` | Refuse missing sampled composition camera or selected light, or a draw split that changes transparent order | Applies the withheld scene binding to the camera as well as the light. |
| AE019 | `scopes` | files[model-read], media.read(Layers)[texture], document.read[camera-and-light], common::OwnData | The full product case depends on both selected scene feeds. |
| AE020 | `operations` | Add `ui.panel`, `missing:live-contour`, `missing:sampled-camera`, `missing:sampled-light`. | The inherited case requires transformed native paths, and the author documents the object dock and camera and light response through nested compositions. |
| AE020 | `scopes` | common::OwnData, document.read[glyphs-paths-camera-and-light] | Records the native scene sources needed alongside sampled paths. |
| AE020 | `ui` | object-tree dock + point capture + inspector | The dockable tree organizes geometry, effectors and renderers. |
| AE021 | `operations` | Add `draw@1`, `missing:sampled-light`, `missing:sampled-mask`, `missing:sampled-glyphs`. | The official guide describes scene lighting and emitters on native lights, masks and text. Private force and volume evaluation still fit. |
| AE021 | `scopes` | common::OwnData, media.read(Layers)[texture], document.read[camera-light-text-and-masks] | Records the desired full workflow's explicit host inputs alongside the private preset route. |
| AE022 | `operations` | Add `interact@1`, `missing:sampled-light`. | The mesh control grid can use existing handles. Host-lit materials require sampled scene lights. |
| AE022 | `refusal` | Refuse live camera matching from a static matrix, missing light samples or excess subdivisions | A static matrix does not establish live scene matching or lighting. |
| AE022 | `scopes` | media.read(Layers)[height], document.read[camera-and-light] | Records the requested light binding alongside the camera. |
| AE022 | `ui` | displacement inspector + viewer mesh grid handles | The public guide describes animated XYZ control points as well as displacement-map controls. |
| AE023 | `operations` | Add `missing:sampled-light`. | The volume's layer-mask input can be a raster binding. The author describes multiple point lights that need typed scene samples for the native-light case. |
| AE023 | `scopes` | media.read(Layers)[density-mask], document.read[camera-and-light] | Records the requested point light binding. |
| AE026 | `operations` | Add `asset.preset`. | The flare-design workflow reuses saved ordered sets of lens elements. |
| AE027 | `operations` | Add `ui.page`, `ui.preview`, `asset.preset`, `interact@1`. | The Designer edits and saves preset configurations and the effect controls position the flare on the composition. |
| AE027 | `ui` | flare-design workspace + preset browser + lens inspector and viewer position handle | Corrects the inspector-only description using the Maxon Designer and position controls. |
| AE032 | `operations` | Add `nest@1`. | The existing nest.entry list is an ordered nested grade stack and needs the declared nesting extension. |
| AE038 | `operations` | Add `layers.layer`, `interact@1`, `missing:timed-peer`, `missing:sampled-track-points`, `missing:linked-audio-retime`. | Pro separates foreground with matte layers and accepts tracked point guides. A peer layer port alone cannot fetch every source-bracket time, and raster TimeMap samples pictures only. Animated remap parameters can represent direct frame-number mode. |
| AE038 | `refusal` | Missing weights disable learned mode. Reject ambiguous timestamps, unbound bracket mattes or live point guides without sampled input | The Pro path must not silently replace a missing guide or bracket matte with unguided base flow. |
| AE038 | `scopes` | media.read(Layers)[foreground-and-background-mattes], document.read[tracking-points] | Records explicit Pro matte feeds and native tracking-point sources. The conventional-flow fixture uses only its primary input. |
| AE038 | `ui` | speed and source-frame inspector + Pro track-point handles and matte bindings | Separates independently keyed source frame from speed mode and adds the manual guide workflow. |
| AE044 | `operations` | Add `asset.model`, `missing:live-output-extent`. | Admit the learned reconstruction model. The resized preview placement needs a different grid from the live slot, independently of downstream asset adoption. |
| AE045 | `operations` | Add `missing:live-output-extent`. | Record the in-comp extent gap independently of the file and reimport route. |
| AE045 | `ui` | effect inspector for in-comp controls, plus job progress and import review for derivative file | Separates the author-facing effect controls from the usable derivative workaround. |
| AE046 | `operations` | Add `missing:live-output-extent`. | The ordered-model file route can publish a larger raster. Live output enlargement needs a separate contract. |
| AE053 | `operations` | Add `ui.panel`, `tx.child`, `motion.pin`, `binding::input`. | The dock chooses rig tools and writes through existing pin children and bound expression targets. Linkage is part of the character rig, separate from click-order loss. |
| AE053 | `ui` | rigging dock + role selection dialog + viewer controls | The R2 wrong UI cell had only the selection dialog. This restores the dock and controls. |
| AE056 | `operations` | Add `motion.pin`. | The existing pin-child path needs an explicit motion pin kind for the product's mesh-attachment case. |
| AE066 | `operations` | Add `ui.panel`. | The tagged sets are selected and isolated from a persistent panel. Existing typed layer fields cover the switch edits. |
| AE066 | `ui` | layer-tag dock + select and isolate commands | Reflects the panel and its positive tag operations rather than commands alone. |
| AE076 | `operations` | Add `tx.set_many`, `motion.transform`. Remove `missing:tx.translate`. | Use the existing keyable anchor and parent-space position fields to write a compensated pivot in one transaction. The inherited missing translation alias does not denote a missing pivot mechanism. |
| AE081 | `operations` | Add `binding::input`, `missing:script-action`. | Bound project references support expressions. The author also ships a script execution mode, which core policy defers without changing expression support. |
| AE098 | `operations` | Remove `missing:queue`. | The existing doc.motion queue read covers immutable status and progress. The worker and remote authority gaps are separate. |

## Policy and design gaps

- **AE083.** The core refusal follows D94/O4 and keeps the dispatch counter at zero. R2 identified a capability gap within the offline design. A bounded visual loop could use a separately admitted interpreter with metering and one reviewed transaction. The tooling chapter already identifies a deferred interpreter route. A declared macro supplies no runtime loop. [D94 and O4](../../decisions.md) · [Deferred script tier](../../tooling.md#the-script-tier-later-o4)
- **AE088, AE089 and AE091.** The live peer session, vendor media discovery and online map lookup exercise denied access under D67. AE088 and AE091 retain positive checks for a separately picked vector file and available local tiles. [D67](../../decisions.md) · [Permissions boundary](../../permissions.md)
- **AE098.** Guest-launched processes and remote monitoring remain blocked. The native queue can expose authorized progress and stage rows. A separate host acceptance would pin a queued revision, continue editing and then decode the committed revision while the live project shows the newer edit. This documents the background-rendering capability gap alongside the blocked guest workflow. [Queue design](../../sdk.md#710-the-render-queue) · [E-39](F1-joins/seams.tsv)

## Recurring missing operations

The join has **74 missing-operation occurrences** across **50 distinct rows** and **47 distinct tags**. Each family counts a row once. A row can occur in multiple families. These tags describe both capability gaps and gated operations.

| Family | Rows | IDs | Tags within family |
| --- | --- | --- | --- |
| Live composition camera or light | 12 | AE002, AE016, AE017, AE018, AE019, AE020, AE021, AE022, AE023, AE024, AE026, AE027 | `sampled-camera` (9), `sampled-light` (9) |
| Sampled masks, contours, guides, glyphs, painted bounds or tracking points | 11 | AE001, AE002, AE018, AE020, AE021, AE028, AE038, AE040, AE050, AE051, AE069 | `sampled-mask` (3), `live-contour` (2), `sampled-glyphs` (2), `sampled-outlines` (1), `sampled-track-points` (1), `live-mask-pairs` (1), `sampled-bridges` (1), `sampled-guides` (1), `live-painted-bounds` (1) |
| User-authored program or executable action | 7 | AE076, AE077, AE078, AE080, AE081, AE082, AE083 | `script-action` (2), `executable-widget` (1), `script-file` (1), `script-button` (1), `user-loop` (1), `user-program` (1) |
| Online or live third-party access | 7 | AE075, AE086, AE088, AE089, AE090, AE091, AE098 | `remote-subtitles` (1), `account-download` (1), `live-peer-session` (1), `federated-search` (1), `remote-stream` (1), `geocoding-and-tiles` (1), `remote-monitor` (1) |
| Adoption of generated media as project assets | 3 | AE044, AE045, AE046 | `tx.add_asset` (3) |
| Larger raster grid in the live effect placement | 3 | AE044, AE045, AE046 | `live-output-extent` (3) |
| Click-ordered selection | 2 | AE053, AE056 | `click-order` (2) |
| Another layer at processor bracket time | 2 | AE016, AE038 | `timed-peer` (2) |
| Key bake and revision-checked restore | 1 | AE054 | `animation.bake` (1), `animation.restore` (1) |
| Host analysis write-back contract | 1 | AE004 | `solved-camera-writeback` (1) |

AE004 adds existing typed keys and editable mask contours to the row. Solved-camera write-back still needs a complete host mapping. The renderer extensions are separate. `scene@1` withholds per-sample camera and light access. `extent@1` offers a different grid only in export slots. Writing a derivative file and adopting it into the project are separate operations. [SDK inputs and extensions](../../sdk.md#515-extensions-other-times-other-layers-sound-nesting-models-files) · [Kinds and extent restrictions](../../kinds.md)

The local Sapphire census has 207 of 298 rows tagged `listed` in the `mocha` column and 21 `Time Effects`. Counting exact comma-separated `Matte` or `Background` inputs gives 181 rows, including ordinary foreground/background pairs. The broader count uses explicit input labels. R2 reports 78 without a matching filter definition. [Sapphire census](../../video/sapphire.tsv)

## Seeded hard-counterexample sample

Seed **1213**. Python 3 `random.Random(1213).sample(pool, 10)`, where `pool` is the 95 rewritten unblocked IDs in canonical TSV order. The three columns are fixture predictions. Scratch assertions checked the numerical arithmetic and cue states. Editor execution and installed plugins were outside the experiment.

| Row | Correct | Wrong ordering or ignored input | Do-nothing output |
| --- | --- | --- | --- |
| AE066 | At recall Y, selection/solo are both {B,C} | Always recalls X, both {A,B} | Both {D} |
| AE064 | Lifted child in parent stack, x=16 | Lifted child exists, but ignoring scale gives x=13 | No lifted child. Nested render may still show x=16 |
| AE070 | Aim x=20/3 at tick 10 | Fixed original keys give x=10 | Static fixture camera x=0 |
| AE020 | At radius 8 the x=2/x=8 probes are (on,on) | Fixed radius 5 gives (on,off) | (off,off) |
| AE043 | Ripple amplitude ratios (0.5,1,1.5) | Ignoring sign gives (1.5,1,1.5) | (1,1,1) |
| AE079 | First snapshot PNG decodes red (255,0,0) | Exports latest snapshot, blue (0,0,255) | No PNG |
| AE074 | At frame 3 active captions are {A,B} | Single-track overwrite leaves {B} | ∅ |
| AE051 | Signed forward/reversed arc displacement (+4,−4) px | Ignoring reversal gives (+4,+4) px | (0,0) px |
| AE025 | At 1.25 s decoded box centre y=1 | Ignores the floor and falls to y=−1.25 | Unkeyed box holds y=5 |
| AE009 | Protection-on and protection-off matte pairs ((0,1),(0,0)) | Ignoring protection gives ((0,0),(0,0)) | ((1,1),(1,1)) or no matte |

## Fixture and route confidence

- **AE001.** The Builder fixture uses two asymmetric kernels to distinguish correct order, reversed order and passthrough. For gain 1.5 on input 0.5 those are 0.5625, 0.375 and 0.5. The revised acceptance exercises the nested image path. A masked child, a temporal child and a two-source transition remain separate workflow proofs.
- **AE019.** The positive witness keys private projection parameters against a synthetic plate. The main track-matching workflow still needs a live binding. Its delivery proof should vary only the composition camera after placement and require the same 0.5 px projection bound once available. With the current contract require an explicit unsupported-binding report.
- **Doubtful fixture readiness.** AE013–AE015 require admitted independent model fixtures and ground truth before their thresholds can be qualified. AE034 needs fixed profile and stock bytes. AE044–AE046 need frozen independent model controls and model digests, with distinct bilinear or bypass predictions. AE049 and AE059 need reference remap and ease definitions. The TSV states the intended output and explicit null for each. Evidence remains on paper.
- **Doubtful route readiness.** AE054's bake requires the missing direct bake contract or a separately proved sampled-write route. AE065 requires time-addressed isolation for its duration scan. The positive checks describe the target behavior across these gaps, and an implementation needs the capability before running the positive check.
- **Comparison arms.** AE001, AE004 and AE011 describe equivalent reference work. Matching child kernels, donor count and solved mesh inputs are fixture requirements. An equivalent native EffectCraft implementation at the pin has yet to be demonstrated for those whole pipelines.

## Public first-party confirmations

For author-supplied marketplace listings I used the author's product description. Other row assessments use the inherited AE inventory and its per-ID source evidence. Product pages establish workflows and controls. The numeric fixtures are independent test inputs.

| ID | Checked | Claim and source |
| --- | --- | --- |
| AE001 | 2026-12-13 | Boris FX documents the separate Builder, flare designer and preset browser and supports Mocha splines in the Builder. [Sapphire product and FAQ](https://borisfx.com/products/sapphire/) |
| AE002 | 2026-12-13 | Boris FX describes particles emitted from host text or masks and emitters attached to native lights and 3D layers. Its designer saves combinations of emitters and forces. [Continuum release history](https://borisfx.com/products/continuum/) |
| AE004 | 2026-12-13 | Boris FX documents applying corner-pin X/Y tracking data, making native AE spline masks and generating camera motion from a solve. [Mocha Pro user guide](https://borisfx.com/documentation/mocha/2026.5.0/) |
| AE011 | 2026-12-13 | The author documents deforming-surface tracking, attachment in a stabilized comp, hero-frame mesh UVs and Alembic export. The author's tutorial description includes point correction and custom mesh editing. [Lockdown product](https://aescripts.com/lockdown/) · [Author's tutorial](https://www.youtube.com/watch?v=u1ukkn-Apaw) |
| AE019 | 2026-12-13 | The vendor's tracked truck composite uses a composition 3D camera track to align a rendered model. The handbook calls for an AE two-node camera and describes independent model groups and texture import. [Video Copilot tutorial](https://www.videocopilot.net/tutorials/3d_truck_compositing/) · [Element handbook](https://www.videocopilot.net/assets/public/misc/Element_Help_Files.pdf) |
| AE020 | 2026-12-13 | Rowbyte describes text outline particles, path objects, a dockable object tree and the native camera and lights through collapsed nested comps. [Plexus features](https://www.rowbyte.com/plexus) |
| AE021 | 2026-12-13 | Stardust's guide shows modular emitters and forces, native lights as emitters or spline controls, and masks or text as path inputs. [Stardust user guide](https://superluminal.tv/user-guide) |
| AE022 | 2026-12-13 | Mettle describes 3D mesh warp, animated control points and a separate displacement-map tool. The indexed vendor user-guide excerpt specifically identifies native AE point, parallel, spot and ambient lights. The web reader did not open the full PDF. [FreeForm Pro](https://www.mettle.com/product/freeform-pro/) · [Guide excerpt, material properties](https://www.mettle.com/ffpro/Complete%20User%20Guide%20for%20FreeForm%20Pro%20and%20ShapeShifter%20AE.pdf#page=48) |
| AE023 | 2026-12-13 | The author lists ray-marched density from noise, layer masks and ramps, and point lights with a release-history reference to parented light coordinates. This supports recording a native scene light need for the lit variant. [Nebulosity](https://aescripts.com/nebulosity/) |
| AE026 | 2026-12-13 | Video Copilot lists editing individual flare elements, saving flare presets and choosing specific AE lights to drive them. [Optical Flares](https://www.videocopilot.net/products/opticalflares/) |
| AE027 | 2026-12-13 | Maxon shows the Designer preview and presets, and documents positioning via After Effects lights after leaving Designer. [Designer](https://help.maxon.net/rg/en-us/Content/html/03-Real-Lens-Flares_lens-flare-designer.html) · [Effect controls](https://help.maxon.net/rg/en-us/Content/html/13-Real-Lens-Flares_effects-controls-panel.html) |
| AE038 | 2026-12-13 | RE:Vision's After Effects release notes describe foreground matte separation, source-time track-point settings and separate Speed and Frame Number controls. Version 8.3.0 also lists in-effect audio retiming in AE. [Twixtor for AE release notes](https://revisionfx.com/products/twixtor/after-effects/release-notes/) |
| AE044 | 2026-12-13 | RE:Vision lists both same-dimension detail enhancement and separate resolution changes. [REZup features](https://revisionfx.com/products/rezup/) |
| AE045 | 2026-12-13 | The author markets enlargement up to 10× and detail enhancement in an AE effect. The independent fixture's specific enhancement settings and probes must be defined by the Craft implementation. [ScaleUp](https://aescripts.com/scaleup/) |
| AE046 | 2026-12-13 | The author lists cleanup and superresolution models up to 16× pixel count. Cleanup followed by enlargement is the representative two-stage fixture. [Neural Enhancement Suite](https://aescripts.com/neural-enhancement-suite/) |
| AE053 | 2026-12-13 | Duik's public user-facing changelog documents the rigging tools panel, manual and automatic IK, a reverse-side control and bones driving puppet pins. [Duik changelog](https://duik.org/guide/Angela/misc/duik-16-changelog.html) |
| AE056 | 2026-12-13 | The author documents limb rigs made from vector and raster artwork, indicators and puppet-pinned layers. [Limber 2](https://aescripts.com/limber/) |
| AE066 | 2026-12-13 | The author describes layered tags with group select and isolate actions. The exact solo restoration is the Craft fixture. [Zorro](https://aescripts.com/zorro-the-layer-tagger/) |
| AE068 | 2026-12-13 | The author describes copying linked effects to selected layers and refreshing their linked copies after structural changes. [Workflower](https://aescripts.com/workflower/) |
| AE069 | 2026-12-13 | The author's example changes copy and automatically updates attached pins and the layout. [Pins & Boxes overview](https://docs.mamoworld.com/ebook/content47.html) |
| AE076 | 2026-12-13 | The vendor describes easing graphs, independent pivot compensation, and reusable palette and script libraries. [Motion Studio](https://mtmograph.com/products/motion) |
| AE081 | 2026-12-13 | The author's listing confirms multi-property expression application, multiple cursors, errors at the relevant line, property pick-whip and a separate script execution mode. [Expressionist](https://aescripts.com/expressionist/) |
| AE083 | 2026-12-13 | The author documents loops over the project's layers, assets and frames and general task repetition. [Automation Blocks loop guide](https://docs.mamoworld.com/automation-blocks/block-reference/loops/) |
| AE088 | 2026-12-13 | The vendor documents editable push and pull between design tools and the After Effects timeline. [Overlord](https://battleaxe.co/overlord) |
| AE089 | 2026-12-13 | The vendor documents searching remote stock sources and dropping the chosen item into the project. [Wander](https://mtmograph.com/products/wander) |
| AE090 | 2026-12-13 | The vendor positions a sound-effects library around finding sounds and syncing them to video. The cue offset and impulse positions in this join are fixture inputs. [Boombox Studio](https://mtmograph.com/products/boombox) |
| AE091 | 2026-12-13 | The author's listing names online map databases and tileservers and supports drawing editable routes. [GEOlayers 3](https://aescripts.com/geolayers/) |
| AE092 | 2026-12-13 | The vendor documents importing Matroska and other formats into Adobe hosts without intermediate conversion. [Influx](https://www.autokroma.com/Influx) |
| AE095 | 2026-12-13 | The vendor lists ProRes 422 in MOV and direct After Effects queue export. The explicit stereo PCM and cue positions are the Craft acceptance profile. [AfterCodecs](https://www.autokroma.com/AfterCodecs) |
| AE097 | 2026-12-13 | Dataclay documents batch generation from a data source, an asset directory and an output directory bound to a target composition. [Templater batch documentation](https://support.dataclay.com/templater/content/how_to/output/rendering_versioned_video_in_a_batch_process.htm) |
| AE098 | 2026-12-13 | The authors distinguish rendering compositions in the background during editing, multiprocessing, and remote monitoring. [BG Renderer MAX](https://aescripts.com/bg-renderer/) |

## Validation

Compared all 100 IDs and all 12 columns against the canonical TSV. The audit accounts for **147 changed cells** (100 acceptance, 3 comparison, 22 operations, 3 refusal, 9 scopes, 10 ui). Every unblocked test has exactly one explicit null output. The 184 seam records are byte-identical to the canonical table (SHA-256 `95bb4842bf0ab54f4d103354f1d0dfcd6c240c7cb105fa94867f0debe2ee55a2`). The seam validator verifies the whole copied registry. All three commands exited zero.

Run from `plugins-home`.

```text
$ cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s
```

```text
$ tools/xtask/target/debug/xtask joins docs docs/system/plan/work/F1-joins
study	rows	paper	partial	blocked	host-only	verified	missing_operations	acceptance_without_null	distinct_shapes
anicraft	pending
cadcraft	pending
craft-anything	pending
deckcraft	pending
designcraft	pending
effectcraft	100	41	54	5	0	0	74	0	93
figcraft	pending
filmcraft	pending
gridcraft	pending
lightcraft	pending
loopcraft	pending
mailcraft	pending
materialcraft	pending
notecraft	pending
pdfcraft	pending
photocraft	pending
solidcraft	pending
solidcraft-fusion	pending
soundcraft	pending
soundcraft-protools	pending
stencilcraft	pending
texturecraft	pending
vectorcraft	pending
wordcraft	pending
seam	cases
E-01	100
E-02	100
E-04	96
E-05	96
E-06	87
E-15	74
E-03	61
E-09	54
E-08	53
E-13	53
E-14	53
E-11	52
E-18	51
E-23	51
E-10	49
E-12	49
E-16	33
E-32	28
E-07	27
E-20	24
E-19	20
E-21	19
E-25	19
E-37	18
E-24	14
E-33	14
E-22	12
E-34	12
E-38	12
E-17	10
E-27	10
E-35	9
E-36	9
E-30	7
E-39	6
E-40	6
E-28	5
E-31	5
E-26	3
E-29	3
E-41	2
E-42	1
```

```text
$ tools/xtask/target/debug/xtask seams docs/system/plan/work/F1-joins ..
seams	184	verified
```

## Handoff

The candidate is ready for integration review. Runtime proof is owed on each stated route, including the writer references and live-scene inputs. The existing paper grades still describe the proposed design.
