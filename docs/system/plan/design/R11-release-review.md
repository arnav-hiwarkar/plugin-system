# R11 · Independent challenge of the release plan

> **Integrator note (Fable, 15 December 2026).** Task R11 (Sol 6.2 High, Archbox), written 07:41 UTC. Independent
> challenge of the [release plan](D11-release-plan.md): the patch graph is acyclic but the phase gates add cycles; the
> critical path is 23 or 29 engineer-weeks from the plan's own estimates, not 27; one raster sentinel cannot reach
> every output route (reached, not reached, unknown: EffectCraft 18/23/3, FilmCraft 14/24/3, PhotoCraft 9/22/4, by
> count). Phases P1 and P3 to P6 are blocked as written. Checked on receipt: no private paths, line lengths, links.
> D11 revision 2 is queued behind D04 revision 3. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R11 · EC `212e73e0a0af`, FC `9a5b06ca4b9f`, PC `f488dbacd4bb`, kit `7c9c70be34e1`,
craft-libs `51a9d4eea55d`, design `edb3285` · D11 SHA-256
`979c62fde7bcc272bd11f36e47c8d4fc66aee08cd556ec7034edb566906dbcd4` ·
independent review; source and manifest reading, arithmetic only.

Pins and checksum matched. No tests ran. Counts and sums are arithmetic on draft estimates and source data.

## Patch graph and schedule

- **Arithmetic.** 78 vertices and 118 patch-to-patch “needs” links, including the soft EC→FC link.
  Kit 20 / shared 6 / EC 16 / FC 20 / PC 16. No cycle in “needs” alone, or with both unmatched “unblocks” links.
- **Unmatched forward links.** FC-N5→FC-P6a is already transitive through FC-P4. FC-P8→K-19 appears only in “unblocks”
  and the claimed path. It is absent even from the printed edge list. Add it only to release qualification of K-19.
  “Needs” also adds K-08→K-14, K-06→K-17, K-01→K-19, SL-1→{SL-5, SL-6, FC-P7, PC-P3},
  {EC-P3, K-14}→EC-U2, FC-P6a→FC-P6b, K-14→FC-U2, K-02→PC-P4 and PC-P5→PC-P9.
- **Patch leaves.** K-16, K-17, EC-P6/P7/P8, FC-P3/P5/P6b/P7/U2/P8, PC-P8/P10 (13, arithmetic).
  EC-P7 and PC-P10 name no downstream consumer in either column. K-16 names a prose-only delivery consumer.
  Most other leaves name phase outputs. Name each kit feature's EC integration proof as RULES requires.
- **Later prerequisites and phase cycles.** PC-P7 (P4) needs PC-N5 (P5). With mandatory gates this makes
  PC-P7→P4 exit→P5 entry→PC-N5→PC-P7. Move PC-N5's full prepared-document preflight to P4.
  P2's archived/incompatible-package test needs K-19 evidence (P3/P6), P2 exit gates both. Giving FC-P8 (P5)
  precedence over all of K-19 adds another cycle if its vectors gate P3. Split K-19 into P2 wire evidence, P3
  carrier vectors/readers and P6 release qualification. SL-3→SL-2→K-08 has no phase for either shared patch.
- **Other gates.** P0 needs coverage before X7 and promises kit authority before K-07/P1 and PC-P6/P4.
  X6 sits before P4 but needs PC guest/writer hooks and K-16/P7 for delivery. Requiring that in P4/P5 cycles
  through P6 into P7. Give X5/X6 disposable fixtures and withhold missing-guest delivery. FC-N5's native facade
  can start after X13 but activation needs the FC-P7 carrier. K-12 is only custom-tier, despite the printed edge.
  Add reader rollout and PC receipt integration. Keep P2's row 2 freeze within current-input raster evidence, P7
  owns off-time proof. Make P1 consent strictly disposable and test it before claiming row 6 at P3.
  D11-release-plan.md:249, D11-release-plan.md:507, D24-time-map.md:274, plugins-home/RULES.md:64.

Same-phase file collisions from the named edit sets

| Phase | Patches | Intersection |
|---|---|---|
| P0 | FC-N3 / FC-N4 | FC engine autosave.rs |
| P0 | PC-P1 / PC-P2 | PC smart_cmds/rendering.rs |
| P2 | FC-P0 / FC-U1 | FC project effect.rs |
| P2 | FC-P1g / FC-P2 | FC render lib.rs |
| P4 | PC-N3 / PC-P3 | PC format convert.rs |
| P5 | EC-N4 / EC-P5 | EC engine render_queue.rs |
| P5 | FC-N6 / FC-P8 | FC export pipeline.rs |
| P7 | EC-N3 / EC-P4 | EC media craft_source.rs |
| P7 | FC-N5 / FC-P3 | FC project track.rs |
| P7 | FC-N5 / FC-P3 / FC-P4 | FC render lib.rs and plan.rs |
| P7 | FC-N5 / FC-P4 / FC-P6a | FC render audio.rs |
| P7 | FC-N7 / FC-P4 | FC codecs gop.rs |

Land PC-P1/P2 atomically. Early FC-N5 also collides with FC-P1n in lib.rs, and D24 widens its file set.
Name PC-P7/PC-N5 and K-10/K-10j file intersections at scheduling. Split K-19 and PC-P10 into disjoint scopes.
D11-release-plan.md:187, D11-release-plan.md:214, D11-release-plan.md:555, D24-time-map.md:274.

- **Critical path arithmetic.** The printed path sums to 27 ew, but K-03+K-05 takes 5 vs K-02's 3.
  Add D11's soft EC→FC and forward-only FC-P8→K-19 to get K-01→K-03→K-05→K-06→EC-P3→FC-P1g→FC-P2→FC-P8→K-19→EC-P8
  = **29 ew**. Without those edges, EC and PC tie at **23 ew**. After K-06 the EC path is K-10→K-10j→EC-P5→EC-P8,
  and the PC path is PC-P4→PC-P6→PC-P5→PC-P3→PC-P7→PC-P8, both 12 ew. K-19's added edge also gates PC-P8,
  leaving 1.5 ew of endpoint slack before OD7, versus the asserted 6. The longest later path is 30 ew with those
  edges and ends FC-P4→FC-P6a→FC-P6b. X13→FC-N5 is a feeder.
- **Phase-barrier arithmetic.** As written P6 has no feasible path. If PC-N5 moves to P4, SL-2/3 go into P1
  and early K-19 drops the FC-P8 edge, strict barriers give 3+14+7.5+9+10.5+9+3 = **56 ew** with K-19
  in parallel in P3, or **58 ew** if all its weight is after P5. Installed tests, rollout and waits are unpriced.
- **Effort arithmetic.** Per listed phase P0–P9: 13, 30, 9, 17, 13, 18.5, 6.5, 42, 31.5, 11.5 ew.
  These double-book K-19 and PC-P10 and omit SL-2/3. Unique full table: 187 ew. P0–P6 named total 107,
  corrected to 108 with one K-19 and the missing shared patches, then 110–111 with the P0 measurement allowance.
  Summing the phase envelopes gives 111–156 including measurement. Neither calculation prices omitted work.
  The table has 30 Alone yes/part rows (13 yes, 17 part), D11's EC subtotal is short by one.
  D11-release-plan.md:247, D11-release-plan.md:281, D11-release-plan.md:323, D11-release-plan.md:423.

## P0 route census

Rows count independent branch families. Y means the native raster sentinel can execute by trace. N includes data
served from a prior result, raw inputs, structural writes and other seams. ? means unresolved. No runtime results.

- **EC seam.** CPU stack at `plugins-effectcraft/crates/render/src/pipeline.rs:964`, distinct GPU and DSP dispatch
  at `plugins-effectcraft/crates/gpu/src/effects.rs:251` and `plugins-effectcraft/crates/render/src/audio.rs:293`.
- **FC seam.** CPU `plugins-filmcraft/crates/render/src/mask.rs:189`,
`plugins-filmcraft/crates/render/src/effects.rs:118`.
GPU and DSP differ. `plugins-filmcraft/crates/render/src/plan.rs:261`,
  `plugins-filmcraft/crates/render/src/audio_fx.rs:388`,
  `plugins-filmcraft/crates/render/src/mixer.rs:788`.
- **PC seam.** Surface filter dispatcher, including cache-only add. Destructive/preview command dispatch differs.
  `plugins-photocraft/crates/engine-core/src/filters.rs:204`,
  `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:242`.

### EC · 18 reached / 23 not reached / 3 unknown (arithmetic)

plugins-home/docs/system/plan/design/D06-effectcraft.md:95 and R06-d06-review.md:234.

- Y · CPU viewer cold: stop/play/scrub, lock and prefetch. `plugins-effectcraft/crates/ui-egui/src/frames.rs:2245`
- N · Viewer hit: RAM/disk/resident, stand-in, side pane. `plugins-effectcraft/crates/ui-egui/src/frames.rs:1193`
- N · Viewer GPU-native walk, CPU fallback counted separately. `plugins-effectcraft/crates/gpu/src/walk.rs:385`
- Y · Composition thumbnail, cold. `plugins-effectcraft/crates/engine/src/session/render.rs:119`
- N · Composition thumbnail, hit. `plugins-effectcraft/crates/engine/src/session/render.rs:162`
- N · Raw footage thumbnail/source view. `plugins-effectcraft/crates/engine/src/session/render.rs:87`
- Y · Scopes fresh scaled composition. `plugins-effectcraft/crates/engine/src/cmd/panels_cmds.rs:166`
- Y · Snapshot capture, cold. `plugins-effectcraft/crates/engine/src/cmd/viewer_cmds.rs:157`
- N · Show Snapshot, historical stored pixels. `plugins-effectcraft/crates/engine/src/cmd/viewer_cmds.rs:178`
- ? · Background/remote frame, fresh worker. `plugins-effectcraft/crates/engine/src/background/remote.rs:456`
- N · Web frame/reply cache hit. `plugins-effectcraft/apps/effectcraft-web/src/frames.rs:475`
- Y · Expression sampleImage post-effect, cold. `plugins-effectcraft/crates/expr/src/sample.rs:94`
- N · Expression pre-effect outer occurrence, and memo hit. `plugins-effectcraft/crates/expr/src/sample.rs:65`
- Y · Expression pre-outer effect with nested affected occurrence. `plugins-effectcraft/crates/expr/src/sample.rs:90`
- N · Raw auto-trace, tracking and scene detect. `plugins-effectcraft/crates/engine/src/analysis/tracking.rs:172`
- Y · Auto-trace/track nested affected comp with proxies off.
  `plugins-effectcraft/crates/engine/src/cmd/autotrace.rs:110`
- Y · Layer/effect probe and effected-prefix analysis. `plugins-effectcraft/crates/render/src/pipeline.rs:1690`
- Y · Puppet overlay with affected earlier prefix, cold. `plugins-effectcraft/crates/engine/src/cmd/puppet.rs:54`
- N · Content-Aware Fill before outer stack. `plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:111`
- Y · Content-Aware Fill with affected nested source, cold.
  `plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:111`
- Y · Save Frame PNG and Copy Frame, cold. `plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:273`
- Y · Comp proxy creation/pre-render, fresh CPU bake. `plugins-effectcraft/crates/engine/src/cmd/proxy.rs:172`
- N · Proxy attach/replace/import post-action. `plugins-effectcraft/crates/engine/src/render_queue.rs:952`
- N · Comp proxy read, including expressions and analysis. `plugins-effectcraft/crates/render/src/pipeline.rs:1012`
- Y · Queue CPU movies H.264/HEVC/AV1/WebM/ProRes/raw MOV, cold. `plugins-effectcraft/crates/export/src/lib.rs:5`
- Y · Queue CPU numbered PNG/JPEG/TIFF/TGA/EXR, new frames. `plugins-effectcraft/crates/export/src/lib.rs:8`
- Y · Queue CPU animated GIF, new frames. `plugins-effectcraft/crates/export/src/lib.rs:11`
- N · Queue direct packed YUV H.264 success arm. `plugins-effectcraft/crates/export/src/encode.rs:396`
- N · Skip Existing, preseeded same-name output. `plugins-effectcraft/crates/export/src/lib.rs:376`
- Y · PSD/EXR full and eligible isolated layer, cold. `plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:50`
- N · PSD/EXR isolation omits adjustment/prefix. `plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:57`
- N · Lottie, native/XML transfer and XML copy. `plugins-effectcraft/crates/engine/src/cmd/lottie.rs:9`
- Y · Template poster on normal render path, cold. `plugins-effectcraft/crates/engine/src/home/templates.rs:902`
- ? · Template poster on fallback default Session. `plugins-effectcraft/crates/engine/src/home/templates.rs:499`
- N · Idle-time RAM-to-disk writer with existing result. `plugins-effectcraft/crates/ui-egui/src/frames.rs:1388`
- N · Disk re-key/carry-forward. `plugins-effectcraft/crates/ui-egui/src/frames.rs:1480`
- N · Disk-backed layer hit on one-shot writers. `plugins-effectcraft/crates/engine/src/session/render.rs:15`
- N · Queue run cache reused by output modules/items. `plugins-effectcraft/crates/engine/src/render_queue.rs:435`
- Y · Automation render.frame, cold, inline or PNG. `plugins-effectcraft/crates/ui-egui/src/control.rs:855`
- N · Automation ui.screenshot reads displayed frame. `plugins-effectcraft/crates/ui-egui/src/control.rs:341`
- ? · Offloaded queue/jobs, fresh worker. `plugins-effectcraft/crates/engine/src/background/offload.rs:66`
- N · Comp audio playback/scrub, separate audio mixer. `plugins-effectcraft/crates/ui-egui/src/audio.rs:454`
- N · Movie audio and WAV/AIFF. `plugins-effectcraft/crates/export/src/encode.rs:336`
- N · Source waveform and audio-to-keyframes. `plugins-effectcraft/crates/engine/src/cmd/keys_more.rs:85`

### FC · 14 reached / 24 not reached / 3 unknown (arithmetic)

plugins-home/docs/system/plan/design/D07-filmcraft.md:87 and R07-d07-review.md:204.

- Y · Program CPU fresh, stopped/play/scrub. `plugins-filmcraft/crates/render/src/lib.rs:136`
- N · Program GPU-native and resident branch. `plugins-filmcraft/crates/render/src/plan.rs:261`
- N · Program playback recent/nearest frame and nearest plan. `plugins-filmcraft/crates/ui-egui/src/frames.rs:947`
- N · Source monitor raw media and native generator input. `plugins-filmcraft/crates/render/src/lib.rs:878`
- Y · Source monitor nested sequence CPU, cold. `plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:613`
- N · Trim A/B raw or cached nearby-texture fallback. `plugins-filmcraft/crates/ui-egui/src/panels/trim_monitor.rs:50`
- Y · Trim A/B nested sequence CPU, cold. `plugins-filmcraft/crates/ui-egui/src/panels/trim_monitor.rs:50`
- N · Raw/bin texture hit and unwrapped timeline tiles.
  `plugins-filmcraft/crates/ui-egui/src/panels/timeline/clips.rs:245`
- Y · Bin/icon nested sequence, cold. `plugins-filmcraft/crates/ui-egui/src/panels/project_views.rs:381`
- Y · Cold nested timeline tiles, inner stack. `plugins-filmcraft/crates/ui-egui/src/panels/timeline/clips.rs:245`
- Y · Nested Source, Program and CLI still CPU. `plugins-filmcraft/apps/filmcraft-cli/src/main.rs:598`
- N · Source still raw. `plugins-filmcraft/crates/engine/src/keyboard.rs:657`
- Y · Multicam grid/Edit Cameras angle CPU, cold. `plugins-filmcraft/crates/render/src/multicam.rs:129`
- N · Warm multicam grid/angle thumbnail. `plugins-filmcraft/crates/ui-egui/src/panels/multicam.rs:340`
- Y · Apply Match current and reference, CPU fresh. `plugins-filmcraft/crates/engine/src/color.rs:517`
- Y · SDR Program and HDR PQ working scopes, fresh CPU. `plugins-filmcraft/crates/engine/src/scopes.rs:33`
- N · Scope previous signal/warm result. `plugins-filmcraft/crates/ui-egui/src/panels/scopes.rs:129`
- Y · Disk video preview creation, CPU cold. `plugins-filmcraft/crates/engine/src/previews.rs:418`
- N · Disk video preview hit before planning. `plugins-filmcraft/crates/ui-egui/src/frames.rs:1620`
- N · Disk audio preview write/hit and WAV used in playback. `plugins-filmcraft/crates/engine/src/previews.rs:751`
- N · Proxy create, read and attach, ordinary source or adopted bake.
  `plugins-filmcraft/crates/engine/src/proxies.rs:180`
- Y · CPU H.264/HEVC/AV1/ProRes/DNxHR/APV/MJPEG and MXF. `plugins-filmcraft/crates/export/src/pipeline.rs:288`
- Y · CPU GIF and new PNG/TIFF/BMP/JPEG/TGA/DPX/EXR sequence. `plugins-filmcraft/crates/export/src/format.rs:30`
- ? · GPU float mixed plan, CPU seam unconfirmed. `plugins-filmcraft/crates/gpu/src/export_renderer.rs:155`
- N · GPU direct RGBA8 success arm on a GPU-native plan. `plugins-filmcraft/crates/export/src/pipeline.rs:297`
- N · Prepared-ahead plane retrieval and submission. `plugins-filmcraft/crates/export/src/encoders.rs:443`
- ? · Web stepped Pending retry, fresh completed branch. `plugins-filmcraft/crates/engine/src/export_tools.rs:573`
- Y · CPU re-render and both H.264 passes when actually rendered. `plugins-filmcraft/crates/export/src/job.rs:607`
- N · Sidecar and terminal staged-member writes. `plugins-filmcraft/crates/engine/src/export_tools.rs:565`
- N · Audio play/ring/scrub/shuttle/reverse. `plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:126`
- N · Raw Source audio and timeline waveform. `plugins-filmcraft/crates/ui-egui/src/source_playback.rs:63`
- N · WAV/AIFF/AAC/MP3/FLAC, movie/MXF audio, loudness/mix-store. `plugins-filmcraft/crates/export/src/audio_out.rs:219`
- N · Audio classification/loudness and Normalize Mix Track.
  `plugins-filmcraft/crates/engine/src/sequence_extras.rs:222`
- N · Raw mask tracking and source-based analysis. `plugins-filmcraft/crates/engine/src/masks.rs:668`
- Y · AAF DNxHR mixdown, fresh CPU picture. `plugins-filmcraft/crates/engine/src/aaf_omf.rs:365`
- N · AAF/OMF clip-audio bounce/media copy. `plugins-filmcraft/crates/engine/src/aaf_omf.rs:178`
- N · FCP7 XML/FCPXML, EDL incl. tracks, OTIO, AAF/OMF, ALE. `plugins-filmcraft/crates/engine/src/interchange.rs:160`
- N · Selection project, template and folder transfer. `plugins-filmcraft/crates/engine/src/project_tools.rs:829`
- N · Project Manager copies previews and trims source. `plugins-filmcraft/crates/engine/src/project_manager.rs:199`
- N · App-mode automation render_frame screenshots Program texture.
  `plugins-filmcraft/crates/automation/src/server.rs:456`
- ? · Automation command_run, depends on chosen command's sink. `plugins-filmcraft/crates/automation/src/server.rs:278`

### PC · 9 reached / 22 not reached / 4 unknown (arithmetic)

plugins-home/docs/system/plan/design/D08-photocraft.md:190 and R08-d08-review.md:59.

- Y · Cold smart stack and stage insertion. `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:643`
- N · Warm stage hit. `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:588`
- N · Canvas CPU/GPU, video play/scrub, prefix/resident cache. `plugins-photocraft/crates/compose/src/content.rs:286`
- N · Copy Merged, New from Clipboard or paste raster. `plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:335`
- N · Stamp Visible / Stamp Down. `plugins-photocraft/crates/engine-paint/src/cmd/stamp_cmds.rs:47`
- N · Eyedropper / Color Sampler. `plugins-photocraft/crates/engine-core/src/cmd/sample_cmds.rs:200`
- N · Apply Image and Calculations. `plugins-photocraft/crates/engine-core/src/cmd/channel_cmds/calc.rs:22`
- ? · Histogram/measurement entry untraced. `plugins-photocraft/crates/compose/src/content.rs:286`
- N · Mixer brush sampling. `plugins-photocraft/crates/engine-paint/src/cmd/brush_cmds/mixer_live.rs:103`
- ? · Reduced filter preview/apply, scratch command.
  `plugins-photocraft/crates/ui-egui/src/dialogs/filter_dialog.rs:2139`
- Y · Smart edit cold earlier stage. `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:666`
- ? · Smart Edit selected-step dialog. `plugins-photocraft/crates/ui-egui/src/dialogs/smart_filter_dialog.rs:116`
- N · History and Layers thumbnails, Undo/Redo stored snapshots.
  `plugins-photocraft/crates/ui-egui/src/app/thumbs.rs:33`
- N · Native thumbnail/preview/full composite/.pcraft. `plugins-photocraft/crates/io/src/lib.rs:1439`
- N · Flat CPU/GPU/BandRenderer and per-layer exports, unchanged document.
  `plugins-photocraft/crates/io/src/lib.rs:1314`
- N · PSD/PSB and layered TIFF, frozen per-layer and merged data. `plugins-photocraft/crates/io/src/psd_export.rs:1254`
- N · ORA per-layer, merged and thumbnail, PDF composites/plates. `plugins-photocraft/crates/io/src/lib.rs:1420`
- N · Flatten/Merge/Rasterize with cached appearance. `plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1075`
- Y · Rasterize, missing cache: refresh. `plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1084`
- Y · Cold resize/rotation/mode/profile refresh. `plugins-photocraft/crates/engine-core/src/canvas_geom.rs:400`
- N · Exact turn and cache remap. `plugins-photocraft/crates/engine-core/src/canvas_geom.rs:452`
- Y · Cold transform/mask/Replace Contents/links.
  `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:265`
- N · Warm linked source stamp/no eligible refresh. `plugins-photocraft/crates/engine-core/src/link_watch.rs:222`
- Y · Source missing: filter-on-cache add. `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:100`
- N · Final mask mix, frozen receipt at sink.
  `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:647`
- N · Nested smart embed, SOURCE_CACHE. `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:354`
- Y · Edit Contents/Save then cold parent refresh.
  `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:351`
- N · Render Video PNG and GIF: static cache. `plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:720`
- Y · Data Sets pixel replace, cold refresh. `plugins-photocraft/crates/engine-core/src/cmd/variables_cmds.rs:208`
- N · Data Sets visibility-only export, frozen. `plugins-photocraft/crates/engine-core/src/cmd/variables_cmds.rs:180`
- Y · Image Processor Fit/Batch resize, cold. `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/processing.rs:37`
- N · Image Processor/Batch no resize, encode.
  `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:487`
- ? · Action/droplet/CLI/MCP direct replay. `plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:118`
- N · Print composite to spool or PDF. `plugins-photocraft/crates/engine-core/src/cmd/print_cmds.rs:1204`
- N · Subset/save, imported or adopted pixels. `plugins-photocraft/crates/io/src/lib.rs:1301`

**X7 verdict: revise.** One covered route can falsify its own claim. “Every route” has no completion criterion,
and “effect pixels or refusal” lets a healthy route refuse while source and frozen routes should behave differently.
Make a row name its demanded occurrence/stage, branch, expected execution and allowed terminal disposition. Require a
positive sentinel and a separate healthy control, fail a missing expected call or a result delivered without the right
identity. Verify decoded outputs, texture, clipboard, audio or the absence of a write at the real sink, following a
warm hit and a delayed publication. Test GPU, DSP, worker, structural and frozen exits with independent hooks.
Inject Missing before lookup, EC/FC can skip an unknown ID before its code executes. EC's Buf return, FC's in-place
dispatch and PC's optional surface need distinct fault outcomes. Keep unknown routes unqualified. Close L-022 only
on reviewed sets. P1/P2/P4 add kit consent to native command negatives. R13b-state-walk.md:287,
R13b-state-walk.md:390, plugins-home/docs/system/plan/design/LIMITS.md:57.

## Shared-library pins and landing order

Cargo.lock arithmetic: EC 75 entries across five revisions, including two EXR and two XML. FC 116 and PC 111
each resolve one revision. Counts include patched vendored packages and unused patch entries.

- `33be35625e25` · craft-aaf, craft-audio, craft-cfb, craft-color, craft-dpx, craft-exr, craft-frame, craft-hdr,
  craft-jpeg, craft-media, craft-media-source, craft-psd, craft-raw, craft-sniff, craft-tga, craft-tiff, craft-time,
  craft-timeline, craft-video, craft-xml, craft-y4m. `plugins-effectcraft/Cargo.lock:1283`
- `842aedc3b7fd` · craft-aep, craft-appkit, craft-atomic, craft-automation, craft-behavior, craft-cloud-ui, craft-cms,
  craft-codepage, craft-control, craft-doc, craft-docpath, craft-ecproj-format, craft-eps, craft-flags,
  craft-font-catalog, craft-fonts-build, craft-gif, craft-host, craft-i18n, craft-jsonrpc, craft-keymap, craft-lottie,
  craft-mesh, craft-mime, craft-pcraft-format, craft-pdf, craft-platform, craft-ps, craft-quit, craft-settings,
  craft-svg, craft-texture, craft-theme, craft-tracked, craft-ui, craft-ui-canvas, craft-ui-contract, craft-ui-macros,
  craft-ui-panels, craft-ui-patterns, craft-ui-shell, craft-ui-widgets, craft-update, craft-vectorcraft-format,
  craft-webp, craft-win32, craft-window, craft-xml, craft-zip, hayro-jbig2, hayro-syntax.
  `plugins-effectcraft/Cargo.lock:1294`
- `241ed3863a4a` · craft-exr. `plugins-effectcraft/Cargo.lock:1480`
- `1f6c3a21f85e` · craft-nightly. `plugins-effectcraft/Cargo.lock:1685`
- `98583a57b507` · linesweeper. `plugins-effectcraft/Cargo.lock:5101`
- FC: each craft-libs source is `9ed0b22e4e41` (UI, behavior, craft-doc, formats, codec/media and nightly).
  `plugins-filmcraft/Cargo.lock:1419`, `plugins-filmcraft/Cargo.lock:11670`.
- PC: each craft-libs source is `a7dccb62a088` (UI, behavior, pcraft-bundle/format, codec/media and nightly).
  `plugins-photocraft/Cargo.lock:1364`, `plugins-photocraft/Cargo.lock:11442`.

EC's media types cross into git dependency filmcraft-media `e7345f6e04a9`. All lock revisions are ancestors
of the library pin. One future revision can carry both contracts, but lock convergence without unrelated changes
is unproven. Verify UI/media type identity and features on desktop/web before assigning the bump effort.
`plugins-effectcraft/Cargo.toml:102`, `plugins-effectcraft/Cargo.toml:117`, `plugins-effectcraft/Cargo.toml:255`,
`plugins-filmcraft/Cargo.toml:78`, `plugins-photocraft/Cargo.toml:67`.

Name the OD4 destination, land shared changes first, then update consumers. Land each kit feature with EC and an
exact kit pin, then FC and PC. RULES requires targeted checks and real installed evidence. Shared-first follows
workspace rules and D11 §7. Split SL-3 into early lock/API preflight and post-SL-1/2 consumer updates. Keep native
Rust types local to the adapters if pin convergence needs unrelated migration. D11-release-plan.md:579,
`plugins-home/RULES.md:8`, `plugins-home/RULES.md:52`, `plugins-home/RULES.md:64`,
`plugins-home/docs/system/plan/design/FOUNDATIONS.md:21`.

## Durable writes and mixed versions

- **P3 EC.** **Open** — Schema 3 JSON/XML should refuse at the gate. Same-schema warning is insufficient. **Save** — Old
  tab or explicit Save As can race. The stamp check at save records after writing. **Autosave/recovery** — Name-only
  slot matcher overwrites/prunes the new ring. Old launch consumes the shared sentinel.
- **P3 FC.** **Open** — Flat schema 23 and folder layout 3 need separate refusals. **Save** — Already-open flat Save or
  Save Current Project can overwrite, folder revision guards are a separate case. **Autosave/recovery** — Dirty old
  project ticks and dirty replace rotate by name. Old launch can delete or offer then discard a new journal.
- **P4 PC.** **Open** — Manifest 2 strict editable reader should refuse. An old same-envelope typed resave drops
  rendition. **Save** — An already-open tab can commit an old manifest and collect new pages. Its save lock serializes
  that sequence. **Autosave/recovery** — Distinct recovery keys prevent ordinary overwrite. Old launch leaves failed
  entries, but can sweep a sidecarless bundle.

- EC's open reads schema, but save writes before verifying its own stamp. Include already-open automation.
  `plugins-effectcraft/crates/project/src/item.rs:400`, `plugins-effectcraft/crates/engine/src/cmd/file.rs:113`.
- FC folder layout and flat schema gates differ. Include plugin-free current heads with newer history.
`plugins-filmcraft/crates/format/src/project_folder/mod.rs:122`, `plugins-filmcraft/crates/engine/src/commands.rs:5824`,
  `plugins-filmcraft/crates/engine/src/autosave.rs:1351`, R19b-recovery-review.md:28.
- PC directory save locks then commits and garbage-collects. Test both ZIP replacement and directory collection.
  `plugins-photocraft/crates/format/src/store.rs:319`, `plugins-photocraft/crates/format/src/store.rs:1320`,
  `plugins-photocraft/crates/format/src/store.rs:1416`, R19b-recovery-review.md:77, R08-d08-review.md:123.
- **Arithmetic from shipped defaults.** EC: 5 slots × 20 min = 100 min, D11's 20-slot case needs an explicit
  preference. FC: 20 slots × 5 min = 100 min, plus dirty replacement adds rotation. PC's age threshold is
  24 h, D25 proposes a 25 h test. These failures can start while the original old-format file still opens.
  An old build can still use a shared custom or untitled path after a profile root moves.
  R19b-recovery-review.md:93, R19b-recovery-review.md:292, D25-cross-contract-decisions.md:292.
- **Before writing.** Build N needs the future carrier readers/refusals and recovery discovery. Old matchers
  never decode. Fence adjacent, custom, untitled and recovery paths by carrier, including EC's sentinel, FC's
sibling journal and PC's app recovery root. Test pinned matchers. Readers-first does not cover name-based rotation. A
  lock/refusal on reopen cannot stop an
  old open process that ignores the lock or waits. Use a protected destination out of reach of old writers
  unless old-open Save proves the fence after the new process exits.
- **Earliest escapes.** Include clipboard, collections, queues, remembered consent and checkpoint history.
  Freeze D27's lanes-plus-stub profile, scoped IDs and blob ownership before P3. Run T7 on FC checkpoint cost in P3,
  and PC nested/linked remap, duplicate and sidecarless recovery before P4 writes. EC's locked craft-doc refuses
  newer PC renditions. FC's can read the newer preview envelope. Define frozen import scope and test both.
  D27-native-lanes.md:443, D25-cross-contract-decisions.md:54, D25-cross-contract-decisions.md:275,
  `plugins-effectcraft/crates/media/src/pcraft.rs:35`, `plugins-filmcraft/crates/media/src/still/pcraft.rs:17`.

## Ordering and first falsifying evidence

Effort is arithmetic on D11 estimates. All orders can yield a first red result before a full demonstration.

- **P0 first.** EC-P1 is 3 ew for a single EC fault path, add FC-P1n and PC-P1/P2 and it is 6.25 ew before harness
  effort. Native gate and recovery patches bring the P0 list to 13 ew. Evidence domains, controls and sink identities.
  No public wire promise.
- **EC first.** P1 list is 30 ew. EC-P1/N1 and SL-2/3 bring the P1 gate to 36.5 ew, with 14 ew serial patch work. A
  disposable single CPU seam can falsify successful guest dispatch earlier. Provisional raster, wire and permission
  semantics. Signed X1a tests the loading and runtime assumption, not cross-host layout.
- **Thin slice through three.** EC/FC listed P1/P2 and prerequisite closure is 47.5 ew. Add live PC refresh/admit/apply
  and native prerequisites (8.25 ew) for 55.75 ew before persistence/UI extras. Can keep layout, alpha, stage and typed
  ports provisional. PC immediately tests assumptions that both video editors can share incorrectly.

**3–6** covers a selected native red path. **25–35** omits prerequisites to the listed P1 gate. **40–55** lacks
a priced slice, and the listed disposable live scope is 55.75. An earlier single route can omit production UI,
CLI and writers, with cost unpriced. A disposable proof need not force OD7 or row 4. Require the same input,
alpha/extra-plane negative and backend trace for X14. `plugins-home/docs/system/plan/design/QUEUE.md:170`,
`plugins-home/docs/system/plan/design/R03-simplification.md:446`, D11-release-plan.md:471.

**Ordering verdict: revise.** Start with bounded native reach and bypass probes. Keep EC first for kit integration,
then run disposable FC, PC and the unlike-host challenge before freeze, keep native recovery in parallel.
No order as costed tests the irreversible lane/stub and mixed-writer contract across all hosts before P3, or
proves terminal custody against valid-size substituted bytes. Add synthetic old-open/recovery and terminal
fault probes before persistence. R20-capture-review.md:15, D27-native-lanes.md:462,
`plugins-home/docs/system/plan/design/FOUNDATIONS.md:46`.

## Rollback and phase verdicts

- **P0.** **Revise** — separate bounded red probes from complete sink gates, declare X7 expected branch counts.
  **Rollback** — Native files unchanged in format. Recovery paths/markers created by fencing remain, old UI may not
  discover them.
- **P1.** **Blocked** — run the signed interpreter on an installed EC, with unchanged entitlements, identity/trap and
  submit-time revoke. **Rollback** — Disposable placements and possibly package/cache files, delete or isolate the dev
  profile, including queue and clipboard.
- **P2.** **Revise** — split K-19 wire tests forward, replay same digest and native sentinels on actual FC CPU/GPU
  routes. **Rollback** — Disposable FC/EC state, verify settings, queues and snapshots cannot serialize private
  placements.
- **P3.** **Blocked** — old-open writers + T1–T3/T7, synthetic next carrier and independently restored hashes across all
  stores. **Rollback** — EC/FC saved records, pins, grants, blobs, clipboard, queues and recovery. Older reader may need
  read-only or native copy. First irreversible data contract.
- **P4.** **Blocked** — PC-N5 before PC-P7, reader-only build first, strict old writable refusal and stale old-open save
  plus sidecarless sweep. **Rollback** — New manifest/receipt, nested pages and recovery. Destructive accepted edits can
  also exist as native pixels.
- **P5.** **Blocked** — writer-side wrong-plane/old-output tests and old reader after crash between each member move,
  including PC. **Rollback** — Finals, sidecars, staged members and unresolved journal. Recovery/marker must precede
  writes, an unaware prior build must be fenced out.
- **P6.** **Blocked** — save/reopen of legacy records with no legacy execution, PC signed/browser parity or
  owner-approved release policy, D05 coverage. **Rollback** — Same carrier and media, consent, exact digests and public
  support obligations persist. Validate old dev flag paths and package-disable state.
- **P7.** **Revise** — separate pure-native time facade from explicit ramp activation, qualify runner only for its tier
  and retain refusal for other routes. **Rollback** — Persistent clock/transition flags and activated ramps, prior build
  can preserve only if it understands the new requirement gate.
- **P8.** **Revise** — split PC-P10 with real predecessors, and test durable records plus adoption after teardown and
  rollback. **Rollback** — Accepted native objects, provenance and held-output temporaries, clearing provenance may
  invalidate downstream dependencies.
- **P9.** **Revise** — move unlike-host experiment before freezes, split codecs/live DSP/jobs and give each a deciding
  native-sink test. **Rollback** — Produced native documents, media and opaque records remain. Prior build needs a known
  read/skip/refuse contract per family.

P3 is the first irreversible data boundary. P4 adds another, and P5/P8/P9 produce lasting artifacts.
P5's per-file renames need a commit marker and an old-reader fence. P6 can revert a binary while public
compatibility persists. Keep packages off at install under K-04. Default-on means feature availability.
Scope/approve private dual loaders and verify replacement parity before cutover. D11-release-plan.md:416,
`plugins-home/RULES.md:8`, `plugins-home/docs/system/plan/design/LIMITS.md:59`,
`plugins-home/docs/system/plan/design/LIMITS.md:70`.

### D11's stated conflict resolutions

- **D08 saved PNG vs D20 / L-031.** **Accept refusal.** Qualification stays blocked until host-only replay rejects a
  changed implicit input, edited mask and nested stale rendition. A probe-only X6 pass is insufficient.
- **D13b runner-first vs FR1 interpreter-first.** **Revise.** Make X1a an early signed deciding test for interpreter
  preview. Freeze only the profile measured at P6, require the full runtime evidence before wider promises. Time planner
  too.
- **W8 durable work before first proof vs D19 first escape.** **Revise.** Keep private proof disposable, but make
  future-carrier readers, guards and old-open recovery matrix predecessors to any writer, with PC and unlike-host
  challenges before committing common fields.
- **BRIEF no separate delivery gate vs D11 P5.** **Accept insertion.** Name qualified sinks and exact refusal behavior,
  require terminal receipts, recoverable journal and PC broker integration before cutover.

R20-capture-review.md:15, R13b-state-walk.md:390, D11-release-plan.md:644,
`plugins-home/docs/system/plan/design/QUEUE.md:175`.

## Fourth host and quarter-slip signals

Run the unlike-host design challenge in P0. Earliest disposable adoption is after P1's runtime, alongside P2 after
EC leads. D11 schedules the fourth host only in P9, after the P2 wire, P3 carrier and P5 receipt commitments.
In AniCraft, replay one unchanged raster operation on symbol instances sharing a local frame. Edit/undo just one,
reopen and verify separation, remove the export hook and require refusal. Test denied permission, cancellation
and combined resource demand. Trace one unlike non-raster transaction as well.
`plugins-home/docs/system/plan/design/FOUNDATIONS.md:46`, `plugins-anicraft/crates/doc/src/lib.rs:568`,
`plugins-anicraft/crates/doc/src/eval.rs:1235`.

Reuse K-01–K-08 and K-17/18, repeat equivalents of native outcome/admit (EC-N1, EC-P1, FC-P1n), lifecycle and UI
(FC-P0/U1), typed occurrence/time and render binding (FC-P1g), consumer trace (FC-P2), coverage and invalidation
(EC-P3/PC-P5). Durable adoption separately repeats FC-P7 or EC-P2r/w with fenced roots and native closure,
EC-P5/FC-P8 receipt attachment, and EC-P8/PC-P8 legacy retirement if applicable. Common codecs and journal are
reused. An app-name branch in the kit, a dummy raster demand, or a changed package digest fails the exercise.
`plugins-home/docs/system/plan/design/FOUNDATIONS.md:14`, `plugins-home/docs/system/plan/design/FOUNDATIONS.md:58`.

Five quarter-slip risks and early signals (estimates)

- **The wrong sink was tested.** Early signal: a healthy sentinel shows in Program but export consumes prepared
  bytes, or PC GIF/ORA still writes from a frozen cache. Run one stale-input case at each distinct terminal branch.
- **A shipped build deletes or overwrites work.** Early signal: first legacy launch consumes the new EC sentinel,
  first old Save Current Project replaces a newer file, or the aged PC no-sidecar bundle disappears. Run the pinned
  name matcher and an old-open save before committing a carrier.
- **The shared rev pulls unrelated migrations.** Early signal: the candidate lock still contains duplicate media
  types or UI contracts disagree. Resolve actual features and the EC media boundary before budgeting SL-3 as a bump.
- **The Mac or browser runtime decision arrives after the wire freeze.** Early signal: no signed identity run
  booked, or PC web's unchanged package lacks a matching runtime/offer. Do X1a and the minimal WB1 parity trial early.
- **Early wire/lanes miss an unlike host.** Early signal: FC passes X14 but PC needs a new stage/layout, or AniCraft
  changes both symbol uses after reopen. Replay in disposable PC and challenge AniCraft before the first shared freeze.

### Required changes

- Rebuild the graph with explicit gate and file handoffs. Qualify native reach and end-to-end publication per route.
- Gate any durable escape on carrier-specific paths, old-open save/recovery and native-lane closure.
- Prove common pins and signed runtime. Require disposable PC and unlike-host evidence before shared freezes.
