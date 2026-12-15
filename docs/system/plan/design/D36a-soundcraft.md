# D36a · Portability probe: SoundCraft

> **Integrator note (Fable, 15 December 2026).** Task SUP-A (Opus 5.5 High, Mac), written 07:34 UTC. Independent probe
> of the shared contract against SoundCraft `5497ed5a0b3b`. Checked on receipt: no private paths, line lengths, links.
> Spot check by Fable: the callback renders the next block itself (`plugins-
> soundcraft/crates/playback/src/callback.rs:672`); and 705,600,000 ticks per second is not a whole multiple of
> 384,000 or 768,000 (arithmetic). The probe did not see the common-foundation draft (D35), by design. **Delivered,
> not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task SUP-A · pin `plugins-soundcraft` 5497ed5a0b3b (clean), its craft-libs pin abe14c962806
(read from the `plugins-craft-libs` mirror with lazy fetch off), comparison FilmCraft 9a5b06ca4b9f, design docs at
`plugins-home` 931edee. **Independent probe, not reviewed; source reading and arithmetic only.** Nothing was built
or run. Every number is marked *arith* (computed here) or *est* (estimate). "Contract" means D04 r2 plus the
working drafts it leans on (D13a, D19, D13b, D22). Where the audio chapters (sdk.md §5.9, kinds.md §2.5,
adapter.md §2.5 and §5.9) say more, that is noted, but D04 r2 is what would be frozen.

Citations: `plugins-soundcraft/<path>:<line>` (shortened to `<path>:<line>`), `craft-libs@abe14c96:<path>:<line>`,
`plugins-home@931edee:<path>`, `plugins-filmcraft/<path>:<line>`. Section 6 is inferred from source, not run.

## 0. Verdict

1. D04 r2 has two request kinds, render and change. Sound needs a third: a **prepared, pinned, stateful stream**,
   admitted once and run as hundreds to thousands of blocks a second. Nothing in D04 §1 can run per block.
2. The runtime placement in D04 §4 and D13b (one runner process, "one Call per frame per worker", 1 ms epoch tick,
   500 ms cancel grace) cannot serve SoundCraft's callback, which renders every strip serially on one thread.
3. D04 §2's consumer census has **no audio row at all**, not even for FilmCraft, a primary editor with a mixer.
4. Change requests, commands, Jobs, permissions and placement states port almost unchanged. SoundCraft's
   one-`Arc<Session>`-per-command model is a direct fit for D04's change request.
5. A gain-and-filter effect first fails at **hear** (arming against the mixer, LIMITS L-012). A raster-era command
   or importer first fails at **place** (closed command and panel registries), which is adapter work only.

## 1. The editor at the pin

### 1.1 Document model (craft-libs `scraft-format`)

- **Session**: `format_version`, `sample_rate`, `bit_depth`, `frame_rate`, `timecode_start`, `tempo`, tracks,
  sources, videos, busses, outputs, markers, groups, `edit`, `next_id`, `midi_originals`; `pool` and `folder`
  are not saved (`craft-libs@abe14c96:crates/scraft-format/src/session.rs:348`). Reads versions 1–3 and writes
  the lowest version the content needs (`…/session.rs:411`, `:794`).
- **Track**: kind, format, `playlists` (takes) with `active_playlist`, `mixer`, `automation`, `frozen: bool`,
  `instrument: Option<Insert>`, `ticks_timebase` (`…/track.rs:242`, `:274`, `:292`, `:302`, `:305`).
- **Clip**: `start` and `length` in samples; `content` is Audio {source, offset}, Midi {sequence} or Video;
  `gain_db`, `gain_env`, fades, `stretch` (`…/clip.rs:85`, `:97`, `:110`).
- **Mixer**: 10 insert and 10 send slots; `Route::{Main, Bus, Hardware, Instrument}`; VCA; surround pan;
  automation mode (`…/mixer.rs:6-7`, `:413`, `:506`).
- **Insert**: `plugin: String` (built-in id, or a `clap:`, `vst3:` or `au:` id), `params: BTreeMap<String,f32>`,
  `bypass`, `active`, `preset`, `state: Option<base64>` capped at 64 MiB, `sample` (`…/mixer.rs:434-453`,
  `…/b64.rs:6`).
- **Automation**: `AutomationLane { param, points: Vec<{at: Samples, value: f32}>, enabled }`; plugin lanes are
  `AutoParam::Plugin { slot: u8, param: String }` (`…/automation.rs:50`, `:131`, `:138`).
- **Time**: `Samples = i64` at the session rate; `SampleRate` accepts 8–768 kHz, eight "common" rates up to
  384 kHz; 960 ticks per quarter; step tempo events `{ tick, bpm }` and meter events
  (`craft-libs@abe14c96:crates/time/src/soundcraft/mod.rs:20`, `:45-53`; `…/tempo.rs:6-13`, `:44`).
- **Clip effects** are not in the clip record: one EQ and one compressor per clip, configured from string keys in
  `edit.values` such as `clip_fx.<clip>.eq.<param>` (`crates/mix/src/clips.rs:3-27`).
- **Sources** are decoded and resampled to the session rate at open (`crates/engine/src/io/session.rs:96-99`).

### 1.2 Engine path, end to end (live)

1. The UI thread owns a `Player`. Each edit sends a whole `Arc<Session>` snapshot, plus foreign instances prepared
   on the UI thread (`crates/playback/src/lib.rs:471-480`, `crates/playback/src/callback.rs:1256`).
2. The cpal callback marks its thread as the audio thread (`crates/playback/src/stream.rs:72`). It reads the
   transport speed, clamped to 0.1–4× (`callback.rs:416-418`), computes `step = session rate / device rate ×
   speed` (`callback.rs:431-433`) and a quantum `ceil(device frames × step)` clamped to 1–512
   (`callback.rs:836`; `BLOCK` at `crates/playback/src/lib.rs:46`).
3. `render_next` shortens the quantum at a loop or range end, pops live input and MIDI, and calls
   `MixEngine::render` (`callback.rs:674-730`).
4. `begin_block` silences instruments on a position jump and keeps effect state (`crates/mix/src/lib.rs:488-518`).
   `ensure_synced` then calls `sync`, which **creates built-in instances on the calling thread**, the audio thread
   during playback (`lib.rs:346-424`, `crates/mix/src/strip.rs:219-239`).
5. Phase 1 renders independent strips serially on the audio thread; rayon runs them in parallel only off it and
   with at least four strips (`crates/mix/src/threads.rs:37-47`). Per strip: clips with clip gain, fades and clip
   effects, trim, `run_inserts`, pre-fader copy, fader and mute automation (`strip.rs:528-568`).
6. `run_inserts`, per active, unbypassed, unfailed slot: `apply_params` at the block start position,
   `set_transport`, in-place `process(&mut [Vec<f32>], frames)`, `contain_failure`, latency summed
   (`strip.rs:432-465`).
7. Delay compensation aligns strips to the slowest. Then auxes run in dependency order, then master faders, then
   the metronome and output, with non-finite samples zeroed (`lib.rs:520-588`, `:590`, `:612`, `:647-669`).
8. The callback linearly interpolates the rendered block into the device buffer at `step` (`callback.rs:838-866`).
   A panic in the fill is caught, playback stops and the block is zeroed (`callback.rs:124-131`). Meters go
   through a `Mutex` with `try_lock` (`crates/playback/src/lib.rs:155`, `callback.rs:743-750`).
9. A session at another sample rate replaces the whole `MixEngine` inside the callback (`callback.rs:332-336`).

### 1.3 Offline and other outputs

- **Bounce**: `Bounce::new` builds a `RangeRender` with fixed **1,024-frame** blocks, writes `<name>.part` and
  renames; 4-hour limit (`crates/engine/src/io.rs:407-460`, `:641`). `RangeRender` uses a fresh engine with
  `set_offline(true)`, re-renders the first block up to four times while a plugin's latency moves, then trims the
  head by the mix latency (`crates/mix/src/offline.rs:46`, `:67-140`). No tail is rendered past the range end.
- **Stems**: one full bounce per audio, instrument or MIDI track, made by soloing it in a session copy
  (`io.rs:674-697`, solo at `:691`).
- **Destructive prints**: consolidate and clip-gain render use `render_clips` (clips and clip effects, **no
  inserts**); `track.commit` uses `render_track_pre_fader`, inserts included (`crates/engine/src/io/render.rs:24`,
  `:67`, `:97-123`). Transient, strip-silence and audio-to-MIDI scans also read `render_clips`
  (`crates/engine/src/io/strip.rs:20`, `crates/engine/src/cmd/audio_midi.rs:29`).
- **Offline clip processing** (`audiosuite.process`) runs built-ins only and refuses hosted plugins
  (`crates/engine/src/cmd/audiosuite.rs:46-70`). Its tail helper is the only caller of `tail_samples`
  (`crates/dsp/src/offline.rs:806-809`).
- **Freeze is a flag only**: `track.freeze` sets `frozen` (`crates/engine/src/cmd/track.rs:92-97`) and nothing in
  the mix reads it. No video-with-audio export exists at the pin.

### 1.4 Plugins, parameters, latency, undo, save, commands

- **Processor seam**: `trait Plugin: Send` with `prepare(sr, max_block, ch)`, `set_offline`, `reset`,
  `set_param(&str, f32)`, `process`, `latency`, `idle`, `tail_samples`, transport, MIDI 1.0 note calls, state and
  editor hooks (`crates/dsp/src/lib.rs:195-271`). 31 built-ins sit in a static table
  (`crates/dsp/src/plugins.rs:20-52`).
- **Foreign hosts**: three in-process hosts behind id prefixes (`crates/mix/src/instances.rs:9-13`), prepared on
  the UI thread and adopted at the next sync (`lib.rs:235-245`). Not read further (clean room).
- **Parameters**: block-start values only. Each block the slot's lanes are collected, sorted by name and merged,
  and `set_param` is called on change (`strip.rs:609-660`). Track volume, trim and VCA are evaluated per sample
  (`strip.rs:467-505`). Transport is computed once per block (`crates/mix/src/automation.rs:5-24`).
- **Latency**: reported latency summed per strip, capped at 2^20 samples. Bypass and failure remove a slot's
  latency at once (`strip.rs:93`, `:440`, `:458`). A non-finite block is **zeroed** (silence, not dry) and the
  slot stays out until reset, retried once (`strip.rs:570-580`, `lib.rs:280-300`).
- **Missing plugin**: an unknown id makes no instance, so the slot passes audio dry with zero latency and no notice
  in playback (`strip.rs:219-239`, `instances.rs:84`). Only the plugin window says "not installed"
  (`crates/ui-egui/src/plugin_windows.rs:281`).
- **Undo**: every undoable command pushes the previous `Arc<Session>`; 200 steps; gestures merge by key
  (`crates/engine/src/lib.rs:348`, `:608`, `:628-697`, `:701-720`). Parameter drags use `execute_merged`
  (`crates/ui-egui/src/panels/plugins.rs:199-203`). Plugin state enters through `mix.insert_state`, which is
  **not undoable and not journaled** (`crates/engine/src/cmd/plugin_state.rs:12-21`).
- **Save and recovery**: typed serde with no catch-all. A bundle open keeps only referenced audio
  (`crates/engine/src/io/bundle.rs:55-96`). Autosave writes the session snapshot on its own thread, at most once
  a second (`crates/engine/src/autosave.rs:21`, `:30-35`).
- **Commands**: a static table of `CommandSpec { id: &'static str, …, run: fn(&mut Engine,&Value), journal,
  undoable, view }` (`crates/engine/src/cmd.rs:73-91`, `:124-130`). Menus, shortcuts, CLI, control channel and
  MCP dispatch the same ids (`crates/automation/src/lib.rs:1-12`). My scan finds 277 distinct `cmd!` ids in the
  engine (*arith*, a different method from the chapter's 398). There is no scripting or other extension path.
- **UI**: a closed six-member `Panel` enum (`crates/ui-egui/src/docking.rs:24-31`).
- **Packaging**: the macOS entitlements already grant `disable-library-validation` and
  **`allow-unsigned-executable-memory`**, both justified by foreign plugins (`packaging/macos/entitlements.plist:11`,
  `:16`). D04 §4's observation that no editor carries a code-generation exception does not hold for SoundCraft.

### 1.5 FilmCraft's mixer, for "the same package"

Pull-based: any range in any order. Graph state is cached per structure and keyed by the next sample. Any other
request builds a **fresh chain with pre-roll**, so several chains can exist for one placement. Effect parameters
update on an **absolute 64-sample grid** (256 for clip effects); lanes are evaluated per sample, at content time
after upstream latency (`plugins-filmcraft/crates/render/src/mixer.rs:13-24`, `:62`;
`plugins-filmcraft/crates/render/src/audio_fx.rs:1-8`, `:357-400`).

## 2. The earlier host chapter, claim by claim

Source: `plugins-home@931edee:docs/system/apps/soundcraft.md`, revision 2, written at 6d26c3317e52. Design
proposals in sections 3–5 and 8–12 are not source claims; only their source citations are checked.

| § | Claim | Status |
|---|---|---|
| 1 | Three apps, eleven crates, three foreign hosts | Still true |
| 1 | craft-libs pin 33da5638d006 | Changed: abe14c962806 |
| 1 | cpal fork 46a16281; callbacks mark the audio thread | Still true (`stream.rs:72`, `:90`) |
| 1 | Web: WebAudio on the page's main thread | WebAudio true; main thread not checked |
| 1 | 398 command ids; `CommandSpec` fields | Fields true (`cmd.rs:79-91`); count not reproduced |
| 1 | `Session`, `Insert`, lane types; format v1–3; size caps | Still true at the new pin (§1.1) |
| 1 | Unknown keys dropped; bundle open drops other entries | Still true (`io/bundle.rs:55-96`) |
| 1 | `trait Plugin` and its methods | Still true (`dsp/src/lib.rs:195-271`) |
| 1 | 31 built-ins: 28 processors, 3 instruments | Still true |
| 1 | Three-phase graph at `lib.rs:427-470`, `:579`, `:601` | Changed lines: `:436-474`, `:590`, `:612` |
| 1 | Serial on the callback; rayon offline with ≥ 4 strips | Still true (`threads.rs:37-47`) |
| 1 | Quantum formula, clamp 1–512, loop shortening | Still true (`callback.rs:674-708`, `:836`) |
| 1 | Foreign instances adopted; built-ins made in `sync` | Still true |
| 1 | Lanes sorted by name per block; `set_param` at offset 0 | Still true (`strip.rs:609-660`) |
| 1 | Latency cap 2^20, dropped on bypass or failure; NaN zeroed | Still true, lines moved |
| 1 | First block retried 4×; clip tails 10 s or −180 dBFS | Still true (`offline.rs:46`, `:172-183`) |
| 1 | "`tail_samples` is never called" | Changed: called at `dsp/src/offline.rs:809`, not in bounce |
| 1 | Meters behind a `Mutex`, `try_lock` from the callback | Still true |
| 1 | Foreign formats by prefix; AU lacks editors and buses | Prefixes true; AU limits not checked (clean room) |
| 1 | Six dock panels; window roles; menus at `:5`, `:45` | True, but `plugin_menu.rs:45` is blank: not found |
| 2 | Sites `strip.rs:427`, `lib.rs:579`, `:601`, `strip.rs:343` | Changed: `:432`, `:590`, `:612`, `:348` |
| 2 | `clips.rs:5`, `audiosuite.rs:46`, `track.rs:302`, `midi.rs:32` | Still true |
| 2 | Preset menu at `panels/plugins.rs:283-314` | Not found there; presets apply at `:337-362` |
| 2 | `theme.rs:491`, `mix_window.rs:865`, `overlay.rs:20` sites | Not found as described |
| 2 | `Tool` at `session.rs:86` | Changed: `session.rs:74` |
| 2 | Hooks at `cmd/file.rs:113-131`; import at `io.rs:259` | File true; `io.rs:258` |
| 3.5 | `recording` flag at `dsp/lib.rs:176`, `strip.rs:507` | Flag true; call moved to `strip.rs:532` |
| 4.3 | 96 kHz at 2× on 64 frames at 48 kHz: quantum 256 | True (*arith*: ceil(64 × 2 × 2)) |
| 6 | Fader and meter at `mix_window.rs:774` | Changed: `mix_window.rs:799` |
| 7 | Missing placements use matching frozen audio | Premise not found: freeze stores no audio |
| 8 S13 | Freeze and commit at `cmd/track.rs:92-100` | Lines true; freeze is only a flag |

## 3. Contract areas against this host

Classes: **S** shared as is · **P** shared through a profile · **A** adapter work · **N** native change ·
**X** not applicable · **C** cannot host. Line counts are *est*, handwritten non-test Rust. For S the quoted
contract text already fits; for P the quoted text is what blocks.

1. **Entry kinds: audio effect, instrument, note effect** · P. Blocker, D04 §1: "A **render request** asks a pure
   node for pixels or samples." Audio is a pinned stateful instance (sdk §5.9, D9). The profile defines a stream
   request: prepare, arm, per-block process, reset, latency and tail.
2. **Entry kinds: command, panel, Job, importer, exporter** · S. D04 §1: "A **change request** lets a session
   entry propose an edit."
3. **Reads: own input bus per block** · P. Blocker, D13a: `Sample::{LocalFrame, SourceOrdinal}`, `Picture`,
   `Grid`, `Region`, `PlaneSet`. The profile needs a sample span on a named clock, a stage (pre-insert,
   post-insert, pre-fader) and a channel set.
4. **Reads: key input from another track** · N. No key routing exists; only internal detector filters
   (`crates/dsp/src/plugins/dynamics.rs:58`). Needs a key route, a cycle check and key-path compensation in
   `crates/mix`.
5. **Reads: clip samples for an analysis Job** · P. D13a `SourceTime(t)` nearly fits, but its support is
   `Picture` or `Bracket`. The profile needs `Samples { source, range, rate }`; since sources are resampled at
   open, the stamp must name the decode rate.
6. **Results: a processed block** · P. Blocker, D04 §1 Check: "coverage of every requested tile". The profile
   checks frames written, channels, finiteness and status.
7. **Results: one edit** · S. D04 §1: "A published change is one host transaction and one undo step."
8. **Results: analysis that outlives a request** · S. D19 §2:
   `SourceStampInput { rendition: Hash, source_range: SourceRange, time_map: TimeMap }`.
9. **Time** · P. Blocker, D13a: projection "to 705,600,000 ticks/s". It divides 44.1 to 352.8 kHz but not 384 or
   768 kHz, which `SampleRate` accepts (*arith*: 705,600,000 / 384,000 = 1,837.5). The profile adds the session
   rate as an exact clock and a musical clock (ticks and a step tempo map).
10. **Sample formats and layouts** · P. Blocker: D04 §3 and D13a speak of RGBA16F/32F planes, and "layout" means
    colour layout. The profile needs planar f32, up to 16 channels in speaker order, and ambisonics
    (`crates/mix/src/lib.rs:114-117`). The in-place `Vec<Vec<f32>>` needs a copy adapter (A, ~120).
11. **Placement identity** · N. D19 §2: "The durable address is (native document identity space, frame.id)."
    Inserts are addressed by (track, slot 0–9) and lanes by slot letter, so a move breaks lanes. Needs
    `Insert.placement` and `AutoParam::Placement` in craft-libs.
12. **Placement states** · S. D04 §1: "A state belongs to **occurrence × evaluation generation × route**."
    Monitor and bounce are separate routes.
13. **Parameters and automation** · N. Block-start values, string-sorted lanes and once-per-block transport
    (`strip.rs:609-660`). Needs dense indices, sample-accurate events on an absolute grid, and content-time
    evaluation after upstream latency.
14. **Undo** · S. Same text as item 7; `Engine::execute` already makes one `Arc` snapshot per command. Gap:
    instance state stays outside undo (failure F6).
15. **Save and recovery** · N. Typed decode drops unknown keys, a bundle drops unknown entries, autosave carries no
    blobs. Needs format v4 with a framed placement and a blob store (D19 §4, "Two distinct older readers").
16. **Consumer: live monitor and input monitoring** · C, cause: runtime placement and real-time scheduling. D13b
    §0: "one Call per frame per worker"; no contract text admits a guest call inside a device callback
    (LIMITS L-012).
17. **Consumers: bounce mix, bus, stems, commit** · P. Blocker, D04 §2: "A consumer is any code path that shows,
    samples or writes a **picture**." The profile gives each audio consumer a disposition; all four are drivers.
18. **Consumers: consolidate, clip-gain render, analysis scans** · S. D04 §2: "**source scope** (works on the
    source by definition and never shows occurrence effects)". `render_clips` excludes inserts.
19. **Consumer: selected tracks as a new session** · S. D04 §2: "Selection project · Native subset · Carries the
    placement records and their blobs."
20. **Consumer: waveform overviews** · S. The source-scope text of item 18 fits; peaks are per source.
21. **Consumers: meters and analyser feeds** · A. Replace the `Mutex` snapshot with lock-free declared feeds
    (~150).
22. **Consumer: video export with audio** · X. No such route at the pin.
23. **UI and tools** · N. A closed `Panel` enum (`docking.rs:24`) and plugin windows keyed by slot. Needs
    `Panel::Plugin` and placement-keyed windows (plus A, ~400).
24. **Jobs** · S. D04 §1: "A private Job choice has its own review generation and is revalidated at adoption."
    Offline clip processing already replaces a clip in one step.
25. **Permissions** · S. D13b §4.2: "none (own inputs, own UI, own settings) | Keep | The default; most effects
    need nothing else".
26. **Runtime placement** · C, cause: a process boundary per block. D04 §4: "one call per frame per worker
    carrying a tile list"; D13b §3: "epoch deadline, 1 ms tick" is longer than a 32-frame period (§4.1).
27. **Memory and admission** · P. Blocker, D04 §3: "A Processor defaults to 128 MiB. A span is at most 64 MiB."
    704 resident pinned instances at that default need 88 GiB (§4.1). The profile admits a declared maximum per
    instance at arm and keeps it resident.
28. **Receipts** · S. D19 §3: "Record the selected implementation, kernel revision, dependency versions and
    actual input identities on the execution receipt." Bounce wiring is A (~120).

**Counts:** S 11 · P 8 · A 1 · N 5 · X 1 · C 2, over 28 items; the two C items share one cause. Adapter lines
named inside P and N items are totalled in section 8.

**Pixel-shaped text in D04 r2 and its drafts:** "pure node" (§1); output demand "(region, scale, quality,
layout)" (§1); planning and resolving per request (§1, Declare and Resolve); "coverage of every requested tile"
(§1, Check); a consumer defined as a picture, and an all-raster census (§2); frame-sized memory and the
128 MiB and 64 MiB defaults (§3); "one call per frame per worker carrying a tile list" (§4); D13a's `Picture`,
`Grid`, `Region`, `PlaneSet` and its tick grid; D19's `raster.node@1`, `SpatialTangents` and coverage fallbacks.

## 4. The real-time question

### 4.1 Deadline per block (*arith*: frames ÷ rate, in ms)

Rates and buffers are SoundCraft's standard lists (`crates/playback/src/devices.rs:10-12`).

| Device frames | 44.1 kHz | 48 kHz | 96 kHz | 192 kHz | Quanta per callback, rates equal |
|---:|---:|---:|---:|---:|---|
| 32 | 0.726 | 0.667 | 0.333 | 0.167 | 1 × 32 |
| 64 | 1.451 | 1.333 | 0.667 | 0.333 | 1 × 64 |
| 128 | 2.902 | 2.667 | 1.333 | 0.667 | 1 × 128 |
| 256 | 5.805 | 5.333 | 2.667 | 1.333 | 1 × 256 |
| 512 | 11.610 | 10.667 | 5.333 | 2.667 | 1 × 512 |
| 1,024 | 23.220 | 21.333 | 10.667 | 5.333 | 2 × 512 |

Edge cases (*arith*):

- At 4× speed, 64 frames at 48 kHz give a 256-frame quantum in 1.333 ms: 5.2 µs per session frame. At 0.1× the
  same callback renders 7 frames.
- A 44.1 kHz session on a 48 kHz device at 256 frames renders 236-frame quanta (ceil(256 × 0.91875)); the bounce
  renders 1,024. A loop end can force a 1-frame quantum.
- The budget is shared, because every strip renders serially on the callback thread. 64 tracks × 3 guest inserts
  = 192 calls; in a 2.667 ms period that leaves 13.9 µs per call before any host work.
- One process hop per call, at the 40 µs that `plugins-home@931edee:docs/system/needs/audio-proof.md` quotes from
  an outside source (not measured here), totals 7.68 ms: 2.9 periods.
- The sdk's `audio.stop` (the longer of 2 periods and 20 ms) at 64 frames and 48 kHz lets a runaway take 20 ms,
  15 device periods. D13b's 1 ms epoch tick is 1.5× a 32-frame period at 48 kHz.
- Memory: 64 tracks × 10 inserts + 64 instruments = 704 placements. At D04's 128 MiB default: 90,112 MiB,
  88 GiB. At one 64 KiB Wasm page each: 44 MiB. Per call, a stereo 512-frame block is 4 KiB in and 4 KiB out.

### 4.2 What may run where

- **On the audio thread**: guest `process`, `reset` and `restate` of an armed, pre-grown unit, in process, with
  no host calls; one atomic generation compare per block as the publish check.
- **Never on the audio thread**: instantiation, compilation, `prepare`, memory growth, state decode, presets;
  D04's Declare, Resolve and Admit; lane resolution and string lookups; retirement and drop. Today built-ins are
  created there (`strip.rs:219-239`) and lanes are resolved there per block (`strip.rs:609-660`).
- **Graph builder, at arm and on structural change**: planning, admission, dense parameter maps, latency and tail.
- **Elsewhere**: drops in a retire bin drained by the UI thread, as `take_retired` does (`lib.rs:247-252`);
  another process only behind one declared block of latency; the offline worker runs the same entry.

### 4.3 What the contract must say

- **State across blocks.** One instance per placement, route and generation. Signal state lives across blocks and
  is never checkpointed. A discontinuity (seek, loop wrap, scrub, start) marks a reset before the next block.
  SoundCraft resets nothing on a loop wrap today (`lib.rs:488-518`).
- **Tails.** Declared at prepare. Bounce, stems and commit render the range plus the tail. `Tail::Infinite` needs
  an explicit end. Today no bounce renders a tail.
- **Reported latency.** Fixed at prepare. A change is a new generation adopted at a block boundary with a planned
  realignment, never a mid-play jump. Today bypass changes latency at once (`strip.rs:440`).
- **Sample-accurate automation.** Parameter events at offsets on an **absolute grid that does not depend on how a
  consumer cuts blocks**, as FilmCraft already does (`mixer.rs:13-15`, `:62`), evaluated at content time after
  upstream latency.
- **Bypass.** Host-owned, with a latency-matched dry path; a failure substitutes the same dry path. Today a
  failure gives silence (`strip.rs:570-580`).
- **Identical samples in playback and bounce.** For the same engine and inputs, the mix output before device
  conversion must be equal. This needs the absolute grid; outputs independent of block size, tested across splits
  of 1, 7, 64, 512 and 1,024 frames; a realtime or offline flag that cannot change output unless an offline
  quality is declared as a different request; and resets at the same samples.

## 5. One unchanged plugin, walked twice

### 5.1 A gain-and-filter effect (`audio.effect@1`: two parameters, no state, no latency, short tail)

"The same package" means the same digest, entry id, `Params` schema and `Audio` trait in both editors. The
**instance model** differs. FilmCraft runs it pull-based: possibly several chains per placement, a fresh chain
with pre-roll for any non-sequential request, parameters on a 64-sample absolute grid. SoundCraft runs one pinned
instance per insert, push-based, with parameters at each variable block start. The package survives both only if
the contract allows several instances per placement and requires settling within the declared tail (pre-roll).
sdk §5.9's "one instance pinned to its placement" (D9) does not describe FilmCraft as built.

1. **Install, place** · The kit runs no code, but there is no Plugins window entry, and `mix.insert` refuses an
   unknown id through `plugin_info` (`crates/engine/src/cmd/mix.rs:462`). Adapter: L0 mount, kit prefix, lookup.
2. **Hear · first failure.** Either `sync` instantiates the unit on the audio thread, or it is prepared on the UI
   thread like a foreign plugin (`instances.rs:9-13`) and then needs a guest call per block. D04 r2 has no
   per-block request, and D13b puts guest code in a runner process. This is LIMITS L-012, "Arm against the mixer".
3. **Automate** · Lanes such as `plugin:a:gain` work at block starts; they follow the slot letter, not the
   placement. Works with loss.
4. **Save** · Only `Insert { plugin, params, state }`; no framed record or digest pin. Needs format v4.
5. **Reopen** · Without the package the slot plays dry with no notice in playback. Silent loss.
6. **Bounce** · A fresh offline engine with 1,024-frame blocks; a runner call per block fits offline. Works, but
   differs from playback (§4.3).
7. **Disable** · No host state; the slot falls back to dry without a badge. Needs placement states (item 12).
8. **Upgrade** · A new id string makes a new instance; parameters carry over by name; no migration. D19 §3 upgrade
   has no host side.

### 5.2 A raster-era plugin with no pixels: a marker-and-notes CSV importer (`io.importer@1`) with a command

1. **Install** · No code runs. Fine.
2. **Place · first failure.** Commands live in a static table of `&'static str` ids and plain `fn` pointers
   (`cmd.rs:73-91`, `:124-130`). There is no plugin menu group and no dynamic panel. Needs one dispatcher command
   and a menu group (adapter). A panel version fails here too, on the closed `Panel` enum (`docking.rs:24-31`).
3. **Run** · Capture maps to the current `Arc<Session>`; the transaction maps to one `execute` and one undo step
   (`crates/engine/src/lib.rs:628-697`). A direct fit for D04 §1.
4. **Document reads** · Layers and compositions do not exist. Markers, selection, timecode, frame rate and names
   map (`session.rs:348`). Needs a document-API profile, not a contract change.
5. **Save, reopen, disable, upgrade, bounce** · The edit is native data; disabling removes only the menu entry.

## 6. Combined-feature failures

Each feature works alone at the pin. Each pair below gives a wrong result. Inferred from source, not run.

- **F1 · Tempo change × stateful tempo-synced effect.** A step tempo change falls inside a block. `transport_at`
  runs once per block (`automation.rs:5-24`), so a synced delay keeps the old tempo until the next block start,
  and block starts differ between playback (≤ 512, variable) and bounce (1,024). *Wrong:* the echo lands on
  different samples in playback and bounce, with up to 1,023 samples (21.3 ms at 48 kHz, *arith*) at the old tempo.
- **F2 · Clip gain envelope × insert latency.** A clip gain envelope ducks a word at content time, correctly. A
  lookahead insert reports L = 2,048. Track volume automation is applied at the block position after the inserts
  (`strip.rs:467-505`), so it acts on audio from position − L. *Wrong:* the volume ride lands 42.7 ms early
  (*arith*) against the clip-gain ride on the same word. Insert automation is shifted by upstream latency the
  same way.
- **F3 · Frozen track × missing plugin.** The user freezes a track with a plugin, then opens the session where the
  plugin is not installed. Freeze is only a flag (`cmd/track.rs:92-97`); a missing id makes no instance
  (`strip.rs:219-239`). *Wrong:* the track plays and bounces dry with zero latency, which realigns every other
  track. There is no frozen audio to fall back to, and nothing is shown.
- **F4 · Sample-rate conversion × block-size-dependent effect.** A 44.1 kHz session on a 48 kHz device at 256
  frames renders 236-frame quanta and interpolates to the device (`callback.rs:836`, `:838-866`); the bounce
  renders 1,024-frame blocks at 44.1 kHz. *Wrong:* an effect whose detector or spectral frame follows the call
  size sounds different from its bounce. Even a block-invariant effect can only match before device conversion.
- **F5 · Key input from another track × stems bounce.** Track B's compressor is keyed from kick track A (through
  the planned key route). Stems bounce solos each track in a copy (`io.rs:691`), which mutes A. Bounces also run
  A and B as independent phase-1 strips in parallel (`threads.rs:37-47`). *Wrong:* the B stem has no ducking,
  though the mix bounce does, so stems do not sum to the mix. A key read across phase-1 strips is either a block
  late or depends on order.
- **F6 · Undo × parameter gesture and plugin state change.** A drag on an insert merges into one undo step. The
  state read during it joins the gesture (`crates/ui-egui/src/app/plugins.rs:50-57`), but `mix.insert_state` is
  not undoable (`plugin_state.rs:12-21`). Undo restores the old snapshot. *Wrong:* parameters revert in the live
  instance, but its internal state does not, because instances are rebuilt only on an id or channel change
  (`lib.rs:378`). Playback keeps the new state; a bounce or a reopen rebuilds from the old stored state.
- **F7 · Loop playback × reverb tail.** The loop wraps from end to start; `begin_block` silences instruments but
  keeps effect state (`lib.rs:488-518`). *Wrong:* the second pass starts with the tail of the loop end, and a
  bounce of the same range starts clean.
- **F8 · Bypass automation × delay compensation.** Bypassing a 1,000-sample insert removes its latency at once
  (`strip.rs:440`), and every other strip's alignment delay moves its read offset in that block. *Wrong:* every
  other track jumps by 1,000 samples (20.8 ms at 48 kHz, *arith*), a click or repeat across the whole mix.
- **F9 · Plugin failure × latency.** An insert emits NaN. The block is zeroed and the slot leaves the chain
  (`strip.rs:570-580`), dropping its latency. *Wrong:* the track goes silent instead of dry, and the whole mix
  realigns as in F8.

## 7. What the core must not absorb, and what it lacks

### 7.1 Must not absorb

- **Device deadlines, callback rules, `audio.stop`.** Only live audio has a hard period; a raster preview drops
  frames instead. Home: the audio runtime profile and the audio adapter.
- **Note events, note ids, per-note expression, raw MIDI.** Only audio kinds consume them. Home: the audio kinds'
  wire (sdk §5.9).
- **Musical time, tempo and meter maps.** One clock among several; the video editors have none. Home: a named
  clock that the host profile offers.
- **Delay compensation and mixer topology (sends, buses, auxes, VCA, solo).** Host topology, and FilmCraft and
  SoundCraft already differ. Home: each host's mixer; the core carries only reported latency.
- **Speaker sets, ambisonics, fold-down matrices.** A layout profile, as colour spaces are for pixels. Home: the
  audio sample-format profile.
- **Stream slots and sample pages.** Only samplers need them. Home: `streaming@1`.
- **Automation modes (read, touch, latch, write).** Recording behaviour of a host UI. Home: the host UI.
- **Device access, foreign plugin formats and their entitlements.** Host-owned or outside the kit; `devices`
  stays reserved. Home: the host (foreign hosts to be removed, chapter §4.9).
- **Dither, loudness and true peak at delivery.** Writer policy. Home: exporters.

### 7.2 What sound shows the core lacks (general, not audio-specific)

1. **A stateful request class**: prepared once, run in sequence, reset on discontinuity. Recursive video denoisers
   and particle effects need the same.
2. **Invariance to how a consumer cuts a request**: blocks for audio, tiles and bands for pixels.
3. **Content-time parameters under latency**: any node with lookahead or delay shifts its parameter clock.
4. **Admit once, run many**: arm-time admission for continuous consumers.
5. **Identity independent of slot position**: SoundCraft addresses inserts and lanes by position.
6. **A substitute disposition** for a consumer that can neither stop nor show a stale result (a live monitor):
   aligned dry or silence, with the state shown.
7. **A census that includes each primary editor's sound**: FilmCraft's mixer and audio export are missing from
   D04 §2.
8. **A time grid that divides every rate a host accepts**, or a declared refusal of the rest.
9. **Instance state outside undo**: the contract must say how a live instance follows an undo of saved state.

## 8. Adapter patch outline

In dependency order. Sizes are *est*, handwritten non-test Rust lines.

1. **Format v4** (N, craft-libs, ~300). `Insert.placement` frame and an id from `next_id`;
   `AutoParam::Placement`; minimum-version rule; blob entries kept in bundles. Files:
   `craft-libs: crates/scraft-format/src/{mixer,automation,session,bundle}.rs`. Failing check first: a v3 reader
   refuses a v4 file, and v4 round-trips an unknown frame byte for byte.
2. **No instance creation in the callback** (N, ~220). `sync` only installs prepared units; a rate change builds
   the new engine off-thread. Files: `crates/mix/src/{lib,strip}.rs`, `crates/playback/src/callback.rs:332`.
   Check: a counting allocator sees zero allocations on the audio thread while 50 inserts come and go.
3. **Parameters on an absolute grid** (N, ~380). Dense indices; events on a 64-sample absolute grid; lanes resolved
   per generation; content-time evaluation after upstream latency for inserts and fader. Files:
   `crates/mix/src/{strip,automation}.rs`. Check: a 0→1 ramp matches at every sample across splits of 1, 7, 64,
   512 and 1,024; the F2 fixture aligns within one sample.
4. **Latency-matched bypass and failure** (N, ~180). Files: `crates/mix/src/strip.rs:432-580`,
   `crates/mix/src/lib.rs:520-588`. Check: F8 and F9 fixtures keep other tracks aligned; a failed track plays dry.
5. **Kit unit behind a `craft:` prefix** (A, ~650). Implements the existing `Plugin` trait, prepared off-thread
   like foreign instances; `AudioHost` config, ports, transport, reset on discontinuity. Files: new
   `crates/plugin-adapter`, `crates/mix/src/instances.rs`. Check: conformance against the reference
   gain-and-filter; a loop wrap resets (F7).
6. **Offline parity** (N, ~220). Bounce, stems and commit render range plus tail; stems keep key sources audible;
   playback and bounce share one grid. Files: `crates/mix/src/offline.rs`, `crates/engine/src/io.rs:407-697`,
   `crates/engine/src/io/render.rs`. Check: a playback capture before device conversion equals the bounce; a 4 s
   tail reaches the file.
7. **Persistence wiring** (A, ~330). Placements written and read; bundle and autosave blobs; missing-placement
   state and badge. Files: `crates/engine/src/io/{session,bundle}.rs`, `crates/engine/src/autosave.rs`,
   `crates/engine/src/cmd/plugin_state.rs`. Check: F3 shows a state, keeps the record and stops affected delivery.
8. **Commands and UI** (A ~450 + N ~150). One `plugin.run` dispatcher, a plugin menu group, `Panel::Plugin`, a
   placement-keyed plugin window, the kit parameter view. Files: `crates/engine/src/cmd.rs`,
   `crates/ui-egui/src/{docking,plugin_windows,menus}.rs`, `crates/ui-egui/src/panels/plugins.rs`. Check: the
   §5.2 importer runs from a menu as one undo step; a panel survives relaunch without its package.
9. **Lock-free meters and feeds** (A, ~150). Files: `crates/playback/src/lib.rs:155`, `callback.rs:743`. Check:
   the UI holding the meter view for 100 ms causes no callback wait.
10. **Receipts for bounce and stems** (A, ~120). Digest, range, rate, bit depth, dither, placements and
    generations. File: `crates/engine/src/io.rs`. Check: the receipt names every placement that reached the file.

**Totals (*est*):** adapter about 1,700 lines (patches 5, 7, 9, 10 and the adapter half of 8), inside
`adapter.lines` (2,500). Native SoundCraft about 1,150 (patches 2, 3, 4, 6 and the native half of 8). craft-libs
about 300. Key routing (item 4 of section 3) is excluded: about 400 more native lines with its own cycle and
compensation tests.

**Live insertion stays blocked** after all ten patches until the contract names one of two placements: an
in-process guarded engine on the callback, or a helper with one declared block of latency. Either needs a stop
finer than one period. SoundCraft already ships `allow-unsigned-executable-memory`
(`packaging/macos/entitlements.plist:16`), so D04 §4 option (a) costs it no new exception today. Removing the
foreign hosts would remove that entitlement's stated reason.

## 9. Three contract changes to demand before a freeze

1. **Add a stream request class to D04 §1.** Prepared and admitted at arm; pinned and stateful; reset on
   discontinuity; latency and tail fixed at prepare; a one-compare publish check per block; output independent of
   how a consumer cuts blocks. Stop defining render as "a pure node". Say whether an entry may be instantiated
   more than once per placement and with what pre-roll, because FilmCraft does exactly that.
2. **Name live-audio runtime placement in D04 §4 and D13b.** Choose in-process guarded execution on the callback,
   or a helper with one declared block of latency that the callback never waits on. Set a stop at a fraction of
   a period, not a 1 ms tick or 20 ms. Size memory admission per declared instance, not by the 128 MiB default.
3. **Extend the census, identity and time to sound.** Add audio consumer rows for FilmCraft and SoundCraft, with
   driver, source scope, refuse and a new substitute disposition. Address placements and lanes by placement id,
   not slot position. Evaluate parameters at content time on an absolute grid. Use a time grid that divides every
   accepted rate, or refuse the others by name.
