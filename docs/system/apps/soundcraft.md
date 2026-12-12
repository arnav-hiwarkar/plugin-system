# SoundCraft

12 December 2026 · Design, not yet built · App chapter under [the spine](../00-spine.md)

SoundCraft is the suite's digital audio workstation. Its references are Logic Pro and Pro Tools. This chapter says
which kinds SoundCraft hosts, gives the full audio contract that [kinds.md](../kinds.md) and the SDK will lift, and
lists exactly what the app, craft-libs and the kit must gain. Nothing here is built or measured yet. Every number
below marked *target* is a target to measure, not a result.

Paths start at `plugins-soundcraft` `6d26c3317e52` unless they name another repository. Shared contracts: [adapter.md](../adapter.md),
[document-api.md](../document-api.md), [ui.md](../ui.md), [persistence.md](../persistence.md),
[compute.md](../compute.md), [engine.md](../engine.md), [kinds.md](../kinds.md).

## 1. Snapshot

| Area | Fact | Source |
|---|---|---|
| Crates | `soundcraft` app, `soundcraft-cli`, `soundcraft-web`; engine, model, mix, dsp, playback, midi, time, automation, interchange, video, ui-egui; three native hosts `clap-host`, `vst3-host`, `au-host` | `apps/`, `crates/` |
| craft-libs pin | `33da5638d006` (craft-ui 0.1.0 on the egui 0.37.0 fork `c4550042e06a`, wgpu 30.0.1), craft-behavior, craft-audio, craft-midi, craft-time, craft-scraft-format, craft-control, craft-automation, craft-mcp-server | `Cargo.toml:14-90` |
| Audio backend | cpal fork at `46a16281`; ASIO opt-in on Windows; callbacks mark their thread as the audio thread. `soundcraft-web` uses cpal's WebAudio backend on the page's main thread; native hosts compile to stubs | `Cargo.toml:54`, `crates/playback/src/stream.rs:72,90`, `apps/soundcraft-web/src/main.rs:5` |
| Commands | 398 distinct literal command IDs (source scan, [app-seams](../research/app-seams.md)); `CommandSpec { id, label, menu, shortcut, params, enabled, run, journal, undoable, view }` | `crates/engine/src/cmd.rs:78` |
| Document model | `Session` from craft-scraft-format: tracks, sources, videos, busses, outputs, markers, groups, tempo map, edit state, `next_id` u64 counter for all IDs | `plugins-craft-libs@33da5638:crates/scraft-format/src/session.rs:348` |
| Inserts | 10 insert and 10 send slots per track; `Insert { plugin, params: BTreeMap<String,f32>, bypass, active, preset, state: Option<base64>, sample }` | `scraft-format/src/mixer.rs:6-7,434` |
| Automation | `AutomationLane { param: AutoParam, points: Vec<AutomationPoint{at,value}> }`; plugin lanes address `AutoParam::Plugin { slot: u8, param: String }` | `scraft-format/src/automation.rs:50,131,138` |
| Session format | Bare `.scraft` pretty JSON, format version 1–3, newer refused; `.scraftz` deterministic ZIP with `Audio Files/*.wav`; 256 MiB session cap; 64 MiB per base64 state blob | `scraft-format/src/session.rs:411,837`, `bundle.rs:46`, `lib.rs:44` |
| Unknown entries | Typed serde decode with no catch-all, so unknown JSON keys are dropped on re-save. `open_session_bytes` consumes referenced audio from the bundle file map and drops every other entry; the writer builds a fresh archive | `crates/engine/src/io/bundle.rs:55-96`, `scraft-format/src/bundle.rs:103-135` |
| Processor seam | `trait Plugin: Send` with `prepare(sr, max_block, channels)`, `set_offline`, `reset`, `set_param(&str, f32)`, in-place planar `process(&mut [Vec<f32>], frames)`, `latency`, `idle`, `tail_samples`, `gain_reduction_db`, `set_transport`, `note_on/off(offset)`, `midi(offset)`, `set_sample`, state and editor hooks | `crates/dsp/src/lib.rs:195-274` |
| Built-ins | 31 entries: 28 processors, 3 instruments, in a static registry | `crates/dsp/src/plugins.rs:20-52` |
| Graph | Phase 1 independent strips (audio, instrument, MIDI tracks); phase 2 auxes in dependency order; phase 3 master faders | `crates/mix/src/lib.rs:427-470,579,601` |
| Threads | The realtime callback renders every strip serially on itself; rayon runs strips in parallel only for offline renders with at least four strips; web is serial | `crates/mix/src/threads.rs:31-51` |
| Block size | Engine block bound 512 frames; each callback renders `callback_frames × speed` frames, so block length varies per callback | `crates/playback/src/lib.rs:46`, `crates/playback/src/callback.rs:674-730,811` |
| Instance lifecycle | Third-party instances are created and prepared on the control side and adopted at the next sync; built-ins are created inside `sync`, which runs in the render call | `crates/playback/src/callback.rs:1256-1297`, `crates/mix/src/strip.rs:214-229`, `crates/mix/src/lib.rs:337-414` |
| Parameters on the audio thread | Per block, per slot: lanes for the slot are collected, sorted by name and merged; `set_param(&str)` is called for each changed value at offset 0; `apply_values` reallocates when the count changes | `crates/mix/src/strip.rs:584-648` |
| Latency compensation | Per-strip insert latency summed, aligned to the slowest track, auxes and masters added; cap 2^20 samples; bypass and failure drop a slot's latency | `crates/mix/src/strip.rs:89,427-454,571-582`, `crates/mix/src/lib.rs:495-576` |
| Failure | A non-finite block is zeroed and the slot is marked failed until reset; retried once | `crates/mix/src/strip.rs:34-38,545-555` |
| Offline bounce | `RangeRender` renders the first block up to four times while latency moves, then trims the head; clip-effect tails stop at 10 s or −180 dBFS; `tail_samples` is never called | `crates/mix/src/offline.rs:45-130,172-247` |
| Meters | `MeterSnapshot` behind a `Mutex`, written with `try_lock` from the callback | `crates/playback/src/lib.rs:73,155`, `crates/playback/src/callback.rs:743-750` |
| Native formats | CLAP, VST3 and AU loaded in process (`clap:`, `vst3:`, `au:` prefixes), with editors, state and scanning; AU lacks editors, sidechain and extra buses | `crates/mix/src/instances.rs:9-13,114-126`, `crates/clap-host/src/lib.rs:1-30`, `crates/au-host/src/lib.rs:28` |
| UI | Six fixed dock panels in a closed `Panel` enum; reusable and kept plugin windows; insert and instrument menus | `crates/ui-egui/src/docking.rs:24`, `crates/ui-egui/src/plugin_windows.rs:17,77`, `crates/ui-egui/src/mix_window/plugin_menu.rs:5,45` |

Three facts drive the whole chapter. The audio thread already runs plugin code directly, serially, with no
deadline enforcement. Parameters reach processors once per block by string ID. The session format loses anything it
does not model.

## 2. Kinds hosted and slots

| Kind | Slot | Built-in site the adapter mirrors | Level | Difficulty |
|---|---|---|---|---|
| `audio.effect` | Track insert A–J | `crates/mix/src/strip.rs:427` `run_inserts` | L1 | XL. Audio thread, latency, bypass, sidechain, per-block events |
| `audio.effect` | Aux and bus insert | `crates/mix/src/lib.rs:579` `render_auxes` | L1 | L. Same path, dependency order |
| `audio.effect` | Master insert | `crates/mix/src/lib.rs:601` `render_masters` | L1 | M. Same path, latency adds to the whole mix |
| `audio.effect` | Clip effect | `crates/mix/src/clips.rs:5` `ClipFx` | L1 | M. Clip-keyed, offline 4,096-frame blocks |
| `audio.effect` | Offline selection process (AudioSuite) | `crates/engine/src/cmd/audiosuite.rs:46` | L1 | M. Same entry prepared in offline mode |
| `audio.effect` with feeds only | Analyser insert (meters, tuner, loudness) | `crates/dsp/src/meter.rs`, `crates/playback/src/lib.rs:73` | L1 | M. Lock-free feed to the UI |
| `audio.instrument` | Track instrument slot | `crates/mix/src/strip.rs:343` `render_instrument`; `Track::instrument` at `scraft-format/src/track.rs:302` | L1 | XL. Events, voices, multi-out, streaming |
| `note.effect` | New note-effect chain before the instrument | `crates/mix/src/midi.rs:32` `schedule_notes`, `crates/mix/src/live_midi.rs` | L1 | L. New slot, note ownership |
| `asset.preset` | Plugin window preset menu | `crates/ui-egui/src/panels/plugins.rs:283-314` | L0 | S |
| `asset.model`, `asset.theme`, `asset.keymap`, `asset.locale`, `asset.macro`, `asset.template` | Model store, appearance, shortcuts, language, macro list, new-session templates | `crates/ui-egui/src/theme.rs`, `shortcuts.rs`, `localization.rs` | L0 | S each |
| `command` | Menus, palette, mixer and clip context menus | `crates/engine/src/cmd.rs:78`, `crates/ui-egui/src/menus.rs:285`, `palette.rs:98`, `mix_window.rs:865` | L2 | M |
| `job` | Analysis, offline repair, stem split, batch export | `crates/engine/src/cmd/audiosuite.rs:46-191`, `crates/engine/src/io.rs:457,607` | L2 | M |
| `ui.panel` | Dock panel | `crates/ui-egui/src/docking.rs:24` | L2 | M. Closed enum today |
| `ui.inspector` | Custom editor view inside the plugin window | `crates/ui-egui/src/plugin_windows.rs:77` | L2 | M |
| `ui.param` | Custom cell for one parameter in the generic view | `crates/ui-egui/src/panels/plugins.rs:21` | L2 | S |
| `ui.overlay` | Edit window overlay | `crates/ui-egui/src/edit_window/overlay.rs:20` | L2 | M |
| `ui.lane` | Track lane in the edit window (analysis curves, clip editor) | `crates/ui-egui/src/edit_window/automation.rs` | L2 | L |
| `ui.status`, `ui.page` | Status bar item, preferences page | `crates/ui-egui/src/preferences.rs` | L2 | S |
| `tool.pointer` | Edit tool next to Selector, Grabber, Pencil | `crates/ui-egui/src/toolbar.rs:22`, `Tool` at `scraft-format/src/session.rs:86` | L2 | L |
| `hook.event`, `hook.check` | After save, before bounce, before export | `crates/engine/src/cmd/file.rs:113-131,322` | L2 | S |
| `io.importer`, `io.exporter` | File import and export menus | `crates/engine/src/cmd/file.rs:258,360`, `crates/engine/src/io.rs:259` | L2 | M |
| `element.object` (region profile) | Clip editor attached to an audio region (Melodyne class) | Clip model `scraft-format/src/clip.rs`, playback `crates/mix/src/stream.rs` | L3 | XL |

**Not hosted.** Raster, vector, mesh, material, paint, motion and expression kinds (no image or geometry document);
`table.function`; `text.checker`, `text.completion`, `doc.checker`, `cite.source` (only names and comments are
text); `geometry.snap` (sample-grid snapping stays host code); `data.connector`, `asset.source` (need `network`);
`element.field`, `element.widget`, `element.chart` (no page model); image and shader assets (no consumer);
`io.codec` (waits for a playback-grade codec contract in [compute.md](../compute.md)).

## 3. The audio contract

This is the complete contract for `audio.effect@1`, `audio.instrument@1` and `note.effect@1`. It follows CLAP
([process.h](https://github.com/free-audio/clap/blob/main/include/clap/process.h),
[events.h](https://github.com/free-audio/clap/blob/main/include/clap/events.h)): one call per block, one sorted
event list with sample offsets, note IDs, polyphonic modulation, silence masks and sleep. It departs from CLAP where
the sandbox and saved documents need it: no host calls inside `process`, plain parameter units instead of normalised
values, fixed latency per prepared generation, and separate instances for the audio side and the editor side.

### 3.1 Two sides of one entry

Every audio entry has two sides, like CLAP's main and audio threads and VST3's controller and processor
([VST3 parameters](https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical%2BDocumentation/Parameters%2BAutomation/Index.html)).

| Side | Runs in | Owns | Talks to the other side through |
|---|---|---|---|
| Processor | Compute context. One pinned instance per placement, on an audio thread | DSP state in its own linear memory | Host-owned parameter values, state patches in, feeds and state patches out |
| Editor | Session context. One session actor per plugin | Its view tree and session memory | The same host-owned values and feeds; never the processor's memory |

The host owns parameter values, persistent state bytes, presets and automation. Neither side owns another's data.

### 3.2 Description, ports and layouts

`describe()` is static and cached per package digest. The host negotiates layouts from it with no instance.

```rust
pub struct AudioDescription {
    pub ports: PortRule,
    pub feeds: &'static [FeedSpec],
    pub memory: MemorySpec,
    pub voices: Option<VoiceSpec>,
    pub render: RenderSupport,
    pub oversampling: &'static [u8],
}

pub enum Layout { Mono, Stereo, Speakers(SpeakerSet), Ambisonic { order: u8 }, Discrete(u8) }

pub enum PortRole { Main, Key, Aux }

pub struct AudioPort {
    pub id: PortId,
    pub role: PortRole,
    pub layout: Layout,
    pub optional: bool,
}

pub struct ControlPort {
    pub id: PortId,
    pub range: core::ops::RangeInclusive<f32>,
    pub bipolar: bool,
    pub per_note: bool,
}

pub struct PortConfig {
    pub inputs: &'static [AudioPort],
    pub outputs: &'static [AudioPort],
    pub notes_in: bool,
    pub notes_out: bool,
    pub controls_out: &'static [ControlPort],
}

pub enum PortRule {
    Fixed(&'static [PortConfig]),
    Matching { layouts: LayoutSet, max_channels: u8, key: Option<LayoutSet>, aux_out: u8 },
}

pub struct ResolvedPorts {
    pub inputs: PortList,
    pub outputs: PortList,
    pub notes_in: bool,
    pub notes_out: bool,
    pub controls_out: PortList,
}
```

- `SpeakerSet` names ordered speaker roles. It covers SoundCraft's `ChannelFormat` list from mono to 9.1.6, which
  is 16 channels, the engine's `MAX_CHANNELS` (`crates/mix/src/lib.rs:115`). `Ambisonic` uses ACN order and SN3D
  normalisation, orders 1–7 like the session format. Four channels never silently mean both quad and first-order
  ambisonics.
- Negotiation: the host has the slot's main format and any key or aux routing. It picks the first `PortConfig` that
  matches exactly, else applies `Matching`. No match means the binding shows "not hosted here: needs <layout>". The
  plugin never sees a layout it did not list. Chosen because CLAP's `audio-ports-config` and AU channel capabilities
  both show that static lists are enough and avoid a call per slot.
- `Key` inputs are sidechains. `Aux` outputs are extra instrument or band outputs. Optional ports may be unconnected;
  the host then marks them silent with a full constant mask.
- `notes_in` on an `audio.effect` lets an effect take notes (vocoder carriers, pitch targets, gate triggers).
- `controls_out` are modulation sources (LFO, follower, formula), a port type, not a kind. The host links them to
  parameters the user picks and applies the value at the next block, so render order never changes the result.

### 3.3 Prepare, reset and generations

```rust
pub enum RenderMode { Realtime, Offline }

pub struct Prepare {
    pub sample_rate: f64,
    pub max_frames: u32,
    pub mode: RenderMode,
    pub ports: ResolvedPorts,
    pub max_events: u32,
    pub oversampling: u8,
    pub seed: u64,
}

pub enum Tail { None, Frames(u32), Infinite }

pub struct Prepared<P> {
    pub processor: P,
    pub latency: u32,
    pub tail: Tail,
}

pub struct MemorySpec {
    pub reserve: u32,
    pub per_voice: u32,
    pub stream_slots: u16,
    pub stream_slot_frames: u32,
}
```

- `prepare` runs off the audio thread in a fresh instance and receives `Reserve`, an arena over pre-grown memory.
  It is the only time the processor may allocate; then the arena is sealed.
- A **generation** is one prepared instance with fixed sample rate, ports, mode, oversampling, latency and tail. Any
  change to those prepares a new generation off-thread. The host swaps generations at a block boundary with a 5 ms
  equal-gain crossfade for effects and a note hand-over for instruments (held notes are released in the old
  generation and re-struck in the new one only when the user changed a structural parameter while playing).
- `reset()` clears DSP state without allocation on seek, transport start and bypass release, on the audio thread.
- Blocks vary from 1 to `max_frames` (512 in SoundCraft) and never span a loop end or seek.

### 3.4 The process call

```rust
pub trait AudioEntry: Sized + 'static {
    type Params: AudioParams;
    type State: PluginState;
    type Patch: StatePatch<Self::State>;

    fn describe() -> AudioDescription;
    fn prepare(setup: &Prepare, state: &Self::State, reserve: &mut Reserve) -> Result<Prepared<Self>, PrepareError>;
    fn reset(&mut self);
    fn apply(&mut self, _patch: &Self::Patch) {}
}

pub trait AudioEffect: AudioEntry {
    fn process(&mut self, block: &mut Block<'_, Self>) -> Status;
}

pub trait AudioInstrument: AudioEntry {
    fn process(&mut self, block: &mut Block<'_, Self>) -> Status;
    fn voices(&self) -> VoiceInfo;
}

pub trait NoteEffect: AudioEntry {
    fn process(&mut self, block: &mut NoteBlock<'_, Self>) -> Status;
}

pub enum Status { Continue, ContinueIfNotQuiet, Tail(u32), Sleep }

pub enum AudioRequest { Reprepare, Reset }

impl<'a, E: AudioEntry> Block<'a, E> {
    pub fn frames(&self) -> usize;
    pub fn input(&self, port: PortId) -> Option<Bus<'_>>;
    pub fn output(&mut self, port: PortId) -> Option<BusMut<'_>>;
    pub fn events(&self) -> &[Event];
    pub fn params(&self) -> &ParamTrack<E::Params>;
    pub fn transport(&self) -> &Transport;
    pub fn emit(&mut self, event: OutEvent) -> Result<(), Full>;
    pub fn control(&mut self, port: PortId) -> Option<&mut [f32]>;
    pub fn feed(&mut self, id: FeedId) -> Option<FeedWriter<'_>>;
    pub fn publish(&mut self, patch: &E::Patch) -> Result<(), Full>;
    pub fn streams(&mut self) -> Option<Streams<'_>>;
    pub fn request(&mut self, request: AudioRequest);
}

impl Bus<'_> {
    pub fn channels(&self) -> usize;
    pub fn channel(&self, index: usize) -> &[f32];
    pub fn constant_mask(&self) -> u64;
    pub fn is_silent(&self) -> bool;
}
```

- **Buffers.** Planar `f32`, one slice per channel, `frames()` long. Inputs are read-only; outputs are separate
  slices in guest memory that the guest fills, never aliased with inputs. The SDK's `in_place()` helper copies main
  input to main output for in-place algorithms. `constant_mask` has one bit per channel set when every sample equals the first,
  as in CLAP's `clap_audio_buffer` ([audio-buffer.h](https://github.com/free-audio/clap/blob/main/include/clap/audio-buffer.h)).
  The guest sets output masks through `BusMut::set_constant`.
- **Status.** `Continue` keeps calling. `ContinueIfNotQuiet` lets the host stop after silent input and silent output.
  `Tail(n)` says n more frames ring. `Sleep` stops calls until the next event or non-silent input. These four map to
  CLAP's statuses ([process.h](https://github.com/free-audio/clap/blob/main/include/clap/process.h)). There is no error
  status: a guest that fails panics, the SDK aborts, the module traps, and the host's fault path runs (section 4.4).
- **Requests.** `Reprepare` asks for a new generation off-thread; the current one runs until the swap.

### 3.5 Events, transport and notes

```rust
pub struct Event { pub offset: u32, pub body: EventBody }

pub enum EventBody {
    NoteOn { note: NoteId, port: u8, channel: u8, key: u8, velocity: f32 },
    NoteOff { note: NoteId, velocity: f32 },
    Choke { note: NoteId },
    Expression { note: NoteId, kind: Expression, value: f32 },
    Midi { port: u8, data: [u8; 3] },
    Midi2 { port: u8, data: [u32; 4] },
    Param { param: ParamIndex, value: f32, ramp: u32 },
    Modulation { param: ParamIndex, amount: f32, ramp: u32, note: Option<NoteId> },
    Tempo { bpm: f64 },
    Signature { numerator: u8, denominator: u8 },
}

pub enum Expression { Tuning, Volume, Pan, Pressure, Brightness, Vibrato, Timbre }

pub enum OutEvent {
    NoteOn { offset: u32, note: NoteId, port: u8, channel: u8, key: u8, velocity: f32 },
    NoteOff { offset: u32, note: NoteId, velocity: f32 },
    Expression { offset: u32, note: NoteId, kind: Expression, value: f32 },
    Midi { offset: u32, port: u8, data: [u8; 3] },
    NoteEnd { offset: u32, note: NoteId },
    Gesture { param: ParamIndex, value: f32 },
}

pub struct Transport {
    pub playing: bool,
    pub recording: bool,
    pub looping: bool,
    pub position: i64,
    pub beats: f64,
    pub bpm: f64,
    pub numerator: u8,
    pub denominator: u8,
    pub bar_start_beats: f64,
    pub bar: i64,
    pub loop_beats: Option<(f64, f64)>,
    pub discontinuity: bool,
    pub timecode: Timecode,
}
```

- Events are sorted by `offset`. At equal offsets the order is: `Tempo`, `Signature`, `Param`, `Modulation`,
  `NoteOff`, `Choke`, `NoteOn`, `Expression`, `Midi`. A note's expression at its start offset therefore follows its
  `NoteOn`. The order is a rule of the wire, tested by the conformance suite.
- `NoteId` is a host-assigned `u32`, unique per track while the note sounds. It is stable through repeated pitches:
  two overlapping C4 notes have two IDs, and releasing one removes only its expression and modulation
  ([prior-art: CLAP](../research/prior-art.md)). Live MIDI and clip notes both get IDs at the strip.
- `Midi` and `Midi2` pass raw messages. The host converts MPE input to `NoteOn` plus `Expression`.
- Transport is the block-start state. A tempo change inside the block arrives as a `Tempo` event at its offset. The
  host never sends a block across a loop wrap or seek; `discontinuity` marks the first block after one.
  `timecode` carries rate, drop-frame and the session timecode origin (`timecode_start`, `session.rs:357`).
- `NoteEnd` says a voice finished, ending that note's polyphonic modulation. `Gesture` proposes a parameter change
  from inside the processor (auto-gain); the host records it as user input.

### 3.6 Parameters for audio

```rust
#[derive(AudioParams)]
pub struct EqBandParams {
    #[param(id = "gain", range = -30.0..=30.0, default = 0.0, unit = Db, smooth = 20.ms(), automate)]
    pub gain: f32,
    #[param(id = "freq", range = 10.0..=30_000.0, default = 1_000.0, taper = Log, unit = Hz, smooth = 20.ms(), modulate)]
    pub freq: f32,
    #[param(id = "q", range = 0.025..=40.0, default = 1.0, taper = Log, smooth = 20.ms(), modulate(per_note))]
    pub q: f32,
    #[param(id = "mode", choice = ["Zero latency", "Natural", "Linear"], structural)]
    pub mode: PhaseMode,
}

impl<P: AudioParams> ParamTrack<P> {
    pub fn value(&self, param: P::Id) -> f32;
    pub fn segments(&self, param: P::Id) -> Segments<'_>;
    pub fn fill(&self, param: P::Id, out: &mut [f32]);
    pub fn modulation(&self, param: P::Id, note: Option<NoteId>) -> f32;
}
```

- **Identity.** A parameter has a permanent string ID (1–64 bytes, [persistence.md](../persistence.md)). At prepare
  the host resolves IDs to a dense `ParamIndex` (u16). The audio thread never touches a string. This replaces the
  per-block name sort in `crates/mix/src/strip.rs:584-621`.
- **Units.** Values are plain units (dB, Hz, ratio, index). Automation lanes store plain values. A range change is a
  versioned migration in the entry, never a silent remap ([prior-art: VST3](../research/prior-art.md)).
- **Automation versus modulation.** Automation and user edits set the **base** value. Modulation adds an
  **offset** in plain units on top of the base, either global or per note, and is never written into the base, the
  preset or the saved document. The host clamps base plus offset to the range and shows both in the UI. This is
  CLAP's `param_value` versus `param_mod` split ([params.h](https://github.com/free-audio/clap/blob/main/include/clap/ext/params.h)).
- **Sample accuracy.** The host turns each automation lane into linear segments in sample time and sends one
  `Param` event per breakpoint inside the block with `ramp` set to the frames until the next breakpoint (capped at the
  block end; the next block continues the ramp). A user gesture becomes a `Param` event with `ramp` equal to the
  parameter's `smooth` time, so manual moves do not zipper.
- **Smoothing.** `smooth` sets the SDK smoother for non-ramped changes. `ParamTrack::fill` writes per-sample values
  for one parameter into a scratch slice, combining base ramps and modulation; `segments` lets a filter recompute
  coefficients once per segment instead of per sample.
- **Structural parameters.** `structural` parameters (phase mode, oversampling, voice count, IR choice) change
  latency, memory or ports. They are not automatable. Changing one prepares a new generation off-thread.
- **Value to text.** Formats come from the derive (unit, precision, choices) and the host formats with no call. A
  custom `format` and `parse` run on the editor side, cached per value; never on the audio thread.

### 3.7 Latency and tail

- Latency is returned by `prepare` and fixed for the generation. The host aligns dry, wet, key and parallel paths
  with it (section 4.6). A plugin that learns its latency asks for `Reprepare`; there is no mid-stream latency change.
  This replaces SoundCraft's first-block retry loop (`crates/mix/src/offline.rs:45-120`) for Craft entries.
- Latency for `Realtime` and `Offline` may differ (a higher-quality offline mode). The bounce graph is prepared with
  the offline values before the bounce starts.
- `Tail` keeps calls going after silent input, extends bounces and sizes freezes. `Infinite` (Blackhole class)
  makes the host ask for a finite end on bounce and freeze.

### 3.8 State, presets and banks

```rust
pub trait PluginState: Encode + Decode + Default + 'static {
    const VERSION: u32;
    fn migrate(from: u32, bytes: &[u8]) -> Result<Self, MigrateError>;
}

pub trait StatePatch<S>: Encode + Decode + 'static {
    fn fold(&self, state: &mut S);
}
```

- **State** is what the user made beyond parameters (zone maps, IR choice, learned curves). The host stores its bytes
  in the placement record, runs the pure `migrate` in the session context, and passes the decoded value to `prepare`.
- **Editor to processor.** The editor side edits state through a transaction. The host folds the patch into the
  stored state and either sends the patch to the processor's inbox (bounded, applied with `apply` at the start of the
  next block) or, for a structural change, prepares a new generation. The `Patch` type says which, through
  `#[patch(realtime)]` or `#[patch(reprepare)]`.
- **Processor to editor.** A processor that learns (a match curve, a captured loop) calls `publish(patch)`. The host
  drains the outbox off the audio thread, folds it into the stored state, and records one undo step when the learn
  gesture ends.
- **Presets** are `asset.preset` entries: parameter values by ID, optional state bytes, tags and a bank path (a bank
  is a folder). Applying one is one transaction. User presets go to the profile store, keyed by package and entry.

### 3.9 Instruments and voices

```rust
pub struct VoiceSpec {
    pub capacity: u16,
    pub overlapping_notes: bool,
    pub per_note_modulation: bool,
}

pub struct VoiceInfo { pub active: u16, pub capacity: u16 }
```

- The instrument owns voice allocation and stealing. The host never kills voices except through `Choke` or `reset`.
- The host keeps a fixed table (1,024 entries per track) of notes it sent and not yet ended. On stop, seek, bypass,
  removal or fault it sends `NoteOff` or `Choke` for exactly those notes, per owner, so one source's failure never
  releases another source's notes. The same table drives note effects (section 3.10).
- `per_voice × capacity` memory is reserved at prepare. Multi-out instruments declare `Aux` ports; the host routes each to an instrument-output track input
  (`Route::Instrument { track, bus }`, `scraft-format/src/mixer.rs:426`).
- Played live, an instrument adds no buffering latency; its own latency is compensated for playback only.

### 3.10 Note effects

```rust
impl<'a, E: AudioEntry> NoteBlock<'a, E> {
    pub fn frames(&self) -> usize;
    pub fn events(&self) -> &[Event];
    pub fn params(&self) -> &ParamTrack<E::Params>;
    pub fn transport(&self) -> &Transport;
    pub fn emit(&mut self, event: OutEvent) -> Result<(), Full>;
    pub fn control(&mut self, port: PortId) -> Option<&mut [f32]>;
}
```

- A note effect sees notes and transport and emits notes, with no audio. The host validates and sorts its output.
  Capacity is `max_events` (default 1,024 per block); overflow drops the newest note-ons, never a note-off.
- The host tracks every note a note effect emits. When the effect is removed, bypassed, faults or the transport
  stops, the host releases what it emitted. A remapped pitch is released at the pitch that was actually sent.
- A note effect can emit notes ahead of time only within the block. Look-ahead effects (strum over the next beat)
  declare latency like an audio effect, and the host delays the instrument path to match.

### 3.11 Bypass, oversampling, denormals, silence, render modes

- **Bypass** is host-owned and latency matched. The host keeps a dry delay line per placement equal to the declared
  latency and crossfades over 5 ms. Bypass never changes the track's latency, unlike today
  (`crates/mix/src/strip.rs:435,575`). A plugin may declare a `soft_bypass` parameter that keeps tails ringing; the
  host then shows both. Instrument bypass is silence with note release.
- **Oversampling** is inside the plugin, with the SDK's half-band samplers. `oversampling` lists the factors; the
  host shows them as a structural quality choice and may prepare a higher factor for `Offline`.
- **Denormals.** WebAssembly requires IEEE subnormals, and browsers cannot flush them. The kit saves and clears
  flush-to-zero and denormals-are-zero around every guest call on desktop, so a module computes the same bits on
  desktop and web. The SDK's guest DSP library keeps feedback paths subnormal-free, and `craft-ext test --audio` runs
  a decay-to-silence test and fails a block that costs more than 4× its median.
- **Silence.** The host skips calls while a plugin sleeps, resumes on events or sound, and passes output masks on.
- **Offline versus realtime.** `RenderMode::Offline` may be slower than realtime and may use higher quality. The same
  entry must produce the same output given the same prepare, events and inputs in both modes when its description
  says `render: RenderSupport::Identical`; otherwise the host labels the bounce "offline quality".

### 3.12 Meters and analyser data

```rust
pub enum FeedSpec {
    Meter { id: FeedId, channels: u8, kind: MeterKind },
    Spectrum { id: FeedId, bins: u16, scale: FreqScale },
    Scope { id: FeedId, frames: u16, channels: u8 },
    Values { id: FeedId, count: u16 },
}

pub enum MeterKind { Peak, Rms, GainReduction, LoudnessMomentary, LoudnessShortTerm, TruePeak, Correlation }
```

- A processor writes at most one frame per feed per block through `FeedWriter`. The host copies the frame out of
  guest memory after the call into a lock-free triple buffer, one per feed, and the UI reads the newest frame at
  display rate. Writes never wait and the UI never blocks the audio thread.
- `feed()` returns `None` when no view shows that feed, so a closed analyser does no work.
- Feeds are bounded: 4,096 values per frame, 32 KiB per instance per block. Values are clamped and non-finite values
  dropped before display.
- The generic view draws declared feeds with host widgets (`ui.meter`, `ui.spectrum`, `ui.scope` in
  [ui.md](../ui.md) §3.5). Simple meters and analysers need no custom view.

### 3.13 Clip editing (Melodyne class) and offline processing (AudioSuite class)

These are not processors. They are composites of Appendix A kinds, so the audio thread never reads random source
audio for a plugin.

```rust
pub trait ClipEditor: Sized + 'static {
    type Model: PluginState;
    type Params: Params;

    fn analyse(cx: &mut JobCx, audio: &RegionAudio) -> Result<Self::Model, JobError>;
    fn render(cx: &mut JobCx, model: &Self::Model, params: &Self::Params, audio: &RegionAudio, span: SampleSpan, out: &mut BusMut<'_>) -> Result<(), JobError>;
    fn dirty(before: &Self::Model, after: &Self::Model) -> SpanSet;
    fn view(model: &Self::Model, ui: &mut Ui, cx: &mut ViewCx<'_>);
}

pub trait OfflineProcess: Sized + 'static {
    type Params: Params;

    fn plan(selection: &AudioSelection, params: &Self::Params) -> Result<OfflinePlan, JobError>;
    fn analyse(&mut self, cx: &mut JobCx, pass: u8, input: Bus<'_>) -> Result<(), JobError>;
    fn render(&mut self, cx: &mut JobCx, input: Bus<'_>, out: &mut BusMut<'_>) -> Result<(), JobError>;
}
```

- **Clip editor.** An `element.object` on an audio region, plus a `job` and a `ui.lane`. The analysis job reads the
  region through a scoped `media.read` grant and saves the model as element state. Each edit is a transaction;
  `dirty` names changed source spans, a render job writes them into the **rendition**, and playback plays it like any
  clip. The rendition is the saved fallback. The model is keyed by source time, so splits and moves keep it.
  *Target:* edit to audible change under 50 ms for a 1 s span.
- **Offline process.** A `job` over the selected clips with granted handles. `plan` declares passes, handles, output
  length and per-clip or continuous mode, following AudioSuite's rules
  ([Pro Tools AudioSuite](https://apps.avid.com/ProToolsHelp/version2024.10/enu/Content/Pro%20Tools%20Reference%20Guide/Part8_Processing/AudioSuite_Window_Footer.htm)).
  The host stages new sources, auditions through a monitor route, then commits one undo step or discards everything.
  Any `audio.effect` is also usable here without extra code: the host renders the selection through it in `Offline`
  mode, as `audiosuite.rs` does for built-ins today.

### 3.14 What is forbidden on the audio thread, and how it is enforced

| Forbidden | Enforcement |
|---|---|
| Host calls | The SDK's `Block` type exposes no host API. The engine links processor instances with a `craft.host_call` that traps; a call faults the placement with "host call in processor" |
| Memory growth | Memory is grown to its reserve at prepare. While armed, the store limiter refuses `memory.grow`, which returns −1; the SDK allocator aborts and the module traps |
| Allocation inside the guest | The SDK allocator counts allocations while `process` runs. `craft-ext test --audio` fails on any. In production the count shows in the Plugins window as a warning |
| Unbounded time | Wall time measured around every call; epoch interruption kills a runaway (section 4.4) |
| Locks, I/O, logging in host code on that path | The kit's audio path uses atomics and single-producer single-consumer rings only; a counting allocator and a lock detector run in the kit's audio tests; SoundCraft's logger already refuses to block on a marked audio thread (`crates/mix/src/threads.rs:3-15`) |
| Non-finite output | Checked after every call; the block is replaced by the fault path |
| Reading another placement's audio | Ports carry only what the host routed; no handle to other buffers exists |

## 4. The real-time design

Wasm processors run inside the audio callback, as the spine says, not on a worker behind rings as earlier studies
proposed ([performance.md §5](../../redesign/performance.md)). A guest with no host calls, growth or locks is as
bounded as native DSP, and a worker hand-off costs a block and rules out live instruments. Only native code uses
rings (section 4.8).

### 4.1 Preparing an instance

1. Off the audio thread, the kit instantiates the module in a dedicated audio `wasmtime::Engine`: epoch
   interruption on, SIMD on, relaxed SIMD and threads off, backtraces off, `max_wasm_stack` 256 KiB, a 4 GiB
   reservation with guard pages so bounds checks compile away.
2. It grows memory to `reserve + per_voice × capacity + stream slots + kit header` and writes one byte per 4 KiB
   page, so copy-on-write and lazy pages fault now. It `mlock`s the pages when the OS limit allows and reports when
   not. Block header, events, inputs and outputs get fixed offsets for the generation.
3. `prepare` runs, then two warm-up `process` calls on silence at `max_frames`, then `reset`. The limiter is armed
   and the instance goes to the audio thread through the adopt path, keyed by placement ID and generation.

### 4.2 The call on the audio thread

Per block, per placement, the host: copies inputs into the guest's input area, writes the header (frames,
transport, masks) and the sorted events into fixed areas, saves and clears FTZ and DAZ, sets the epoch deadline,
reads the monotonic clock, calls `craft_call(entry, PROCESS, header)`, reads the clock, restores FTZ and DAZ,
validates the status and output events, checks outputs for non-finite values, copies outputs out and copies feeds
into their triple buffers. Nothing is encoded or allocated. *Target:* fixed overhead per call, excluding DSP, at most
2 µs on a 2022 laptop core.

### 4.3 Budget per block

At 48 kHz, with half of each period reserved for the device, the OS and host mixing:

| Block | Period | Graph budget (50%) | *Target* per-instance cost, EQ-class stereo | *Target* instances on one core |
|---|---|---|---|---|
| 64 | 1,333 µs | 667 µs | 2 µs fixed + 5 µs DSP = 7 µs | 95 |
| 128 | 2,667 µs | 1,333 µs | 2 µs + 10 µs = 12 µs | 110 |
| 256 | 5,333 µs | 2,667 µs | 2 µs + 20 µs = 22 µs | 120 |

At 96 kHz halve the periods. *Target:* Wasm SIMD DSP within 1.5× native, including the epoch checks, which
Wasmtime measures at about a 10% slowdown in general code ([Wasmtime interrupting](https://docs.wasmtime.dev/examples-interrupting-wasm.html)).
A heavy instrument (16 voices, 2× oversampling) is a single node of 200–500 µs at 128 frames and needs a core of its
own at 64 frames.

### 4.4 Traps, overruns and runaways

| Event | Host action | Visible |
|---|---|---|
| Trap, non-finite output, invalid status or events | Discard the block's output. Effect: ramp from the last good sample to the latency-matched dry signal over 64 samples. Instrument: ramp to silence over 64 samples and release owned notes. Mark the placement **faulted** for the session | Red badge on the insert, mixer and Plugins window with the reason; one log line written off-thread |
| Overrun (call finished but exceeded its share) | Count. Three overruns in 10 s, or one call over twice the whole graph budget, **suspends** the placement with the same bypass path | Amber badge: "too slow at 64 samples", with Retry, Larger buffer and Freeze actions |
| Runaway | An epoch ticker thread increments the audio engine's epoch every 1 ms. The deadline is `ceil(period / 1 ms) + 1` ticks, so a runaway is stopped within about two periods and becomes a trap | As trap |
| Repeated fault after Retry | Stays faulted until the session reopens | As trap |

A faulted or suspended placement is never re-enabled automatically. There is no glitch loop. The fault path keeps
the declared latency so nothing downstream shifts.

### 4.5 Many instances and many cores

- One instance per placement, pinned: it is never pooled, re-instantiated per call or shared between placements. A
  `Store` moves between real-time workers only between blocks.
- Compiled code is shared per digest. A placement costs its committed memory (1–16 MiB for typical effects) plus
  4 GiB of address space; 1,000 placements reserve 4 TiB of x86-64 Linux's 128 TiB.
- **Multi-core.** Strips render serially today because rayon's normal-priority workers caused priority inversion
  (`crates/mix/src/threads.rs:31-35`). Change C4 adds a real-time pool: N−1 workers, capped at 8, promoted through
  the macOS audio workgroup, Linux RTKit or Windows MMCSS. The callback wakes them; all take ready nodes from a
  lock-free queue (strips, then auxes as inputs complete, masters on the callback). A node unfinished at 90% of the
  deadline is late: its block takes the fault path and its result is discarded.
- Offline renders keep a separate pool at normal priority and wait without deadlines.

### 4.6 Latency compensation

The host computes delay per path, not per strip: at every join it delays each incoming edge to the latest arrival,
including key inputs, sends, aux returns and instrument aux outputs. Plugin latency is fixed per generation, so the
compensation plan is built off-thread with the generation and swapped with it. SoundCraft's 2^20-sample cap
(`crates/mix/src/strip.rs:89`) stays. Bypass and faults keep latency.

### 4.7 Web

`soundcraft-web` renders on the page's main thread through cpal's WebAudio backend. Processors there run in the
browser's WebAssembly engine, called synchronously from the render, from the same module bytes. Browsers have no
epoch interruption, so at install the kit writes a metered copy of each audio module for the web: a counter
decremented at every loop header and function entry that traps at zero, refilled per call from the block budget.
*Target:* metering costs under 15%. Moving the web mixer into an AudioWorklet is an app change outside L1.

### 4.8 Native plugins and their latency

A Craft package with `native/<target>` code runs in the kit's helper process ([native.md](../native.md)). The
callback must never wait for another process, so a native processor is an **asynchronous node**: the host writes
block N's inputs and events into a shared ring and plays the output of block N−1. It adds exactly one block of
latency (2.67 ms at 128 frames, 48 kHz), declared to compensation as queue latency. A late helper block takes the
fault path. A native node is refused on a record-armed, input-monitored track unless the user accepts the added
latency in the insert. Offline renders call the helper synchronously.

### 4.9 Existing CLAP, VST3 and AU hosting

SoundCraft's CLAP, VST3 and AU hosts stay as they are: in process, separate from Craft, outside the Plugins window
and every offer. The insert menu shows three groups side by side: **Built-in**, **Craft plugins** and
**CLAP · VST3 · AU**. All three gain latency-matched bypass, fault badges and freeze from the shared strip code (S5,
S12). Native inserts keep `Insert.plugin` with its `clap:`, `vst3:` or `au:` prefix and base64 state. Moving them
behind the kit helper is a separate owner decision; foreign hosting is a non-goal (K138 in
[requirements.md](../research/requirements.md)).

## 5. Document API

### 5.1 The audio family

SoundCraft offers the `audio` family of [document-api.md](../document-api.md) §7.7 (`regions`, `notes`, `points`,
`samples`, `region`, `notes`, `automate`, `route`) in full and adds the calls below.

| Node | Maps to | Properties a plugin reads |
|---|---|---|
| `track` | `Track` (`scraft-format/src/track.rs:274`) | kind, name, colour, channel format, playlists, instrument, mute, solo, record arm |
| `region` | `Clip` on a playlist | source, source offset, timeline span, fades, gain, envelope, stretch |
| `source` | `Source` and `SourcePool` | rate, channels, frames, media identity |
| `notes` | MIDI clip sequence | note ID, key, velocity, start, length, channel, expression lanes |
| `lane` | `AutomationLane` | target, points, enabled |
| `insert` | Placement on a slot | entry, bypass, parameters, latency, status |
| `send`, `bus` | `SendSlot`, `Bus` | target, level, pan, pre/post, format |
| `tempo`, `marker` | `TempoMap`, `MemoryLocation` | tempo segments, signatures, key signatures, markers and ranges |

```rust
impl Read<'_> {
    pub fn tracks(&self) -> Result<Page<TrackInfo>>;
    pub fn tempo(&self, span: Span) -> Result<TempoView>;
    pub fn markers(&self, span: Span) -> Result<Page<Marker>>;
    pub fn inserts(&self, track: TrackId) -> Result<Page<InsertInfo>>;
}

impl Edit<'_, '_> {
    pub fn split(&mut self, region: RegionId, at: SamplePos) -> Result<Made<RegionId>>;
    pub fn region_gain(&mut self, region: RegionId, gain: Gain, envelope: Option<&[GainPoint]>) -> Result<()>;
    pub fn rename(&mut self, node: NodeId, name: &str) -> Result<()>;
    pub fn tempo(&mut self, span: Span, segments: &[TempoSegment]) -> Result<()>;
    pub fn marker(&mut self, at: SamplePos, name: &str) -> Result<Made<MarkerId>>;
    pub fn replace_audio(&mut self, region: RegionId, staged: StagedAudio) -> Result<()>;
}
```

`samples` is a job read. `replace_audio` publishes staged media and the edit in one transaction, like `audiosuite.rs`.

### 5.2 Edits plugins most need

| Edit | Plugins | Operation | Grant |
|---|---|---|---|
| Piano-roll tools: quantise, humanise, strum, chord, arpeggiate, legato | Scaler, Captain Chords, Groove Shaper | `NotePatch { adds, removes, moves }` on selected notes, previewed as ghost notes, one undo step | `document.edit` scoped to selection |
| Region processors: denoise, align, normalise, stem split | RX, Auto-Align Post, VocAlign, Stem Splitter | `OfflineProcess` job, then `replace_audio` or new regions | `media.read` on chosen clips, `document.edit` |
| Gain riding and automation passes | WaveRider, Vocal Rider, LM-Correct | `automate` over the selected span, staged and published once | `document.edit` on armed lanes |
| Batch renaming | Clip and track renamers | `rename` over a selection | `document.edit` |
| Markers from analysis | Beat and cue detectors, Smart Tempo class | `marker`, `tempo` | `document.edit` |
| Stem export | Delivery tools | App command `file.bounce_stems` with typed arguments | Exporter permission via the command's flags |

### 5.3 App commands

398 literal command IDs exist. The 275 declared through `cmd!` group by prefix as: `edit` 63, `track` 40, `view` 30,
`clip` 21, `mix` 20, `event` 19, `setup` 14, `file` 14, `transport` 13, `session` 11, `options` 7, `automation` 6,
`midi` 5, `markers` 4, `engine` 4, `video` 2, others 3. `CommandSpec` gains `expose: Exposure` (`Never`, `Read`,
`Edit`; change S17). First wave: the `edit`, `clip`, `event`, `track`, `mix`, `markers`, `automation` and `midi`
commands, about 180, plus `file.bounce_mix` and `file.bounce_stems` as exporters. Bindings are generated from
`command_specs`, with `params` text turned into a typed schema. Processors reach no commands.

## 6. UI integration

| Surface | Where | Design |
|---|---|---|
| Plugin window | `plugin_windows.rs:77` `show_plugin_window` with reusable and kept roles | Hosts the kit view: generic parameter view first, then the entry's `ui.inspector` view if it has one, then declared feeds. Keeps both roles, focus return and keyboard navigation. Binds to placement ID plus generation so a reused window never sends edits to a new slot |
| Generic parameter view | `panels/plugins.rs:21` | Replaced by the kit's generated view ([ui.md](../ui.md) §2): groups, pages, base and modulated values, automation lane button, preset menu |
| Inline device view | New, in the mixer strip next to `mix_window.rs:774` `fader_and_meter` | A compact 2-row view per insert: up to four parameters chosen by the entry (`#[param(inline)]`) and one declared meter. Host widgets only |
| Custom views | `ui.inspector` and `ui.param` | Canvas display lists for EQ curves, envelopes, XY pads, keyboards and zone maps; shader canvas for spectrograms. Pointer drags edit drafts locally and commit one transaction on release |
| Meters | `mix_window.rs:774`, plugin window | Declared feeds read from triple buffers at 60 Hz. The callback's `try_lock` meter path (`callback.rs:743`) becomes a triple buffer too (change S14) |
| Piano roll and score | `panels/midi_editor.rs`, `panels/score_editor.rs` | `command` entries appear in a Tools menu of the MIDI editor with a parameter dialog and ghost-note preview |
| Edit window | `edit_window/overlay.rs:20`, `edit_window/automation.rs` | `ui.overlay` for analysis marks; `ui.lane` for clip editors and analysis curves under a track |
| Dock | `docking.rs:24` | `Panel` gains `Plugin(PanelKey)`; the Clips panel and the MIDI editor's tool strip are extension points; the Clips list is replaceable |
| Never replaceable | — | Plugins window, consent sheets, routing, record arm, bypass, fault badges, save prompts |

## 7. Persistence

- **Where records live.** Session format 4 adds `placement: Option<StoredPlacement>` to `Insert`
  (`scraft-format/src/mixer.rs:434`), `note_fx: Vec<StoredPlacement>` to `Track` and `attachments` to `Clip`.
  `StoredPlacement` is the framed record of [persistence.md](../persistence.md) §2, in JSON as `{ id, bypass,
  record_version, payload }` with base64 canonical bytes. `Insert.plugin` holds `craft:<package>/<entry>`.
- **Version.** `minimum_version` (`session.rs:795`) returns 4 when any Craft record exists, so version-3 builds refuse
  the file instead of dropping data. Sessions without Craft content keep their current minimum.
- **Large state.** Records up to 1 MiB stay inline. Larger state and renditions go into bundle entries
  `Plugins/<sha256>.bin`, referenced by digest. `open_session_bytes` (`crates/engine/src/io/bundle.rs:55`) moves every
  `Plugins/` entry from the leftover file map into a new `Session::plugin_blobs` store instead of dropping it, and
  `write_bundle` writes them back. A bare `.scraft` keeps them inline under the existing 64 MiB per-blob and 256 MiB
  session caps; a larger session must be saved as a bundle.
- **Unknown records.** Records of a kind or version this build does not know are kept as bytes and written back
  unchanged. Unknown session keys cannot reach an older build, because it refuses the newer format version.
- **Automation.** `AutoParam` gains `Placement { placement: PlacementId, param: ParamId }`. Lanes follow the
  instance through slot moves; a replaced instance does not inherit the old lane. The slot-based variant stays for
  built-ins and native formats.
- **Fallback.** Freeze (`track.freeze`, `cmd/track.rs:92`) and commit (`cmd/track.rs:99`) write the frozen audio as
  the placement's rendition with its coverage interval and inputs digest. With the package missing, the mixer plays
  the rendition if present, labelled stale when the inputs digest differs; otherwise the kind's fallback from
  [persistence.md](../persistence.md) §4 applies: silence on affected outputs for effects and instruments, with a
  one-click user bypass for an intentional dry route.
- **Sample-accurate recall.** A placement reopens with the same parameters by ID, state bytes, seed and prepare
  inputs. *Target:* two bounces of one session at one block size are bit-identical on desktop and web. Autosave
  (`crates/engine/src/autosave.rs:25`) uses the same writer and missing-placement policy.

## 8. Required changes

Sizes: S under 200 lines, M under 800, L under 2,500, XL more. Kit changes are owned by the kit chapters and listed
because SoundCraft depends on them.

### 8.1 Kit

| # | Change | Where | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| K1 | Audio wire types: layouts, ports, events, transport, status, tail, feeds, memory spec | `craft-plugin-wire` | M | Every audio entry | Round-trip and ordering property tests over random event lists |
| K2 | SDK traits of section 3, `AudioParams` derive, guest DSP library (smoothers, biquads, FFT, half-band oversamplers, delay lines), counting allocator | `craft-plugin`, new `craft-plugin-dsp` | L | Authoring | `craft-ext test --audio` fails a fixture that allocates in `process` |
| K3 | Audio runtime: dedicated Wasmtime engine, pre-grow, pre-touch, `mlock`, warm-up, armed limiter, epoch ticker, FTZ guard, fixed-offset block areas, trap capture | `craft-plugin-engine` | L | Running guests on the audio thread | Counting global allocator and lock detector report zero over 10⁶ calls including forced traps and memory-grow attempts |
| K4 | Audio driver: generations, automation-to-ramp scheduler, note ownership table, fault and suspend policy, dry delay and declick, sleep, feeds to triple buffers, state inbox and outbox | `craft-plugin-host` | L | L1 in any audio app | Reblocking test: the same timeline at 1, 7, 64 and 512-frame blocks gives identical output for a ramp-sensitive fixture |
| K5 | Web metering transform and synchronous browser bridge | `craft-plugin-engine` | M | Web audio | An infinite-loop fixture traps within one block in Chromium and Firefox |
| K6 | Adapter traits for audio slots and the audio conformance suite | `craft-plugin-adapter` | M | Small adapters | Suite runs against SoundCraft and a fake host |
| K7 | Fake audio host, golden-audio compare, `craft-ext bench --audio` reporting µs per block at 64/128/256 | `craft-plugin-test`, `craft-ext` | M | Author and CI checks | Bench output matches a calibrated fixture within 10% |
| K8 | Clip editor composite driver: analysis job, dirty-span renders, rendition segments | `craft-plugin-host` | L | Melodyne-class editors | Edit one note's pitch and verify only the dirty span re-renders |
| K9 | Sample streaming service: disk workers, host-side rings, per-block copy into guest stream slots | `craft-plugin-host` | L | Kontakt-class instruments | 200 voices streaming at 64 frames with no late slot on an SSD |

### 8.2 craft-libs

| # | Change | Where | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| C1 | Session version 4: `Insert.placement`, `Track.note_fx`, `Clip.attachments`, minimum-version rule | `crates/scraft-format/src/{mixer,track,clip,session}.rs` | M | Saving Craft placements | v3 reader refuses a v4 file; v4 round-trips records byte for byte |
| C2 | `AutoParam::Placement` lanes | `crates/scraft-format/src/automation.rs:50` | S | Automation that follows instances | Move an insert from slot B to E; its lane follows |
| C3 | Bundle keeps `Plugins/` entries; `plugin_blobs` store; shared opaque record frame from [persistence.md](../persistence.md) | `crates/scraft-format/src/bundle.rs:46-135`, `crates/format`, `crates/document-bundle` | M | Large state, renditions | Open and save a bundle with an unknown `Plugins/x.bin`; it survives |
| C4 | `craft-audio-rt`: real-time worker pool with OS priority and workgroups, lock-free node queue, SPSC rings, triple buffers, counting test allocator | New crate | M | Multi-core RT for SoundCraft and LoopCraft | 8 tracks × 10 inserts at 64 frames: p99.9 cycle under budget, zero xruns over 10 minutes on the reference machines |
| C5 | Foreign panel key and placeholder in dock reconciliation | `crates/ui-panels`, `crates/behavior` ([ui.md](../ui.md)) | M | Plugin dock panels | Relaunch without the package keeps the panel position as a placeholder |

### 8.3 SoundCraft

| # | Change | Files | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| S1 | `crates/plugin-adapter`: offer, slot registration, binding of kit audio driver to strips | New crate, `crates/mix/src/instances.rs` | M | All Craft kinds | Offer JSON lists the slots of section 2; conformance suite passes |
| S2 | Port-and-event processing seam beside `Plugin::process`: `process_ports(&mut PortBuffers, &EventList)` with a default built from the old calls, used by built-ins, CLAP, VST3, AU and Craft | `crates/dsp/src/lib.rs:195-274`, `crates/mix/src/strip.rs:343-454` | M | Sidechain, multi-out, timed events for every format | Built-in renders are sample-identical before and after |
| S3 | Sample-accurate automation with dense parameter indices; lanes resolved off-thread per generation; no per-block sort or `vec!` | `crates/mix/src/strip.rs:584-648`, `crates/mix/src/automation.rs` | M | Ramps, modulation | A 0→1 ramp over 10,000 samples matches the lane at every sample across block sizes |
| S4 | All instance creation off the audio thread, keyed by placement ID and generation; `sync` only installs | `crates/mix/src/strip.rs:214-229`, `crates/mix/src/lib.rs:227-414`, `crates/playback/src/callback.rs:1256-1297` | M | Allocation-free render | Counting allocator: zero allocations on the audio thread while adding and removing 50 inserts during playback |
| S5 | Latency-matched bypass, dry delay, declick, fault and suspend states with UI badges | `crates/mix/src/strip.rs:427-555`, `crates/ui-egui/src/mix_window.rs` | M | Safe failure for every format | Toggle bypass on a 1,000-sample-latency insert; parallel click stays aligned within one sample |
| S6 | Sidechain key routing: key source per insert from a send or bus, cycle check, compensation of the key path | `crates/mix/src/routing.rs`, `crates/mix/src/send_automation.rs`, `crates/mix/src/lib.rs:495-576`, C1 | L | Keyed dynamics, ducking, vocoders | Kick-keyed compressor reduces gain at kick onsets ±1 sample; deleting the key shows an unresolved route |
| S7 | Instrument aux outputs rendered and routed through `Route::Instrument` | `crates/mix/src/lib.rs`, `crates/mix/src/strip.rs:343` | M | Multi-out drums and samplers | 8-output drum fixture lands on 8 tracks aligned with the main output |
| S8 | Note-effect chain before the instrument, note ownership through `live_midi.rs`, guaranteed releases | `crates/mix/src/midi.rs:32`, `crates/mix/src/live_midi.rs`, C1 | L | Arpeggiators, chord tools, scripters | No stuck note after stop, seek, overflow, bypass or a forced trap, with sustain held |
| S9 | Note IDs and per-note expression in MIDI clips and live input (MPE) | `crates/midi`, `crates/mix/src/live_midi.rs`, C1 | L | MPE instruments, per-note modulation | Two overlapping equal pitches; releasing one keeps the other's bend |
| S10 | Modulation links from control outputs to parameters, global and per note | `crates/mix/src/strip.rs`, C1, plugin window | L | LFO and envelope tools, modulator effects | LFO at 1 Hz on a filter cutoff matches a reference shifted one block, in any track order; base value unchanged in the saved file |
| S11 | Real-time multi-core render with `craft-audio-rt`; late-node fault | `crates/mix/src/threads.rs:31-51`, `crates/mix/src/lib.rs:427-470` | L | Many instances | C4's test plus: a deliberately slow node faults alone and the rest stays clean |
| S12 | Tails and sleep: use `Tail` for stop, bounce, freeze and clip effects; skip sleeping placements | `crates/mix/src/offline.rs:45-247`, `crates/mix/src/strip.rs` | M | Reverbs and delays in bounces | A 4 s reverb tail is fully in the bounce; an infinite tail asks for an end |
| S13 | Offline parity: bounce, stems, freeze, commit and AudioSuite prepare Craft placements in `Offline` mode and refuse silent degradation | `crates/engine/src/cmd/file.rs:113-354`, `cmd/track.rs:92-100`, `cmd/audiosuite.rs:46` | M | Delivery | Bounce with a faulted placement stops with a named error unless the user approves |
| S14 | Lock-free meters and feed delivery | `crates/playback/src/callback.rs:743-750`, `crates/playback/src/lib.rs:73-155` | M | Analysers, meters at 60 Hz | UI thread holding the meter view for 100 ms causes no callback delay and no lost peak |
| S15 | Persistence wiring: write and read placements, blob store, autosave, missing placeholders, state capture from host-owned bytes | `crates/engine/src/io.rs:733-953`, `io/bundle.rs`, `io/session.rs`, `autosave.rs`, `cmd/plugin_state.rs` | M | Save and reopen | Session with a missing package reopens, shows the placeholder, saves, and keeps record bytes |
| S16 | UI: Craft group in insert and instrument menus, plugin window hosting kit views, inline device view, Plugins window entry, `Panel::Plugin` | `mix_window/plugin_menu.rs:5,45`, `plugin_windows.rs:77`, `panels/plugins.rs`, `docking.rs:24`, `menus.rs` | L | L1 and L2 UI | Keyboard-only: insert, edit, bypass and remove a Craft effect; focus returns to the insert |
| S17 | Command exposure flags and typed bindings; document API audio family | `crates/engine/src/cmd.rs:78`, adapter | M | L2 commands, tools, jobs | A piano-roll `command` quantises a selection in one undo step; an unexposed command is refused |
| S18 | Clip attachments: rendition playback, attachment follows split, move and copy, clip editor lane | `crates/mix/src/stream.rs`, `crates/mix/src/clips.rs`, `edit_window/`, C1 | L | Melodyne-class editing | Split a tuned clip; both halves keep the edit; reopen without the plugin and hear the rendition |
| S19 | Web: call processors from the WebAudio render with metered modules | `apps/soundcraft-web`, `crates/playback` web path | M | Web L1 | Gain and EQ fixtures play in the browser with output equal to desktop |
| S20 | Streaming integration with the source cache for instrument stream slots | `crates/mix/src/stream.rs`, K9 | M | Large sample libraries | Same as K9 inside SoundCraft with 100 tracks playing |

Order: S4, S2, S3, S5 first (they fix today's audio-thread allocation and give every format sample-accurate,
latency-safe processing), then S1, S15, S16 for L1, then S6–S14 for the full audio contract, then S17 and S18.

## 9. Reference plugins

Level means the adapter level at which the product's core function is buildable. "L1" assumes the L1 changes of
section 8; custom editor visuals arrive with L2. Licensing: no network in v1, so online activation is unavailable; an
offline licence file picked by the user works.

| Reference | Kinds | Code | Special needs | Level |
|---|---|---|---|---|
| FabFilter Pro-Q 4 (SC038) | `audio.effect` + `ui.inspector` | Wasm | Spectrum feed, linear-phase latency as structural parameter, dynamic bands, key input, spectrum of other instances | L1; cross-instance spectra need a host analysis bus |
| FabFilter Pro-L 2 (SC039) | `audio.effect` | Wasm | Look-ahead latency, 4–32× oversampling, true-peak and loudness feeds | L1 |
| FabFilter Pro-C 3 (SC040) | `audio.effect` | Wasm | Key input, gain-reduction feed, look-ahead | L1 |
| FabFilter Saturn 2 (SC042) | `audio.effect` | Wasm | Internal modulation, multiband, oversampling | L1 |
| Valhalla VintageVerb (SC068) | `audio.effect` | Wasm | Long tails | L1 |
| Valhalla Supermassive (SC069) | `audio.effect` | Wasm | Effectively infinite tails | L1 |
| Eventide Blackhole (SC070) | `audio.effect` | Wasm | Infinite tail, freeze | L1 |
| Soundtoys EchoBoy (SC066) | `audio.effect` | Wasm | Tempo sync, saturation, tails | L1 |
| Soundtoys Decapitator (SC067) | `audio.effect` | Wasm | Oversampling | L1 |
| Soundtoys Crystallizer (PT082) | `audio.effect` | Wasm | Granular pitch delay, tempo sync | L1 |
| Waves CLA-76 (SC073) | `audio.effect` | Wasm | Modelled dynamics | L1 |
| Waves StudioRack (SC072) | — | — | Hosts other vendors' plugins in a chain | Blocked: plugin-hosting-plugin; a host rack of Craft entries is the alternative |
| iZotope RX 12 (SC048) | `job` (offline) + `audio.effect` + `ui.lane` | Wasm, native for large models | Spectral editor, model assets, selection handles, preview before commit | L2 |
| iZotope Ozone 12 (SC045) | `audio.effect` modules + `job` assistant | Wasm | Analysis job sets parameters, reference track file, loudness feeds | L2 |
| iZotope Neutron 5 (SC046) | `audio.effect` + `job` | Wasm | Cross-instance unmasking needs a host analysis bus | L2 |
| Celemony Melodyne (SC064) | `element.object` + `job` + `ui.lane` | Wasm | Note model per clip, polyphonic analysis, rendition playback | L3 |
| Antares AutoTune Pro 11 (SC065) | `audio.effect` (live) + clip editor (graph mode) | Wasm | Low latency, note input for targets | L1 live; L3 graph mode |
| Synchro Arts VocAlign 7 (SC097) | `job` | Wasm | Guide and dub regions, time map, staged replace | L2 |
| Xfer Serum 2 (SC060) | `audio.instrument` + `ui.inspector` | Wasm | Wavetables from user files, per-note modulation, 16+ voices, oversampled oscillators | L1 |
| Vital (SC063) | `audio.instrument` | Wasm | Same class as Serum, text-to-wavetable is a session job | L1 |
| Native Instruments Massive X (SC052) | `audio.instrument` | Wasm | Heavy voice DSP | L1 |
| Native Instruments Kontakt 8 (SC050) | `audio.instrument` + `ui.inspector` | Wasm; native for libraries over ~3 GiB resident | Disk streaming, multi-GB libraries via picked folders, multi-out, embedded scripting | L1 with K9; large libraries need the native tier or memory64 |
| Spectrasonics Omnisphere 2 (SC054) | `audio.instrument` | Wasm or native | Large library streaming, arpeggiator inside | L1 with K9 |
| Spectrasonics Keyscape (reference class of SC054) | `audio.instrument` | Native | Very large multisample sets | L1 with K9 and native tier |
| Toontrack Superior Drummer 3 (SC077) | `audio.instrument` + `ui.panel` | Native for library size | 16+ outputs, bleed mixing, groove library drag to timeline | L1 with S7, K9; groove drag at L2 |
| Neural DSP Archetype Gojira X (SC098) | `audio.effect` | Wasm | Neural amp models, cab IRs, low latency | L1 |
| Native Instruments Guitar Rig 7 (SC053) | `audio.effect` | Wasm | Internal rack, neural models | L1 |
| Logic Space Designer class (SC008) / Audio Ease Altiverb 8 (PT047) | `audio.effect` | Wasm | Partitioned convolution, IRs from package or picked files, surround | L1 |
| Voxengo SPAN (SC092) | `audio.effect` feeds only | Wasm | Spectrum feed, host widget | L1 |
| Youlean Loudness Meter 2 (SC091) | `audio.effect` feeds only + report export | Wasm | Loudness history, report file via `files` | L1; report export at L2 |
| NUGEN VisLM (SC090) | `audio.effect` feeds only | Wasm | Loudness to delivery specs, surround | L1 |
| oeksound soothe3 (SC085) | `audio.effect` | Wasm | Spectral dynamics, key input, latency | L1 |
| Pro Tools AudioSuite class: Avid Time Shift (PT011) | `job` | Wasm | Offline, handles, exact output length | L2 |
| iZotope Dialogue Match (PT002) | `job` + `audio.effect` | Wasm | Learned profile from a reference clip | L2 |
| Sound Radix Auto-Align Post 2 (PT001) | `job` | Wasm | Moving delay map between guide and target | L2 |
| Accentize dxRevive Pro (PT016) | `audio.effect` | Native or large Wasm kernel | Real-time neural restoration | L1; budget unproven in Wasm |
| Dolby Atmos Music Panner (PT030) | `audio.effect` with control outputs | Wasm | Object position stream to the host renderer | L1 with an object metadata port |
| Quiet Art WaveRider (PT007) | `audio.effect` + `command` | Wasm | Writes automation passes | L2 |
| Xfer Cthulhu (SC062) | `note.effect` | Wasm | Chord memory, arpeggiator, tempo sync | L1 with S8 |
| Logic Scripter class (SC021) | `note.effect` | Wasm with an interpreter inside | User scripts under the block budget | L1 with S8 |

**Counts for every row** (same rules; Host means a host feature, not a plugin):

| Inventory | L0 | L1 | L2 | L3 | Blocked | Host |
|---|---|---|---|---|---|---|
| Logic (SC001–SC100) | 0 | 67 | 18 | 3 | 6 (SC035, SC036, SC072, SC083, SC087, SC089) | 6 (SC019, SC020, SC032, SC033, SC034, SC037) |
| Pro Tools (PT001–PT100) | 0 | 80 | 14 | 2 | 4 (PT026, PT049, PT071, PT076) | 0 |

Blocked reasons: device control (`devices` ships after the core: SC035, PT071), network or local services (SC036,
SC083, PT026, PT049, PT076), plugins that host other vendors' plugins (SC072, SC087, SC089).

## 10. The first five plugins to prove

1. **Gain** (any layout to 16 channels, one ramped parameter). The same bytes run in SoundCraft inserts and clip
   effects, LoopCraft inserts and FilmCraft clip audio. Proves the runtime, the call-overhead budget, ramps across
   block sizes, save and reopen, and the missing-package fallback.
2. **Parametric EQ** (8 bands, spectrum feed, linear-phase mode). Proves feeds to host widgets, a generation swap
   while playing, compensation of parallel paths and latency-matched bypass.
3. **Keyed compressor** (key input, gain-reduction meter, look-ahead). Proves sidechain routing, key compensation,
   unresolved routes and the inline device view.
4. **Poly synth package**: a 16-voice synth with per-note expression and polyphonic filter modulation, plus an
   arpeggiator `note.effect`. Proves note IDs, voices, note ownership and release on fault, live playing with no
   added latency, and two kinds in one package.
5. **Convolution reverb** with an impulse response from a picked file. Proves the `files` grant on the editor side,
   off-thread rebuilds, a large reserve, tails in bounce and freeze, and the rendition fallback.

Next after these: a streaming sampler for K9, then a clip pitch editor for K8.

## 11. Risks and open questions

| # | Risk | Measurement that settles it |
|---|---|---|
| 1 | Wasm call overhead plus epoch checks exceed the 2 µs and 1.5× targets | `craft-ext bench --audio` on gain, EQ and synth fixtures at 64/128/256 frames against native builds of the same code, on x86-64 and ARM64 |
| 2 | Wasmtime's trap path allocates on the audio thread | Counting allocator over 10,000 forced traps; if it allocates, the fault path still runs once per placement per session, and the kit carries an upstream fix |
| 3 | Page faults after prepare (copy-on-write, `mlock` limits) cause first-block spikes | Minor-fault counters and callback time while adding 100 inserts during playback, with and without `mlock` |
| 4 | Many instances: 4 GiB reservations and per-store state cost too much | RSS, commit and instantiate time for 1,000 EQ placements; fall back to smaller guards with explicit bounds checks if needed |
| 5 | Real-time pool wake-up latency differs by OS and breaks 64-frame operation | p99.9 cycle time and xruns for 8 tracks × 10 inserts at 64 frames for 10 minutes on macOS, Windows and Linux |
| 6 | Web main-thread rendering glitches under UI load | Glitch count during a scripted UI stress on the web build; decides when the AudioWorklet move happens |
| 7 | Sample libraries larger than memory32 allows per instance | A 10 GB streaming fixture: resident preload per instance versus the 4 GiB limit; decides memory64 or native tier |
| 8 | Clip-editor renditions are too slow to feel live | Job turnaround from a pitch drag to audible change on a 1 s span; target under 50 ms |

## Spine change requests

1. §3 shapes table names `midi.effect`; Appendix A names `note.effect`. Use `note.effect` in both.
2. §4 compute context: audio processors are one pinned instance per placement with their DSP state in their own
   memory, not a pool of interchangeable instances. The host owns and checkpoints persistent state, not DSP state.
3. §4 runtimes: on the web, audio processors run synchronously in the thread that renders audio, not in a worker,
   and runaway protection there comes from an install-time metered module.
4. §4 budget: for audio, a budget is a per-block deadline with an overrun count and a suspend policy; only a runaway
   is interrupted mid-call.
5. §5 host services: audio processors cannot call host services, so FFT, resampling and oversampling reach them as a
   guest library linked into the module. Say so.
6. Appendix A: name two composite profiles in [kinds.md](../kinds.md): the `audio.region` profile of
   `element.object` (clip editor: element + job + `ui.lane`) and the audio-render profile of `job` (offline selection
   process). No new kinds.
7. Appendix A: control outputs (modulation sources) and note ports are port types on processor kinds, not kinds.
8. §4 runtimes: a native audio processor is an asynchronous node with exactly one block of added latency, because the
   callback never waits on another process.
