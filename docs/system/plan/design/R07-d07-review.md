# R07 · Independent second-writer trace of D07

> **Integrator note (Fable, 15 December 2026).** Task RH2 (Opus 5.5 High, Archbox), written 07:21 UTC. Independent
> review of [D07](D07-filmcraft.md): 10 citation mismatches of 175, seven unlisted paths (U1 to U7), all three
> verdicts confirmed. Checked on receipt: no private paths, line lengths, links. Spot check by Fable: a pending frame
> ends a desktop export with an error (`plugins-filmcraft/crates/export/src/run.rs:139`). D07 revision 2 is queued.
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task RH2 · FilmCraft pin `9a5b06ca4b9f` (old pin `05825bc05f5a`), chapter D07 read from
plugins-home `946c1c9` (sha256 `7f79131c4804389e…`, 604 lines), with D04 r2, D13a, D21 and QUALITY at the same
commit. Independent review, not a lead position; source reading only. No build, guest, GUI or cargo ran. Every
object lookup used `git --no-lazy-fetch`. All inputs matched the brief at entry.

**Summary.** D07's citations are accurate: 175 of 175 resolve, with 9 location or attribution slips and one wrong
inference at a correct line. Its inventory claims hold, but the "missing object" no longer reproduces and one
inference is overstated. All three named verdicts hold on source, with one correction: keyed *and* constant
`time_remap` speed are dormant, and no path honours either. The main gaps are seven paths that D07's §2 rows and
§9 module lists do not name. They include a playback revision-lag cache that shows frames up to 64 revisions old,
the H.264 prepare-ahead map module, AAF/OMF processed renders, Normalize Mix, the Project Manager, the automation
`render_frame` path, and the silent pass-through arms for unknown effects.

## 1 · Citation check (task 1)

Method: all 175 unique repository citations (190 occurrences) were extracted from D07 and printed with two lines
before and six after, from `git show 9a5b06ca4b9f:<path>`. Every line was read against D07's sentence. All 175
exist; none is "not found".

### 1.1 Mismatches (9 location/attribution, 1 content)

- **C1** `plugins-filmcraft/crates/render/src/lib.rs:648` · claim: CPU evaluates the ordered stack + masks before Motion
  · finding: Line 648 is the base-layer fetch; stack evaluation starts at
  `plugins-filmcraft/crates/render/src/lib.rs:659`
- **C2** `plugins-filmcraft/crates/format/src/lib.rs:676` · claim: future-schema rejection has a source test · finding:
  Test `refuses_newer` is at `plugins-filmcraft/crates/format/src/lib.rs:679`
- **C3** `plugins-filmcraft/crates/project/src/effect.rs:129` · claim: stabilizer analysis dropped by older builds on
  resave · finding: Text is at `plugins-filmcraft/crates/project/src/effect.rs:146`–151; 129 is `EffectInstance`
- **C4** `plugins-filmcraft/crates/frame/src/lib.rs:128` · claim: `VideoFrame.pts` is informational · finding: Field and
  doc are at `plugins-filmcraft/crates/frame/src/lib.rs:135`–136 (struct head at 128)
- **C5** `plugins-filmcraft/crates/engine/src/settings/prefs.rs:191` · claim: default 512 samples · finding: Field doc
  at 191; default value at `plugins-filmcraft/crates/engine/src/settings/prefs.rs:208`
- **C6** `plugins-filmcraft/crates/engine/src/commands.rs:5599` · claim: finds track, cut, endpoints; clamps, aligns,
  snaps · finding: 5599 is only the default duration; `apply_transition` starts at
  `plugins-filmcraft/crates/engine/src/commands.rs:5571`
- **C7** `plugins-filmcraft/Cargo.toml:21` · claim: dependency inventory has no guest runtime · finding: Line 21 is the
  first internal path dep. Absence holds (no wasm runtime in any manifest), but a dynamic loader exists:
  `plugins-filmcraft/crates/platform/Cargo.toml:67` (`libloading`, VA-API)
- **C8** §3 "Clip playback reverse is a separate map. See `render/src/lib.rs:268` …" (9 cites) · claim: reverse map ·
  finding: The nine lines support the preceding sentences (adjustment endpoint, Flicker, GPU swap, dissolve, multicam
  fade, gains, handles), not clip reverse; the reverse map is `plugins-filmcraft/crates/project/src/track.rs:213`
- **C9** `plugins-filmcraft/crates/interchange/src/lib.rs:606` · claim: EDL import resolves unknown names · finding: 606
  is per-track EDL *export*; the import fallback is `plugins-filmcraft/crates/interchange/src/common.rs:699` (also
  cited)
- **C10** §4 at `plugins-filmcraft/crates/project/src/track.rs:193` · claim: "Animated speed acts as the constant speed"
  · finding: **Content error.** The `time_remap` speed parameter is never read for mapping, whether keyed or constant.
  `TrackItem.speed` drives `plugins-filmcraft/crates/project/src/track.rs:212` and :221. See §5a

### 1.2 Confirmed sample (each line says what D07 says)

All other 165 citations were confirmed. A representative 60, grouped by file (path prefix `plugins-filmcraft/`):

- `crates/codecs/src/gop.rs` 182 (decode start before leading pictures), 781 (CPU recover), 894 (store nearest
  at/before), 970, 1092, 1097 (nearest at/before fallback), 1147 (decode loop).
- `crates/codecs/src/mp4.rs` 486 (`video_at`), 548 (`VideoSamples`), 559 (last at/before else first), 915 (grid
  snap).
- `crates/platform/src/videotoolbox.rs` 121 (callback `_pts` ignored), 316 (refcon carries pts);
  `crates/platform/src/lib.rs:90` (NVENC registration).
- `crates/project/src/track.rs` 193, 219, 267, 359, 400; `crates/project/src/effect.rs:409` (intrinsic
  `time_remap`); `crates/project/src/vtransition.rs:465`.
- `crates/render/src/lib.rs` 263, 268, 354, 619, 726 (reverse nominal floor), 744, 771, 830, 878;
  `crates/render/src/plan.rs` 261, 420, 451 (GPU swap + `1-p`), 468, 532, 587, 604, 683;
  `crates/render/src/vfx.rs:122`; `crates/render/src/mask.rs:189`; `crates/render/src/transitions.rs:44`.
- `crates/render/src/audio.rs` 114, 124, 160, 176, 252, 407; `crates/render/src/audio_fx.rs` 357, 399, 404;
  `crates/render/src/mixer.rs` 62, 334, 567, 623, 928.
- `crates/edit/src/lib.rs` 194, 215, 740, 773, 801, 1387 (retain drops overlapping + same `from` or `to`, :1394);
  `crates/edit/src/transitions.rs` 11, 120, 167.
- `crates/export/src/pipeline.rs:288`, `crates/export/src/job.rs` 125, 796; `crates/export/src/run.rs` 168, 241;
  `crates/export/src/registry.rs` 109, 174; `crates/export/src/format.rs:597`; `crates/export/src/audio_out.rs:219`.
- `crates/engine/src/export_tools.rs` 565, 568; `crates/engine/src/media_pool.rs` 885, 1190, 1373, 1491;
  `crates/engine/src/previews.rs` 418, 529, 704, 751; `crates/engine/src/proxies.rs:141`.
- `crates/ui-egui/src/frames.rs` 1525, 1620, 1688; `crates/ui-egui/src/panels/scopes.rs:82`;
  `crates/ui-egui/src/panels/multicam.rs:317`; `crates/ui-egui/src/play_ahead.rs` 18, 126;
  `crates/ui-egui/src/shuttle.rs:59`.
- `crates/interchange/src/edl.rs` 585, 867 (fallthrough to dissolve at :881); `crates/engine/src/aaf_omf.rs` 411, 444.

## 2 · Inventory check (task 2)

**Reproduced.** Both commits are present. `git --no-lazy-fetch -C plugins-filmcraft diff --no-renames --name-only
05825bc05f5a 9a5b06ca4b9f` gives **387** paths. `--name-status` splits them 361 M, 24 A and 2 D. A full content
diff (`--stat`, which reads every blob) also completed with no missing object: 27,737 insertions and 5,663
deletions.

**Cross-check.** D07 cites 78 distinct files. Of these, 56 have different blobs and all 56 are in the inventory.
The other 22 have identical blobs and none is in the inventory. The inventory is therefore consistent with blob
identity for every cited file.

- **I1** old pin carries the same `track.rs` · check: `crates/project/src/track.rs` blob `ac4f6d457ad3` on both sides ·
  class: confirmed
- **I2** same direct-branch entry line · check: `if self.rgba8_direct` at
  `plugins-filmcraft/crates/export/src/pipeline.rs:297` on both pins; file blob differs (`60f5f649`→`b88a9d6c`) only in
  `DeviceCaps` init near :84 · class: confirmed
- **I3** settings schema has a different blob · check: `98834fc5`→`76942859` (+/−13 lines) · class: confirmed
- **I4** shared timeline adapter differs · check: `timeline_model.rs` `d9d5739a`→`aa568b78` (75 lines) · class:
  confirmed
- **I5** transition dispatcher differs · check: `crates/render/src/transitions.rs` `43ee4e3d`→`c89a2793` (279 lines).
  `edit/src/transitions.rs` and `gpu/src/transition.rs` are **unchanged** · class: confirmed (render only)
- **I6** local FCP7 and OTIO files disappear · check: both `D`; `crates/interchange/src/fcpxml.rs` survives with an
  identical blob `8d436650` · class: confirmed
- **I7** current entry points go through the shared adapter · check: true at the new pin,
  `plugins-filmcraft/crates/interchange/src/lib.rs:595`–597, and **already true at the old pin** (:601–603). At the old
  pin the three local modules were `#[cfg(test)]` legacy fixtures (old lib.rs:32–41), so the deletion changed no writer
  · class: wrong as an implied change (no behavioural delta)
- **I8** broad comparison hit one missing old blob · check: full content diff ran clean today · class: not reproducible
  (historical; object now present)
- **I9** "FilmCraft citations use the unchanged app pin" · check: HEAD `9a5b06ca4b9f` matches · class: confirmed
- **I10** §7 "do not infer semantics from older local writer files" · check: the old files were test-only at the old pin
  · class: confirmed, weaker than stated

## 3 · Two writers traced end to end (task 3)

Fixture for both traces: one media clip, H.264 source, on V1 of sequence S, with one effect E in its stack.

### 3a · H.264 movie export (desktop), including direct, prepare-ahead, two-pass and pending

- **1** Export command, `plugins-filmcraft/crates/engine/src/export_tools.rs:565`–596 · holds: **Sidecar written first**
  (:565). `Arc<Project>` snapshot captured at enqueue · key: none (frozen Arc)
- **2** Provider, `export_tools.rs:570` · holds: `full_res_provider(..).own_sources().recording()`: private source
  copies · key: `ItemId` → `SharedSource`
- **3** Job thread, `export_tools.rs:582`; `plugins-filmcraft/crates/export/src/run.rs:122`–141 · holds: blocking
  `export()` → `Exporter` loop. **`Step::Pending` becomes a hard error on desktop** (run.rs:139) · key: —
- **4** Renderer pool, `plugins-filmcraft/crates/export/src/registry.rs:174`–179 · holds: pooled `FrameRenderer`s reused
  across exports; flushed only when a factory registers · key: factory fn address
- **5** Decode, `plugins-filmcraft/crates/codecs/src/gop.rs:261`–272, 1026–1104 · holds: **GopCache** `frames:
  BTreeMap<pts, Arc<VideoFrame>>`, `drafts`, `raw`; budget 384 MiB (gop.rs:343); nearest-at/before fallback · key:
  sample PTS (track units)
- **6** Colour and LUT, `plugins-filmcraft/crates/render/src/colorman.rs:46`,
  `plugins-filmcraft/crates/render/src/luts.rs:110` · holds: input-transform and LUT memos · key: colour key / LUT key
- **7** CPU stack, `plugins-filmcraft/crates/render/src/effects.rs:118`–510 · holds: E dispatched by id string. Unknown
  id → `_ => {}` **pass-through** (:508) · key: effect id string
- **8** Temporal memo (native, e.g. Warp Stabilizer), `plugins-filmcraft/crates/render/src/vfx/temporal.rs:454`, :677 ·
  holds: `StoredCache`, `CorrectedCache` · key: clip key + steps identity; Arc ptr + settings
- **9** Graphic raster (titles), `plugins-filmcraft/crates/render/src/graphic_clip.rs:555`–575 · holds: global raster
  cache · key: hash(font gen, `{spec:?}`, xform, canvas)
- **10** GPU, `plugins-filmcraft/crates/gpu/src/export_renderer.rs:155`–207 · holds: plan → prepared uploads; NV12
  `recoverable` re-decode (`plugins-filmcraft/crates/render/src/plan.rs:683`) · key: —
- **11** Direct branch, `plugins-filmcraft/crates/export/src/pipeline.rs:297`–316 · holds: GPU RGBA8 accepted on **shape
  + byte length only** (:310); limiter applied; `finish` (placement, overlays) skipped · key: —
- **12** Batch render, `plugins-filmcraft/crates/export/src/job.rs:125`–142 · holds: rayon batch. `prepare` runs for
  every frame **even when the batch is pending** (:131–137) · key: `index = fi − f0`
- **13** Prepare-ahead, `plugins-filmcraft/crates/export/src/encoders.rs:375`, :482–486 · holds: **`ready: HashMap<u64,
  Yuv420>`** (insert replaces) · key: frame index only
- **14** Overlap, `job.rs:114`–118, 686–747 · holds: `Ahead { first, frames }`; next batch rendered while this one
  encodes · key: first frame index
- **15** Encode, `encoders.rs:438`–463 · holds: `ready.remove(index)`, `retain(i > index)`; accepted if `y,u,v` lengths
  match (:452), else reconverted from `EncoderFrame.rgba` · key: index + lengths
- **16** Two-pass, `job.rs:607`–617 · holds: first pass encodes everything with encoder 1; a new encoder (fresh `ready`)
  re-renders from `f0`; `ahead` cleared (:606) · key: —
- **17** Mux, `job.rs:762`–791 and 624–658 · holds: `queued` packets per INTERLEAVE group; audio pulled per group (mix
  store reuse, `plugins-filmcraft/crates/export/src/audio_out.rs:219`) · key: group boundary
- **18** Output, `plugins-filmcraft/crates/export/src/output.rs:46`–66 · holds: **`Out::File` opened truncate at the
  final path**; no temporary name or rename · key: path

HEVC goes through platform factories (`plugins-filmcraft/crates/platform/src/amf/export.rs:16`, NVENC, VideoToolbox).
These have no `prepare_ahead` (default `None`, `plugins-filmcraft/crates/export/src/registry.rs:53`), so steps
13–15 apply to software H.264 8-bit only. High 10 returns `None` (`encoders.rs:478`).

**Pending retry is web-only.** Production calls to `pending::mark()` are in
`plugins-filmcraft/apps/filmcraft-web/src/webcodecs.rs:660`, `plugins-filmcraft/crates/engine/src/media_browser.rs:860`
and `plugins-filmcraft/crates/engine/src/transcript.rs:335`. Stepped jobs exist only on wasm32
(`export_tools.rs:573`). On desktop a pending render ends the export with an error (step 3). D21's pending-retry
substitution, and D07's "pending" fixtures, therefore need a wasm32 run.

**What can serve a result computed before E changed?**

- **disabled in timeline after enqueue** · yes, by design: the frozen snapshot (step 1) renders E · D07 A3 permits
  this if grants stay eligible
- **revoked mid-job** · yes today: nothing rechecks. Under D07, an encode-time check on `EncoderFrame.rgba` is **not**
  where the bytes come from; step 13 supplies the YUV · at `encoders.rs:443`–453
- **replaced by same-id build** · yes: every key above is an effect id or index; none carries a digest · at steps 7–9,
  13
- **failed / refused** · today: unknown id passes through (step 7). Under a cheap patch that skips `prepare` for refused
  frames, an older same-index YUV with matching lengths is encoded · at `encoders.rs:452`
- **GPU device error** · pixels dropped and CPU re-render (`device_failed`, `export_renderer.rs:167`); safe
- **partial output** · file exists at final path during and after failure (step 18); sidecar exists before any frame
  (step 1) · D07 Movie row covers

### 3b · DNxHR export via the AAF video mixdown (with the AAF clip-audio render)

This writer is not in D07's §2 or §9. `plugins-filmcraft/crates/engine/src/aaf_omf.rs:411` `export_aaf` →
`plan_from` → `mixdown` (:365–393): `ExportSettings { format: DnxHr or OP-Atom, dnx_profile: "hq",
part_of_batch }`. It uses the **live** `s.project.clone()` (:389) and a `full_res_provider` **without**
`own_sources` (:390), so it shares the monitors' decoders and GopCaches. It runs a blocking `filmcraft_export::export`
(:391). The DNx encoder has no prepare-ahead. Steps 2–12 and 14–18 above apply unchanged. Output goes to
`<stem> Video Mixdown.mxf|mov` in the media folder, then the AAF is written to reference it.

Audio for the same AAF: `render_clip` (`aaf_omf.rs:176`–222) clones the project, builds a one-clip sequence, and
re-times the clip (`source_in = need.start`, `speed = 1`, `reverse = false`, :188–191). It exports WAV through
an in-memory `OutputSink` "with its effects, gain and volume" (:176). Caches on this path: the audio_fx chain cache
(`plugins-filmcraft/crates/render/src/audio_fx.rs:397`), keyed `(item.id, structure_hash, sr, width, source identity)` +
`next_out`; `structure_hash` hashes only effect id + dsp (:347–355). Also the mixer graph cache
(`plugins-filmcraft/crates/render/src/mixer.rs:929`), keyed `plan.structure_hash(sr)`.

Stale or bypass: (1) a same-id rebuild of an audio effect reuses the old chain state (key unchanged). (2) An
unknown audio effect is dropped silently (`audio_fx.rs:307` `filter_map`; `mixer.rs:569` `filter_map`). (3) The
re-timing changes E's parameter clock relative to the timeline clip, so a temporal plugin sees different time
than in Program. (4) Mixdown frames revoked mid-run follow 3a.

D07 §7 says "AAF/OMF cannot claim processed audio". The native exporter already embeds processed clip audio. The
proposal is right, but the observation misses where the bytes are produced.

## 4 · Stale-result injection per boundary (task 4)

Notation: **today** = with current native effects or an unknown id. **D07** = under its design. **Stops** = the D07
patch that blocks it.

1. **Viewer texture reuse.** `plugins-filmcraft/crates/ui-egui/src/app/textures.rs:20`–33 re-uploads only when
   `FrameKey`
   (target, frame, size, revision, draft) changes. Sequence: pause on frame 100 with E; revoke E in settings (no
   project edit, so `render_revision` is unchanged); the Cache hit and the texture key are equal, and E's output
   stays as current. Second sequence (today): play at 25 fps, disable E at frame 100. `monitor.rs:804` calls
   `recent()` (`plugins-filmcraft/crates/ui-egui/src/frames.rs:947`), which accepts frames up to **64 revisions older**
   (`PLAYING_REVISION_LAG`, :682) and up to **6 frames behind** (:685). Frames 100–106 rendered *with* E can paint
   after the disable commits. Stops: P2 tickets stop revoke-without-edit. The revision-lag path is **not named**;
   a check at `Cache::get` alone misses `recent()`, `nearest()` (:1289) and `nearest_plan()` (:935).
2. **Frame cache on disk (render previews).** `plugins-filmcraft/crates/engine/src/previews.rs:529` finds a segment by
   content hash (`plugins-filmcraft/crates/render/src/preview.rs:307`, clip clone incl. params). Sequence: Render In to
   Out with E; revoke E, or install a same-id rebuild; Program hits the file at `frames.rs:1620` before planning.
   Stops: D07 §2 "Rendered preview" row + P2, if the hash gains a digest and the hit checks a ticket. Covered.
3. **Thumbnails and filmstrips.** Bin icon: `plugins-filmcraft/crates/ui-egui/src/panels/project_views.rs:381`; a
   nested sequence's `item_revision` is `render_revision` (`textures.rs:78`–79). Sequence: nest S with inner E,
   warm its icon, revoke E, reopen the bin: the old icon shows. Timeline filmstrips (`clips.rs:245`) show raw source
   by design, so E is always bypassed there. Stops: D07 Bin and Tiles rows + P2. Covered.
4. **Scopes.** Key `hash(seq, frame, render_revision, pq)` (`plugins-filmcraft/crates/ui-egui/src/panels/scopes.rs:92`).
   :129 returns the *previous* signal while a new one computes. Sequence A: revoke E, the key is equal, and the
   cached signal is served (:102–105). Sequence B: disable E, and the old-key signal shows until the worker
   finishes. Stops: D07 Scopes row ("suppress stale signal"). Covered.
5. **Multicam angle view.** `grid_revision` hashes the serialized source sequence + `item_revision` per clip
   (`plugins-filmcraft/crates/ui-egui/src/panels/multicam.rs:340`–351). Sequence: E on angle 2; revoke; the JSON and
   media keys are unchanged, and the warm grid and Edit Cameras thumbnail keep E. Stops: D07 Multicam row + P2.
   Covered.
6. **Nested sequence.** Source monitor `Target::Item(nest)` (`monitor.rs:613`) → `render_item` → `render_seq`; the
   GPU plan cache (`frames.rs:401`) is keyed the same way. Sequence: open nest N with inner E in Source, revoke E:
   same revision, same texture. Stops: D07 Source-monitor row. Covered.
7. **Proxy.** Creation is source scope (`plugins-filmcraft/crates/engine/src/proxies.rs:180`–247, synthetic project,
   `detach_proxy`). `MediaRef::Generator` is refused (:430). `media.attachProxies` accepts any file (:912–940).
   Sequence: export a movie with E, attach it as a proxy, revoke E, turn proxies on: Program draft shows baked E.
   Stops: only labelling (D07 Proxy row); no technical check is possible. A P5 procedural variant must be refused at
   :429–430; the match is exhaustive, so a new variant forces a decision unless someone adds `_ =>`.
8. **Render queue item from a frozen snapshot.** `export_tools.rs:565`–596 (step 1). Sequence: queue export with E;
   revoke E; the job keeps rendering E from its snapshot; the sidecar is already on disk. Stops: D07 A3 recheck at
   submission + Movie row + P2/P8. Covered on paper. The fixture must revoke *after* the sidecar write.
9. **Encoder hand-off.** Steps 11–15 of §3a. Sequence under D07: ahead batch k..k+n rendered and prepared with E;
   revoke; a patched path re-renders and **refuses** frame k without calling `prepare`. The old YUV for index k
   passes the length filter (`encoders.rs:452`) and is encoded. Stops: **none named**. `encoders.rs` is in no D07
   patch list (P2, P4 and P8 name `export/src/{pipeline,job,run,output,registry,format}` only).
10. **Audio mix and waveform cache.** Chain cache (`audio_fx.rs:397`) and graph cache (`mixer.rs:929`) key on effect
    id and structure, not build. The ring holds 0.2 s (`play_ahead.rs:20`; 9,600 frames at 48 kHz). Sequence: play
    with E v1, install same-id v2: the old chain state continues. Revoke: up to 0.2 s of queued PCM plays. D07 §6
    tags ring blocks with a generation (covers the ring), but its chain key ("occurrence, consumer, grant, graph
    structure, next sample") **omits the implementation digest** that D04's ticket carries. Waveforms
    (`plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:230`) bind to source identity: raw by design.

### 4.1 Paths D07's inventory does not list (uncovered)

- **U1** Playback revision lag `plugins-filmcraft/crates/ui-egui/src/frames.rs:682`, :947;
  `plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:804` · shows frames up to 64 revisions old as current while
  playing · goes to §2 Program row; P2
- **U2** AAF/OMF processed audio + DNxHR mixdown `plugins-filmcraft/crates/engine/src/aaf_omf.rs:176`, :365 · two
  writers through `export()`; mixdown shares monitor decoders · goes to §2 Movie row; P2, P8
- **U3** Normalize Mix Track `plugins-filmcraft/crates/engine/src/sequence_extras.rs:222`–237 · moves the Mix fader from
  the processed mix: a derived edit · goes to §2 Analysis row; P6
- **U4** Project Manager `plugins-filmcraft/crates/engine/src/project_manager.rs:28`, :62–63, :199–200 · writes a
  project copy, can copy previews, trims media by constant-speed `source_time_at` + handles · goes to §7, §4 ramp map;
  P4, P7
- **U5** Automation `plugins-filmcraft/crates/automation/src/server.rs:456`–490, :278 · App-mode `render_frame`
  screenshots the displayed Program texture as "rendered frame"; `command_run` reaches `Session::execute` · goes to §2;
  P0, P2
- **U6** Prepare-ahead map `plugins-filmcraft/crates/export/src/encoders.rs:375`, :443–453, :482–486 · bytes encoded are
  not the `EncoderFrame` bytes · goes to P2, P4
- **U7** Pass-through arms `plugins-filmcraft/crates/render/src/effects.rs:508`,
  `plugins-filmcraft/crates/render/src/audio_fx.rs:307`, `plugins-filmcraft/crates/render/src/mixer.rs:569` · an unknown
  or unloaded effect is silently skipped by every writer today · goes to P0/P1

Checked and found covered: render previews, bin icons, scopes, multicam grid, Source nest, still/CLI, proxy
creation, sidecar, GIF/numbered frames, audio playback/scrub, mask tracking, Essential Sound loudness.

## 5 · Three verdicts, independently (task 5)

### 5a · Speed ramps: picture mapper ignores keyed speed. **Confirmed; second half corrected.**

`source_time_at` → `moving_source_time_at` uses only `TrackItem.speed`
(`plugins-filmcraft/crates/project/src/track.rs:193`–218). The only production readers of `time_remap` are paste
attributes (`plugins-filmcraft/crates/engine/src/clip_ops/edit_menu.rs:208`), preset import
(`plugins-filmcraft/crates/engine/src/prfpset.rs:565`) and duplicate-frame detection
(`plugins-filmcraft/crates/engine/src/sequence_tools.rs:534`). The last one only *detects* animation and opts out. No
`.speed =` write syncs the parameter to `TrackItem.speed` (writers: `edit/src/lib.rs:1294`, :1338,
`edit/src/through.rs:251`, `engine/src/trim.rs:551`).

So no path honours keyed speed. The gap is uniform across Program, audio, trim, Project Manager and export: no
preview/export divergence today. The parameter is dormant data, even when constant.

Worked example. Clip start 0, `source_in` 0, duration 400 ms, `TrackItem.speed` 1.0, 25 fps, `time_remap.speed`
keyed linearly from 100 % to 300 % over 0–400 ms. At t = 200 ms:

- FilmCraft reads `0 + round(200 × 1.0)` = **200 ms**.
- The integral ∫₀²⁰⁰ (1 + u/200) du = 200 + 100 = **300 ms**.
- Instantaneous speed × t = 2.0 × 200 = **400 ms**. D07's three numbers are correct.
- `source_out` (:221) = 400 ms; the ramp consumes 400 + 400 = 800 ms.
- Constant `time_remap.speed` = 200 % (not keyed) still reads 200 ms at t = 200, not 400. This is why C10 is
  wrong.

Reverse fixture check (D13a, reverse 2×, 240 ms, labels `[0,30,75,100,155,205,255,315,355,425,475]`). Exact
`ft = 480 − 2t − ε` at t = 120 + 40k gives `[355,315,205,155,75]` ✓. With today's nominal 25 fps floor
(`plugins-filmcraft/crates/render/src/lib.rs:726`–731), `ft` floors to 360, 280, 200, 120, 40. That reads
**`[355,255,155,100,30]`**: 4 of 5 differ, *including the centre* (155, not 205). D07 cites only k = −1
(255 vs 315). The centre mismatch is the stronger deciding observation.

### 5b · Decoded identity: nearest picture at or before, identity not carried. **Confirmed.**

Labels 100, 155, 205 ms; request 160. `sample_at(160)` picks 155 (`plugins-filmcraft/crates/codecs/src/mp4.rs:559`–565),
so `want_pts = 155` (`gop.rs:973`). If the decoder never emits 155 (damaged slice, lost reorder on flush), :1092–1096
flushes and :1099 calls `at_or_before(155)`. That takes `frames.range(..=155).rev()` (:269) and returns
**`Taken { pts: 100 }`**. `finished()` returns only `Arc<VideoFrame>` (:781–803). `VideoFrame.pts` is
"informational" (`plugins-filmcraft/crates/frame/src/lib.rs:135`).

No consumer compares it. The only production read of a frame's pts in render, export, gpu or media_pool is a copy
(`plugins-filmcraft/crates/engine/src/media_pool.rs:1510`). The 100 ms picture flows to `EncoderFrame { index: k }`,
which has no source identity field (`plugins-filmcraft/crates/export/src/registry.rs:23`–29). A 155 ms proxy frame at
the
same request (`media_pool.rs:1496`) is equally indistinguishable.

### 5c · Gate: `Session::execute` runs commands without a permission gate. **Confirmed.**

`plugins-filmcraft/crates/engine/src/lib.rs:1098`–1195: `find(id)`, housekeeping polls, `enabled_for` (:1133,
:1218–1239),
then `(spec.run)(self, &params)` under `catch_unwind` (:1156). `enabled_for` only evaluates `spec.enabled` against
the selection or named targets. `CommandSpec` has nine fields (`plugins-filmcraft/crates/engine/src/commands.rs:25`–44):
id, label, menu, shortcut, params, enabled, run, journal, named. None is a caller identity or permission. The engine
has 235 `cmd!` registrations plus `spec(..)` tables.

Callers reach it directly: CLI `plugins-filmcraft/apps/filmcraft-cli/src/main.rs:225`, MCP `command_run`
`plugins-filmcraft/crates/automation/src/server.rs:278`, and web API
`plugins-filmcraft/apps/filmcraft-web/src/api.rs:9`.

Worked example: with one sequence open, `execute("effects.apply", {"clips":[7],"effect":"<id>"})` passes `has_seq`
(`commands.rs:137`–139). It then reaches `resolve_effect_name` (:3857), the merge point D07 P0 proposes. Once
P0 merges offers there, any automation caller can place a guest offer with no consent check unless the resolver
checks enablement.

D07 does not mention this route. The gate belongs in the resolver (P0) and is cheap to test.

## 6 · Patch sequence check (task 6)

All 79 distinct module paths named in P0–P8 exist at the pin. For each patch: module gaps, ordering, the cheapest wrong
implementation its check passes, and a tighter check.

- **P0 · discovery/status.**
  - Modules: missing `crates/project/src/effect.rs:224` and :999–1009. `def()`, `effect_defs()` and
    `find_effect()` return `&'static EffectDef`, so runtime offers need a registry type, not a leak.
  - Also missing: `crates/automation/src/server.rs` (U5).
  - Cheapest wrong: enablement stored by package id.
  - Tighten: install two packages with one id and two digests; enable one; the other stays off and unresolved
    after reopen. Also, `effects.apply` through CLI/MCP refuses a disabled offer.
- **P1 · raster dispatch.**
  - Modules: missing `crates/render/src/effects.rs` (pass-through `_ => {}` at :508) and `crates/render/src/gpufx.rs`.
  - Ordering: P1 caches plugin pixels (frames, textures) before P2 tickets exist, and export renders through the
    same `render_sequence`.
  - Cheapest wrong: "CPU/GPU agree" passes trivially because `gpu_chain` already sends any non-GPU effect to the
    CPU (`plan.rs:259`–261).
  - Tighten: require a GPU-path sentinel on the GPU plan *and* refusal by export while any placement is reachable.
    Assert that an unloaded placement refuses rather than passing through.
- **P2 · sinks + tickets.**
  - Modules: missing `crates/export/src/encoders.rs`, `crates/engine/src/{aaf_omf,sequence_extras,project_manager}.rs`,
    `crates/automation/src/server.rs`, and `frames.rs` lag lookups (in P1's list only).
  - Cheapest wrong: ticket check in `Cache::get` only.
  - Tighten: play across a disable edit and assert that no frame of revision < r paints unbadged (U1). Add a
    revoke during an AAF mixdown.
- **P3 · transitions.**
  - Modules: missing `crates/gpu/src/transition.rs` and `crates/render/src/audio.rs` (D07 itself cites both for
    reverse handling). Both are unchanged since the old pin.
  - Cheapest wrong: host swaps A/B (as `apply_timed`) *and* passes direction, a double reversal.
  - Tighten: P3's own check uses a symmetric-looking reverse. Adopt the §3 fixture (double-reversal and alpha
    sentinels) as the P3 acceptance check.
- **P4 · temporal/index, then ramps.**
  - Modules: §4 says to use the map in "trim, thumbnail mapping, audio span", but P4 omits `crates/edit/src/lib.rs`
    (`clamp_trim` uses `it.speed`, :779), `crates/ui-egui/src/panels/timeline/clips.rs`, `crates/render/src/stretch.rs`,
    `crates/engine/src/project_manager.rs` (U4) and `crates/export/src/encoders.rs` (receipt site).
  - Also missing: NVDEC (`crates/platform/src/nvdec/`) next to VideoToolbox, and non-MP4 demuxers.
  - Cheapest wrong: receipt checked on `EncoderFrame.rgba`.
  - Tighten: inject a stale same-index, right-length `ready` entry and require rejection before `try_encode`. Run
    the pending variant on wasm32 (desktop errors instead).
- **P5 · generator/title.**
  - Modules: missing `crates/media/src/generators.rs` and `crates/engine/src/demo.rs` (both cited in §1), and
    `crates/engine/src/proxies.rs:429` (refusal of the new variant).
  - Cheapest wrong: raster title routed through `raster_layer_cached` keyed by `{spec:?}`
    (`graphic_clip.rs:563`–569). It survives revoke and rebuild.
  - Tighten: revoke after warm render; the raster is not reused.
- **P6 · audio.**
  - Modules: missing `crates/render/src/stretch.rs`, `crates/engine/src/{sequence_extras,aaf_omf}.rs`.
  - Cheapest wrong: chain key = id + grant (D07 §6 wording) passes "revoke a buffered signal" but reuses v1 state
    after a same-id v2.
  - Tighten: upgrade mid-playback; the first post-upgrade block comes from a fresh v2 instance with declared
    preroll. Add the implementation digest to the key (as D04's ticket requires).
- **P7 · preservation.**
  - Modules: missing `crates/engine/src/project_manager.rs`, `crates/engine/src/clip_ops/edit_menu.rs` (Paste
    Attributes; whether unknown-def effects copy needs checking) and `crates/engine/src/sequence_tools.rs` (Make
    Subsequence copies clips).
  - Cheapest wrong: serializer round-trip.
  - Tighten: Project Manager consolidate + reopen without the package, comparing opaque bytes.
- **P8 · export entry.**
  - Modules: `registry.rs` registration is process-global, "tried before the built-in ones" (:107–113), and is
    reached by proxies (`proxies.rs:247`), previews (`previews.rs:704`) and AAF (`aaf_omf.rs:220`, :391).
  - Cheapest wrong: register the guest factory globally. The queue check passes, while proxies and previews
    silently use the guest codec.
  - Tighten: with a guest H.264 offer enabled, create a proxy and a render preview; `Report.encoder_id` stays
    native for both.

**Weakest check:** P1's "Ordinary Program CPU/GPU images agree". Today's code already guarantees that agreement by
routing every non-GPU effect to the CPU. The check never touches export, where an unloaded placement passes through
`effects.rs:508`.

## 7 · Native-only features credited as plugin capability (task 7)

1. **Export-side entry (§1).** The "function-pointer encoder registry, separate renderer registry and platform
   encoder installation" are process-global native registries (`registry.rs:109`, :174; `platform/src/lib.rs:90`).
   They are not a plugin entry. D07 keeps them host-owned, but listing them under entry points invites crediting
   FC-OUT to an existing path. None exists.
2. **Title "pure text offer" (§1).** Host layout, style, fonts and editing are FilmCraft's text engine. A
   declarative text offer earns plugin credit only for content generation, not for typography or layout.
3. **Stabilizer stored analysis (§7 F-01) and its memos (`vfx/temporal.rs`).** These are a native precedent. No
   plugin state path uses them. Credit no "stateful analysis" capability from it.
4. **Apply Match (§2).** A native Lumetri command. Correctly treated as a consumer; no credit should follow.
5. **Speed ramps (§4).** Native `time_remap` keys are dormant (5a). Any ramp parity claim is a host feature,
   which D07 correctly withholds.

## 8 · Verdict per section (task 8)

- **1 Entry points** · **revise** (static `EffectDef`, pass-through arm, command route) · test: Reopen a project with an
  unloaded placement and export one frame: today it passes through (`effects.rs:508`); must refuse
- **2 Consumers** · **revise** (U1–U5) · test: Play at 25 fps, disable E at frame 100; assert frames 100–106 never paint
  E unbadged (`frames.rs:947`)
- **3 Transitions** · **accept** (observations verified; C6/C8 are citation slips) · test: D07's own asymmetric reverse
  fixture, run as P3's acceptance
- **4 Temporal** · **revise** (C10; centre-frame mismatch; ramp map consumers) · test: D13a reverse 2× at 120 ms reads
  `[355,255,155,100,30]` today vs `[355,315,205,155,75]`; keyed 1→3× reads 200 ms at 200 ms
- **5 Identity** · **accept verdict, revise patches** (U6) · test: Stale same-index right-length `ready` entry must be
  rejected before `try_encode`; GOP fallback 155→100 must be rejected
- **6 Audio** · **revise** (key lacks implementation digest; silent drop) · test: Same-id rebuild mid-playback must not
  continue v1 chain state (`audio_fx.rs:347`–355)
- **7 F-01/F-42** · **revise** (AAF bakes clip effects; Project Manager missing) · test: AAF export with a clip-level
  guest audio effect: refuse or declare a qualified bake; check `aaf_omf.rs:176` path
- **8 Persistence** · **revise** (Paste Attributes, Subsequence, Project Manager owners) · test: Paste Attributes of a
  guest placement gets a fresh placement ID and keeps opaque bytes
- **9 Patches** · **revise** (module gaps per §6; P1 check vacuous) · test: P1: GPU-route sentinel + export refusal with
  an unloaded placement
- **10 Withheld** · **accept** · test: FC-ENTRY's "actual installed package in each owner and sink" must include U2–U5
  sinks
- **Pin note** · **accept with correction** (I7, I8) · test: Full content diff runs clean; old local writers were
  already test-only

## 9 · Exit test

Citations checked: 175 of 175 (10 mismatches listed). Inventory claims: 10, classified as 7 confirmed, 1 wrong as an
implied change, 1 not reproducible and 1 confirmed but weaker. Writers traced: H.264 (with direct, prepare-ahead,
overlap, two-pass and pending) and DNxHR via the AAF mixdown with the clip-audio render, every cache and key
named. Injection sequences: 10 boundaries. Verdicts: 3 confirmed with numbers, 5a corrected. Uncovered paths:
U1–U7.
