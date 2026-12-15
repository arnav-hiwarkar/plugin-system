# D17 · Capability audit of revision 919f517

> **Integrator note (Fable, 15 December 2026).** Task CA1, Sol 6.2 High, independent of both leads. Recorded as
> delivered. No workflow earned measured or installed-host credit. Its ranked limits L-001 to L-015 are now the head
> of the [limits register](LIMITS.md). Fable's response to the three claims it says to withdraw is recorded there;
> Astra's vote is owed.

15 December 2026 · task CA1 · frozen plugins-home revision `919f5175d62d` and verified host HEADs
EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb` ·
independent audit, not a lead position.

## Verdict and evidence key

| Editor | Unavailable | Partial | Expressible on paper | Measured in isolation | Proven in an installed host |
|---|---:|---:|---:|---:|---:|
| EffectCraft | 2 | 2 | 2 | 0 | 0 |
| FilmCraft | 1 | 3 | 2 | 0 | 0 |
| PhotoCraft | 1 | 2 | 3 | 0 | 0 |
| Total | 4 | 7 | 7 | 0 | 0 |

Paper requires a sufficient author contract for the stated scope, conditionally on a new adapter and the relevant
offer. Partial means a meaningful part is expressible but a required author or consumer contract is missing.
Unavailable means the design explicitly withholds the required mode or supplies no legal path to the central result.
A finding can have independent native evidence at any grade. The grade applies to the whole original plugin workflow.

Home HEAD was `66db6e5300b1` at verification. All design reads used the named Git object. No software ran.
EC, FC and PC qualify repository-relative source citations below. SDK, Spine, Compute and Limits refer to
`docs/system/{sdk,00-spine,compute,limits}.md`. D03, D04, D13a, D01 and case IDs refer to `docs/system/plan/design/`.
The case table has no advanced or edge labels. Its baseline column has 20 blocked, 4 host-only, 133 paper,
3 paper+converted and 140 partial rows. I use its difficult workflows and label my added variants. No grade
was inherited from the TSV or design leads.

A caller sketch names documented operations with omitted Rust boilerplate. A bracketed gap identifies the first
missing call or semantic. D13a's `TemporalHost` methods belong to the editor, not the guest. A `Need` sketch
describes what an amended plan must emit. The amendment gives its shape but supplies no new guest method signature
that maps all five bases, all stages and explicit edges. This matters for authors and generated bindings.

**Shared activation and persistence check.** Proposed activation is static descriptor → app slot offer → user enable
and scoped grant. Visual evaluation follows capture, plan, reserve, run, check and publish. Opening a document
must preserve the pin without running guest code. Native controls below locate the continuation after each first
break. They supply evidence of host behavior only. [SDK §§3.1, 3.6; Spine §§3, 9; D04 §§1–2.]

- **EC.** Legacy loader executes descriptor calls and rejects layer parameters (`crates/plugin/src/wasm.rs:121–145`).
  Registration leaks a native CPU-only spec (`crates/effects/src/plugin.rs:504–526`). Dispatch can return unchanged
  pixels and clear another placement's error (`crates/effects/src/plugin.rs:706–733`). Native file open/save
  `crates/engine/src/cmd/file.rs:42,113` persists the project. Export can skip existing output on file existence
  (`crates/export/src/lib.rs:388`). Use a nonidentity effect, two occurrences with one trap, and a stale output file.
- **FC.** `effects.apply` resolves a native definition before attaching an instance
  (`crates/engine/src/commands.rs:3855–3875`). `EffectInstance` and native format encode/decode preserve native edit
  data (`crates/project/src/effect.rs:130`, `crates/format/src/lib.rs:103–120`). An id that survives serialization
  can still be skipped by the CPU or GPU stack (`crates/render/src/lib.rs:673`, `crates/render/src/plan.rs:270`).
  Native blur is a positive route control. A valid unknown id must fail delivery visibly after reopen.
- **PC.** Legacy install/run are `crates/engine-core/src/cmd/plugin_cmds.rs:181,309`. RUN resolves current registry
  by string id and invokes a pixel or smart-filter path (`100–153`). Native format saves the stack and optional
  pixel cache (`crates/format/src/convert.rs:178–197,584–607`). An absent legacy package and a trap both reach
  pass-through on re-evaluation (`plugin_cmds.rs:164–169`, `smart_cmds/rendering.rs:242–255`,
  relative to `crates/engine-core/src/cmd/`). The warning predicate checks the command registry
  at `rendering.rs:695–700`.
  Since `plugin.run` is itself registered, that predicate does not identify its missing package. This contradicts
  D01's missing-filter attribution for this route. Test unknown command, absent package, trap and identity separately.

## EffectCraft · six workflows

### EC1 · Peer cutout with effects and masks (AE010 variant) · Partial

- **Author.** `.effect("peer_cut", E)`, with a layer `NodeRef`, progress and `Req<Layers>`.
  `Raster::plan(cx, &Source, g)` reads `g.read(inputs.source)` and `Layers::layer(g, &peer, LayerStage::Composited)`
  and passes them to `g.mix`. Current peer content fits the bounded use. An off-time isolation check needs
  `Need(peer, LocalFrame(-1), PeerContent, Require, ...)`, plus separate Source and Masked diagnostic reads.
- **First break.** SDK §5.1.5 returns an Image from the layer operation and the old temporal helpers take Input.
  D03 X1 and D13a name the staged port but do not give the author its binding/read API. EC legacy Wasm refuses
  layer parameters before plan (`crates/plugin/src/wasm.rs:141`). Native `RenderHost::layer_input` uses
  comp time plus a layer-time delta off-time and reduces source/mask to a Boolean
  (`crates/effects/src/plugin.rs:665–676`). `FxHost::layer_at` returns the masked prefix for that peer at
  `crates/render/src/fx_host.rs:170–195`. Current native content is available via `:70–96`.
- **After the break.** Bind an exact peer stage in the saved effect-owning occurrence. Separately authorize it
  after reopen. Refuse unsatisfied strict reads before delivery. A transformed, opacity-weighted scene endpoint
  is a different request from peer effect space. **Lift.** SDK operation + host change. Author-visible typed peer
  input carrying stage, occurrence and sample. Define stretch projection and include these in the writer receipt.
- **Fixtures.** SDK §9 tiling and D13a EC's hidden-red test can pass if raw is special-cased and PeerContent aliases
  Masked. Assert three different sentinels for raw, masked and effected states, across two stretched nested instances.
  Move only the peer's comp placement and require the peer-content result to retain its defined local meaning.
  Change only the peer mask or effect during a warm request and check the decoded saved/reopened output.
  [Adobe's artist-facing layer controls, accessed 15 December 2026][ae-layer].

### EC2 · Look-behind expression gain (AE081 workflow extension) · Expressible on paper

- **Author.** `.effect("lead_lag", E)`, animatable scalar gain and `Req<Temporal>`. In
  `Raster::plan(cx, &Source, g)`, get `cx.params()` and `cx.params_at(time)` (SDK §4.4).
  Pass their difference as `g.kernel("gain").input(...).args(&delta).run()` to `g.output`.
  Scope the look-behind to the bounded parameter clock, at a supplied SDK Time inside the occurrence.
- **First break.** EC's old Wasm renderer gets the current flattened parameters and at most two pictures
  (`crates/plugin/src/wasm.rs:206–258,338–347`). It never supplies the offset parameter snapshot.
  The native renderer does resolve it (`crates/render/src/fx_host.rs:126–153`). Its exact single-property
  path exists because rounding across stretch can read the wrong Hold key.
- **After the break.** Bind the host-authored lane and expression, evaluate both samples, preserve the expression
  and pin on save, restore inertly, and run the same expression evaluation for final render or refuse.
  **Lift.** Host change. Deliver immutable bounded parameter snapshots and their dependencies to plans. Replace or
  specify the legacy f64 projection for a supported exact clock. Distinct native instants that alias must refuse.
- **Fixtures.** SDK §9's deterministic/finite image checks and Compute §15.14's animated-field check can accept
  reading current parameters twice on a static fixture. Test opposite signed differences at two times and a
  fractional-stretch Hold discontinuity one native tick apart. Change an expression dependency without editing
  the gain lane. Require keyed, expression-driven and pure constant controls, with the latter yielding zero delta.

### EC3 · A dock panel stages an expression edit (AE077) · Expressible on paper

- **Author.** `.panel("pose", Panel::default)`. `View::ui(ui, cx)` watches `Topic::Selection`.
  Preview button calls `cx.stage(label, |tx| tx.motion()?.set_expression(target, plan))`. Apply and Cancel
  call `commit_pending()` and `cancel_pending()` on their own user events (SDK §§5.12, 7.4, 7.7).
- **First break.** `crates/ui-egui/src/panels.rs:266–304` dispatches native panels and ScriptUI ids. It has no
  package View mount or access-tagged transaction consumer. `crates/engine/src/cmd/prop.rs:795,1605` is
  native expression editing. That native result can render from the project even after the panel closes.
- **After the break.** Capture selection and document revision with read and expression-write rights. Recheck on
  Apply. Save the accepted native expression only. After reopen without the plugin the native edit still renders
  and the dock needs an unavailable placeholder. **Lift.** Host change. Add mounted package views and one
  transaction bridge with target/grant epochs, plus the dock restorer.
- **Fixtures.** SDK §9 idle/name/cancel and D04 §1 one undo can accept direct committed edits with a compensating
  Undo on Cancel. Observe a second viewer and autosave while staged, then undo/redo back to the same revision
  and click an old Apply. Neither can see or publish the draft. Native expression edit is the persistence control.

### EC4 · Distant clean plate behind an animated peer mask (AE004 variant) · Partial

- **Author.** `Raster::plan(cx, &Source,g)` uses `Temporal::anchor` for a clean picture and a warp kernel
  driven by a keyed corner. Restrict distant raw reads to four authorized anchors. For a cleaner that preserves
  the peer's already-animated matte at the anchor, request `Need(peer, Anchor(t), PeerContent, Require, ...)`.
- **First break.** SDK §5.1.5 covers the raw anchor. D13a §§Sampling rules and Unavailable restrict source bases
  to Source. A held picture belongs to multiple presentation instants with different masks. EC's existing guest
  gets only adjacent self inputs (`crates/plugin/src/wasm.rs:338–347`). Native `self_at` evaluates bounded
  prefixes at a mapped presentation time (`crates/render/src/fx_host.rs:112–120`).
- **After the break.** Save a source-stamped anchor/analysis, not pixels from an arbitrary occurrence. A missing
  source or revoked grant must deny the patch on reopen or export. **Lift.** SDK operation + missing information.
  A uniquely bound presentation anchor and exact stage, or a user-selected occurrence and projection per anchor.
- **Fixtures.** Compute §15.14 asks for a distant anchor after local exhaustion. A reader could clamp to the
  neighbour if the labels happen to agree, or use the first inverse of a hold and pass a raw-only expected frame.
  Put a unique diagonal only at the distant raw frame, two opposite animated masks over the same held picture,
  and invalidate only the original rendition. Check each independently in preview and final, including denial.

### EC5 · Sound-driven particle history under the live camera (AE017) · Unavailable

- **Author.** `.effect("orbit", E)` declares `Feedback`, `Sound` and `Draw`. `Raster::plan` reads
  `sound.sound(g, input, window)`, advances `feedback.history_array/advance` and submits a draw.
  The first unresolved input is the per-sample camera and lights associated with this occurrence.
- **First break.** SDK §§3.6, 5.1.5 and 7.7 withhold `scene@1`. Session scene reads and `view3d.show` with
  a caller-owned camera cannot bind the processor's camera. EC native `comp_scene` and particle acceleration
  exist at `crates/render/src/fx_host.rs:67–68,166–168`, and native layer camera selection at
  `crates/render/src/pipeline.rs:429`. These do not enter the legacy Wasm message.
- **After the break.** Persist seed, state schema and relevant dependencies. Reopen and replay at the same camera
  and sample clocks or report refusal. **Lift.** SDK operation + host change. Scoped camera/light/geometry
  projection per sample, bound to seek, proxy and checkpoint invalidation.
- **Fixtures.** Compute §15.4,15 can accept equivalent replay using a fixed camera or unvarying viewport.
  Move only the active camera between two frames and place occlusion on only one depth plane. Compare seek,
  reopened and uninterrupted paths. Change only a pulse in the bound audio. Native particles control the host path.

### EC6 · Editable layered delivery of a composed pair (AE001 edge variant) · Unavailable

- **Author.** The two-pixel effect can use `Raster::plan(cx, &FromTo,g)`, `g.read(from/to)` and a custom
  asymmetric premultiplied mix. D03 X1–X2 can assign its result to the effect-bearing layer. No public call
  makes this a comp-space, two-occurrence result with a recomposable editable layer set.
- **First break.** D03 X1/A1-O1 permits refusal when the pair cannot be decomposed. D04 §2 marks bake/refuse.
  EC solos each layer and neutralizes opacity/blend in `crates/engine/src/cmd/frame_export.rs:50–83`.
  PSD also writes the correct-looking composite at `:140`. A peer lookup can still resolve under solo, so
  a peer id alone does not establish a recomposition failure. Test an actual cross-layer interaction.
- **After the break.** An approved flat bake can preserve visible pixels with no plugin. Editable delivery must
  retain both layer authorships and dependencies on reopen or refuse before writing. **Lift.** Host change.
  Pair occurrence with a verified layered contract for a defined subset, otherwise explicit refusal.
- **Fixtures.** D03 A1-O1 asymmetry passes wrongly if the tester reads only the PSD composite. Use partial alpha and
  animated opacity on one source, a blend/backdrop dependency on the other, change solo order, then independently
  composite decoded layer planes with their saved modes. Check PSD and EXR and verify a prior file survives refusal.

## FilmCraft · six workflows

### FC1 · Five-frame temporal cleanup on a speed-ramped clip (PR041 extension) · Unavailable

- **Author.** `.effect("five_fix", E)`. `Raster::plan(cx, &Source,g)` requests five ordered inputs for a
  weighted median of current plus offsets −2…2. The candidate needs are `LocalFrame(k), BeforePlacement, Require`,
  `g.kernel("median5")` with five inputs. A source-based alternative uses `SourceOrdinal(k), Source, Require`
  and is a different workflow. The native clip speed keys belong to the host, independent of plugin parameters.
- **First break.** D13a §Native owners explicitly withholds speed ramps. `crates/project/src/track.rs:193–216`
  ignores speed keys, using fixed speed/mirror or a hold. The ramp integral is absent from this mapper.
  A private `TimeMap` in SDK §5.1.5 describes plugin reads and cannot fix the native clip, its audio or other consumers.
- **After the break.** `crates/render/src/lib.rs:726–731` adds reverse nominal snapping; `vfx.rs:122–147`
  in the same directory skips earlier temporal effects and reuses current timecode. Save/reopen native keys and
  a typed binding, then require an original-media decoded identity through Program and writer. **Lift.** Host change
  + SDK operation. One integral and edge/handle policy, exact index and receipts, and per-sample prefix evaluation.
- **Fixtures.** D13a's constant reverse and hold fixture accepts a resolver with zero ramp support. The published
  local vector `[355,315,205,155,75]` is for the unquantized requested mapping. If source nominal rate is also
  25 fps, the existing reverse snap sends approximately `[360,280,200,120,40]` ms to the no-interpolation decoder.
  The fixture must distinguish mapping, snapped request and decoded identity. Add an increasing rate through
  a non-midpoint key and compare the exact integral at all five positions. Use distinct actual/proxy labels,
  then substitute a prior picture with correct advertised PTS and shape. Reopen and repeat on decoded export.
  [Adobe's speed-ramp workflow, accessed 15 December 2026][fc-speed].

### FC2 · Asymmetric A/V transition at one cut · Partial

- **Author.** `.transition("split", V)` uses `Raster::plan(cx, &FromTo,g)` and both images for an
  asymmetric wipe. `Sound::sound` can read a bound window for image modulation. A companion
  `.audio_effect("curve", A::default)` has `Audio::process(&mut Block)` with main and optional `key_input`.
  No call binds that audio port to the other transition endpoint or publishes one linked audiovisual cut.
- **First break.** SDK §§5.1.5, 5.2, 5.9 and D03 X2 expose raster FromTo and separate audio processing. FC
  requires a native transition definition on the track (`crates/engine/src/commands.rs:5589–5591)).
  Native video invokes `apply_timed` and swaps/complements once (`crates/render/src/lib.rs:285`,
  `transitions.rs:55–63`), while native mixing computes audio gains separately (`audio.rs:130,164`).
- **After the break.** Shared cut identity, side handles, sample-rate/progress semantics, common reverse owner
  and atomic failure must survive reopen. An unknown audio curve must never quietly become a stock fade.
  **Lift.** SDK operation + host change. A paired transition consumer for both envelopes and frames or a bound
  companion entry with shared saved identity, clock and failure scope.
- **Fixtures.** SDK §9 and D01's asymmetric wipe or Compute §15.12 can pass while stock audio crossfades
  independently. Give outgoing and incoming tracks disjoint impulses and nonlinear gains. Reverse once,
  use an off-grid handle, remove one audio handle, and check exact decoded sample positions and partial-alpha
  video at the boundary. A one-sided fade proves failure of the audio assertion.

### FC3 · Stateful live playback EQ (PR078/PR079 scope control) · Expressible on paper

- **Author.** `.audio_effect("tilt", A::default)`. `Audio::layout()` returns `AudioLayout::effect()`.
  `prepare` reserves filter state, `process` uses `block.params()` and the main audio block,
  `reset` clears the delay state (SDK §5.9, Compute §16). A small stateful biquad tests the slot
  prerequisite for advanced dialogue products. It carries no claim about learned speech restoration.
- **First break.** `crates/render/src/audio_fx.rs:306–312,388–425` selects native DSP and needs a separate
  prearmed guest owner. Desktop playback resolves on a mix-ahead worker, and web/scrub have a callback path
  (`crates/ui-egui/src/audio.rs:46–54,73–97`). A native effect registry and a worker are not a qualified guest offer.
- **After the break.** Persist automation and implementation pin. On reopen arm afresh, distinguish seek reset
  and continuity, support observable bypass/failure in playback and explicit bounce policy. **Lift.** Host change
  + hardware qualification. Compare the specified desktop live placement and offline bounce separately.
- **Fixtures.** SDK §9 audio split/reset and Compute §14–15.7 can pass a constant-gain effect with no filter
  state if inputs do not leave a tail, or a fast offline run while a live block misses. Use impulse and
  fractional automation, count late/silent blocks at the actual device consumer, and hold the old lease
  through cancellation. Include max load, small buffers, seek, device restart and decoded bounce.
  An isolated 64-frame biquad has historical timings. It does not instantiate this FilmCraft placement.

### FC4 · Lazy multistream import for an original container (PR084/PR086) · Partial

- **Author.** `.importer(...).formats(&[Format::new(...).magic(...)])`.
  `Importer::import(cx, file: &mut Reader, opts, tx)` reads an index and reports two audio streams and
  one video stream with different first times via `report.stream(StreamInfo { .. })`. `Codec::open/seek/decode`
  accepts packets for bounded decoding. [Missing durable importer-to-source and demux registration.]
- **First break.** SDK §5.11 defines recognition, stream reports and packet decode, but a report is descriptive.
  It does not define who reopens a package-specific random-access container, selects each stream and supplies
  its packets by persistent source identity. FC opens registered native sources/readers in
  `crates/engine/src/media_pool.rs:728–758`. `MediaSource::video_frame` is native (`crates/media/src/lib.rs:264`).
- **After the break.** A brokered one-shot conversion can make a different workflow. The lazy case requires
  an exact decoder/stream pin and relink/reopen, proxy and original export behavior. **Lift.** SDK operation +
  host change. A bound source/demux provider and persistent brokered input; qualify licensing separately if an
  actual external codec is used. The original fixture needs no external codec.
- **Fixtures.** SDK §9 provider stale/recovery and Compute §15.13 can accept a flattened import with combined
  audio if the check only inspects stream labels. Put unique offset impulses on each track, use out-of-order
  picture seeks after fresh reopen and relink, turn one stream off, and decode the export. Fail backdated
  timestamps and a native-opener substitution even if the container was recognized correctly.

### FC5 · Baked/live highlight pass reaches the actual writer (PR071) · Expressible on paper

- **Author.** `.effect("halation", E)`. `Raster::plan(cx, &Source,g)` uses `g.read` and Compute §15.1
  paired-coverage arithmetic/convolution, and `g.output` of the packed result. Drive an animatable gain.
  The fixture supplies distinct already-baked input frames and live placements. No guest selects the writer.
- **First break.** FC does not bind the entry at `crates/engine/src/commands.rs:3855–3857`. Injecting a record
  alone loses the effect before CPU and GPU plans (`crates/render/src/lib.rs:673`, `plan.rs:270`).
  Warm previews can supply old pictures (`crates/engine/src/previews.rs:530`). Direct SDR byte output can skip
  finish (`crates/export/src/pipeline.rs:288–319`). SDK §5.1.2 and D04 §2 define enough for the scoped raster plan.
- **After the break.** Save the distinct baked source and live placement/pin. On reopen preserve original and proxy
  roles. Missing gain logic blocks live export absent a matching rendition. **Lift.** Host change. One adapter
  before shortcuts and a receipt on each actual CPU, GPU float and direct-byte encoder handoff.
- **Fixtures.** D01 S1's six-frame test and Compute §15.1–3 reject unconditional bypass and double apply.
  A warmed cache that rounds gain can pass sparse `0.25,0.50,0.25` vectors. Pick distinct gains inside
  one rounding cell with independently distinguishable float and quantized output. Revoke after a prepared
  cache hit and before writer handoff. Decode fitted routes and check per-plane receipt, exclude encoder-only reuse.
  `STATUS.md` describes related document-gate results and known warm-key escapes. It claims no host gate.

### FC6 · Third track controls the boundary of a wipe (PR063) · Partial

- **Author.** `.transition("track_edge", V)`; `Raster::plan(cx, &FromTo,g)` reads A and B and tries
  `cx.input("matte")`. A custom kernel thresholds the luminance of a separately chosen moving video track.
  The documented additional inputs (SDK §5.1.7) and D03 X2 typed ports do not define this track selector's
  scope/stage and placement in a transition, or its recursion rules.
- **First break.** Native `FxEnv::track` renders a selected video track at `crates/render/src/vfx.rs:153–158`.
  Native transition Apply has the two chronological pictures and progress (`crates/render/src/lib.rs:247–285`).
  A generic extra image port does not connect these two routes or authorize the third track.
- **After the break.** Save a semantic track reference and stage. Delete/reorder it while the path is saved and
  reloaded. A missing or forbidden matte must block the final, even if both endpoints can render.
  **Lift.** SDK operation + host change. Explicit track-as-transition-input offer with handles, grant, stage
  and acyclic dependencies before native shortcuts.
- **Fixtures.** D01's asymmetric two-side test and Compute §15.12 accept a stock wipe that ignores the matte.
  Change only the third track after warming, then reorder it, and place the transitioned track itself in the
  matte slot as a negative control. Test a deliberately unauthorized otherwise-valid matte and missing side separately.

## PhotoCraft · six workflows

### PC1 · Live smart-filter record survives removing the package (PC003) · Expressible on paper

- **Author.** `.effect("curve", E)`, f32 layout and a scalar contrast, implemented by
  `Raster::plan(cx, &Source,g)` with a point kernel. Bind in a declared saved live slot on an existing Smart
  Object. Scope here is recovery of the editable record and an honest missing-placement result. A matching
  saved rendition can display its exact result when qualified. The author has no guarantee every filter is frozen.
- **First break.** SDK §5.1 and Spine §9 plus D03 M1/F1-O3 specify preservation and marked failure.
  Legacy `plugin.run` saves only id and resolved JSON at `crates/engine-core/src/cmd/plugin_cmds.rs:145–153`
  and then resolves the current id (`:164–169`), rather than the exact package. Native cache exists, but does
  not prove the matching-render contract. D01's missing warning is contradicted by the predicate cited above.
- **After the break.** Save mask, blend/opacity, history references, pin and opaque bytes. Open with missing,
  denied and changed-generation states distinguished. Re-render after restoration of the exact pin or refuse
  final if no qualifying rendition. **Lift.** Host change. Route smart-filter/prefix caches, save/open,
  recovery and each writer through typed outcome and pin checks.
- **Fixtures.** D04's save/failure checks can accept a flattened accepted image if they compare reopened pixels only.
  Delete package A, install incompatible package B with the same id, then change an upstream mask before export.
  Assert exact stack bytes and correct status after resave, then restore A and compare editable output. Inject a
  trap separately while another A occurrence passes.
  [Adobe's Smart Filters workflow, updated 4 October 2026][pc-smart].

### PC2 · On-canvas keep/drop stroke (PC036 minimal tool) · Expressible on paper

- **Author.** Register `tool.pointer` with `.strokes(&[StrokeTarget::Mask])`. In
  `Tool::gesture(cx, &Gesture, &mut GestureTx)`, pass ordered `Samples::All` chunks to `tx.stroke`.
  Set a keep/drop option, leave hover read-only, use `overlay` for the brush ring. Scope is a stroke on an
  existing mask and native compositing of that mask, using SDK §5.13.
- **First break.** PC routes native tool families through `crates/ui-egui/src/canvas/tools/mod.rs:201,831`
  and handles native selection gestures at `tools/selection.rs:198–210`. The old filter menu cannot mount a
  pointer entry or own capture, cancel and transaction replacement.
- **After the break.** Latch document, active mask and transform, preview from the captured base, commit one gesture
  or discard. Native mask pixels save and composite after reopen even if the tool is absent. **Lift.** Host change.
  Pointer registry, scoped mask target, host preview/commit, native undo and accurate transform across document panes.
- **Fixtures.** SDK §9 hover/cancel/no edit can accept a tool discarding all motion or using only the last point.
  Drive a noncollinear stroke with a dropped UI update and zoom during capture. Pick one pixel touched only
  in the middle; verify cancel leaves it and the journal unchanged, commit changes the mask only once, then
  reopen and compare export. Open a second document during drag to detect capture retargeting.

### PC3 · Local generative fill with three reviewable candidates · Partial

- **Author.** `Job::run(cx, args) -> Result<JobEnd>`. Capture bounded pixels and selection, call
  `cx.services().infer(&model, &[...])` using three seeds, and use `cx.raster_writer(...)` with
  `write_tile/finish` for private raster results. [Missing sealed raster candidate handoff after teardown.]
  SDK §§5.14, 6.6, 7.9 can cover one result if an eligible model, prompt transform and offer exist.
- **First break.** SDK's `JobEnd` offers only Done, DoneWith and Partial. Its checkpoint can commit. The
  sealed formula-trial path in SDK §7.7 is typed for spreadsheets. D03 M3 gives an adoption protocol in prose,
  without a public return type or complete one-shot authority and custody rules for rasters.
  PC native fill captures bounded coverage (`crates/engine-core/src/cmd/edit_menu_cmds/content_aware.rs:273,427`)
  and applies one result (`:592`). `crates/engine-core/src/jobs.rs:2401–2406` rejects stale document snapshots.
- **After the break.** Persist only the approved raster and independent coverage/provenance as authorized.
  Preserve re-editable coverage after reopen with the model removed. **Lift.** SDK operation then host change.
  Model licences, operator coverage, device memory and offline availability are independent dependencies.
  PC097's service route remains excluded by policy even if the local result workflow works.
- **Fixtures.** D03 A1-O3, SDK §9 Job checks and Compute §15.16 can accept three precomputed thumbnails and
  silent adoption of candidate zero. Keep candidates distinct in pixel planes, choose the middle across teardown,
  revoke between review and adoption, make the selection/document stale, and cancel a losing candidate's last write.
  Check the exact adopted pixels and coverage, one undo, no hidden leftovers and reopen without model/package.
  [Adobe's artist-facing variation selection workflow, updated 30 November 2026][pc-choices].

### PC4 · Whole-frame custom f32 UHD normalization (PC113 variant) · Expressible on paper

- **Author.** `.effect("frame_levels", E)` declares `Layout::Rgba32f`, `needs.span_bytes` ≥132,710,400
  and `needs.memory_max` sufficient for distinct input/output plus scratch and runtime. `kernels` registers
  `k.tile("frame", normalize)`. `Raster::plan` calls `g.kernel("frame").input(...).mode(KernelMode::Frame).run()`
  and returns `g.output`. Use the maximum luminance on the opposite side to set gain while keeping alpha.
- **First break.** SDK §§3.4, 5.1.4, 6.4 and Limits §§3–4 admit a larger declared whole-frame call conditionally.
  Default 64 MiB per span and 128 MiB processor memory refuse this case. Two distinct image loans alone take
  253.125 MiB. PC native pixels are banded in `crates/plugins/src/apply.rs:105–138,167–188`; setting a larger
  limit does not request one frame invocation. Its document layout/alpha code at `:12–32` is not the new profile.
- **After the break.** On destructive apply save processed f32 pixels and the source remains available per
  document history. If bound as a live smart filter require PC1. **Lift.** Host change + hardware. Real whole-frame
  offer with declared/observed peak and f32 associated-alpha conversion contract.
- **Fixtures.** SDK §9 and Compute §15.1–3 can accept band-local gain when each test band's maximum agrees.
  Set the sole maximum in the far corner, add HDR >1, negative RGB, partial alpha and independent coverage.
  Compare to an independent global reference and one real full-frame invocation. Also require budget refusal
  at default limits and reject half-float output with close but distinct f32 inputs.

### PC5 · Record, then batch-replay a plugin command (PC118/PC062 variant) · Partial

- **Author.** `.command("shift", Change)` with `Command::run(cx, args)` and a typed amount. Resolve the
  selected layer on the fresh document and use `cx.doc().edit(label, |tx| tx.translate(target, delta))`.
  SDK §§5.10, 7.3 allow a permitted inert macro and one undo. A target handle or prior-file grant is never an argument.
- **First break.** Frozen SDK §5.10 names macros and §9 checks replay, but does not specify PC's action journal
  writing a typed package/digest/schema record, replay access or the mapping to Batch's scratch session.
  PC `actions_record.rs:268–280` under `crates/engine-core/src/` uses native registered journal specs.
  Legacy `plugin.run` already has `journal: true` (`cmd/plugin_cmds.rs:309–318`). Batch resolves a command
  in its scratch session at `cmd/file_cmds/batch_run.rs:1377–1378`. This is a real seam and an id-only risk.
- **After the break.** Save the action and args, replay on a second document with different layer ids, handle
  absent/off or replaced package without falling back to a native id, and guard each delivered file.
  **Lift.** Host change + missing information. Contract for journal spec, resolved parameters, target selector,
  package pin/upgrade and per-item authority/failure treatment.
- **Fixtures.** SDK §9 same-document recorded answers can pass a direct replay of captured document handles or
  one that uses today's manifest defaults. Replay against two inputs with different IDs and selection order,
  replace the package by a same-id digest, and revoke before the second item's save. Check both output pixels
  and the per-item no-write or refusal outcome, including a pre-existing file.

### PC6 · Edit an off-playhead frame using its neighbour · Unavailable

- **Author.** `Raster::plan(cx, &Source,g)` for a replacement that samples one `LocalFrame(-1)` and
  writes the result for frame two, independently of the interactive playhead. SDK §§5.1.5, 7.9 project
  data within an offered slot, but do not supply this slot or a public document-frame draft target in D13a.
- **First break.** D13a explicitly withholds a PC temporal offer. Native `store/sync` use the document's current
  frame (`crates/engine-core/src/cmd/video_cmds.rs:49–84`), and `render_video_with` is a distinct writer
  at `:687`. `crates/doc/src/video.rs:52–55` compares video shape; format conversion at
  `crates/format/src/convert.rs:116–123,382` carries both original and altered frame data.
- **After the break.** Save/reopen independently stamped altered frame stacks and preserve the displayed playhead.
  **Lift.** Host change + SDK operation. Scoped capture/draft per stored frame, tile revision identity and export
  binding. Original VFR source time needs additional source information beyond the indexed stack.
- **Fixtures.** D13a PC's five-frame native test can pass by silently moving the playhead to frame two, storing,
  and moving back before the postcondition. It is a preservation test and explicitly expects plugin refusal.
  Observe playhead and document state mid-operation, test unequal original/altered pixels with equal shape
  across two versions, require exactly frame two to change on reopen and decoded export, and check native
  frame edits as the separate control.

## Claim-by-claim audit

**Status vocabulary.** Native means supported by the cited host code. Design means a proposed requirement
without implementation evidence at these pins. Arithmetic means reproducible counts under a stated schedule.
Unsupported means the claim exceeds either the source or the proposed author interface.

### D03-merge

- **M1, lines 13, 52. Design.** Occurrence ownership, opaque bytes, exact pin and unknown-record preservation are
  prerequisites before a durable writer. No old reader, save-as, backup or cleanup evidence meets them. PC1.
- **M2, lines 14, 53. Design with native clock controls.** Neighbour, source and parameter clocks separate
  under reverse, speed and hold. Current interpolation can differ from SourceOrdinal(0). Exact read binding,
  multi-rendition identity and installed portability are unproven. FC1/PC6.
- **M3, lines 15, 54, 74. Design.** Sealing, review after teardown, adopt/discard once, saved pixels and independent
  coverage, optional prompt retention and one undo have no runnable contract. The JobEnd/checkpoint gap is real. PC3.
- **M4, lines 16, 55. Design.** Generated shape families can remain while dispatch follows phase/result consumer.
  Provider restrictions, live audio deadlines and per-phase limits require request-specific admission evidence.
  The refactor cannot itself establish compatibility or deadline behavior. FC2/FC3.
- **M5, lines 17, 56. Native.** PC content-aware fill checks bounded selection, cancellation and snapshot
  identity, places one layer, and multiplies alpha by coverage at `content_aware.rs:595–615` (PC3 path).
  There is no PC plugin handoff or retained independent mask in this native new-layer operation.
- **X1/A1-O1, lines 23, 34, 57, 72. Native subset plus unsupported parity.** A keyed layer-param effect can
  target peer content in EC's native slot. It cannot stand for fully placed endpoints or arbitrary layered
  recomposition. Legacy Wasm rejects that parameter. Adobe's public user guide supports three stage choices.
  It gives no basis for declaring the narrower proposal sufficient for all pair-dependent artist workflows.
  The deferred pair and preflight refusal are design, including ordinary isolated layered delivery. EC1/EC6.
- **X2, lines 24, 58. Design.** Typed ports plus versioned, named FromTo constraints can describe intent.
  SDK §3.1 still has separate Source and FromTo registrations. No generated author binding, same-entry
  save/reopen, consumer precedence or proof of one reversal across EC and FC. FC2/FC6.
- **X3, lines 25, 59. Unsupported completeness.** D03 proposes replacing `Op::LayerAtlas` with resolved reads
  and a packing kernel. SDK §5.1.5 and Limits §6 still name that operation. No proof preserves cell order,
  exact stages, sparse demand and amortized residency. Counterexample to test: repeat two times, demand
  one translated cell with a halo, and charge backing/reads; compare packed versus independent inputs.
- **F1-O1, lines 31, 60. Native layout difference. Design conversion.** PC exposes f32 channels with document
  format and straight alpha (`crates/plugins/src/apply.rs:12–32,167–186`); EC legacy copies normalized pixel rows
  (`crates/plugin/src/wasm.rs:216–235`). An all-channel blur can blur a declared layout mechanically.
  Luminance and coverage need actual channel semantics. Universal CMYK/Lab conversion or spot preservation
  is unproved. Test separately with reordered inks, low alpha and out-of-range values. PC4.
- **F1-O2, lines 32, 61, 64–66, 77. Native packaging inputs, external context, unmeasured recommendation.**
  All three `packaging/macos/entitlements.plist:4–12` omit code-generation exceptions, with FC microphone input.
  Packaging signs the app with those inputs (EC `package.sh:149`, FC `:162`, PC `:164`).
  The files do not verify signed artifacts, the minimal entitlement for the chosen runtime, speed or containment.
  Public Pulley guidance is about Pulley versus Cranelift/native. The old app route uses wasmi.
  Graph/shader kernel bodies can be host-owned, while their request, plan and publish latency still depends on
  which work crosses the runner.
  [Apple JIT entitlement][apple-jit],
  [Wasmtime issue 11989](https://github.com/bytecodealliance/wasmtime/issues/11989),
  [Pulley guidance](https://docs.wasmtime.dev/examples-pulley.html) (accessed 15 December 2026).
- **F1-O3, lines 33, 62. Native quiet failure, design correction.** EC last error is by id; PC converts
  trap to absence and the command-level warning can miss a missing package. Route/occurrence state, matching
  rendition, reversible save and strict writer refusal have no runtime evidence. Shared activation check and PC1.
- **A2-O1/A2-O2 and D13e, lines 75–76, 83–86. Native seam evidence, no receipt evidence.** Off-time stage collapse
  is confirmed. Requested timestamp, cache key and decoder output can disagree. No evidence proves original
  and proxy identities across routes without an extra decode. EC1/FC1/FC5.
- **D13b/c/d and A1-R3 overflow, lines 35, 41–44. Design research only.** No proof of signed helper operation,
  usable model weights or layered recovery follows from queue assignment.

### D04-contract

- **§1, lines 10–30. Design throughout.** Immutable tickets identify occurrence, grant, pin, revision, resolved
  inputs, quality and consumer. Planning validates reads/layout. Admission reserves memory/device, shrinks
  equivalent tiles or refuses. Work stays private. Validation rejects wrong extents, nonfinite values and holes.
  Publication rechecks identity/grants/cancel and hands over once or does one undoable edit. No installed trace
  proves these. Capture's resolved identities precede this request's guest Need declarations in the diagram.
  Capture the admitted source scope first, then seal actual supports after planning/resolution. Test a
  plan-selected peer and a stale reply before a two-consumer fanout.
- **§1 states and §5, lines 28–34, 105–114. Design.** Pending/failed/missing/off/denied/stale belong to an
  occurrence and route. Keeping the last result on discard needs authority and input matching; showing a stale
  frame after revocation or sending it to final would violate §1. Author expression relies on SDK/D13a gaps
  described in EC1/FC1. An added cache generation does not itself check a warm hit before handoff.
- **§2 EC, lines 38–51. Native route observations, design dispositions.** CPU/GPU viewer, disk restore,
  thumbnail or badge, frame/clipboard, queue/still/movie/direct YUV420 route, layered per-layer/refusal/bake
  and structural refusal each need an independently exercised receiver. Validate the accepted writer plane,
  not a pre-conversion digest, and poison skip-existing. EC6/shared activation.
- **§2 FC, lines 52–60. Native route observations, design dispositions.** Program CPU/GPU, cache creation/hit,
  proxy/source scope, Program/PQ scopes, export CPU/float/direct bytes, still/GIF/sequence, lossy interchange
  preflight/bake and selection-project closure all need evidence. Native proxies and Source scope do not qualify
  a clip effect. Test text interchange that retains the cut but omits its plugin. FC5/FC6.
- **§2 PC and final-output rule, lines 61–67. Native route observations, design dispositions.** Canvas/GPU/CPU
  live filters and prefix reuse; saved pixels, previews and placement; layered and flat output, export layers,
  video and Batch. Native atomic save does not establish correct dependency closure or matching preview.
  Baked pixels can remain visible after package loss. Current live output may silently pass through.
- **§3, lines 71–78. Arithmetic only.** 63.28125 and 126.5625 MiB per plane, 379.6875 MiB for six half
  planes and 1,518.75 MiB for six float planes on each side. 6.6445 MiB payload per full halo tile and 135 tiles.
  Full guest memory for six float planes exceeds 512 MiB on current PC. That cap does not define the proposed
  default. Resident case has no CPU image *in that scenario*. Universal absence of transfers is unsupported.
  The claim that global operations cannot tile is too broad; SDK §5.1.2 and Compute §§4, 9 allow qualified
  pyramids/schedules/sliced models. Arbitrary whole-frame kernels have no automatic equivalent lowering.
- **§3, lines 79–83. Design.** Last-reader lease release, output handoff, sliding-window reuse, backpressure
  and separate host/device accounting are proposed. Releasing t−2 at publish is valid for a sequential bounded
  window when every reader retired. In-flight GPU fences, retained readers and subsequent out-of-order requests
  break unconditional release. Wasmtime limits do not replace kit reservations for non-Wasm allocations.
- **§4, lines 85–103. Unsupported runtime claims and unmeasured gates.** In-app JIT needs packaging and runtime
  qualification. One shared-memory runner might isolate guest memory and allow killing a process. Kill alone
  does not settle request publication or free editor mappings or GPU work. Bundling/signing that runner remains
  work. One message per call and one frame/worker tile list have no final framing or partial-cancel trace.
  Graph/shader execution is host-side, but request latency and scheduling can change. The asserted tenfold
  interpreter cost is not a measured app result. Warm p95 within 5% and shared kernel p95 ≤1.10× native plus
  preview deadline are proposed measurements on distinct denominators. Test both with identical accepted output.

### D13a-temporal

- **Lines 12–98. Design.** Five Sample bases, four stages, legal edges, occurrence path, clocks, indexed
  Picture/support, projected guest metadata and bounded immutable leases. This is a host-facing resolver proposal.
  No runtime binding/admission, cache key implementation or signed delivery trace. Public access needs a concrete
  author mapping and a result for every illegal port/stage/basis combination.
- **Lines 102–119. Design.** Current follows native interpolation; LocalFrame moves on the containing clock
  and re-evaluates prefix; SourceOrdinal has monotonic presentation order; SourceTime gives exact/bracketed
  support; Anchor needs exact authorized support. Restrict source bases to Source. Exact-clock projection
  arithmetic implies aliasing, but rejection and identical preview/export are unproven. FC1/EC2/EC4.
- **Lines 123–141. Native with limits.** FC reverse subtracts one tick, hold and effect clocks can differ,
  reverse decode can floor to nominal frames. Earlier temporal effects and strict VFR identity are missing.
  No ramp integral from native keyframes. MP4 indexing is native format-specific capability
  (`crates/codecs/src/mp4.rs:559`). The immutable common index and decode receipt remain design.
- **Lines 143–153. Native plus proposal.** EC stretch and nested remap at `crates/project/src/layer.rs:715`
  and `crates/render/src/eval.rs:144`. Support blending exists at `crates/render/src/frames.rs:79`;
  `pipeline.rs:1418` has contributor fallback. Exact contributor receipts, refused incomplete mixes and peer
  staged access off-time remain missing. EC1/EC2.
- **Lines 155–163. Native persisted stacks, explicit withholding.** PC local stored frames and both serialized
  stacks exist. No temporal plugin offer and no preserved indexed source PTS on that route. Native round-trip
  test `crates/format/tests/it/roundtrip.rs:1226` was not run. PC6.
- **Lines 167–181. Design.** Half-open scope, authorized handles, explicit edges, contributor caps, acyclic
  recursive prefix rules, feedback, cache identity fields and rechecks through fences/encoder handoff.
  Limits are policy, not throughput. Prove source substitution and edge vs failure, per host.
- **Lines 185–206. Arithmetic only.** Scenario planes and retained backings produce 761.375 / 759.375 /
  1,645.3125 / 766.0195 MiB for the named float schedules. Six cold half textures exceed 256 MiB of *new*
  allocation if all are new within the step. At UHD, 5 taps is 41,472,000 visits. 5×3×3 is 373,248,000,
  above 268,435,456 (Limits §5). Tiling does not restore capacity under a fixed aggregate charge.
  A qualified alternative lowering may use fewer visits. None of these numbers measures peak or latency.
- **Lines 210–240. Fixtures and refusals.** EC nested/peer case, FC ordered vectors and held-filter case, and
  PC timeline case are proposals. Their easy wrong implementations are in EC1/FC1/PC6. D13a itself says no
  software ran. Both objections remain open. No basis for promising ramp, processed source-clock prefix,
  ambiguous VFR, inaccessible backdrop, impossible layer decomposition or off-device generation.

**Isolated evidence and portability.** Compute §14 and SDK §6.4 cite earlier tests. The frozen
`docs/system/research/performance-review.md:15–20` reports warm scalar B/A 8.316572 and C/A 1.014686 on a
small Linux tile, two isolated 4K copies at 18.7/19.2 ms, and biquad latency with a large guarded maximum.
These are real isolated observations, with changed configuration and contention in the audio comparison.
Compute §9 also cites a decomposed model variant. None exercises an audited original workflow end to end,
a signed macOS runner, a plugin with its adapter at an encoder, or a cross-editor saved binding. No case earns
the measured grade for its full path. Require the same admitted artifact and per-app permissions under each
advertised offer, with fallback/refusal on unsupported layouts, devices and profiles. Runtime availability,
numerical agreement, edit portability and installed delivery are separate conclusions.

**Native capability credited only as a control.** EC's layer/parameter access, camera/particles, ScriptUI and
PSD composite are native seams (EC1–EC3, EC5–EC6). FC's timing/interpolation, per-track A/V transitions,
native DSP, media reader and Program/export routes are controls (FC1–FC6). PC's filter record/cache, tool
gestures, fill job, banded f32 loop, batch journal and stored frame stacks are controls (PC1–PC6).
D03 M5 qualifies the single native fill result only. D04's Today column and D13a's native owners cannot
satisfy any guest gate, even when their user-visible results look the same.

## Limits register · ranked by downstream effect

Rank weighs silent wrong/lost output first, followed by workflows blocked across families and then local caps.
Evidence IDs above join each limit to its frozen doc and source line. Owner streams are proposed assignments.

1. **L-001 · The actual writer can bypass the placement.** Effect: plausible wrong final. First: select a
   direct-byte, preview or skip-existing route. Host change. Evidence EC shared/EC6, FC5, D04 §2.
   Lift: per-sink adapter and final plane receipt. **Host delivery.** Poison existing file; decode all writer variants.
2. **L-002 · Exact pin and opaque state lack round-trip ownership.** Effect: lost edit or silent retarget.
   First: first durable save. Host change. PC1/PC5, Spine §9. Lift: framed record with stable owner and cleanup roots.
   **Persistence.** Resave absent, wrong digest and old reader; restore exact plugin and edit again.
3. **L-003 · Trap, missing binding and identity can be observationally equal.** Effect: clean-looking broken
   preview/output. First: run or re-evaluate. Host change. EC shared/PC1, D03 F1-O3.
   Lift: route+occurrence outcome and strict preflight. **Runtime/adapters.** Trap A while healthy B shares its id.
4. **L-004 · Revoked or stale work can survive a cache or final handoff.** Effect: old protected pixels delivered.
   First: warm lookup/adopt. Host change + policy. FC5/PC3, D04 §1. Lift: scoped capture plus sink revalidation.
   **Permissions/caching.** Barrier between lookup and publish, then revoke with input bytes fixed.
5. **L-005 · No exact decoded support and rendition identity across clocks.** Effect: wrong plate, echo or denoise.
   First: resolve/acquire the picture. Missing information + host change. FC1/EC4, D13a native owners.
   Lift: immutable presentation index and actual decode receipt. **Temporal/media.** Replace a valid-size VFR frame.
6. **L-006 · Peer stage and project placement are conflated.** Effect: missing masks/effects or wrong spatial result.
   First: staged peer binding. SDK operation + host change. EC1/EC6, D03 X1. Lift: stage/space in typed ports.
   **EC compositor/SDK.** Unique stage sentinels at current and off-time under different stretch/placement.
7. **L-007 · Runtime deployment and performance on signed macOS are open.** Effect: package refuses or stalls.
   First: arm signed runtime. Hardware + policy. D03 F1-O2, D04 §4. Lift: qualified packaging and comparative profiles.
   **Runtime/performance.** Signed runner and in-process same-output comparison including actual retirement.
8. **L-008 · FC ignores animated speed keys in the picture mapper.** Effect: five-frame render tracks wrong time.
   First: retime capture. Host change. FC1/D13a. Lift: integral shared by preview/export and explicit Audio semantics.
   **FC render/time.** Non-midpoint ramp, reverse boundary and hold against an independently integrated oracle.
9. **L-009 · Two pictures and two audio sides lack one transition offer.** Effect: wipe and sound part company.
   First: bind second audio endpoint. SDK operation + host change. FC2/D03 X2. Lift: linked clocks and persistence.
   **FC A/V and SDK.** Asymmetric video alpha plus disjoint sound impulses and a missing handle.
10. **L-010 · No sealed raster choices after guest exit.** Effect: cannot safely choose three generated variants.
    First: return Job result. SDK operation. PC3/D03 M3. Lift: private candidate set plus lease and one adoption.
    **Jobs/inference.** Choose candidate two after teardown; revoke it and prove zero edit on a separate trial.
11. **L-011 · Slot layout/input agreement does not establish portability.** Effect: wrongly associated alpha,
    lost spot ink or impossible same-entry placement. First: offer match. SDK operation + host change.
    EC1/PC4/D03 X2,F1-O1. Lift: negotiated semantics and versioned ports. **SDK/colour.** Same digest across
    adapters, including a rejected unsupported layout and an aux-plane sentinel.
12. **L-012 · No qualified live audio guest insertion.** Effect: audible gaps, missing tail or automation drift.
    First: arm against mixer. Host change + hardware. FC3, SDK §5.9. Lift: prearmed state and qualified routing.
    **Audio/runtime.** Compare device-block deadlines/automation and independently decoded bounce.
13. **L-013 · Import report does not bind a durable lazy multistream source.** Effect: absent media or wrong
    track/time after reopen. First: attach decoder identity. SDK operation + host change. FC4, SDK §5.11.
    Lift: demux and source-provider glue. **FC media/SDK.** Reopen, random seeks and per-stream relink/export receipts.
14. **L-014 · UHD frame loans and resident time windows can exceed admission.** Effect: refused high-end kernel
    or an incorrect reduced-quality result. First: reserve. Hardware + policy. PC4/D04 §3/D13a memory.
    Lift: literal schedules and adjustable, measured budgets. **Compute.** Global maximum spans bands; measure
    resident and cold f32 routes and assert deterministic refusal at insufficient memory.
15. **L-015 · Recorded native jobs and gestures lack scoped plugin replay/mount bridges.** Effect: edit lost,
    applied twice or sent to the wrong document. First: mount or resolve journal step. Host change. EC3/PC2/PC5.
    Lift: package-bound UI/replay brokers. **UI and automation.** Stale gesture/Apply and multi-document Batch replay.

## Three claims to withdraw today

1. One typed raster entry already covers the EC layer bind and FC transition end to end. The packet lacks
   the author binding and installed cross-editor proof, even before optional audio and layered delivery.
2. Keeping the previous result and adding placement state makes missing/failing plugin output safe across
   save/reopen/export. The existing paths include silent pass-through, exact-pin loss and unchecked consumers.
   Keep retention and fail-closed delivery as requirements.
3. In-process interpretation leaves custom kernels about ten times slower, while the runner leaves graph/shader
   performance unaffected. The evidence is external Pulley guidance and older isolated tests. Keep the signed
   runtime choice and ratios open until guarded end-to-end measurements exist.

[ae-layer]: https://helpx.adobe.com/content/dam/help/en/pdf/after_effects_reference.pdf#page=98
[fc-speed]: https://helpx.adobe.com/bg/premiere-pro/how-to/slow-down-video.html
[pc-smart]: https://helpx.adobe.com/photoshop/desktop/effects-filters/smart-filters/apply-and-manage-smart-filters.html
[pc-choices]:
https://helpx.adobe.com/photoshop/desktop/create-open-import-images/create-images/edit-images-with-generative-fill.html
[apple-jit]: https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.cs.allow-jit
