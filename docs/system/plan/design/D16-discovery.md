# D16 · Discovery pass 1: missing families and deeper questions

> **Integrator note (Fable, 15 December 2026).** Task DM1, Opus 5.5 High on Archbox. Recorded as delivered; the file
> hash matched after transfer. **Every public source was read through search-result excerpts, not full pages**,
> because that machine's agent had no page reader. "Covered" in this chapter means a route exists on paper. The
> chapter challenges an assumption both leads share (two kinds of result); that challenge is task D22. Its six briefs
> are in the [queue](QUEUE.md).

**15 December 2026 · task DM1 (discovery manager) · draft, not reviewed.** Inputs read by commit from home
`919f5175d62d`: `docs/system/plan/design/{PARALLEL,README,BRIEF,D01-source-map,D03-fable,D03-astra,D03-merge,
D04-contract,D13a-temporal}.md`, `cases.tsv` (the frozen 300-case sample), `targets/README.md` and
`docs/system/00-spine.md`. App checkouts at the design pins (EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`,
PhotoCraft `f488dbacd4bb`) were not opened; no claim below needed them. Public research by web search on the same
date. No builds, no software run, no measurements. Nothing here earns delivery credit.

## 0. Method and how to read a verdict

- **Sources.** Every source is public user-facing material: help pages, user manuals, practitioner forums,
  training pages and standards. No SDK, developer header or source code was opened. Each source was read on
  15 December 2026 through search-result excerpts of the page; none was opened in full. A reviewer should open
  the URL before relying on a quoted detail.
- **Cases.** Case ids come from `cases.tsv` at `919f5175d62d` by id and task text only. A case listed against a
  family means the sample *exercises* that family; it does not mean the plan *routes* it.
- **Verdicts.**
  - **covered**: at least one case id exercises the family's hardest common workflow, and a shape in the spine
    or an agreed merge item (M1–M5, X1–X3) states a route for it. Covered is a paper verdict.
  - **shallow**: case ids exist, but the hardest public workflow outside the sample needs a primitive that no
    spine shape or merge item states.
  - **missing**: no case id exercises the family.
  - **out of policy**: the family's essential step needs guest networking, a device broker, a store or
    distribution. A local subset may still be shallow or missing, and is stated.
- **No family is credited because a host editor ships it natively.** Where the reference app ships a feature, the
  source is used only to show artists depend on the workflow.

**Counts.** 34 families: **covered 8**, **shallow 18**, **missing 5**, **out of policy 3**. The assignment says
28 and names 29. Audio became three families (effects, spectral repair, loudness) and type became two (type
engine, captions). C33 and C34 are new.

## 1. Family census

### C01 · Scripts and expression helpers · shallow
- Source: https://helpx.adobe.com/after-effects/using/expression-language-reference.html (excerpt, 15 Dec 2026).
  The reference compositor's expressions are an ECMAScript 2018 language evaluated per property per frame.
- Cases: AE053–AE060, AE062–AE064, AE081, AE082, AE083 (blocked), PR001, PC057, PC118.
- Shape: `expr.function`, `command`, `asset.macro`, controls entry. First missing primitive: an artist-written,
  unpackaged program with no toolchain. D03-fable cuts the "script tier" to later increments; AE083 stays blocked.

### C02 · Data-driven and template graphics · shallow
- Source: https://helpx.adobe.com/premiere-pro/using/data-driven-motion-graphics-templates.html and a practitioner
  walkthrough https://blog.frame.io/2019/03/11/premiere-pro-essential-graphics-panel/ (excerpts, 15 Dec 2026):
  a template authored in the compositor is used in the editor, rows of a CSV drive its exposed controls.
- Cases: AE061, AE069, AE087, AE097, PC101, PR019.
- Shape: `asset.template`, `command`, `files` grant. First missing primitive: **a fragment of one host's document
  with published controls that another host evaluates**. `transfer` is reserved; nothing states cross-host
  evaluation. Brief B6.

### C03 · Importers, exporters and codecs · covered
- Source: https://helpx.adobe.com/premiere-pro/using/supported-file-formats/supported-file-formats.html (excerpt,
  15 Dec 2026): container import depends on installed decoders; some codecs need third-party components.
- Cases: AE092–AE095, PR084–PR086, PR087 (blocked, hardware encode), PC077–PC084, PC112.
- Shape: `io.importer`, `io.exporter`, `io.codec`, `io.preview`. Hardware encode stays out of policy (`devices`).

### C04 · Camera raw-style developers · missing
- Source: https://www.photoshopessentials.com/photo-editing/the-smart-way-to-use-photoshops-camera-raw-filter and
  forum reports linked from it (excerpts, 15 Dec 2026): a raw file opened as a smart object embeds the original and
  stays re-developable after layers are painted above it.
- Cases: none credited. PR083 (BRAW develop and proxy regeneration) is **blocked**, so it cannot count.
- First missing primitive: **a placement on a source rather than an occurrence**. D04 §2 gives proxies, source
  monitor and thumbnails the disposition "source scope", which assumes the source itself is plugin-free. Brief B3.

### C05 · Colour management, LUTs, ACES/OCIO-style pipelines · shallow
- Source: https://helpx.adobe.com/after-effects/using/opencolorio-aces-color-management.html (excerpt, 15 Dec 2026):
  a project picks a colour engine, a config, a working space and a display space; each footage item has a media
  colour space; each output module has its own.
- Cases: AE032–AE034, PR035–PR040, PC046, PC114 (grades and looks). None exercises a project colour pipeline.
- Shape: `color.transform`, `asset.lut`, layout negotiation (merge F1-O1). First missing primitive: **colour
  encoding identity on every port and placement** (transfer function, primaries, scene or display reference). The
  agreed layout axis names channels and alpha, not encodings. Brief B2.

### C06 · HDR and wide-gamut delivery · shallow
- Source: https://helpx.adobe.com/premiere-pro/using/export-settings-reference-premiere-pro.html with forum reports
  (excerpts, 15 Dec 2026): HDR10 metadata is written only for PQ or HLG H.264/H.265 output; one report says only
  the software encoder wrote it.
- Cases: PC038, PC062, PC113 (tone mapping and HDR web output). No video HDR delivery case.
- First missing primitive: whole-programme light-level metadata written by the exporter (Brief B4) on top of
  encoding identity (Brief B2).

### C07 · 3D renderers and 3D layers inside a compositor · shallow
- Source: https://helpx.adobe.com/after-effects/using/advanced-3d-renderer.html (excerpt, 15 Dec 2026): imported
  GLB models, environment lights and shadows that every 3D layer in the scene casts.
- Cases: AE016, AE017, AE019, AE021–AE024, PR026, PC105.
- Shape: `draw@1` with a depth attachment, camera and light reads, extra typed outputs (depth). First missing
  primitive: **two-way scene participation**. A plugin mesh must intersect, shadow and be shadowed by host 3D
  layers. The spine lets a plugin *read* camera and lights, not *contribute* depth or shadow casters to the host.

### C08 · Particle and physics simulation · covered
- Source: https://help.maxon.net/rg/en-us/Content/html/Particles-and-3D/Trapcode%20Particular/environment.html
  (excerpt, 15 Dec 2026): air turbulence "can be freely scrubbed"; the fluid model cannot.
- Cases: AE016, AE017, AE020, AE021, AE025, PC074.
- Shape: stateful Processor with host-checkpointed feedback history, `gpu-compute@1`, `job` for bakes.

### C09 · Volumetrics and fluid · shallow
- Source: https://help.maxon.net/rg/en-us/Content/html/34-Trapcode-Particular-physics-fluid.html (excerpt,
  15 Dec 2026): enabling fluid disables other physics; one instance with many emitters is much faster than many
  instances. A forum answer says large smoke needs a real fluid solver and volume renderer.
- Cases: AE021, AE023 (volume rendering). No fluid solver case.
- First missing primitive: a simulation cache that outlives one render request and is invalidated by its inputs,
  shared by every placement that reads the same solver (Brief B1). Also cross-placement instancing: one solver,
  several emitter layers.

### C10 · Trackers (point, planar, camera solve) and stabilisers · shallow
- Source: https://helpx.adobe.com/after-effects/using/tracking-3d-camera-movement.html (excerpt, 15 Dec 2026):
  analysis runs in the background; the artist deletes bad points and the solve updates; Create Camera and
  text or solid layers attach to selected points.
- Cases: AE004, AE006, AE007, AE011, PR013, PR033, PR044, PR045. No camera solve case.
- First missing primitive: **a derived artifact with source identity that native objects stay linked to**.
  Brief B1.

### C11 · Rotoscoping and matting · shallow
- Source: https://helpx.adobe.com/after-effects/desktop/roto-brush-and-refine-matte/roto-brush/object-matte.html
  and https://helpx.adobe.com/after-effects/using/roto-brush-refine-matte.html (excerpts, 15 Dec 2026): propagate,
  freeze to cache, correct a frame, re-propagate a span; the newest matte tool caches propagation to disk.
- Cases: AE005, AE009, AE012, AE013, AE040, AE050, PC036, PC111, PR054, PR055.
- First missing primitive: partial, ordered recomputation of a frozen derived matte (Brief B1). Single-frame
  keyers are covered by `raster.effect`.

### C12 · Paint and clone across frames · shallow
- Source: https://helpx.adobe.com/after-effects/using/paint-tools-brush-clone-stamp.html with a forum answer
  (excerpts, 15 Dec 2026): each stroke has a duration (constant or single frame) and a per-stroke clone time shift
  or locked source time; strokes accumulate as timed layer properties.
- Cases: AE005, AE007, PC075, PC076.
- Shape: `paint.brush` (stroke and dab stages), `tool.pointer`. First missing primitive: **a stroke as a timed,
  editable document element in a video host** with its own source-time binding. `paint.brush` produces dabs into
  an image; nothing states which host object owns a stroke's lifetime and source time in EffectCraft.

### C13 · Retiming and optical flow · shallow
- Source: https://www.adobe.com/learn/premiere-pro/web/slow-motion and a 2025 forum bug report that optical flow
  ignores speed ramps (excerpts, 15 Dec 2026).
- Cases: AE038, AE039, AE042, PR046, PR047, PR050.
- Shape: D13a `Sample` bases. Not covered: D13a itself lists "unqualified speed ramps (no native ramp integral)"
  as unavailable, and PR046 maps output time through a speed curve.

### C14 · Lens tools (distortion, flares, depth of field) · covered
- Source: https://helpx.adobe.com/camera-raw/using/lens-blur.html (excerpt, 15 Dec 2026): lens blur from an
  estimated or device depth map, with a depth visualiser.
- Cases: AE008, AE015, AE026, AE027, AE031, PC005, PC020, PC026, PR057.
- Shape: `raster.effect` with a depth port, extra typed outputs, `asset.model` for estimation.

### C15 · Deep and multichannel EXR, id mattes · shallow (deep: missing)
- Sources: https://learn.foundry.com/nuke/content/comp_environment/deep/creating_holdouts.html and
  https://www.provideocoalition.com/after-effects-exrs-compositing-with-big-boy-toys/ (excerpts, 15 Dec 2026):
  deep holdouts keep per-pixel sample lists; in the reference compositor, id-matte support came from a third-party
  EXR plugin and users report it as slow.
- Cases: PC077, PC078 (still EXR I/O with an id matte). No compositor or deep case.
- First missing primitive: **a port that carries a named channel set or a variable-length sample list**. The
  spine's extra typed outputs travel *out* of a plugin; nothing states a multichannel *source* read, and every
  memory figure in D04 and D13a assumes four channels. Brief B5.

### C16 · Text and type engines, shaping, variable fonts · shallow
- Sources: https://helpx.adobe.com/after-effects/using/working-with-variable-font-axes.html and
  https://community.adobe.com/questions-534/feature-focus-text-animator-support-for-bidirectional-text-314106
  (excerpts, 15 Dec 2026): font axes animate per character through range selectors; per-character animation had to
  be rebuilt to follow logical order for right-to-left text, and users still report broken Indic half-forms.
- Cases: AE069–AE073, PR026–PR030, PC102.
- Shape: `motion.modifier`, host text shaping service. First missing primitive: **element identity for a shaped
  glyph cluster** (logical index, visual index, cluster span) passed to a per-element modifier.

### C17 · Captions and subtitles · shallow
- Source: https://community.adobe.com/questions-729/cea-708-closed-captions-export-issue-1374270 and related
  threads (excerpts, 15 Dec 2026): 608 embeds in QuickTime and MXF, 708 often only as sidecar; users embed in a
  second tool.
- Cases: AE074, AE075, PR019, PR024, PR025, PR103.
- First missing primitive: a timed **data track** given to `io.exporter` beside picture and sound. The spine says
  an exporter "takes picture and sound together"; caption data has no stated route other than burn-in or sidecar.

### C18 · Audio effects and instruments · covered
- Source: https://www.izotope.com/en/learn/hidden-audio-repair-features-rx (excerpt, 15 Dec 2026).
- Cases: PR077–PR081, AE090.
- Shape: `audio.effect`, `audio.instrument`, `note.effect`, live-audio rules (D109, D120).

### C19 · Spectral repair · missing
- Source: https://s3.amazonaws.com/izotopedownloads/docs/rx9/en/spectral-repair/index.html (excerpt, 15 Dec 2026):
  the artist selects a time-frequency region with lasso, brush or harmonic tools; repair interpolates from a
  surrounding region; some modes cap a selection at four seconds.
- Cases: none.
- First missing primitive: a **time-frequency selection** as a host selection kind, consumed by an offline audio
  processor that reads context outside the selection and returns a replacement region.

### C20 · Loudness measurement and normalisation · missing
- Sources: https://helpx.adobe.com/premiere-pro/using/old-loudness-radar.html and
  https://helpx.adobe.com/audition/using/match-loudness.html (excerpts, 15 Dec 2026): ITU BS.1770 measurement,
  EBU R128 target −23 LUFS ±0.5, true peak −1 dB; forum reports that clip auto-match fails on short clips.
- Cases: none (PR080 equalises and compresses dialogue; it does not integrate programme loudness).
- First missing primitive: **an analyser over the final mixed programme** whose result feeds back a correction or
  a compliance report. Brief B4.

### C21 · Audio-driven animation · covered
- Source: https://help.maxon.net/rg/en-us/Content/html/04-Sound-Keys-overview.html (excerpt, 15 Dec 2026).
- Cases: AE017, PR011.
- Shape: `sound` window binding in a plan, `job` writing keys, control outputs on processors.

### C22 · Multicam and sync · covered
- Source: https://helpx.adobe.com/premiere-pro/using/create-multi-camera-source-sequence.html with a practitioner
  guide (excerpts, 15 Dec 2026): sync by timecode or waveform; timecode drifts a frame or two.
- Cases: PR015, PR018.
- Shape: `job` over audio with `document.edit`. Gap kept visible: drift correction across a long take changes
  clip speed, which meets C13's ramp limit.

### C23 · Review, approval and collaboration panels · out of policy (local subset: missing)
- Source: https://support.frame.io/en/articles/255191-import-comments-into-premiere (excerpt, 15 Dec 2026):
  reviewer comments arrive as timeline markers bound to the linked sequence.
- Cases: none locally; PR095–PR097 are blocked cloud integrations.
- Local subset: import a reviewer's notes file as markers, export a review rendition with burned notes, and open a
  colleague's project without their plugins. That last step is the first missing primitive: **what a placement
  shows and renders on a machine that lacks the package** (deeper question Q5).

### C24 · Asset browsers and stock libraries · out of policy (local subset: covered)
- Source: https://blog.frame.io/2019/03/11/premiere-pro-essential-graphics-panel/ (excerpt, 15 Dec 2026).
- Cases: AE084–AE086, AE089 (blocked), AE090, PR020–PR023, PR074, PR089–PR093 (blocked), PC115, PC122.
- Shape: `asset.source`, `ui.panel`, `asset.*`. Remote catalogues need networking.

### C25 · Render queue, farm and watch-folder tools · shallow (farm: out of policy)
- Source: https://helpx.adobe.com/after-effects/using/automated-rendering-network-rendering.html (excerpt,
  15 Dec 2026): a command-line renderer renders a saved queue with no interface; render-only installs share work.
- Cases: AE096, AE098 (blocked), AE099, PR002, PR102.
- First missing primitive: **consent and grants for a headless render** of a document that holds placements.
  Grants are per entry, app and profile with a trusted prompt; a no-interface render has no prompt.

### C26 · Hardware control surfaces and tablets · out of policy (tablet input: covered)
- Source: https://helpx.adobe.com/photoshop/kb/tablet-support-faq-photoshop.html (excerpt, 15 Dec 2026).
- Cases: PC093–PC095 (host-only), PR008, PC068.
- `devices` and `device.script` are reserved. Pressure and tilt reach brushes through the host pointer stream.

### C27 · Brushes, patterns, styles and presets as content · covered
- Source: https://community.wacom.com/en-cl/complete-guide-to-photoshop-brushes-pt-3 (excerpt, 15 Dec 2026):
  brushes are tuned presets whose dynamics map pen pressure, tilt and rotation to shape and flow.
- Cases: PC063–PC065, PC069, PC115, AE076–AE080.
- Shape: `asset.brush`, `asset.pattern`, `asset.preset`, `asset.palette`, `asset.gradient`.

### C28 · Actions, batch and droplet automation · shallow
- Source: https://www.slrlounge.com/photoshop-tips-how-and-why-to-use-droplets/ (excerpt, 15 Dec 2026): files
  dropped on a droplet icon run an action even before the editor is open.
- Cases: PC019, PC057, PC062, PC083, PC118, PC121, PR001, AE082.
- Shape: `command`, `asset.macro`, replay rules. First missing primitive: an **entry point outside a running
  editor** (same headless consent problem as C25).

### C29 · Print, proofing and prepress · shallow
- Source: https://docs.krita.org/Soft_Proofing and Photoshop forum threads on proof setup and gamut warning
  (excerpts, 15 Dec 2026): proof against an output profile; the gamut warning is judged weak by practitioners.
- Cases: PC002, PC009, PC013, PC030, PC066.
- First missing primitive: an **output intent** (profile and rendering intent) a plugin can read or be proofed
  through, and spot channels as named planes (spine names spot planes as a layout; nothing proofs them).

### C30 · Accessibility checks · missing
- Sources: https://en.wikipedia.org/wiki/Harding_test and
  https://www.ofcom.org.uk/__data/assets/pdf_file/0021/16248/gn_flash.pdf (excerpts, 15 Dec 2026): broadcast
  delivery requires a flash and pattern analysis under ITU-R BT.1702; failed content is re-edited.
- Cases: none. AE100 checks spelling and solos, not the rendered picture.
- Shape: `hook.check` answers allow, warn or block, but reads the document, not rendered output. Brief B4.

### C31 · Stereoscopic, 360 and immersive video · shallow
- Sources: https://www.adobe.com/learn/after-effects/web/add-immersive-effects-360-vr-video and
  https://www.adobe.com/learn/premiere-pro/web/immersive-effects-stereoscopic-footage (excerpts, 15 Dec 2026): an
  ordinary blur shows a seam at the back of an equirectangular frame; stereo is set per clip as over/under.
- Cases: PR045, PR049, PC028.
- First missing primitive: **projection-aware edges and views**. D13a's `Edge` is `Require`, `RepeatBoundary` or
  `Transparent`; there is no wrap, and no port carries two eye views. Small fix candidate, not a brief.

### C32 · Generative and model-driven tools · covered (service routes: out of policy)
- Source: https://helpx.adobe.com/photoshop/using/generative-fill.html (excerpt, 15 Dec 2026): variations shown in
  the properties panel; result lands on a new layer; variations enlarge the file until deleted.
- Cases: AE013–AE015, AE044–AE046, PC001, PC007, PC039, PR075, PR076; PC097, PC098 blocked.
- Shape: agreed merge M3 (sealed choices, one adoption), `asset.model`, `craft-nn-1`. Pending D13c. Note the
  reference keeps *unadopted variations in the saved file*; M3 discards them. Deeper question Q8.

### C33 · Interchange and conform (own family) · shallow
- Source: https://community.adobe.com/announcements-732/now-released-otio-import-and-export-311699 and a bug thread
  on misread speed changes (excerpts, 15 Dec 2026).
- Cases: AE064, AE088 (blocked), PR082.
- D04 §2 refuses silently lossy interchange writes and offers to bake. First missing primitive: a **placement
  descriptor another tool can read** (entry id, version, parameters) so a round trip can reattach rather than bake.

### C34 · Provenance and content credentials (own family) · missing
- Source: https://helpx.adobe.com/creative-cloud/help/content-credentials.html (excerpt, 15 Dec 2026): tamper-evident
  provenance written at export, marking generative use; Adobe states automatic attachment for qualifying generative
  edits from August 2026.
- Cases: none.
- First missing primitive: an exporter-side **provenance manifest** that lists package digests and model digests
  of every placement and adoption that shaped the output. M3 already records model digest and seed at adoption.

**Text-based editing (checked, folded into C10/B1).** Source:
https://helpx.adobe.com/premiere-pro/using/text-based-editing.html and a 2026 forum bug titled "sequence
transcript becomes desynchronized after manual ripple deletes" (excerpts, 15 Dec 2026). Cases PR016, PR017,
PR076 and PR103 exercise it. The desync report is the cleanest public example of a stale derived artifact, and is
used in B1.

## 2. Six deep briefs, ranked

Rank weighs: families unlocked, whether the answer touches an irreversible choice (merge M1, the saved
placement record), harm if wrong, and uncertainty. Briefs do not overlap: B1 owns derived data over time, B2 owns
colour identity on ports, B3 owns placements on sources, B4 owns analysis of the final output, B5 owns channel
cardinality, B6 owns cross-host evaluation.

### B1 · Derived artifacts: analysis that outlives a request (rank 1)

- **Families unlocked:** C09, C10, C11, C13 (partly), C22, text-based editing; also PR011 beat grids.
- **Hardest public workflow outside the sample.** Camera solve: track a hand-held plate, delete bad points,
  re-solve, create a camera and a text layer on a selected ground plane, then trim the plate's head by twelve
  frames (tracking help C10). The sample has planar and point trackers, never a solve that creates native objects.
- **Combination the plan does not cover.** The solve's camera drives a plugin particle emitter (AE016-style)
  *and* a native text layer, and the plate also feeds a propagated roto matte (C11) used as the emitter's holdout.
  Three consumers, two of them native, share one analysis.
- **The artist's next action after the demo.** Trim or replace the plate; delete four more points; cancel a
  re-solve halfway; undo the deletion; send the project to a colleague. In the reference app, deleting points
  re-solves and the created camera follows. In the transcript case, a ripple delete desynchronises the transcript.
- **First missing primitive.** An addressable **artifact**: a value derived from named inputs (decoded source
  identity and range, parameters, user edits such as deleted points) with a state (valid, partial, stale,
  computing), an owner (document or cache), and consumers that include native objects. The spine has placement
  data (per placement, written by the same package's session entries) and host-checkpointed processor state (per
  placement, scoped to one render chain). Neither is shared across placements, keyed to source identity, or
  invalidated when a trim changes its input.
- **Easy solution that fails.** Run the solve as a `job` that commits camera keys and text layers in one undo
  group (spine §4 Job units). It demos well. It fails at the next action: after a trim the keys are silently
  offset by twelve frames; re-solving after deleting points must either duplicate the camera or overwrite the
  artist's hand edits to it; the roto matte and emitter have no way to learn the solve went stale.
- **Deciding observation.** Trim the plate's head by twelve frames after solving. Pass: every consumer (camera,
  text layer, emitter, roto holdout) shows a stale state on the placement or object, export preflight names it,
  and a re-solve updates the linked camera without touching a hand-keyed camera property. Fail: any frame renders
  with the old solve and no stale mark.
- **Owner:** domain architect (data model), with the EffectCraft and FilmCraft host designers as consumers.
- **Dependency:** merge M1 (placement record), D13a decoded identity (A2-O2), D04 placement states.
- **Expected new capability:** a fourth result kind beside render, change and sealed choice: a versioned, keyed,
  invalidatable artifact that placements and native objects reference by id.
- **Exit test:** the trim fixture above, plus: cancel mid-solve leaves the previous artifact valid; undo of point
  deletion restores the earlier artifact without recomputation; reopen without the package shows the artifact as
  frozen data and the consumers still render from it (or refuse, as declared).

### B2 · Colour encoding identity and view transforms (rank 2)

- **Families unlocked:** C05, C06, C14 (depth units), C29, and every raster family by consequence.
- **Hardest public workflow outside the sample.** An OCIO/ACES-style project (C05 source): log camera footage
  with a per-item input space, a scene-linear working space, a display transform for the viewer, two outputs (a
  PQ master and an SDR deliverable) from the same composition.
- **Combination the plan does not cover.** A plugin glow that wants scene-linear values (AE029-style) and a film
  emulation that expects log or display-referred input (AE034/PR036-style) on the same layer, both under the
  project config, then rendered to the two outputs.
- **Next action after the demo.** Switch the project config or working space; reinterpret one clip's input space;
  move the composition into FilmCraft; open the same LUT-carrying package in PhotoCraft on a CMYK document.
- **First missing primitive.** A port's **encoding** (primaries, transfer function, scene or display reference,
  nominal white in nits) as part of its declared layout, and a host stage name for the view transform so an
  entry can ask to run before or after it. Merge F1-O1 negotiates channel semantics and alpha; nothing negotiates
  encoding. D04 and D13a quote only buffer sizes.
- **Easy solution that fails.** Convert everything to linear `rgba32f` in one fixed space before every entry. It
  looks right for a glow. It breaks film emulation and LUT entries authored against log or display values, makes
  PQ highlights above 1.0 ambiguous (is 1.0 100 or 203 nits?), and the same package gives different pixels in
  EffectCraft and PhotoCraft without either host being wrong.
- **Deciding observation.** One package with one LUT entry and one glow entry, run in two hosts and under two
  working spaces. With encodings declared, outputs after the same display transform match within a stated
  tolerance; without, they differ by more. Also: a PQ test pattern at 1,000 nits survives a pass-through entry.
- **Owner:** host designer pair (EffectCraft and PhotoCraft), with the shared-contracts GPU and memory designer.
- **Dependency:** merge F1-O1 (layout), M1 (whether encoding is pinned in the placement record).
- **Expected new capability:** entries that declare the encoding they need and get it, so the same algorithm is
  portable across hosts and projects; refusal with a reason when a conversion is lossy.
- **Exit test:** the two-host, two-space fixture; a refusal when a display-referred-only entry meets an HDR
  working space without a declared tone map; the placement record round-trips the encoding.

### B3 · Placements on sources: developers that every consumer must see (rank 3)

- **Families unlocked:** C04, part of C05 (input transforms), C13 (interpret-footage retimes), PR083.
- **Hardest public workflow outside the sample.** Photo: open a raw file as an embedded, re-developable source,
  retouch on layers above, then change white balance in the developer (C04 source). Video: a camera-raw clip whose
  ISO and white balance are edited once for the media and apply to every use of it, with proxies regenerated.
- **Combination the plan does not cover.** A raw developer plugin plus a live smart filter above it in PhotoCraft,
  and in FilmCraft the same developer plus three timeline occurrences of the clip, one in a nested sequence.
- **Next action after the demo.** Scrub the source monitor; open the clip's thumbnail grid; build proxies; export
  using proxies off; send the project to a colleague without the plugin; open on a slow laptop where proxies are
  the only playable route.
- **First missing primitive.** A placement attached to a **source item** (media or embedded original) rather than
  an occurrence, and a D04 disposition for it. D04 §2 assigns "source scope" to proxies, source monitor and
  thumbnails on the premise that the source is plugin-free. With a developer, source scope *is* plugin scope.
- **Easy solution that fails.** Insert the developer as the first effect on each occurrence. Each occurrence then
  carries its own copy of develop settings; edits drift between occurrences; proxies, thumbnails and the source
  monitor show the undeveloped image; a proxy export bakes the wrong colour.
- **Deciding observation.** Change one develop parameter once. Pass: the three occurrences, the nested sequence,
  the source monitor, thumbnails and regenerated proxies all change, and a proxy older than the change is marked
  stale rather than served. Fail: any one of them shows the old development.
- **Owner:** FilmCraft host designer (source and proxy pipeline), PhotoCraft host designer (embedded original).
- **Dependency:** B2 (a developer outputs an encoding), D04 consumer table, M1.
- **Expected new capability:** an `io.importer`-adjacent entry with editable, saved parameters bound to a source,
  feeding every consumer, and invalidating proxies and caches by package and parameter generation.
- **Exit test:** the one-change fixture above; reopen without the package shows the last frozen development
  (PhotoCraft) or a refused source with a named reason (FilmCraft), never the raw sensor image as if developed.

### B4 · Analysis of the final output: loudness, light level, flashes (rank 4)

- **Families unlocked:** C06 (light-level metadata), C17 (caption reading-rate checks), C20, C30, C34 (provenance
  is written at the same point).
- **Hardest public workflow outside the sample.** Broadcast delivery: a programme must meet a loudness target
  (C20 source), pass a flash and pattern analysis (C30 source), and carry HDR light-level metadata (C06 source).
- **Combination the plan does not cover.** A plugin strobe or glitch effect (AE047/AE049-style) placed on a clip,
  plus a plugin dialogue cleaner (PR077-style) on its audio, then a plugin analyser that must judge what was
  *actually written*: the post-effect picture and the post-effect mix.
- **Next action after the demo.** The check fails at two timecodes. The artist jumps to them, lowers the strobe
  rate, re-checks only that range, then exports; or cancels a long check halfway; or exports to two formats.
- **First missing primitive.** An entry that **consumes the exporter's own final stream** (decoded identity per
  D13a A2-O2) and returns findings with timecodes, a correction (gain), or metadata the same writer embeds.
  `hook.check` runs before an irreversible action against the document; it never sees rendered pixels.
  `io.exporter` `chain` filters staged bytes, which are encoded, not analysable pictures.
- **Easy solution that fails.** A `hook.check` before export that renders the timeline itself at preview quality.
  It doubles render time and analyses a different picture from the one written: draft quality, a cached preview
  (D04 notes FilmCraft serves render previews by content hash) or the direct GPU byte branch.
- **Deciding observation.** A fixture with a plugin strobe that only reaches the threshold at full quality. Pass:
  the analyser flags exactly the frames the writer encoded, at full quality, and the light-level values match an
  independent decode of the written file. Fail: preview-quality analysis passes the file.
- **Owner:** gap resolver (where in the export pipeline this hooks), with the FilmCraft host designer.
- **Dependency:** D13e (actual decoded identity), D04 consumer table, B2 for light levels.
- **Expected new capability:** a qualified analyser seat on the export route that observes the encoded picture and
  mix once, can write metadata into the same output, and can block finalisation.
- **Exit test:** the strobe fixture; a loudness fixture where the analysis result matches an independent
  measurement of the written file within 0.1 LU; cancel during analysis leaves no finalised output.

### B5 · Channel cardinality: AOVs, id mattes and deep samples (rank 5)

- **Families unlocked:** C07 (depth contribution), C15, C29 (spot channels), parts of C11.
- **Hardest public workflow outside the sample.** A CG render arrives as a multichannel EXR with many render
  passes, id-matte channels and a deep companion file; the compositor rebuilds the beauty from passes, isolates
  an object by clicking it, and holds out a 2D element against the deep CG (C15 sources).
- **Combination the plan does not cover.** A plugin particle system (`draw@1` with depth) held out by deep CG,
  with an id-matte pick made in the viewer through `interact@1`, then layered EXR export (D04's `isolate` route).
- **Next action after the demo.** Pick a second id; swap in a re-rendered EXR with different pass names; change
  the plugin's emission; export layered EXR; open in PhotoCraft to retouch one pass.
- **First missing primitive.** A port whose layout is a **named channel set read from the source** (not only
  extra outputs of a plugin), and a **deep plane** with a variable number of samples per pixel. Id-matte channels
  also need a no-filter rule: rank and coverage pairs break under resampling or premultiplication.
- **Easy solution that fails.** Split each pass into its own RGBA layer at import. The demo works for a beauty
  rebuild. Id-matte channels get filtered by layer transforms and lose exactness; a re-render with renamed passes
  breaks every link; deep data cannot be expressed at all; memory grows by layer bookkeeping, not data.
- **Deciding observation.** Transform the EXR layer by a subpixel offset, then extract an id matte through an
  entry. Pass: matte equals an independent decode of the offset source with the stated sampling rule. Also: one
  deep holdout fixture against a flat reference rendered with the element inside the CG.
- **Owner:** domain architect (wire layout), with the EffectCraft host designer.
- **Dependency:** B2 (passes have mixed encodings: depth and ids are not colour), merge F1-O1, D04 memory section.
- **Expected new capability:** declared channel sets and deep planes on ports, with memory accounting per channel.
- **Exit test:** the subpixel id fixture; the deep holdout fixture; a refusal naming the missing pass when a
  re-render drops a channel a placement reads.

### B6 · Cross-host evaluation: templates made in one editor, used in another (rank 6)

- **Families unlocked:** C02, C24 (local template libraries), parts of C17 and C33.
- **Hardest public workflow outside the sample.** A designer builds a lower third in the compositor and publishes
  some of its controls; an editor uses it in the timeline editor and drives forty versions from a CSV (C02
  sources).
- **Combination the plan does not cover.** The template contains a plugin glow and a per-character text animator
  (`motion.modifier`), and the editor's sequence is later handed to a colleague (C23).
- **Next action after the demo.** Fix a spelling in row 17; change the brand colour in the template and expect all
  forty uses to update; the colleague opens the sequence without the glow package; export.
- **First missing primitive.** A **document fragment with published controls** that a different host can
  evaluate (EffectCraft's renderer inside FilmCraft) or a declared frozen rendition per control set. The spine
  reserves `transfer`; `asset.template` has no evaluation contract across hosts.
- **Easy solution that fails.** Render each row to a movie and import forty clips. Every text fix becomes a
  re-render round trip; updating the template does not propagate; the colleague sees plausible old frames.
- **Deciding observation.** Change the template once. Pass: all forty uses in FilmCraft re-evaluate, or each one
  shows a stale state and preflight names it. Without the glow package, the colleague's export stops with the
  placement named (D04 rule), not a frozen older frame.
- **Owner:** host designer pair (EffectCraft and FilmCraft).
- **Dependency:** B1 (frozen renditions are artifacts), M1, ADR 0003 (cross-app scope).
- **Expected new capability:** a cross-host template contract, or an explicit decision that templates are
  host-local with frozen renditions only.
- **Exit test:** the one-change fixture above in two hosts, and the colleague fixture.

## 3. Challenge to an assumption both leads share

**The assumption.** Every plugin outcome is either a render for one consumer or a change adopted once into
document history. Fable: "two execution contexts, one data plane, one saved record" (D03-fable). Astra: "a typed
operation with checked inputs, an execution phase and an explicit result consumer", with `JobEnd` and
`offer_choices` as the only durable results (D03-astra §2). The joint contract: "two kinds of request, one life
cycle", where a render "goes to exactly the consumer on its ticket" and a change "is one host transaction and one
undo step" (D04 §1). M3 adds sealed choices, which are still adopted once into history.

**Why it is wrong for the hardest workflows.** Trackers, camera solves, roto propagation, fluid caches,
transcripts, beat grids, noise profiles and depth estimates produce a third thing: **data derived from named
inputs, read by several consumers, valid only while its inputs are unchanged, and partially recomputable**. The
public evidence is direct: a camera solve updates after points are deleted and native layers follow it (C10); a
frozen roto matte is cached, corrected and re-propagated over a span (C11); a fluid simulation cannot be scrubbed
freely, unlike a stateless field (C08, C09); a transcript desynchronises after a ripple delete (text-based
editing). Forced into "change", the data loses its link to inputs and goes silently stale after a trim (B1's easy
failure). Forced into "render", sequential solves would rerun per frame, which is not possible for a solve and
not affordable for a simulation. Placement data and checkpointed processor state are both per placement and keyed
to no source identity.

**What would change.** Add a third result kind (B1) before freezing the placement record (merge M1), because a
placement that references an artifact by id is a different saved shape from one that embeds keys. The latest safe
point is the same as M1's.

**Test that separates the views.** B1's trim fixture. Under the two-outcome model it either renders with offset
keys (no stale state anywhere) or forces a full re-solve on every edit. Under the three-outcome model consumers
show stale, and only the trimmed range is recomputed.

## 4. Ten deeper questions nobody in the packet has asked

Ranked by how much the answer could change the design.

1. **Is there a third result kind, and who stores it?** Document, sidecar or cache; size limits; whether a frozen
   artifact may substitute for its package on reopen. Touches M1 directly (B1).
2. **Is colour encoding part of a port's layout and of the placement record?** If a saved placement does not pin
   the encoding its parameters were tuned under, a project config change silently alters every look (B2).
3. **Can a placement attach to a source rather than an occurrence?** If yes, D04's "source scope" disposition is
   wrong for every consumer in that row and proxies become plugin output (B3).
4. **Does a port carry one picture or N named channels and deep samples?** A four-channel assumption in the wire
   layout is hard to remove after authors ship (B5).
5. **What does a colleague see when they open a project without the package?** The packet covers relaunch on the
   same machine. Collaboration is the common case for C02, C23 and C33. Decides whether frozen renditions are
   mandatory, and their size cost.
6. **Is a plugin render expected to be bit-identical across machines and devices?** Review, approval, shared
   caches and frozen-rendition validity all depend on it; D04 states tolerance only for checks.
7. **How is a document with placements rendered with no interface?** Command-line render and droplets (C25, C28)
   have no consent sheet; grants are per profile and prompt-based.
8. **Should unadopted generated variations persist in the saved file?** The reference keeps them until deleted
   (C32 source); M3 discards on close. A user who reopens to pick another variation loses work under M3.
9. **Who owns time for a timed stroke or element in a video host?** Paint with duration and clone source time
   (C12) and per-glyph clusters under complex shaping (C16) both need element identity that survives edits.
10. **Do 360 and stereo need topology on `Sample` and `Edge`?** A wrap edge and two-view ports are cheap now and
    awkward after D13a's enums freeze (C31).

## 5. What to move down to make room

Move **D13c (a real local generation pipeline: legally usable weights, operator coverage, peak memory)** below B1.
Its custody design is already agreed as M3; what remains is an evidence hunt that unlocks generation in PhotoCraft
only. B1 touches about ten families across all three hosts and the irreversible placement record (M1). D13d is
already moved down by the merge record and is not counted here.

## 6. Checkpoint

- **An author can express:** nothing new; this chapter proposes primitives and tests only.
- **Each editor must change (if B1–B6 are accepted):** EffectCraft links native objects to artifacts and accepts
  multichannel and deep sources; FilmCraft gains source placements, an analyser seat on export and template
  evaluation; PhotoCraft gains encoding-aware binding and a re-developable embedded source.
- **The user sees:** stale states on artifacts and their consumers, encoding refusals with reasons, findings with
  timecodes before an export finalises.
- **What can still go wrong:** the six briefs may collapse into fewer primitives (B1 and B3 both key on source
  identity); excerpts used as sources may misstate details; and covered verdicts are paper verdicts only.
