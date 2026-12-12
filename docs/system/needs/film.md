# FilmCraft under editorial load

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under [the spine](../00-spine.md)

## 1 Summary

Nothing in the design is built.
The sample covers 30 products or suites and all 100 FilmCraft rows.
Five workflows are Buildable, 16 are Buildable with a named loss and nine are Blocked. I found 17 gaps.
Premiere is the baseline. Resolve tests shared effects and managed colour. Final Cut tests title and subtitle handoff.
The hardest picture problem is deciding which analysed samples still describe a changed shot.
A four-frame cut already has two incompatible progress rules in the design.
The codec contract covers reorder and drain. Real camera files stress acquisition and stream selection before decode.
The audio path can compensate a delayed insert. A live insert cannot call the proposed model service.
A local panel can propose a cut. A review service needs a separate product decision on sending media.
Start with one cut, one profile, one multicam edit, one delayed insert and one round-trip movie.

## 2 Inventory check

I compared the [100 rows](../../redesign/apps/filmcraft.tsv) and [prior study](../../redesign/apps/filmcraft.md)
with public manuals, storefronts, product notes and editor reports. Counts are workflow coverage, including
components within suites. They cannot measure installations. The forty hard cases are in Part 4 of
[requirements](../research/requirements.md), especially H01–03 and H06–09. Part 5 adds portable looks,
shared analysis and repeatable delivery. Its older gap list predates the viewer, named outputs and flow service.

| Evidence | What it supports | Decision |
|---|---|---|
| Adobe Exchange popularity view (S01) | Motion Bro, Motion Array, Free Stock Search and Epidemic Sound surface alongside free transition packs. Featured placement and free listings confound sales. | Add Motion Bro and Motion Array separately. A template drop differs from a licensed stock download. |
| VideoHive weekly Premiere title sales (S02) | Typing Titles and Minimal Titles appear in a category sales list. The displayed sales are small and the list rolls. | Include ordinary editable title packs alongside 3D designers. No inference about paid effect ranks. |
| Editor discussions (S03, S04) and marketplace roundup (S05) | Repeated mentions of Excalibur and Mister Horse. Watchtower, Film Impact and Captioneer also appear. | Keep panel workflows even where the host adds a competing feature. |
| Vendor adoption claim (S06) | Mister Horse reports over 500,000 editors. No comparable independently measured denominator. | Give the pack browser a separate test from the renderer. |
| Final Cut marketplace and documentation (S07, S08, S09, S10) | Tracking Callouts can pin text while the leader follows the subject. Transcriber hands subtitles to another editor. Caption formats have different validation rules. | Add Tracking Callouts and Transcriber plus a caption validation case. |
| Resolve and multi-host products (S11, S12, S13) | Sapphire spans several OpenFX hosts. Dehancer names DWG, ACES and Cineon. LUT Manager previews libraries across applications. | Add an OpenFX portability case and Color Finale LUT Manager. Avoid counting host ports as separate algorithms. |

**Inventory corrections.** FC098 is correctly labelled built-in. Adobe identifies over 90 former Film Impact
effects and transitions in Premiere 26. Keep the old names as search aliases in the research (S14, S15, S16).
FC034–036 and FC096–097 are host comparators too. FC028 needs a version qualifier. Premiere 25.6 and later
include the V4 panel, while the earlier Comments integration has a different scope (S17, S18).
FC013 already has the current Animation Composer name (S06). Add the former name for searches.

FC047 and FC048 pin dated versions. Use Mercalli for Adobe and VitaScene V5 PRO as current comparison labels
(S19, S20). Retain V2 for historical documents. FC079's requirements page stops at CC 2019 (S21).
Treat FC085 as historical as labelled. Current support for that bundled trial is unverified.
Keep FC100 as adjacent. PluralEyes entered limited maintenance (S22). Syncaila documents the exchange route (S23).
FC056 is Looks, FC057 Mojo and FC054 Twixtor. The hard-case references to FC057 for Looks and FC053
for Twixtor should point to FC056 and FC054 respectively.

**Further rows to add.** Split FC080 into decode and source controls with a proxy regeneration case.
Add a VFR conform test, a separate proxy relink test, and a multistream import collision (S24, S25, S26).
Add a first-class camera-original archive with attached proxies (S27). Keep a separate test for a video track
insert only if a host offers it. The studied Premiere workflows establish clip effects, adjustment layers and
audio track inserts (S28, S29). They do not establish a general video track effect slot.

## 3 Teardowns

Each Anatomy describes public behaviour. Needs are derived requirements. A build sheet proposes an equivalent
workflow with original implementations. It predicts neither visual identity nor binary compatibility.
Numbers P01–P30 identify products throughout. Source numbers refer to §9.
“Buildable” requires the stated job through final output. “Buildable with a named loss” retains an independently
useful job. “Blocked” means a defining result cannot be promised. I count only the core permissions and qualified
offers, with no assumption of a native helper, a future service or a proprietary format reader.

### Reading the build sheets

| Key | Design evidence and rule used on every sheet |
|---|---|
| K | [Kinds](../kinds.md) §§1–2 and §3.2. All kinds are version 1. Extensions require a matching slot. [Decisions](../decisions.md) D31–50 override stale examples. |
| F | [FilmCraft](../apps/filmcraft.md) §2 slots and levels, §3 documents, §4 compute, §5 UI, §6 persistence. A proposed kind slot alone proves no optional extension. |
| D | [Document API](../document-api.md) §§1–5 common reads and edits, §6 reviewed fixes, §7 families, §8 typed app commands, §9 focus, §10 media. “None” means no document API. |
| C | [Compute](../compute.md) §§2–4 tagged images and Graph, §5 Shader, §7 Kernel, §8 audio, §9 services, §§10–13 caches and failure. Kernel in a job means bounded Wasm CPU work outside playback. |
| U | [UI](../ui.md) §2 generated controls, §3 widgets, §4 canvas and taps, §5 viewer, §6 slots, §8 windows. K §§2.7–2.10 supply command, view, tool and job contracts. |
| P | [Permissions](../permissions.md) §§1–4 per entry, §6 picked files, §8 revocation, §9 broker, §13 ceilings. None includes bound input, own UI and private settings. |
| S | [Persistence](../persistence.md) §§2–4 records and missing rules, §6 output, §§8–12 bake, presets, node data, copy and caches. |
| E | [Engine](../engine.md) §§3, 6–8, 10–12 package, instances, spans, budgets and runtimes. Native requires separate approval and desktop qualification under [the spine](../00-spine.md) §§4, 8. |

On the web a session needing synchronous host calls requires a worker able to block (D48).
For all sheets, save stable placement and parameter IDs, animation, version pins, digest and typed dependencies
for every live effect. Opening stays inert. Preview substitutes below are labelled. Final output needs an exact
matching rendition or stops for affected placements. Committed native edits and copied assets survive removal.
Missing panels leave placeholders. A pending job cannot publish after revocation. See S §§4–6 and D24–26.
These are proposed recovery rules. Actual reopen behaviour without each vendor installation is unverified.
Trial restrictions are separately identified. Unless a source says otherwise, account requirements, activation
traffic, internal file layouts and CPU versus GPU implementation are unknown. No sheet grants licensing traffic.
All local proposals operate offline. Sibling entries must obtain their own grants, even within one package.

### P01 · Boris FX Continuum · FC062, FC070–072

**Anatomy.** Place Lens Flare Dissolve at an edit, scrub through the flare and move its controls in the
viewer. The flare travels with the dissolve. The wider suite also generates noise maps, titles and particles.
Particle Illusion can import STL models. Boris describes GPU changes for Premiere and an unlicensed watermark
(S30, S31, S32). The cut, authored settings, emitter resources and any picked model are different dependencies.

**Needs.** Resolve both placed images, alpha, timing and handles before adding light. A generated emitter
needs stable simulation time and camera-independent local geometry. A tracked mask depends on the shot.
Importing a mesh must never imply access to a scene camera.

**Build sheet.** K §§2.1–2.2, F §§2,4. Use `raster.transition` on the cut, `raster.effect` on a clip,
`raster.generator` with `feedback@1` for a simulated source and `asset.preset` for variations.
Graph combines light and pixels. Shader handles the flare. Kernel advances particles. No document access
or grant for bound pictures. A model picker needs `files`. A mask job needs D §§5,10, `document.read`,
`media.read` and `document.edit`. U §§2,5 supply point handles. Save model identity and seed, discard
derived checkpoints on upstream change. S §4 shows a cut, bypass or transparent generator as appropriate.

**Verdict.** Buildable with a named loss. Local filters work. Cut timing, tracked-mask reuse and accelerated
depth draws remain unresolved for the suite (G-FLM-04, G-FLM-01, G-FLM-13).

### P02 · Boris FX Sapphire · FC063–069

**Anatomy.** Drop an effect or transition builder onto footage, open its editor, wire nodes, publish selected
controls and return to the host. A tracked Mocha mask can restrict an effect. Boris documents a Premiere
case where the second side is unavailable to the preset browser. Its OpenFX edition serves Resolve, Fusion,
Flame, Nuke and VEGAS. An older trial note warns of watermarks and later black output (S33, S34, S11, S35, S32).

**Needs.** A preview must show both sides from the same pinned cut as final. Published controls need durable
identities after reordering nodes. Tracking data must still refer to the same source. GPU timeouts must be
reported. An effect shared across editors still has to negotiate masks and time windows separately.

**Build sheet.** K §§2.2,3.2, U §§2,3,6. Bind `raster.effect` and `raster.transition` with `nest@1`,
`ui.page` in workspace with NodeGraph and Preview, `asset.preset` and a tracking `job`.
Graph and Shader handle bloom and distortion. No grant or document API for the bound render. The editor
uses D common placement edits with `document.read` and `document.edit`, the job also needs `media.read`.
Save child pins, graph edges, promoted controls and mask data. S §§2,4 require validation through missing
children. A stale child cannot turn into a clean export via the parent.

**Verdict.** Buildable with a named loss. Standalone effects work. Builder control rebinding, analysed
masks and transition endpoints need G-FLM-14, G-FLM-01 and G-FLM-04. No foreign plugin loading.

### P03 · Film Impact transitions in Premiere · FC098 with FC096–097

**Anatomy.** Find a renamed transition such as Zoom Blur, drag it to the cut, set duration and alignment
and scrub the result. Premiere can warn and repeat edge frames if handles run out. Former Film Impact
effects also include Camera Shake. These are integrated features in the current reference (S14, S16, S15, S36, S37).

**Needs.** Preserve the difference between absent by design, outside a restricted subclip, failed and
pending. Validate every sample of reverse or curved playback, including interpolation neighbours.
A batch resize must recheck both affected sides under the same locks before any cut changes.

**Build sheet.** K §2.2 `raster.transition`, optional `temporal@1` for motion sampling, `asset.shader`
for a simple zoom. Shader samples two upstream textures. Graph mixes premultiplied results.
F §4 owns the span. U §2 controls sit beside native alignment. No grants or document API to render.
A batch `command` uses `document.read`, `document.edit`, D §§5,7.2 and F §3 transition commands.
Keep both endpoint IDs, span and settings. S §4 substitutes a marked hard cut on removal.

**Verdict.** Blocked for a portable, frame-exact transition until G-FLM-04 resolves the final sample.
FilmCraft deliberately rejects missing handles. A separately approved shorter span is a valid alternative.

### P04 · Red Giant Universe · FC076

**Anatomy.** Open the Dashboard from Spectralicious Transition, pick a starting preset, choose among 23
animation styles, randomise points or offsets, adjust the mix and save a named preset. The effect derives
a six-point colour map from the two pictures. Maxon documents account-based product management (S38, S39).

**Needs.** A preset must reproduce the realised random choices on seek. A panel sampling variants must
show the chosen inputs even if the Program monitor changes. Graphics and effects also need single-input
and generated placements independent of cut availability.

**Build sheet.** K §§2.2,2.13. Use `raster.transition`, `raster.effect`, `raster.generator` and
`asset.preset`. Graph reductions and fragment Shader use a stored seed. Render with no grant or document API.
A docked `ui.panel` can list presets. A `command` with `preview@1` stages one choice through D §5,
`document.read` and `document.edit`. U §3 Preview avoids reading unrelated monitor frames. Save settings
and animation, with a marked cut or effect bypass under S §4. User presets follow S §9.

**Verdict.** Buildable with a named loss. Preset selection and stylisation work independently. Exact A/B delivery
shares G-FLM-04. A host preview can replace a separate floating vendor dashboard.

### P05 · Magic Bullet Looks · FC056

**Anatomy.** Apply Looks, press Edit, browse looks, assemble a tool chain between input and output
blocks, inspect the preview and adjust the controls before returning to Premiere (S40, S41, S39).
Ordering and the chosen transforms are authored state. The grade reads the input image and writes treated
pixels. A display conversion baked into the chain by mistake would affect every downstream export.

**Needs.** A private list of grading tools can expose a fixed inspector and editable internal controls.
Wheel edits should change one preview. Cancel must restore both the chain and the prior output.
Keep an input transform separate from the display proof, including on an HDR adjustment.

**Build sheet.** K §§2.2,2.7,2.8. Use `raster.effect` for a chain including spatial stages,
`color.transform` for a pointwise subset and `ui.page` workspace with Preview, curves and wheels.
Graph plus Shader implement the ordered stages under C §§2–5. The processor needs no grant.
A sibling `command` with `preview@1` reads and replaces same-package placement data in D §5 with
`document.read` and `document.edit`. Use `media.read` for separate scopes reading viewer pixels via
`taps@1`. Save ordered values and profile identities. S §4 previews input or identity if absent.

**Verdict.** Buildable for an offline designer with its own tools and fixed public controls. No dynamic
third-party node publication is assumed.

### P06 · Neat Video · FC037

**Anatomy.** Add the filter, open its own window on a representative frame, build a noise profile,
adjust spatial and temporal controls, apply and render the work area. The Premiere quick start changes
radius from two to one. Versioned documentation illustrates CPU and GPU use and a demo mode (S42, S43, S44).
The guide requires full-resolution frames for profiling. The profile describes the input signal.
A clean sample in a proxy may bear little relation to noise in a camera original.

**Needs.** A radius of two requests up to five distinct frames, independently of tile size. Separate spatial padding
from temporal support. At a boundary, shorten the window only under an explicit algorithm policy.
A profile is authored data. Motion estimates for particular neighbours are replaceable cache entries.

**Build sheet.** K §§2.2,2.10,3.2. A `job` samples a picked patch via D §10 and writes a profile under
D §5, P §2 with `document.read`, `media.read` and `document.edit`. A workspace `ui.page` shows
FrameViewer and Preview. A grant-free clip `raster.effect` uses `temporal@1`, Graph FFT and flow,
Kernel or Shader filtering, optionally `gpu-compute@1`. Store the profile with its placement under D32.
Reopen with the stored profile, bypass on missing effect, refuse unexplained input mismatch.

**Verdict.** Buildable with a named loss. A manual profile works on a fixed source. Automatic proof of
profile applicability after upstream changes, split or proxy swaps needs G-FLM-01.

### P07 · RE:Vision Effects Twixtor Pro · FC054

**Anatomy.** Apply the retimer, edit a speed ramp in the embedded Premiere editor and inspect motion
through a speed change. The vendor documents GPU memory work and a neural motion estimator. Release 8.3.0
describes a Premiere razor fix so editing one piece no longer edits its sibling. The audio addition in
that note concerns After Effects (S45, S46). Keep that host distinction.

**Needs.** Distinguish sequence duration from source sampling. A reverse ramp and a freeze have different
inverse maps. Interpolate between actual presentation timestamps. Independent keys may share immutable
flow results up to the first changed dependency. Audio must follow the editorial map once.

**Build sheet.** K §2.2 `raster.effect` with `temporal@1`. C §16 supplies a bidirectional Graph flow
and Kernel warp example. No grant for the declared source window. Use a `ui.panel` curve editor and
`command` with `preview@1`, D §§5,7.2, F §3 and `document.read`, `document.edit` for timing changes.
Keep the approved interval map authoritative. Save keys in host time and use S §11 for fresh right-hand IDs.
Missing interpolation gets a labelled bypass. Preserve the approved edit and stop an affected final.

**Verdict.** Buildable with a named loss. Conventional flow and editable speed changes fit. Neural
estimation parity has no qualified model (G-FLM-06). Omit a second speed curve inside the processor.

### P08 · FilmConvert Nitrate · FC059

**Anatomy.** Select the camera maker, model and recorded profile, choose stock, tune curves and the grain
response and export a LUT. The vendor describes log processing, camera packs and a one-time purchase (S47, S48).
The input includes an explicit human choice of profile. Reading camera metadata automatically is unnecessary.

**Needs.** Preserve negative and over-white values. A colour cube maps equal input triplets to equal outputs.
Grain varies across position and time. Comparing a LUT with a noisy frame will misdiagnose the port.
A new camera pack must not silently recolour an old timeline.

**Build sheet.** K §§2.2,2.13, F §2 grade and clip or adjustment. Put the point operation in
`color.transform` with `asset.lut` and `asset.preset`. Put grain in a separate `raster.effect`.
Graph evaluates curves and tables. Shader evaluates seeded texture in original coordinates. Use U §2
curve controls. No document API or permission for processing. Bake the declared `lut_safe` portion
through the host. Save profile bytes, stock selection, seed and curves. S §4 retains embedded tables
and labels an unavailable live grade or grain pass.

**Verdict.** Buildable for explicit input tags and a separately identified colour-only LUT export.
The camera data would need to come from the author.

### P09 · Dehancer Pro for Resolve · FC061

**Anatomy.** Work in an OpenFX grade, choose the input pipeline and negative, tune print, grain,
halation, bloom, gate weave and damage, inspect clipping and generate a LUT. The vendor lists over 60
film profiles, over 130 camera log profiles, DWG, ACES and Cineon, with GPU requirements by platform (S12).
Resolve makes the location of the colour transform particularly important.

**Needs.** Convert into the expected encoding once. Halation spreads light into neighbours. A gate shift
changes coordinates. Grain depends on resolution and frame. The pointwise print transform alone can
participate in a colour cube. A false-colour inspection view must never leak to delivery.

**Build sheet.** K §2.2 grade `color.transform` and clip or adjustment `raster.effect`, Graph colour
conversion, blur and warp with Shader noise. Use generated groups and an optional `ui.panel` with
`taps@1` and `media.read` for monitor diagnostics (U §4). No document API or permission for the render.
Use declared spaces or an authored conversion from the tagged working space. S §§2,4 save profiles,
damage choices and seed, retaining original pixels for missing preview. K §2.2 limits LUT baking.

**Verdict.** Buildable for the managed emulation and split delivery above. Require a known transform
identity. A generic “log” choice cannot reconstruct an unknown upstream camera transform.

### P10 · Mocha Pro · FC073–075

**Anatomy.** Open the clip in the plugin editor, outline planes, track through the shot, inspect and
correct splines, choose stabilisation, insert or removal, then save the project inside the effect.
A chosen frame can become an external clean plate at source-dependent depth. A larger plate needs a
different import route. The trial instructions describe internet activation for node-locked trials (S49, S32).

**Needs.** Scrub both directions against a frozen source. Store authored corrections separately from
reproducible estimates. Retain plate geometry and colour. A removal may draw on unobscured regions far
outside the local render window. A seek must not trigger whole-shot optimisation inside a tile callback.

**Build sheet.** K §§2.2,2.8–2.10, U §§3,5,6. Use `ui.page` workspace, FrameViewer, `tool.pointer`,
a tracking `job` and `raster.effect` with `layers@1`, `temporal@1` and `outputs@1` for a matte.
Use Kernel fitting, Graph resampling and Shader compositing. D §§5,7,10 let the job read scoped frames
and write placement data or native motion keys with `document.read`, `media.read`, `document.edit`.
An external plate needs `files`, a referenced input needs `media.read`. Store corrections and typed
plate links. A missing processor bypasses. Baked keys survive. Keep a failed plate visibly offline.

**Verdict.** Blocked for reliable editable whole-shot removal over recuts (G-FLM-01). Bounded planar
key export fits. A 16 MiB placement blob cannot act as a random-access plate store. K §3.2 caps temporal samples at 64.
C §3 starts with 32 within ±10 local seconds. The smaller negotiated budget wins.

### P11 · Digital Anarchy Beauty Box Video · FC038

**Anatomy.** Apply the filter, let it select skin tones, refine the mask, adjust smoothing, shine
reduction and sharpening, then preview the result. The version 6 manual shows an analyse-frame control
and GPU controls. The product spans Premiere, Final Cut and OpenFX hosts (S50, S51).

**Needs.** Sample image colours and preserve edges, pores and non-skin detail. Expose a mask preview
without replacing the delivery image. Test against a background object with similar hue and against
semi-transparent edges. Pixel-derived coverage does not require a personal face record.

**Build sheet.** K §§2.1,2.2. Use a clip `raster.effect`, D8 histogram or thumbnail probe, Graph
edge-aware smoothing and Shader weighting. U §2 handles mask range and output mix. A `ui.page` preview
can render an alternate mask setting privately through a `command` with `preview@1`.
The live processor needs no document API or grant. A persistent sample action uses D §§5,10 with
`document.read`, `media.read` and `document.edit`. Store colour ranges as parameters. S §4 shows input
on removal. A separate host opacity mask applies once after processing.

**Verdict.** Buildable for automatic skin-colour selection and editable smoothing. No identity service,
biometric labels or particular model architecture is required by this workflow.

### P12 · proDAD Mercalli for Adobe · FC047

**Anatomy.** Place stabilisation first, match sequence size, field order and rate, select a camera
motion profile, analyse and compare shake against cropping. The vendor warns about reduced Premiere
analysis frames and advises against speed changes and transitions during analysis. It distinguishes
advanced standalone CMOS correction (S20, S19). This is the warp-stabiliser alternative in the sample.

**Needs.** Estimate camera motion over a range before picking a smooth path and safe crop.
Rolling-shutter compensation can vary by scan line. A trim can preserve measured motion while changing
the optimal path and crop. A proxy may change both texture evidence and field order.

**Build sheet.** K §§2.2,2.10. Use an inspector action, `ui.inspector`, `job`, and first-position
`raster.effect`. The job uses D §§5,7.2,10, `document.read`, `media.read`, `document.edit` for a
frozen shot and placement write. Graph flow, Kernel path fitting and Shader row-dependent warp keep
the output grid fixed. Save author choices and bounded trajectory data. Keep derived crop results
keyed to the solved interval. Missing preview bypasses. Invalid solves must require a new analysis.

**Verdict.** Buildable with a named loss. A fixed progressive range can be solved explicitly.
Retaining valid measurements while invalidating a changed solution needs G-FLM-01.

### P13 · Syncaila and the PluralEyes workflow · FC100

**Anatomy.** Arrange camera and recorder material, exchange sequences with the standalone synchroniser,
match by sound without requiring shared timecode, inspect the result and import the synchronised sequence.
Syncaila documents Final Cut XML 7 and X plus AAF, a 20-day trial, duplicate Premiere imports and limits
on compound clips. Its release notes mention camera audio, multistream fixes and drop-frame relinking
(S23, S52, S22). This is an exchange workflow, independent of an insert effect.

**Needs.** Compare many mic windows, distinguish a constant offset from clock drift and flag silence,
repeated music or insufficient overlap. Keep source identity across exchange. A sync operation cannot
round each clip independently and accumulate drift.

**Build sheet.** K §§2.6,2.10, F §3. A docked `ui.panel` starts a `job` with `clip@1` for audio.
Graph FFT and rate conversion plus Kernel scoring feed a proposed offset list. D §§5,7.2,7.7,8,10
and `clip.synchronize` require `document.read`, `media.read`, `document.edit`. Show residuals and
apply once. An optional `io.importer` or `io.exporter` takes a host-picked exchange file. Save native
sync edits, source references and residual choices. Missing panel leaves those edits intact.

**Verdict.** Buildable with a named loss. Local offset sync fits. Long sessions need G-FLM-03.
Cross-format round-trip fidelity and correction of nonuniform recorder drift need separate qualification.

### P14 · Captioneer · FC015

**Anatomy.** Transcribe a sequence, correct Premiere captions on C1, generate editable motion-graphics
templates and change fonts and colours in Properties. Captioneer documents both the transcription route
and its use of the first subtitle track (S53, S54). That track choice can silently pick the wrong language
in a multilingual sequence.

**Needs.** Distinguish a timed subtitle cue from a graphic generated from it. Associate every generated
piece with the correct word occurrence, language and template revision. Regeneration must not overwrite
a manually corrected graphic without review.

**Build sheet.** K §§2.4,2.8,2.13. A `ui.panel` chooses a track and `command` instantiates
`asset.template` with `motion.modifier` on glyphs. Kernel computes deltas. Graph shapes text.
D §§5,7.2,7.5 and F §3 give `document.read`, `document.edit` access to timed text and graphics.
No media grant for existing words. Save copied titles and source cue links separately. S §4 preserves
native text and defaults missing animation to saved samples or unchanged glyphs.

**Verdict.** Buildable with a named loss. One-shot native titles work. Retiming and refreshing a large
set of editable template instances needs G-FLM-07 and G-FLM-03. Speech recognition is tested in P30.

### P15 · AutoCut · FC027

**Anatomy.** Choose silence duration, noise threshold and padding. Inspect the speech indication and
choose an audio transition such as constant power. For podcasts associate speakers with microphone tracks,
set priority and adjust camera switching. The vendor warns that uneven levels and bleed impair decisions
(S55, S56, S57). The panel also offers disabling unused angles and choosing whether to cut sound.

**Needs.** Preserve pre-roll on breaths. Merge overlapping removals before snapping. Preview the exact
affected video, linked sound, captions, markers and transitions. Speaker switching can leave programme
audio continuous even where silence removal ripples both streams.

**Build sheet.** A docked `ui.panel`, `ui.lane` and `job` under K §§2.8,2.10 show candidate cuts.
Kernel analyses gated PCM. Use D §§5–7,10 and F §3 reviewed ripple plus `multicam.switchAngle`.
The analysis needs `document.read` and `media.read`. Use `document.propose` for a reviewed fix or
`document.edit` for an explicit editing invocation. Store accepted native clips and choices, discard
stale analysis. Cancellation keeps the prior sequence. A missing panel cannot undo accepted edits.

**Verdict.** Buildable with a named loss. Small cuts fit. Long programmes can exceed the atomic draft
and job limits (G-FLM-03). No guarantee of every vendor AI feature or online service.

### P16 · Excalibur · FC001

**Anatomy.** Open the keyboard search, filter commands, apply a preset or transition, compose user
commands and assign shortcuts. A conflict with an existing Premiere binding can prevent assignment.
The vendor forum explains that some ordinary commands are reached by triggering their shortcuts (S58, S59, S60).
User bindings and macro steps live beyond the immediate invocation. The edit belongs to the project.

**Needs.** Capture clicked target, selection, focused sequence and playhead together. A stale menu item
must fail before any edit. Search should distinguish disabled actions from unavailable ones. A keyboard
chord must never substitute for a permission decision.

**Build sheet.** K §§2.7,2.13, U §§3,6,11. Use `command` in the palette, `asset.keymap`,
`asset.macro`, `asset.preset` and an optional docked `ui.panel`. Session-only dispatch, no compute path.
D §§5,8,9, F §3 permit generated Normal actions under `document.read`, `document.edit` within selection.
Use captured args, validated targets and one undo for a single composed edit. Save private favourites and
typed step IDs. Retain native edits on removal. Show unresolved steps before replay.

**Verdict.** Buildable with a named loss. A curated command library works. Discovering and replaying the
full safe catalogue dynamically needs G-FLM-15. Synthetic keystrokes stay excluded.

### P17 · Frame.io V4 · FC028

**Anatomy.** Enter the review panel, select workspace and project, import an asset, upload a cut,
share it, add versions and reply to comments. Live markers follow incoming comments. A click seeks
the corresponding sequence position (S17, S18). This depends on a remote account, media transfer and
server-owned version history. A local marker has no intrinsic server identity.

**Needs.** Pin the exact rendered range, sequence origin and version. Map a comment to the reviewed
version even if the editor has since rippled the sequence. Distinguish drafts, confirmed sends, unknown
outcomes and conflicts. Do not silently retry a timed-out upload.

**Build sheet.** K §§2.6–2.8,2.10. A docked `ui.panel`, `ui.decorations`, `command` and `job`
would show threads, jump and place markers via D §§5,8–10, F §3. Use `document.read`, `document.edit`
for marker writes, `media.read` for previews, `network` for any broker exchange and `background` for
unattended events if ever offered. Graph renders through host output. Keep non-secret version links in
S §10 node data. Tokens stay in the broker. Offline markers survive, live threads become unavailable.

**Verdict.** Blocked (G-FLM-08). P §9 refuses networking now. Even the later reviewed single request
cannot stand in for live subscriptions or a movie upload. A manually imported note file is a different job.

### P18 · Autokroma BRAW Studio · FC080

**Anatomy.** Import a Blackmagic RAW file, inspect metadata, change source settings in the panel, apply
changes in a batch, make proxies and queue delivery. The vendor uses Blackmagic's decoder and describes
camera-metadata defaults, external sidecars and a separate desktop player with white-balance picker.
A queued Premiere project and a directly imported Media Encoder source have different context (S61, S62).

**Needs.** Attach settings to the media master. Refresh every occurrence and proxy deliberately. Identify
the decoder, interpretation, camera metadata, settings override and sidecar version. A partial sidecar
or a moved source must never silently change the interpretation. Preserve audio and timecode on seek.

**Build sheet.** K §2.6 `io.importer`, `io.codec`, `io.preview` and K §2.8 docked `ui.panel`.
Use a Kernel decoder if available. Vendor CPU code requires Native, `native` and the restrictions in
[native §§1,6,7](../native.md). D §§5,10 give source reads and managed relink through `document.read`,
`document.edit`. Use `media.read` for sampling and `files` for separately chosen sidecars. Host-supplied
stream buffers alone need no permission. Save source pin, overrides and dependency identities. S §4
requires a valid rendition or offline source if the decoder vanishes.

**Verdict.** Blocked. G-FLM-02 and G-FLM-05 affect long media. G-FLM-10 covers editable source
development and a qualified decoder. A colour effect downstream cannot recover discarded raw samples.

### P19 · Autokroma AfterCodecs · FC082

**Anatomy.** Select an exporter, choose container and encoding, adjust output size and cadence, choose
audio tracks, optionally split renders by markers, then submit from Premiere or Media Encoder.
The vendor lists MP4 and MOV, H.264, H.265, ProRes and HAP options, separate audio tracks and a
single-user licence for up to two computers used separately (S63, S64, S65). Codec and container are separate choices.

**Needs.** Freeze marker ranges, picture timestamps, channel labels, priming and colour interpretation.
Handle a slow sink while an encoder retains reordered frames. Finalising a movie may require delayed
headers or a container-specific trailer. Never report success before all packets are drained.

**Build sheet.** K §2.6 `io.exporter` with `batch@1`, `io.codec`, `asset.preset` and `ui.page`
in Export. Use Graph for host conversion and scaling, Kernel for a bounded encoder or separately
qualified Native with `native`. No document API for rendered slot inputs. D §§3,7.2 and `document.read`
for markers beyond that projection. The host owns the staged destination. Additional files outside
that action need `files`. Save preset and frozen queue settings. S §4 blocks a missing selected encoder.

**Verdict.** Blocked for long, synchronised multi-track movie delivery (G-FLM-02, G-FLM-05, G-FLM-09).
A simple single-stream writer can use the present sink. A byte sink alone cannot prove the mux schedule.

### P20 · Color Finale LUT Manager · added comparison

**Anatomy.** Add Mac folders, traverse subfolders, organise smart collections and preview candidate
looks against personal stills. The standalone manager also discovers application libraries and previews
in application colour spaces including Final Cut, Premiere and Resolve (S66, S13). The editor wants both
a searchable inventory and a trustworthy prediction of the chosen look.

**Needs.** Separate a folder index from the bytes used in an edit. Two files with the same display name
may have different domains. A library refresh must not mutate the project behind the user's back.
A thumbnail should share the final conversion and mark an unsupported space.

**Build sheet.** Use a docked `ui.panel` grid, a `job` for a picked folder and `asset.lut` for packaged
tables (K §§2.8,2.10,2.13). Graph LUT and colour conversion supply thumbnails. Use `files` for chosen
roots and stills. A viewer tap uses `taps@1` with `media.read`. Common reads and D §§5,10 apply a
selected table through `document.read`, `document.edit`. Save private collections and embed the table
on use (S §4). The edit survives removal or a disconnected library.

**Verdict.** Buildable with a named loss. Chosen bounded folders work. Broad automatic application
library discovery and large recursive refresh need G-FLM-12. Do not grant filesystem-wide scanning.

### P21 · Boris FX CrumplePop AudioDenoise · FC088

**Anatomy.** Scan plugins from Premiere's audio manager, put the insert on noisy dialogue, monitor
strength and adjust low, middle and high ranges. Boris describes AI noise suppression (S67, S68).
Its current page also describes Photon as a separate standalone route (S69). Claims about that route
cannot establish the insert's latency, inference location or model dimensions.

**Needs.** Treat each clip or mixer insert as a stateful stream. Smooth automated changes. Prime a
windowed algorithm before the requested region and compensate delay on a parallel dry path. Preserve
discrete channels, seek reset and tail behaviour even on a short last block.

**Build sheet.** K §2.5 `audio.effect` with optional `telemetry@1` feeds a `ui.inspector` meter.
F §§2,4 allow clip, track, submix and Mix. Kernel uses linked DSP and preallocated state (C §8, D9).
No document API or grants on the live input. A separate offline `job` with `inference@1`,
`asset.model`, D §§5,10, `media.read`, `document.read` and `document.edit` could commit a derivative.
Save parameters, never callback memory. S §4 uses aligned frozen audio or silence for the affected bus.

**Verdict.** Buildable with a named loss. A conventional live suppressor fits. A portable neural
insert using the host model service cannot run on that callback (G-FLM-06).

### P22 · Mister Horse Animation Composer and Text Presets · FC013

**Anatomy.** Browse a panel organised by category, filter folders, preview a title or animation,
apply it to the edit and restyle the result. The user library accepts MOGRTs, sound effects, images
and some video. The vendor advertises over 500 animated text presets, and documents a font problem
which can leave Essential Typography blank (S06, S70, S71). A missing font can change the visual result.

**Needs.** Distinguish a packaged template, an animated text preset and a sound drop. Preview with
the same fonts and aspect ratio as the destination. Stretch the middle of an animated lower third
without speeding up its entrance. Decouple a local instance override from the library item.

**Build sheet.** K §§2.4,2.6,2.13 `asset.source` in the template library, `asset.template`,
`asset.preset`, `motion.modifier` on glyphs. Use U §3 search and thumbnail grid, C §9 Graph shaping
and Kernel glyph motion. No grants or document API for a bundled shelf. Use `files` for a chosen
library. A `command` applying to selected text uses D §§5,7.5 with `document.read`, `document.edit`.
Save copied fragments and overrides. Missing library leaves copied data. S §4 covers missing modifiers.

**Verdict.** Buildable with a named loss. Reauthored native packs fit. Timing and override remapping
need G-FLM-07. An `asset.template` is not a foreign MOGRT interpreter.

### P23 · Watchtower · FC002

**Anatomy.** Drop folders into the panel, enable automatic bin sync, filter unsupported files or
ignored folder patterns, add import dates and labels and inspect notifications. The vendor describes
an immediately imported default folder name if the user has yet to rename it (S72, S73). This paid
extension exposes a real race between observing an item and knowing what it represents.

**Needs.** Bind a chosen root and bin to an open project. Reconcile creates, duplicate events, partial
writes, disappearance, renames and missed events. Keep the last approved identity when a source goes
offline. Never treat the appearance of a file as consent to run anything.

**Build sheet.** K §§2.8,2.10,2.11 docked `ui.panel`, `hook.timer`, `job` and `ui.decorations`.
Session logic compares snapshots. No raster compute. P §§2,6 require `files` list and read,
`background` for a timer, `document.read`, `document.edit` for scoped bin edits, D §§4,5,10.
A timer gains no new gesture. Save bin policy in S §10 and local picks separately. Removal stops
discovery and retains imported project items.

**Verdict.** Buildable with a named loss. Small user-approved rescans fit. Reliable ongoing ingest
of large shoots needs G-FLM-12 and G-FLM-02. Project change watches alone cannot observe a folder.

### P24 · Autokroma PlumePack · FC022

**Anatomy.** Select the whole project or one sequence, analyse used media including nests, select
copy or lossless trim and retained handles, organise by bin and package the result. Options include
copying attached proxies and choosing whether to skip trimming unknown metadata streams. The vendor
lists a free mode below 60 GB and format-specific trimming (S74, S75, S27).

**Needs.** Build a transitive use list including inactive angles, masks, plates, handles and proxy
pairs. Preserve decode lead-in on long groups of pictures. Distinguish a clean copy from a trimmed
derivative with a changed time origin. Prove the copied project opens without the original mounted.

**Build sheet.** K §§2.6,2.10 `job` with `batch@1`, `doc.checker` and `ui.page` in Export.
D §§3,7.2,10 allow whole-project `document.read` and `media.read` for sample verification.
`document.propose` covers suggested fixes. `files` gates original bytes and destination. Kernel can
inspect bounded containers. The host must write the actual project. Save an output receipt and
reference map. The original stays untouched. An incomplete archive must remain visibly incomplete.

**Verdict.** Blocked (G-FLM-02, G-FLM-09). Neither editing the live project nor publishing independent
files proves a portable trimmed collection. A report of used ranges alone is useful for diagnosis.

### P25 · RE:Vision Effects FieldsKit · FC052

**Anatomy.** Establish field dominance, deinterlace into progressive pictures or reinterlace for
delivery. Release notes mention creating a frame per field, upper-field-first reconstruction,
GPU selection and licensing updates (S76, S77, S78). A reversed field order looks like motion stepping
backwards within each pair. A still test frame will miss the error.

**Needs.** Access individual fields before the editor blends or discards them. Preserve their actual
capture times and scan-line phase across crops. Two consecutive progressive samples may contribute
to one interlaced output. Selecting a new cadence belongs to a timeline or delivery operation.

**Build sheet.** K §2.2 clip `raster.effect` with `temporal@1`, Graph flow and Kernel reconstruction.
U §2 selects policy. No document API or grant on a bound sample. An explicit `command` can change
the time map under D §§5,7.2 with `document.read`, `document.edit`. A delivery `io.exporter` can
request a separate output cadence only where offered. Save order and method. Missing reconstruction
shows the input with a warning and blocks the affected final.

**Verdict.** Blocked (G-FLM-11). C §2 includes a field value. F §4 resolves interpretation before the
stack. Neither specifies how to request an uncombined field pair and deliver its temporal order.

### P26 · NewBlue Titler Pro · FC077

**Anatomy.** Open the designer over background playback, choose a library title, edit paragraphs and
variables, add style layers, lights and bevels, drag animations and manage multiple titles through
Quick Edit. NewBlue lists GPU vector text, a title cache and 3D controls across multiple editors (S79, S80).
A lower-third series combines shared design decisions with different speaker names.

**Needs.** Keep font identity, shaping, local lighting and animation tied to the graphic. Changing a
name must invalidate its layout, leaving unrelated instances warm. A programme frame under a title
is useful as an editing background. It must not be baked into transparent output.

**Build sheet.** F §§2,4 offer `element.object` on a graphic clip, `asset.template` in the library
and `motion.modifier`. Use a `ui.page` workspace with Preview. Graph shapes text and Kernel moves
glyphs. A `raster.generator` can emit an animated image. Depth Shader draws require `draw@1`.
Use D §§5,7.1,7.5 with `document.read`, `document.edit` for multi-title edits, `media.read` for
extra background frames. S §4 keeps the display list, bounds and text. A poster cannot cover every time.

**Verdict.** Buildable with a named loss. Native animated 2D graphics fit. Linked override timing and
GPU 3D scene rendering need G-FLM-07 and G-FLM-13. A local light is independent of a host scene.

### P27 · EZTitles for Premiere · FC079

**Anatomy.** Load a timed subtitle file, inspect its position over the picture, check for cues outside
the safe area and adjust the font or margins before burning in. Vendor help lists EZT, PAC, EBU STL,
RTF and SRT among its inputs (S21, S81, S82). This is historical workflow evidence.

**Needs.** Parse timecodes with an explicit origin and frame rate. Map text to shaped runs, including
right-to-left text. Validate the measured rendered bounds. A burn-in and an editable caption track
must not draw the same cue twice. Keep the file conversion report.

**Build sheet.** K §2.6 `io.importer` produces native cues from the picked input. A `doc.checker`
with `document.read` and `document.propose` can suggest margin changes. D §§5,6,7.2,7.5 and F §§3,4
place cues and burn them in the host output stage. Graph shaping and rasterisation use C §9. U §3
Preview and a findings list show offenders. Host import confirmation uses no separate edit grant.
Preserve native cue text, language, style and times. S §4 keeps them editable without the importer.

**Verdict.** Buildable for timed subtitle import, safe-area checking and native burn-in with a known
format such as SRT. Fidelity for other historical binary formats remains unverified.

### P28 · Autokroma Influx · FC081

**Anatomy.** Import an unusual container, select the intended decoder if the host also recognises it,
check available sound and cut directly. The vendor describes MKV conflicts after Premiere 25.2 and
files with multiple audio streams, each potentially multichannel. A short first audio stream can end
in silence and a longer one can be cut to picture. One licence can cover two machines used separately
(S83, S26). This is more than file-extension matching.

**Needs.** Distinguish stream identity, language, channel layout, start offset and duration. Keep
container time bases before projecting onto the sequence. Seek to a prior access point, reorder and
discard preroll. An old queued frame must never satisfy a new seek.

**Build sheet.** K §2.6 `io.importer`, `io.codec`, `io.preview`. Use import options and bin posters,
Kernel streaming decode or qualified Native with `native`. No document API or grants on host-supplied
bytes. An optional later selection change requires D §§5,10, `document.read` and `document.edit`.
Persist the source digest, selected stream identities and decoder pin. Keep unsupported streams visible.
S §4 makes the original unavailable when no matching rendition exists.

**Verdict.** Blocked for general multistream camera and screen recordings (G-FLM-02, G-FLM-05).
A small single-stream clip can test reorder today at the design level.

### P29 · AutoPod Multi-Camera Editor · FC023

**Anatomy.** Configure camera coverage and microphone tracks, choose standard cuts, multicam or
enable/disable, adjust the frequency of wide shots and save a preset. The vendor advertises up to
ten cameras and ten microphones. The separate social and jump-cut tools use marked ranges and a
decibel threshold respectively (S84). Speaker editing assumes a usable source alignment.

**Needs.** Score simultaneous microphones, choose a supported view for interruptions and retain
intentional wide shots. A camera may be offline or mapped to a different nested occurrence.
Keep the recorder mix continuous under picture-only switches. A disabled angle differs from a deletion.

**Build sheet.** K §§2.8,2.10 docked `ui.panel`, `ui.lane`, `job` with `clip@1` and Kernel
analysis over scoped channels. F §3 and D §§5,7.2,7.7,8,10 support reads, `multicam.switchAngle`
and a checked draft with `document.read`, `media.read`, `document.edit`. Save a private camera
recipe independent of project handles. Store accepted changes as native angle edits and keep source
links intact. Losing the panel removes recommendations only.

**Verdict.** Buildable with a named loss. Short multicam edits fit. A long show needs G-FLM-03.
Batch receipts for separate exports cannot make hundreds of sequence edits undo together.

### P30 · Transcriber for Final Cut delivery · added comparison

**Anatomy.** Drop in a video, select language and model, transcribe and export text, timecoded RTF,
SRT or a styled Final Cut timeline. The macOS application supports folder batches and several Whisper
sizes. It separately offers metadata and image generation (S09). Apple documents distinct checks
for CEA-608, iTT and SRT, including iTT overlaps (S10). Styled graphics and legal captions can differ.

**Needs.** Decode scoped audio into timed windows. Preserve resampling delay and original offsets.
Deduplicate overlaps between recognition windows. Separate word timings, punctuation and display cue
boundaries. Do not issue a whole-document or remote grant just to recognise an interview.

**Build sheet.** K §§2.6,2.10,2.13 `job` with `inference@1`, `batch@1` and `asset.model`,
`ui.panel` for review and `io.exporter` for sidecars. Graph rate conversion, local inference and
Kernel decoding of hypotheses would feed D §§5,7.2,7.5,10. Use `document.read`, `media.read`,
`document.edit` for selected audio and accepted cues. External folder batches need `files`.
S §4 keeps accepted captions and published files, with no new recognition on removal.

**Verdict.** Blocked for the advertised speech model workflow (G-FLM-06, G-FLM-03). The host
tensor profile does not establish a supported speech decoder. Existing transcript editing still fits.

## 4 The rest of the inventory

Every row appears once in the partition below. Ranges are inclusive. Suite membership here means the
row was tested as part of the indicated teardown. A working module can have a better verdict than its suite.
Loss and Blocked refer to the row workflow. Numbers in the gap column abbreviate G-FLM-xx.

| Class | Row IDs | Kinds and extensions | Verdict | Gaps |
|---|---|---|---|---|
| Search, macros and direct application | FC001, FC007, FC011 | `command`, `asset.macro`, `asset.keymap` | Loss, explicit imports | 15 |
| Watched bins | FC002 | `hook.timer`, `job`, `ui.panel` | Loss, bounded scans | 02,12 |
| Expand nest or multicam | FC003 | `command`, `preview@1` | Loss, no checked full flatten mapping | 16 |
| Insert, pivot and transform helpers | FC004, FC006, FC012 | `command`, `asset.preset`, `preview@1` | Buildable for admitted assets and editable transforms | — |
| Edit time log | FC005 | `hook.event`, `hook.timer`, `ui.panel` | Loss, observed project activity only | 15 |
| Clipboard image and shell folder access | FC008–009 | `command`, `io.importer` | Blocked for image clipboard or shell launch | 17 |
| Repeated destination | FC010 | `asset.preset`, `io.exporter`, `batch@1` | Loss, repick outside a reviewed batch | 17 |
| Motion packs | FC013 | `asset.source`, `asset.template`, `motion.modifier` | Loss, native assets only | 07 |
| Beat and marker conversion | FC014, FC099 | `job`, `command`, `ui.lane` | Buildable for uniquely mapped times | — |
| Timed graphics | FC015 | `command`, `asset.template`, `motion.modifier` | Loss, one-shot titles | 03,07 |
| Zoom and key tools | FC016, FC018–021 | `tool.pointer`, `command`, `preview@1` | Buildable as native keys | — |
| Tracked attachment | FC017 | `job`, `ui.overlay`, `command` | Loss, bake keys | 01 |
| Archive | FC022 | `job`, `batch@1`, `doc.checker` | Blocked | 02,09 |
| Dialogue and multicam cuts | FC023, FC025–027, FC035 | `job`, `ui.panel`, `ui.lane`, `clip@1` for PCM jobs | Loss, bounded edits | 03 |
| Social variants | FC024 | `command`, `job`, `batch@1` | Loss, single approved target and delivered range | 09,16 |
| Review or stock | FC028–030 | `ui.panel`, `asset.source`, `job` | Blocked online | 08 |
| Reports and transcript delivery | FC031, FC033 | `io.exporter`, `ui.page` | Buildable for projected data | — |
| Transcript assembly or shot detection | FC032, FC034 | `job`, `command` | Loss, bounded edits | 03 |
| Tracking and reframe | FC036, FC047 | `job`, `raster.effect` | Loss, fixed range | 01 |
| Noise analysis | FC037 | `job`, `raster.effect`, `temporal@1` | Loss, static profile | 01 |
| Skin, spatial effects and selective looks | FC038, FC040–041, FC043–044, FC048, FC055, FC057–058 | `raster.effect`, `color.transform`, `interact@1` where offered | Buildable with declared reach | — |
| Temporal repair and estimated motion | FC039, FC049–050, FC053 | `raster.effect`, `temporal@1`, `geometry@1` for masks | Buildable within admitted windows | — |
| Depth defocus and reference match | FC042, FC051 | `raster.effect`, `layers@1`, `aux-channels@1` | Loss, explicit depth clip or reference only | 13 |
| Mixed filter suite | FC045, FC076 | `raster.effect`, `raster.generator`, `raster.transition` | Loss, independent filters | 04 |
| Still montage | FC046 | `command`, `asset.template` | Buildable with native stills | — |
| Field reconstruction | FC052 | `raster.effect`, `temporal@1` | Blocked | 11 |
| Retime | FC054 | `raster.effect`, `temporal@1` | Loss, conventional flow | 06 |
| Private tool chain and camera grades | FC056, FC059–061 | `color.transform`, `raster.effect`, `asset.lut` | Buildable for tagged inputs | — |
| Flare and picture dissolve | FC062, FC069, FC098 | `raster.transition` | Blocked for exact endpoints | 04 |
| Builders and suite | FC063, FC070 | `raster.effect`, `raster.transition`, `nest@1` | Loss, individual effects | 01,04,13,14 |
| Individual glow, interference, damage and channel warp | FC064, FC066–068 | `raster.effect` | Buildable | — |
| Tracked flare | FC065 | `raster.effect`, `job`, `interact@1` | Loss, bake position keys | 01 |
| Animated 3D titles and particles | FC071–072, FC077 | `raster.generator`, `feedback@1`, `element.object` | Loss, sprites or 2D | 07,13 |
| Planar tracking, removal, stabilisation | FC073–075 | `job`, `raster.effect`, `temporal@1`, `outputs@1` | Blocked for full editable range | 01 |
| Glyph effects | FC078 | `motion.modifier` | Buildable for host-shaped units | — |
| Subtitle burn | FC079 | `io.importer`, `doc.checker` | Buildable for SRT | — |
| RAW | FC080 | `io.importer`, `io.codec`, `ui.panel` | Blocked | 02,05,10 |
| Multistream import and delivery | FC081–083, FC085 | `io.codec`, `io.exporter`, `io.importer` | Blocked for general mux and streams | 02,05,09 |
| Floating interchange | FC084 | `io.codec`, `io.exporter`, `aux-channels@1` on consuming effects | Loss, main image only | 13 |
| Conventional restoration and levelling | FC086–087, FC089 | `audio.effect`, `telemetry@1` | Buildable with fixed declared delay | — |
| Learned restoration and separation | FC088, FC090–095 | `audio.effect`, `job`, `inference@1` on job only | Loss, conventional or offline substitutes | 06 |
| Handle and batch operations | FC096–097 | `command`, `preview@1`, `raster.transition` | Loss, exact schedule disputed | 04 |
| PluralEyes-class alignment | FC100 | `job`, `clip@1`, `command` | Loss, bounded sync | 03 |

## 5 Capability matrix

Product numbers refer to §3. A gap means that an essential part of the operation lacks a compatible
contract, even if a chapter mentions the result. Grants apply to the entry performing each operation.

| Need | Products | Contract or gap |
|---|---|---|
| Inspect an inert package and negotiate each editor independently | 01–30 | Spine §§3,4, D1, E §§3–4, K §1.5 |
| Configure fixed controls and animate where offered | 01–12,21,25,26 | U §2, D43, F §5. Registry omission below. |
| Mask a clip before Motion and layer opacity | 01,02,05,06,08–12 | F §4 Picture stages, K §2.2 |
| Grade a sequence-space backdrop once across clips | 05,08,09 | F §4 Picture stages and Temporal execution |
| Process one isolated picture track continuously | Possible variant of 05,09 | F §2 offers no video track insert. See placement test below. |
| Process audio before clip volume or at a track, submix or master | 21 | F §§2,4 Cache and audio paths |
| Supply ordered, transformed outgoing and incoming pictures | 01–04 | K §2.2, F §4 Transition admission |
| Admit both handles, intentional empty side and pending decode separately | 01–04 | D §7.2, F §4, C §2, D14 |
| Normalize transition progress and reverse direction | 01–04 | G-FLM-04 |
| Run a shader from assets without executable session code | 03,04 | K §2.13, C §6 |
| Read neighbouring source times and interpolation brackets | 02,03,06,07,10,25 | K §3.2 `temporal@1`, C §§2–3,16 |
| Sample a second clip, plate or disabled matte without a cycle | 01,02,10 | K §3.2 `layers@1`, F §4, P §2 |
| Distinguish moving source, shown frame and advancing keys | 02,07,12 | F §4 Clocks, D §§2,7.2 |
| Hold, reverse, speed ramp and change actual duration | 07 | D §7.2, F §3, validated maps only |
| Preserve unequal PTS intervals and align sound | 07,13,18,28,29 | C §§2,9,16, D §2. Multistream binding needs G-FLM-05. |
| Expose paired fields with parity and time | 25 | G-FLM-11 |
| Schedule a whole-shot job and retain a small result | 01,02,06,10,12 | K §§1.6,2.10, [SDK §5.14](../sdk.md), S §2 |
| Validate analysed coverage on trim, split or new proxy | 01,02,06,10,12 | G-FLM-01 |
| Separate authored data, host checkpoints and evictable caches | 01,02,06,07,10,12 | K §1.6, S §§2,10–12, C §§7,10 |
| Select original, proxy or actual decoder grid explicitly | 06–12,18,24,28 | D §10, F §4 Pixel and spatial contract |
| Carry HDR reference white, transfer, primaries and alpha | 01–12,18,19,20,26 | C §2, F §4, K §2.1 |
| Restrict a LUT to representable point operations | 05,08,09,20 | K §§2.2,2.13, C §§4,9 |
| Sample deterministic grain or evolving simulation after seek | 01,04,08,09 | K §§2.1,3.2 `feedback@1`, C §§7,10 |
| Show a private live draft with one undo | 02,04,05,07,11,26 | K §§2.7–2.9, U §§2–6, D §5 |
| Display a clip with transport and scoped tools | 06,10,12 | U §§3.5,6, K §§2.8–2.9 |
| Draw a viewer point in the correct monitor space | 01,02,10,11 | U §§2.9,5, F §5 |
| Composite a coverage output without colour conversion | 01,02,10,11 | D11, K §2.1, C §2 |
| Read named decoded planes or use depth draws | 01,26 and FC084 | G-FLM-13 |
| Bind child plans and publish editable child parameters | 02 | K §3.2 `nest@1` handles composition. G-FLM-14 covers rebinding. |
| Run approved local models with fixed tensor bounds | 07,21,30 | C §9, K §§2.13,3.2. G-FLM-06 for unsupported workloads. |
| Analyse selected source PCM, sync and switch angles | 13,15,29 | D §§7.2,7.7,10, F §3, K §3.2 `clip@1` |
| Ripple linked video, sound and synced cues after review | 15,29 | D §§5–7, F §3 |
| Commit long analysis and large edits without partial history | 13–15,29,30 | G-FLM-03 |
| Report and compensate latency at parallel joins | 21 | K §2.5, C §8, F §4, D9 |
| Display meter updates without blocking playback | 21 | K §3.2 `telemetry@1`, U §3 |
| Restore a missing audio insert at the right sample | 21 | S §4, F §4 |
| Read source words with repeated sequence occurrences | 14,15,30 | F §3, D §§7.2,7.5 |
| Validate, import and burn cues exactly once | 14,27,30 | K §2.6, F §§3,4, C §9 |
| Browse assets and transfer a native fragment | 20,22,26 | K §§2.6,2.13, S §11, U §3 |
| Shape text, preserve clusters and animate units | 14,22,26,27 | C §§8,9, K §2.4, F §4 |
| Retime protected title regions and preserve overrides | 14,22,26 | G-FLM-07 |
| Run declared actions, keyboard chords and presets | 16 | D §§8,9, U §§3,6,11, K §2.13 |
| Search the safe runtime catalogue from a panel | 16 | G-FLM-15 |
| Bind versioned review comments and data to a sequence | 17 | F §3 markers, S §10. External version reconciliation needs G-FLM-08. |
| Account-bound media exchange and live comment delivery | 17 | G-FLM-08 |
| Pick, filter and read a bounded folder | 20,23,24,30 | P §§2,6. Incremental discovery needs G-FLM-12. |
| Stream long immutable originals or large movies | 18,19,23,24,28 | G-FLM-02 |
| Sniff, open, seek, decode forward, reorder and flush | 18,28 | D21, K §2.6, C §9. Resolve provider mismatch below. |
| Elect a decoder and select concurrent streams | 18,19,28 | G-FLM-05 |
| Manage RAW metadata, sidecars and dependent proxies | 18 | G-FLM-10 |
| Freeze output settings, cancel and retry | 19,24 | K §§2.6,2.10, F §4 Monitor, preview and delivery coverage |
| Publish a coherent group or a portable project | 19,24 | G-FLM-09 |
| Preserve exact pins and fail incomplete final output | All live entries | D24, F §6, S §§2,4–8 |
| Share a portable algorithm across hosts without device access | 02,09,11 | Spine §§3–5, C §§5,12, native §6 |

### Timeline counterexamples for the adapter

The following are proposed fixtures and calculated expectations. They are not test results.

**Placement.** Put opaque blue on V1 and translucent red on V2 with a gap midway. Let an effect
replace green by the input's red. A V2 clip instance reads red alone before placement. An adjustment
above V2 sees the composite, including blue through the gap. An isolated track insert would see
transparent input in that gap and could retain temporal history across cuts on V2 alone. Applying
one instance per clip resets state. Using an adjustment also reads V1. Do not advertise the track
variant until there is a real isolated-track stage. A nest changes the authoring structure.
For audio compare two clip compressors with a track compressor across a cut. Only the latter should
retain its envelope into the next clip. Premiere's distinctions motivate the test (S28, S29).

**Edges.** Reuse F §4's 24 fps cut at 24 over [22,26). Outgoing samples are 26,27,28,29.
Incoming samples are 6,7,8,9. Both endpoint stacks run after placement and opacity.
With B restricted to start at 7, frame 22 fails admission. A pending sample at 23 defers evaluation.
An explicitly empty B can be a fade. An unavailable B cannot. A radius-one temporal read additionally
needs A at 25 and 30 and B at 5 and 10 unless its declared edge policy shortens the window.
Swap and complement once on reverse transition. Reverse source playback separately.

| Sequence frame | 22 | 23 | 24 | 25 | 26 |
|---|---:|---:|---:|---:|---|
| F §4 half-open rule | 0 | 1/4 | 1/2 | 3/4 | B only |
| K §2.2 first and last samples, if evenly spaced | 0 | 1/3 | 2/3 | 1 | B only |

At the halfway sample, mix opaque red and half-alpha blue on transparent black. Expect premultiplied
(0.5, 0, 0.25, 0.75). Drawing the second surface over the first at half opacity changes both red and
alpha. A one-frame transition cannot simultaneously satisfy both K endpoint identities.

**Time.** One compute tick is 360 FilmCraft ticks. Subtracting one FilmCraft tick at an exclusive end,
then rounding to the nearest compute tick, can step outside the source. Resolve the sample in its native
clock first. Retain rational offsets until final lookup. At source PTS 0, 33 and 83 ms, a request at
58 ms brackets 33 and 83 with fraction 1/2. A 33 ms request needs one sample. A reverse request must
reach the same pair. Test a freeze both with advancing keys and with held keys. Drop-frame numbering
changes the label only. Adobe's VFR guidance describes actual sync problems in proxy workflows (S24).

**Analysis after edits.** Analyse original source [100,200) through the stack immediately before a
tracker. Split at source 160. The left keeps its placement ID. The right gets a new ID and a valid
view of [160,200). Adjust the right-hand spline at 170. Undo restores that spline alone. Extend the
left to 165. Immutable source estimates can cover [160,165), independent of the edited right-hand
correction. Extend the right to 205. Report [200,205) uncovered. A solve using future context needs
its own invalidation boundary. A preceding grade change invalidates estimates made from graded pixels.
A downstream opacity change leaves them valid. Repeat after reversing and after reopening offline.

**Scale.** Request half of 101×99. F §4 allows a 50×49 decode and a 51×50 generated image.
Use actual independent sampling ratios, signed origins, non-square pixels and the inverse monitor
transform for a pick. Reject a stale drag after switching monitors. Compare later full-size output
with a fresh original render. A noise sample on a compressed proxy is a different observation.
Reconnecting a same-named file with another digest invalidates all dependent results (S85, S25).

**Colour.** Send negative red and a highlight above 1 through a wide-gamut child into a narrower
parent. Keep linear float data until the requested output transform. At F §4's HDR white of 203 cd/m²,
a linear neutral of 2 represents 406 cd/m² before display mapping. Do not double-decode PQ or HLG.
Preserve premultiplied edges, leave coverage untouched and make view proofing irrelevant to the master.
Compare direct and baked point grades separately from grain and bloom. Use distinct camera and
working-space inputs. The reference also separates managed conversion and creative changes (S86).

**Fields.** Encode a vertical bar moving one pixel each field. At 25 interlaced frames/s compare
50 field instants/s, separated by 20 ms. Crop an odd top row. Test both dominance orders. Swapping
storage rows must not swap presentation time. Validate progressive reconstruction before any rescale,
then inspect the first, second and last fields after delivery. Seek into the middle of a pair.

**Sound.** At 30000/1001 fps and 48 kHz there are 1601.6 samples per frame. Frame 30 lands at
48,048 samples. Rounding every frame to 1,602 introduces 12 samples of error by then.
Offset a recorder by 17 samples. Cut picture at frame 30. Verify a continuous mix, preserved J and L
cuts and an unchanged residual after undo. Feed distinct impulses to all six 5.1 channels. Compare
a dry branch to a delayed insert after compensation. Seek, split a block, change automation and drain
the tail once. A live overrun cannot be accepted as a clean bounce.

**Streams.** Feed packets in decode order with presentation indices 0,3,1,2. Require output 0,1,2,3.
Fill the output ring, resume, seek while old frames remain buffered and reject old-generation output.
Drain the previous generation separately. A short read requires more input until explicit end of stream.
Compare a random seek against sequential decode including priming and variable frame duration.
Use two stereo tracks with different languages and a 5.1 track. Switch selected stream and check
waveforms, proxies, export and channel labels. Kill the decoder or encoder during flush. No partial
file should replace a previous success. Reconcile any independently published outputs.

## 6 Ranked gaps

Rank gives priority to shared failure modes that can silently change a cut or delivery. Next come failures
that prevent a major workflow entirely, then narrower losses. Counts include partial losses, with a suite
counted once. Sizes estimate design and qualification scope.
Small means a rule and fixtures, medium a new typed operation and adapter work, large a cross-layer change.
Owner means a product or author-facing decision. No proposal here authorizes a new permission or native path.

### 1 · G-FLM-01 · Validity of shot analysis · 5 products

Continuum, Sapphire, Neat Video, Mocha Pro and Mercalli. A split can retain opaque bytes that describe the
wrong images. K §3.2 `clip@1` is for source audio. D32 solves storage, without defining covered pictures.
Extend K §2.10 and S §§2,11 with a host-owned reference containing source digest, stream, upstream stage,
interpretation, grid, time map, sample interval, context margins and algorithm revision. Let authors distinguish
source-local observations from interval-wide solves. Reuse only proven overlap. Make correction edits private
to each split. Keep large plates as managed media with typed references, with a bounded index in placement data.
F §§4,6 must expose uncovered ranges and reject stale final results. **Large. Owner decision required.**

### 2 · G-FLM-02 · Long media acquisition and output · 5 products

BRAW Studio, AfterCodecs, Watchtower, PlumePack and Influx. P §6 starts at 512 MiB per picked input,
1 GiB per action and 2 GiB per output, 10 GiB per batch. K §2.6 supplies streams but never establishes a
larger negotiated acquisition profile for plugin-selected masters. Host-owned sources may already exist.
Distinguish their limits from picker caps explicitly. Add a host-managed immutable media lease to D §10 and
P §§6,13 with range reads, verified source version, bounded cache, per-job totals and cancellation. Charge
bytes traversed separately from peak residency. Authorize a measured output size and fail before overwrite.
Keep guest paths and permanent folder rights out. **Large. Owner decision required.**

### 3 · G-FLM-03 · Long analysis and atomic edit plans · 5 products

Syncaila, Captioneer, AutoCut, AutoPod and Transcriber. P §13 gives a draft 1,000 steps and 8 MiB.
A one-cue-per-step edit reaches that ceiling before cue 1,001. A default job also has 4,096 calls and
ten minutes. `batch@1` provides receipts and resume. Publishing each chunk would expose a partial cut.
Add a bounded host edit-list operation under D §§5,7.2 and F §3. Stage validated pages against one revision,
show the aggregate affected set, recheck once, commit or discard all. Budget expanded edits, history and
review size. Resume analysis under the same input identities. Separate the analysis budget from edit approval.
**Large. Owner decision required.**

### 4 · G-FLM-04 · Transition sample convention · 4 products

Continuum, Sapphire, Film Impact and Universe. K §2.2 requires endpoint identity on the last visible frame.
F §4 assigns 3/4 there in its four-frame case. Keep the half-open rule for FilmCraft, require the shared
contract to test endpoint identity at mathematical 0 and 1, and specify who swaps inputs on reversal.
Carry the sampling rule in the offer if another editor needs both endpoints visible. Include one-frame,
asymmetric and empty-side cases. Update the K and C §2 tests together. **Small. Owner decision required.**

### 5 · G-FLM-05 · Stream identity and mux timing · 3 products

BRAW Studio, AfterCodecs and Influx. D21 and K §2.6 cover seek, reorder, named layout, flush and bounded
rings. They leave the relationship between several simultaneous streams underspecified. A layout cannot
distinguish two stereo languages. Extend the offer with stable track IDs, native time bases and start offsets,
per-stream duration, priming and discard padding, seek generation, disposition and an explicit end condition.
Give the exporter a synchronised picture and PCM projection with bounded backpressure and header finalisation.
The host should mux supported containers. Verify seeking while another track is stalled. **Large. Owner
decision required.**

### 6 · G-FLM-06 · Qualified model workloads · 3 products

Twixtor, AudioDenoise and Transcriber. C §9 restricts models to static tensors and a small operator set,
initially 128 MiB of weights. No listed speech-token decoding contract exists. D9 forbids service calls
during audio processing. A vendor could implement a fitting kernel independently. Do not promise that it fits.
First qualify a host speech job with timed segments, explicit model identity, language and cancellation.
For audio test a prepared, fixed-latency DSP implementation against C §8 before offering a model-backed insert.
Offer flow variants only with repeatable accuracy and resource fixtures. Any vendor Native dependency still
needs separate desktop review. **Large. Owner decision required.**

### 7 · G-FLM-07 · Editable template timing · 3 products

Captioneer, Animation Composer and Titler Pro. K §2.13 types template slots and F §6 stores overrides.
Neither defines which key times move when an instance is shortened or a word is replaced. Extend the graphic
template operation in F §3 with protected entrance and exit ranges, a stretchable interval, stable slot and
word IDs and a policy for manual overrides. Refuse a duration shorter than both protected ranges together.
Show conflicts on refresh and keep an editable native copy. **Medium. Owner decision required.**

### 8 · G-FLM-08 · Versioned remote review · 1 product plus stock integrations

Frame.io is wholly blocked. FC029–030 also need remote media. P §9 currently refuses network access.
The prospective request limit of 256 KiB, 2 MiB decoded reply and one reviewed action per request cannot
support background comment sync or large uploads. Preserve the refusal. If approved, add a host-owned,
account-scoped upload of one frozen rendition with resumable receipts and reviewed version binding.
Specify separate inbound subscription consent, exact expiry, deduplication, revocation and conflict handling.
The panel should receive projected comments, never credentials or arbitrary transport. **Large. Owner
decision required.**

### Additional gaps

| Rank and ID | Affected workflows and failure | Smallest change and owner chapter | Size | Owner decision |
|---|---|---|---|---|
| 9 · G-FLM-09 | AfterCodecs, PlumePack. A completed file can precede a failed sidecar or a project referring to absent media. | K §2.6, S §6 and F §4. Expose whether atomic directory publication exists. Add a collection plan listing used ranges, keyframe lead-in, metadata, proxy pairs and rewritten references. Validate a private reopen before publication. Use a manifest and explicit partial receipt elsewhere. | Large | Yes |
| 10 · G-FLM-10 | BRAW Studio. Reinterpreting one source can leave stale proxies and inconsistent queues. | F §§3,4, K §2.6. Give a decoder a versioned source-options schema and a host inspector. Apply overrides to one master with a dependency receipt. Test a memory-only vendor decoder under native §§1,7. Refuse unavailable variants. | Large | Yes |
| 11 · G-FLM-11 | FieldsKit. The first available frame may already lack the second field. | C §2, K §3.2, F §4. Add an optional pre-interpretation field-pair input with parity, capture offsets, crop phase and output order. A host conform operation owns cadence changes. | Medium | Yes |
| 12 · G-FLM-12 | LUT Manager, Watchtower. A bounded scan cannot reconcile changes across a large tree. | P §6, D §10. Offer a host index for one approved root with stable IDs, paged deltas, overflow/rescan and close-time expiry. Keep recursion depth and per-read checks. | Medium | Yes |
| 13 · G-FLM-13 | Continuum and Titler Pro plus FC042, FC084. Missing auxiliary decode and depth draws limit fidelity. | F §§2,4 and C §§2,5. Qualify named auxiliary planes separately from local `draw@1` rendering. Test ID preservation and depth independently. Exclude unoffered scene data. | Large | Yes |
| 14 · G-FLM-14 | Sapphire. Deleting a published child could redirect animated values to an unrelated node. | K §3.2 `nest@1`, S §§2,3. Map exposed controls by stable child placement, port and parameter IDs. Retain unresolved automation across reorder, copy and child replacement. | Medium | Yes |
| 15 · G-FLM-15 | Excalibur, FC005. Generated imports cannot impersonate the entire running editor or infer active editing time. | D §§4,8 and U §6. Embed a host-filtered picker limited to declared imports. Publish bounded editor-activity events separately if approved. Keep focus and shortcut dispatch host-owned. | Medium | Yes |
| 16 · G-FLM-16 | FC003 and FC024. Nest expansion or creating variants can lose links, masks and timing. | F §3. Add typed host flatten and duplicate-with-format commands with explicit occurrence, track map, loss preview, cycle check and one undo. | Medium | Yes |
| 17 · G-FLM-17 | FC008–010. Plain-text clipboard and picked outputs cannot open arbitrary folders or replay unrestricted destinations. | P §§2,6. Offer a host image-paste action with pixel caps, a host reveal button and destination suggestions that require a fresh picker. No shell or durable authority. | Medium | Yes |

### Reconcile the chapters before measuring coverage

- K §2.2 and F §4 require different final transition samples. G-FLM-04 gives a concrete failing fixture.
- K §2.1 and the wording of K §3.2 still suggest core compute passes. D39 requires `gpu-compute@1`.
  D43 names an animation extension missing from the §3.2 registry at review. U §2 relies on it.
  D39 and D43 alignment is already queued.
  Generate the registry and offers from one checked list before advertising keyframe support.
- [SDK §§5.14,7.6](../sdk.md) assigns no permission to writing own data and reading own frames.
  P §2 and D §5 require `document.edit` for placement writes. K §4 example 7 charges `media.read` for profiling.
  Define the exact no-grant input for a job, including stage, time and resolution. Until then use the
  stricter scopes in these sheets. A separate job must never inherit an effect's other media grants.
- SDK §11(h) appends the last drift even when the requested frame is missing or pending. The example
  then commits a complete-looking track. Preserve a gap or defer the job and reject a stale completion.
  Require a map from the 960-pixel analysis grid to the source and a coverage check before rendering.
- K §2.6 puts playback codec work in compute class P and defines sniffing. SDK §5.11 makes codecs
  class O with provider cancellation and selects importers from manifest magic. Separate static
  candidate selection, optional bounded inspection, playback decode and offline encode explicitly.
- K §2.6 promises group publication. P §6 and S §6 allow per-file outcomes after publication starts.
  D26 separates document commit and file publication. Reserve a group guarantee for capable sinks.
- F §8 FC088 suggests Graph FFT for a live insert. D9 and C §8 require linked DSP on the audio thread.
  F §8 FC059 correctly separates grain from colour. K §4 example 8 only covers the pointwise portion.
- K §5 K24 assumes a speech recognition service. C §9 specifies tensor inference. A model, decoder and
  timestamp contract still need qualification. F §10's request for basic codec seek and flush is already
  covered by D21 and K §2.6. The remaining issues are in G-FLM-02, G-FLM-05 and G-FLM-10.
- K §2.13 lists .cube, .3dl and .csp for `asset.lut`. SDK §5.17 lists .cube. Test the intersection
  first and publish the supported readers in the asset offer.

## 7 Author experience

These are engineering judgements about porting effort. There are no vendor interviews or cost estimates.

| Product | Easy to retain | Expensive rewrite | What would stop the port |
|---|---|---|---|
| Mocha Pro | Bounded planar fitting, numeric controls, native key export | Rebuild the spline workspace and edit history around host gestures. Separate authored corrections, plate assets and evictable estimates. | A recut that silently invalidates a track or a render that needs the original project open in a separate process. |
| Sapphire | Independent point and neighbourhood effects, preset values | Translate shaders, qualify alpha and HDR by host, migrate child graphs and rebuild published controls. | No durable control identity, no second transition image in a preview or no way to reproduce a stored preset on the target host. |
| BRAW Studio | Source metadata display and options | Isolate the licensed decoder, adapt seek and storage, prove source settings reach every consumer and test proxy invalidation. | No qualified memory-based decoder or restricted helper incompatibility. A downstream grade cannot replace RAW development. |
| AfterCodecs | Presets, ranges and queue summaries | Port encoder and mux interfaces, reconcile timestamps, priming, multiple audio tracks, cancellation and trailer writes. | A size limit below normal deliveries, lost audio tracks or success before the last write is durable. |
| Frame.io | Virtualised lists, jump-to-time controls and native markers | Integrate a reviewed rendition upload, account lifecycle, version reconciliation, comments and recovery from uncertain writes. | No approved remote service. There is no equivalent offline collaboration product. |

The first four vendors need executable fixtures from the host before committing to a port. Publish a
small conformance package containing synthetic source frames, irregular timestamps, labelled audio and
expected outputs. Compare random access with sequential playback in those fixtures.
For Frame.io the first dependency is an owner decision. No permission expansion is necessary for the
other four to run small demonstrations with synthetic data and portable kernels.

## 8 What we should build first to prove this ecosystem

Use original fixtures. Keep the app plan's shared glow proof as a prerequisite. These five then distinguish
editorial correctness from an effect that merely draws a plausible frame.

1. **Two-input zoom dissolve, P03.** Settle G-FLM-04 first. Exercise the four-frame fixture, missing
   handles, one-sided fade, reversed progress, nested input, partial alpha and an invalid trim. Compare
   the Program monitor, Export Frame, warmed preview and decoded output. One invalid cut rejects a batch.
2. **Profiled temporal denoiser, P06.** Select a full-size patch, read five neighbours, split, extend,
   replace a proxy and insert a grade upstream. Compare covered ranges and a cold original render.
   A 3840×2160 RGBA32F frame is 126.5625 MiB. Five are 632.8125 MiB before scratch. Exercise tiled
   reads under P §13's 64 MiB span ceiling. An evicted cache cannot destroy the saved profile.
3. **Speaker-driven angle panel, P29.** Use two microphones, an overlapping speaker and a wide shot.
   Preview switches and the affected set. Lock a linked track during review. Require zero changes.
   Unlock, reanalyse, commit, reopen and undo. Compare the programme mix sample for sample.
4. **Delayed dialogue insert, P21.** Use a deterministic DSP test filter with declared delay. Check a
   clip, track and parallel submix, six channels, irregular blocks, seek reset, one tail and a forced
   overrun. A missing insert must never masquerade as the user's intentionally dry route.
5. **Camera source and delivery round trip, P18, P19 and P28.** One package provides a synthetic
   importer, codec and exporter. Give it reordered frames, irregular durations, two language tracks,
   a proxy and one source option. Revoke at flush, interrupt a sidecar, then compare a clean retry
   with sequential decoding. Use a file above the initial picker ceiling to test explicit refusal.

## 9 Sources

Dates refer to this research session. These are public product, user-help, sales and community pages.
Some findings rely on indexed extracts of those pages. The source numbers in §2 and §3 point here.
Local chapter links and section keys appear in §§2–3. No third-party SDK or implementation was used.

| ID | Source | Read |
|---|---|---|
| S01 | [Adobe Exchange Premiere popularity view](https://exchange.adobe.com/apps/browse/cc?page=1&product=PPRO&sort=MOST_POPULAR) | 12 December 2026 |
| S02 | [VideoHive weekly Premiere title sales](https://videohive.net/popular_item/by_category?category=premiere-pro-templates%2Ftitles) | 12 December 2026 |
| S03 | [Premiere editor discussion of workflow extensions](https://www.reddit.com/r/premiere/comments/1gi4zbc) | 12 December 2026 |
| S04 | [Premiere editor discussion of recommended plugins](https://www.reddit.com/r/premiere/comments/1xqa7ap/your_best_plugin_recommendation/) | 12 December 2026 |
| S05 | [26 Premiere Pro Plugins to Streamline Your Workflow - Blog - aescripts.com](https://aescripts.com/learn/post/26-premiere-pro-plugins-to-streamline-your-workflow) | 12 December 2026 |
| S06 | [Animation Composer for Premiere Mister Horse](https://misterhorse.com/animation-composer-for-premiere) | 12 December 2026 |
| S07 | [Captioning and Subtitles](https://fxfactory.com/products/captioning/) | 12 December 2026 |
| S08 | [Tracking Callouts for Final Cut Pro](https://fxfactory.com/news/tracking-callouts-for-final-cut-pro/) | 12 December 2026 |
| S09 | [Transcriber for macOS](https://fxfactory.com/info/transcriber/) | 12 December 2026 |
| S10 | [About Final Cut Pro caption validation · Apple Support (UK)](https://support.apple.com/en-gb/101629) | 12 December 2026 |
| S11 | [Sapphire host applications](https://support.borisfx.com/hc/en-us/articles/11031545073677-What-host-applications-do-Sapphire-support) | 12 December 2026 |
| S12 | [Dehancer Pro for Resolve](https://www.dehancer.com/shop/davinci_resolve/film_pro) | 12 December 2026 |
| S13 | [LUT Manager · Color Finale](https://docs.colorfinale.com/lut-manager/) | 12 December 2026 |
| S14 | [Premiere 26 effects reorganisation](https://helpx.adobe.com/premiere/desktop/add-video-effects/effects-and-transitions-library/effects-and-transitions-reorganization.html) | 12 December 2026 |
| S15 | [Premiere 26 mapping from Film Impact names](https://helpx.adobe.com/uk/premiere/desktop/add-video-effects/effects-and-transitions-library/list-of-effects-and-transitions.html) | 12 December 2026 |
| S16 | [Premiere 26 video transition names](https://helpx.adobe.com/ca/premiere/desktop/add-video-effects/effects-and-transitions-library/list-of-effects-and-transitions.html) | 12 December 2026 |
| S17 | [Frame.io V4 in Premiere 25.6 and later](https://help.frame.io/en/articles/12833113-adobe-premiere-frame-io-v4-panel-overview-25-6-and-later) | 12 December 2026 |
| S18 | [Frame.io V4 Comments panel](https://help.frame.io/en/articles/9859849-adobe-premiere-frame-io-v4-comments-panel-overview) | 12 December 2026 |
| S19 | [proDAD Adobe product compatibility](https://www.prodad.com/Plug-ins-fuer-Adobe-115160%2Cl-us.html) | 12 December 2026 |
| S20 | [Mercalli analysis and troubleshooting](https://www.prodad.com/FAQs-29921%2Cl-us.html?block=1) | 12 December 2026 |
| S21 | [Introducing EZTitles Plug-in > Features and Requirements](https://eztitles.com/Webhelp/Plugins/AdobePremierePro/features_requirements.htm) | 12 December 2026 |
| S22 | [Maxon PluralEyes maintenance status](https://www.maxon.net/en/product-detail/red-giant/pluraleyes) | 12 December 2026 |
| S23 | [User guide 3.x - Syncaila](https://syncaila.com/help) | 12 December 2026 |
| S24 | [Adobe community guidance on variable frame rates](https://community.adobe.com/questions-729/faq-how-to-work-with-variable-frame-rate-vfr-media-in-premiere-pro-1349720?lang=de) | 12 December 2026 |
| S25 | [Reconnect full-resolution media to proxies in Premiere](https://helpx.adobe.com/premiere/desktop/organize-media/ingest-proxy-workflow/reconnect-full-resolution-media-to-proxies.html) | 12 December 2026 |
| S26 | [Influx requirements and known issues](https://www.autokroma.com/Influx/Requirements) | 12 December 2026 |
| S27 | [PlumePack proxy and metadata options](https://www.plume.autokroma.com/blog/PlumePack-Options-Explained/) | 12 December 2026 |
| S28 | [Create adjustment layers in Premiere](https://helpx.adobe.com/premiere/desktop/add-video-effects/apply-video-effects/create-adjustment-layers.html) | 12 December 2026 |
| S29 | [Apply effects using Audio Track Mixer](https://helpx.adobe.com/premiere/desktop/add-audio-effects/apply-audio-effects/apply-effects-using-audio-track-mixer.html) | 12 December 2026 |
| S30 | [BCC+ Lens Flare Dissolve · Boris FX](https://borisfx.com/documentation/continuum/bcc-lens-flare-dissolve-1/) | 12 December 2026 |
| S31 | [Continuum 2027 release changes](https://borisfx.com/news/continuum-2027-create-without-limits) | 12 December 2026 |
| S32 | [Boris FX trial licence behaviour](https://support.borisfx.com/hc/en-us/articles/11200442475021-Trial-Licenses) | 12 December 2026 |
| S33 | [How do I open the Sapphire Builder? · Boris FX](https://support.borisfx.com/hc/en-us/articles/11040260003981-How-do-I-open-the-Sapphire-Builder) | 12 December 2026 |
| S34 | [Sapphire Adobe user guide](https://borisfx.com/documentation/sapphire/ae/general-info/) | 12 December 2026 |
| S35 | [Sapphire OpenFX user guide](https://borisfx.com/documentation/sapphire/ofx/general-info/) | 12 December 2026 |
| S36 | [Align and reposition transitions in Premiere](https://helpx.adobe.com/premiere/desktop/add-video-effects/apply-video-transitions/align-transitions.html) | 12 December 2026 |
| S37 | [Clip handles settings in Premiere](https://helpx.adobe.com/ca/premiere/desktop/add-video-effects/apply-video-transitions/clip-handles-settings.html) | 12 December 2026 |
| S38 | [Universe Spectralicious Transition](https://help.maxon.net/uni/en-us/Content/html/spectralicious-transition.html) | 12 December 2026 |
| S39 | [Maxon App and trial accounts](https://www.maxon.net/en/try) | 12 December 2026 |
| S40 | [Magic Bullet Looks interface](https://help.maxon.net/rg/en-us/Content/html/03-MBL-overview-of-looks-interface.html) | 12 December 2026 |
| S41 | [Magic Bullet Looks tool chain](https://help.maxon.net/rg/en-us/Content/html/14-MBL-tool-chain.html) | 12 December 2026 |
| S42 | [Premiere Pro · Quick Start Guide (v4) · Neat Video](https://www.neatvideo.com/support/quick-start-guide-pr) | 12 December 2026 |
| S43 | [Neat Video v5 full-resolution profiling](https://www.neatvideo.com/user-guides/nv5/NVPRSRMUG.pdf#page=10) | 12 December 2026 |
| S44 | [Neat Video v4 radius settings](https://www.neatvideo.com/user-guides/nv4/NVPRSRUG.pdf#page=19) | 12 December 2026 |
| S45 | [Twixtor 8.3 release notes](https://revisionfx.com/downloads/twixtor-v6-after-effects-premiere-pro-copy-copy/release-notes/) | 12 December 2026 |
| S46 | [Twixtor Release Notes for Premiere Pro · RE:Vision Effects](https://revisionfx.com/products/twixtor/premiere-pro/release-notes/) | 12 December 2026 |
| S47 | [FilmConvert Nitrate - FilmConvert](https://www.filmconvert.com/nitrate) | 12 December 2026 |
| S48 | [Tutorials - FilmConvert](https://www.filmconvert.com/tutorials?Product=nitrate) | 12 December 2026 |
| S49 | [Mocha 2026.5 user guide](https://borisfx.com/documentation/mocha/2026.5.0/) | 12 December 2026 |
| S50 | [Beauty Box Video 6 controls](https://digitalanarchy.com/manuals/BeautyBoxVideo-6-Manual.pdf#page=15) | 12 December 2026 |
| S51 | [Beauty Box Video · Digital Anarchy](https://digitalanarchy.com/beauty-box-video/) | 12 December 2026 |
| S52 | [Download - Syncaila](https://syncaila.com/download) | 12 December 2026 |
| S53 | [How to use Captioneer · Captioneer](https://docs.captioneer.com/) | 12 December 2026 |
| S54 | [Adobe Transcription · Captioneer](https://docs.captioneer.com/quickstart-guide/quickstart-guide/adobe-transcription) | 12 December 2026 |
| S55 | [AutoCut silence settings](https://knowledge.autocut.com/en/article/what-are-the-autocut-silences-settings-c1d975/) | 12 December 2026 |
| S56 | [AutoCut features](https://knowledge.autocut.com/en/article/what-are-the-10-features-available-in-autocut-ajr5se/) | 12 December 2026 |
| S57 | [AutoCut podcast settings](https://knowledge.autocut.com/en/article/how-to-set-autocut-podcast-1q8xm52/) | 12 December 2026 |
| S58 | [Excalibur · Premiere Pro extension](https://knightsoftheeditingtable.com/excalibur) | 12 December 2026 |
| S59 | [Excalibur command settings](https://manuscript.knightsoftheeditingtable.com/extensions/excalibur/settings/commands) | 12 December 2026 |
| S60 | [Premiere Pro normal commands - Knights of the Editing Table · Forum](https://forum.knightsoftheeditingtable.com/d/727-premiere-pro-normal-commands) | 12 December 2026 |
| S61 | [BRAW Studio features](https://www.autokroma.com/BRAW_Studio/) | 12 December 2026 |
| S62 | [BRAW Studio user guide](https://www.autokroma.com/BRAW_Studio/User_Guide) | 12 December 2026 |
| S63 | [AfterCodecs features](https://www.autokroma.com/AfterCodecs/Main_Features) | 12 December 2026 |
| S64 | [AfterCodecs for Media Encoder Features](https://www.autokroma.com/AfterCodecs/Media_Encoder) | 12 December 2026 |
| S65 | [AfterCodecs overview and licensing](https://www.autokroma.com/AfterCodecs/) | 12 December 2026 |
| S66 | [LUTs Tab · Color Finale](https://docs.colorfinale.com/lut-manager/gui/inspector/lutsmanagementtab/) | 12 December 2026 |
| S67 | [Scanning CrumplePop in Premiere](https://support.borisfx.com/hc/en-us/articles/14456302361485-My-CrumplePop-plugins-are-not-appearing-in-Adobe-Premiere-or-Audition) | 12 December 2026 |
| S68 | [How to Remove Background Noise in Premiere Pro · Boris FX](https://borisfx.com/blog/how-to-remove-background-noise-in-premiere-pro/) | 12 December 2026 |
| S69 | [CrumplePop and Photon](https://borisfx.com/products/crumplepop/) | 12 December 2026 |
| S70 | [Mister Horse Text Presets for Premiere](https://misterhorse.com/products/text-presets-for-premiere/3308) | 12 December 2026 |
| S71 | [Mister Horse Essential Typography font failure](https://help.misterhorse.com/hc/en-us/articles/7278482132125-Essential-Typography-nothing-is-showing-after-adding-an-item) | 12 December 2026 |
| S72 | [Watchtower · Premiere Pro & After Effects extension](https://knightsoftheeditingtable.com/watchtower) | 12 December 2026 |
| S73 | [Watchtower settings](https://manuscript.knightsoftheeditingtable.com/extensions/watchtower/settings) | 12 December 2026 |
| S74 | [PlumePack collection and trimming](https://www.autokroma.com/PlumePack/) | 12 December 2026 |
| S75 | [PlumePack trim and handle options](https://www.plume.autokroma.com/PlumePack/) | 12 December 2026 |
| S76 | [FieldsKit Release Notes for Premiere Pro · RE:Vision Effects](https://revisionfx.com/products/fieldskit/premiere-pro/release-notes/) | 12 December 2026 |
| S77 | [Create interlaced or non-interlaced clips in Premiere](https://helpx.adobe.com/premiere/desktop/edit-projects/modify-clip-properties/create-interlaced-or-non-interlaced-clips.html) | 12 December 2026 |
| S78 | [Change clip field order in Premiere](https://helpx.adobe.com/uk/premiere/desktop/edit-projects/modify-clip-properties/change-the-field-order-of-a-clip.html) | 12 December 2026 |
| S79 | [NewBluePOST Titler Pro 8 - Titling & Motion Graphics Software](https://newbluefx.com/titler-pro/) | 12 December 2026 |
| S80 | [Title Designer Walkthrough · Titler Pro · Titler Live - NewBlue](https://newbluefx.com/tutorials/walkthrough-title-designer/) | 12 December 2026 |
| S81 | [EZTitles preview](https://eztitles.com/Webhelp/Plugins/AdobePremierePro/properties_preview.htm) | 12 December 2026 |
| S82 | [EZTitles safe area check](https://eztitles.com/Webhelp/Plugins/AdobePremierePro/check_safe_area.htm) | 12 December 2026 |
| S83 | [Influx import and stream limitations](https://www.autokroma.com/Influx/) | 12 December 2026 |
| S84 | [AutoPod · Automatic Podcast Editing for Premiere Pro](https://www.autopod.fm/) | 12 December 2026 |
| S85 | [Create proxies in Premiere](https://helpx.adobe.com/premiere/desktop/organize-media/ingest-proxy-workflow/create-proxies.html) | 12 December 2026 |
| S86 | [Premiere colour management](https://helpx.adobe.com/premiere/desktop/correct-color/color-mode-fundamentals/using-color-mode-with-color-management.html) | 12 December 2026 |

## 10 Unverified

- Global sales, paid seat counts, relative usage across hosts and independent confirmation of adoption
  claims are unavailable. Store ordering, editor comments and one weekly category do not establish them.
- Unless explicitly sourced in Anatomy, proprietary algorithms, model weights, CPU and GPU distribution,
  frame windows, output precision, thread counts, latency, cache files and state serialisation are unknown.
  The proposed algorithms and fixtures describe requirements inferred from public behaviour.
- Vendor sign-in, renewal, offline grace periods, exact telemetry and cloud processing are unverified
  except for the specific documented account, trial or remote workflow facts. A retail listing alone
  cannot establish what runs online. Trial behaviour cannot establish uninstall behaviour.
- I did not confirm every current host/version pairing, including EZTitles on recent Premiere, the old
  Mercalli and VitaScene variants or current distribution of the bundled surround encoder. The residual
  rows classify the inventory's described workflows without asserting current availability.
- The availability of camera profile data, licensed codecs, proprietary presets and original models for
  a third-party port remains unknown. No binary, project interchange or foreign template compatibility
  is assumed. The exact recovery behaviour of vendor projects without each dependency remains untested.
- Nothing was installed, rendered, benchmarked or exercised in a running editor. No actual FilmCraft
  offer, resource profile, colour match, field order, real-time throughput or vendor port has been proved.
