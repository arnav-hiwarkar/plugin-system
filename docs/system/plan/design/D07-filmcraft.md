# D07 · FilmCraft adapter and patch order

> **Integrator note (Fable, 15 December 2026).** Task H2, Sol 6.2 High. Recorded as delivered. All 175 repository-
> qualified citations resolve to existing files and line ranges at the pin (mechanical check). Fable read the decode
> fallback at `plugins-filmcraft/crates/codecs/src/gop.rs:1097` and it says what the chapter says. The speed-ramp gap
> and decoded identity (D13e) are **open with deciding experiments**. The author could not complete the old-pin
> comparison because one Git object was missing locally. An independent second-writer trace (RH2) is owed. Limits are
> tracked in the [register](LIMITS.md).

15 December 2026 · task H2 · draft, not reviewed. Inputs are plugins-home `919f5175d62d` (D01, D03 r2, D04 r1, D13a,
spine, compute and limits), Astra's A3 lead disposition, and FilmCraft `9a5b06ca4b9f` (old `05825bc05f5a`). Both HEADs
matched at entry. Home advanced during the review. FilmCraft citations use the unchanged app pin.

**Proposal.** Build one small, extensible, permissioned, Wasmtime-first SDK for original equivalents of the full range
of After Effects, Premiere Pro and Photoshop plugin workflows. Design the EC, FC and PC host changes together, with
typed ports that can carry into other Craft apps. Local discovery, consent and use. Store, catalogue, distribution and
guest networking are outside this run. The routes below are design proposals and source observations. All qualification
fixtures are prospective.

## 1 · Entry points

**Observation.** The dependency/registration inventory has no guest runtime. Settings reports that no plugins are
installed. The `script` commands are for native lined script documents. No legacy executable loader needs replacing
here. See `plugins-filmcraft/Cargo.toml:21`, `plugins-filmcraft/crates/engine/src/settings/schema.rs:578`,
`plugins-filmcraft/crates/engine/src/script_commands.rs:1`.

- **Raster clip and adjustment effect.** **Observation.** Effects panel enumerates native defs, `effects.apply` resolves
  and edits the stack. CPU evaluates the ordered working-image stack and its masks before Motion/Opacity. Adjustment
  clips process the backdrop. GPU plans have independent admission. See
  `plugins-filmcraft/crates/ui-egui/src/panels/effects.rs:107`, `plugins-filmcraft/crates/engine/src/commands.rs:3855`,
  `plugins-filmcraft/crates/render/src/lib.rs:354`, `plugins-filmcraft/crates/render/src/lib.rs:648`,
  `plugins-filmcraft/crates/render/src/mask.rs:189`, `plugins-filmcraft/crates/render/src/plan.rs:261`. **Proposal.**
  Merge app-native definitions and validated offers in the command/panel resolver. Classify stored placements before
  `def()`, masking, CPU plain/region/graphic shortcuts and GPU chain/adjustment/nest/multicam shortcuts. At the existing
  stack index invoke a fallible processor with the working premultiplied image, footprint and parameter clock. Host
  masks, Motion, opacity and blend retain ownership. Start with working-image CPU materialization and preserve native
  placement around it. Gate backdrop processing separately.
- **Video transition.** **Observation.** Definition lookup by kind, command addresses selected edge, native transition
  owns a span and two clip IDs. CPU mixes endpoints and GPU has its own planner branch. See
  `plugins-filmcraft/crates/project/src/vtransition.rs:465`, `plugins-filmcraft/crates/engine/src/commands.rs:2905`,
  `plugins-filmcraft/crates/project/src/track.rs:267`, `plugins-filmcraft/crates/render/src/lib.rs:263`,
  `plugins-filmcraft/crates/render/src/plan.rs:420`. **Proposal.** Same Effects discovery and timeline slot. Bind
  `FromTo` before native dispatch. Return one working layer with the existing track blend rule. Start on the CPU for
  these spans, and qualify a GPU implementation against it.
- **Generator.** **Observation.** File > New builds a `GeneratorSource`, persists `MediaRef::Generator`, and MediaPool
  opens it as a source. See `plugins-filmcraft/crates/engine/src/commands.rs:1334`,
  `plugins-filmcraft/crates/engine/src/commands.rs:1968`, `plugins-filmcraft/crates/engine/src/demo.rs:24`,
  `plugins-filmcraft/crates/engine/src/media_pool.rs:885`, `plugins-filmcraft/crates/media/src/generators.rs:95`.
  **Proposal.** Add a procedural item source variant with an item-owned placement and output contract. Register beside
  native generators. Bind a zero-input raster offer or an explicit audio offer with clocks, extent, color and author
  values. Occurrence overrides belong on the clip. Reopen metadata without running the generator. Source views of
  generated items use the driver.
- **Title / graphic.** **Observation.** `graphics.newText` adds a native graphic layer and `graphic_clip` evaluates
  text/shape specs. CPU and GPU both have shortcuts for tight or direct drawing. See
  `plugins-filmcraft/crates/engine/src/graphics.rs:101`, `plugins-filmcraft/crates/engine/src/graphics.rs:1027`,
  `plugins-filmcraft/crates/render/src/graphic_clip.rs:656`, `plugins-filmcraft/crates/render/src/lib.rs:619`,
  `plugins-filmcraft/crates/render/src/plan.rs:587`. **Proposal.** Insert a graphic content binding in the existing
  paint order. A pure text offer yields the agreed bounded declarative content for host layout, style, fonts and
  editing. A raster title has a separate truthful offer with host-painted parameters and alpha. Route both through
  graphic rendering before Motion and the clip stack. Admit caption conversion/templates only with preservation,
  including layer IDs.
- **Audio effect.** **Observation.** Audio clips enter through `effects.apply`. Mixer adds a track insert. Clip DSP has
  a mapping plus chain state. Mixer has pre/post inserts and topology. See
  `plugins-filmcraft/crates/engine/src/commands.rs:3875`, `plugins-filmcraft/crates/engine/src/mixer.rs:855`,
  `plugins-filmcraft/crates/render/src/audio_fx.rs:399`, `plugins-filmcraft/crates/render/src/mixer.rs:334`.
  **Proposal.** Extend both selectors and chain factories with the same admitted processor definition. Bind per
  clip/strip/Mix state in the existing schedule. Report layout, latency, block and realtime offer separately. See §6.
- **Export-side entry.** **Observation.** Native format/settings validation, a function-pointer encoder registry, a
  separate renderer registry and platform encoder installation already exist. See
  `plugins-filmcraft/crates/export/src/format.rs:597`, `plugins-filmcraft/crates/export/src/registry.rs:109`,
  `plugins-filmcraft/crates/export/src/registry.rs:174`, `plugins-filmcraft/crates/platform/src/lib.rs:90`.
  **Proposal.** Join export settings and job dispatch with a per-job typed offer and pinned instance. First let a
  processor transform declared video or PCM at a named stage relative to conversion and limiter. A later codec/sink
  entry receives bounded planes and produces validated packets or private output units for the broker. The same job owns
  queue, time/interleave, cancellation, mux and finalization. Keep native factory and GPU renderer privileges
  host-owned.

**Proposal (A3).** Engine/desktop composition root owns local enablement and a pinned kit binding service. Expose
narrow request/lease interfaces to render and export. An immutable snapshot captures occurrence path, native revision,
authority, consumer and output demand. Plan declares reads before resolution. Admit bounded probes separately, then seal
expanded graph, actual support and all transitive dependencies before run. Recheck at lookup, insertion, submission and
publication. Quarantine failed/revoked work until final reader or fence releases it. Fan-out settles each authorized
ticket separately. A queued snapshot can survive a live edit while its own dependencies and current grants remain
eligible. Record diagnostics per occurrence, evaluation and route. A stale authorized preview is visibly historical.
Analysis, adoption and delivery require fresh results.

## 2 · Consumer dispositions and stale-result fixtures

**Observation.** `Target::Item` is a routing label. For a sequence `render_item` calls `render_seq`. Raw media goes
through its source provider and SDR decode. This corrects D01 and D04. Within a source sequence the descendant
placements run once. The enclosing timeline clip's treatments belong to its own Program occurrence. See
`plugins-filmcraft/crates/render/src/lib.rs:878`, `plugins-filmcraft/crates/ui-egui/src/frames.rs:1688`.

**Proposal.** Each row names the actual handoff and a discriminating fixture. “Driver” means the result or
derived edit needs a settled ticket. “Source scope” excludes the enclosing occurrence. “Frozen” requires
explicit adoption with matching provenance and authority. “Refuse” keeps the affected route unavailable.

- **Program CPU/GPU/live and resident uploads · driver.** Frame jobs publish pixels or a plan and the monitor starts
  from a keyed target. Verify again at texture acquisition/submission. A previously displayed frame does not satisfy a
  later consumer. Warm the bare-media path, add a +green effect and revoke while a GPU result waits. The old frame may
  be historical only, and the revoked result may never appear as current.
  `plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:62`, `plugins-filmcraft/crates/ui-egui/src/frames.rs:1525`.
- **Source monitor · raw source scope, nested or generated driver.** Open the same raw take and nested cut in turn.
  Change an internal key and an outer effect independently. The cut updates once for the internal key. The raw take
  ignores both. Revoke with the Source texture warm. `plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:613`.
- **Trim A/B monitors · same split.** The nearby frame and existing texture fallbacks have their own eligibility
  checks. Trim two instances of the same nested source at different times. Delay the right-side render and revoke its
  dependency. The reusable left/old texture cannot be labeled as the right fresh sample.
  `plugins-filmcraft/crates/ui-egui/src/panels/trim_monitor.rs:50`.
- **Bin / icon view · same split.** Warm a nested thumbnail, evict its decoded buffer while retaining the uploaded
  texture, change a descendant grant with the same project revision, and reopen the bin. Require the correct output or a
  badge, while raw thumbnails keep their valid source key.
  `plugins-filmcraft/crates/ui-egui/src/panels/project_views.rs:381`,
  `plugins-filmcraft/crates/ui-egui/src/app/textures.rs:74`.
- **Timeline tiles · same split, explicit multicam choice.** Native `tile_frame` can unwrap an angle to the inner
  item's source, skipping that angle occurrence and its transition. Preserve explicitly labeled source tiles first. A
  tile advertised as an angle preview must use the isolated angle driver. Use a nest repeated twice, an angle with an
  inner effect, and a head trim across a cut. Reuse neither the old head nor another camera's rendered tile at the new
  committed trim. `plugins-filmcraft/crates/ui-egui/src/panels/timeline/clips.rs:245`.
- **Source still · same split, full resolution. Program still and CLI still · driver.** Save a source still for a
  nested cut with an unavailable inner effect and one for raw media beside it. Only the raw still may write. Compare
  revived nested output at 8/16 bit and the Program/CLI output against their selected profiles.
  `plugins-filmcraft/crates/engine/src/keyboard.rs:657`, `plugins-filmcraft/apps/filmcraft-cli/src/main.rs:598`.
- **Multicam grid and angle thumbnails · driver.** The isolated angle renders a track and includes its effects.
  Identity includes selected track, time, page/scale, audio independence and nested path. Move or revoke the effect in
  just one of two angles backed by the same take. The warm grid and Edit Cameras thumbnail change only that angle.
  `plugins-filmcraft/crates/render/src/multicam.rs:73`, `plugins-filmcraft/crates/render/src/multicam.rs:129`,
  `plugins-filmcraft/crates/ui-egui/src/panels/multicam.rs:317`.
- **Apply Match · two driver children and one edit.** Current = selected clip with the grade being solved disabled,
  including other effects and placement up to the native pre-opacity sink. Reference = sequence working render. Keep
  separate effective-stack snapshots even at the same revision. Change the reference's guest gain after capture. Neither
  the stale reference nor the regular Program cache can produce an undo step.
  `plugins-filmcraft/crates/engine/src/color.rs:517`, `plugins-filmcraft/crates/render/src/lib.rs:808`.
- **SDR and HDR scopes · driver.** SDR uses the small Program RGBA8 job. HDR Rec.2100 PQ independently renders working
  pixels. Check conversion and the signal worker/cache as well as frame cache. Toggle SDR/PQ with an HDR highlight
  sentinel and revoke while a signal is in flight. Suppress stale signal even if its PQ bit matches the UI.
  `plugins-filmcraft/crates/ui-egui/src/panels/scopes.rs:82`, `plugins-filmcraft/crates/engine/src/scopes.rs:33`.
- **Rendered video/audio preview · driver at write and hit.** Video disk cache hits before planning with captions added
  live. Audio float WAV can replace a live segment on stereo playback. Add dependency closure and actual-sample coverage
  to each cached segment. Check opened file and decoded result as well as index. Warm both hits, update an approved
  digest or revoke without a timeline edit, and reject both files or regenerate through the driver. A disposable preview
  may carry status and never masquerade as an adopted bake. `plugins-filmcraft/crates/ui-egui/src/frames.rs:1620`,
  `plugins-filmcraft/crates/engine/src/previews.rs:418`, `plugins-filmcraft/crates/engine/src/previews.rs:529`,
  `plugins-filmcraft/crates/engine/src/previews.rs:704`, `plugins-filmcraft/crates/engine/src/previews.rs:751`,
  `plugins-filmcraft/crates/render/src/preview.rs:307`.
- **Proxy creation/attachment · source scope for ordinary media, refuse live procedural item bakes initially.**
  Existing creation renders a synthetic source sequence. Select a different actual rendition upstream and preserve its
  identity through proxy resize/audio fallback. Attach a proxy with distinguishable labels. Program draft can use its
  own approved rendition, final uses original. Do not use a processed sequence preview as a clip proxy. An explicit
  adopted render is frozen media and its live transforms must be de-duplicated in a transaction.
  `plugins-filmcraft/crates/engine/src/proxies.rs:141`, `plugins-filmcraft/crates/engine/src/media_pool.rs:1190`,
  `plugins-filmcraft/crates/engine/src/media_pool.rs:1491`.
- **Movie/file sets · CPU and qualified GPU-float drivers, direct GPU bytes refuse for any reachable binding or
  export-side entry until qualified.** CPU fallback must still evaluate or refuse. Test a baked-in marker and sidecar,
  revoke after frame processing but before encoder submission or broker commit. Publish neither partial movie nor
  sidecar. GIF and numbered frames have separate sinks. Check decoded end artifacts for the marker.
  `plugins-filmcraft/crates/export/src/pipeline.rs:288`, `plugins-filmcraft/crates/export/src/run.rs:241`,
  `plugins-filmcraft/crates/export/src/job.rs:796`, `plugins-filmcraft/crates/engine/src/export_tools.rs:565`.
- **Audio playback, scrub and export · sequence driver, raw Source audio/waveform source scope.** A held buffered block
  becomes ineligible on revoke. Scrub a nested audio sequence with a delayed impulse, compare against playback and WAV
  at the same sample coordinate, and switch to the raw source. The clip waveform still depicts source content, and the
  raw Source bypasses occurrence DSP by definition. `plugins-filmcraft/crates/ui-egui/src/audio.rs:46`,
  `plugins-filmcraft/crates/ui-egui/src/source_playback.rs:63`,
  `plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:230`,
  `plugins-filmcraft/crates/export/src/audio_out.rs:219`.
- **Analysis · driver for processed clip signal, source scope for native raw mask tracking.** A guest changes a clip's
  level. Classification/normalization must read the new processed signal or refuse its derived change. Moving a clip
  effect does not change a raw tracking input. Relink during tracking and reject adoption of the old track, even if its
  metadata matches. `plugins-filmcraft/crates/engine/src/essential_sound.rs:289`,
  `plugins-filmcraft/crates/engine/src/masks.rs:668`.
- **Interchange, project subsets and saved state · structural.** An explicit bake may adopt a qualified rendition and
  then export it frozen. Section 7 defines refusal/preservation at the structural handoff.

## 3 · Transitions

**Observation.** `sequence.applyVideoTransition` finds track, cut and chronological endpoint IDs (one can be absent),
clamps by clip spans, aligns and snaps. Resizing/dragging follow `bounds` and `set_span`. This checks edit geometry
only. Normal clip trim already uses media start, end and reverse-aware head/tail limits. Factor this editorial support
calculation into the shared transition binder, then validate against the actual presentation index. See
`plugins-filmcraft/crates/edit/src/lib.rs:740`, `plugins-filmcraft/crates/edit/src/lib.rs:773` and
`plugins-filmcraft/crates/edit/src/lib.rs:801`. Insertion replaces overlapping transitions with equal `from` or `to`.
Other overlaps can survive. Cut-follow and orphan pruning can move or remove a binding. CPU and GPU video choose the
first covering transition in track order. Audio iterates and each mix replaces its covered samples over dry audio. See
`plugins-filmcraft/crates/engine/src/commands.rs:5599`, `plugins-filmcraft/crates/edit/src/transitions.rs:11`,
`plugins-filmcraft/crates/edit/src/transitions.rs:120`, `plugins-filmcraft/crates/edit/src/transitions.rs:167`,
`plugins-filmcraft/crates/edit/src/lib.rs:194`, `plugins-filmcraft/crates/edit/src/lib.rs:215`,
`plugins-filmcraft/crates/edit/src/lib.rs:1387`, `plugins-filmcraft/crates/render/src/lib.rs:263`,
`plugins-filmcraft/crates/render/src/plan.rs:420`, `plugins-filmcraft/crates/render/src/audio.rs:114`.

**Observation.** CPU renders each enabled endpoint at sequence time even outside its clip span, with its effects,
placement and opacity. An adjustment endpoint uses the lower canvas. None or failed image becomes transparent.
`apply_timed` swaps A/B, inverts progress and the Flicker pattern clock. GPU explicitly swaps/inverts for GPU
transitions. The symmetric dip/dissolve shortcuts omit the reversal and use layer opacity. Cross dissolve's GPU over
equals the CPU mix on the stated opaque-A condition. Shader input is already transformed by the planner. Audio extends a
clone into handles with reverse-aware `source_in` shift and capped read speed. Remixed clips do not extend. One-sided
multicam audio fades follow active pieces. Audio's gain calls ignore `Transition.reverse`. Set/reset can change the flag
without changing chronological clip IDs, and the track sorts by span start. See
`plugins-filmcraft/crates/engine/src/commands.rs:5494`, `plugins-filmcraft/crates/engine/src/commands.rs:5539`,
`plugins-filmcraft/crates/project/src/track.rs:400`. Clip playback reverse is a separate map. See
`plugins-filmcraft/crates/render/src/lib.rs:268`, `plugins-filmcraft/crates/render/src/transitions.rs:44`,
`plugins-filmcraft/crates/render/src/plan.rs:451`, `plugins-filmcraft/crates/render/src/plan.rs:468`,
`plugins-filmcraft/crates/gpu/src/transition.rs:46`, `plugins-filmcraft/crates/render/src/audio.rs:124`,
`plugins-filmcraft/crates/render/src/audio.rs:160`, `plugins-filmcraft/crates/render/src/audio.rs:176`,
`plugins-filmcraft/crates/project/src/track.rs:359`.

**Proposal.** After track selection, validate exact half-open span, legal pre/post handles and authoritative endpoint
presence. Resolve native effects, masks, timing, placement and opacity on isolated working planes at that same sequence
time. Bind `FromTo { from: outgoing, to: incoming, progress: exact elapsed/span, direction }` before `apply_timed`. Keep
ports chronological. For a reversed plugin the entry sees direction once. The host performs neither a swap nor `1-p`.
Native CPU/GPU retain their existing transforms solely in native dispatch. Use exact membership and endpoint checks
before float projection. Bind a true single-sided void as transparent only when the slot accepts it. Distinguish
disabled endpoint policy, legal boundary repeat, pending decode and missing authority. Refuse unsupported
overlap/backdrop ownership or missing handle before dispatch. The plugin owns one result on that track. Only an explicit
editorial operation can alter duration or sound. Revalidate handle support after trim/ripple, relink, retime and angle
edits.

**Proposal · deciding fixture.** Put asymmetric, semi-transparent labeled sources above a third colored track. At 1/4
forward and reverse require two unequal spatial patterns but unchanged chronological input names. Check center/start/end
and one-sided cuts, just before/at the exclusive end, short handle with black frame ID, nonadjacent relink and two
different cuts with overlapping spans. Re-run CPU, GPU plan and decoded movie. A double reversal repeats the forward
pattern. A layer-over substitution changes the alpha sentinel. A missing handle cannot appear as a legal fade. Keep
video and audio reversal controls separately qualified.

## 4 · Five temporal bases and the ramp gap

**Observation.** `source_time_at` explicitly ignores remap keys. A hold returns its media tick. `effect_time_at` uses
the moving clock during an unfiltered hold, or the held tick with Hold Filters. `moving_source_time_at` multiplies by
absolute constant speed, then mirrors around the out boundary and subtracts one native tick for reverse. Picture
selection for reverse additionally floors to nominal media frame. The parameter clock is distinct. Native interpolation
can return the leading frame when a later decode fails. Nested images use that occurrence's source time, selected angle
or child sequence with its captions. `time_remap.speed` exists as an intrinsic. See
`plugins-filmcraft/crates/project/src/track.rs:193`, `plugins-filmcraft/crates/project/src/effect.rs:409`,
`plugins-filmcraft/crates/render/src/lib.rs:726`, `plugins-filmcraft/crates/render/src/lib.rs:744`,
`plugins-filmcraft/crates/render/src/lib.rs:771`, `plugins-filmcraft/crates/render/src/lib.rs:830`,
`plugins-filmcraft/crates/render/src/plan.rs:532`.

- **Current.** **Inference.** Usual native render through current source time, nominal reverse floor, hold and optional
  blend/flow. Key time stays as above. A nested input is its child picture. Animated speed acts as the constant speed.
  **Proposal.** Resolve the same qualified native support as the actual stack. Exact identities and interpolation
  weights must reach the evaluated image. Resolve a child on its own clock through the captured nest path.
- **LocalFrame(k).** **Inference.** Approximation: `ItemEnv::frame` adds seconds at the parent sequence and re-renders
  base. Reuses the old timecode and skips earlier temporal nodes. Moving under reverse walks earlier pictures. A hold
  can show the same source with different prefixes. See `plugins-filmcraft/crates/render/src/vfx.rs:122`. **Proposal.**
  Advance k frames on the containing sequence's rate, preserving phase. Re-evaluate timecode, prefix, masks and
  parameter clock there. Resolve child times for each parent sample.
- **SourceOrdinal(k).** **Inference.** No common indexed ordinal API. Nominal-frame arithmetic misidentifies
  variable-rate and repeated held pictures. A nested composite has no unique decoded-media ordinal. See
  `plugins-filmcraft/crates/media/src/lib.rs:264`. **Proposal.** Resolve containing picture at the mapped source
  instant, then k steps in increasing presentation order. Reverse keeps ordinal sign. Zero is a single picture even if
  Current blends. Holds keep the same center. Refuse composite-as-decoded ordinal.
- **SourceTime(t).** **Inference.** Can request a displayed source frame by time, with no strict common bracket
  contract. See `plugins-filmcraft/crates/codecs/src/mp4.rs:559`, `plugins-filmcraft/crates/codecs/src/gop.rs:1097`.
  **Proposal.** Absolute authoritative source clock, exact hit or strict rational bracket. No second retime, including
  under hold or reverse. Offer a separately declared upstream sequence time if the wire and authority identify that
  port. Withhold strict decoded brackets for a composite.
- **Anchor(t).** **Inference.** A time seek can return a nearest or first picture. That fails exactness. See
  `plugins-filmcraft/crates/codecs/src/mp4.rs:559`, `plugins-filmcraft/crates/codecs/src/gop.rs:1097`. **Proposal.**
  Exact admitted source picture with proof. No interpolation. No assumption that a nest has an underlying picture for
  this clock.

**Proposal · smallest sound change.** First offer constant-speed indexed Frame Sampling for media and local prefix
requests over a declared non-temporal prefix. Refuse an animated ramp, unsupported stage or missing proof before
execution. Add exact picture leases and eliminate nominal reverse snapping for qualified indexed media. Expose `Source`
as decoded/managed source, `BeforePlacement` as the exact stack prefix, and distinctly define `Masked` and `PeerContent`
before offering them. FilmCraft's effect mask blends an effected image against its input, and opacity masks and Motion
happen later. A source read cannot become a masked peer pixel merely because it is off-time. Source bases initially bind
Source only: frozen source time can map to several animation states. `plugins-filmcraft/crates/render/src/mask.rs:189`,
`plugins-filmcraft/crates/render/src/lib.rs:659`.

**Proposal · general native change.** Compile one revisioned piecewise integral of admitted speed keys anchored to the
editorial source-in and placement start, with a declared interpolation and extent. Constrain first profile to finite
nonnegative speed magnitude, exact constant/linear segments, separate reverse orientation and a hold override. For
displacement S(u), forward uses in+S(u), reverse in+S(duration)-S(u) at the prior representable tick or exact open upper
edge, and hold fixes source while the effect clock can keep moving. Preserve key coordinates, integral origin and phase
when split/trim/ripple. Compile newly edited ranges with explicit handle extensions. Use the map in source out,
transition handles, audio span/resampling, trim, thumbnail mapping, CPU/GPU render and export. Validate project
migration/defaults for authored dormant keys before activating them. Use a prefix DAG by occurrence path, stack index
and exact time. Keep the native time and clock identity through D53 projection. Reject cycles, unavailable stages and
excessive reach before execution. Carry ordered contributor identities/weights into the cache and refuse invalid
interpolation. Existing audio span start plus fixed-speed processing also needs replacement. See
`plugins-filmcraft/crates/project/src/track.rs:219`, `plugins-filmcraft/crates/render/src/audio.rs:407`,
`plugins-filmcraft/crates/ui-egui/src/panels/timeline/clips.rs:245`.

**Inference and verdict · FC-TIME.** Ramp gap is **open with deciding experiment**. No implementation or parity
credit. Run D13a's reverse 2× VFR fixture: at 120 ms, containing-sequence offsets give `[355,315,205,155,75]`, source
ordinals give `[100,155,205,255,315]`. At a nominal 25 fps, 320 ms−ε floors to 280 ms in the old reverse adaptation
and can return 255 instead of 315. Add the earlier maximum echo, freeze at 205 with both filter-hold choices, then
nest twice with different clocks. Add a 25 fps linear ramp from 1× to 3× over 400 ms. At 200 ms the integral is 300
ms, constant 1× reads 200 ms and instant-speed multiplication reads 400 ms. Assert trim/split invariance, reverse, A/V
labels and export in cold, warm and shuffled order. The general map and prefix experiment decides the remaining
editable key/interpolation scope.

## 5 · D13e-FC · decoded picture to accepted writer plane

**Observation · trace.** Use original MP4, stream presentation labels 100, 155 and 205 ms and a request at 160 ms
after applying the edit offset. MP4 converts native ticks to track units and finds a sample in presentation order,
including shortened-track lookup. GOP selects the sample, seeks to decode from a sync point and submits sample PTS,
collecting reordered output. MP4 can normalize near-grid PTS. Capture unmodified timestamps before that rewrite and
record which lookup policy produced the native presentation. See `plugins-filmcraft/crates/codecs/src/mp4.rs:915`.
Decoder output is stored by `DecodedFrame.pts`. The cache can return the nearest earlier frame if the exact picture is
unavailable. `Taken` carries the PTS internally, but the media interface returns only an Arc and optional turns.
`VideoFrame.pts` is informational. VideoToolbox associates returned buffers with submitted `frame_refcon` and ignores
callback time/duration in this adapter. See `plugins-filmcraft/crates/codecs/src/mp4.rs:486`,
`plugins-filmcraft/crates/codecs/src/mp4.rs:548`, `plugins-filmcraft/crates/codecs/src/gop.rs:182`,
`plugins-filmcraft/crates/codecs/src/gop.rs:894`, `plugins-filmcraft/crates/codecs/src/gop.rs:970`,
`plugins-filmcraft/crates/codecs/src/gop.rs:1092`, `plugins-filmcraft/crates/codecs/src/gop.rs:1147`,
`plugins-filmcraft/crates/media/src/lib.rs:264`, `plugins-filmcraft/crates/frame/src/lib.rs:128`,
`plugins-filmcraft/crates/platform/src/videotoolbox.rs:121`,
`plugins-filmcraft/crates/platform/src/videotoolbox.rs:316`.

**Observation · continuation.** CPU may download and even re-decode on device readback failure. GPU passes a resident
or unturned frame to the plan with a recovery closure. The pool can supply a different proxy at the same requested time,
or an offline slate. Animated images have a separate frame-start/index cache. Export selects private originals. Output
tick is on the output rate. Either branch can turn a working image into a byte or float plane. The direct branch accepts
shape/byte length and skips `finish`. The EncoderFrame has plane references and output index. That index cannot identify
which source picture the effect or encoder saw. See `plugins-filmcraft/crates/codecs/src/gop.rs:781`,
`plugins-filmcraft/crates/render/src/plan.rs:604`, `plugins-filmcraft/crates/render/src/plan.rs:683`,
`plugins-filmcraft/crates/engine/src/media_pool.rs:1190`, `plugins-filmcraft/crates/engine/src/media_pool.rs:1373`,
`plugins-filmcraft/crates/engine/src/media_pool.rs:1491`, `plugins-filmcraft/crates/media/src/animated.rs:271`,
`plugins-filmcraft/crates/media/src/animated.rs:363`, `plugins-filmcraft/crates/engine/src/export_tools.rs:568`,
`plugins-filmcraft/crates/export/src/pipeline.rs:288`, `plugins-filmcraft/crates/export/src/job.rs:796`.

**Proposal.** Expose immutable per-rendition presentation index and strict decode at the media boundary. Reuse demux
presentation order. Preserve raw timescale, edits, duration, sample/decode ID, ordinal and gap/ambiguity. Bind source
generation, stream, decoder config and actual returned sample/callback token to the same immutable allocation. For
D13a's content identity, bind a trustworthy immutable source revision + sample identity. If that source identity cannot
be proved, require an immutable snapshot or a verified content digest before offering that route. A canonical pixel-hash
profile may hash CPU planes during their normal write. A metadata-only GPU receipt is a lineage proof within the trusted
decode backend, with a separate adversarial qualification for its token-to-surface association. Reject duplicate PTS
without sufficient decoder identity, wrong fallback, draft-as-final, stale relink, and proxy-as-original. Ordinary
pending and damaged decode produce explicit input errors. A fallback decode must reacquire the exact named sample and
its receipt.

**Proposal.** Move receipt and plane together at every crop, rotation, proxy resize, blend, prefix, preview, readback,
conversion and limit step. Keep bounded lineage IDs attached to the immutable allocation/view. Check the receipt at the
actual `EncoderFrame` borrow and each still/GIF/audio sink, record consumption only on successful accept, and reconcile
complete coverage with the output-set broker before handoff. Stage all outputs together and use one atomic directory
publication or a recoverable commit manifest. Refuse sinks that cannot provide grouped commit semantics. Encoder
lookahead, two-pass, cancellation and GPU retirement keep distinct attempt and output identities. A native prepare-ahead
borrow needs the same precheck and identity as encode, since it can stage converted pixels. See
`plugins-filmcraft/crates/export/src/job.rs:125`. A qualified direct-byte route must produce the same required receipt
at its early return and surviving writer. It stays gated until that qualifies.

**Proposal · calculated cost ledger.** If the demux table lacks a usable inverse map, a u32 ordinal → sample map is
4N bytes, with an optional 4N reverse map when N fits. Building an already ordered index is O(N). A fresh generic sort
is O(N log N). A complete 32 B/index row with two i64 times and compact sample/ordinal and flags costs 3.30 MiB per
one hour at 30 fps, per rendition, versus 0.412 MiB for a one-way u32 map. Bound and reserve indexing and charge
original and proxy independently. A hypothetical 64 B identity handle per picture is 320 B for five. Arc/lease
metadata adds zero pixel copies and zero second decodes on a qualified success. A CPU-backed pixel hash adds up to one
full scan when unfused. For 4K, one NV12 8-bit download is 11.87 MiB before padding, RGBA8 31.64 MiB and RGBA32F
126.56 MiB. Avoid receipt-only GPU downloads. Five working inputs + output cost 759.375 MiB at 32F or 379.6875 MiB at
16F. Four 256² interior/8 px halo guest worker sets add 26.578 MiB at 32F. Distinct runner staging adds another 26.578
MiB. Add decoder/reference surfaces, GOP cache and retiring fences to actual simultaneous backing. Release on last
read/fence/writer consumption. Default fresh GPU allocation of 256 MiB and cumulative 268,435,456 reads are
independent gates. The direct 5×3×3 UHD gather's 373,248,000 visits already fails. See A3 and limits §§3–6.

**Inference and verdict · FC-IDENTITY / A2-O2.** **Open with deciding experiment.** Today the chain cannot prove the
writer got sample 155. A qualified backend can in principle carry the right allocation and receipt from one decode. Seed
an earlier 100 ms frame with the same geometry. Reject it when issued by GOP fallback and when substituted downstream
after a valid 155 decode, including the warm preview and direct-byte branch. Inject the same 155 timestamp from a
distinguishable proxy and reject it on original-media export. Verify decoded file labels and compare decode counts on
warm, cold, reordered, device-loss and B-frame cases. A trusted backend that cannot reliably associate a returned
surface with a sample remains ineligible.

## 6 · Audio

**Observation.** Desktop Program playback normally mixes ahead: 1024 frames per worker block, 0.2 s target lead, one
block primed synchronously, callback drains and silences underruns. CPAL requests the hardware pref when supported
(default 512 samples) and actual periods can differ. Scrub can run mix directly in callback. Native strip automation
uses 64-sample blocks. Clip DSP uses 256. Separate intrinsic clip gains use 64. Reverse transport stages a
forward-rendered 32,768-frame window. See `plugins-filmcraft/crates/ui-egui/src/app/playback.rs:192`,
`plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:18`, `plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:126`,
`plugins-filmcraft/apps/filmcraft/src/audio.rs:380`, `plugins-filmcraft/crates/engine/src/settings/prefs.rs:191`,
`plugins-filmcraft/crates/ui-egui/src/audio.rs:52`, `plugins-filmcraft/crates/render/src/mixer.rs:62`,
`plugins-filmcraft/crates/render/src/audio_fx.rs:357`, `plugins-filmcraft/crates/render/src/audio.rs:252`,
`plugins-filmcraft/crates/ui-egui/src/shuttle.rs:59`.

**Observation.** Clip processing sums latency and prerolls. Mixer state computes route maxima, per-route delay and
total graph latency. UI reports `latencySamples`. The native graph can return silence for a refused state. Offline
`AudioOut` calls the same render mixer, can reuse a mix store during loudness passes, and chunking ranges from
video-aligned pulls to one-second audio-only chunks. See `plugins-filmcraft/crates/render/src/audio_fx.rs:404`,
`plugins-filmcraft/crates/render/src/mixer.rs:567`, `plugins-filmcraft/crates/render/src/mixer.rs:623`,
`plugins-filmcraft/crates/render/src/mixer.rs:928`, `plugins-filmcraft/crates/engine/src/mixer.rs:725`,
`plugins-filmcraft/crates/export/src/audio_out.rs:219`, `plugins-filmcraft/crates/export/src/run.rs:168`.

**Proposal.** Bind an armed instance with canonical planar layout/channel order, rate, absolute sample clock, bounded
resident state, fixed latency, finite output, reset/seek and declared preroll and tail. Route in existing clip then
track/submix/Mix graph with real delay compensation, separate live and offline state and absolute 16-sample SDK control
knots. Keep latency, buffering, and per-placement compute distinct. 512/48 kHz ≈ 10.67 ms, 1024/48 kHz ≈ 21.33 ms of
audio. The advisory contract uses the measured device period, never the worker block or ring lead as the callback
budget. Count summed elapsed, record p99 and overload separately. Enforce SDK stop and trap containment using the longer
of two periods and 20 ms, and scope bypass and reporting to the defined trap policy. A slip of wall-clock time alone
does not bypass. Keep SDK traps visible in preview, with only an explicit authored bypass eligible for final output. Key
live chain state by occurrence, consumer, grant, graph structure and next sample. No callback guest run, allocation,
file/IPC wait or new graph construction. Prime off the UI thread, tag ring blocks with graph/authority generation, and
gate read without locks. Drop invalid blocks with an explicit audible/visible state. Unqualified scrub gets marked
silence or a separately authorized exact rendition. Hardware already in flight cannot be recalled.

**Proposal · parity fixture.** Test an impulse delay and decaying tail through an insert, a send and a dry track with
compensation. Compare shuffled/live pulls, 128/512/1024 device periods, seeks and proxied/true-source A/V separately,
and WAV plus movie audio with mix-store reuse and gain/limiter controls matched. Start with frozen automation, then
change a grant with queued PCM and inject a trap. Expect explicit placement failure, bounded retirement and no
successful export of a silent substitute. Withhold realtime audio for dynamic/unbounded latency, unknown layouts, live
external I/O, unbounded history and an unqualified signed runner/scrub route.

## 7 · F-01 and F-42 · all relevant persistence boundaries

- **F-01 · preferences and session. Observation.** The preferences v3 load migrates, sanitizes and deserializes a typed
  preferences document. Save atomically serializes it. Session's project identity, revision and document epoch are
  runtime state. The optional stabilizer-analysis precedent explicitly drops data in older builds on resave.
  `plugins-filmcraft/crates/engine/src/settings.rs:49`, `plugins-filmcraft/crates/engine/src/settings/schema.rs:755`,
  `plugins-filmcraft/crates/engine/src/autosave.rs:472`, `plugins-filmcraft/crates/engine/src/autosave.rs:561`,
  `plugins-filmcraft/crates/engine/src/lib.rs:624`, `plugins-filmcraft/crates/project/src/effect.rs:129`. **Proposal.**
  Profile activation stores grants by exact package/entry separately from project records and ephemeral session state.
  Preference migration can leave a placement unresolved but cannot erase it or grant it. Use a native required
  schema/feature boundary for durable placements. Fixture: migrate v1/v2/v3 preferences with a project unopened, compare
  its bytes, then open a same-version injected optional placement with a prior reader and save. That demonstrates the
  loss. Upgraded envelope must refuse old writable open.
- **F-42 · FCP7 XML and FCPXML. Observation.** Both dispatch into the shared timeline writer through FilmCraft's
  conversion. Known native effects have reference-sign normalization. Conversion enumerates extension fields. A linked
  file can supply audio but still show an offline video slate. A strict video port must refuse that slate. See
  `plugins-filmcraft/crates/engine/src/interchange.rs:160`. Do not infer supported semantics from the older local writer
  files. See `plugins-filmcraft/crates/interchange/src/lib.rs:582`,
  `plugins-filmcraft/crates/interchange/src/timeline_model.rs:55`,
  `plugins-filmcraft/crates/interchange/src/timeline_model.rs:972`,
  `plugins-filmcraft/crates/interchange/src/timeline_model.rs:1313`,
  `plugins-filmcraft/crates/interchange/src/timeline_model.rs:1327`. **Proposal.** Preflight both before native
  normalization or any side-file write. Export only qualified explicit bake or a lossless target. Fixture: asymmetric
  reverse transition plus opaque clip effect in a nested sequence in each dialect. Refuse stripped data or a
  native-shaped substitute. A qualified bake reproduces pixels and declares lost editability.
- **F-42 · EDL and per-track EDL. Observation.** Clip effects are detected by standard effect lookup. Unknown
  transition types have a dissolve path with an effect-name comment. Import can resolve unknown names to native
  defaults. `plugins-filmcraft/crates/interchange/src/edl.rs:585`,
  `plugins-filmcraft/crates/interchange/src/edl.rs:867`, `plugins-filmcraft/crates/interchange/src/lib.rs:606`,
  `plugins-filmcraft/crates/interchange/src/common.rs:699`. **Proposal.** Preflight both entry points before any
  per-track write. Fixture: a custom asymmetric wipe on only the last track with EFFECT NAME enabled. The prior track
  files and fake dissolve must never be delivered.
- **F-42 · OTIO. Observation.** `to_effect` explicitly lists current extensions. Shared track/sequence model converts
  clip/transition and track fields separately. The adapter rewrites legacy output metadata.
  `plugins-filmcraft/crates/interchange/src/timeline_model.rs:55`,
  `plugins-filmcraft/crates/interchange/src/timeline_model.rs:260`,
  `plugins-filmcraft/crates/interchange/src/timeline_model.rs:934`. **Proposal.** Refuse general interoperable lossless
  placement export. A separately qualified FilmCraft-only OTIO extension would need a version+blob+dependency round trip
  and a read-only refusal in old consumers. Fixture: unknown disabled record with an opaque payload, a mixer entry and a
  nested port reference. A same-editor round trip that only preserves the named effect or its enabled bit fails.
- **F-42 · native selection project. Observation.** Selection closure follows item, track source, multicam/merged and
  subclip references, then prunes a project clone and encodes a native file.
  `plugins-filmcraft/crates/engine/src/project_tools.rs:764`,
  `plugins-filmcraft/crates/engine/src/project_tools.rs:804`,
  `plugins-filmcraft/crates/engine/src/project_tools.rs:830`,
  `plugins-filmcraft/crates/engine/src/project_tools.rs:851`. **Proposal.** Extend the closure with typed port
  references and content-addressed blobs. Refuse when a required dependency cannot be mapped. Fixture: select a bin with
  a nested sequence whose disabled entry references media outside the bin. Reopen on a profile without the package and
  verify dependency closure, opaque bytes and original pin, then enable and render once.
- **F-42 · ancillary. Observation.** AAF/OMF have separate engine exporters. ALE is a log export. Native Save As
  Template also encodes a project. See `plugins-filmcraft/crates/engine/src/aaf_omf.rs:411`,
  `plugins-filmcraft/crates/engine/src/aaf_omf.rs:444`, `plugins-filmcraft/crates/engine/src/project_tools.rs:873`,
  `plugins-filmcraft/crates/engine/src/project_tools.rs:680`. **Proposal.** Catch unknown insert before AAF/OMF emit
  media or timeline. ALE may emit source metadata with that scope declared. Template carries native closure or refuses.
  Fixture: only the audio submix bears a processor. AAF/OMF cannot claim processed audio, ALE still emits source
  metadata, template reopens unresolved.

## 8 · Placement persistence and editor operations

**Observation.** Native `EffectInstance` is typed serde with a string ID, values/keys and masks. Native format records
are serialized through the shared project envelope. Its future-schema rejection has a source test. Folder save rebuilds
or upgrades records. Autosave publishes a checkpoint and recovery entry. `edit_sequence`, Undo/Redo and paste already
have normal session entry points with fresh pasted IDs and transition remapping. See
`plugins-filmcraft/crates/project/src/effect.rs:129`, `plugins-filmcraft/crates/format/src/lib.rs:101`,
`plugins-filmcraft/crates/format/src/lib.rs:676`, `plugins-filmcraft/crates/format/src/project_folder/editor.rs:201`,
`plugins-filmcraft/crates/engine/src/autosave.rs:733`, `plugins-filmcraft/crates/engine/src/lib.rs:1493`,
`plugins-filmcraft/crates/engine/src/lib.rs:1542`, `plugins-filmcraft/crates/engine/src/commands.rs:4998`.

**Proposal.** One versioned record with scoped owner and stable placement ID, entry/slot revision, exact package
implementation pin, schema and canonical typed values/keyframes, opaque bytes, typed dependencies, and authored enabled
state. Use existing clip/adjustment stack, transition record, procedural source/graphic layer, audio insert and export
preset/job settings as owners. Persistent identity excludes short-lived authority and plans. A nested runtime path
distinguishes two uses of the same stored occurrence. Affects clip splitting, import, nests and paste: remap owner and
in-scope references atomically. Allocate fresh placement IDs for copied occurrences. Retain exact package/state/keys. An
orphaned external port becomes explicit unresolved status or refuses copy as configured, never rebinds by coincident ID.
Discourage `serde(default)` as the sole version gate. Current readers preserve unknown slot/layout values and the
original bounded envelope bytes. Require a higher minimum reader contract everywhere that can rewrite them. If the
installed shared format, folder or recovery path accepts and rewrites a new record lossily, keep durable writes private
until all blocking readers are gated.

**Proposal.** Missing pin on reopen yields a named placeholder, recoverable edits and final-output refusal. Saved
authored bypass is an intentional edit with undo. Profile disable/revoke is current policy and blocks affected live
output regardless of undo. Automatic lookup requires the saved digest. Upgrade checks a separate digest's approval,
migrates privately, validates, and commits once. Undo restores original pin/state. Authorization remains independently
current. Retry transient failures on reopen. Fixture: private save, auto-save crash and recover, folder checkpoint,
older writer refusal, missing-digest reopen/save, disable during output, undo/redo migration and cross-sequence paste.
Compare opaque payload byte-for-byte every time and verify only adopted frozen media remains renderable after plugin
removal.

## 9 · Native patches with useful intermediate checks

**Proposal.** Land in this dependency order. Named paths are under FilmCraft. Each check uses a real application route.
Earlier increments can land with private fixtures and explicit refusal at all other affected routes.

- **P0 · Native discovery/status and safe unopened records.** `Cargo.toml`, `crates/engine/src/lib.rs`,
  `crates/engine/src/settings/{schema,prefs}.rs`, `crates/engine/src/commands.rs`,
  `crates/ui-egui/src/panels/effects.rs`, `crates/project/src/{effect,track}.rs`. Kit owns validation, consent and
  isolated runtime. Import a local test package as off, with unknown entries described without running them. Enable
  exact digest and inspect offer. A registry mock misses new-session, missing-digest and grant-revision UI paths.
- **P1 · Native raster dispatch and dry refusal.** `crates/render/src/{lib,mask,plan,vfx}.rs`, `crates/gpu/src/lib.rs`,
  `crates/ui-egui/src/{frames,app/textures}.rs`. Adapter builds working-plane lease and calls one evaluator. In a
  private project, add a masked animated sentinel to plain footage, graphic and nest. Ordinary Program CPU/GPU images
  agree. A stack-only mock misses adjustment handling, direct source textures, tight graphics and guarded texture reuse.
- **P2 · Native sinks + tickets.** `crates/render/src/{lib,multicam,preview}.rs`,
  `crates/ui-egui/src/panels/{monitor,trim_monitor,project_views,multicam,scopes}.rs`,
  `crates/ui-egui/src/panels/timeline/clips.rs`,
  `crates/engine/src/{color,scopes,keyboard,previews,proxies,export_tools}.rs`,
  `crates/export/src/{pipeline,job,run,output}.rs`. Run §2 fixtures including raw/nested Source, Apply Match, scopes
  and preflight. A mock misses early disk hits, independent PQ, GIF and CLI still, sidecar first-write and queued
  frozen export.
- **P3 · Chronological endpoints and strict handles.** `crates/project/src/{track,vtransition}.rs`,
  `crates/edit/src/{lib,transitions}.rs`, `crates/engine/src/commands.rs`,
  `crates/render/src/{lib,plan,transitions}.rs`. Adapter supplies chronological pair and direction. Reverse asymmetric
  translucent cut after trimming a handle. CPU and accepted export agree. A guest-call-only mock misses opacity
  shortcut, overlap and cut-follow.
- **P4 · Temporal/index v1, then ramps.** `crates/project/src/{effect,track}.rs`, `crates/media/src/{lib,animated}.rs`,
  `crates/codecs/src/{mp4,gop,video}.rs`, `crates/frame/src/lib.rs`, `crates/platform/src/videotoolbox.rs`,
  `crates/engine/src/media_pool.rs`, `crates/render/src/{lib,plan,vfx,audio}.rs`, `crates/export/src/{pipeline,job}.rs`.
  Reject deliberately substituted sample in the true writer and show five labeled samples for the qualified profile.
  Then pass the ramp integral and split experiment. A mock misses coarse timescales, proxy substitution, delayed decoder
  output and device-loss re-decode. Keep direct bytes gated until its own sink proof.
- **P5 · Generator and title binding.** `crates/project/src/{item,graphic}.rs`,
  `crates/engine/src/{commands,media_pool,graphics,graphic_templates}.rs`,
  `crates/render/src/{lib,graphic_clip,plan}.rs`. Reopen a time-varying generator and a styled title, edit native
  controls, compare Source/Program/final including transparency and fallback font. A mock misses source reopening,
  graphic vector shortcut and native text layout.
- **P6 · Audio offline then desktop live.** `crates/render/src/{audio,audio_fx,mixer}.rs`,
  `crates/engine/src/{mixer,previews,essential_sound}.rs`,
  `crates/ui-egui/src/{audio,play_ahead,source_playback,scrub,shuttle}.rs`, `apps/filmcraft/src/audio.rs`,
  `crates/export/src/{audio_out,mix_store,run}.rs`. Compare delayed impulse and tail in WAV, Mix and seek. Revoke a
  buffered signal on real transport. Mock per-block DSP misses prefill, compensation, loudness replay and live callback
  behavior.
- **P7 · Preservation and guarded durable writes.**
  `crates/format/src/{lib,project_folder/editor,project_folder/revisions}.rs`,
  `crates/engine/src/{commands,autosave,folder_edit,project_tools,project_import,interchange,aaf_omf}.rs`,
  `crates/interchange/src/{lib,timeline_model,edl}.rs` and shared format pin if required. Execute §7–8 fixture before
  first durable write. A serializer-only mock misses old application resave, cross-sequence paste, backup rotation, XML
  conversion and EDL sibling files.
- **P8 · Export entry admission and output custody.** `crates/export/src/{registry,format,job,run,output,pipeline}.rs`,
  `crates/engine/src/export_tools.rs`, `crates/ui-egui/src/panels/export_mode/settings.rs`,
  `apps/filmcraft-cli/src/main.rs`. In the real queue, run a bounded writer or postprocessor to a host-managed
  multi-file destination. Revoke at final commit, then retry. Compare decoded output to sentinel and ensure no dangling
  sidecar. A factory mock misses packet consumption, mux EOF, device fallback and grouped finalization.

## 10 · Withheld claims and remaining loss

**Proposal.** This register gives the original claim, first failing step and cause, remedy/phase, deciding test and
loss while withheld. Native features earn no plugin credit.

- **FC-ENTRY · one package works on all FC execution routes.** Unknown IDs filtered or approximated before binding.
  Host change. §1. P0–P2, P5–P6 registry and dispatch. Actual installed package in each owner and sink. Until then
  preview or export can only refuse.
- **FC-CACHE · any displayed/derived result is fresh.** Unticketed texture, early preview, analysis or signal hit. Host
  change. §2. P2 coverage and eligibility on actual consumer. Revocation at each cache handoff. Historical preview
  status remains a display option only.
- **FC-CUT · any cut, handle and backdrop.** Span validation only covers clip geometry. Overlap and adjustment
  ownership differ. Host change. §3. P3 real handles and explicit backdrop/overlap profile. Asymmetric alpha fixture
  plus absent-versus-undecoded endpoint. Some overlaps and backdrop transitions stay unavailable.
- **FC-TIME · ramp, freeze, reverse, nested prefix parity.** Intrinsic key has no integral. Old temporal prefix drops
  nodes. Host change. §4. P4 indexed constant-speed subset then shared ramp map and transitive dependencies. Five
  labels and A/V integral, trim/split/hold parity. No speed ramp or unsupported prefix until qualified.
- **FC-PEER · arbitrary source-time masked or processed read.** No unique inverse presentation instant under hold. FC
  masking has distinct stages. SDK operation and host change. §4. P4 declared projection or a stage-specific port as a
  later profile. Off-time held red sentinel with animated masks: distinct raw, masked and peer. Source-only reads remain
  valid.
- **FC-IDENTITY · exact VFR, proxy and bytes-to-writer.** Decode can choose an earlier output. Writer lacks compatible
  evidence. Host change and backend missing information. §5. P4 exact index/lease, qualify each decoder and route.
  Wrong picture with matching shape and proxy PTS. Zero proof-only re-decodes on successful route. Unqualified
  decoders/direct byte path withheld.
- **FC-GPU · full-resolution motion-dependent 5-frame filter.** Cumulative read cap and admission before dispatch. SDK
  operation and hardware. §5. D13f exact reuse/multipass or admitted equivalent CPU/host primitive. Matched pixel
  equivalence and full memory/visit ledger. Lower quality or hidden tiling resets earn no parity.
- **FC-AUDIO · arbitrary sound effect under device deadline.** Native audio state only, callback scrub and unproven
  runner latency. Host change and hardware. §6. P6 fixed latency, off-callback admission, separate offline and live
  qualifications. Impulses, compensated tails, measured periods and revoked ring data. Interactive scrub and unbounded
  latency can stay unavailable.
- **FC-FILES · live edit survives every writer and old reader.** Old serde fields can be discarded, EDL/XML can
  substitute, subset closure lacks explicit plugin ports. Host change and external dependency. §7–8. P7 required
  reader contract and structural preflight. Prior-reader, native subset and format round trips. General interchange
  remains baked or refused.
- **FC-OUT · arbitrary export codec, sidecar or delivery integration.** Existing output APIs accept host factory
  outputs. No guest broker contract. SDK operation/host change. External network is policy. Codec rights can be
  licensing. §1, §2. P8 private validated packets/outputs and per-codec clearance. Local-only. True mux and output-set
  commit under cancel or bad packet. Unlicensed codecs and upload/social/review integrations remain outside this offer.
- **FC-MAC · signed Wasmtime execution at target latency.** The entitlements allow microphone input and lack
  code-generation exceptions. Hardware/runtime qualification and signing policy.
  `plugins-filmcraft/packaging/macos/entitlements.plist:3`. D13b compare separately entitled runner (preferred,
  unmeasured), audited in-process compiled route and in-process interpreter. Signed hardened app and runner measured
  through planning, tiled work, audio and cancellation. No signed-runtime or near-native claim yet.
- **FC-EXT · local parity for arbitrary native/device/network workflow.** No raw device, executable, arbitrary native
  buffer/ABI or guest-network port. Policy, SDK operation or external dependency. See FC-MAC and FC-OUT. Later bounded
  host services with dedicated contracts and qualified local models/assets where feasible. Recreate the original
  workflow with confined services and a real sink. Remote-only features, native binaries and unlicensed dependencies
  remain excluded.

**Observation · pin comparison.** The old pin carries the same `track.rs` blob and the same direct branch entry line.
The current settings schema, shared timeline adapter and transition dispatcher have different blobs. The local FCP7 and
OTIO files disappear in the diff. Current entry points go through the shared adapter. The broad comparison hit one
missing promised old blob. Targeted comparisons succeeded.
