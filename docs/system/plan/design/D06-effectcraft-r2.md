# D06 · EffectCraft host design (revision 2)

> **Integrator note (Fable, 15 December 2026).** Task D06r2 (Opus 5.5 High, Mac), written 07:34 UTC. Revision 2 of
> [D06](D06-effectcraft.md) after [R06](R06-d06-review.md): 57 findings accepted, 1 rebutted (the command-line tool
> does write frames). Four new paths (R26 to R29) and a five-step cutover. Revision 1 stays in place so that review
> citations keep resolving. Checked on receipt: no private paths, line lengths, links. The author reports one stray
> temporary file outside its path, deleted. No reviewer is assigned yet. **Delivered, not accepted.** Findings are
> tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

**15 December 2026 · task D06r2 · pin `plugins-effectcraft` `212e73e0a0af` (clean), design inputs at `plugins-home`
`931edee`, kit snapshot `7c9c70be34e1` (old kit `68bd8c3e27f5` for comparison only) · draft revision, not reviewed;
source reading and arithmetic only.** Nothing was built or run. Every computed number is marked *(arithmetic)* or
*(estimate)*; other numbers are read from source. A native-only feature or a paper design earns no plugin credit
here. This revision answers every R06 finding (section 13), replaces the single cutover (section 8) and redoes the
patch sequence (section 10).

## 0. Result in brief

- **Citations.** Every `plugins-effectcraft/<path>:<line>` kept here was reopened at the pin. R06's seven imprecise
  anchors are moved; its five claim corrections are all accepted, one with an addition (section 1).
- **Inventory.** R1 to R18 stay; R19 to R25 are R06's seven missing paths; R26 to R29 are new in this pass
  (headless command-line and agent renders, Save Current Preview, saved analysis results, AEP export). Today no key
  of any row changes when a plug-in is disabled, revoked, replaced under the same id or fails (section 3).
- **A2-O1 fails at the pin** and the fixture now catches it: at 50% stretch the layer-time read one frame back must
  resolve to composition time 1.98 s; the peer read gives 1.96 s (section 4).
- **D13e fails at the pin.** P4 needs `craft-media-source` in the shared library to return picture identity, then a
  FilmCraft pin move, then the EffectCraft pin move, in that order (section 5).
- **Cutover.** Five releases with a partitioned id space, a reader-first schema floor and two renderer-version bumps.
  No state lets both systems render one placement; no pre-cutover cache can be served after it (section 8).
- **Section 7 stays blocked.** The signed four-arm runner measurement (D13b) plus a measured CPU-step round trip
  inside the GPU walk unblock it (section 9).

## 1. Verification at the pin

**Anchors moved (R06 table, all confirmed).**

| r1 cited | Claim | Correct anchor |
|---|---|---|
| `pipeline.rs:907` | unresolved ids dropped | `plugins-effectcraft/crates/render/src/pipeline.rs:913` |
| `main.rs:572` | startup scans and loads | `plugins-effectcraft/apps/effectcraft/src/main.rs:583`, `:586`, `:590` |
| `encode.rs:386` | packed planes to the encoder | `plugins-effectcraft/crates/export/src/encode.rs:396`, `:400` |
| `yuv.rs:142` | YUV record and readback | `plugins-effectcraft/crates/gpu/src/yuv.rs:80`, `:147` |
| `templates.rs:900` | template poster render | `plugins-effectcraft/crates/engine/src/home/templates.rs:902` |
| `puppet.rs:38` | puppet source | `plugins-effectcraft/crates/engine/src/cmd/puppet.rs:41` |
| `lib.rs:220` | startup and shutdown scripts | `plugins-effectcraft/apps/effectcraft/src/main.rs:599`, `:867` |

**Claim corrections, all accepted.**

1. *Expression sampling.* The cache key is project address, comp, layer, time bits, post flag and a hash of the
   layer's `Debug` text; it is cleared whole at 32 entries and belongs to one pool thread.
   `plugins-effectcraft/crates/expr/src/sample.rs:34` · `plugins-effectcraft/crates/expr/src/sample.rs:47` ·
   `plugins-effectcraft/crates/expr/src/sample.rs:70` · `plugins-effectcraft/crates/expr/src/sample.rs:114`
2. *One-shot writers are not cold.* `Session::renderer` attaches the session layer cache, which has the disk cache
   behind it. `plugins-effectcraft/crates/engine/src/session/render.rs:15` ·
   `plugins-effectcraft/crates/engine/src/settings/session_settings.rs:260`
3. *Peer reachability.* The Wasm loader refuses layer parameters and the ABI 2 bridge asks only `input_at`; only helper
   effects reach `layer_input`. **Addition:** a Rust test plug-in registered in-process also reaches it, so the
   section 4 fixture can run at the pin. `plugins-effectcraft/crates/plugin/src/wasm.rs:141` ·
   `plugins-effectcraft/crates/plugin/src/wasm.rs:343` · `plugins-effectcraft/crates/helper-host/src/client.rs:582` ·
   `plugins-effectcraft/crates/render/src/tests/time.rs:208`
4. *Queue snapshot.* `Work` clones the project; footage pool, expressions and accelerator are shared with the live
   session, and effect ids resolve against the process-wide registry on every frame.
   `plugins-effectcraft/crates/engine/src/render_queue.rs:768` ·
   `plugins-effectcraft/crates/engine/src/render_queue.rs:771`
5. *Registry.* 1,024 slots; nothing unregisters (the library says so). Inside one run only "failed" and
   "registered late" happen; replacement needs a restart. `plugins-effectcraft/crates/effects/src/plugin.rs:52` ·
   `plugins-effectcraft/crates/effects/src/plugin.rs:504` ·
   `plugins-effectcraft/crates/engine/src/system/library.rs:15`

**Rebutted from R06.** Its "command-line tool, benchmarks only, no writer" is wrong: the CLI renders frames, movies
and the queue headless, and its MCP backend writes PNGs (R26).
`plugins-effectcraft/apps/effectcraft-cli/src/main.rs:14` ·
`plugins-effectcraft/apps/effectcraft-cli/src/main.rs:1016` ·
`plugins-effectcraft/crates/automation/src/backend.rs:341`

## 2. Present path and what leaves

Desktop startup runs `effect.plugins.load`, then `library.loadInstalled`, then opt-in helpers. Headless sessions get
the same loader hooks but **never call them at start**, so a headless render drops every legacy group. The registry
looks up built-ins, then plug-in specs; the stack drops an unresolved id; a failed run returns its input and records
the error by plug-in id only. `plugins-effectcraft/apps/effectcraft/src/main.rs:583` ·
`plugins-effectcraft/crates/host/src/lib.rs:102` · `plugins-effectcraft/crates/effects/src/lib.rs:806` ·
`plugins-effectcraft/crates/render/src/pipeline.rs:914` · `plugins-effectcraft/crates/effects/src/plugin.rs:727`

Removed at P8, with what replaces each:

- Wasmi loader, preview, ABI 1 and 2 → local package inspection (P3).
  `plugins-effectcraft/crates/plugin/src/wasm.rs:119` · `plugins-effectcraft/Cargo.toml:89`
- Slots, specs, trampolines, `run_slot` → kit step at the effect seam (P3).
  `plugins-effectcraft/crates/effects/src/plugin.rs:424` · `plugins-effectcraft/crates/effects/src/plugin.rs:706`
- `reads_other_times` by id → sealed dependency closure (P4). `plugins-effectcraft/crates/render/src/cache.rs:830`
- Helper effect protocol → kit; the hardware video helper stays.
  `plugins-effectcraft/crates/helper-host/src/lib.rs:124`
- Library catalogue and its settings page → nothing (no distribution).
  `plugins-effectcraft/crates/engine/src/system/library.rs:34`
- Session loader hooks and the Cargo edge → one kit port for desktop and headless.
  `plugins-effectcraft/crates/host/src/lib.rs:111` · `plugins-effectcraft/crates/host/Cargo.toml:20`

**Not removed by plugin work:** script panels, startup and shutdown scripts are the editor's own scripting
(`plugins-effectcraft/crates/engine/src/cmd/scripts.rs:423`). Retiring them is an owner decision (section 12, U17).

## 3. Consumer inventory

**Today, for every row below, no key or identity changes when a plug-in is disabled, revoked, replaced by another
build with the same id, or fails.** Disable and revoke cannot happen inside a run (section 1, item 5); a replacement
across a restart keeps every key; a failure stores the pass-through under the normal key. Keys hash project text
(`Debug` forms), source files and `RENDER_VERSION` "effectcraft-render-7".
`plugins-effectcraft/crates/render/src/disk_cache.rs:2047` · `plugins-effectcraft/crates/render/src/cache.rs:795`

**Key rule the design adds (all rows marked K).** Each key gains: the placement record digest (from the document,
so a pin change moves it), the activation and grant generation (from outside the document, D04), the legacy
plug-in identity of every reached legacy group (module or helper digest, or "unresolved"), and the renderer
version. A failed or refused run stores nothing. Hits recheck authority (D04 four points). Dispositions are D04's:
driver, frozen, refuse, source scope.

- **R1 Comp and footage thumbnails.** Key: comp content key, time, two prefs, size, reload counter.
  `plugins-effectcraft/crates/engine/src/session/render.rs:162` ·
  `plugins-effectcraft/crates/engine/src/session/render.rs:119`
  Requires: K; comp thumbnail driver, footage thumbnail source scope; relink invalidates.
- **R2 Scopes.** Rides the session layer cache. `plugins-effectcraft/crates/engine/src/cmd/panels_cmds.rs:166`
  Requires: K on the layer cache; driver; the scope result inherits the frame's outcome.
- **R3 Snapshots.** Stores image, comp, time, scale, encoding; shown unmarked.
  `plugins-effectcraft/crates/engine/src/cmd/viewer_cmds.rs:169` Requires: driver at capture, then frozen with a
  "historical" badge; a capture of a failed frame refuses.
- **R4 Locked viewers, side panes, stand-ins.** Memory `FrameKey` with `comp_content`; an older revision stands in
  while an edit renders. `plugins-effectcraft/crates/ui-egui/src/frames.rs:629` ·
  `plugins-effectcraft/crates/ui-egui/src/frames.rs:1193` Requires: K; a stand-in is labelled stale, never current.
- **R5 Viewer with disk frames.** Disk `frame_key` from content key, frame, scale, view; worker reads disk first,
  writes after render. `plugins-effectcraft/crates/render/src/disk_cache.rs:2145` ·
  `plugins-effectcraft/crates/ui-egui/src/frames.rs:2156` · `plugins-effectcraft/crates/ui-egui/src/frames.rs:2195`
  Requires: K in the content key; authority recheck on hit and before insertion.
- **R6 Web frame workers.** Project replica, empty registry; replies stored by frame key.
  `plugins-effectcraft/crates/engine/src/background/remote.rs:456` ·
  `plugins-effectcraft/apps/effectcraft-web/src/frames.rs:475`
  Requires: refuse affected comps until a browser runtime exists (U7).
- **R7 Expression `sampleImage`.** Key in section 1 item 1; fresh renderer, default options; failure answers
  transparent black. `plugins-effectcraft/crates/expr/src/sample.rs:128` Requires: K inside the fingerprint (pool
  threads cannot be flushed); post-effect is driver with failure propagation; pre-effect is source scope.
- **R8 Auto-trace and tracking.** Auto-trace: fresh renderer, default options, no cache; a missing frame gives no
  contours, not an error. Tracking and scene detection: session layer cache.
  `plugins-effectcraft/crates/engine/src/cmd/autotrace.rs:110` ·
  `plugins-effectcraft/crates/engine/src/cmd/autotrace.rs:119`
  · `plugins-effectcraft/crates/engine/src/cmd/scene_detect.rs:31` Requires: source scope on the outer layer,
  driver for a nested comp; a failed read stops the edit.
- **R9 Layer panel, probes, camera and Roto analysis.** `layer_input` through the session cache.
  `plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:195` ·
  `plugins-effectcraft/crates/engine/src/analysis/roto.rs:538`
  Requires: K; driver for effected prefixes.
- **R10 Save Frame, Copy Frame.** Session renderer, hence layer cache and disk.
  `plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:273` ·
  `plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:294`
  Requires: K; driver; no file or clipboard write on refusal.
- **R11 Create Proxy and Pre-render.** Queue item with Set Proxy; attaches to the live comp with no snapshot check.
  `plugins-effectcraft/crates/engine/src/cmd/proxy.rs:199` ·
  `plugins-effectcraft/crates/engine/src/render_queue.rs:953`
  Requires: driver; provenance on the bake (N4 fixes the race natively).
- **R12 Queue raster and direct H.264.** Run caches by `layer_key`; planes checked by length only.
  `plugins-effectcraft/crates/export/src/pipeline.rs:911` · `plugins-effectcraft/crates/export/src/encode.rs:396`
  Requires: K; refuse the direct branch for affected comps until P6 binds receipts to planes.
- **R13 Skip Existing.** Key is the path: `Path::exists`, or a same-named file in an overflow folder.
  `plugins-effectcraft/crates/export/src/out.rs:33` · `plugins-effectcraft/crates/export/src/pipeline.rs:1036`
  Requires: off for affected outputs unless a manifest and byte digest verify (N5 fixes partial files natively).
- **R14 Layered PSD and EXR.** Session renderer on solo clones.
  `plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:50`
  Requires: K; D13d recomposition certificate or refuse (N1 fixes EXR opacity natively).
- **R15 Lottie.** Structural. `plugins-effectcraft/crates/engine/src/cmd/lottie.rs:9` Requires: refuse naming the
  placement, write no file.
- **R16 Template thumbnail and posters.** The template thumbnail renders on a fresh default session; the Save as
  Template and Essential Graphics posters render through the live session and its cache.
  `plugins-effectcraft/crates/engine/src/home/templates.rs:499` ·
  `plugins-effectcraft/crates/engine/src/home/templates.rs:902` ·
  `plugins-effectcraft/crates/engine/src/cmd/essential.rs:886`
  Requires: driver through the kit port or omit the poster; a pack's stored poster is frozen.
- **R17 Puppet overlay.** Borrows the layer cache. `plugins-effectcraft/crates/engine/src/cmd/puppet.rs:41`
  Requires: K; driver; stale geometry cannot drive a drag.
- **R18 Content-aware fill.** Masked prefix, may run as a worker job.
  `plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:111` Requires: source scope; broken input adds no layer.
- **R19 Idle-time second disk writer.** `persist_missing` copies RAM frames to disk from the UI idle path, testing
  completeness, reload generation and cost only. `plugins-effectcraft/crates/ui-egui/src/frames.rs:1388` ·
  `plugins-effectcraft/crates/ui-egui/src/app/prefetch.rs:620` Requires: K; authority recheck before each write; a frame
  made before a revoke is never written after it.
- **R20 Disk re-key without a render.** `carry_disk` links kept frames to the new content key outside dirty spans.
  `plugins-effectcraft/crates/ui-egui/src/frames.rs:1480` · `plugins-effectcraft/crates/ui-egui/src/frames.rs:1305`
  Requires: a pin upgrade, migration or legacy-identity change dirties every frame the placement reaches.
- **R21 Composition proxy, read side.** Any renderer under default Proxy Use reads an enabled comp proxy, including
  expressions and source-scope tools; no label, no provenance. `plugins-effectcraft/crates/render/src/pipeline.rs:1012`
  · `plugins-effectcraft/crates/render/src/pipeline.rs:1094` · `plugins-effectcraft/crates/expr/src/sample.rs:90`
  Requires: frozen only; a driver consumer refuses when the comp reaches an unavailable placement or legacy group.
- **R22 Control channel.** `render.frame` renders through the session and writes or returns a PNG; `ui.screenshot`
  writes whatever is on screen, stand-ins included. `plugins-effectcraft/crates/ui-egui/src/control.rs:855` ·
  `plugins-effectcraft/crates/engine/src/session/render.rs:189` ·
  `plugins-effectcraft/crates/ui-egui/src/control.rs:341`
  Requires: `render.frame` driver with a structured refusal; screenshots carry the viewer's state label.
- **R23 Offloaded (browser) queue render and worker jobs.** Queue sends project JSON; Warp, Camera, Roto, Track,
  Mask Track and Content Fill jobs run in workers. `plugins-effectcraft/crates/engine/src/render_queue.rs:751` ·
  `plugins-effectcraft/crates/engine/src/background/offload.rs:66` Requires: refuse affected items and jobs (U7).
- **R24 Disk-backed session layer cache behind the one-shot writers.** Section 1 item 2; feeds R2, R3, R10, R14,
  R17, R22. `plugins-effectcraft/crates/engine/src/session/render.rs:18` Requires: K at layer and disk layer keys.
- **R25 Run caches shared across output modules.** One pair per run, every item and module.
  `plugins-effectcraft/crates/engine/src/render_queue.rs:435` ·
  `plugins-effectcraft/crates/engine/src/render_queue.rs:490`
  Requires: K; a revoke between modules fails module 2 with no visible file.
- **R26 Headless command line and agent backend (new).** `render`, `render-frame`, `--queue` and MCP render
  through a headless session that never runs the loader, so legacy groups are dropped and the command succeeds.
  `plugins-effectcraft/apps/effectcraft-cli/src/main.rs:528` ·
  `plugins-effectcraft/crates/automation/src/backend.rs:277`
  · `plugins-effectcraft/crates/automation/src/backend.rs:338` Requires: same kit port as desktop; refusal exits
  non-zero naming the group.
- **R27 Save Current Preview (new).** Exports the work area straight from the live session, outside the queue.
  `plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:1009` Requires: driver; same output staging as R12.
- **R28 Saved analysis results (new).** Tracker, camera solve and similar results are kept while
  `analysis_key` matches; it hashes the effects above as authored text. A new build of the plug-in above leaves the
  analysis "current". `plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:101` ·
  `plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:121` Requires: K inside `analysis_key`; a mismatch
  marks the result stale (D22) instead of serving it.
- **R29 AEP export (new, covered natively).** Unmapped effects are reported as losses and refused without
  `allowLosses`. `plugins-effectcraft/crates/engine/src/cmd/aep.rs:104` Requires: a placement counts as an Effects loss.

**Searched and not added.** Footage-pool disk planes (source only), the Roto trust map (keyed by chain key, R9),
the 3D orientation and draw-count thread-locals (no pixels), web project persistence (documents, not frames).
The census remains positive, not proven complete (U16).

## 4. Peer stage fidelity (A2-O1)

**What the code does.** At the current time `layer_input` goes through `layer_param`. At another time it maps
Source and Masks to one `false` and adds the effect layer's time delta to composition seconds.
`plugins-effectcraft/crates/effects/src/plugin.rs:665` · `plugins-effectcraft/crates/effects/src/plugin.rs:673` ·
`plugins-effectcraft/crates/effects/src/plugin.rs:674` · `plugins-effectcraft/crates/render/src/fx_host.rs:170`

| Choice | Current time | Other time, peer | Other time, own layer |
|---|---|---|---|
| 0 Source | raw source | **source with masks** | raw source |
| 1 Masks | source with masks | source with masks | **raw source, masks lost** |
| 2 Effects and masks | content | content | none |

The own-layer collapse runs the other way: a masked-out pixel reappears
(`plugins-effectcraft/crates/render/src/fx_host.rs:180`). A masks-keeping read at another time exists but the bridge
never calls it (`plugins-effectcraft/crates/render/src/fx_host.rs:187`). `pixels` takes bounds from the stored
current context although the buffer was rendered at the shifted time
(`plugins-effectcraft/crates/render/src/fx_host.rs:22`).

**Clock.** `EffectCtx.time` is layer time and `frame_rate` is the comp's; the guest's neighbour is one comp-frame
duration on the **layer** clock. The own-layer read maps back through `Layer::comp_time`; the peer read adds the
layer delta to comp time. `plugins-effectcraft/crates/render/src/pipeline.rs:961` ·
`plugins-effectcraft/crates/plugin/src/wasm.rs:309` · `plugins-effectcraft/crates/render/src/fx_host.rs:117` ·
`plugins-effectcraft/crates/project/src/layer.rs:715` · `plugins-effectcraft/crates/project/src/layer.rs:722`

Worked at 25 fps, comp time 2.00 s *(arithmetic)*. Error = Δlayer × (1 − stretch/100).

| Effect layer L | L time | Request | Correct comp time | Peer read today |
|---|---|---|---|---|
| 50%, start 0 | 4.00 | layer 3.96 (one back) | 1.98 | 1.96 |
| 50%, start 0.40 | 3.20 | layer 3.16 | 1.98 | 1.96 |
| 50%, start 0 | 4.00 | layer 3.80 (five back) | 1.90 | 1.80 |
| 200%, start 0 | 1.00 | layer 0.96 | 1.92 | 1.96 |
| −100%, start 4.00 | 2.00 | layer 1.96 | 2.04 | 1.96 |

**Native change (P4).** In `crates/effects/src/lib.rs` add to `EffectHost` one typed read
`stage_at(id, at: At, stage: Stage)` with `At::{Comp(t), EffectLayer(lt)}` and
`Stage::{Source, Masked, Before(n), Content}`. `FxHost` maps `EffectLayer` through the effect layer's
`comp_time` (as `self_at` does) and evaluates the peer on the shared comp clock, so the peer's own stretch applies
inside its walk. Own-layer `Masked` uses the masked input, never `source`. `pixels` takes bounds from the
requested-time context. Built-in effects keep their boolean helpers. The legacy bridge is **not** changed before
P8, so shipped helper results do not move; its arm below is an expected-fail control. The kit adapter calls only
the typed read, through `Renderer::stage_read` in `crates/render/src/pipeline.rs` (r1 stage cuts kept: Source
without outer masks or effects, Masked before comp-space promotion, BeforePlacement with an explicit stop
occurrence, PeerContent before blend and opacity; collapsed 3D, adjustments and comp-space shape profiles refused).

**Two bases, stated.** D13a `LocalFrame(k)` steps on the **containing comp clock**: from comp 2.00 one back is
1.96 for both self and peer, with L's parameters evaluated at L time 3.92 (50%). A read named in effect-layer time
(the legacy shape, and `Anchor`) maps through L's clock: 3.96 → 1.98. The defect is disagreement, so the fixture
checks both bases on both reads.

**Deciding fixture F-A2** (render-crate test beside `plugins-effectcraft/crates/render/src/tests/time.rs:168`).
32-bpc comp, 25 fps, 64 × 64. Layers L (carries the effect E) and P (peer). Each carries a Fill whose red is keyed
linearly so red equals the composition time at which that layer is evaluated (P at 100%, start 0: keys (0 s, 0),
(10 s, 10); L at stretch s, start a: layer-time keys 0 and 10 with values a and a + 10·s/100).

- *Clock arm.* For L ∈ {50%/0, 50%/0.40, 200%/0, −100%/4.00} and P ∈ {100%, 200%} at comp 2.00, E reads self and
  peer at layer time "one back" and "five back", and at `LocalFrame(−1)`. Assert self red = peer red = the table's
  correct comp time (layer basis) or 1.96 / 1.80 (comp basis), within 1e-5. Legacy control: the layer-basis peer
  read returns 1.96 where 1.98 is required, so the arm fails at the pin.
- *Stage arm.* L and P each hold a visible green sentinel, a raw red pixel cut by a mask, a prefix effect that
  paints green blue and a later effect that paints blue yellow. At current time and at `LocalFrame(−1)`, on self
  and on peer, red appears only at Source, blue only at BeforePlacement, yellow only at PeerContent. The own-layer
  Masked read at off-time must lack red (today it shows it).
- *Grid arm.* Animate L's bounds between frames; the off-time read's origin equals the off-time layer's.
- Run warm and cold, scrambled order, CPU and GPU walks, and through one export.

## 5. Decoded identity (D13e)

**Trace.** `locate` makes a nominal frame index and asks a quarter frame in; the pool keys on path, nominal index,
interpretation and size. `CraftMediaSource::video_frame` picks the container sample, decodes, and when the exact PTS
is absent returns the latest earlier picture or the first cached one; a missing decoder PTS becomes 0. The
converted `Image` keeps width, height and pixels only; the plane hand-off checks length only.
`plugins-effectcraft/crates/media/src/pool.rs:1393` · `plugins-effectcraft/crates/media/src/pool.rs:45` ·
`plugins-effectcraft/crates/media/src/craft_source.rs:1961` ·
`plugins-effectcraft/crates/media/src/craft_source.rs:2060` ·
`plugins-effectcraft/crates/media/src/craft_source.rs:2512` · `plugins-effectcraft/crates/raster/src/lib.rs:78` ·
`plugins-effectcraft/crates/export/src/pipeline.rs:911`

Worked, labels 0, 30, 75, 100, 155 ms, 25 fps *(arithmetic)*: a request at 79 ms becomes index 1, media time 50 ms,
picture 30; at 80 ms, index 2, media 90 ms, picture 75; if the decoder stamps 75 as 0, the fallback returns 30
and the shared pool keeps it under index 2 for every later reader.

**Shared-library change P4 does not list in r1.** Two decode routes exist: `craft-media-source` for migrated formats
and `filmcraft-media` for the rest. `plugins-effectcraft/crates/media/src/stream.rs:49`

- **Crate and function.** `craft-media-source` (craft-libs), trait `MediaSource`, method `video_frame`, which
  returns `Arc<craft_frame::VideoFrame>` whose only time is an informational `pts: Tick`.
- **Type that must carry identity.** A new `Delivered { frame, sample: SampleId, exact: bool }` returned by an
  additive method `video_frame_strict(FrameRequest) -> Result<Delivered>` with a default "unsupported" body, so
  sources that cannot prove identity refuse strict reads. `SampleId` holds track, presentation ordinal, container
  PTS and timescale and the index revision. `craft_frame::VideoFrame` is not widened: its fields are public and
  constructed by literal in other crates.
- **EffectCraft side.** `CraftMediaSource` implements it without the fallback; `stream::DecodedFrame` and the pool's
  `Pixels` carry `SampleId`; conversion copies it; the Film route answers "unsupported" until FilmCraft adds it (D07).
- **Merge order.** (1) craft-libs PR for `craft-media-source` (and `craft-video` only if a decoder cannot echo the
  packet PTS). (2) FilmCraft moves its craft-libs media pin to that revision, because EffectCraft's manifest requires
  the two to match ("their types cross"). (3) EffectCraft moves the whole `33be356` media group and the FilmCraft rev
  `e7345f6` in one commit. (4) P4's receipt patch. `plugins-effectcraft/Cargo.toml:101` ·
  `plugins-effectcraft/Cargo.toml:104` · `plugins-effectcraft/Cargo.toml:116`

**Deciding test.** Force the fallback at `craft_source.rs:2060`: a 75 ms request answered with the intact 30 ms
picture, request and file unchanged. A strict read refuses before conversion; separately swap backing at the pool
store and at packed-YUV hand-off; check 79 ms exact-source demand separately. r1's index costs stand: 36 bytes per
picture, 7,776,000 bytes per hour at 60 fps nominal *(arithmetic)*.

## 6. Failure, ownership and settlement

r1 section 5 stands with correction 4: the queue snapshot is the project only, so P5 must add the resolved
registry or placement state, the footage generation and the accelerator route to the queued snapshot, and
recheck all three per frame. Outcome is held per occurrence × evaluation generation × route; workers return typed
terminal events; stale and cancelled are ticket verdicts, never reusable pixels. The old warning by plug-in id is
replaced by the group's own state (`plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/panel.rs:229`).
Export preflight names each affected occurrence, time and module. Output stages privately and commits the set once.

## 7. Durable placement and the id partition

Placements bind at the native effect seam: a kit placement is an ordinary `GroupKind::Effect` group whose effect id
is in a reserved namespace `craft:<entry>`, with values in native property lanes (R03, D25 vote 6) and the pin
and private data in its record (D19). `plugins-effectcraft/crates/project/src/props.rs:192` ·
`plugins-effectcraft/crates/project/src/props.rs:261`

- **Partition.** Built-ins use `ec.`; the legacy test already reads "not `ec.`"
  (`plugins-effectcraft/crates/render/src/cache.rs:830`). From P2 the legacy manifest check refuses `craft:` ids,
  so `register_plugin` and helpers can never resolve one; the kit binds only `craft:` ids. `match_id` is read as an
  effect id in one place (`plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/viewer.rs:53`), so it also
  carries the `craft:` form. No state lets one group resolve in both systems.
- **Schema floor.** `craft-ecproj-format` holds `SCHEMA_VERSION` 2 and refuses newer files on load
  (`plugins-effectcraft/crates/project/src/item.rs:400`). Split it into a read maximum (3 from P2) and a write floor:
  a document is written at 3 only when it holds a `craft:` group. Older builds then refuse such files at open
  instead of dropping the unknown id.
- **History.** Disable is an undoable authored bypass and changes the key; local disable or revoke changes only the
  outside generation. Duplicate allocates new group and parameter UIDs. Unknown record fields survive save, XML,
  autosave, clipboard and undo without a guest.

## 8. Cutover sequence

Five releases. "Legacy group" = an enabled `Effect` group whose id is neither `ec.` nor `craft:`.

| Step | Ships | Legacy group renders | Kit placement | Pre-step caches |
|---|---|---|---|---|
| S1 | P1 and N1–N5 | yes when loaded and healthy | none | unreachable: render-8 |
| S2 | P2 reader | same as S1 | opens inert, saved at schema 3 | keys include identity |
| S3 | P3–P7 private | same as S1 | private profile only | partitioned keys |
| S4 | P8 cutover | never | yes when admitted | unreachable: render-9 |
| S5 | later | never | yes | — |

**What the artist sees for a legacy group.** S1–S3: rendered when its plug-in loaded; when missing or failed the
group shows "Missing plug-in" or "Failed", the viewer shows an unavailable frame for that comp (never the bypassed
picture), exports and `render.frame` stop naming it, and Disable or Delete lets work continue. S4 onward: the group
keeps its id and values, shows "Legacy plug-in, not supported in this version", cannot be enabled into a render,
and the same stop applies; no install can change that state. The behaviour change at S1 is an owner decision.

**Why no double claim.** S1–S3 resolve legacy ids only through the registry and `craft:` ids only through the kit
(section 7); a kit package can never carry a legacy id. S4 removes the registry.

**Why no pre-cutover cache is served.** Durable stores and their closure: disk frame and layer entries
(`RENDER_VERSION` bumped at S1 and again at S4, and identity in every key from S1); sequence files (Skip Existing off
for affected outputs from P5, manifests required); composition proxies (frozen and labelled; driver consumers
refuse, R21); saved analysis (`analysis_key` gains identity at S1, so S4 marks it stale); template posters (frozen
pictures in a pack). Memory caches end with the process, and S4 is a new process.

**Opening legacy projects.** Schema 2 files open unchanged in every step; legacy ids and parameters are kept byte
for byte; nothing is translated. A later "Replace legacy effect" command (P7) swaps a legacy group for a placement
at the same index in one undo step, never both enabled.

**Older builds and files saved after the cutover.** A file with no `craft:` group stays schema 2: any older build
opens it, and an S0 build with the plug-in installed renders the legacy group in its own process. A file with a
`craft:` group is schema 3: S0 and S1 builds refuse it at open (TooNew, "saved by" shown); S2 and S3 builds open it
with the placement inert or private. New builds write schema-3 autosaves under a versioned folder and sentinel
(D25: AutoSave-v3, session-v3), so an older build's slot rotation cannot overwrite them
(`plugins-effectcraft/crates/engine/src/settings/autosave.rs:197`, `:242`).

## 9. GPU entry and accounting (blocked)

r1 section 7 stands as design: a kit step at `Renderer::run_effect_stack` placement order on both `FxTarget` walks,
host kernels and validated shaders on host textures, conversion as a node. `GpuFx::cpu` downloads, runs CPU work and
uploads; resident-only mode declines. `plugins-effectcraft/crates/gpu/src/effects.rs:179` ·
`plugins-effectcraft/crates/gpu/src/effects.rs:212` · `plugins-effectcraft/crates/render/src/accel.rs:394`

A CPU kit step inside a GPU stack moves one plane each way per frame: at UHD 132,710,400 bytes each way in RGBA32F,
265,420,800 bytes per step per frame, about 7.42 GiB/s at 30 fps *(arithmetic)*; half that in 16F. r1's planes
(379.6875 and 759.375 MiB; 1,392.1875 and 1,518.75 MiB) were rechecked by R06 *(arithmetic)*.

**Unblocking measurement.** (1) D13b's four-arm signed macOS experiment (interpreter in process, runner, entitled
in-process, native control) on one named Mac, reporting planning plus kernel time per frame p50/p95/p99 with sample
counts and retirement; owner go needed. (2) On the same machine, the EffectCraft mixed-stack arm: one UHD comp with a
native GPU stack, with and without one kit CPU step, peak device and host bytes and frame p95 at equal output
against an independent CPU reference. Until both exist, P6 claims no route and affected comps use the CPU walk.
The five-frame 3 × 3 UHD case additionally waits on the owner's counted-tap rule (D25 V8: 373,248,000 visits gather
alone against 268,435,456 *(arithmetic)*).

## 10. Patch sequence

Paths are relative to `plugins-effectcraft/` in this section. "Kit" means `plugins-craft-extensions`; the snapshot
holds only `ext-core` and `ext-store`, so K1–K6 are new kit crates, each merged and pinned by git rev before the
EffectCraft patch that uses it. The pin has no kit dependency today.

**P1 · Outcomes, refusal and legacy identity (S1).** Files: `crates/effects/src/{lib,plugin}.rs` (fallible
`RenderFn` result, `lib.rs:677`; identity per slot), `crates/render/src/{pipeline,accel,cache,disk_cache}.rs`
(unresolved id refuses at `pipeline.rs:914`; keys; `RENDER_VERSION` 8), `crates/gpu/src/{effects,walk}.rs`,
`crates/plugin/src/wasm.rs` and `crates/helper-host/src/lib.rs` (module and binary digests),
`crates/engine/src/{session/render,analysis/frames_key}.rs`, `crates/expr/src/sample.rs`,
`crates/ui-egui/src/{frames.rs,panels/effect_controls/panel.rs}`, `crates/host/src/lib.rs` (headless loads like
desktop). Depends: nothing outside. Check: trap A while B (same id, other group) succeeds; after A fails the viewer
shows A's comp unavailable, the layer cache has no entry, Save Frame writes nothing, `sampleImage` errors, the CLI
`render` exits non-zero naming A; replacing A's module across a restart changes the disk key. Cheapest wrong: a
correct diagnostic while the pass-through is still cached and shown.

**P2 · Reader, partition, versioned recovery (S2).** Files: `crates/project/src/{props,item,limits}.rs`,
`crates/engine/src/{cmd/file,cmd/import_project,interchange/xml_project,settings/autosave,session/edit}.rs`,
`crates/effects/src/plugin.rs` (refuse `craft:`), `crates/ui-egui/src/frames.rs` (R20 dirty rule). Depends:
craft-libs `craft-ecproj-format` read maximum and write floor, then an EffectCraft pin move of that crate; K1 record
codec (D19 r2). Check: a schema-3 file round-trips through open, Save As XML, autosave, recover, paste into a second
project, template pack and undo of a pin upgrade with the record byte-equal; an S1 build refuses it; a legacy
manifest with id `craft:x` is refused; the layer, content, thumbnail and sample keys change on pin upgrade and back
on undo. Cheapest wrong: an optional serde field with a default, written at schema 2, which an older build drops.

**P3 · Private preview through the real stack.** New `crates/host/src/craft_plugins.rs`; `crates/host/src/lib.rs`,
`crates/engine/src/cmd/effect.rs`, `crates/render/src/pipeline.rs`,
`crates/ui-egui/src/{frames,panels/effect_controls/panel}.rs`.
Depends: P1, P2; K2 host adapter (local package inspection without guest boot, activation store, runner per D13b).
Affected comps use the CPU walk until P6 (a GPU frame has no CPU pixels to check, `crates/ui-egui/src/frames.rs:724`).
Check: one package at two animated placements; revoke, restart, reopen shows no effect from disk; revoke with a job
in flight inserts nothing (`frames.rs:2252`); revoke then idle, `persist_missing` writes nothing; a group with a
`craft:` id and a legacy registry entry of the bare id renders exactly once, through the kit. Cheapest wrong: flush
frame and layer caches once on revoke.

**P4 · Temporal reads and decoder receipts.** Files: `crates/effects/src/lib.rs` (`stage_at`),
`crates/render/src/{pipeline,fx_host,eval,frames,layers}.rs`, `crates/render/src/cache/dependencies.rs`,
`crates/media/src/{pool,craft_source,stream}.rs`, `crates/expr/src/{sample,host}.rs`. Depends: section 5 merge
order (craft-libs, FilmCraft, EffectCraft pins); K3 temporal host (D13a). Check: F-A2 all arms; the forced-fallback
test. Cheapest wrong: fix the three-way stage choice but keep the layer-time delta (F-A2 clock arm rejects it);
label a picture with the requested time (forced fallback rejects it).

**P5 · Close every sink.** Files: `crates/engine/src/{render_queue,output_guard,session/render}.rs`,
`crates/engine/src/{cmd,background,analysis,home}/`, `crates/export/src/{lib,pipeline,encode,out}.rs`,
`crates/render/src/disk_cache.rs`, `crates/ui-egui/src/{frames,control,app/prefetch,app/viewer_frames}.rs`, panels
behind R1, R2, R4, `crates/automation/src/backend.rs`, `apps/effectcraft-web/src/frames.rs`. Depends: P1–P4; K4
receipt types (D21). Check: revoke between two output modules (module 2 fails, no second file); stale frame files
newer than the snapshot, zero-length and same-named in an overflow folder are re-rendered; a proxy read by an
expression after its comp changed refuses; R22, R26, R27 refuse structurally. Cheapest wrong: one authority check at
queue start, and Skip Existing accepting any file newer than the project.

**P6 · GPU and direct writer.** Files: `crates/gpu/src/{walk,effects,context,upload,lib,yuv}.rs`,
`crates/render/src/{accel,pipeline}.rs`, `crates/export/src/{pipeline,encode}.rs`. Depends: P5; K5 lowering (D13f);
section 9 measurements. Check: swap two frames' planes inside one batch and hand frame k−1's staging contents to
frame k; both refuse; mixed-stack transparent and HDR parity; device loss after submit. Cheapest wrong: a receipt
built from width, height and frame index when the bytes return.

**P7 · Editor extensions.** Files: `crates/engine/src/{session/edit,cmd/scripts,cmd/autotrace,analysis/tracking}.rs`,
`crates/ui-egui/src/{dock_ui,panels/scriptui_view}.rs`. Depends: P1–P3; K6 session and proposal API (D15, D18
twenty operations). Undo stays refused while a script render host is active (`crates/engine/src/session/edit.rs:165`).
Check: between capture and accept, an unrelated edit, an undo and a delete or reorder of the target; acceptance
follows the stable id or refuses; exactly one history entry. Cheapest wrong: apply by layer position.

**P8 · Cutover (S4).** Files: L-anchors of section 2, `crates/render/src/{cache,disk_cache}.rs` (`:830`,
`RENDER_VERSION` 9), `crates/gpu/src/walk.rs:358`, `crates/render/src/pipeline.rs:1735`,
`crates/ui-egui/src/panels/effect_controls/panel.rs:229`, `crates/engine/src/{lib,cmd/effect,system/library}.rs`,
`apps/effectcraft/src/main.rs:583`, Cargo edges. Depends: P1–P7 released, S2 shipped at least one release earlier,
N2. Check (all on a project with an enabled legacy group and warm disk frames and analysis from the S3 build):
export, Save Frame, CLI `render` and `sampleImage` stop and name the group; the viewer shows no warm frame from S3;
the group's state reads "Legacy plug-in, not supported", distinct from "Missing plug-in"; the analysis is marked
stale; the binary links no `wasmi` and no helper effect protocol; startup opens no `Plug-ins` or `Library` path; the
S3 build's autosave slots are untouched. **A build that only deletes the registry fails** on the warm-frame
assertion (key unchanged), the state label ("Missing"), the dependency and startup assertions, and, if the drop at
`pipeline.rs:914` is restored, the export assertion.

## 11. Native fixes that stand alone

These defects exist with no plug-in. Each ships independently, before or beside P1.

- **N1 · Layered EXR drops opacity and blend.** `isolate` forces Normal and 100% and keeps them on `Isolated`; EXR
  writes the image without them; adjustment layers are skipped.
  `plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:57`
  · `plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:71` ·
    `plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:199`
  Fix: bake opacity into premultiplied layer channels; refuse before writing for a non-Normal mode, an adjustment
  layer or Preserve Transparency (D18). Test: a 50% Normal layer recomposes to the composite within tolerance; a
  Multiply layer refuses and no file exists.
- **N2 · Autosave slots overwritten by name.** The slot is chosen from file names and dates and overwritten without
  reading it; with a custom folder two projects with the same stem share slots.
  `plugins-effectcraft/crates/engine/src/settings/autosave.rs:107` ·
  `plugins-effectcraft/crates/engine/src/settings/autosave.rs:144`
  · `plugins-effectcraft/crates/engine/src/settings/autosave.rs:197` Fix: names carry a project identity; never
  overwrite a file whose header names another project or a newer schema; versioned folder for schema 3 (S2). Test:
  two `Main.ecproj` in different folders with one custom folder both keep their autosaves; a schema-3 file in a
  slot survives an S1 build's rotation.
- **N3 · Camera solve leaves unmarked keys.** Invalidation clears the solve but the created camera keeps plain keys;
  Create Camera on an existing camera rewrites every key, hand edits included.
  `plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:160` ·
  `plugins-effectcraft/crates/engine/src/cmd/camera_cmds.rs:405`
  · `plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:556` Fix: provenance on the written lanes (D22);
  mark stale on invalidation; refuse or offer a new camera when hand edits exist. Test: hand-edit one key, change the
  tracker input, see the stale mark, Create Camera keeps the edit or refuses.
- **N4 · Proxy attached to a changed comp.** Set Proxy attaches to the live comp without comparing with the queued
  snapshot. `plugins-effectcraft/crates/engine/src/render_queue.rs:953` Test: edit the comp while its proxy renders;
  the file is not attached, or is attached marked out of date.
- **N5 · Skip Existing trusts any file.** A zero-length file from a crash or a same-named overflow file is skipped;
  files are created at their final names. `plugins-effectcraft/crates/export/src/out.rs:26` ·
  `plugins-effectcraft/crates/export/src/lib.rs:388` Fix: temporary name then rename; skip only complete files.
  Test: zero-length frame 5 is rendered again.

## 12. What EffectCraft still cannot host

Nothing here is hostable today; every remedy is paper until its test passes in an installed build.

| ID | Limit | Cause class | Owner | Deciding test |
|---|---|---|---|---|
| U1 | Off-time peer stages for guests | Host change | EC host (P4) | F-A2 |
| U2 | Exact VFR and proxy picture identity | Host change, external dep. | craft-libs media, EC | Forced fallback |
| U3 | Peer-dependent results as separate layers | Host change | D13d, GR1 | A1-O1 sentinel reopened |
| U4 | Source ordinal with animated mask | Missing information | D13a | Two held instants |
| U5 | Two placed endpoint stacks (pair) | Host change | EC host, later | Asymmetric A/B dissolve |
| U6 | Temporal reads of adjustment or scene backdrop | Host change | EC host, later | Hold over moving background |
| U7 | Browser workers and offloaded jobs | External dependency, policy | Owner decision 7 | Same pixels in web build |
| U8 | Sequence resume | Host change | P5 | Replace old PNG at frame 5 |
| U9 | Atomic multi-file output | Host change, external dependency | P5, D21 | Crash between image and sidecar |
| U10 | Editable vector interchange of raster placements | SDK operation | SDK | Reimport fixture |
| U11 | Five-frame 3 × 3 at UHD on device | Hardware, policy | C2, owner rule | Measured peak and visits |
| U12 | Signed runtime placement and speed | Policy, hardware | D13b, PQ1 | Four-arm experiment |
| U13 | Existing legacy binaries | Policy | Leads | None while no ABI bridge |
| U14 | Custom codecs, live audio | SDK operation, host change | SDK, EC | Sync and dropout fixture |
| U15 | Service-backed models | Policy, licensing | Owner | None while no network |
| U16 | Proof that no consumer is unlisted | Missing information | Independent census | Second trace finds none |
| U17 | Automatic script panels and startup scripts | Policy (native feature) | Owner | Decision recorded |
| U18 | Solve records driving native cameras | SDK operation | D22 | Re-solve keeps hand keys |
| U19 | Headless kit port (CLI, MCP) | Host change | P3, P5 | CLI refusal and parity |

## 13. Response to R06

A = accepted and fixed (where); R = rebutted (evidence).

| # | R06 finding | Response |
|---|---|---|
| 1 | `pipeline.rs:907` anchor | A, section 1 |
| 2 | `main.rs:572` anchor | A, section 1 |
| 3 | `encode.rs:386` anchor | A, section 1 |
| 4 | `yuv.rs:142` anchor | A, section 1 |
| 5 | `templates.rs:900` anchor | A, section 1 |
| 6 | `puppet.rs:38` anchor | A, section 1 |
| 7 | `lib.rs:220` anchor | A, section 1 |
| 8 | R7 cache key and eviction | A, section 1 item 1, R7 |
| 9 | One-shot writers use the disk-backed cache | A, section 1 item 2, R24 |
| 10 | Only helpers reach the peer read | A with addition (test plug-in), section 1 item 3 |
| 11 | Queue snapshot is the project only | A, section 1 item 4, section 6 |
| 12 | Registry never unregisters | A, section 1 item 5, section 3 preamble |
| 13 | Arithmetic of sections 4 and 7 | A, kept, section 9 |
| 14 | No cache carries plug-in identity | A, key rule section 3, P1 |
| 15 | Run caches, batch overlap, step keys (2a) | A, R12, R25 |
| 16 | Skip Existing by name, overflow, zero length (2b) | A, R13, N5, P5 check |
| 17 | Store table after disable/revoke/replace/fail (2c) | A, section 3 preamble and rows |
| 18 | GPU texture reuse; P3 must pin CPU route | A, P3 |
| 19 | Disk frames survive a build replacement | A, P1 identity, P3 check |
| 20 | Per-thread sample cache, black on failure | A, R7, P1 check |
| 21 | Auto-trace via proxy, empty contours, proxy race | A, R8, R21, N4 |
| 22 | Thumbnails, snapshots, poster; P5 omits `home` | A, R1, R3, R16, P5 files |
| 23 | Queue across modules, web worker registry | A, R25, R6, P5 check |
| 24 | Encoder hand-off by length | A, R12, P6 check |
| 25 | Idle-time disk writer | A, R19, P3 check |
| 26 | Disk re-key without render | A, R20, P2 |
| 27 | Proxy read side | A, R21 |
| 28 | Control-channel render and screenshot | A, R22 |
| 29 | Offloaded queue and worker jobs | A, R23 |
| 30 | Disk-backed layer cache behind writers | A, R24 |
| 31 | Run caches across output modules | A, R25 |
| 32 | "Command-line tool has no writer" | R: `apps/effectcraft-cli/src/main.rs:14`, `:528`; R26 |
| 33 | Other covered paths (scene detect, warp, probe memo) | A, R8, R9 |
| 34 | Stage table and reverse own-layer collapse | A, section 4 stage arm |
| 35 | Masks-keeping off-time read unused | A, section 4 native change |
| 36 | `pixels` geometry from current context | A, section 4 grid arm |
| 37 | Clock worked at 50% | A, section 4 table |
| 38 | r1 fixture misses the clock fault | A, F-A2 clock arm |
| 39 | D13e confirmed, identity lost at return | A, section 5 |
| 40 | 79 ms and stamp-0 worked example | A, section 5 |
| 41 | P4 needs a library change and pin move | A, section 5 merge order |
| 42 | P1 gaps and tighter check | A, P1 |
| 43 | P2 gaps (memory identity, carry, schema in library) | A, P2 |
| 44 | P3 gaps and tighter check | A, P3 |
| 45 | P4 gaps (`layers.rs`, library) | A, P4 |
| 46 | P5 gaps and tighter check | A, P5 |
| 47 | P6 gaps and tighter check | A, P6 |
| 48 | P7 undo rule and tighter check | A, P7 |
| 49 | P8 weakest; by-id lookups outside L-anchors | A, P8 |
| 50 | Cutover unsafe through the disk | A, section 8, render-8 and render-9 |
| 51 | Double claim by id before cutover | A, section 7 partition |
| 52 | Peer reads are a new host feature, not reuse | A, section 4, U1 |
| 53 | Own-layer arbitrary-time reads helper-only | A, section 4 bases, U1 |
| 54 | Script panels are native, owner decision | A, section 2, U17 |
| 55 | GPU effects not credited | A, section 9 |
| 56 | Section 7 blocked on D13b, D13f | A, section 9 measurement |
| 57 | Section verdicts 1, 2, 5, 6, 8, 9 revise | A, sections 2, 3, 6, 7, 10, 12 |
| 58 | Limits: rounding unread, pixel-form field risk | A, P2 check covers keys; rounding stays open |

## 14. Requested investigations

1. Open the shared library's frame-rate rounding (`FrameRate::tick_of`, `frame_index`) at `33be356` and confirm the
   section 5 index mapping at 79 and 80 ms.
2. Confirm that `layer_key` and `comp_content_key` see a field added inside an effect group's record, by reading
   their hash inputs for groups (P2 depends on it).
3. Confirm with the owner that S1's refusal of missing or failed legacy plug-ins may ship before the kit exists.
