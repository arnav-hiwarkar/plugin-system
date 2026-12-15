# D32 · Sound and timed-data plugins

> **Integrator note (Fable, 15 December 2026).** Task D32 (Opus 5.5 High, Mac), written 07:31 UTC. Sound and timed-
> data plugins in the three editors: four tiers for live audio (configurable, small stateful, heavy, model-backed).
> Loudness tolerance values are "excerpt only". Checked on receipt: no private paths, line lengths, links. Compare
> with the SoundCraft probe [D36a](D36a-soundcraft.md), which reaches a harsher verdict for an audio editor. No
> reviewer is assigned yet. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch
> is in the [queue](QUEUE.md).

15 December 2026 · task D32 · domain architect for sound and timed data. Pins: plugins-filmcraft 9a5b06ca4b9f,
plugins-effectcraft 212e73e0a0af, plugins-photocraft f488dbacd4bb (all clean), design docs at plugins-home 931edee,
craft-libs 9ed0b22e4e41 (FilmCraft's pin for `craft-captions` and `craft-audio`). Draft, not reviewed; source
reading, public pages and arithmetic only. Nothing here has run. Numbers are marked (cited), (arith) or (est).

**Input checks.** All three app pins and cleanliness matched at the start. Two deviations, neither blocking:
`cases.tsv` lives at `docs/system/plan/design/cases.tsv`, not `docs/system/plan/cases.tsv`; and in the local
craft-libs mirror `git --no-lazy-fetch show <rev>:<path>` refused the caption sources while the blobs themselves
were present, so they were read by blob ID (lib.rs a4010c27, scc.rs c58e5296, mcc.rs 2910ae84, stl.rs 66865cc0).
**Public pages.** Opened by the fetch helper: EBU R 128 page (v5.0, 21 Nov 2023), ITU-R BS.1770 page
(BS.1770-5, 11/2023, in force), EBU Tech 3341 page (v4.0). The R 128 PDF did not extract; the BS.1770 page is
metadata only. Every claim beyond what those pages state is marked "excerpt only" or rests on source code.

## 0 · Decisions in one screen

1. **Both video editors mix ahead, so "live" is a 200 ms streaming render, not a device callback.** FilmCraft and
   EffectCraft fill a ring 0.2 s ahead on a worker in 1,024-frame blocks. The device period (512 frames, 10.67 ms)
   stays the D109 meter, but the failure that users hear is a drained ring, and FilmCraft's skip after an underrun
   resets every stateful chain with up to 3 s of pre-roll. That reset, not the crossing, is the first live risk.
2. **Contract offer by effect class** (§2.4): *K* host-kernel graph the guest only configures (gain, EQ, dynamics,
   delay: live everywhere, playback = bounce bit for bit); *S* live guest insert on the mix-ahead worker for small
   stateful DSP, one call per worker block, never on scrub, shuttle, reverse or web callbacks; *H* pre-rendered
   cached guest audio with a marked live bypass for heavy or long-latency DSP; *M* model-backed and non-causal
   work as offline jobs only. L-012 is closed for K by design, opened for S by a host change, and not attempted
   for H and M.
3. **Six offline kinds are routed or gapped** in §3: spectral repair (gap: time-frequency selection), clean-up and
   isolation (gap: qualified model and generated-media store), multi-microphone alignment (gap: sub-sample read),
   loudness of the mix (routed through an export analyser seat) and of the encoded file (gap: L-029), beats and
   features as a derived record (gap: L-027), music fitted to duration (routed as ordinary clips and fades, gap for
   generated music).
4. **Timed text is a fourth data family**, cues in rational sequence time with source-keyed origins. Captions follow
   ripple and speed through sync lock today; a transcript-derived cue must be projected, not stored, or it drifts on
   slip. Only SRT, WebVTT and TTML times carry exactly; 608 positions and 708 services do not survive the neutral
   model; FilmCraft cannot embed captions in a movie at all.
5. **A transition's two audio sides need one persisted group** with a shared cut and reverse owner but independent
   side spans, and a strict missing-handle rule. Older readers keep a stock fade marked "linked transition
   unavailable" and must preserve the group record.

## 1 · What each editor has today

### 1.1 FilmCraft: the audio path end to end

**Device and clock.** cpal output is the playback master clock (`plugins-filmcraft/apps/filmcraft/src/audio.rs:1`).
Defaults are a 512-frame I/O buffer and 48 kHz (`plugins-filmcraft/crates/engine/src/settings/prefs.rs:208`,
`:209`); the requested size is applied only when the device's range admits it, so the actual period can differ
(`plugins-filmcraft/apps/filmcraft/src/audio.rs:380`). The callback takes the mixer with `try_lock`, plays
silence if it is busy or has panicked, and advances the played-frame clock
(`plugins-filmcraft/apps/filmcraft/src/audio.rs:481`).

**Mix ahead.** Desktop playback spawns a mixing thread (`plugins-filmcraft/crates/ui-egui/src/app/playback.rs:208`).
It keeps a lock-free ring `LEAD_S = 0.2` s ahead in `BLOCK_FRAMES = 1024` blocks
(`plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:20`, `:22`), primes one block synchronously on the caller's
thread (`:135`), and sleeps 2 ms when full (`:146`). On an underrun the callback plays silence for the missing
frames and adds them to `skip`; the mixer jumps its cursor by the same amount so picture and sound stay locked
(`:179`, `:185`, `:149`, `:154`). Scrub and the web build mix inside the device callback
(`plugins-filmcraft/crates/ui-egui/src/audio.rs:53`, `:46`). The live closure takes the newest project snapshot
each block, mixes at the sequence rate, converts to the device rate with a stream resampler when they differ, and
applies Output Mapping, the 5.1 mixdown and voice-over cues
(`plugins-filmcraft/crates/ui-egui/src/audio.rs:73`, `:92`, `:116`).

**Graph.** Track input (clips: gain, clip effects, Volume, Channel Volume, Panner, transitions), input map,
pre-fader inserts, pre-fader sends, mute, fader, meter, post-fader inserts, post-fader sends, pan, output to a
submix or the Mix; the Mix has its own pre and post inserts (`plugins-filmcraft/crates/render/src/mixer.rs:3`).
Five inserts and five sends per strip (`plugins-filmcraft/crates/project/src/mixer.rs:58`, `:60`). Buses are 2 or 6
channels (`plugins-filmcraft/crates/render/src/mixer.rs:31`). Live mixing runs on a dedicated 2-thread pool so it
does not queue behind video work (`plugins-filmcraft/crates/render/src/mixer.rs:900`).

**Where built-in effects sit.** Clip effects map project instances to `filmcraft-audio-dsp` processors
(`plugins-filmcraft/crates/render/src/audio_fx.rs:1`); track and Mix inserts use the same registry
(`plugins-filmcraft/crates/render/src/mixer.rs:334`). The DSP trait has `set_param`, `reset`, `process` on planar
f32 and `latency`, and promises block-invariant output with per-sample smoothing
(`plugins-filmcraft/crates/audio-dsp/src/lib.rs:14`, `:123`). There is no tail method. An effect the registry does
not know is dropped by `filter_map`, so an unknown insert passes audio through without a mark
(`plugins-filmcraft/crates/render/src/mixer.rs:569`; clip chain likewise at
`plugins-filmcraft/crates/render/src/audio_fx.rs:414`).

**State, blocks and pre-roll.** Both caches are pull-based and keyed by the next sample they will produce. A
sequential consumer continues its chain; any other request starts fresh with pre-roll
(`plugins-filmcraft/crates/render/src/audio_fx.rs:3`, `plugins-filmcraft/crates/render/src/mixer.rs:20`). Clip
chains run on an absolute 256-sample grid (`plugins-filmcraft/crates/render/src/audio_fx.rs:357`, `:361`); the cache
keeps four chains per key and clears itself past 256 keys (`:431`, `:434`). Mixer inserts update parameters on an
absolute 64-sample grid (`PARAM_BLOCK`, `plugins-filmcraft/crates/render/src/mixer.rs:62`, `:691`); fresh graphs
pre-roll at most 3 s (`:64`, `:505`). The graph cache key is the structure hash only
(`plugins-filmcraft/crates/render/src/mixer.rs:929`, `:932`): playback, export and meters are told apart by
`next_out`, not by consumer identity.

**Automation.** Volume, pan, mute, send and 5.1 lanes are keyframes in sequence time, evaluated per sample; insert
parameters are the effect's own keyframes (`plugins-filmcraft/crates/project/src/mixer.rs:1`,
`plugins-filmcraft/crates/render/src/mixer.rs:13`). Clip Volume and gains step on a 64-sample grid
(`plugins-filmcraft/crates/render/src/audio.rs:258`). Clip effect parameters are read in media time at the 256-grid
(`plugins-filmcraft/crates/render/src/audio_fx.rs:369`). Held faders override automation through `LiveMix`
(`plugins-filmcraft/crates/render/src/mixer.rs:39`).

**Latency compensation.** Reported insert latency delays its strip; each route into a bus gets a compensation
delay; the graph reads ahead by its total latency and evaluates automation at content time
(`plugins-filmcraft/crates/render/src/mixer.rs:16`). A graph over 10 s of latency or 2^25 compensation samples is
refused and the whole Mix plays silence (`:69`, `:70`, `:941`, `:949`). Clip chains feed ahead by their summed
latency (`plugins-filmcraft/crates/render/src/audio_fx.rs:418`).

**Tails.** A clip's signal is computed only for samples inside the clip
(`plugins-filmcraft/crates/render/src/audio.rs:213`): a reverb or delay placed on a clip is cut at the clip's end.
Track and Mix inserts run on the bus and keep tails.

**Export.** `AudioOut` mixes with the same `mix_graph`, live overrides absent
(`plugins-filmcraft/crates/export/src/audio_out.rs:236`, `plugins-filmcraft/crates/render/src/audio.rs:41`). It
sets the sequence rate to the output rate before mixing (`plugins-filmcraft/crates/export/src/audio_out.rs:66`), so
a 44.1 kHz export of a 48 kHz sequence runs the whole graph at 44.1 kHz, while playback mixes at 48 kHz and
resamples. Audio-only export pulls one-second chunks (`plugins-filmcraft/crates/export/src/run.rs:168`). Loudness
Normalization measures BS.1770-4 on the folded mix, then refines gain through a look-ahead true-peak limiter, using
a temporary f32 mix store so later passes read identical samples (`plugins-filmcraft/crates/export/src/audio_out.rs:1`,
`:125`, `plugins-filmcraft/crates/export/src/mix_store.rs:1`). It never reads the encoded file. Offline export is
faster than real time with no device deadline.

**Meters and analysis.** The BS.1770-4/R128 meter has momentary, short-term, integrated with the two-stage gate,
LRA and 4× true peak (`plugins-filmcraft/crates/audio-dsp/src/loudness.rs:1`); an oracle test holds it to ±0.1 LU
against an external measurer (`plugins-filmcraft/crates/audio-dsp/tests/loudness_oracle.rs:1`). Native analyses:
GCC-PHAT sync, sample-accurate (`plugins-filmcraft/crates/audio-dsp/src/sync.rs:1`); beat tracking, tempo and remix
planning (`plugins-filmcraft/crates/audio-dsp/src/remix.rs:1`, `plugins-filmcraft/crates/engine/src/remix.rs:1`);
auto-ducking envelopes (`plugins-filmcraft/crates/audio-dsp/src/ducking.rs:1`); clip loudness auto-match
(`plugins-filmcraft/crates/engine/src/essential_sound.rs:15`); DeHum and STFT DeNoise
(`plugins-filmcraft/crates/audio-dsp/src/effects/restoration.rs:1`). Timeline waveforms come from a `PeakCache`
(`plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:158`); `.cfa`/`.pek` media-cache files exist as
a preference (`plugins-filmcraft/crates/engine/src/settings/schema.rs:528`). Text to speech is native
(`plugins-filmcraft/crates/tts/src/lib.rs:1`).

**Transitions.** An audio transition is a `Transition` on its own audio track with `from`/`to` clip ids
(`plugins-filmcraft/crates/project/src/track.rs:268`). It re-mixes both sides over the span into their handles; a
side with no handle plays silence there (`plugins-filmcraft/crates/render/src/audio.rs:139`, `:176`). Gains come from
`audio_gains(kind, p)` (`plugins-filmcraft/crates/render/src/transitions.rs:109`). Nothing links it to the video
transition at the same cut (L-009).

### 1.2 FilmCraft: captions and transcripts

- **Model.** Caption tracks above video with a format (Subtitle, CEA-608, CEA-708, Teletext), one track style, and
  non-overlapping captions with exact tick in/out, text kept as written with inline tags and WebVTT settings
  (`plugins-filmcraft/crates/project/src/caption.rs:3`, `:122`, `:155`). Each track has `sync_lock` (`:169`).
- **Files.** craft-libs `craft-captions` reads and writes SRT, WebVTT, SCC, MCC, EBU STL, ASS/SSA, TTML/DFXP and
  legacy text formats into a neutral `Document` of `Cue {start, end, text, speaker, id, settings}` with exact ticks
  (craft-libs@9ed0b22e4e41 `crates/captions/src/lib.rs:2`, `:205`). SCC writing is pop-on only, rows bottom-aligned,
  centred, wrapped at 32 columns, characters outside the 608 sets dropped (scc.rs `:11`–`:22`). MCC carries 608 and
  708 in ST 334-2 packets at 29.97 (mcc.rs `:1`–`:25`). STL is Tech 3264 at 25 or 29.97 (stl.rs `:1`–`:17`).
  Snapping to frames is nearest (lib.rs `:277`). FilmCraft re-exports it and adds burn-in
  (`plugins-filmcraft/crates/captions/src/lib.rs:3`).
- **Edits.** Sync-locked, unlocked caption tracks follow insert, extract, ripple delete, ripple trim and rate
  stretch (`plugins-filmcraft/crates/edit/src/lib.rs:385`, `:454`, `:569`, `:846`, `:862`). A caption across an
  extracted range keeps its outside parts joined (`plugins-filmcraft/crates/edit/src/captions.rs:332`). Slip does not
  move captions: they are sequence-timed.
- **Export.** Burn-in through the render options (`plugins-filmcraft/crates/export/src/pipeline.rs:227`) or an SRT or
  VTT sidecar (`plugins-filmcraft/crates/export/src/format.rs:376`). Embedded 608/708 is neither read nor written
  (`plugins-filmcraft/crates/engine/src/project_tools.rs:341`). Nested sequences' captions are part of their
  picture (`plugins-filmcraft/crates/render/src/lib.rs:338`).
- **Transcripts.** Words in media time owned per media item, with speakers and confidence
  (`plugins-filmcraft/crates/project/src/transcript.rs:3`, `:17`, `:79`). The sequence transcript is projected
  through track items every time (`plugins-filmcraft/crates/edit/src/transcript.rs:3`); captions are laid out from it
  (`:439`). Recognition goes through a `Transcriber` or a feature-gated local model, with a content-keyed cache
  (`plugins-filmcraft/crates/engine/src/transcript.rs:7`). Export to TXT, DOCX and HWPX
  (`plugins-filmcraft/crates/engine/src/transcript_export/mod.rs:1`).

### 1.3 EffectCraft

- **Mixdown.** Every audible layer summed with Audio Levels, respecting in/out, the Audio switch and solo; layer
  audio effects run before levels (`plugins-effectcraft/crates/render/src/audio.rs:1`). Playback and export share
  `mix_comp` (`:50`). A layer's audio is cut to `[in, out)`, so tails end at the out point (`:386`, `:387`).
- **Effects are stateless across calls.** Each block re-runs every layer effect from a cleared state over a pre-roll
  and keeps the block's end (`plugins-effectcraft/crates/effects/src/audio_fx.rs:8`,
  `plugins-effectcraft/crates/render/src/audio.rs:292`). Pre-roll is up to 4 s for Reverb and 10 s for Compressor,
  summed and capped at 30 s (`plugins-effectcraft/crates/effects/src/audio_fx.rs:214`,
  `plugins-effectcraft/crates/render/src/audio.rs:43`). Parameters are evaluated once per block; animated levels and
  per-sample effects on a 1 ms grid (`plugins-effectcraft/crates/render/src/audio.rs:8`).
- **Playback.** A feeder thread mixes 1,024-frame blocks about 200 ms ahead (350 ms on the web) into a feed the cpal
  callback pulls (`plugins-effectcraft/crates/ui-egui/src/audio.rs:5`, `:195`, `:222`,
  `plugins-effectcraft/apps/effectcraft/src/audio_out.rs:1`). The audio clock drives the viewer.
- **Sound driving picture.** Audio Spectrum and Audio Waveform generators read layer audio
  (`plugins-effectcraft/crates/effects/src/generate3/audio.rs:147`); Convert Audio to Keyframes writes an amplitude
  null (`plugins-effectcraft/crates/engine/src/cmd/keys_more.rs:71`). No captions, transcripts or loudness.

### 1.4 PhotoCraft

PhotoCraft has no audio. Its timeline lists one empty "Audio Track" that holds no clips
(`plugins-photocraft/crates/engine-core/src/cmd/timeline_cmds.rs:139`,
`plugins-photocraft/crates/ui-egui/src/panels/timeline_ui.rs:175`). Nothing in this chapter targets it except
caption-style text burned into a still, which is a raster concern.

### 1.5 What the design already says

SDK §5.9 defines `audio.effect`, `audio.instrument` and `note.effect` with `prepare`, `process`, `reset`,
`Prepared { latency, tail }`, sample-accurate `ParamTrack`, ramps with 16-sample knots and stream slots; live work is
"separately qualified" and offline comes first. Engine §11.6 meters against the device period, stops a call at the
longer of two periods and 20 ms of thread CPU, bypasses on one trap; §11.7 runs offline renders on fresh instances
from reset with drained tails. Limits §12 holds the values. D07 §6 proposes routing guests into FilmCraft's existing
graph. D17 grades FC3 (stateful live EQ) "expressible on paper" and FC2 (asymmetric A/V transition) "partial".
D22 proposes derived records with `craft.transcript@1` and `craft.loudness@1`. D16 names C17 captions, C19 spectral
repair, C20 loudness and brief B4 (analysis of the final output). This chapter applies them to the code above.

## 2 · Live audio in a sandbox

### 2.1 Budgets at 48 kHz (arith)

| Frames | Duration | Where it occurs |
|---|---|---|
| 16 | 0.333 ms | SDK control knot (`audio.quantum`) |
| 64 | 1.333 ms | FC mixer parameter grid, FC clip gain grid |
| 128 | 2.667 ms | small device period (D07 parity list) |
| 256 | 5.333 ms | FC clip-effect grid |
| 512 | 10.667 ms | FC default device period: the D109 meter's P |
| 1,024 | 21.333 ms | FC and EC mix-ahead block |
| 9,600 | 200 ms | FC ring lead, EC queue target |
| 144,000 | 3 s | FC maximum fresh-graph pre-roll |

FC's ring is refilled when `len + block ≤ lead`, so its level sits between 8,576 and 9,600 frames (arith). A stall
on the mixing thread is inaudible while shorter than about 8,576 − 512 = 8,064 frames, 168 ms (arith, one device
period of margin). EC's feeder is the same order (200 ms).

### 2.2 What a guest call costs on paper

Per call, stereo, 1,024 frames. Copy in plus out is 2 × 2 × 1,024 × 4 = 16,384 B (arith); 5.1 is 49,152 B; a
64-channel interface is 524,288 B (arith). At an assumed 10 GB/s copy (est) that is 1.6 µs, 4.9 µs and 52 µs.
Epoch interruption checks cost 1.03× to 1.52× over unchecked code (cited, D13b W09 M1, x86 Linux), "around 10%"
in vendor guidance (cited, D13b W8). The interpreter's "about ten times" is withdrawn as a claim (LIMITS); it is
used below only as a planning factor (est). Instance creation (11.1–21.6 µs, cited D13b) is not per block: audio
pins one instance per placement and consumer.

Two reference guests, native compute per stereo 1,024 block (est): **tilt EQ** (five biquads per channel, about
100 flops a frame) 0.05 ms; **convolution reverb** with a 3 s impulse partitioned at 1,024 (141 partitions, about
2.4 Mflop a block, arith from 141 × 1,025 bins × 2 channels × 8 flops) 1.0 ms scalar.

| Runtime | Crossing (est) | Tilt EQ share of 21.333 ms | Reverb share | p99 risk |
|---|---|---|---|---|
| Compiled, in process | 0.1 µs + copy | 0.08 ms · 0.4% | 1.5 ms · 7% | editor jitter only |
| Interpreter, in process | 1 µs + copy | 0.50 ms · 2.4% | 10 ms · 47% | as compiled |
| Runner, compiled | 20–100 µs wake + copy | 0.10–0.18 ms · 0.5–0.8% | 1.6 ms · 7.5% | 1–5 ms tail (est) |

Shares are (arith) from the (est) inputs; compiled compute uses the 1.52× upper epoch factor. At a 128-frame
callback (2.667 ms) the same runner round trip is 0.8–3.7% per call and its tail misses the period outright.

**Splitting multiplies crossings.** If the host split a guest call at FC's 64-sample parameter grid, a 1,024 block
would be 16 calls: on the runner 16 × 20–100 µs = 0.32–1.6 ms per placement (1.5–7.5%), so 20 placements reach
30–150% of the block (arith). Rule: one call per placement per worker block, parameter changes as in-block
`ParamRamp` events, and one runner message per package per block carrying every placement (as D04 batches tiles).

### 2.3 What a miss does today, and what the contract changes

- **FC.** A late block only drains lead. Once the ring is empty the callback plays silence and the mixer skips the
  same frames (`plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:185`, `:149`). The next request no longer
  starts at any chain's `next_out`, so the graph rebuilds every DSP state and pre-rolls up to 3 s
  (`plugins-filmcraft/crates/render/src/mixer.rs:932`, `:951`). For a guest graph that is up to 144,000 frames,
  140.6 blocks of work at once (arith), on a thread that just proved too slow: a cascade.
- **EC.** No skip: the feeder falls behind and the feed underruns. Its stateless pre-roll already costs
  (192,000 + 1,024) / 1,024 = 188.5 blocks of work per block for a 4 s reverb and 470.8 for a 10 s compressor
  (arith). A guest under that model pays the same multiple, and a guest whose state never converges cannot be
  rebuilt by pre-roll at all.
- **Contract rules.**
  1. **Catch-up, not reset.** After a skip of k frames with k ≤ lead, the host feeds each live chain the skipped input
     and discards its output (cost: k frames of work), so state stays continuous; above lead it resets and marks
     "discontinuity at t" on the placement. Host change in `play_ahead.rs` and `mixer.rs`.
  2. **Consumer in the key.** Chain and graph state are keyed by (occurrence, consumer, grant generation, structure,
     next sample). Playback, export, meters and analysis never share a guest instance (engine §11.7 already wants a
     fresh instance per render). Host change at `plugins-filmcraft/crates/render/src/mixer.rs:929` and
     `plugins-filmcraft/crates/render/src/audio_fx.rs:397`.
  3. **Grid blocking with a surplus buffer.** The host calls guests on an absolute grid of the armed maximum frames
     in playback and bounce alike, buffering surplus output in the chain state when a request ends mid-grid, so the
     guest sees the same span boundaries in both and block invariance is not left to the author.
  4. **No guest on callback paths.** Scrub, shuttle with pitch correction, reverse staging and the web callback
     never call a guest. They play a valid cached rendition (§2.4 H) or the dry signal with a visible mark.
  5. **EC moves to continuation chains** for guest placements (FC's model), keeping its pre-roll scheme only for
     its own stateless effects.

### 2.4 Decision per effect class

| Class | Examples | Offer | Why |
|---|---|---|---|
| K · configurable | gain, pan, EQ, filters, comp, gate, delay | host-kernel graph | zero guest cost |
| S · small stateful | custom filters, saturators, short FIR | live insert, mix-ahead worker | < 2% a block |
| H · heavy or late | long convolution, STFT, latency > 0.1 s | pre-rendered, live bypass | lead or budget |
| M · model, non-causal | isolation, repair, dereverb, dubbing | offline job only | no services live |

- **K · host-kernel graph.** The guest's `prepare` returns a node list over host DSP (biquad, one-pole, gain,
  delay, envelope, compressor, limiter, mix) with parameter bindings; the host runs it natively like FC's registry
  (`plugins-filmcraft/crates/audio-dsp/src/effects.rs:1`). This is a new SDK operation, the audio twin of §6.2's
  pixel graph. FC3's tilt EQ belongs here; it no longer waits on L-012.
- **S · live insert.** Pre-armed off the UI thread, resident, metered per D109, stopped at the longer of two
  periods and 20 ms of thread CPU (cited, limits §12). Compiled code in process or a runner; the interpreter only
  where the meter's p99 share stays under a host threshold (proposal: 5% of the worker block per placement). Lateness
  that the ring absorbs is reported, never bypassed. A trap substitutes the dry signal delayed by the declared
  latency for that block and bypasses the placement (limits §12 `audio.traps`).
- **H · pre-rendered.** The host renders the guest offline over the placement's span plus tail, caches the result
  keyed by D20-style recorded observations, and plays it live; while stale or absent, playback plays the delayed dry
  signal with a "not rendered" mark. Bounce always re-renders or reuses a qualified saved result (L-031).
- **M · offline job.** Covered in §3. Results are new media or records, never a live chain.

Properties per offer (proposal):

| Property | K | S | H | M |
|---|---|---|---|---|
| State across blocks | host DSP state | guest memory, keyed per consumer | inside the render | job instance |
| Tail | node-declared, finite | `Prepared.tail`, finite required | rendered into cache | n/a |
| Latency | sum of nodes, fixed | `Prepared.latency`, fixed at arm | compensated in render | n/a |
| Automation | per sample (host) | ramps, 16-sample knots | same as S, offline | parameters frozen at run |
| Bypass | host, delayed dry | delayed dry, no guest call | delayed dry | original kept |
| Missing plugin | graph saved, runs | delayed dry + mark; export stops | cached if qualified | result kept |
| Playback = bounce | bit-identical, same rate | bit-identical, same engine, no skip | identical when cached | n/a |

"Same rate" matters: FC exports at the output rate (`plugins-filmcraft/crates/export/src/audio_out.rs:66`) and
plays at the sequence rate, so equality is promised only when the two match. Automation: FC's 64- and 256-sample
parameter grids differ from the SDK's per-sample ramps; for a guest the host converts keyframes (sequence time for
lanes, media time for clip effects) into `ParamRamp` events evaluated at content time, input time minus latency
(`plugins-filmcraft/crates/render/src/mixer.rs:19`). A missing guest today would vanish silently
(`plugins-filmcraft/crates/render/src/mixer.rs:569`); the contract needs its latency in the placement record so the
dry substitute stays aligned (D19).

**Tail host change.** For clip placements FC and EC must extend the processed span past the clip's end by the
declared tail and mix it into the track (`plugins-filmcraft/crates/render/src/audio.rs:213`,
`plugins-effectcraft/crates/render/src/audio.rs:386`). An infinite tail needs a finite end (engine §11.7).

## 3 · Offline and analysis kinds

All six run as `job` entries on job lanes (engine §11.3) with `clip@1` bound clips (SDK §5.14) unless stated.

**3.1 Spectral repair.** Entry: `job` with `clip@1` plus a new selection kind `tf_region` (source-time half-open
range × frequency polygon in Hz, with a context margin). Reads: source samples over the region and margin through
`cx.media().samples`. Result: an audio patch, sample-exact replacement frames over a source range, stored as a saved
asset and applied by the host as a clip-level splice; everything outside the region (time and frequency) is
bit-preserved by construction because the host splices only the patch range and the guest must return outside-band
energy unchanged (fixture: two tones). Saved: selection, parameters, patch asset, producer pin. Undo: one step that
adopts the patch. **First missing step:** the `tf_region` selection and a spectrogram view to draw it (C19).
Second: placement on a source rather than one use (L-028).

**3.2 Clean-up and voice isolation.** Entry: `job` with `clip@1` calling the host local model service (SDK §6.6,
`craft-nn-1`, D13c). Reads: clip source span. Result: one or more stems as generated media, plus a placement that
plays the stem mix with live gains (class K: three faders for voice, reverb and ambience). Saved: model digest,
options, stem assets. Undo: adopt or discard. **First missing step:** a qualified local speech model (L-018:
external dependency, licensing); then a generated-media store in FC and EC (L-019).

**3.3 Multi-microphone sub-sample alignment.** Entry: `job` binding N clips of one take (needs explicit multi-clip
scope; SDK §5.14 binds one). Reads: overlapping spans. Result: document edits per clip: integer offset in
`start`/`source_in` plus a fractional delay placed as a class K node; optional polarity flag. Saved: edits plus an
alignment record so a later ripple keeps offsets (the AutoPod case in pass-2 notes). FC's native sync is
sample-accurate only (`plugins-filmcraft/crates/audio-dsp/src/sync.rs:1`) and track reads floor to whole samples.
**First missing step:** a host fractional-delay node (K) or a sub-sample read; then multi-clip binding.

**3.4 Loudness of the final mix and of the encoded file.** (a) Mix: entry `io.analyser` (proposed, brief B4) on the
export route, fed the exact folded mix the writer consumes (FC's mix store is that stream:
`plugins-filmcraft/crates/export/src/mix_store.rs:1`). Result: a `craft.loudness@1` record and findings; a gain
correction is a second export pass, never a silent edit. (b) Encoded file: the host decodes the bytes it wrote
with its own decoder and gives the analyser PCM with a decode receipt (D21). **First missing step:** the analyser
seat (B4) for (a); reading delivered bytes for (b) (L-029). R 128 targets −23 LUFS (cited, page); its v3.0 change
note restricted tolerance to ±0.5 LU (cited, page); the current tolerance and true-peak value were not readable
(excerpt only). FC measures BS.1770-4 while the ITU page lists BS.1770-5 in force (cited): investigation I-3.

**3.5 Beats and features as a derived record.** Entry: `job` with `clip@1` producing `craft.beats@1` (beat and
downbeat times in source time, tempo segments, confidence) and `craft.features@1` (RMS, onset and band envelopes at
a fixed rate). Owner: `Source` (D22 §4.2). Readers: picture processors through `SavedRef::Record` and
`records.read:<schema>`; the host maps source time to the reader's time through the clip map. A ripple or slip of
the music clip needs no rerun; a relink stales it. **First missing step:** the derived record kind (L-027, D22).
For layer-local driving within one plan, `sound@1` windows already cover EC5-style use (SDK §5.1.5).

**3.6 Music fitted to a duration.** Entry: `job` reading a music clip and a target span. Result: ordinary document
edits (clips cut at beat boundaries plus audio crossfades), not FC's native remix model, because a guest may not
write a native type (D22 §9). Generated music (Filmstro-style) is an `audio.instrument` rendered offline to an
asset. **First missing step:** FC audio-clip and audio-transition edit operations in the first twenty (L-020);
for generated music, the generated-media store (L-019).

Also covered by these routes: transcripts (3.2's model path producing `craft.transcript@1`, §4) and dubbing (§7).

## 4 · Timed text

**Data.** A cue is `{id, start, end, text, speaker?, language, style_ref?, origin}` in rational sequence time.
`origin` is `Authored` (sequence-timed, as FC captions are) or `Derived {record, word_range}` (source-keyed, from a
transcript). A cue track carries format intent (subtitle, 608, 708, teletext), language and a track style. The kit
registers `craft.cues@1` as a published schema beside D22's `craft.transcript@1`.

**How cues follow edits.**

| Edit | Authored cue (today's FC rule) | Derived cue (proposal) |
|---|---|---|
| Ripple, insert, extract | moves with sync lock; split cues joined | reprojected through the time map |
| Slip | does not move | moves with the words; staleness if a word leaves the clip |
| Speed change | times mapped through the retime | reprojected; rate changes durations |
| Nesting | nested captions become picture | projected into the parent; sidecar includes them |
| Unlocked track | stays | stays reprojected; never stored |

Adopted derived cues become authored cues with D22 `Provenance` and an "out of date with transcript" mark when the
projection moves (D22 NF-3). D24 supplies the time map (§9).

**Exact carriage.** Times: SRT, WebVTT and TTML carry ticks to the millisecond exactly; SCC, MCC and STL quantise
to frames, nearest (craft-libs lib.rs `:277`). Text: 608 loses characters outside its sets (scc.rs `:21`); STL table
00 writes unknown characters as `?` (stl.rs `:15`). Placement: 608 writing re-lays rows centred and bottom-aligned,
so positioned roll-up or paint-on does not round-trip; the neutral `Cue` has no 708 service, window or pen fields.
Rule: an exporter states one of `Exact`, `TimesExact`, `Lossy(reasons)` per cue before writing, and the job report
lists every lossy cue. Byte pass-through of an imported 608/708 stream is the only exact route for broadcast
captions, and FC has no embedded-caption reader or writer (`plugins-filmcraft/crates/engine/src/project_tools.rs:341`).

**Where a plugin sits.**
- **Generator:** `job` writing cue tracks from a file, a transcript or a model (document edits under C17).
- **Styler:** `raster.generator` on an adjustment or caption layer reading cues at the current time through a new
  `cues@1` binding (like `sound@1`), for animated captions (PR019, PR103).
- **Translator:** `job` cues → new track with another language, keeping cue ids for alignment; model-backed (L-018).
- **Burn-in:** the styler, or the host's native burn (`plugins-filmcraft/crates/render/src/lib.rs:338`).
- **Exporter:** `io.exporter` receiving a timed data track beside picture and sound (D16 C17's first missing
  primitive), writing sidecars or muxing caption data; embedding into a movie also needs a host writer change.

## 5 · The transition's two audio sides

**Offer (proposal).** One persisted `TransitionGroup { cut, reverse, video: TransitionId?, audio: [TransitionId] }`.
The cut is a shared identity that survives trims (from D24). Each side keeps its own span `[start, duration)`, so
audio may lead or lag picture (J- and L-cuts), and its own progress `p_side(t) = (t − start) / duration` in rational
time; the group owns `reverse` for all sides, fixing D07's note that audio gains ignore it. Two author forms:
(1) **curve**: the entry returns gain curves `(g_out(p), g_in(p))` sampled by the host at 16-sample knots, class K,
live-safe; (2) **processor**: an `audio.transition` with `FROM` and `TO` input ports and a main output, class S or
H. The picture side is the existing raster `FromTo` offer.

**Missing handle.** The host asks D24's time map how many source frames each side has beyond its clip edge.
Default `Strict`: preflight refuses the binding and names the side and shortfall; an author may declare `Silence`
(today's FC behaviour, `plugins-filmcraft/crates/render/src/audio.rs:176`) or `Hold`. Never a quiet stock fade.

**Independent durations.** Allowed. Sides share the cut and reverse flag, not the span. A side deleted later leaves
the group with fewer members and a mark; the remaining sides keep their own spans.

**Older reader.** It sees ordinary audio and video `Transition` records whose effect is a native fallback
(constant-power crossfade) and an unknown group record it must keep opaque on resave (D19). It plays the fallback
with "linked transition unavailable" and refuses export unless the user chooses the fallback explicitly.

## 6 · Per editor: seams, changes, and what cannot be hosted

**FilmCraft seams.** Clip chain (`plugins-filmcraft/crates/render/src/audio_fx.rs:388`), strip inserts
(`plugins-filmcraft/crates/render/src/mixer.rs:673`), transitions (`plugins-filmcraft/crates/render/src/audio.rs:139`),
export audio (`plugins-filmcraft/crates/export/src/audio_out.rs:219`), caption tracks and edits
(`plugins-filmcraft/crates/edit/src/captions.rs:1`), transcripts
(`plugins-filmcraft/crates/engine/src/transcript.rs:7`).
**Changes:** consumer in state keys; catch-up after skip; grid blocking; tail extension on clips; dry substitute
with saved latency instead of `filter_map`; host-kernel audio graph; analyser seat on export; post-write decode;
cue binding for processors; timed data track to exporters; transition group; never a guest on scrub or web.

**EffectCraft seams.** `layer_audio` (`plugins-effectcraft/crates/render/src/audio.rs:292`), feeder
(`plugins-effectcraft/crates/ui-egui/src/audio.rs:195`), sound-driven generators and keyframe conversion.
**Changes:** continuation chains for guest placements; tail past the out point; record readers for beats.
**PhotoCraft:** none for sound.

| What cannot be hosted | Cause class | Owner | Deciding test |
|---|---|---|---|
| Guest code in a device callback (scrub, web) | Host change, hardware | FC host | scrub: marked dry, no call |
| Class S live on web | Policy (D160), external dependency | D26 | metered worklet proof under §11.6 |
| Model-backed live processing (PR078-style) | Hardware, external dep. | D29 | a model inside class S budget |
| Plugin transcription and dubbing models | Licensing, external dep. | D29 | pinned model reopens without it |
| Loudness of delivered bytes | SDK operation, host change | B4 owner | §8 F6 poisoned writer |
| Embedded 608/708 in a movie | Host change | FC export | demux written file, exact cue times |
| 708 service, window and pen fidelity | Missing info, host change | craft-libs | MCC round trip of a 708 window |
| Writing FC native remix or transcript types | Policy (D22 §9) | D22 | guest write refused, record adopted |
| Live external audio app transport sync | Policy (no IPC, no network) | none | stays refused |
| Sub-sample offsets surviving ripple | Host change | D24 + FC | ripple after alignment keeps offsets |

## 7 · Eight walks to the first missing step

1. **PR078 Clear** (three live gains for voice, reverb, ambience). Author: model separation into stems.
   First missing: live model inference (class M, not S). Route: §3.2 stems + a class K three-fader placement.
   Then: L-018 model, L-019 store. Live claim withheld.
2. **PR080 DialogueEnhance** (estimate noise, EQ and compress dialogue). Author: `job` analysis writes a class K
   graph's parameters (EQ bands, compressor). First missing: the host-kernel audio graph operation (§2.4 K).
   After that, playback = bounce bit-identical at equal rates.
3. **T-PR-101 Auto-Align Post 2** (sub-sample alignment of several mics). First missing: multi-clip binding, then a
   fractional-delay node; then offsets surviving an automated ripple (pass-2 notes' "close second").
4. **T-PR-123 LM-Correct** (whole-sequence loudness to a target). Route §3.4(a). First missing: the analyser seat
   on the export route (B4). The encoded-file check stops at L-029.
5. **PR011 BeatEdit** (beats to timeline markers). `job` + `craft.beats@1`, markers as document edits. First
   missing: the derived record kind (L-027); markers are within the first-twenty list (L-020, unconfirmed).
6. **PR025 EZTitles** (broadcast subtitles, placement check, burn). Import via a generator job; burn via the
   styler. First missing: `cues@1` binding to a processor; for broadcast delivery, the timed data track and an
   embedded-caption writer. STL vertical position has no field in the neutral `Cue` (missing information).
7. **T-PR-110 Filmstro** (music rendered to the cut length with keyframed intensity). `audio.instrument` with
   offline render, class H playback. First missing: a generated-media store to hold the render (L-019); the
   instrument contract itself is designed (§5.9).
8. **T-PR-108 Deepdub GO** (per-language dialogue tied to picture timing). `craft.transcript@1` → translated cues →
   model TTS per cue → stems aligned to cue times. First missing: a qualified local voice model (L-018, licensing);
   then L-019; timing uses derived cues (§4) and D24's map.

Also walked, no new step: PR017 AutoCut and PR016 FireCut stop at L-020 (ripple ops on linked audio and cues);
AE017 Trapcode Form stops at EC5's camera binding, not sound; FC3 tilt EQ moves from L-012 to the class K operation.

## 8 · Fixtures with expected results

Rate 48 kHz, f32, worker block B = 1,024 unless stated. Expected values are (arith).

**F1 · Impulse through a stateful filter across a block boundary and a cut.** Guest one-pole low-pass
`y[n] = 0.5·y[n−1] + 0.5·x[n]`, class S on a track insert. Impulse 1.0 at sample 1,023 (last of block 0). Expect
`y[1023] = 0.5`, `y[1024] = 0.25`, `y[1025] = 0.125`, `y[1023+k] = 0.5^(k+1)`: exact powers of two, so compare bit for
bit. Values fall below 1e−6 (−120 dBFS) at k = 19, so the declared tail is 20 frames. Cut: clip A ends at 1,024 and
clip B (silence) starts there on the same track; the insert's output is unchanged. Same filter placed on clip A:
today FC and EC give 0 from 1,024 on (tail cut); the contract gives the same values. Seek to 1,024 and play: with
pre-roll ≥ 20 frames `y[1024] = 0.25`; without it 0, which fails. Repeat at device periods 128, 512 and 1,024 and
with one forced 2,048-frame underrun at 1,000: after catch-up the stream equals the bounce from 3,048 on.

**F2 · Automation that changes mid-block.** Constant input 1.0, guest gain parameter (linear) ramping 1.0 → 0.0
from s = 1,000 over L = 100 frames. SDK ramp `a + (b − a)(t − s)/L`: `out[1000] = 1.0`, `out[1023] = 0.77`,
`out[1024] = 0.76`, `out[1050] = 0.5`, `out[1100] = 0.0` exactly, each rounded once from f64. Split the block at 1,050
(loop point): identical values. Contrast: a native FC insert on the 64-sample grid holds `g(1024) = 0.76` for
[1,024, 1,088), so the fixture separates per-sample guests from grid-stepped host DSP. Clip-placed: evaluate in
media time; slipping the clip by 10 frames moves the ramp with the media.

**F3 · A tail after the clip end.** Clip [0, 48,000), clip-placed guest feedback delay D = 12,000 frames,
feedback 0.5, wet only, first echo gain 1.0. Impulse at 47,999. Echo k at 47,999 + 12,000k with amplitude 0.5^(k−1):
1.0 at 59,999, 0.5 at 71,999, … , 0.5^19 = 1.907e−6 at 287,999; the 21st (9.54e−7) is below −120 dBFS. Declared
tail 240,000 frames, 5 s. Expect all twenty echoes in playback and bounce, and an export range ending at 48,000 to
cut them while one ending at 288,000 keeps them. Today: zero after 48,000 in both editors.

**F4 · Playback against bounce.** A 10 s stereo programme at 48 kHz: a class K EQ, the F1 class S filter on a track,
the F3 delay on a clip, a send to a submix with a class S insert. Tap playback at the mixer output before Output
Mapping and device conversion; bounce to 48 kHz f32 WAV. Expect max |difference| = 0 on one engine, ≤ 1e−6 across
engines (cited, engine §11.6 `audio.agreement`). Start playback at 3.5 s: equal from 3.5 s on. Inject one underrun
beyond lead: the host reports a discontinuity; samples after it may differ, the bounce does not. Export at 44.1 kHz:
not comparable sample for sample (`plugins-filmcraft/crates/export/src/audio_out.rs:66`); compare loudness only.

**F5 · A caption ripple.** Sync-locked C1 with cues A [10.000, 12.000), D [13.000, 15.000), B [20.000, 22.500),
C [30.000, 31.000) s. Ripple delete [14.000, 18.000) on V1 and A1. Expect A unchanged, D → [13.000, 14.000), B →
[16.000, 18.500), C → [26.000, 27.000) (FC rule, `plugins-filmcraft/crates/edit/src/captions.rs:332`). SRT writes
`00:00:16,000 --> 00:00:18,500` exactly. SCC at 29.97 DF: 16.000 s is frame 479.52, snapped nearest to 480,
label `00:00:16;00`, real time 16.016 s (arith); the report marks B `TimesExact` false for SCC. Derived variant: B
comes from a transcript on a clip later slipped by 0.5 s: B moves to [16.500, 19.000) after reprojection; an
adopted copy is marked out of date.

**F6 · Loudness within 0.1 LU of an independent decode.** Stereo 997 Hz sine, both channels at peak −23 dBFS, 20 s.
With BS.1770's −0.691 offset (FC source, `plugins-filmcraft/crates/audio-dsp/src/loudness.rs:33`) cancelling the
K-weighting gain near 1 kHz (FC test, `:497`), each channel's mean square is 10^(−2.3)/2 = 0.0025059 and the
reading is −0.691 + 10·log10(2 × 0.0025059 × 10^0.0691) = −23.00 LUFS (arith, ±0.03 from the K-gain tolerance in
that test). Encode to AAC and to PCM WAV. Expect the analyser's value for each delivered file within 0.1 LU of a
decode by a different decoder and meter (Tech 3341's ±0.1 LU, cited via FC's oracle test header). Poisoned writer:
the writer applies −1.0 dB after the mix tap. A pre-encode analyser reports −23.0 and passes; the required
post-write analyser reports −24.0 ± 0.1 and fails the −23 target. Cancel during analysis: no finalised file.

## 9 · What D24 must supply, register rows, investigations

**From D24 (one time map), not duplicated here.**
1. Sequence → source mapping in rational time for picture and audio sides, with speed ramps, reverse, holds and
   nesting, the same function in preview, export, audio and handles.
2. Handle availability per side in source frames, and a cut identity that survives trim, ripple and slip.
3. A rule for audio under retime: varispeed versus pitch-kept, and which sample a side reads at a fractional rate.
4. Source-time projection for derived records (transcripts, beats, cues) into any reader's time.
5. Sub-sample offsets as part of a clip's mapping, preserved across ripple.

**Register.** Assign L-012 to this chapter's class S rules with the deciding test F1 + F4 at 128/512/1,024. Add:
L-0xx "clip effect tails cut at clip end in FC and EC" (host change, F3); L-0xx "missing audio effect passes through
silently" (host change, `plugins-filmcraft/crates/render/src/mixer.rs:569`); L-0xx "an underrun resets stateful
chains" (host change, F1 underrun arm); L-0xx "no time-frequency selection" (SDK operation, C19); L-0xx "no
embedded captions" (host change, F5 demux arm). L-009 gains §5's group as its proposed remedy.

**Requested investigations.**
- **I-1 · Mix-ahead timing on a loaded Mac.** Record FC's `AudioStats` (underruns, min lead) with a synthetic
  class S load at 1%, 5% and 20% of the worker block, with and without a runner round trip per block, and measure
  the runner's p99 wake latency. Decides the interpreter threshold and whether the runner fits class S.
- **I-2 · Cost of catch-up versus reset.** Count work and audible discontinuity for a 2,048-frame skip through the
  current 3 s pre-roll path against the proposed catch-up, on the F4 programme.
- **I-3 · BS.1770-5 against -4.** Read the in-force text (the page here gave metadata only) and decide whether
  FC's meter or the fixtures change for stereo and 5.1 programmes.
