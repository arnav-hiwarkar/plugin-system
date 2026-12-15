# D06 · EffectCraft adapter, removals and patch order

> **Integrator note (Fable, 15 December 2026).** Task H1, Sol 6.2 High. Recorded as delivered. All 148 repository-
> qualified citations resolve to existing files and line ranges at the pin (mechanical check). Fable read the decoder
> fallback at `plugins-effectcraft/crates/media/src/craft_source.rs:2056` and it says what the chapter says. Both
> requested verdicts **fail at the pin**: peer stage fidelity (A2-O1) and decoded identity (D13e, A2-O2). The fixes
> are proposals. An independent second-writer trace (RH1) is owed. Limits are tracked in the [register](LIMITS.md).

**15 December 2026 · task H1 · draft, not reviewed.** Inputs: home `919f5175d62d` (D01, D03-merge r2,
D04 r1, D13a, spine, compute and limits), Astra A3 and D04 r2 at `f39d38381a80`, EC HEAD `212e73e0a0af`,
old EC `c365cc90aa69` and verified old kit HEAD `7c9c70be34e1` (comparison only). Source inspection and
arithmetic. No executable qualification. Unqualified routes below are refused until their named gates pass.

**Proposal — goal.** A small, extensible, permissioned, Wasmtime-first SDK for authors to make original
equivalents of the full range of After Effects, Premiere Pro and Photoshop plugin workflows. Design the
EffectCraft, FilmCraft and PhotoCraft adapters together, then exercise a fourth Craft host. Local packages
and consent only. The SDK has no store, catalogue, distribution or guest network capability.

## 1. Present path and removal order

**Observation.** Desktop startup scans configured Wasm, loads library installs and optionally scans effect helpers.
The same host constructs headless sessions, including the loader hooks. The native registry finds built-ins first,
then scans plugin specs. Stack assembly drops unresolved ids. **Inference.** This would bypass a saved placement if
a kit binding were represented solely by a registered spec.
`plugins-effectcraft/apps/effectcraft/src/main.rs:572` · `plugins-effectcraft/crates/host/src/lib.rs:102`
`plugins-effectcraft/crates/host/src/lib.rs:136` · `plugins-effectcraft/crates/effects/src/lib.rs:805`
`plugins-effectcraft/crates/render/src/pipeline.rs:907`

- **`plugin::{wasm_available,load_wasm,loader,preview}`** **Observation.** Runs Wasmi guest exports to read the
  manifest, registers specs or runs an unregistered library preview [L1] **Proposal.** Replace with local package
  inspection, off-by-default entry activation and private ticket preview. P3, delete P8
- **`WasmPlugin`, ABI v1/v2, its flat params, padding and frame packing** **Observation.** Uses pooled Wasmi instances.
  Loader rejects layer, text and other v2-only parameter types [L1] **Proposal.** Delete after parity. Use typed
  params, extent and scoped leases. No guest ABI bridge. P8
- **`EffectPlugin`, `PluginHost`, `RenderHost`, frame/image/param types** **Observation.** Wasm and helper effects
  implement the trait. Host translates legacy reads [L2] **Proposal.** Delete plugin ABI. Preserve native `EffectHost`
  paths, replace guest reads with resolved ports at P4. Delete P8
- **`register_plugin`, `SLOTS`, `plugin_specs`, trampolines, lookup** **Observation.** 1,024 process-lifetime
  OnceLock slots and leaked specs feed native discovery. Specs are float CPU [L2] **Proposal.** Delete after P3 binds
  through session registry of local entries and explicit placement dispatch. P8
- **`reads_other_times` per effect id** **Observation.** Effects and render cache consult global plug-in registration
  [L3] **Proposal.** Replace with sealed dependency closure per placement. Preserve native temporal classification. P4,
  delete P8
- **`run_slot`, `plugin_error` ** **Observation.** Clones before mutation, returns original on error, clears an error
  by manifest id on successful render [L2] **Proposal.** Replace with fallible private output and scoped diagnostics
  before any selectable kit placement. P1/P3, delete P8
- **`crates/helper-host` effect discovery, client/callbacks, serve, wire, blocklist** **Observation.** Native programs
  register through the same slots and answer pixel callbacks [L4] **Proposal.** Delete effect protocol and opt-in boot.
  Implement supported behavior via kit. Audit/separate hardware video code before cutting shared transport. P8
- **`Session::{plugin_loader,plugin_previewer,helpers,plugins_dir}`** **Observation.** `host::session` installs hooks,
  commands and library use them [L5] **Proposal.** Replace with one local kit port for desktop/headless. Remove legacy
  commands, launch hooks and Cargo edges at P8
- **`library.*`, Settings library, stock installer/examples** **Observation.** Installs and loads catalog downloads
  [L5] **Proposal.** Delete publishing/distribution UI and implementation at cutover. Local inspection and consent land
  in P3
- **Script-based plugin panels and startup/shutdown registration** **Observation.** Script install, restored docks and
  automatic lifecycle commands are separate from explicit script execution [L6] **Proposal.** Replace
  persistent/auto-run extension entry points with opt-in kit panels/actions/jobs at P7/P8. Keep explicit native
  scripting and project expressions

**Observation — removal anchors.**

- [L1] `plugins-effectcraft/crates/plugin/src/lib.rs:33`, `plugins-effectcraft/crates/plugin/src/lib.rs:74`,
  `plugins-effectcraft/crates/plugin/src/wasm.rs:119`, `plugins-effectcraft/crates/plugin/src/wasm.rs:321`,
  `plugins-effectcraft/Cargo.toml:89`.
- [L2] `plugins-effectcraft/crates/effects/src/plugin.rs:296`, `plugins-effectcraft/crates/effects/src/plugin.rs:395`,
  `plugins-effectcraft/crates/effects/src/plugin.rs:424`, `plugins-effectcraft/crates/effects/src/plugin.rs:504`,
  `plugins-effectcraft/crates/effects/src/plugin.rs:659`, `plugins-effectcraft/crates/effects/src/plugin.rs:706`.
- [L3] `plugins-effectcraft/crates/render/src/cache.rs:822`, `plugins-effectcraft/crates/effects/src/lib.rs:1299`,
  `plugins-effectcraft/crates/render/src/cache/dependencies.rs:16`.
- [L4] `plugins-effectcraft/crates/helper-host/src/lib.rs:28`,
`plugins-effectcraft/crates/helper-host/src/lib.rs:114`,
  `plugins-effectcraft/crates/helper-host/src/lib.rs:124`,
  `plugins-effectcraft/crates/helper-host/src/video/mod.rs:29`,
  `plugins-effectcraft/crates/helper-host/src/client.rs:528`,
  `plugins-effectcraft/crates/helper-host/src/client.rs:572`,
  `plugins-effectcraft/crates/helper-host/src/serve.rs:215`.
- [L5] `plugins-effectcraft/crates/host/src/lib.rs:102`, `plugins-effectcraft/crates/host/src/lib.rs:153`,
  `plugins-effectcraft/crates/engine/src/lib.rs:222`, `plugins-effectcraft/crates/engine/src/cmd/effect.rs:36`,
  `plugins-effectcraft/crates/engine/src/system/library.rs:34`,
  `plugins-effectcraft/crates/engine/src/system/library.rs:559`,
  `plugins-effectcraft/crates/ui-egui/src/panels/settings.rs:696`, `plugins-effectcraft/crates/host/Cargo.toml:20`.
- [L6] `plugins-effectcraft/crates/engine/src/cmd/scripts.rs:223`,
`plugins-effectcraft/crates/engine/src/cmd/scripts.rs:336`,
  `plugins-effectcraft/crates/engine/src/cmd/scripts.rs:423`, `plugins-effectcraft/crates/ui-egui/src/dock_ui.rs:245`,
  `plugins-effectcraft/apps/effectcraft/src/main.rs:597`, `plugins-effectcraft/crates/engine/src/lib.rs:220`.

**Observation — comparison.** The selected loader, effect slots, helper, host and library paths have no end-to-end
diff between `c365cc90aa69` and `212e73e0a0af`. Those anchors therefore describe both revisions for these paths.
**Proposal.** Use the old kit only for behavioral fixtures. Reuse no old runtime or permission machinery. Build
the kit adapter privately with one active system per project. Cut production registration only after equivalent
supported controls, time, local panel and typed document paths work. Old guest records remain readable and off.
Rollback uses the prior application only on separate pre-cutover project copies. Protect new format files at P2.

## 2. Pixel consumers and publication gates

**Proposal.** A driver captures a consumer-scoped ticket and either returns qualified pixels or a typed error.
A source-scope route skips the enclosing occurrence's effects by definition. A nested comp is still a driver
where its own effects contribute. A frozen route uses an intentionally historical or adopted rendition and
labels it accordingly. Refusal happens before the consumer publishes. The fixtures below exercise each sink.

- **Comp thumbnail [R1]** **Observation.** Separate render closure and content key, RGBA8 over background **Proposal.**
  Driver at thumbnail demand. Revoke after job capture, before texture update. Old magenta must never land as current
- **Raw footage thumbnail [R1]** **Observation.** Footage arm requests the media directly **Proposal.** Source scope.
  Same clip in a magenta-effect comp leaves item thumbnail unchanged. Relink must invalidate it
- **Scopes [R2]** **Observation.** Separately renders scaled comp, composites background, feeds scope calculation
  **Proposal.** Driver. Shift red-only plugin to blue-only with same footage, inspect RGB trace after cache warm and
  after revoke
- **Take/show snapshot [R3]** **Observation.** Capture stores independent image, time, scale and encoding, show toggles
  display **Proposal.** Driver to capture, frozen historical view afterward if permitted. Fail a second capture. The
  old snapshot keeps its time and historical badge
- **Locked viewer and side panes [R4]** **Observation.** Lock retains comp selection. Frame requests and side-picture
  retention are independent of active pane **Proposal.** Driver per pane admission and view. Lock A, open B,
  change/revoke A, switch views. Old A or B must never flash as current in locked A
- **Local viewer + layer/disk cache [R5]** **Observation.** Native viewer can return cached pixels before rendering
  **Proposal.** Driver on hit/miss. Seed RAM and disk with distinguishable old digest, then reopen, undo, upgrade and
  revoke. Check final texture and disk insertion
- **Background frame reply [R6]** **Observation.** Worker reconstitutes renderer, may retry deferred passes, replies
  with pixels/id; web can store them **Proposal.** Refuse affected closures until worker approval and reply proof are
  qualified. Afterwards driver; inject late old-authority reply, check cache and UI
- **Expression `sampleImage` [R7]** **Observation.** Thread-local cache with pre/post paths from fresh renderer; post
  maps effected shape coordinates **Proposal.** Driver for post, source scope for pre with nested-driver rule. Revoke
  sampled peer with unchanged caller. A dependent layer cannot evaluate as fresh zero
- **Auto-trace / raw tracking [R8]** **Observation.** Calls tracking source, which may decode original directly or read
  layer source (including nested comp) **Proposal.** Source scope at outer layer. Outer glow changes no contour. Put it
  inside a precomp; its failure must prevent the mask edit, including work area
- **Layer panel, effect probes and native analysis [R9]** **Observation.** Can read the prefix directly; camera
  tracking and Roto call `layer_input` **Proposal.** Driver for effected prefixes. Warm a probe then change earlier
  placement at same frame; pick/solve/freeze must see changed data or refuse
- **Save Frame / Copy Frame [R10]** **Observation.** Separate synchronous render and PNG/clipboard routes **Proposal.**
  Driver. Deny a peer after staging. Check existing PNG and clipboard bytes remain untouched
- **Create Proxy / pre-render [R11]** **Observation.** Comp job renders still/movie and post-render may Set Proxy or
  replace usage **Proposal.** Driver to bake. Frozen only for matching, explicitly adopted bake. Change dependent comp
  between render and attach; old file stays unattached
- **Queue raster / direct H.264 [R12]** **Observation.** RGBA conversion and distinct direct packed YUV branch
  **Proposal.** Driver for CPU and qualified GPU. Refuse direct branch until its plane wrapper is checked. Forge
  same-size YUV backing at encoder boundary
- **Skip existing image sequence [R13]** **Observation.** Frame existence alone omits rendering **Proposal.** Driver
  for files actually made. Refuse reuse for affected work until manifest, digest and exact output coverage verify.
  Place old valid PNG at frame 5
- **Layered PSD/EXR [R14]** **Observation.** Full composite plus isolated per-layer rerenders with changed solo,
  opacity and blend, excludes adjustments **Proposal.** Driver for full and qualified per-layer extraction. Otherwise
  refuse or explicit flat bake. Reopen asymmetric matte/adjustment fixture and recompose
- **Lottie / structural export [R15]** **Observation.** Serializes comp via structural export **Proposal.** Refuse
  affected structure if raster placement meaning would disappear. Verify action reports layer and writes no file
- **Template poster [R16]** **Observation.** Template packs render posters; fallback can use a default Session
  **Proposal.** Driver for current poster. Omit/mark unavailable on failure. Reopen editable archive after missing
  digest
- **Puppet overlay [R17]** **Observation.** Separate prefix consumer builds pin overlay from sampled input
  **Proposal.** Driver. Revoke prefix during mesh build. Stale geometry cannot drive a drag
- **Content-aware fill [R18]** **Observation.** Reads a masked prefix; missing input can look like an all-hole frame
  **Proposal.** Source scope before outer effects, with driver for nested comp. Break inner input and assert no new
  fill layer

**Observation — handoff anchors.**

- [R1] `plugins-effectcraft/crates/engine/src/session/render.rs:87`,
  `plugins-effectcraft/crates/engine/src/session/render.rs:119`,
  `plugins-effectcraft/crates/engine/src/session/render.rs:162`,
  `plugins-effectcraft/crates/ui-egui/src/panels/project.rs:234`.
- [R2] `plugins-effectcraft/crates/engine/src/cmd/panels_cmds.rs:166`,
  `plugins-effectcraft/crates/ui-egui/src/panels/scopes_panel.rs:109`.
- [R3] `plugins-effectcraft/crates/engine/src/cmd/viewer_cmds.rs:157`,
  `plugins-effectcraft/crates/engine/src/cmd/viewer_cmds.rs:178`.
- [R4] `plugins-effectcraft/crates/ui-egui/src/panels/viewers.rs:114`,
  `plugins-effectcraft/crates/ui-egui/src/panels/viewers.rs:288`,
  `plugins-effectcraft/crates/ui-egui/src/app/viewer_frames.rs:282`,
  `plugins-effectcraft/crates/ui-egui/src/panels/viewer/multiview.rs:235`.
- [R5] `plugins-effectcraft/crates/ui-egui/src/frames.rs:2152`,
  `plugins-effectcraft/crates/ui-egui/src/frames.rs:2245`, `plugins-effectcraft/crates/render/src/pipeline.rs:1651`.
- [R6] `plugins-effectcraft/crates/engine/src/background/remote.rs:408`,
  `plugins-effectcraft/crates/engine/src/background/remote.rs:456`,
  `plugins-effectcraft/crates/engine/src/background/remote.rs:489`,
  `plugins-effectcraft/apps/effectcraft-web/src/frames.rs:210`,
  `plugins-effectcraft/apps/effectcraft-web/src/frames.rs:475`.
- [R7] `plugins-effectcraft/crates/expr/src/sample.rs:34`, `plugins-effectcraft/crates/expr/src/sample.rs:65`,
  `plugins-effectcraft/crates/expr/src/sample.rs:94`, `plugins-effectcraft/crates/expr/src/host.rs:604`.
- [R8] `plugins-effectcraft/crates/engine/src/cmd/autotrace.rs:108`,
  `plugins-effectcraft/crates/engine/src/cmd/autotrace.rs:161`,
  `plugins-effectcraft/crates/engine/src/analysis/tracking.rs:172`.
- [R9] `plugins-effectcraft/crates/render/src/pipeline.rs:1673`,
  `plugins-effectcraft/crates/engine/src/cmd/effect.rs:387`,
  `plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:195`,
  `plugins-effectcraft/crates/engine/src/analysis/roto.rs:538`.
- [R10] `plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:273`,
  `plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:294`.
- [R11] `plugins-effectcraft/crates/engine/src/cmd/proxy.rs:172`,
  `plugins-effectcraft/crates/engine/src/render_queue.rs:876`,
  `plugins-effectcraft/crates/engine/src/render_queue.rs:952`.
- [R12] `plugins-effectcraft/crates/export/src/pipeline.rs:889`,
  `plugins-effectcraft/crates/export/src/encode.rs:386`, `plugins-effectcraft/crates/host/src/lib.rs:47`.
- [R13] `plugins-effectcraft/crates/export/src/lib.rs:376`, `plugins-effectcraft/crates/export/src/lib.rs:388`.
- [R14] `plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:50`,
  `plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:116`,
  `plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:165`.
- [R15] `plugins-effectcraft/crates/engine/src/cmd/lottie.rs:9`.
- [R16] `plugins-effectcraft/crates/engine/src/home/templates.rs:843`,
  `plugins-effectcraft/crates/engine/src/home/templates.rs:501`,
  `plugins-effectcraft/crates/engine/src/home/templates.rs:900`,
  `plugins-effectcraft/crates/engine/src/cmd/essential.rs:886`.
- [R17] `plugins-effectcraft/crates/engine/src/cmd/puppet.rs:38`,
`plugins-effectcraft/crates/engine/src/cmd/puppet.rs:54`.
- [R18] `plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:111`.

**Proposal — layered delivery.** Resolve peer dependencies against the original graph and retain the result on
the effect-bearing layer. Derive isolated planes from approved stage/backdrop cuts. Do an independent, format-specific
recomposite (channels, premultiplication, masks, matte, order, profile, opacity and blend). Require both the promised
editable semantics and fidelity. Unary arity is insufficient. A displaced semitransparent peer, clipped matte and
adjustment above both must fail if the clone changes the prefix or cannot express the backdrop. D13d owns this gate.

## 3. A2-O1 — peer stage fidelity under stretch

**Observation.** At current time, `RenderHost::layer_input` goes through `EffectCtx::layer_param`. That path can
choose raw source, masks or effected content. At another time it maps Source and Masks to the same `false` and adds
a layer-time delta directly to composition seconds. `FxHost::layer_at(false)` reads raw source for self and
`layer_input(...,0)` for a different layer. The latter starts with `effect_source`, applies masks and rebases.
For comp-space effects `effect_source` applies placement geometry before the stack. Further, `FxHost::pixels`
takes geometry from its stored current context even when the requested buffer came from `ctx.at(t)`.
`plugins-effectcraft/crates/effects/src/plugin.rs:665` · `plugins-effectcraft/crates/effects/src/lib.rs:661`
`plugins-effectcraft/crates/render/src/fx_host.rs:22` · `plugins-effectcraft/crates/render/src/fx_host.rs:70`
`plugins-effectcraft/crates/render/src/fx_host.rs:170` · `plugins-effectcraft/crates/render/src/pipeline.rs:1490`
`plugins-effectcraft/crates/render/src/pipeline.rs:1708`

**Observation.** `Layer::layer_time` and `comp_time` map stretch. `EvalCtx::source_time` applies time-remap or
protected-region mapping. `nested_time` additionally handles preserved frame rate. Property sampling has a
precise layer-time path. The self-read path maps the old layer clock back via `comp_time`, unlike the peer branch.
`plugins-effectcraft/crates/project/src/layer.rs:715` · `plugins-effectcraft/crates/render/src/eval.rs:100`
`plugins-effectcraft/crates/render/src/eval.rs:144` · `plugins-effectcraft/crates/render/src/eval.rs:162`
`plugins-effectcraft/crates/render/src/fx_host.rs:112` · `plugins-effectcraft/crates/render/src/fx_host.rs:147`

**Inference — verdict: fails at the pin.** A peer's masked-out red pixel is visible at current Source and
disappears at off-time Source. The old layer-seconds delta also seeks the wrong composition time under stretch.
At 200% stretch one comp-frame step advances half that duration on the layer clock; adding that smaller
delta to comp time is wrong. Animated bounds, parent transforms and nested instance overrides can reveal the stale
grid independently.

**Proposal — P4 native stage read.** Introduce one typed read in `render/src/pipeline.rs`, used by the new adapter
and the driver. Keep the native boolean helpers for built-ins. Expand against a requested-time `EvalCtx`, with
immutable nested occurrence path and overrides. Stage cuts, under the admitted media/colour policy:

- `Source` uses `layer_source` and the resolved physical support. It applies neither outer masks nor outer effects.
- `Masked` uses layer-local `masked_source` with requested-time mask geometry. Return that grid before any
  comp-space promotion. It differs from `layer_input(0)` for affected shapes.
- `BeforePlacement` is the input at the named stack occurrence, including exactly the enabled prefix in native
  effect space. Current self uses the live upstream lease only when grid, stage and full identity agree.
  Off-time rebuilds the prefix. For a peer prefix require an explicit stop occurrence. Include native comp-space
  promotion where required by the prefix, with its grid tagged.
- `PeerContent` uses peer content after effects and before its compositor blend/opacity and styles. Preserve
  its native effect grid and time. This is a layer parameter effect owning one layer's result under X1.
  An effected shape stack already promoted to comp space cannot serve a promised unplaced endpoint; refuse that
  profile.
  Treat camera-rendered model results as a separate explicit projection, never generic Source.

**Proposal — P4 glue.** Map `Current` and `LocalFrame(k)` on the containing comp clock (preserve sample phase);
run the phase-aware mask, effect time and retime separately for each occurrence. For `SourceOrdinal`,
`SourceTime` and `Anchor` build support against the selected rendition index and admit only Source in this phase.
Use half-open occurrence support, explicit legal edge policy and ordered contributor sets. Seal prefix, grid,
origin, scale, field, shutter, support and clocks. Bound depth eight, at most 256 transitive needs, 32 local
samples within ±10 s and four anchors. Detect dependency cycles before submitting; runtime expression reads
that cannot be declared/probed must fail closed. Never recycle a padded target grid as proof of a peer grid.

**Proposal — deciding fixture.** Two instances of the same 25 fps nested comp, distinct keyed overrides and
200% stretch. Outer frame 5 maps to inner 2.5, or 2 when preserving nested rate. Use a labelled visible green
pixel, a masked-out raw red pixel, a prefix that paints green blue and a later peer effect that paints blue
yellow. Sample current and neighbours, including a subframe, with scrambled warm and cold order. Preserve red
only in Source, blue at BeforePlacement and yellow at PeerContent, with distinct grid sentinels at each time.
Top-level placement offsets and opacity must affect the final compositor without contaminating a layer-space
peer read. Check CPU/GPU placements, exported pixels, a held key at a fractional stretch boundary, and
stage-cache swaps. Native 2D footage/ordinary layers have distinct seams for the proposed cuts. Collapsed
3D, adjustments and every unqualified shape profile remain open until their own stage/space experiment.

## 4. D13e-EC / A2-O2 — identify the picture that reached the writer

**Observation — trace of a normal MP4 packet picture.**

1. `source_with` chooses nested/override or footage paths and delegates through `footage_picture_of`. That
   chooses proxy versus original and mapped source time. The 8-bit path can independently ask for `frame8`.
   `plugins-effectcraft/crates/render/src/pipeline.rs:1000` · `plugins-effectcraft/crates/render/src/pipeline.rs:1064`
   `plugins-effectcraft/crates/render/src/pipeline.rs:1094` · `plugins-effectcraft/crates/render/src/pipeline.rs:1198`
2. `MediaPool::frame_with` enters `frame_sized` and the pool. `locate` first derives a **nominal** ordinal and
   asks at a quarter frame of the interpreted native rate. The converted cache keys on path, that ordinal,
   interpretation, format and size. A cache hit reports file reads and returns backing, without an actual id.
   `plugins-effectcraft/crates/media/src/pool.rs:989` · `plugins-effectcraft/crates/media/src/pool.rs:1351`
   `plugins-effectcraft/crates/media/src/pool.rs:1384` · `plugins-effectcraft/crates/media/src/pool.rs:1502`
   `plugins-effectcraft/crates/media/src/pool.rs:2007`
3. `decode_media` requests a `VideoFrame`. `CraftMediaSource` maps to container units, picks MP4 presentation
   sample and target PTS, feeds packets in decode order, then collects decoder frames. `push_decoded` stores
   the emitted PTS (missing becomes zero), converting it to a Tick, and the cache matches PTS/quality.
   If the target is absent, the native path can return the latest earlier picture or first cached picture.
   `plugins-effectcraft/crates/media/src/pool.rs:1876`
   `plugins-effectcraft/crates/media/src/craft_source.rs:293`
   `plugins-effectcraft/crates/media/src/craft_source.rs:1961`
   `plugins-effectcraft/crates/media/src/craft_source.rs:2030`
   `plugins-effectcraft/crates/media/src/craft_source.rs:2056`
   `plugins-effectcraft/crates/media/src/craft_source.rs:2501`
4. `decode_media` converts the delivered picture to Q8 or float pixels without propagating PTS. The
   blend path caches by requested positions and can skip a bad contributor, then divides by survivors.
   Prefix/content caches retain `Buf` and source-file facts. Neither identifies a decoded picture.
   `plugins-effectcraft/crates/media/src/pool.rs:1876` · `plugins-effectcraft/crates/render/src/pipeline.rs:1380`
   `plugins-effectcraft/crates/render/src/pipeline.rs:1425` · `plugins-effectcraft/crates/render/src/pipeline.rs:1651`
5. At 8 bpc and eligible H.264 progressive size, `Cx::yuv420_frame` gets the GPU walk's YUV conversion as
   bytes. It validates size. `encode.rs` hands packed Y/U/V to `encode_yuv420`. The GPU stages and reads back
   encoded input planes; it bypasses ordinary float-frame final processing. There is no picture receipt
   attached to what the encoder consumes.
   `plugins-effectcraft/crates/export/src/pipeline.rs:889` · `plugins-effectcraft/crates/export/src/pipeline.rs:928`
   `plugins-effectcraft/crates/gpu/src/lib.rs:415` · `plugins-effectcraft/crates/gpu/src/yuv.rs:142`
   `plugins-effectcraft/crates/export/src/encode.rs:170` · `plugins-effectcraft/crates/export/src/encode.rs:386`

**Inference — verdict: fails at the pin.** A legal VFR target can alias before demux and an exact request can get
a different decoded frame. File or request identity alone cannot prove delivery. Retained actual identity is
feasible without a second decode for container/decoder paths that can uniquely identify output; the hardware,
timestamps-with-ties and alternate decoder cases stay unknown until qualified.

**Proposal — P4 receipt.** Build an immutable presentation-order index per source generation, rendition and
selected track, reusing container data. Include exact PTS, duration/end, stream/edit-list mapping and unique
sample/access-unit ordinal. Distinguish nominal interpreted sampling adaptation from exact source reads.
Keep native mapping as a separately versioned profile for `Current`. Match decoder-emitted token to its
index row during reorder and flush. Permit an emitted PTS match only if unique and corroborated in that
decoder profile. For synchronous one-picture samples tie packet identity to its actual successful decode.
Missing, duplicate/ambiguous, substituted or degraded pictures refuse strict reads before conversion. Extend
the shared media API where the decoder cannot propagate an opaque tag. Never manufacture it at the caller.

**Proposal — propagate the same lease.** Create the receipt at decoded backing allocation. Include rendition
generation, index revision, exact ticket support, actual emitted token, quality and content identity. Bind
content identity to immutable source bytes plus decode profile and actual token for in-process reuse. For a
persisted or independently transported plane, validate a digest of its actual bytes and layout, computed while
converting/writing if possible. Never hash the request and call it pixel proof. Conversion, rebase, masks,
blends, prefix caches and compositor each derive a receipt from actual parents and actual transform/layout.
Represent ordered bracket/mix contributors even if the resulting pixels match. A proxy has its own generation;
a composition proxy also needs an explicit qualified bake from P5, as its decode identity alone proves only
the proxy picture. Revoke or relink before cache fill, submission, hit or handoff invalidates each affected use.

**Proposal — P5/P6 encoder gate.** Carry typed `QualifiedPlane` beside the backing through native GPU upload,
the compositor and converted YUV/RGBA buffer. Keep the receipt and its backing inseparable across the encoder
call, mux and final-set commit. Track output sample index and encoding/profile separately from source PTS.
A receipt copied onto different backing fails. For known-good old paths with no affected closure, keep native
fall-throughs. For affected paths only a separately qualified equivalent CPU/GPU route may replace a decline.

**Proposal — deciding test.** Use 25 fps composition and VFR source labels at exact milliseconds
`[0,30,75,100,155]` with reordered packets and unequal dwell. At comp 80 ms, no stretch or interpolation, make
the intended source read select 75; sabotage delivery with the intact same-size 30 picture while keeping the
request and file unchanged. Strict receipt acquisition must reject; separately substitute the earlier backing
at the converted-plane cache and at packed YUV handoff. Run warm/cold/shuffled, with original and deliberately
different labelled proxy, CPU sequence and eligible 8-bit direct H.264. Decode the **test output** for labels
after success, with robust intra-tile luma bands; verify in production no duplicate source decode for checking.
Check 79 ms exact-source demand separately: the current nominal quarter-frame mapping can request 50 ms.
At failure the user sees the affected stage, expected and actual authorized identities, and no committed output.

**Derivation — incremental cost (proposed example).** A packed index row with three 64-bit fields (start, end,
sample token) plus two 32-bit fields (flags, segment) is 32 bytes. A 4-byte compact reverse entry per sample
makes 36 bytes/picture when the container cannot supply it. At 216,000 pictures (one hour nominally 60 fps)
that is 7,776,000 bytes ≈ 7.42 MiB per rendition; two equal renditions ≈ 14.83 MiB. Track rational unit and
generation live once per table; wider/complex timing storage and indexing scratch are separately charged. Walk
container rows once with already sorted presentation data, or sort an ordinal vector O(N log N) when needed.
A budget of 128 bytes per live receipt wrapper is 640 bytes for five source leases, excluding graph edges and
digest arrays. This design adds zero required pixel copies or verification decodes. It may add hashing bandwidth
and can extend residency. One distinct UHD 8-bit 4:2:0 payload is 12,441,600 bytes (11.87 MiB); P6 retains packed
readback and staged device data only through fence/encoder ownership. Holding one displaced float plane costs
126.5625 MiB at RGBA32F. Measure actual decoder/storage and in-flight peaks for each admitted profile.

## 5. Failure, per consumer and placement

**Observation.** The old warning looks up error by plugin id, even though the UI hover has group Uid.
Queue startup checks protected/missing paths and snapshots project work; finish can apply proxy/import
post-actions. Native output creation can open the destination directly; memory sinks publish each finished file.
`plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/panel.rs:226`
`plugins-effectcraft/crates/engine/src/render_queue.rs:705` ·
`plugins-effectcraft/crates/engine/src/render_queue.rs:751`
`plugins-effectcraft/crates/engine/src/render_queue.rs:876` · `plugins-effectcraft/crates/export/src/out.rs:18`
`plugins-effectcraft/crates/export/src/out.rs:36`

**Proposal — D04 with A3 revisions.** Capture document/snapshot identity, nested occurrence path plus group Uid,
root authority, evaluation generation, route, target demand, format, sample, deadline and one consumer. Bind
authored keys and parameter evaluator to the snapshot. Run the bounded planner and separately admit any
probe rounds. Resolve inputs after declaration and provisionally reserve each decode. Seal clocks, stages,
emitted receipts and actual grids before the run. Recheck authority, closure revisions and
cancellation at hit, insertion, submission and publication. Keep computed pixels private until validated for
finite/domain rules, layout, extent and full coverage. Check and publish once on the original consumer's path.

**Proposal — ownership.** Session owns a reducer keyed by occurrence × evaluation generation × route, with
ticket ids under the key to distinguish independent views/jobs. Workers return typed terminal events. Ready
owns an eligible receipt, Pending owns a request, Failed owns a bounded cause/first failed stage. Missing,
Disabled and Denied derive from the saved placement and local activation/grants. Stale and Cancelled are
ticket terminal verdicts, never reusable pixels. Project holds authored intent and unresolved placement facts.
On reopen re-evaluate transient status. Effect Controls shows selected occurrence/route, viewers label an
authorized historical or stale preview or show unavailable, render queue names affected occurrence/time/module,
and automation returns a structured result. No stale preview supplies analysis, expressions, export or edits.

**Proposal — settlement.** Identical work may serve several consumers. Recheck each ticket separately; revoking
a waiter cannot cancel unrelated authorized use. A frozen queue snapshot can outlive unrelated live edits,
while current grants, the snapshot's own dependencies and cancellation still govern it. A proxy-attachment or
edit rechecks the live target again. Cancellation closes publication immediately. Kill of a runner does not
recall submitted GPU/native work. Keep outstanding buffers/memory charged until fence, worker teardown or
writer retirement. Drop late success without clearing another route's diagnostic.

**Proposal — final gate.** Preflight visible dependency closure and output paths. Deliberate, saved placement
bypass is an authored state and changes the key. Missing implementation, package disablement and permission
revocation cannot turn a requested live effect into intentional bypass. Require matching rendition equivalence
for demand, coverage, stage, format, ownership and current output authority; otherwise fail. Stage private
outputs including the sidecar/sequence set. Commit through one broker authority fence using an atomic
handoff where the destination supports it or a recovery journal and consumer-visible commit marker on admitted
sets. Refuse publication on sinks that cannot meet the declared set semantics. Reconcile before Done and
before any post-render edit. A same-size, pre-existing file is insufficient.

**Proposal — end-to-end failure fixture.** Place one digest twice and nest one instance again. A trap on A and
a success on B must yield independent diagnostics. Revoke A's active grant during a warm disk hit, during GPU
submission and after the last plane has reached a private encoder. Assert no fresh read and no visible set at
the sink. An unrelated live rename leaves an independently queued authorized snapshot valid. Undo a bypass or
migration while its old worker is in flight and assert that its late result cannot become current.

## 6. Durable placement and editable transactions

**Observation.** Effect groups have Uids, enabled state and parameter children. JSON writes through
`Project::to_file_json_with_view`, loads through `from_json_repaired` with schema validation, and EC's XML
interchange maps JSON values. File open runs project replacement/upgrades. Session edits and undo/redo
carry project changes. The file serializer and upgrade path are real qualification points.
`plugins-effectcraft/crates/project/src/props.rs:171` · `plugins-effectcraft/crates/project/src/props.rs:258`
`plugins-effectcraft/crates/project/src/item.rs:372` · `plugins-effectcraft/crates/project/src/item.rs:398`
`plugins-effectcraft/crates/engine/src/interchange/xml_project.rs:1`
`plugins-effectcraft/crates/engine/src/cmd/file.rs:42` · `plugins-effectcraft/crates/engine/src/cmd/file.rs:113`
`plugins-effectcraft/crates/engine/src/session/edit.rs:12` ·
`plugins-effectcraft/crates/engine/src/session/edit.rs:164`
`plugins-effectcraft/crates/engine/src/session/edit.rs:333`

**Proposal.** Store a versioned `craftPlacement` payload on its effect group in `project/src/props.rs`, retaining
UID and order. Persist SDK/record version, entry and contract/slot version, exact package digest and state
schema, bounded opaque payload, authored values, port bindings, display schema/unknown fields, enabled intent,
and linked explicitly adopted output provenance. Use native property/key storage for representable fields.
Runtime occurrence path is derived when traversing nested instances. Never persist grants in the project.
Old guest match ids are preserved as inert unavailable effect records with their original parameters. No
translation into runnable kit placements. Unknown new fields must survive save/import/undo without guest access.

**Proposal.** P2 freezes no version numbers before format qualification. Require prior readers either to preserve
the record losslessly or reject the newer document before overwriting. A newer reader with an unknown bounded
payload keeps opaque bytes and unresolved intent. Use the native JSON/XML and autosave/recovery paths and update
specialized property comparison and render-hashing code. Duplicate allocates new placement/parameter IDs and
remaps ports through existing layer-id copying rules. Disable placement is an undoable authored bypass. Local
disable/revoke invalidates execution outside document history. Re-enable requires current authority. A migration
builds a bounded proposal from the previous record, validates against pinned old/new digests and limits, then
one edit replaces the payload and mapping. Undo restores the exact old digest and original opaque data.
Reopen without installed bytes still allows editing, moving, deleting and saving the unresolved placement.

**Proposal.** For plugins proposing captures, keyframes, masks or paths, route authorized deltas through
`Session::edit` on the UI/session side. Capture a revision-bound target, resolve stable property and layer IDs
with scope checks, privately construct the proposal and recheck authority/revision before one edit. For multiple
job variations, keep sealed candidate pixels and coverage after guest teardown. Preview tickets there are review
only. Adoption revalidates review generation, inserts one new generated layer/media record, stores accepted pixels
and coverage independently as scoped project data and creates one undo step. The proposed plugin path requires
separate qualification from native tracking and Roto.

## 7. GPU entry and accounting

**Observation.** `FootagePicture` carries image, conversion, scale and effect offset. `upload_picture` shares the
texture but clones/converts CPU pixels on qualified misses with a conversion. The GPU layer stack may start from
that upload or from a CPU-computed prefix. `GpuFx::gpu` batches native GPU effects. `GpuFx::cpu` downloads,
runs CPU work and uploads, except in resident-only mode, where it clears the target and the caller declines.
The ordinary GPU comp returns a readback image. Direct H.264 avoids the RGBA round trip, and performs a YUV
readback to the CPU encoder.
`plugins-effectcraft/crates/render/src/pipeline.rs:32` · `plugins-effectcraft/crates/render/src/pipeline.rs:1221`
`plugins-effectcraft/crates/gpu/src/context.rs:1808` · `plugins-effectcraft/crates/gpu/src/walk.rs:366`
`plugins-effectcraft/crates/gpu/src/effects.rs:179` · `plugins-effectcraft/crates/gpu/src/effects.rs:189`
`plugins-effectcraft/crates/gpu/src/effects.rs:212` · `plugins-effectcraft/crates/gpu/src/lib.rs:260`
`plugins-effectcraft/crates/gpu/src/yuv.rs:142`

**Proposal.** Insert dynamic planned steps in `Renderer::run_effect_stack` at placement order before native spec
lookup drops unresolved types. Extend the native CPU and GPU `FxTarget` dispatch with a fallible kit step.
Lower graphs to revisioned host kernels using the sealed resource/footprint schedule. Shader passes use
validated code, explicit read ports, bounded dispatch and host-owned textures/uniforms. Lease the negotiated
input backing with its profile, alpha, origin, scale, grid and auxiliary planes. Keep conversion a first-class
node. Use equivalent resident conversion where qualified; otherwise meter existing conversion and upload.
Plug-in guest commands never see EC/wgpu objects. Use private textures, fences, validation and receipt
publication at the actual downstream target. A CPU custom kernel stages bounded tiles or refuses. Qualify
renderer selection including a restart on the original snapshot, with a different route receipt; count GPU
work already submitted. Reject mixed/unsupported routes where demand cannot be met.

**Derivation — worked bounds, not measurements.** Five UHD inputs plus distinct output are 379.6875 MiB
RGBA16F or 759.375 MiB RGBA32F. Six newly allocated 16F planes exceed the default 256 MiB device allocation.
Full-image 32F guest memory plus five host inputs is 1,392.1875 MiB. Distinct host output gives 1,518.75 MiB.
A 256² tile, eight-pixel halo, five 272² input tiles plus one 256² output costs 6,967,296 bytes per worker.
Six host planes plus four worker sets is 785.953125 MiB, or 812.53125 MiB with four extra staging sets.
These are live-plane subtotals. Charge decoder surfaces, intermediates, reserved instance maxima, conversions,
transfer and retiring work separately. Retire `t−2` after its actual last reader/fence. A five-frame 3×3 UHD
gather would visit 373,248,000 texels, above 268,435,456. Tiling cannot reset work counters. Require exact
qualified lowering, CPU offline fallback or refusal. Near-native requires D10 matching and measured p95/deadline;
guest planning and all transport/reset cost count even for the resident graph/shader case.

## 8. Ordered patches and acceptance

**Proposal.** Each step is a reviewable change on its own. Keep the kit private with disposable records until format
and full sink coverage are qualified. P1–P7 can develop in that profile; P8 is the sole production cutover.
Paths below are relative to `plugins-effectcraft/`, and P references name proposals.

- **P1 · Foundation — typed demands, results and refusal.** Native `crates/render/src/{pipeline,eval,cache}.rs`,
  `crates/engine/src/{lib,session/render,output_guard}.rs`, `crates/host/src/lib.rs`,
  `crates/ui-egui/src/panels/effect_controls/panel.rs`. Add fallible dispatch/result on both walks, event reducer,
  current-authority callback and sink policy. Glue factory gives each consumer a distinct ticket. Keep native
  effect output and pre-plugin formats. Check two same-entry groups fail/succeed independently. Mock gap:
  cache-served viewer hit bypasses stack dispatch. Keep all unqualified plugin sinks closed here.
- **P2 · Foundation — reader and history before durable writer.** Native
`crates/project/src/{props,layer,item,limits}.rs`,
  `crates/engine/src/{cmd/file,cmd/import_project,interchange/xml_project,settings/autosave,session/edit}.rs`
  and `crates/render/src/{cache,disk_cache}.rs`. Glue encodes opaque versioned record and checks host support
  without booting guest. Preserve ordinary groups and old missing effect parameters. Check Save As XML, recover,
  duplicate, reopen offline and undo a pin upgrade; prior reader rejects or safely preserves. Mock gap:
  unit serde round-trips miss project repair, native upgrader and recovery stripping.
- **P3 · Private preview — local entry through real stack.** New `crates/host/src/craft_plugins.rs`, wiring in
  `crates/host/src/lib.rs`, `crates/engine/src/cmd/effect.rs`, `crates/render/src/pipeline.rs`,
  `crates/ui-egui/src/{frames,panels/effect_controls/panel}.rs`. Native group ordering and parameter clock
  stay intact. Glue binds local entry to a versioned raster slot, negotiates layout, paints generated controls
  and calls runtime. Check the same portable unary package at two animated placements and across consent/revoke.
  Mock gap: headless activation or viewer disk hit bypasses local consent. This qualifies a private current-input
  preview, not temporal/final. No production loader yet.
- **P4 · Advanced inputs — temporal and actual decoder receipt.** Native
`crates/render/src/{pipeline,fx_host,eval,frames}.rs`,
  `crates/render/src/cache/dependencies.rs`, `crates/media/src/{pool,craft_source}.rs` and
  `crates/expr/src/{sample,host}.rs`.
  Glue seals D13a reads, versioned support graphs and checked backing leases. Preserve native temporal behavior for
  native callers. Check §3 and §4 through the native viewer, and post-effect sampling into another layer.
  Mock gap: PTS-to-plane substitution and comp-space native shapes. Export part of the gate follows in P5/P6.
- **P5 · Delivery — close all sinks before exposing them.** Native `crates/engine/src/{cmd,background,analysis}`
  at [R1–R18], `crates/engine/src/{render_queue,output_guard}.rs`, `crates/export/src/{lib,pipeline,encode,out}.rs`,
  `crates/ui-egui/src/{frames,app/viewer_frames}.rs` and `apps/effectcraft-web/src/frames.rs`. Glue qualifies
  CPU outputs and envelope validity at texture, expression response, edit adoption and each sink.
  Preserve proxy switches, authored bake workflows and native-only draft/batch output.
  Check delayed revocation, stale existing frame, proxy attachment race and PSD recomposition/refusal.
  Mock gap: pre-existing numbered outputs, worker-side disk insertion and late Post-Render adoption.
- **P6 · Advanced compute — GPU and direct writer.** Native `crates/gpu/src/{walk,effects,context,lib,yuv}.rs`,
  `crates/render/src/{lib,pipeline}.rs` and `crates/export/src/{pipeline,encode}.rs`. Glue validates graphs,
  shader compilation and device budgets, binds receipts on resident textures and passes converted backing
  to the encoder. Preserve qualified formats and CPU fallbacks. Check mixed-stack transparent/HDR parity,
  real direct 8-bit YUV fixture and device loss after submit. Mock gap: resident-only decline and stale packed
  planes bypass a byte-count guard. D13b and D10 gate route claims; qualify a separately entitled runner before Mac
  compiled support.
- **P7 · Editor extensions — panels, tracking, jobs and document proposals.** Native
  `crates/engine/src/{session/edit,cmd/scripts,cmd/autotrace,analysis/tracking,background/offload}.rs` and
  `crates/ui-egui/src/{dock_ui,panels/scriptui_view}.rs`. Kit gives host-painted panel and actions, explicit
  tracked data and edit schema, bounded proposal/choice custody. Retain native one-shot script execution and
  native tracking commands. Check a local panel solves keyframes into one undo step, and a job reviews three
  unequal candidates after teardown, accepts one and reopens without the model. Mock gap: document switch,
  cancelled approval and app restart restore. Document changes and blob adoption are separately qualified.
- **P8 · Cutover and cleanup.** At [L1–L6], remove loaders/startup, registration caches, wasmi ABI and helper
  effect transport after dependent callers move. Remove library surfacing, distribution tests/examples and
  dependency edges, keeping native hardware media wiring after split and explicit script commands. Check
  cold-start desktop/headless scan, package disable, open/save with legacy unavailable groups, native decode and old
  project read-only rollback. Mock gap: settings startup auto-load, command discovery and previously restored panel.
  P2 protects new files before anything leaves the private profile. Production release remains a lead/owner gate.

## 9. Capability gaps and decisions still due

**Inference.** These are gaps against the full workflow goal, including proposed paths held behind qualification.
Each row identifies the earliest failure, class, proposed remedy, phase, deciding test and residual loss.

- **A2-O1 distinct current/off-time peer stages** **First failure and class.** Boolean collapse and wrong clock at
  off-time bind [§3]. Host change **Remedy and deciding test.** P4 typed stages and exact clocks. §3 grid fixture.
  Withhold comp-space unplaced, collapsed 3D and adjustment profiles until qualified
- **D13e-EC / A2-O2 exact VFR/proxy writer support** **First failure and class.** Nominal seek then actual PTS
  discarded [§4]. Host change, external decoder dependency **Remedy and deciding test.** P4 receipts then P5/P6 sinks.
  Wrong-picture injection and backing swap. Ambiguous or opaque decoder paths refuse
- **A1-O1 layered peer/backdrop workflow** **First failure and class.** Solo extraction changes meaning [R14]. Host
  change **Remedy and deciding test.** P5/D13d independent recomposition plus edit semantics. Asymmetric adjustment
  sentinel. Flat bake can lose editability
- **EC-SOURCE-PREFIX source ordinal plus animated mask** **First failure and class.** Held source maps to several comp
  times [§3]. Missing information **Remedy and deciding test.** P4 requires local temporal basis or explicit future
  projection. Two held instants, different mask keys. Source-only initial scope
- **EC-PAIR two independent placed endpoint stacks** **First failure and class.** Layer-parameter binding has no pair
  occurrence [§3]. Host change **Remedy and deciding test.** Later add native pair before walks, both endpoint
  transforms/opacity. Asymmetric A/B dissolve. Current ownership stays on one layer
- **EC-BACKDROP temporal effect on adjustment or scene** **First failure and class.** Legacy self-at refuses
  adjustment, model read projects camera [§3]. Host change **Remedy and deciding test.** Later version backdrop/prefix
  and scene ports. Hold over changing background. No arbitrary stack/global backdrop access
- **EC-REMOTE qualified web worker result** **First failure and class.** Pixel reply path lacks scoped settlement [R6].
  Hardware, host change **Remedy and deciding test.** P5 close affected routes, later qualified worker profile. Late
  reply and cache-put fixture. No Wasmtime parity promise for browser
- **EC-RESUME qualified sequence resumption** **First failure and class.** Existence skip [R13]. Host change **Remedy
  and deciding test.** P5 disable for affected outputs, then broker-issued provenance and byte verification under
  current authority. Replace old PNG. No blind resume
- **EC-OUTPUT atomic multi-file delivery** **First failure and class.** Direct per-file creation/publication [§5]. Host
  change, external dependency **Remedy and deciding test.** P5 broker staging and recoverable set commit. Crash between
  image and sidecar. Refuse sinks without set semantics
- **EC-STRUCT editable vector interchange** **First failure and class.** Structural export lacks raster placement
  representation [R15]. SDK operation, host change **Remedy and deciding test.** P5 explicit refusal or user-selected
  raster bake where format supports it. Reimport fixture. Raster equivalence cannot confer editable paths
- **EC-GPU UHD five-frame neighbourhood at full quality** **First failure and class.** Default allocation/work budget
  [§7]. Hardware, SDK operation **Remedy and deciding test.** P6/D13f exact lowering or qualified offline route.
  Measured peak and independent pixel reference. Refuse profiles that exceed limits
- **F1-O2 / A3-O3 signed runtime placement** **First failure and class.** Runner profile unqualified. Missing
  information, policy **Remedy and deciding test.** D13b with planner, kernel, sessions, cancellation and retirement.
  Incompatible/slow profile withheld. No blanket near-native claim
- **EC-NATIVE legacy guest parity** **First failure and class.** ABI admission rejects foreign/native extension. Policy
  **Remedy and deciding test.** P8 local original Wasm/host-kernel equivalents. Port representative effect and editable
  controls. Existing binaries never run via adapter
- **EC-CODECS/AUDIO full custom I/O and live audio** **First failure and class.** No offered qualified custom codec or
  realtime port in P3–P7. SDK operation, host change **Remedy and deciding test.** Later staged codec sink and separate
  deadline-safe audio port. Sync/dropout fixture and no callback allocations. Native codecs earn no plugin credit
- **EC-NET-MODEL service-dependent generation** **First failure and class.** Guest has no network authority. Policy,
  licensing, external dependency **Remedy and deciding test.** D13c portable offline model only if admitted and
  licensed. Disconnect, offer/adopt/reopen. Remote-only workflow stays blocked
- **EC-CENSUS no unknown pixel bypass remains** **First failure and class.** R1–R18 are traced positive paths, not a
  whole-program dynamic proof. Missing information **Remedy and deciding test.** Independent P5 route census and sink
  injection. Fail a bypass in offload/automation/other writer. Keep unqualified routes closed

**Proposal — exit.** Author can bind one raster algorithm to a unary stack or typed peer port and later use
temporal, shader, job and edit contracts once qualified. EC owns exact clocks, native stage cuts and every actual
consumer handoff. The user sees why a placement, rendition or route is unavailable and can keep editing/saving.
The two objections remain open pending their end-to-end experiments.
