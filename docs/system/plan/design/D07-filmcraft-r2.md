# D07 · FilmCraft (revision 2)

> **Integrator note (Fable, 15 December 2026).** Task D07-r2, returned by 08:12 UTC. Revision 2 of
> [D07](D07-filmcraft.md): 13 attachment points, 73 output paths, 22 patches. Reviewed in
> [R07b](R07b-d07r2-recheck.md): the patch order is blocked, nine output paths are missing and five refusal windows
> stay open. Revision 3 is running. Revision 1 stays so that review citations keep resolving. **Delivered, not
> accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D07-r2 · FilmCraft pin `9a5b06ca4b9f`, craft-libs pin `51a9d4eea55d`,
committed design pin `ed2af48`. Sol Medium draft, revision 2, not reviewed; source reading only.

## Scope and common handoff

FilmCraft at the pin has zero guest attachment points (count). The table proposes adapters to native owners.
No fixture ran. All quantities below are counts, arithmetic (including fixture inputs), or estimates.
Dates, revisions, source locations, format names and row identifiers are labels. The case inventory contains
100 PR rows (count, `cases.tsv` at the design pin). A case may need several routes. A routed case earns
capability credit only after an installed package meets the declared workflow at its real sink.

Use the common local WebAssembly kit. The session composition root supplies the binding service. Enablement,
grants and runtime limits are host-checked, with no guest network. The adapter resolves a typed slot and exact
implementation pin before native definition lookup or any path that might skip the stack. Native `def()` and
`find_effect` return static definitions. Keep those native definitions and add a typed offer resolver. Command
target eligibility in `Session::execute` is selection/target filtering. Put caller admission there and make
offer resolution check exact pin, slot, enablement and grants for UI, CLI, MCP and web callers, including
on reopen. Relevant owners are plugins-filmcraft/crates/project/src/effect.rs:224 and
plugins-filmcraft/crates/project/src/effect.rs:999, plugins-filmcraft/crates/engine/src/lib.rs:1098,
plugins-filmcraft/apps/filmcraft-cli/src/main.rs:225, plugins-filmcraft/crates/automation/src/server.rs:278,
and plugins-filmcraft/apps/filmcraft-web/src/api.rs:9. The manifest search found no Wasm guest runtime.
The native VA-API loader uses `libloading` at plugins-filmcraft/crates/platform/Cargo.toml:67.

D04-contract.md §1 governs the ticket: immutable snapshot, occurrence path and stage, declared demand,
implementation and authority, resolved dependencies and admitted cost. Carry the checked result to the consumer.
Cache insert/hit, borrowing, device submit and publication must each preserve eligibility. Memo, texture,
queued plane and disk-file keys include the actual dependency identity, authority and route. Recheck policy
at consumption. A frozen queue snapshot can survive a live edit while its own current grants, bytes and
dependencies remain eligible. Decode/device leases survive through the last reader or fence. Failed, cancelled
or revoked work stays private. Keep host-native shortcuts only where dependency discovery proves them safe.

An enabled placement that is missing, refused, stale, failed or unsupported makes its demanded output
unavailable. Explicit authored bypass is an undoable edit. Only a still-authorized interactive view may
show historical pixels with a visible state bound to the pixels. Analysis, adoption, captures claiming
current output and delivery require the requested current result. Raw routes stay source-scoped, with
media/rendition checks. A frozen result must be explicitly adopted with provenance and effective policy.
For structural routes preserve closure or refuse the claimed transfer. D04-contract.md §1–2 owns settlement and reuse.

## Attachment points

A01–A13 are 13 proposed attachment families (count). Clip, transition, generation and job entries remain
different owners even when their output types coincide.

| ID | Proposed attachment and native owner at pin | Boundary |
|---|---|---|
| A01 | Clip raster effect: Effects panel and `effects.apply` → ordered stack, plugins-filmcraft/crates/ui-egui/src/panels/effects.rs:107, plugins-filmcraft/crates/engine/src/commands.rs:3855, plugins-filmcraft/crates/render/src/lib.rs:659, plugins-filmcraft/crates/render/src/mask.rs:189 | Working premultiplied input at stack position. Host owns effect masks, Motion placement, clip opacity and blend. Classify before CPU region/graphic shortcuts and GPU `gpu_chain` at plugins-filmcraft/crates/render/src/plan.rs:261. Applies per occurrence in ordinary, nested, adjustment-dependent, and multicam renders. |
| A02 | Adjustment effect: backdrop stack, plugins-filmcraft/crates/render/src/lib.rs:354 and plugins-filmcraft/crates/render/src/plan.rs:532 | Separate backdrop profile, scoped to the accumulated lower canvas. Hold until CPU, plan and nesting semantics agree. |
| A03 | Video transition: `apply_transition` → `preview_transition` → track record → CPU/plan selection, plugins-filmcraft/crates/engine/src/commands.rs:5571, plugins-filmcraft/crates/engine/src/commands.rs:5586, plugins-filmcraft/crates/project/src/track.rs:267, plugins-filmcraft/crates/render/src/lib.rs:263, plugins-filmcraft/crates/render/src/plan.rs:420 | Chronological outgoing/incoming working layers with separate coverage and a single direction owner. See Transition contract. |
| A04 | Picture generator: File > New → item source → pool, plugins-filmcraft/crates/engine/src/commands.rs:1334, plugins-filmcraft/crates/engine/src/demo.rs:24, plugins-filmcraft/crates/engine/src/media_pool.rs:885, plugins-filmcraft/crates/media/src/generators.rs:95 | Typed procedural item with zero image inputs, declared output and clock. Clip overrides scoped to occurrence. Reopen metadata inertly. Raw-native generators keep their native path. |
| A05 | Audio generator: same item/source seam, then clip sound feed, plugins-filmcraft/crates/media/src/generators.rs:95, plugins-filmcraft/crates/render/src/audio.rs:252 | Explicit PCM offer and sample clock through source and timeline demand. A video offer supplies no sound implicitly. |
| A06 | Graphic/title layer: `graphics.newText` → graphic paint, plugins-filmcraft/crates/engine/src/graphics.rs:101, plugins-filmcraft/crates/render/src/graphic_clip.rs:656, plugins-filmcraft/crates/render/src/lib.rs:619, plugins-filmcraft/crates/render/src/plan.rs:587 | Declarative content enters host layout or raster layer enters paint order. Motion and clip stack follow graphic rendering. Native typography, fonts, controls and template editing give no guest credit. |
| A07 | Clip audio insert: `effects.apply` → clip chain, plugins-filmcraft/crates/engine/src/commands.rs:3875, plugins-filmcraft/crates/render/src/audio_fx.rs:399 | Bind channel layout, placement clock, latency and finite support. Gate before unknown-effect filtering. |
| A08 | Track/submix/Mix insert: `add_insert` → graph, plugins-filmcraft/crates/engine/src/mixer.rs:855, plugins-filmcraft/crates/render/src/mixer.rs:334, plugins-filmcraft/crates/render/src/mixer.rs:567 | Pre/post insert at the native strip with sends, compensation and automation. Separate state from clip processors. |
| A09 | Audio transition: native transition command and `mix_sequence` transition arm, plugins-filmcraft/crates/engine/src/commands.rs:5571, plugins-filmcraft/crates/render/src/audio.rs:114 | Shared group with video only when linked, independent audio spans/handles. Start with host gain law. |
| A10 | Timed text/caption proposal: caption track and `create_captions`, plugins-filmcraft/crates/project/src/caption.rs:155, plugins-filmcraft/crates/engine/src/transcript.rs:1514, plugins-filmcraft/crates/edit/src/transcript.rs:439 | Host projects derived cue origins and validates a transaction for authored cues. Burn-in/sidecar are consumers. |
| A11 | Offline jobs and structured edits: `Session::execute`, transcription publication, `edit_sequence`, plugins-filmcraft/crates/engine/src/lib.rs:1098, plugins-filmcraft/crates/engine/src/transcript.rs:1199, plugins-filmcraft/crates/engine/src/lib.rs:1493 | Host adopts a typed edit, result record or generated media after current-basis check. No writable native transcript, remix, cache or arbitrary command handle. |
| A12 | Export video/PCM processing or analysis: `spawn_export` → pipeline/AudioOut, plugins-filmcraft/crates/engine/src/export_tools.rs:545, plugins-filmcraft/crates/export/src/pipeline.rs:350, plugins-filmcraft/crates/export/src/audio_out.rs:219 | Job-local opt-in at a named cut relative to captions, resize, colour, loudness and limiter. |
| A13 | Export codec/local sink: validated settings → per-job broker, plugins-filmcraft/crates/export/src/format.rs:597, plugins-filmcraft/crates/export/src/registry.rs:109, plugins-filmcraft/crates/export/src/registry.rs:174, plugins-filmcraft/crates/platform/src/lib.rs:90 | Later bounded packets or private output units after validation. Native factory and renderer pools stay host-owned. No global registration of guest offers. |

The project reader, UI selectors, plugin-generated inspector views and command clients expose the same slot
decision. Their use of an offer is not another render stage. An importer or provider still needs a specific
qualified input profile and explicit local-media adoption. The existing demux/probe/media registrations give
no generic guest importer, device hook or live external app transport.

## Writer and derived-output census

W01–W73 are 73 route families (count) in this chapter, with variants inside a row where the same gate
owns them. This is distinct from the R11 §P0 route census. Reach below is proposed and conditional.
**Driver** consumes a checked result, including a reached inner occurrence. **Raw** reads source scope.
**Structural** preserves authored data/closure, with no live pixels. **Hold** refuses affected output until
the named path qualifies. When a driver is unqualified the final column names the boundary that must stop it.

| ID | Native route and handoff | Proposed reach and refusing owner |
|---|---|---|
| W01 | Program cold CPU, stopped/playing/scrubbing and prefetch: frame worker → `render_sequence`, plugins-filmcraft/crates/ui-egui/src/frames.rs:1525, plugins-filmcraft/crates/render/src/lib.rs:136 | Driver. Worker returns typed failure before enqueueing an image or caching it. |
| W02 | Program GPU plan, mixed, native and resident: plugins-filmcraft/crates/render/src/plan.rs:261, plugins-filmcraft/crates/render/src/plan.rs:609 | Driver only on the qualified route. Planner declines affected fast paths before submission. A forced CPU fallback evaluates or fails. |
| W03 | Program cache, upload, recent/nearest frame and plan: plugins-filmcraft/crates/ui-egui/src/app/textures.rs:20, plugins-filmcraft/crates/ui-egui/src/frames.rs:682, plugins-filmcraft/crates/ui-egui/src/frames.rs:935, plugins-filmcraft/crates/ui-egui/src/frames.rs:947, plugins-filmcraft/crates/ui-egui/src/frames.rs:1289, plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:804 | Reuse driver ticket at every lookup and texture paint. Native allowance of 64 revisions and 6 frames (counts) cannot serve affected stale current output. |
| W04 | Source monitor/direct raw display vs `render_item` → `render_seq`: plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:613, plugins-filmcraft/crates/render/src/lib.rs:878 | Raw ignores outer stack. Nested source and procedural source are drivers. Refuse at item worker and texture acquire; a nest's descendants run once per demanded occurrence. |
| W05 | Trim A/B, separate demands and nearby-texture fallback: plugins-filmcraft/crates/ui-egui/src/panels/trim_monitor.rs:50 | Raw or inner driver. Check side, sample and ticket at fallback and paint; stale left or right never stands in as current. |
| W06 | Bin icon and poster: plugins-filmcraft/crates/ui-egui/src/panels/project_views.rs:381, plugins-filmcraft/crates/ui-egui/src/app/textures.rs:74, plugins-filmcraft/crates/engine/src/keyboard.rs:57 | Raw item or nested/procedural driver. Reject stale texture even if decoded buffer was evicted; preserve authored poster time. |
| W07 | Timeline filmstrip `tile_frame`, raw or nested, sometimes unwraps multicam to inner media: plugins-filmcraft/crates/ui-egui/src/panels/timeline/clips.rs:245 | Source tiles may omit outer treatment by scope. Inner rendered nest is driver; advertised angle preview must resolve the isolated angle or refuse. Check committed head trim and occurrence key. |
| W08 | Multicam grid / Edit Cameras thumbnails: isolated angle render, plugins-filmcraft/crates/render/src/multicam.rs:73, plugins-filmcraft/crates/render/src/multicam.rs:129, plugins-filmcraft/crates/ui-egui/src/panels/multicam.rs:317, plugins-filmcraft/crates/ui-egui/src/panels/multicam.rs:340 | Driver through selected track. Refuse cache/texture for wrong angle, scope, grant or descendant, even when angles share the take. |
| W09 | SDR scopes: small Program job → signal, plugins-filmcraft/crates/ui-egui/src/panels/scopes.rs:82 | Driver. Check frame and signal; do not retain previous signal as current at worker completion or lookup. |
| W10 | HDR PQ scopes: independent working render, plugins-filmcraft/crates/engine/src/scopes.rs:33, plugins-filmcraft/crates/ui-egui/src/panels/scopes.rs:129 | Driver. Check conversion profile and worker result before adoption, even if the old PQ bit matches. |
| W11 | Source frame grab `export_frame`: plugins-filmcraft/crates/engine/src/keyboard.rs:624, plugins-filmcraft/crates/engine/src/keyboard.rs:657 | Raw or nested/procedural driver, requested full-resolution source scope. Refuse before still write for affected inner result. |
| W12 | Program frame grab, native selectable still encoding, plugins-filmcraft/crates/engine/src/keyboard.rs:624 | Driver. PNG/TIFF at either supported depth, JPEG/BMP at the lower depth; refuse before conversion/write. Optional import is a separate adoption check after encoding, plugins-filmcraft/crates/engine/src/keyboard.rs:676. |
| W13 | CLI render → Program read → file, plugins-filmcraft/apps/filmcraft-cli/src/main.rs:598, plugins-filmcraft/apps/filmcraft-cli/src/main.rs:758 | Driver. Preflight and refuse before writing, at its chosen still format and depth. |
| W14 | MCP headless `render_frame` → Session CPU → inline image, plugins-filmcraft/crates/automation/src/server.rs:456, plugins-filmcraft/crates/engine/src/lib.rs:1776 | Driver. Reply rejects unavailable sample rather than encoding a placeholder. |
| W15 | MCP app `render_frame` and `ui.screenshot`, displayed viewport/panel crop, plugins-filmcraft/crates/automation/src/server.rs:456, plugins-filmcraft/crates/automation/src/server.rs:637, plugins-filmcraft/crates/ui-egui/src/control.rs:712 | Capture is display-derived. Qualify the actual captured frame when advertised as current. A generic historical screenshot needs status outside a crop; refuse affected file/reply without it. |
| W16 | CLI/MCP/web command dispatch; web forwards control requests, plugins-filmcraft/apps/filmcraft-cli/src/main.rs:225, plugins-filmcraft/crates/automation/src/server.rs:278, plugins-filmcraft/apps/filmcraft-web/src/api.rs:57 | Delegated reach. Permission at execute and result at terminal command. Unknown command-sink route remains closed to affected output. |
| W17 | Apply Match: `render_clip` without solved grade plus working sequence reference, plugins-filmcraft/crates/engine/src/color.rs:517, plugins-filmcraft/crates/engine/src/color.rs:535, plugins-filmcraft/crates/render/src/lib.rs:808 | Two drivers (count). Distinct effective prefixes, motion/pre-opacity stage and reference. Refuse undoable grade edit if either stale. |
| W18 | LUT export/grade cube: native curve resolve and `sample_lumetri`, plugins-filmcraft/crates/engine/src/color.rs:154, plugins-filmcraft/crates/engine/src/color.rs:194 | Native utility of declared scope. Refuse any claim to bake an arbitrary guest stack into a cube without a separately truthful, qualified colour transform. |
| W19 | Mask tracking from source: plugins-filmcraft/crates/engine/src/masks.rs:668 | Raw. Verify consumed source and intended mask/placement at edit adoption; relink or scope change invalidates. |
| W20 | Video render preview write and publication: plugins-filmcraft/crates/engine/src/previews.rs:704, plugins-filmcraft/crates/render/src/preview.rs:307 | Driver at rendered segment and index insertion. Require closure, actual coverage and isolated disposable cache; forbid replacing current on failed job. |
| W21 | Video render preview hit before planning; captions added live, plugins-filmcraft/crates/engine/src/previews.rs:529, plugins-filmcraft/crates/ui-egui/src/frames.rs:1620 | Driver reuse with checked file bytes/provenance and independent cue demand. Reject old cache on pin/grant change even if authored revision holds. |
| W22 | Audio preview write, `mix_sequence` → floating WAV, plugins-filmcraft/crates/engine/src/previews.rs:751, plugins-filmcraft/crates/engine/src/previews.rs:805 | Audio driver. File and index reject incomplete/tail-incompatible or revoked mix. |
| W23 | Audio preview read / splice into playback, plugins-filmcraft/crates/engine/src/previews.rs:410, plugins-filmcraft/crates/engine/src/previews.rs:418 | Audio driver reuse. Check graph/rate/coverage and actual decoded bytes at splice; fresh mix or marked transport failure. |
| W24 | Proxy render via synthetic source sequence, `export`, plugins-filmcraft/crates/engine/src/proxies.rs:180, plugins-filmcraft/crates/engine/src/proxies.rs:247, plugins-filmcraft/crates/engine/src/proxies.rs:429 | Raw ordinary source. New live procedural or processed sequence proxy held. Gate before job and attach. Carry sibling verdict when applicable. |
| W25 | Proxy attach and draft lookup, plugins-filmcraft/crates/engine/src/proxies.rs:690, plugins-filmcraft/crates/engine/src/proxies.rs:912, plugins-filmcraft/crates/engine/src/media_pool.rs:1190, plugins-filmcraft/crates/engine/src/media_pool.rs:1491 | Raw approved rendition; original for final. Refuse missing source link or proven wrong identity. Arbitrary proxy pixels cannot prove their own provenance. Inherit receipt or label unverified. |
| W26 | Ingest copy/transcode → replace, plugins-filmcraft/crates/engine/src/proxies.rs:624, plugins-filmcraft/crates/engine/src/proxies.rs:716, plugins-filmcraft/crates/engine/src/proxies.rs:780, plugins-filmcraft/crates/engine/src/proxies.rs:828 | Raw custody. Recheck source match before replacing; refuse procedural bake/rewire without explicit adoption and de-duplication of live transforms. |
| W27 | Sequence playback worker/ring, plugins-filmcraft/crates/ui-egui/src/audio.rs:46, plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:126 | Audio driver under tier rules. Generation check at drain, reset on discontinuity, no guest on device callback. |
| W28 | Scrub/shuttle/reverse: plugins-filmcraft/crates/ui-egui/src/scrub.rs:236, plugins-filmcraft/crates/ui-egui/src/shuttle.rs:59 | Audio tier-limited. Refuse unqualified live guest dispatch; use qualified cached result or visibly marked delayed dry/silence. |
| W29 | Source audio and waveform, plugins-filmcraft/crates/ui-egui/src/source_playback.rs:63, plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:230 | Raw sample/peaks exclude timeline DSP. Nested/procedural audio requires an explicit driver, otherwise show unavailable. Never pass raw waveform as processed measurement. |
| W30 | Essential Sound processed clip signal, plugins-filmcraft/crates/engine/src/essential_sound.rs:289, plugins-filmcraft/crates/engine/src/essential_sound.rs:365 | Audio analysis driver. Revalidate measurement before applying classification, gain or normalization. |
| W31 | Normalize Mix Track: `mix_sequence` → fader edit, plugins-filmcraft/crates/engine/src/sequence_extras.rs:222, plugins-filmcraft/crates/engine/src/sequence_extras.rs:242 | Audio driver. Capture graph plus output interval and demand; reject stale measure before undo commit. |
| W32 | ASR source read/recognition, content cache and publication, plugins-filmcraft/crates/engine/src/transcript.rs:358, plugins-filmcraft/crates/engine/src/transcript.rs:626, plugins-filmcraft/crates/engine/src/transcript.rs:1081, plugins-filmcraft/crates/engine/src/transcript.rs:1199 | Raw by default, offline driver if explicit processed feed is offered. Check media/transcript revision, cancellation, model and effective dependency basis before cache/adopt. |
| W33 | Transcript file TXT/DOCX/HWPX: plugins-filmcraft/crates/engine/src/transcript_export/mod.rs:105, plugins-filmcraft/crates/engine/src/transcript_export/mod.rs:148 | Current projected/approved record or labelled authored freeze. Refuse stale generated transcript before file or replace. |
| W34 | Caption tracks and overlay including nested captions in picture, plugins-filmcraft/crates/render/src/lib.rs:338, plugins-filmcraft/crates/render/src/lib.rs:434, plugins-filmcraft/crates/export/src/pipeline.rs:227 | Timed-text driver on derived cues; validate selected style, map, ranges and visibility before raster or GPU overlay. Refuse unsupported embedded track in movie. |
| W35 | Caption file command: `captions::export` → neutral writer, plugins-filmcraft/crates/engine/src/captions.rs:466 | Timed-text driver if generated. Preflight cue freshness and target fidelity before write. |
| W36 | Movie sidecar SRT/VTT: `write_sidecar` currently before export, plugins-filmcraft/crates/engine/src/export_tools.rs:509, plugins-filmcraft/crates/engine/src/export_tools.rs:565 | Timed-text driver. Stage with movie and guard set commit; require derived cues projected at chosen sequence/time scope. |
| W37 | Caption upgrade to graphics, plugins-filmcraft/crates/engine/src/graphic_templates.rs:938 | Timed-text dependent edit. Validate cue/layer identity and clocks before replacement. |
| W38 | Graphics template thumb/cache/PNG write: `thumbnail`, `thumbnail_cached`, plugins-filmcraft/crates/engine/src/graphic_templates.rs:171, plugins-filmcraft/crates/engine/src/graphic_templates.rs:213, plugins-filmcraft/crates/engine/src/graphic_templates.rs:598 | Graphic driver or hold. Fresh template pixels need their own capture, including stored-font generation. Refuse cached/encoded PNG without it. |
| W39 | Graphics template JSON export/install: plugins-filmcraft/crates/engine/src/graphic_templates.rs:444, plugins-filmcraft/crates/engine/src/graphic_templates.rs:555 | Structural. Refuse opaque placement re-export unless closure and consumer format both preserve it. |
| W40 | Queue/direct/quick/CLI export entry: `pump_queue` → `spawn_export` → immutable snapshot, plugins-filmcraft/crates/engine/src/export_tools.rs:545, plugins-filmcraft/crates/engine/src/export_tools.rs:833, plugins-filmcraft/crates/engine/src/export_tools.rs:1242 | Driver preflight at enqueue and job start; seal original rendition and keep current authority checks during job. |
| W41 | Export CPU working pixels: `Pipeline` render → `finish` conversion/place/overlay, plugins-filmcraft/crates/export/src/pipeline.rs:288, plugins-filmcraft/crates/export/src/pipeline.rs:350 | Driver. Check capture, profile and actual finished planes; native slates do not satisfy strict demanded media. |
| W42 | GPU float/mixed, renderer pool, recoverable NV12 → CPU after device error, plugins-filmcraft/crates/export/src/registry.rs:174, plugins-filmcraft/crates/gpu/src/export_renderer.rs:155, plugins-filmcraft/crates/render/src/plan.rs:683 | Hold mixed/device route until actual plan plus re-decode verifies; revalidate receipt after device loss. CPU retry may rerun only pure work within same ticket/deadline. |
| W43 | GPU direct RGBA8 accepts dimensions/length, bypasses `finish`, plugins-filmcraft/crates/export/src/pipeline.rs:297 | Hold when a binding or export stage is reached. Gate prior to direct dispatch, then prove exact applied stages and final bytes before enabling. |
| W44 | Software H.264, ordinary/high-depth/intra profiles and two-pass rewind, plugins-filmcraft/crates/export/src/encoders.rs:504, plugins-filmcraft/crates/export/src/job.rs:607 | Driver via W41. Each pass/frame and pass-specific intermediates checked; second encoder is new. |
| W45 | H.264 software eight-bit prepare-ahead and overlap, plugins-filmcraft/crates/export/src/encoders.rs:375, plugins-filmcraft/crates/export/src/encoders.rs:438, plugins-filmcraft/crates/export/src/encoders.rs:476, plugins-filmcraft/crates/export/src/job.rs:125, plugins-filmcraft/crates/export/src/job.rs:686 | Hold affected prepare shortcut until consumption checks the actual selected YUV, index, pass, ticket and layout. Reject stale same-length planes; invalidate on pending, failure, cancel and rewind. |
| W46 | H.264 hardware and HEVC, VideoToolbox/NVENC/AMF, plugins-filmcraft/crates/platform/src/hardware_encode.rs:128, plugins-filmcraft/crates/platform/src/nvenc/export.rs:241, plugins-filmcraft/crates/platform/src/amf/export.rs:12 | Picture driver where backend present and qualified. Check actual encoder input and packet correspondence, including software fallback for H.264 Auto. HEVC has no native software fallback here. |
| W47 | AV1 NVENC, plugins-filmcraft/crates/platform/src/nvenc/export.rs:325 | Same picture gate; unsupported device fails selection, no built-in software path. |
| W48 | ProRes, DNxHR, APV and MJPEG factories, plugins-filmcraft/crates/export/src/encoders.rs:187, plugins-filmcraft/crates/export/src/encoders.rs:249, plugins-filmcraft/crates/export/src/encoders.rs:345, plugins-filmcraft/crates/export/src/encoders.rs:36 | Picture driver. Qualify each actual packed/float/alpha/HDR input and decoded artifact supported by that profile. |
| W49 | Movie mux: MP4/QuickTime or Matroska, MXF OP1a/OP-Atom using selected DNxHR/ProRes/H.264 essence, plugins-filmcraft/crates/export/src/settings.rs:548, plugins-filmcraft/crates/export/src/settings.rs:556, plugins-filmcraft/crates/export/src/job.rs:624, plugins-filmcraft/crates/export/src/job.rs:762, plugins-filmcraft/crates/export/src/job.rs:796 | Picture and selected audio drivers. Verify packet-to-input provenance through interleave, drain/EOF and commit; distinguish MXF essence from container and distinct file members. |
| W50 | Web stepped movie Pending versus desktop fatal Pending, plugins-filmcraft/crates/engine/src/export_tools.rs:573, plugins-filmcraft/crates/export/src/run.rs:130, plugins-filmcraft/apps/filmcraft-web/src/webcodecs.rs:660 | Hold affected web branch until fresh same-ticket retry proves no wrong prepared input. Desktop aborts and discards staged members. |
| W51 | GIF construction/finish, plugins-filmcraft/crates/export/src/run.rs:215, plugins-filmcraft/crates/export/src/run.rs:227 | Picture driver. Check each composited palette input and terminal file; no successful truncated GIF. |
| W52 | Numbered PNG/TIFF/BMP/JPEG/TGA/DPX/EXR, plugins-filmcraft/crates/export/src/format.rs:191, plugins-filmcraft/crates/export/src/run.rs:241, plugins-filmcraft/crates/export/src/output.rs:93 | Picture driver per member; qualify each precision/alpha conversion. Existing names cannot stand in for trusted member receipts. Abort affected set on skipped/stale/missing frame. |
| W53 | WAV/AIFF PCM and FLAC, plugins-filmcraft/crates/export/src/run.rs:150, plugins-filmcraft/crates/export/src/audio_out.rs:219 | Audio driver. Check exact sample span, rate, layout and qualified mix before writing or finalizing. |
| W54 | AAC ADTS or M4A and MP3, plugins-filmcraft/crates/export/src/aac_out.rs:77, plugins-filmcraft/crates/export/src/mp3_out.rs:18 | Audio driver. Refuse invalid input prior to encoder, and validate flush/packet association before visibility. |
| W55 | Movie/MXF PCM, AAC or FLAC per container, loudness and mix-store, plugins-filmcraft/crates/export/src/settings.rs:654, plugins-filmcraft/crates/export/src/job.rs:343, plugins-filmcraft/crates/export/src/audio_out.rs:219 | Audio driver. Check measurement and mix-store reuse, limiter stage and drained samples. PCM measure earns no delivered-bitstream loudness guarantee. |
| W56 | Output open/truncate, memory/output-sink, terminal flush/report, plugins-filmcraft/crates/export/src/output.rs:46, plugins-filmcraft/crates/export/src/output.rs:93, plugins-filmcraft/crates/export/src/job.rs:796 | Host custody across all branches. Stage affected bytes privately; revoke/cancel before commit exposes no member or successful report. Refuse unsupported commit topology. |
| W57 | AAF DNxHR mixdown MOV or MXF, `mixdown` → blocking `export`, plugins-filmcraft/crates/engine/src/aaf_omf.rs:365, plugins-filmcraft/crates/engine/src/aaf_omf.rs:425 | Picture driver or hold; native provider shares monitor decoders. Bind actual rendition, require scope and set gate before AAF or essence publication. |
| W58 | AAF/OMF `render_clip` WAV and embedded/separate/mono essence vs linked copy, plugins-filmcraft/crates/engine/src/aaf_omf.rs:176, plugins-filmcraft/crates/engine/src/aaf_omf.rs:411, plugins-filmcraft/crates/engine/src/aaf_omf.rs:444 | Native processed clip path exists. Hold affected clip audio until original clocks and mix scope are proved. Linked copy is raw; no claim to processed buses. Container and all necessary essence settle together. |
| W59 | FCP7 XML and FCPXML shared adapter, plugins-filmcraft/crates/engine/src/interchange.rs:188, plugins-filmcraft/crates/interchange/src/lib.rs:595, plugins-filmcraft/crates/interchange/src/timeline_model.rs:972 | Structural only. Refuse unsupported records or explicit qualified bake with disclosed lowered editability. Reject substituted/slate picture for strict bake. |
| W60 | EDL single/per-track: plugins-filmcraft/crates/interchange/src/lib.rs:606, plugins-filmcraft/crates/interchange/src/edl.rs:585, plugins-filmcraft/crates/interchange/src/edl.rs:867 | Structural. Preflight every track before initial write; reject dissolve substitution/loss for demanded placement. Import distinct at plugins-filmcraft/crates/interchange/src/common.rs:699. |
| W61 | OTIO shared timeline model: plugins-filmcraft/crates/interchange/src/timeline_model.rs:55, plugins-filmcraft/crates/interchange/src/timeline_model.rs:260, plugins-filmcraft/crates/interchange/src/timeline_model.rs:934 | Structural. Require proof of lossless extension/old-reader refusal or qualified bake; general interoperable placement export held. |
| W62 | ALE source log and interchange import essence extraction, plugins-filmcraft/crates/engine/src/project_tools.rs:873, plugins-filmcraft/crates/engine/src/interchange.rs:35, plugins-filmcraft/crates/engine/src/interchange.rs:59 | Raw declared log/copy scope. Preserve source verdict or fail adoption; never infer a live placement from a label or baked pixel. |
| W63 | Native selection project, Save As Template, project import and duplicate, plugins-filmcraft/crates/engine/src/project_tools.rs:680, plugins-filmcraft/crates/engine/src/project_tools.rs:764, plugins-filmcraft/crates/engine/src/project_tools.rs:851, plugins-filmcraft/crates/engine/src/commands.rs:4998 | Structural. Require full closure and fresh IDs for copies, or refuse; retain opaque disabled and missing records. |
| W64 | Project Manager collect/consolidate, `used_ranges`, preview copy and project encode, plugins-filmcraft/crates/engine/src/project_manager.rs:28, plugins-filmcraft/crates/engine/src/project_manager.rs:199, plugins-filmcraft/crates/engine/src/project_manager.rs:336, plugins-filmcraft/crates/engine/src/project_manager.rs:427 | Structural plus raw media, via copy or `proxies::transcode`, then shift source time and write project last. plugins-filmcraft/crates/engine/src/project_manager.rs:363. Refuse approximate source trim for activated ramp, and unqualified preview copy. Rekey at destination, preserving port dependencies. |
| W65 | Flat save/Save As/backup and folder revision publication, plugins-filmcraft/crates/engine/src/commands.rs:5823, plugins-filmcraft/crates/format/src/lib.rs:101, plugins-filmcraft/crates/engine/src/folder_edit.rs:75, plugins-filmcraft/crates/format/src/project_folder/editor.rs:201 | Structural. Classify required schema before replace. Reject stale or too-new destination and unsafe downsave. |
| W66 | Interval autosave/rotate/optional Save Current and clean-exit metadata, plugins-filmcraft/crates/engine/src/autosave.rs:1039, plugins-filmcraft/crates/engine/src/autosave.rs:1319, plugins-filmcraft/crates/engine/src/autosave.rs:1356, plugins-filmcraft/crates/format/src/autosave.rs:138 | Structural. Disjoint names and compatible payloads, generation/path check at overwrite, old-match pruning fence. |
| W67 | Crash journal / folder checkpoint, pointer, discover/load/restore/discard, plugins-filmcraft/crates/engine/src/autosave.rs:706, plugins-filmcraft/crates/engine/src/autosave.rs:733, plugins-filmcraft/crates/engine/src/autosave.rs:762, plugins-filmcraft/crates/engine/src/autosave.rs:1243, plugins-filmcraft/crates/engine/src/commands.rs:6021 | Structural. Validate each carrier and checkpoint identity with shared floor; keep prior valid pointer on failure. Old launch, recovery open and clean exit must leave foreign artifacts alone. Restore inert with no bypass. |
| W68 | Local preferences, caption styles, export presets and profile configuration, plugins-filmcraft/crates/engine/src/settings/schema.rs:755, plugins-filmcraft/crates/engine/src/autosave.rs:472, plugins-filmcraft/crates/engine/src/captions.rs:103, plugins-filmcraft/crates/engine/src/export_tools.rs:1442 | Structural/settings. Migrate without granting privileges or deleting unknown placements. Preset transfer preserves exact binding or refuses; ordinary style/preset data grants no authority. |
| W69 | Media Browser file thumbnail/hover: file preview target and upload, plugins-filmcraft/crates/ui-egui/src/panels/media_browser/entries.rs:13, plugins-filmcraft/crates/ui-egui/src/panels/media_browser/entries.rs:71, plugins-filmcraft/crates/ui-egui/src/panels/media_browser/entries.rs:143 | Raw file scope. Gate source verdict on cached thumbnail and hover, including unopened sibling documents. |
| W70 | Scene Detect source scan and apply marks/splits, plugins-filmcraft/crates/engine/src/scene_detect.rs:143, plugins-filmcraft/crates/engine/src/scene_detect.rs:288, plugins-filmcraft/crates/engine/src/scene_detect.rs:312 | Raw analysis before outer occurrence effects. Check source, map and target basis before edit; hold any processed-analysis profile pending proof. |
| W71 | Stabilizer analysis stores a path on the effect, plugins-filmcraft/crates/render/src/vfx.rs:234, plugins-filmcraft/crates/engine/src/stabilizer.rs:264, plugins-filmcraft/crates/engine/src/stabilizer.rs:435 | Native analysis disables effects for its sampling environment. Revalidate actual support and target before storing, refuse affected inner source if stage or receipt unproved. |
| W72 | Audio Gain dialog amplitude and peak-dependent gain, plugins-filmcraft/crates/engine/src/mixer.rs:1197, plugins-filmcraft/crates/engine/src/mixer.rs:1235 | Raw before clip gain, then authored gain applied for display. Keep scope explicit; invalidate on source/range change and refuse incomplete source demand before derived gain edit. |
| W73 | Separate import action for generated still, or direct reference after local output, plugins-filmcraft/crates/engine/src/keyboard.rs:676, plugins-filmcraft/crates/engine/src/keyboard.rs:680 | Explicit authored adoption of a qualified frozen artifact. Revalidate before linking and include capture provenance. A publish-then-failed-import outcome is a file result only. |

**Search performed.** Compared D07 §2, §7–9 against R07 §3–8, R11 §P0 and the writer omissions in
R06b-d06r2-recheck.md §Cutover walk and E-12 and settlement. Used `rg` over the FilmCraft manifests and
`crates/{engine,ui-egui,render,gpu,export,format,interchange,media,codecs,platform,automation}` and `apps`.
Searched render calls `render_sequence|render_item|render_program|render_frame|mix_sequence|mix_graph|clip_signal`;
record/cache reuse `prepare_ahead|recent|nearest|poster|thumbnail|waveform|preview|proxy|recover|autosave`;
and publication `write_file|atomic_write|OutputSink|write_output|screenshot|save_folder|export|copy|register_encoder`.
Read dispatch/default arms and downstream readers at the pin. Matched old names and blobs with a local-only Git
comparison. Supplemented consumer ownership with D01 §FilmCraft, D04-contract.md §2 and S02 §Primary editors.
The census defines proposed gates for traced families. Conditional platform paths and unknown branches still require
a writer-specific installed trace before qualification.

### Two independent delivery paths

**Desktop H.264.** `spawn_export` currently writes sidecar first, captures project and uses
`full_res_provider(...).own_sources().recording()`. `export_here` errors on pending. Decoder GOP, colour/LUT,
native temporal and graphic memos, and reused renderer can all supply inputs ahead of handoff.
See plugins-filmcraft/crates/engine/src/export_tools.rs:565, plugins-filmcraft/crates/export/src/run.rs:130,
plugins-filmcraft/crates/codecs/src/gop.rs:261, plugins-filmcraft/crates/render/src/colorman.rs:46,
plugins-filmcraft/crates/render/src/luts.rs:110, plugins-filmcraft/crates/render/src/vfx/temporal.rs:454,
and plugins-filmcraft/crates/render/src/graphic_clip.rs:555. W41–W45 distinguish CPU, direct and prepared data.
`render_batch` can call prepare before Pending is settled. `ready.remove(index)` prefers same-shaped prepared YUV.
Check the plane bundle the encoder actually takes, after selecting it and before encoding; the check on RGBA alone
cannot stop a same-index replacement. Invalidate overlapping `Ahead` and prepared entries on failure, retry and pass
reset. Inject an old plane after check of the wrapper and then revoke before mux/commit. Terminal output currently
opens the final name with truncate. Test cancellation after sidecar staging and between members; no final file,
sidecar or success report can become visible through an unsupported set protocol. Qualify private same-volume
directory commit or journal plus commit-aware readers as allowed by D04-contract.md §1; hold unsupported destinations.

**AAF/OMF.** `prepare_audio` can render a synthetic clip WAV with DSP: it rewrites source start, speed and reverse,
so the clip parameter clock can differ from Program. AAF separately invokes DNxHR mixdown with a captured project
and the full-res provider without private owned decoders. Both go through export, then the container is written.
See plugins-filmcraft/crates/engine/src/aaf_omf.rs:176, plugins-filmcraft/crates/engine/src/aaf_omf.rs:365,
and plugins-filmcraft/crates/engine/src/aaf_omf.rs:423. Retain independent requests for clip audio and working
picture, preserve original clocks for a claimed matching bake, and revalidate at essence and container publication.
A submix-only effect, a revoked mixdown and an affected clip with retime must each exercise a refusing arm.
A linked copy stays source scope. Audio chain keys at plugins-filmcraft/crates/render/src/audio_fx.rs:347
and graph cache at plugins-filmcraft/crates/render/src/mixer.rs:929 need implementation and graph generations.

### Transition contract

Edit geometry is validated by `preview_transition` and native trim bounds. Geometry alone cannot prove
decodable handles. Qualify one half-open span over chronological endpoints, using a named before/after extension
for each side. The track can retain overlapping transitions after insertion and choose the first covering video
entry. Reject ambiguous guest overlap and backdrop until covered. Missing authored endpoint is a declared empty
input where the slot permits it. Existing endpoint without qualified decode refuses. Keep cut-follow/orphan
rules and remap on copy. Native handles, overlap and reverse owners are
plugins-filmcraft/crates/edit/src/lib.rs:773, plugins-filmcraft/crates/edit/src/lib.rs:1387,
plugins-filmcraft/crates/edit/src/transitions.rs:120, plugins-filmcraft/crates/project/src/track.rs:213,
plugins-filmcraft/crates/render/src/lib.rs:268 and plugins-filmcraft/crates/render/src/audio.rs:124.

Bind chronological A/B and direction, or normalized A/B after a single transformation with normalized progress.
Do not apply both. The ordinary CPU uses `apply_timed`; the plan-side CPU helper still uses `apply_scaled`.
GPU transition swaps and symmetric shortcuts differ. Carry exact elapsed, period and direction with both sides'
opacity and support. Compare asymmetric, translucent sentinels with pattern time, reversed cut, trimmed handles
and missing decode against previous source and both writer paths.
See plugins-filmcraft/crates/render/src/transitions.rs:44, plugins-filmcraft/crates/render/src/plan.rs:451,
plugins-filmcraft/crates/render/src/plan.rs:468, plugins-filmcraft/crates/render/src/plan.rs:749,
and plugins-filmcraft/crates/gpu/src/transition.rs:46.

## Time and picture identity

**Before the native change.** `source_time_at` and `effect_time_at` use the native mapping. The only moving
speed is `TrackItem.speed`. Both constant and keyed `time_remap.speed` values are dormant. Paste/import and
duplicate-frame detection touch that field without running its curve. The native binary64 evaluation order,
rounding, reverse predecessor and Hold Filters distinction remain compatibility semantics.
See plugins-filmcraft/crates/project/src/track.rs:193, plugins-filmcraft/crates/project/src/track.rs:210,
plugins-filmcraft/crates/project/src/track.rs:221, plugins-filmcraft/crates/project/src/effect.rs:409,
plugins-filmcraft/crates/engine/src/clip_ops/edit_menu.rs:208, plugins-filmcraft/crates/engine/src/prfpset.rs:565
and plugins-filmcraft/crates/engine/src/sequence_tools.rs:534.
Uniformly refuse demands for active intrinsic speed or strict off-time on unqualified routes. No preview/export
keyed-speed split exists to fix. Only qualified legacy constant motion, reverse and holds may be offered.
Initially private current-input raster can return the ordinary adapted input within its stated profile.

**D13a-temporal-r2.md §One request and D24-time-map.md §3.1 govern after migration.**
The bases are `Local(k)`, `Source(k)` and `SourceAt(t)`. A port fixes stage, space/grid, reach, edge, lookup
and sampling profile. Anchor is declared reach for an absolute raw demand, not a selector. Local shifts by
the containing sequence period preserving phase. Local zero equals the ordinary input at that same port
and profile. Local can evaluate an earlier processed prefix with the target's masks and clocks. Source counts
in presentation order on a bound raw leaf. SourceAt is exact or explicit bracket on that leaf. Reject
processed source-ordinal/absolute reads, implicit inverse through a hold, cycles and unreachable backdrop.
Prefix dependencies include off-time nested reads. Native stabilization's prefix/analysis memos are no proof
of a full deterministic prefix. See plugins-filmcraft/crates/render/src/vfx/temporal.rs:454.

**Exact map.** Keep the typed, revisioned chain, with checked reduced rational instants and sample indices
at each rate, origin, occurrence and owned piece. Apply each transform once. Preserve mapping and adaptation
receipts separately. Evaluate half-open ownership before rounding. Transport sided queries through decreasing
edges; preserve FilmCraft's strict predecessor for reverse picture lookup. Declare handle extent, extension,
side and rounding separately. Do not flatten nested curves or collapse disjoint supports. Inversion is optional.
D24-time-map.md and R24-time-map-review.md own bounds/activation; adopt D13a §TimeMap amended for sided
composition, exact audio rates and rejection on unproved conversions.

**Explicit activation.** Save record-relative keyed magnitudes and segment kind (constant or linear), anchor,
original duration, orientation and map revision. Integrate once from original zero, using trapezoids for
linear speed. Forward adds the integral to source in; reverse starts at integrated source out and subtracts
it, with Before lookup. Holds override picture; only Hold Filters pins the parameter clock. Trim and split
preserve original coordinates and integral. Moves change the occurrence origin. Activate linked members
atomically, with undo and safe reopen. Do not extrapolate beyond a declared handle. Gate source out, editorial
trim and slip, transitions, tiles, nested maps, scrubbing, stretch/mixer, captions, Project Manager and
CPU/GPU/writers on the same map contract. Rollback preserves legacy projects; the previous reader refuses an
activated record before rewriting flat, folder, backup or recovery data.

**Deciding arithmetic, from R07 §5 and D13a §Worked cases.** At 200 ms of a 400 ms clip with native speed
1 and an intrinsic linear 1→3 ramp, native source is 200 ms, integral gives 300 ms and instantaneous
multiplication incorrectly gives 400 ms. Source out is native 400 ms versus activated 800 ms. Constant
intrinsic 2 also leaves 200 ms at that query. Test non-midpoint and split/trim equality alongside these arms.
For the reverse 2× fixture at centre 120 ms, exact presentation indices select labels
`[355,315,205,155,75]`; the native nominal 25 fps floor gives `[355,255,155,100,30]` (ms, arithmetic).
Four of five differ (count), including centre, native 155 ms versus strict 205 ms (arithmetic).
See plugins-filmcraft/crates/render/src/lib.rs:726 and plugins-filmcraft/crates/codecs/src/mp4.rs:915.
Do not change only the off-time taps while keeping a legacy ordinary centre on a strict port.

**Never decodes.** At request 160 ms with indexed starts 100, 155 and 205 ms (fixture arithmetic),
`sample_at` selects 155. If never emitted, flush can fall back to 100 already in the GOP cache; finished
returns a frame with informational pts. The clip can proceed to encoder without expected/actual proof.
See plugins-filmcraft/crates/codecs/src/mp4.rs:559, plugins-filmcraft/crates/codecs/src/gop.rs:269,
plugins-filmcraft/crates/codecs/src/gop.rs:781, plugins-filmcraft/crates/codecs/src/gop.rs:1092,
plugins-filmcraft/crates/codecs/src/gop.rs:1097 and plugins-filmcraft/crates/frame/src/lib.rs:135.
Strict read returns typed unavailable after bounded same-ticket retry. Permitted edge repeat/transparent
is applied to declared support at resolution. It cannot substitute for a missing in-range decode. A native
numbered source also tries adjacent files on missing/failed reads at
plugins-filmcraft/crates/media/src/sequence.rs:242; strict numbered support requires its own token.

**Decoder-confirmed identity.** D13a §Identity binds source generation, track, rendition, index revision,
edit offsets, interpretation, access/coding identity and presentation row to the expected sample. Match the
actual emitted decoder token and immutable backing, including layout/quality and decoder generation.
PTS can support a proved bijection only. VideoToolbox ignores callback pts at
plugins-filmcraft/crates/platform/src/videotoolbox.rs:121 and carries submitted context at
plugins-filmcraft/crates/platform/src/videotoolbox.rs:316. Test reorder/duplicate/delayed delivery, actual row
identification, scaled proxy/original, NVDEC, non-MP4, and recovery from NV12/device loss separately.
Keep unsupported index/decoder pairs held. Composite/interpolated reads retain ordered contributors and exact
weights. Immediately bind through upload, cache and final transformed planes to actual writer input/ordinal.
Perform no proof-only re-decode on a successful qualified read. In the failure fixture make the substitute
indistinguishable by dimensions and rate; test both AAF and H.264. Inject a same-index poisoned prepare entry.
Web pending has a separate retry fixture. A timestamp, stamp or output index alone cannot qualify pixels.

## Audio and timed text

Classes follow D32-sound-timed-data.md §2–6. They describe proposed offers. K is a prepared host DSP graph,
S a small carried-state worker insert, H a qualified prerendered result and M an offline job. Timed text is a
separate family with authored or source-derived cues. Device budget values are arithmetic inputs:
512 samples and 48,000 Hz are the preference defaults, not a measured entitlement, at
plugins-filmcraft/crates/engine/src/settings/prefs.rs:208. Mix-ahead is about 0.2 s (estimate from native
configuration, plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:20).

| Native route | D32 class / scope, proposed check |
|---|---|
| Clip audio and strip/submix/Mix inserts, plugins-filmcraft/crates/render/src/audio_fx.rs:399, plugins-filmcraft/crates/render/src/mixer.rs:567 | K first for gain, EQ, dynamics and bounded delay. S only on qualified desktop worker. H offline for heavy/late work, M creates media/records by job. Preserve pre/post and graph topology. |
| Generator and raw Source, plugins-filmcraft/crates/media/src/generators.rs:95, plugins-filmcraft/crates/ui-egui/src/source_playback.rs:63 | Raw source audition/peaks remain raw. Host-kernel generator K after a PCM offer; heavy/model generation H/M settled media. Hold custom streaming source until separately qualified. |
| Normal playback, plugins-filmcraft/crates/ui-egui/src/audio.rs:46, plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:126 | K or qualified S with prefill; H cache or marked delayed dry, M adopted source. Recheck generation at ring drain. |
| Scrub, shuttle, reverse, browser/device callback, plugins-filmcraft/crates/ui-egui/src/scrub.rs:236, plugins-filmcraft/crates/ui-egui/src/shuttle.rs:59, plugins-filmcraft/apps/filmcraft/src/audio.rs:1 | Qualified host K or H playback where supported. No S guest on callback, scrub, shuttle, reverse or web; show marked delayed dry/silence. Web S requires an independent runtime decision. |
| Bounce, preview and container audio, plugins-filmcraft/crates/engine/src/previews.rs:751, plugins-filmcraft/crates/export/src/audio_out.rs:219 | K/S on qualified offline replica, H validated cache or fresh offline render; M already adopted. A failed active DSP path refuses delivery. |
| Audio transition and handles, plugins-filmcraft/crates/render/src/audio.rs:114, plugins-filmcraft/crates/render/src/audio.rs:160, plugins-filmcraft/crates/render/src/audio.rs:176 | K host gain law first; section D32 §5 group uses shared cut/reverse with independent side spans. Native gains ignore `Transition.reverse`; chronological IDs must survive. Test asymmetric impulse and absent versus unreadable side. |
| Loudness, classification, Normalize Mix and AAF bounce, plugins-filmcraft/crates/engine/src/essential_sound.rs:289, plugins-filmcraft/crates/engine/src/sequence_extras.rs:222, plugins-filmcraft/crates/engine/src/aaf_omf.rs:176 | Offline measurements and edits see qualified K/S/H outputs where their declared scope reaches them. M for non-causal analysis or isolation. Delivered-file analyser depends on decoded output proof. |
| Transcript recognition, projected sequence words and generated captions, plugins-filmcraft/crates/engine/src/transcript.rs:358, plugins-filmcraft/crates/engine/src/transcript.rs:1199, plugins-filmcraft/crates/engine/src/transcript.rs:1514, plugins-filmcraft/crates/edit/src/transcript.rs:3 | M offline speech/translation proposal and typed timed-text result. Adopt through native edit and provenance; no direct mutation of transcript/remix types. |
| Caption tracks, file write, burn-in, upgrade to graphics, plugins-filmcraft/crates/project/src/caption.rs:155, plugins-filmcraft/crates/engine/src/captions.rs:466, plugins-filmcraft/crates/render/src/lib.rs:434, plugins-filmcraft/crates/engine/src/graphic_templates.rs:938 | Timed text. Native edit and raster burn; later bounded cue-to-raster styling port or job/exporter. No embedded broadcast writer at pin, plugins-filmcraft/crates/engine/src/project_tools.rs:341. |

State key includes occurrence, graph and exact implementation digest, grant generation, consumer, source,
layout/rate and next sample. Freeze automation by declared clock, pass ramps on exact sample positions, arm
off callback, and render declared preroll, latency and finite tail. Native clip span cuts tails today at
plugins-filmcraft/crates/render/src/audio.rs:213. Deliver no guest call, allocation or wait on device callback.
Apply D32 worker limits. Trap can produce marked latency-aligned dry for preview; lateness absorbed by the
ring is diagnostic. Fail affected export unless explicitly bypassed by the authored edit. Already submitted
hardware PCM cannot be recalled. D32 §8's impulse, tail, seek, underrun and mix-store tests compare equal rates
and profiles. Test same-ID upgrade before the next block and flush queued old blocks on revoke.

Authored captions follow native sync lock and sequence-time edits, including rate stretch; slip leaves them.
Derived cues follow exact source-word projection under slip, retime and nest. Promoted authored cues retain
provenance and can become out of date. Native nested cues burn into pixels, but a claimed parent sidecar of
derived cues requires explicit projection. See plugins-filmcraft/crates/edit/src/lib.rs:385,
plugins-filmcraft/crates/edit/src/lib.rs:846 and plugins-filmcraft/crates/render/src/lib.rs:338.
SRT/WebVTT/TTML preserve millisecond-representable times (arithmetic quantization). SCC/MCC/STL are
frame-quantized and may lose characters/position/service data. Report Exact, TimesExact or Lossy reasons
and refuse fidelity promises exceeding neutral cues. Keep model, generated media, fractional delay,
time-frequency selection and embedded caption transport open per D32 §3–6.

## Footage from sibling editors

D34-cross-editor-footage.md §1.2, §4–7 is the dependency. FilmCraft reads PhotoCraft ZIP full-composite stills,
converts profile and returns a still. It has no layer read or live PhotoCraft evaluation; there is no live
EC/FC project render reader. EC interchange links media paths, and flattened image/movie transfers are
ordinary media unless carrying an admitted provenance contract. See plugins-filmcraft/crates/media/src/still.rs:72,
plugins-filmcraft/crates/media/src/still/pcraft.rs:16, plugins-filmcraft/crates/media/src/still.rs:253 and
plugins-filmcraft/crates/media/Cargo.toml:14. The locked library is `9ed0b22e4e41`, distinct from the mirror HEAD.
The old reader accepts a parseable newer manifest's named full composite. Its flag means which member was read.
It says nothing about freshness. See plugins-craft-libs/crates/doc/src/pcraft.rs:169 at `9ed0b22e4e41`.

- **F1:** producer must omit both legacy composite members and bytes if its own current export preflight
  would refuse. Thumbnail may survive solely for UI. Omitting just full leaves newer-library EC exposed
  to preview fallback. Old FilmCraft cannot be hardened by new-reader checks alone.
- **F2:** bind raw document JSON bytes and exact decoded entry bytes to the receipt, producer and listed
  package/current policy. Current delivers. Mismatch refuses. Missing receipt with non-native filter, or
  unknown receipt revision, shows unverified in preview and refuses final unless explicitly adopted as a
  labelled freeze by policy. Legacy with demonstrably native-only records retains native behaviour.
  Unknown/uninspectable command state is unverified. Policy denial cannot be accepted by adoption.
  Map verdict before StillSource publication. Carry digest/verdict into pool, proxy, thumbnails, watches,
  analysis, queue, AAF and Project Manager. Stamp change triggers re-read, and current policy can invalidate
  existing source without stamp change. Same-stamp poisoned replacement tests byte identity at load/use.
- **F3:** require the carrier floor that prevents old PhotoCraft resave on Craft placement documents. D34
  proposes manifest revision 2, while D08 revision 2 keeps manifest revision 1. This is an unresolved
  producer/format decision. FilmCraft keeps affected legacy/current delivery held until an archived producer
  and both old readers verify the omission and old-resave fence, then re-pin the qualified craft-doc.
  The consumer must neither execute a sibling guest nor recover hidden pixels from arbitrary embedded caches.

Check stale smart-filter PNG with valid ICC, tampered member, omitted full/preview and relink or Proxy after
watch update. Require explicit offline reason before any final render. For already flattened transfers the
producer must have passed its own guarded output; FilmCraft cannot infer freshness from the file alone.

## Persistence and native patch order

Store the typed owner and versioned slot plus stable placement ID, exact package/entry pin, authored
enabled state, native parameters/keyframes and opaque state with typed dependency references. Keep grants,
diagnostics, leases and live caches session-scoped. Unknown records reopen inert and must round-trip.
Paste Attributes, split, duplicate, Make Subsequence, nested import, subset, template and manager copy
remap owner and internal IDs atomically; unresolved external refs stay explicit. Use a single required
reader floor for flat, folder, backups, journal, restore and migration. Undo pin upgrades preserves bytes
and pin, under still-current authority. A prior native optional-field precedent expressly drops data on
resave, plugins-filmcraft/crates/project/src/effect.rs:146. The future-schema source test is
plugins-filmcraft/crates/format/src/lib.rs:679; it does not exercise all carriers.

| Cutover state | Native document and recovery | Affected render and publication |
|---|---|---|
| P0 native guards | Existing carriers continue; synthetic future carrier exercises namespace and overwrite fencing. | Native control succeeds. Injected enabled unresolved placement blocks affected routes before real sink. |
| P2 disposable installed proof | Temporary placements; deny affected Save, autosave transfer, template/clipboard escape and recovery publication. | Only named current-input private preview runs. Every affected final writer refuses. |
| P3 carrier | Admit durable opaque placement only after old reopen/resave/rotation matrix; preserve unknown and disabled on rewrite. | Unsupported placement remains inert. Old reader refuses higher-floor carrier before mutation; restore uses same floor. |
| P5 qualified delivery | Same carrier and exact pins; queue snapshots depend on current grants and confirmed inputs. | Permit named writers after real-sink and set proof. Losing result eligibility aborts before visibility. |
| P7 activated map | Old-compatible dormant curves preserved. Activation advances reader requirement and keeps linked state atomic. | Proved routes share exact clocks; incompatible writer or media profile stops. Roll back via pre-activation checkpoint or a reader that implements the new floor. |

This order gives 22 patches (count). The **P0 exit subset is 6** (count); N5a/N7 are P0 investigations
or starts, outside its mandatory landing set. D11 phase P0 means native-only; FC-P0 below is a patch ID.
Paths in this table are relative to FilmCraft. D11-release-plan.md §Patch graph and §P0–P7 supply release
dependencies; the splits below incorporate R11 §Patch graph, P0 route census and Rollback and phase verdicts.

| Patch, phase | Native edit set and enables | Deciding check |
|---|---|---|
| N1 · P0 | `engine/src/{lib,commands}.rs`, `automation/src/server.rs`, CLI/web command entries. Caller/target admission seam before dispatch. | Named target via same request UI/CLI/MCP/web, allowed native action succeeds and injected denied action never reaches edit/write. P0 uses native test policy, not future kit grants. |
| P1n · P0 | `project/src/{effect,track}.rs`, `render/src/{lib,mask,vfx,effects,plan,gpufx,audio_fx,mixer}.rs`. Classify tagged, orphan or unknown enabled placement before all dispatch shortcuts. | Inject unknown enabled effect, insert and transition. No input clone, silent `filter_map`, fake native substitute or successful delivery. Explicit bypass is tested separately. |
| Sink guards · P0 | `ui-egui/src/{frames,app/textures,control}.rs`, viewer/scopes/trim/tiles/multicam, `automation/src/server.rs`, and W01–W73 terminal writers and continuations. Native refusal and per-route X7 instrumentation before guest dispatch. | Paired sentinels, prime warm state and poison selection; remove one terminal hook and require that route's test to fail. Gated fixture on every traced branch, with explicit blocked inventory for unresolved paths. |
| N2 · P0 | `format/src/autosave.rs` and recovery storage names. Existing and future slots have disjoint matcher and rotation domains. | PS1 T1: seed colliding names and lower retention. Archived reader neither overwrites nor prunes foreign slot. |
| N3 · P0 | `engine/src/autosave.rs` checkpoint pointer, session discovery/lock/metadata. Fence new recovery names from old launch/clean/prune. | PS1 T2: crash, launch/exit archived app, re-open new checkpoint with unchanged bytes; failed pointer publish retains previous valid checkpoint. |
| N4 · P0 | `engine/src/{commands,autosave,folder_edit}.rs` original write fencing, after N3 in shared file. | PS1 T3: old foreground save and Save Current contend with a newer protected file. Bytes, previous backup and valid recovery survive. Check flat and folder. |
| N5a · P0 start, before activation | `project/src/track.rs`, `edit/src/lib.rs`, `render/src/{lib,plan,audio}.rs`, engine trim, tiles, transcript and manager callers. Inert native clock facade. | X13 independent non-midpoint integral/hold/reverse witness; native fixture equality including binary64 cases before activating any ramp. Serialize with P1n. |
| N7 · P0 start, before strict time | `codecs/src/{mp4,gop,video}.rs`, `frame/src/lib.rs`. Strict expected/actual path beside compatibility fallback. | Missing emitted target with earlier same-size picture, duplicates, reorder, warm cache. Refuse strict sample, leave compatibility visibly separate. |
| N6 · Native X5 in P0, land before P8 | `export/src/{encoders,pipeline,job,run}.rs`. Prepare/consume receipt or disable affected shortcut. | Poison same-index same-length YUV between prepare and consume, across Pending and second pass; publish nothing. X5 red probe precedes fix. |
| FC-P0 · P2 | `Cargo.toml`, `engine/src/{lib,commands,settings/schema,settings/prefs}.rs`, `ui-egui/src/panels/effects.rs`, `project/src/effect.rs`. Exact-pinned local discovery and gated offers after kit admission. | Same ID/two digests (count); one enable across reopen, invalid resolver request refused through each caller. Keep session disposable. |
| FC-U1 · P2 | `project/src/{effect,track}.rs`, native keyframe/property panels; depend on FC-P0 for shared definition file. | Native lane values, keys and defaults survive edit/undo with exact pin; invalid slot and undeclared lane reject. |
| P2a · P2 before P1g | `render/src/{lib,preview,multicam}.rs`, `ui-egui/src/frames.rs`, engine derived jobs, export and automation boundary files. Attach complete ticket/receipt gates to P0 refusal paths. | Revocation after render but before upload/drain, after media/index cache hit and before analysed edit/encoder consumption. Terminal branches unqualified at this phase stay refused. |
| P1g · P2 | `render/src/{lib,mask,plan,vfx,effects,gpufx}.rs`, `gpu/src/lib.rs` and `ui-egui/src/app/textures.rs`. Bind one private current-input raster profile after P2a. | Same installed digest as EC under X14, masked/adjustment/nest controls with exact enabled scope. GPU sentinel must execute on named qualified path or branch stays refused; no CPU parity by shortcut. |
| P7 · P3 carrier | `format/src/{lib,autosave,project_folder/editor,project_folder/revisions}.rs`, engine commands/recovery/folder/import/subset/manager/paste/sequence tools, interchange adapter. | X8 archived-reader plus each writer and subset tests after N2–N4 and shared carrier. Old/missing pin and disabled state compare opaque bytes; lead common carrier freeze with unlike-host challenge. |
| Footage reader · before affected durable delivery | `media/src/{still,still/pcraft}.rs`, engine media watch, pool/proxies and all affected writers; shared craft-doc re-pin after producer F1–F3. | Valid, malformed, unknown and denied receipt through reader, warm proxies, relink and every relevant final sink. Old-resave fixture determines floor. |
| P8 · P5 delivery | `export/src/{registry,format,job,run,output,pipeline,encoders,audio_out}.rs`, engine `{export_tools,aaf_omf,keyboard}.rs`, export UI/CLI. Private job broker, guarded staged sets on named qualified profiles. | Inject revoke at plane/packet/set stages, sidecar before failure, AAF mixdown and external essence. Proxy and preview report native encoder with guest offer enabled. No release until certified sinks and rollback. |
| P4 · P7 strict time | `codecs/src/{mp4,gop,video}.rs` plus qualified non-MP4 demuxers; `platform/src/{videotoolbox.rs,nvdec/}`, `frame/src/lib.rs`, `media/src/{lib,sequence,animated}.rs`, `engine/src/media_pool.rs`, render/upload/export consumers. | D13a exact-index reverse/centre and never-decodes, signed/warm backend-by-backend. Ordered after N7/N5a and shared map/receipt protocol, direct and unsupported codecs held. |
| N5b · P7 activation | Reuse N5a callers and P7 floor. Activate exact maps only after N5a, P4 and carrier readiness; persist the activation boundary. | X13 parity on all callers after split/undo/reopen, strict centre and archived-reader refusal. |
| P3 · P7 transition binder | `project/src/{track,vtransition}.rs`, `edit/src/transitions.rs`, `gpu/src/transition.rs`, `render/src/{lib,plan,transitions,audio}.rs`. After P4/N5b for exact handle semantics. | Asymmetric alpha and direction sentinel in CPU and writers; unavailable required handle refuses. |
| P5 · P7 generator/title | `project/src/{item,graphic}.rs`, engine `{demo,graphics,graphic_templates,proxies}.rs`, `media/src/generators.rs`, `render/src/{lib,plan,graphic_clip}.rs`. Land after shared render-file changes. | Generator/title Source/Program/final with font fallback and warm-cache revoke; proxy guard exercises the new item variant. |
| P6a · P7 offline audio/cues | `render/src/{audio,audio_fx,mixer,stretch}.rs`, engine mixer/previews/essential sound/normalize/AAF/captions/transcripts, `export/src/{audio_out,mix_store,run}.rs`. K/H offline and M/timed-text adoption. | D32 impulse, tail, exact clocks, delayed dry policy in preview and refusal in delivery; slip/nest cue export, stale analysis and clip bounce. |
| P6b · P7+ desktop S | `ui-egui/src/{audio,play_ahead,source_playback,scrub,shuttle}.rs`, `apps/filmcraft/src/audio.rs` and shared mixer state. | Signed worker and measured lead, fresh state on pin change, revoked ring, seek/underrun/cancel across layouts. Keep web and unproved modes held. |

**P0 exit.** R11's 14 reached, 24 not reached and 3 unresolved (counts) are native raster execution
against 41 branch families (arithmetic), not guest parity. The 24 include raw, structural, cached and
independent branches; “partial” is cross-route coverage. Run X7 per route with explicit positive and negative
expectations. Fresh driver gets healthy sentinel and refuses failed/missing. Warm path gets a qualified hit,
then forced stale pixels/planes and refusal or qualified regeneration. Raw path preserves raw sentinel and
refuses false processed labelling. Structural path preserves opaque shape or refuses with a reason.
Use separate DSP, caption, terminal-plane and filesystem/rollback controls to reach those branches.
GPU float mixture, web Pending completion and command-dependent automation remain unresolved until actual
trace. Initially exercising only the native test harness and fault injection satisfies evidence gathering,
not an exit that claims absent kit grants or compares public plugins.

**Phase dependencies.** Answer R11 with bounded disposable X5/X6 before durable or missing-guest delivery.
Run X8 before P7 writes, and use only early carrier-compatible vectors during temporary preview. Split K-19
wire evidence for P2, reader/carrier vectors for P3, then release qualification after P8; only the last needs
FC's verified delivery. Move the PC full prepared-document preflight to its first dependent phase in D11;
it must not gate an earlier phase retroactively. Sequence shared-file collisions N3→N4, N5a after P1n,
FC-P0→U1, P2a→P1g, N6→P8 and N7→P4 before activation/audio. EC-first remains a comparison, not a hard
cycle through later phase exits. Run unlike-host design in P0 and disposable cross-host challenges before
wire freeze. A signed runtime/codec profile, independent per-route results and qualified rollback are
release predecessors. This chapter supplies no engineer-week estimate; R11's graph and barrier recalculation
supersedes D11's printed critical path pending revised dependencies.

## Pin seams and R07 disposition

S02-seam-recheck.md §Primary editors records 25 holding seams, of which 17 moved, and 6 changed
(counts). The changed bodies and their revised adapter consequence are below. F-05/F-23/F-34 retain the
native `render_revision` split. A visual-only edit need not invalidate picture identity; explicit external
grant and media-generation inputs still belong in the new key (plugins-filmcraft/crates/engine/src/lib.rs:1676).

| Seam | Pinned behaviour and required change |
|---|---|
| F-12 | Desktop plans request resident NV12 and can recover via CPU read. CLI cannot be taken as resident proof. Bind expected and actual decode on both branches and at the upload fence. plugins-filmcraft/crates/render/src/plan.rs:604, plugins-filmcraft/crates/render/src/plan.rs:683, plugins-filmcraft/crates/gpu/src/lib.rs:639 |
| F-14 | Ordinary CPU supplies playhead and frame duration to `apply_timed`; the plan-side helper still uses `apply_scaled`. Use one chronology/time binding before dispatch. plugins-filmcraft/crates/render/src/lib.rs:263, plugins-filmcraft/crates/render/src/transitions.rs:44, plugins-filmcraft/crates/render/src/plan.rs:749 |
| F-20 | Transcript publication waits out dynamic trim, checks cancellation/epoch and applies only to unchanged item/transcript bases. Content-addressed recognition cache has its own publication. Reuse its separation, with independent checked output authority. plugins-filmcraft/crates/engine/src/transcript.rs:1081, plugins-filmcraft/crates/engine/src/transcript.rs:1199, plugins-filmcraft/crates/engine/src/transcript.rs:1222 |
| F-25 | Provider pins `as_of`; owned copies gate changed-file generation. A provider constructor is no byte-level proof. Check first-open and warm path; AAF uses shared decoder route. plugins-filmcraft/crates/engine/src/media_pool.rs:443, plugins-filmcraft/crates/engine/src/media_pool.rs:995, plugins-filmcraft/crates/engine/src/media_pool.rs:1089 |
| F-31 | Experimental project folders have a revision, typed record writes and detached recovery checkpoint. Cover folder and flat reader floor, old sentinels, pointer publish and rollback. plugins-filmcraft/crates/engine/src/folder_edit.rs:75, plugins-filmcraft/crates/format/src/project_folder/editor.rs:201, plugins-filmcraft/crates/engine/src/autosave.rs:1243 |
| F-36 | Numbered re-read records the first frame and passes those bytes to the decoder. Later frames are separate loader reads and can be held by native fallback. Qualify every demanded member, avoid claiming the first stamp vouches for the entire sequence. plugins-filmcraft/crates/engine/src/media_pool.rs:965, plugins-filmcraft/crates/engine/src/media_pool.rs:352, plugins-filmcraft/crates/media/src/sequence.rs:242 |

R07-d07-review.md §1–9 supplied the row references below. **A** accepted, **C** accepted with change,
**R** rejected with evidence, **O** open with owner and deciding test. Dispositions close editorial findings
only. All execution gates mentioned in them remain prospective.

| R07 row | Disposition | Evidence / revision |
|---|---|---|
| C1 | A | Stack starts at plugins-filmcraft/crates/render/src/lib.rs:659; fetch at the old citation. |
| C2 | A | `refuses_newer` at plugins-filmcraft/crates/format/src/lib.rs:679. |
| C3 | A | Older resave loss documented at plugins-filmcraft/crates/project/src/effect.rs:146. |
| C4 | A | Informational pts at plugins-filmcraft/crates/frame/src/lib.rs:135. |
| C5 | A | Default at plugins-filmcraft/crates/engine/src/settings/prefs.rs:208. |
| C6 | A | Entry at plugins-filmcraft/crates/engine/src/commands.rs:5571, geometry in `preview_transition` at plugins-filmcraft/crates/engine/src/commands.rs:5586. |
| C7 | A | Manifest search; separate native loader at plugins-filmcraft/crates/platform/Cargo.toml:67. |
| C8 | A | Clip reverse mapping at plugins-filmcraft/crates/project/src/track.rs:213, distinct from transition direction. |
| C9 | A | EDL import fallback at plugins-filmcraft/crates/interchange/src/common.rs:699; per-track export at plugins-filmcraft/crates/interchange/src/lib.rs:606. |
| C10 | A | Intrinsic speed entirely dormant; actual calculations at plugins-filmcraft/crates/project/src/track.rs:212 and plugins-filmcraft/crates/project/src/track.rs:221. |
| I1 | A | Same track map at both pins. |
| I2 | A | Direct branch still enters at plugins-filmcraft/crates/export/src/pipeline.rs:297. |
| I3 | A | Settings schema changed; remains typed profile data. |
| I4 | A | Shared timeline adapter changed; require field-by-field preservation. |
| I5 | A | Render dispatcher changed; edit and GPU transition modules unchanged across the comparison. |
| I6 | A | Local FCP7/OTIO fixture modules deleted, FCPXML fixture blob retained. |
| I7 | A | Shared exporter already used at old pin; no deletion-induced writer change. |
| I8 | O | Repository maintainer: R07 had the objects, this local no-lazy-fetch content diff hits an old promisor object. Re-run full local diff once available. Counts below are tree/name-status only. |
| I9 | A | Current app pin matched. |
| I10 | A | Old test fixtures cannot establish current writer behaviour. |
| §3a H.264 | C | W40–W56 trace the separate prepared planes, sidecar-first and final-open path. Pending desktop errors; retry fixture belongs to web. |
| §3b AAF | A | W57–W58 distinguish DNxHR mixdown and re-clocked audio clip export. |
| §4.1 texture | A | W03 guards lookup, upload, old revision and paint. |
| §4.2 disk preview | A | W20–W23 guard both write and hit, including audio splice. |
| §4.3 thumbs/tiles | A | W06–W07 split source, nested and isolated angle. |
| §4.4 scopes | A | W09–W10 independently gate the prior signal. |
| §4.5 multicam | A | W08 includes isolated branch and warm grid generation. |
| §4.6 nested | A | W04 item target has inside/outer scope split. |
| §4.7 proxy | C | W24–W26 preserve source verdict and hold live procedural bakes. Arbitrary attachment gets no evidence by inference. |
| §4.8 queue | A | W36/W40/W56 revoke after sidecar staging, with queued capture distinct from current authority. |
| §4.9 encode | A | W45 guards the actual prepared bundle, clears on failure and refuses at handoff. |
| §4.10 audio cache | A | W27 and audio section include implementation digest, ring generation and raw waveform. |
| U1 | A | Playback revision lag/nearest plan now has W03. |
| U2 | A | AAF mixdown and AAF/OMF processed audio now have W57–W58. |
| U3 | A | Normalize Mix before fader edit W31. |
| U4 | A | Project Manager provisioning and copy/trim W64. |
| U5 | C | W14–W16 distinguish headless render and app screenshot; actual dispatch trace gates each unknown command sink. |
| U6 | A | W45, N6 and strict time check selected prepared bytes. |
| U7 | A | P1n gates picture and both audio dispatchers before skip/default: plugins-filmcraft/crates/render/src/effects.rs:508, plugins-filmcraft/crates/render/src/audio_fx.rs:307, plugins-filmcraft/crates/render/src/mixer.rs:569. |
| §5a speed/reverse | A | Native intrinsic speed stays dormant; reverse fixture centre also changes. |
| §5b decoded identity | A | Before/actual mismatch rejects even after normal flush. |
| §5c command gate | A | N1 and FC-P0 gate caller and exact offer; native eligibility alone is insufficient. |
| §6 P0 discovery | A | Typed registry and same-ID/CLI/MCP refusal fixture. |
| §6 P1 raster | A | Dry guard and sink tickets first; GPU sentinel catches trivial CPU fallback parity. |
| §6 P2 sinks | A | All named omissions and warm/AAF revoke included before allowing any affected route. |
| §6 P3 transition | A | GPU and audio branches, asymmetric alpha fixture and one reverse owner. |
| §6 P4 temporal | A | Add omitted trim/tile/stretch/manager and encoder owners; include native decoder matrix and web retry. |
| §6 P5 titles/generator | A | Source constructor, proxy refusal and warm raster cache with grant sentinel. |
| §6 P6 audio | A | State key and upgrade/preroll test include digest, AAF and Normalize Mix. |
| §6 P7 persistence | A | Archive, subset, Paste Attributes, Make Subsequence and consolidate byte comparison. |
| §6 P8 export | A | Job-local offer test confirms proxy/render preview still use native encoder. |
| §7.1 export registry | A | Native factory is only a predecessor to a new job-local seat. |
| §7.2 titles | A | Content result only; native typography gives zero guest credit (count). |
| §7.3 stabilizer | A | Native precedent only; optional analysis serialization is lossy under old writers. |
| §7.4 Apply Match | A | Consuming analysis, no plugin capability at pin. |
| §7.5 ramp | A | Native prerequisite only; activation and profile proof required. |
| §8.1 entry | A | Resolver, gates and unloaded-placement negative. |
| §8.2 consumers | A | W03/P0 census forbids unlabelled revision lag on affected output. |
| §8.3 transitions | A | Retain chronology; revise timing parity and evidence. |
| §8.4 temporal | A | Time chapter uses integral, reverse centre and full dependency map. |
| §8.5 identity | A | Test decoded substitute and prepared-plane poison independently. |
| §8.6 audio | A | Same-ID chain reset and no silent filter before dispatch. |
| §8.7 F-01/F-42 | A | Processed AAF and Project Manager explicitly in delivery and persistence. |
| §8.8 persistence | A | Copy fresh IDs plus exact payload/closure. |
| §8.9 patches | A | Gate before guest; require real terminal cases and observe named GPU dispatch. |
| §8.10 withheld | A | No installed guest qualification; all missing writer paths remain required. |
| §8 pin note | C | Old writer files were already test-only; keep environment-specific missing object per I8. |

Old-to-new name-status check gives 387 paths, split 361 modified, 24 added and 2 deleted (counts).
R07's 175 cited locations resolved, with 10 mismatches (counts); this revision repairs those mismatches
and replaces the earlier implied change of shared interchange wiring. The current offline full content
comparison could not read one referenced old object (count). That limitation does not affect current
source citations or the name-status inventory.

## D38 simplification trials

D38-simple-base.md §1–3, §5 and §9 are design trials. These changes are conditional and carry no runtime credit.

| Removal or simplification | Effect on FilmCraft |
|---|---|
| Entry trait, duplicated kernel names/registration, author-facing kind tags and builder | Simpler. Typed function inputs, host slot rule and second explicit registration for a genuinely different contract. Shared wipe across slots must prove output, clock and single reverse; one inferred signature cannot erase slot semantics. |
| Saved binding grammar/lane links and duplicate data channels | Simpler if native lanes retain exact typed author data and the stub keeps slot-rule revision, package pin, unknown bytes and dependency closure across W63–W67. Otherwise saved values become unrecoverable. |
| Reduce selectors and move stage/edge to port | Simpler by D13a. Removing Local or any stage/edge distinction breaks reversed trail, before/after mask and end samples. |
| Inline static plan, remove general probe rounds | Simpler for static current inputs. Keep bounded dynamic frame selection and declared stats with reservation. Data-dependent unknown support stays refused pending proof. |
| Three handoff steps and one sink tag | Simpler API. Must preserve effective eligibility at warm hits, lender and submit; tag must bind actual index, immutable backing and converted plane across prepare and W57. Remove early gates or key inputs and stale pixels can escape. |
| Remove runtime picture hash on trusted lease | Simpler if decoder ordinal/token, actual rendition and verified immutable backing prove identity. Persistent/untrusted bytes still need integrity. Substituted-frame negative decides. |
| Remove shared member/drain/set ceremony | Native queue can own it. Breaks sidecar, AAF, numbered and multi-file guarantees if no atomic commit or qualifying journal survives. Keep affected routes held. |
| Remove durable LastIssue, trim graph-private metadata | Simpler. Live status remains consumer-specific, and stale analysis, opaque state and freeze provenance remain versioned with content. |
| Remove helper tier and reserve generic Hook/Element | Simpler. Keep per-job bounded export seat as later work and local shared runtime. Native registrations earn no credit. |
| Merge audio API into opt-in carried state; defer tail protocol | Simpler surface. Clip-tail fixture, sample timing, bounded preroll, fixed latency and implementation reset still required for S/H. No live promise for unbounded tail. |
| Derive small permission set from typed capability | Simpler if explicit enable/consent at N1/FC-P0 persists. No implicit permission from named target, replay, paste or web dispatch. |
| Defer separate runner, unsigned local package workflow | Simpler early proof. No signed Mac performance claim, and retained exact digest/enablement remains mandatory. |
| Shrink tap/quota surface | Author diagnostics can be simpler. Host must keep admission bounds, actual cumulative work and deadline; D13f/device.texels evidence remains open. |

## Impact and remaining decisions

Revision 1's current-input promise becomes route-qualified. A warm display, fallback decode, prepared plane
or copied preview can no longer count as fresh by shape, timestamp, frame index or revision lag. Program
provenance travels through the real writer. The second writer, Project Manager, capture, processed analysis,
folder and both recovery writers are named alongside ordinary export. Time changes are explicit activation
behind the carrier; source and off-time reads cannot switch clock/profile silently. Sound/cache and caption
reprojection get independent scopes. Cross-editor composite admission starts with the producer's export
eligibility and extends to derived FilmCraft consumers.

| Chapter or register | Stale conclusion or required reconciliation |
|---|---|
| D01-source-map.md §FilmCraft / D04-contract.md §Consumer table | D01's blanket item-source rule is stale; D04 already corrects nested items. Extend D04 to prepared planes, AAF audio/mixdown, template/automation capture, Project Manager and sibling-derived proxy reuse. |
| D24-time-map.md §2–3 / R24-time-map-review.md §Composition, inverse and rounding | Amend flat composition, side/membership rules, unspecified extensions and trim/split before activation, following D13a revision 2; retain R24 as evidence. |
| D03/D09/D28 selector examples and D25 V7 | Replace mutable policies and old selectors per D13a §Change order. Demand-matched Local zero has no silent centre change; Anchor is reach only. |
| D13e identity, D20 reuse, D21 settlement and D22 records | Distinguish decoded output from requested time/ordinal, guard actual prepared planes and AAF essence, show closure and exact support for retained records. Desktop pending is not publishable retry. |
| D19 persistence and D08 revision 2 with D34 §6 | Reconcile producer floor and old-resave refusal; add FilmCraft flat/folder/copy/recovery and activation matrix before freeze. |
| D11 §P0–P7, D17 and limits register | Replace single-sentinel claim with branch outcomes, split evidence from execution/qualification phases and add backend-specific refusal evidence where relevant. Leave L-005/L-006 and L-008/L-009 open. |
| D32 §2–6 and D38 §9 | A host-kernel plan remains an offer proposal. Resolve sample-clock activation, S worker budget, finite tails, timed-text carrier and the safety of a reduced handoff tag before wider credit. |

The signed Mac branch is still an experiment. The app's entitlement file permits audio input and has no
code-generation exception at plugins-filmcraft/packaging/macos/entitlements.plist:3. D04-contract.md §4 and
R11-release-review.md §Rollback and phase verdicts require signed interpreter/runner evidence for the profile
advertised. Full-resolution temporal and motion-dependent GPU use also needs D13a-temporal-r2.md §Admission
and UHD accounting by actual byte residency, visits, planes and fences. Compare native and custom paths at
matched quality and verify the actual final writer. Hidden downscaling or quota resets cannot qualify parity.

Owners and deciding tests still due are render/automation for GPU float, web Pending and delegated command
coverage; codecs and export for decoder-backed receipts and real-plane custody per backend; edit/format for
exact activation and old-reader fencing; PC/craft-doc and FC media for F3 and re-pin; audio/captions for signed
worker parity and neutral cue fidelity; delivery owner for actual set commit/rollback and codec licensing;
and runtime owner for signed Mac budgets and counted UHD read costs. No arbitrary native ABI, device access,
remote service or guest network is offered. P0 native probes, installed packages, real sink faults and signed
qualification remain unrun.
