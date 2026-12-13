# SoundCraft

Revision 2 · 12 December 2026 · D9–D10, D14, D51, D56–D69, D76, D78, D85–D86, D94–D95, D99, D102, D105–110 and D115–121.
Design only. No app proof or performance measurement yet. See the [spine](../00-spine.md) and
[decisions](../decisions.md).

SoundCraft maps the shared audio driver to a track mixer, clip processing and offline delivery. Paths start at
`plugins-soundcraft` revision `6d26c3317e52`. The snapshot records the starting point, including paths to remove.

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
| Block size | Render quantum is `ceil(device frames × session rate / device rate × speed)` clamped to 1–512. Reuse pending samples and shorten spans at loop or range ends | `crates/playback/src/lib.rs:46`, `crates/playback/src/callback.rs:431–432,674–708,753–760,819–846` |
| Instance lifecycle | Third-party instances are created and prepared on the control side and adopted at the next sync; built-ins are created inside `sync`, which runs in the render call | `crates/playback/src/callback.rs:1256-1297`, `crates/mix/src/strip.rs:214-229`, `crates/mix/src/lib.rs:337-414` |
| Parameters on the audio thread | Per block, per slot: lanes for the slot are collected, sorted by name and merged; `set_param(&str)` is called for each changed value at offset 0; `apply_values` reallocates when the count changes | `crates/mix/src/strip.rs:584-648` |
| Latency compensation | Per-strip insert latency summed, aligned to the slowest track, auxes and masters added; cap 2^20 samples; bypass and failure drop a slot's latency | `crates/mix/src/strip.rs:89,427-454,571-582`, `crates/mix/src/lib.rs:495-576` |
| Failure | A non-finite block is zeroed and the slot is marked failed until reset; retried once | `crates/mix/src/strip.rs:34-38,545-555` |
| Offline bounce | `RangeRender` renders once and retries the first block up to four more times while latency moves, warns if unsettled, then trims the head; clip-effect tails stop at 10 s or −180 dBFS; `tail_samples` is never called | `crates/mix/src/offline.rs:45-130,172-247` |
| Meters | `MeterSnapshot` behind a `Mutex`, written with `try_lock` from the callback | `crates/playback/src/lib.rs:73,155`, `crates/playback/src/callback.rs:743-750` |
| Native formats | CLAP, VST3 and AU loaded in process (`clap:`, `vst3:`, `au:` prefixes), with editors, state and scanning; AU lacks editors, sidechain and extra buses | `crates/mix/src/instances.rs:9-13,114-126`, `crates/clap-host/src/lib.rs:1-30`, `crates/au-host/src/lib.rs:28` |
| UI | Six fixed dock panels in a closed `Panel` enum; reusable and kept plugin windows; insert and instrument menus | `crates/ui-egui/src/docking.rs:24`, `crates/ui-egui/src/plugin_windows.rs:17,77`, `crates/ui-egui/src/mix_window/plugin_menu.rs:5,45` |

## 2. Kinds hosted and slots

Generate `offers/soundcraft.desktop.json` and `offers/soundcraft.web.json` through the [adapter](../adapter.md).
These rows describe the desktop plan. Difficulty runs from local S to cross-pipeline XL.
For web retain only [independently qualified routes](../engine.md#123-browser), including a
separate test for session calls. Withhold live audio, saved folders and native variants.
Require qualified offline processing and a proven sink for bounce. A reviewed host download
can give the user a copy without confirming delivery.

| Kind | Slot | Built-in site the adapter mirrors | Level | Difficulty |
|---|---|---|---|---|
| `audio.effect@1.0` | Track insert A–J | `crates/mix/src/strip.rs:427` `run_inserts` | L1 | XL. Audio thread, latency, bypass, sidechain, per-block events |
| `audio.effect@1.0` | Aux and bus insert | `crates/mix/src/lib.rs:579` `render_auxes` | L1 | L. Same path, dependency order |
| `audio.effect@1.0` | Master insert | `crates/mix/src/lib.rs:601` `render_masters` | L1 | M. Same path, latency adds to the whole mix |
| `audio.effect@1.0` | Clip effect for a bound editor | `crates/mix/src/clips.rs:5` `ClipFx` | L1 | M. Clip-keyed, rendered off the callback |
| `audio.effect@1.0` | Offline selection process | `crates/engine/src/cmd/audiosuite.rs:46` | L1 | M. Same entry prepared in offline mode |
| `audio.effect@1.0` | Analyser insert (meters, tuner, loudness) | `crates/dsp/src/meter.rs`, `crates/playback/src/lib.rs:73` | L1 | M. Lock-free feed to the UI |
| `audio.instrument@1.0` | Track instrument slot | `crates/mix/src/strip.rs:343` `render_instrument`; `Track::instrument` at `scraft-format/src/track.rs:302` | L1 | XL. Events, voices, multi-out, streaming |
| `note.effect@1.0` | New note-effect chain before the instrument | `crates/mix/src/midi.rs:32` `schedule_notes`, `crates/mix/src/live_midi.rs` | L1 | L. New slot, note ownership |
| `asset.bank@1.0` | Indexed instrument and effect presets | `panels/plugins.rs` | L0 | S |
| `asset.preset@1.0` | Plugin window preset menu | `crates/ui-egui/src/panels/plugins.rs:283-314` | L0 | S |
| `asset.model@1.0`, `asset.keymap@1.0`, `asset.locale@1.0`, `asset.macro@1.0`, `asset.template@1.0` | Inference weights, shortcuts, language, macro list, new-session templates | `crates/ui-egui/src/shortcuts.rs`, `localization.rs` | L0 | S each |
| `asset.theme@1.0` | Appearance: built-in Dark and Light only | `crates/ui-egui/src/theme.rs:491` | Not at L0: no user theme library | S once the host links one |
| `asset.source@1.0` | Bundled and picked samples, typed import | `crates/ui-egui/src/panels/clips.rs` | L2 | M |
| `command@1.0` | Menus, palette, mixer and clip context menus | `crates/engine/src/cmd.rs:78`, `crates/ui-egui/src/menus.rs:285`, `palette.rs:98`, `mix_window.rs:865` | L2 | M |
| `job@1.0` | Analysis, offline repair, stem inference, batch export | `crates/engine/src/cmd/audiosuite.rs:46-191`, `crates/engine/src/io.rs:457,607` | L2 | M |
| `ui.panel@1.0` | Dock panel | `crates/ui-egui/src/docking.rs:24` | L2 | M. Closed enum today |
| `ui.inspector@1.0` | Custom editor view inside the plugin window | `crates/ui-egui/src/plugin_windows.rs:77` | L2 | M |
| `ui.param@1.0` | Custom cell for one parameter in the generic view | `crates/ui-egui/src/panels/plugins.rs:21` | L2 | S |
| `ui.overlay@1.0` | Edit window overlay | `crates/ui-egui/src/edit_window/overlay.rs:20` | L2 | M |
| `ui.lane@1.0` | Track lane in the edit window (analysis curves, clip editor) | `crates/ui-egui/src/edit_window/automation.rs` | L2 | L |
| `ui.status@1.0`, `ui.page@1.0` | Status bar item, preferences, dialog, workspace, import, export, instrument-window and clip-editor pages | `crates/ui-egui/src/preferences.rs` | L2 | S |
| `tool.pointer@1.0` | Edit tool next to Selector, Grabber, Pencil | `crates/ui-egui/src/toolbar.rs:22`, `Tool` at `scraft-format/src/session.rs:86` | L2 | L |
| `hook.event@1.0`, `hook.check@1.0` | After save, before bounce, before export | `crates/engine/src/cmd/file.rs:113-131,322` | L2 | S |
| `io.importer@1.0`, `io.exporter@1.0` | File import and export menus | `crates/engine/src/cmd/file.rs:258,360`, `crates/engine/src/io.rs:259` | L2 | M |

### Extension offers

| Extension | Kind and slot | Level |
|---|---|---|
| `anim@1.0` | `audio.effect`, `audio.instrument`, `note.effect` automatable parameters | L1 |
| `telemetry@1.0` | `audio.effect` and `audio.instrument` meters and scopes | L1 |
| `sidechain@1.0` | `audio.effect`, `audio.instrument` and `note.effect` analysis buses | L1 |
| `multi-out@1.0` | `audio.effect` and `audio.instrument` mixer returns | L1 |
| `note-expression@1.0` | `audio.instrument` and `note.effect` note chains | L1 |
| `control-out@1.0` | `audio.effect`, `audio.instrument`, `note.effect` control links | L1 |
| `modulation@1.0` | `audio.effect` and `audio.instrument` parameter and voice offsets | L1 |
| `streaming@1.0` | `audio.instrument` sample slots | L1 |
| `spatial@1.0` | `audio.effect` on matching surround or ambisonic layouts | L1 |
| `taps@1.0` | `ui.panel`, `ui.page`, `ui.status`, `ui.lane` on approved buses | L2 |
| `clip@1.0` | `audio.effect` on regions | L1 |
| `clip@1.0` | `job` and `ui.lane` for a placed clip effect | L2 |
| `preview@1.0` | `command` on a private edit | L2 |
| `batch@1.0` | `command`, `job`, `io.importer`, `io.exporter` on reviewed items | L2 |
| `inference@1.0` | `job` for offline audio analysis and separation | L2 |

The [kind definitions](../kinds.md) govern ports. A note effect has no sound output. Keep meter feeds,
multi-bus outputs and voice modulation on the sound-producing kinds. A clip editor belongs to the effect.
Its L2 page uses the host's `clip-editor` slot. The page can share the placement with a track lane.
No `scripts@1` in the core (D94). Network, local-service and device brokers are refused. Host controller
learn can supply routed values. Guests cannot scan devices, load other plugins or execute a document script.
No other kinds or extensions are offered.

## 3. The audio contract

Use the [SDK §5.9](../sdk.md), [kinds §2.5](../kinds.md) and [audio adapter](../adapter.md).
This section maps their single contract onto SoundCraft. All limits come from [limits.md](../limits.md).

### 3.1 Two sides of one entry

One pinned compute instance owns signal state per placement. Its filters, delay lines and voices are never
checkpointed. Editors run on the package's session actor. Each running Job has its own instance. The host owns
parameters, presets, automation and saved placement data. Only the named entry's grants apply to its calls.

### 3.2 Description, ports and layouts

Read `plugin.json` without instantiation. Match the declared `AudioLayout` against actual speaker roles and
routes. Refuse mismatched layouts, including equal channel counts with different meanings. Under `spatial@1`
map matching beds to the host mixer. Withhold [object automation](../needs/checks/audio-workflows.md#three-distinctions-that-change-the-test)
until a typed trajectory event and a corresponding sink can preserve the assignment through reorder and export.
External renderer control remains unavailable.
Check key and auxiliary edges for cycles. Show an unresolved required route before playback.

| Kind | Mixer mapping |
|---|---|
| `audio.effect` | Matching main buses. Add a note trigger with `AudioLayout::note_input()`. Feed a compensated key through `sidechain@1`. |
| `audio.instrument` | Route notes in and the main mix out. Route extra outputs to `Route::Instrument` destinations. |
| `note.effect` | Route notes before the instrument. `AudioLayout::side_input()` admits an analysis input only. |

### 3.3 Prepare, reset and generations

Every code entry implements `Entry` with `Params`, `Access` and `Ext`. All three audio kinds implement one
`Audio` trait. The builder roles are `audio_effect`, `instrument` and `note_effect`.

| SDK method | Adapter action |
|---|---|
| `layout` | Use the descriptor from the author's build. Installing and opening call no guest. |
| `prepare` | Supply the rate, maximum block, layout, resources and offline flag on the graph-building thread. Read latency and tail from `Prepared`. |
| `process` | Pass the preallocated `Block` to the prepared unit. Validate its status, outputs and events. |
| `reset` | Mark the next guarded dispatch to clear signal state on discontinuity. Never call a bypassed guest. |
| `restate` | Deliver committed non-structural state at a block boundary without allocating. |
| `voices` | Surface the instrument's active voice information. |

Prepare a new generation on a structural edit or change of rate, maximum block, latency, tail or routing. Adopt the instance,
its immutable parameter map and compensation graph together at a block boundary. Retire the old generation
off the audio thread. Keep the previous graph on failed preparation and report the refused change.

### 3.4 The process call

Supply separate read-only and writable planar f32 buses. Preserve silence and constant masks. Never expose
another strip's buffers through an undeclared input. The kit maps `Status` and controls sleep and wake-up.
The processor has no session calls. Use linked `craft::dsp` for fast `tanh`, `exp`, `sin`, `log` and `pow`, resampling
and oversampling.
Use the split FFT and non-uniform partitioned convolver to spread transforms across blocks (D109).

### 3.5 Events, transport and notes

Translate live input and clip notes into the kit's [generated events](../engine.md#81-layouts).
Use distinct IDs for overlapping equal pitches. Map bends to `Expression::Pitch`, retain the pressure
channel and route an unmapped pedal once through `Midi`. Consume `NoteEnd` at the host. Split at loop
boundaries and seeks. Supply the new transport position and preserve automation phase where continuous.
Test overflow with a held pedal and a full event area. Clear only the affected source's ownership.

Pass the recording state as well (X64). The native path gives every insert and hosted CLAP and AU plugin a
per-block `recording` flag (`crates/dsp/src/lib.rs:176`, `crates/mix/src/strip.rs:507`), so the kit offers it as
the read-only extension `missing:transport-recording@1`: a `recording` field in `transport()` and a
`TransportChange::Recording(bool)` event, permission `none`, per block. It is an offered extension because older
readers reject an unknown event code. Until it exists, an entry that needs recording state is refused admission.
Test: two playing fixtures at 48 kHz with equal input, one entering recording at a block start; a record-aware
monitor mute zeroes the monitor bus from that block only. A plugin gating on `playing` mutes both.

A guest never starts, stops or moves the project transport, and nothing moves it during recording. Test: playback
crosses a marker at 2 s whose entry asks to jump to 8 s; the result is a refusal and zero transport requests.
Three host-owned routes may follow, each as its own proposal: a marker-crossing `hook.event@1` site with a typed
locate, start or stop reply on the D19 pattern, dropped on seek, stop, record or rebind; a host audition of a
reviewed cue list; and a `hook.check@1` moment before Stop during recording
([AP13](../plan/work/AP13-reaper/summary.md), [PX64](../plan/work/PX64-transport-pair.md)).

### 3.6 Parameters for audio

Resolve stable parameter IDs to indices at preparation. Remove string sorting from `mix/src/strip.rs`.
Keep values in plain units. Use `Param` for a step and `ParamRamp` for a ramp. Preserve the absolute ramp phase
across split calls at `audio.quantum` (16 samples). Keep global and per-note `Modulation` separate from base values.
Save and automate the base only. A structural change, such as a new impulse response, goes through preparation.
Route a control output from block N to the start of block N + 1, independent of strip order (D10).

### 3.7 Latency and tail

Build the offline delay graph before the first sample. Remove latency discovery by rerendering the first block
for kit placements. Feed silence through a declared `Tail::Frames`. For `Tail::Infinite` require a finite range
for freeze or bounce. Carry tails through clip effects, master and stem paths.

### 3.8 State, presets and banks

Apply `asset.preset` parameters, optional state and optional stages in a single edit with
`PresetMode::{Merge, Replace}`. An `asset.bank` indexes stable preset IDs and sample digests. Browse the index
without decoding audio. Resolve the entire program before replacing the playing one. Preserve missing selections
by identity. Keep larger tables in placement blobs. The editor stages data and resources through a transaction.
Persist `Audio::State` in the opaque channel and typed placement data in its own managed asset.
With both present, require the [preset channel](../persistence.md#9-presets) before Replace.
Undo restores saved values without reconstructing a live voice or reviving an old stream lease.
A meter frame cannot update a saved program.

### 3.9 Instruments and voices

Instruments own voice allocation and stealing within reserved memory. The mixer tracks each sounding note's
owner through remapping. Stop, seek, bypass, removal and fault release only that owner's notes. Align all
returns from the same generation. Report added monitoring latency to the player.

Use the [SDK streaming contract](../sdk.md) under `streaming@1`. Resolve each `StreamSlot` against a granted
content root or sound pack. Before arm, load, touch and pin the declared head of each region. Count this
against `stream.pool` (one quarter of RAM by default, outside instance memory). On web that pool counts
inside `memory.pool.web` (1 GiB). Refuse an unadmittable preload with the requested and free bytes.

Use [bank version 1](../persistence.md#bank-index-version-1) and [engine §6.6](../engine.md#66-stream-pages-streaming1).
Keep the full set order, even for repeated digests. Verify every candidate before swapping the program.
Exercise [Bells](../sdk-examples.md#l-bells-a-streaming-instrument-with-a-preset-bank) through
a live instrument track, stem bounce and session recovery. Check a swapped file, a split fade,
a fractional read with no new samples, a refused release burst and revocation after staging. Meter
capacity and disk separately. A changed source needs rebind. A cancelled offline wait cannot publish.

### 3.10 Note effects

Schedule `mix/src/midi.rs` and `live_midi.rs` through the note chain before the instrument. Validate output
offsets and ownership. On overflow reset affected notes and report the failure. A remapped note releases at
its emitted identity. Refuse a delayed helper on a route that needs same-block delivery.

### 3.11 Bypass, oversampling, denormals, silence, render modes

Keep dry delay lines aligned through bypass. The host sets flush-to-zero where supported and restores the
caller's flags. Report the mode at `prepare`. Where flags are unavailable, `craft::dsp` flushes in software. Include a
decaying feedback tail in comparisons. Use the kit's sleep rules and wake on new
input or events. Select oversampling at preparation. A different offline quality choice is a different request.

### 3.12 Meters and analyser data

Deliver `telemetry@1` through preallocated buffers. The latest valid record replaces stale display data.
A hidden view cannot block playback. A `taps@1` view needs `media.read` on the selected bus. It receives a
reduced-rate signal, never another placement's internal detector or lossless history.

### 3.13 Clip editing and offline processing

An `audio.effect` with `clip@1` owns the clip placement. Supply the [bound map](../sdk.md#bound-audio-clip)
at prepare and to the analysis Job. Test reverse, repeated ranges and a denied request across a trimmed gap. Its sibling Job declares `common::OwnFrames` for bound inputs and `common::OwnData` for same-package,
same-installation edits. Use `media.read` and `document.edit` for other samples and edits. Stage a typed model
with `tx.set_placement_data` and large analysis pages with `tx.placement_blob`. A page or lane edits that model.
Keep source-time keys on split, trim, slip and move. Give a copy fresh ownership and share immutable blobs.
Keep a retime only for declared source-keyed analysis. Relinking or changing an upstream source marks data stale.
Use `cx.data_state()` to distinguish fresh, stale and missing results. Compare the source stamp at commit.
Playback consumes prepared resources or a matching rendition. Selection processing uses the same offline
effect driver. A failed or cancelled render cannot replace the original selection.

### 3.14 What is forbidden on the audio thread, and how it is enforced

Keep the call free of allocation, growth, locks, waits, I/O, logging and host calls. Reserve all buffers and
event capacity before arm. The guarded engine denies growth and traps a host call. Validate every output before
the mixer sees it. Instrument allocation, locking and page faults in the callback, including failures.

## 4. The real-time design

### 4.1 Preparing an instance

Move creation out of `mix/src/strip.rs` sync. Build an `AudioDriver` unit in the control path beside
`playback/src/callback.rs`. Pre-grow, touch and warm the instance, then reset before adoption. Admit
`memory_max` under `memory.declared` (up to 4 GiB for 32-bit Wasm on desktop, subject to web engine and pool limits on
web) against the app pool. Report bytes
requested and free on refusal. The size of the library on disk never selects a runtime.

### 4.2 The call on the audio thread

Only install ready generations in the callback. Supply fixed buffers and events, call guarded Wasm in the
audio path and pass the kit's validated block on. Do no serialization, command dispatch or reclamation here.

### 4.3 Budget per block

Follow [engine §11.6](../engine.md#116-live-audio-timing) for all timing, including split blocks. Supply the
cycle from `fill` to every dispatch. At 64 device frames and 48 kHz, a 96 kHz session at double
speed has a 256-frame quantum. A seven-frame loop fragment still uses the same 1⅓ ms period.
Two calls taking 0.7 periods each must show 140% even with zero late calls. Display `audio.meter` with the peak, 99th percentile and overload
indicator. Offline render has no live deadline. A failed final block stops delivery.

### 4.4 Traps, late blocks and runaways

Use the engine result directly (D109). Keep valid late output and mark the overload. Lateness alone never
bypasses a placement. For absent output, use latency-matched dry audio, instrument silence or unchanged note
input. A missed helper slot cannot play later. The kit handles a stop or trap, including bypass and package
turn-off. Show its reason through `Health` and the mixer badge. Never add a mixer fault counter.

### 4.5 Many instances and many cores

Start with the existing strip, aux and master dependency order. Prepare independent strips for parallel work
without sharing mutable units. Compare with the serial reference under P18 before enabling parallel dispatch.
Use separate offline workers. The UI never waits in a render scope. For selection, stems and freeze
use [offline render](../engine.md#117-offline-audio-and-cancellation) from the required history.
Cancel with the last stem waiting for a page, then deliver the page. No stem or undo edit may land.

### 4.6 Latency compensation

At each join in `mix/src/lib.rs` delay every edge to the latest arrival. Include dry, key, sends, aux returns,
instrument outputs and helper queues. Refuse a graph that the native delay buffers cannot represent.
Check an impulse on every edge before and after reordering.

### 4.7 Web

Test a future L1 live route in the audio worklet with the kit's metered derivative.
Require the engine's device-cycle clocks, CPU stop, residency and bridge proofs first. Otherwise offer qualified offline work only. A worker supplies finished pages.
The page thread owns UI and transport requests. It never runs a live block.

### 4.8 Native plugins and their latency

Use `helper.count` (one helper per package per document). Require real-time audio workers in the device
workgroup where available. A profile without the required scheduling is offline only.
A qualified native variant needs a separate grant and a [contained helper](../native.md). Admit the 64-bit
process under `helper.memory` (512 MiB default) and `helper.threads` (1 worker by default, up to half the cores
and at most 8 workers). One armed native placement holds the document slot for that package (D117).
Refuse a conflicting native arm before changing the active graph. Withhold live native when the callback cannot deliver one fixed quantum per cycle. A ring presents block N
in block N + 1. Add that delay per serial node across independently admitted helpers. Preserve it in bounce. The callback
never waits. Reject a route whose monitoring or event timing cannot tolerate that latency.

### 4.9 Removing foreign hosts

Remove scanning, loaders, editor pumps and execution through `clap-host`, `vst3-host` and `au-host`.
Remove their menu and command routes, including headless routes. No bridge through the kit helper. Keep
built-ins and Craft entries. Preserve insert IDs, sample references, raw state, presets, bypass, automation and frozen
sound as inert data. Report unsupported dependencies and block affected delivery without exact coverage.

S2 depends on the preservation and old-reader proofs in S15. Exercise inactive, master,
instrument and insert rows as well as a normal built-in. Check menu metadata with cold and
populated caches, rescan commands, editor requests, headless bounce, save and recovery.
Require zero foreign discovery, constructor and editor activity in the packaged build.
The test-only factory skips third-party creation. See the [source checks](../research/platform-review.md#foreign-records).

## 5. Document API

### 5.1 The audio family

Use `regions`, `notes` and `points` on a pinned revision. Read region samples through
`cx.media().samples(&region.media, span)` with `media::Samples`. Notes target a MIDI region. Preserve
sample and beat clocks, clip source offset and half-open spans. Empty and unavailable reads have different
outcomes. Expose tracks, inserts and buses through the common model, without inventing a parallel audio API.

### 5.2 Edits plugins most need

A piano-roll tool stages one `NotePatch` for the selected region. Gain riding uses `automate` on the approved
lane interval. Validate a new `route` against the completed graph. For clip repairs use an existing source asset
or record a non-destructive effect. Approval to inspect metadata does not confer sample access.

### 5.3 App commands

Classify argument variants beside `CommandSpec` in `crates/engine/src/cmd.rs`. Generate typed bindings for
reviewed MIDI, clip, track, marker, mix and automation operations. Keep file bounce in the guarded output path.
Deny raw paths, manager actions, arbitrary dispatch and unclassified IDs. Preserve caller origin through CLI
and automation. An audio processor reaches no command.

### Revision 2 adapter boundaries

Follow [adapter §3.1](../adapter.md) and [document API §7.7](../document-api.md). Paths within crates refer
to their `src` directories. `Engine` owns the session change.

| Level | App owner | Work |
|---|---|---|
| Before L0 | `io/session.rs`, `io/bundle.rs`, `autosave.rs` | Apply the format gate in section 7 before typed decode or repair. Preserve unknown records without activation. |
| L0 | `ui-egui/panels/plugins.rs` and `docking.rs` | Mount the kit Plugins window, offline `.craftlicence` import, entitlement status, model validation and inert bank index. |
| L1 | `mix/instances.rs`, `mix/strip.rs`, `playback/callback.rs` | Prepare `AudioHost` units, prebind `StreamSlot` resources and automation, adopt at a block boundary and retire off-thread. Supply the kit headless runner. |
| L1 | `mix/clips.rs`, `mix/stream.rs`, `io/bundle.rs` | Attach typed data and blob references to placements. Supply source fingerprint, source range and time map. Bind only validated resources at preparation. |
| L1 | `mix/offline.rs`, `io.rs::Bounce` and `cmd/file.rs` | Give `Guarded` the full dependency scope for each output. Stage a bounce or stem set as one `Publication`. |
| L2 | `engine/cmd.rs`, `Session`, `mix/automation.rs` | Pin the revision for `query.project::<T>()`. Expire unpinned `query.page()` leases on advance. Validate `NotePatch`, lane spans and route cycles on a private draft. |
| L2 | `cmd/audiosuite.rs`, `io.rs::Bounce`, `dialogs/audiosuite.rs` | Map checkpoint commits to one run undo group and route progress to the shell. Use the kit compute context for offline inference. Keep completed units separate from the open unit. |
| L2 | `ui-egui/dialogs/files.rs`, `panels/clips.rs`, `engine/io.rs` | Page local libraries and thumbnails, route drops to import and connect the broker picker. Resolve `cx.location(name)` after user start. Store only the name and content digests in the project. |
| L2 | `Session`, `panels/clips.rs` and `panels/plugins.rs` | Supply project, library and user scope IDs to `cx.store`. Separate evictable analysis caches and durable sample indexes. Mount usage and Clear. Keep sensitive derived data in its inherited scope. |
| L2 | `plugin_windows.rs`, `edit_window/automation.rs` and `panels/midi_editor.rs` | Bind a draft or placement page to the same pending values as the editor. Render `ui.preview` on the host. Give no sample access through display. |
| L2 | `cmd/file.rs`, `io.rs` and `dialogs/files.rs` | Route reviewed output through the broker. Stage imports and report losses before adopting a native edit. |

A user starts each library scan. Page `FolderRef::list(page)` and use `FileRef::read(range)`. On
`FileError::Changed` discard the range and require a fresh handle. Index immutable identities, never paths.
The user can revoke a saved `Location` in Plugins. Use the broker's write ledger for repeat publication.

Call `cx.checkpoint(&cursor)` inside the Job loop. Persist completed units and cursor together. A user Resume
starts a new instance, reads `cx.cursor::<T>()` once and reacquires handles. Retry only after checking grants and
source stamps. On cancel, `JobEnd::Partial(result)` may offer the last committed work. No opening action resumes it.
An indivisible edit keeps intermediate results private and adopts only the complete result in the final unit.

Run separation through the [compute service](../compute.md) using `craft-nn-1` weights from `asset.model` or a
user-installed `.craftmodel`. Check the shape, memory, overlap and join rule. Pin every graph, transform and join rule across windows.
Budget the [six-mask case](../needs/checks/model-contract.md#arithmetic) before dispatch. Consume
counted results by bounded ranges. On cancellation discard incomplete overlap and private stems. Run a real signal fixture on the host GPU and CPU fallback before shipping the offer. There is no
live inference call. The audio family can place an existing asset with `region`. It lacks a typed writer for
new sample planes and a grouped track-and-clip creation operation. Keep that limitation visible in section 9.

One output review covers count, estimated bytes and exact overwrites. Check free space throughout staging on
the destination volume. Keep the stem set together under `Publish::AllOrNone`. In an existing folder
require [guarded recovery](../permissions.md#output) and reconcile interrupted moves before reuse.
A `Receipt` records each file. Only independent items in a declared `Publish::PerItem` batch may stand separately.
Keep document commit before publication and report the two outcomes separately. For a browser copy review one checked archive separately. No file receipt from download initiation.

## 6. UI integration

| Surface | Where | Design |
|---|---|---|
| Plugin window | `plugin_windows.rs:77` `show_plugin_window` with reusable and kept roles | Hosts the kit view: generic parameter view first, then the entry's `ui.inspector` view if it has one, then declared feeds. Keeps both roles, focus return and keyboard navigation. Binds to placement ID plus generation so a reused window never sends edits to a new slot |
| Generic parameter view | `panels/plugins.rs:21` | Replaced by the kit's generated view ([ui.md](../ui.md) §2): groups, pages, base and modulated values, automation lane button, preset menu |
| Inline device view | New, in the mixer strip next to `mix_window.rs:774` `fader_and_meter` | Show host-generated controls and a declared meter for each insert. |
| Custom views | `ui.inspector` and `ui.param` | Canvas display lists for EQ curves, envelopes, XY pads, keyboards and zone maps; a non-shader drawing for unavailable canvas shaders. Pointer drags edit drafts locally and commit one transaction on release |
| Meters | `mix_window.rs:774`, plugin window | Declared feeds read from triple buffers at display rate. The callback's `try_lock` meter path (`callback.rs:743`) becomes a triple buffer too (change S14) |
| Piano roll and score | `panels/midi_editor.rs`, `panels/score_editor.rs` | `command` entries appear in a Tools menu of the MIDI editor with a parameter dialog and ghost-note preview |
| Edit window | `edit_window/overlay.rs:20`, `edit_window/automation.rs` | `ui.overlay` for analysis marks; `ui.lane` for clip editors and analysis curves under a track |
| Dock | `docking.rs:24` | `Panel` gains `Plugin(PanelKey)`; the Clips panel and the MIDI editor's tool strip are extension points; Clips body replacement stays outside the L2 offer. A future L3 route needs a qualified slot and immediate native restore on disable |
| Never replaceable | — | Plugins window, consent sheets, routing, record arm, bypass, fault badges, save prompts |

For a command, `cx.open_page(page, Bind::Draft(draft.id()))` is the final action. The host holds the transaction
until OK, Cancel or a conflict. `Bind::Placement(id)` follows the current effect. Use `tool.pointer` for editable
points and `ui.overlay` for passive marks. Map hover, hit parts, ticks and capture loss in the edit window.

## 7. Persistence

Session version 4 stores a [framed placement](../persistence.md) on each live insert, instrument, note slot
or clip effect. Keep one stable placement identity throughout. Extend `saved_format_version`
to include 4 in its maximum whenever a kit or inert foreign record is present, even in an
otherwise version 1 session. Check `format_version` before repair on bare and bundle paths.
Preserve the existing feature minimum for built-in-only sessions. Keep unknown frames exactly.

Capture an insert's bounded `state` text before decoding. Keep absent, empty, malformed
and populated values distinct. Refuse unsafe writes if preservation would exceed the envelope.
Never send an inert record through `state_bytes` and its setter. After moving an insert,
reject a delayed `mix.insert_state` targeting the previous slot. The old slot command
must never mutate a kit or inert placement.

Use `AutoParam::Placement` with placement and parameter IDs. A moved insert keeps its lanes. A replacement
cannot inherit them. Retain unresolved lanes for explicit repair.

Store named blob and rendition content by digest inside the bundle. Extend `open_session_bytes`, the bundle
writer and `Autosaver` to retain all referenced bytes. Require a bundle when a bare session cannot preserve
the closure. Check through save, Save As, recovery, copy and undo. Store no path grants, handles or live DSP state.

Opening only shows saved information. Freeze and commit record coverage, input fingerprints and all affected
outputs. Missing sound placements use matching frozen audio or silence on affected buses. Dry bypass requires
a deliberate choice. Missing note processors use a saved result or reset and pass notes with notice. Preserve
the source notes. Require verified coverage or stop affected final output. Compare identical requests byte for
byte on the same engine. Use `audio.agreement` (−120 dBFS) across engines.

## 8. Required changes

Keep the adapter within `adapter.lines` (2,500 handwritten non-test Rust lines). Count mixer and format changes
separately. The kit owns common scheduling, admission, validation, diagnostics and file authority.

### 8.1 Kit

| # | Change | Where | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| K1 | Audio wire types: layouts, ports, events, transport, status, tail, feeds, memory spec | `craft-plugin-wire` | M | Every audio entry | Round-trip and ordering property tests over random event lists |
| K2 | One `Audio` trait, `Params` derive and `craft::dsp` | SDK | L | Authoring | An allocating fixture fails the audio check. |
| K3 | Audio runtime: dedicated Wasmtime engine, pre-grow, pre-touch, `mlock`, warm-up, armed limiter, epoch ticker, FTZ guard, fixed-offset block areas, trap capture | `craft-plugin-engine` | L | Running guests on the audio thread | Counting global allocator and lock detector report zero over 10⁶ calls including forced traps and memory-grow attempts |
| K4 | Audio driver, generations, scheduling and dry path | Kit host | L | L1 audio | P11 reblocking and P17 failure outputs agree with the reference. |
| K5 | Web metering transform and synchronous browser bridge | `craft-plugin-engine` | M | Web audio | An infinite loop exhausts its metered allowance in Chromium and Firefox |
| K6 | Adapter traits for audio slots and the audio conformance suite | `craft-plugin-adapter` | M | Small adapters | Suite runs against SoundCraft and a fake host |
| K7 | Reference host, capture and audio comparison | Kit tools | M | Repeatable proofs | A deliberately shifted impulse fails comparison. |
| K8 | `clip@1` placement, stamp checks and render scope | Kit host | L | Clip editors | Reject a stale result while retaining a valid split. |
| K9 | `streaming@1` and generation-safe page delivery | Kit engine | L | Large local instruments | P12–P14 plus a changed-file fixture. |

### 8.2 craft-libs

| # | Change | Where | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| C1 | Session version 4: `Insert.placement`, `Track.note_fx`, `Clip.attachments`, minimum-version rule | `crates/scraft-format/src/{mixer,track,clip,session}.rs` | M | Saving Craft placements | v3 reader refuses a v4 file; v4 round-trips records byte for byte |
| C2 | `AutoParam::Placement` lanes | `crates/scraft-format/src/automation.rs:50` | S | Automation that follows instances | Move an insert from slot B to E; its lane follows |
| C3 | Bundle keeps `Plugins/` entries; `plugin_blobs` store; shared opaque record frame from [persistence.md](../persistence.md) | `crates/scraft-format/src/bundle.rs:46-135`, `crates/format`, `crates/document-bundle` | M | Large state, renditions | Open and save a bundle with an unknown `Plugins/x.bin`; it survives |
| C4 | Share real-time ring and worker primitives between mixers | `craft-audio` | M | Parallel dispatch | Compare P18 to serial output and account for every missed block. |
| C5 | Foreign panel key and placeholder in dock reconciliation | `crates/ui-panels`, `crates/behavior` ([ui.md](../ui.md)) | M | Plugin dock panels | Relaunch without the package keeps the panel position as a placeholder |

### 8.3 SoundCraft

| # | Change | Files | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| S1 | `crates/plugin-adapter`: offer, slot registration, binding of kit audio driver to strips | New crate, `crates/mix/src/instances.rs` | M | All Craft kinds | Offer JSON lists the slots of section 2; conformance suite passes |
| S2 | Map native buffers and kit events to strips. Remove the three foreign hosts and editor routes. | `crates/dsp/src/lib.rs`, `crates/mix/src/strip.rs`, `instances.rs` | L | Typed buses | Preserve built-in sound and prove no foreign binary opens. |
| S3 | Sample-accurate automation with dense parameter indices; lanes resolved off-thread per generation; no per-block sort or `vec!` | `crates/mix/src/strip.rs:584-648`, `crates/mix/src/automation.rs` | M | Ramps, modulation | A 0→1 ramp over 10,000 samples matches the lane at every sample across block sizes |
| S4 | All instance creation off the audio thread, keyed by placement ID and generation; `sync` only installs | `crates/mix/src/strip.rs:214-229`, `crates/mix/src/lib.rs:227-414`, `crates/playback/src/callback.rs:1256-1297` | M | Allocation-free render | Counting allocator: zero allocations on the audio thread while adding and removing 50 inserts during playback |
| S5 | Latency-matched bypass, dry delay, declick, kit health states with UI badges | `crates/mix/src/strip.rs:427-555`, `crates/ui-egui/src/mix_window.rs` | M | Safe failure for every format | Toggle bypass on a 1,000-sample-latency insert; parallel click stays aligned within one sample |
| S6 | Sidechain key routing: key source per insert from a send or bus, cycle check, compensation of the key path | `crates/mix/src/routing.rs`, `crates/mix/src/send_automation.rs`, `crates/mix/src/lib.rs:495-576`, C1 | L | Keyed dynamics, ducking, vocoders | Kick-keyed compressor reduces gain at kick onsets ±1 sample; deleting the key shows an unresolved route |
| S7 | Instrument aux outputs rendered and routed through `Route::Instrument` | `crates/mix/src/lib.rs`, `crates/mix/src/strip.rs:343` | M | Multi-out drums and samplers | 8-output drum fixture lands on 8 tracks aligned with the main output |
| S8 | Note-effect chain before the instrument, note ownership through `live_midi.rs`, guaranteed releases | `crates/mix/src/midi.rs:32`, `crates/mix/src/live_midi.rs`, C1 | L | Arpeggiators and chord tools | No stuck note after stop, seek, overflow, bypass or a forced trap, with sustain held |
| S9 | Note IDs and per-note expression in MIDI clips and live input (MPE) | `crates/midi`, `crates/mix/src/live_midi.rs`, C1 | L | MPE instruments, per-note modulation | Two overlapping equal pitches; releasing one keeps the other's bend |
| S10 | Modulation links from control outputs to parameters, global and per note | `crates/mix/src/strip.rs`, C1, plugin window | L | LFO and envelope tools, modulator effects | LFO at 1 Hz on a filter cutoff matches a reference shifted one block, in any track order; base value unchanged in the saved file |
| S11 | Parallel strips using the shared audio primitives | `crates/mix/src/threads.rs:31-51`, `crates/mix/src/lib.rs:427-470` | L | Many instances | Preserve valid late output and flag the overload. A trap bypasses the affected placement. |
| S12 | Tails and sleep: use `Tail` for stop, bounce, freeze and clip effects; skip sleeping placements | `crates/mix/src/offline.rs:45-247`, `crates/mix/src/strip.rs` | M | Reverbs and delays in bounces | A 4 s reverb tail is fully in the bounce; an infinite tail asks for an end |
| S13 | Offline parity: bounce, stems, freeze, commit and AudioSuite prepare Craft placements in `Offline` mode and refuse silent degradation | `crates/engine/src/cmd/file.rs:113-354`, `cmd/track.rs:92-100`, `cmd/audiosuite.rs:46` | M | Delivery | Bounce with a faulted placement stops with a named error when coverage is absent |
| S14 | Lock-free meters and feed delivery | `crates/playback/src/callback.rs:743-750`, `crates/playback/src/lib.rs:73-155` | M | Analysers and meters | UI thread holding the meter view for 100 ms causes no callback delay or callback wait |
| S15 | Persistence wiring: write and read placements, blob store, autosave, missing placeholders, state capture from host-owned bytes | `crates/engine/src/io.rs:733-953`, `io/bundle.rs`, `io/session.rs`, `autosave.rs`, `cmd/plugin_state.rs` | M | Save and reopen | Session with a missing package reopens, shows the placeholder, saves, and keeps record bytes |
| S16 | UI: Craft group in insert and instrument menus, plugin window hosting kit views, inline device view, Plugins window entry, `Panel::Plugin` | `mix_window/plugin_menu.rs:5,45`, `plugin_windows.rs:77`, `panels/plugins.rs`, `docking.rs:24`, `menus.rs` | L | L1 and L2 UI | Keyboard-only: insert, edit, bypass and remove a Craft effect; focus returns to the insert |
| S17 | Command exposure flags and typed bindings; document API audio family | `crates/engine/src/cmd.rs:78`, adapter | M | L2 commands, tools, jobs | A piano-roll `command` quantises a selection in one undo step; an unexposed command is refused |
| S18 | Clip attachments: rendition playback, attachment follows split, move and copy, clip editor lane | `crates/mix/src/stream.rs`, `crates/mix/src/clips.rs`, `edit_window/`, C1 | L | Melodyne-class editing | Split a tuned clip; both halves keep the edit; reopen without the plugin and hear the rendition |
| S19 | Future metered worklet test | `apps/soundcraft-web`, `crates/playback` web path | M | Withheld under D160 | Require §4.7 proofs and Gain and EQ output within `audio.agreement` (−120 dBFS) of desktop |
| S20 | Streaming integration with the source cache for instrument stream slots | `crates/mix/src/stream.rs`, K9 | M | Large sample libraries | Same as K9 inside SoundCraft with 100 tracks playing |

## 9. Reference plugins

For the two inventories use the separate [SC checks](../needs/checks/audio-workflows.md#soundcraft-instruments-and-effects)
and [PT checks](../needs/checks/audio-workflows.md#soundcraft-production-and-mixing). PT006 needs
a clip gain edit. Writing a track lane would also change a second clip overlapping the first.

Use the [audio study](../needs/audio.md) and its [independent check](../needs/checks/audio.md), section 4.
There is one shared set of 30 products. Compare each local rewrite against this host, including the proposed
additions. The checked baseline is 5 buildable, 13 with loss and 12 blocked. Performance, vendor file compatibility
and activation are separate proofs. The [speed study](../needs/audio-proof.md) supplies workloads, not results.

**After the [audio review](../needs/checks/audio-contract.md), 8 buildable, 17 with loss, 5 blocked.**
The 19 rows explicitly tagged SC or PT in the study headings account for 4 buildable, 14 with loss and 1 blocked.
The SC or PT rows are 01, 02, 05, 06, 09–12, 15–23, 27 and 30.
Shared rows count once within this plan. Do not add the two apps' totals. Row numbers refer to study section 3.

| Row | Result | Contract or remaining loss |
|---|---|---|
| 01 · Pro-Q 4 | With loss | Local EQ and key input. Approved taps show selected buses only. No linked instance editing or shared internal spectra. |
| 02 · Pro-L 2 | With loss | Limiting and look-ahead work. No ownership of the final dither stage. |
| 03 · Renaissance Compressor | Buildable | An insert with a local detector and meter. D68 supports offline licensing. |
| 04 · Trackspacer | Buildable | Bind a compensated side input before playback. |
| 05 · VintageVerb | Buildable | Delay network with declared tail. |
| 06 · EchoBoy | Buildable, from loss | D85 provides saturation math and D86 indexes local style presets in `asset.bank`. No proprietary bank import claim. |
| 07 · Plini X | With loss | Local matching-layout rig. No implicit mono-to-stereo expansion. A helper adds monitoring delay. |
| 08 · UAD-2 1176 | Blocked | D69 excludes the hardware accelerator and clocked return. |
| 09 · Serum 2 | Buildable, from loss | D63, D85, D86 and D110 cover per-voice offsets, indexed programs and local multisamples through declared slots. Qualify voice count and page traffic separately. |
| 10 · Vital | With loss | Expression and banks fit. D67 excludes the online text tool. |
| 11 · Kontakt 8 | With loss, from blocked | D63, D86 and D110 enable streamed multis, snapshots and routed returns. D94 excludes user instrument scripts. |
| 12 · Omnisphere | With loss, from blocked | D86 and D110 support layered streamed parts. Random starts beyond read-ahead can fade. No cross-product activation service. |
| 13 · Keyscape | With loss | D121 covers pinned attacks and releases within admitted limits. A pedal lift needing 65 new cursors in one block loses a release. An 88-key map with 32 separate regions per key also exceeds the bound. |
| 14 · BBC Symphony Orchestra Professional | With loss, from blocked | D86 and D110 stream selected signals. No grouped page readiness guarantee for all microphone layers after seek. |
| 15 · Superior Drummer 3 | With loss, from blocked | D14, D86 and D110 combine streamed kits, aligned returns and editable detected notes. No guarantee of a complete room and bleed group on a miss. |
| 16 · Melodyne | With loss | D122 supports a single mapped clip and split-aware edits. Joint multi-track selection, correction and removal with a choice of rendered or original audio still lack one host operation. |
| 17 · AutoTune Pro 11 | With loss | Live targets use a note port. Graph edits can index a bound scan. Arbitrary source reanalysis outside that index needs another scan, and online activation stays excluded. |
| 18 · RX and RX Connect | With loss | D66 enables offline analysis for local repair. D67 refuses the live external hand-off. |
| 19 · Ozone 12 | With loss | D66 enables offline assistance. No live inference or final dither guarantee. |
| 20 · Youlean | With loss | Live summaries and a new scan fit. Lossy telemetry cannot preserve complete closed-view history. |
| 21 · SPAN | Buildable | Spread a private FFT over calls. Send reduced traces and correlation. |
| 22 · Atmos Music Panner | Blocked | No typed position stream or object sink. D67 also refuses the external renderer connection. |
| 23 · Scaler 3 | With loss | Shared `NotePatch` and note chain. No scanning or hosting third-party instruments. |
| 24 · VFX Sequencer | Buildable | Same-block note routing before the instrument. |
| 25 · ShaperBox 3 | Buildable, from loss | D85 adds `AudioLayout::note_input()` to the keyed effect. Apply the envelope inside that call. |
| 26 · Stem separation | Blocked | Require a qualified D123 model and [editable track creation](../needs/checks/audio-contract.md#missing-operations). An atomic export cannot create the tracks. |
| 27 · XO | With loss, from blocked | D57–D58 and D63–D65 enable paged scans and a durable sample index. No private audition voice. |
| 28 · FLkey 2 | Blocked | D69 and D94 exclude controller scripts and device feedback. |
| 29 · Komplete Kontrol | Blocked | No foreign plugin manager or device control. Local banks cover browsing only. |
| 30 · Space Designer | With loss | D85 adds partitioned convolution. Large simultaneous response swaps can require offline rendering. |

### Recommended inventory additions

| Add or revise | Separate checks |
|---|---|
| Kickstart retrigger, ValhallaRoom, Renaissance Compressor and Trackspacer | Note triggers, tails, local dynamics and sidechain timing. |
| ZENOLOGY PRO bank recall, KORG collection updates and Komplete Kontrol | Recall across updates, missing samples and refused device browsing. |
| Lyric-to-note editor and layered separation | Editable clip model versus grouped track creation. Include the unified AutoTune workflow. |
| UAD-2 1176 and Plini X | Separate hardware from SC071 and a local neural amp. |
| Keyscape and BBC Professional | Stress pedal release and correlated microphones separately from SC082 Core. |
| Scan failure, quarantine and rescan | Test kit verification and recovery without loading a foreign binary. |
| SC054 and SC072 | Cover Omnisphere 3 and StudioVerse Audio Effects. Keep older versions as recall cases. |
| LP039 and LP020 | Include six-stem extraction. Keep the retired host as historical evidence only. |

## 10. The first five plugins to prove

Use original fixtures from [the audio study](../needs/audio.md). Keep package bytes for LoopCraft.

1. **Keyed EQ.** Automate a gain step, delay the key upstream and compare aligned clicks after bypass and reorder.
2. **Expressive synth.** Overlap equal pitches, release one and verify the other keeps its own bend. Swap a bank.
3. **Chord sequencer.** Wrap at a tempo change, fault with notes held, then write and undo the same `NotePatch`
   in a MIDI region. Reverse track order and check the control output arrives in the following block.
4. **Streamed drum kit.** Use eight aligned outputs. Inject a stale page after a program change, revoke the root
   and force a cold seek. Check fades, releases and refusal of incomplete final sound.
5. **Pitch editor.** Split through an edited note, move one half and relink the other. Compare a valid rendition
   with a full render. Undo, cancel a pending edit and reopen without the package.

## 11. Risks and open questions

A late return can already have lost device time. Count audible dropouts independently of placement bypass.
Check that an unavailable analyser follows the saved-audio rule. Never present silence as a verified bounce.
Measure staged bytes separately from cursor progress, misses, preload residency and callback scheduling.
Use the revised [proof set](../needs/audio-proof.md#5-the-proof-set).
A test must distinguish a completed late block from a missing helper reply and a trap.

## 12. First work packages

EffectCraft comes first. Reuse its inert open and revocation fixture, offer generator, headless runner, permission
gate, placement and blob round trip, bound drafts and guarded publication. Add audio-specific reference signals.
Use [audio-proof §5](../needs/audio-proof.md) for the P1–P21 fixtures, rate and block matrix, ragged calls,
durations and proposed comparisons. Interleave guarded Wasm and full-vector native builds of the same source on
two CPU families. Record the ratio, median, p99.9, maximum, faults, dropouts and actual output for each case.
Use the study’s workload targets to assess feasibility. Only [engine §11.6](../engine.md#116-live-audio-timing)
controls playback.

1. **Protect the project first.** Gate session version 4 and the bundle reader.
   Install a local bank without execution, preserve an unknown placement through recovery, require old-reader
   refusal and prove the driver detects a deliberately wrong sample.
2. **First guarded insert.** Run P1–P3, P8, P11, P17 and P20 in track, clip and master paths.
   Check call floor, filter, decay, reverb, event positions and armed memory. Require no growth, waits or
   allocations. Force a late return, a trap and preemption separately. Under D109, P17 must keep a valid late result.
   Check the output, counters and badge.
3. **DSP and notes.** P4–P7 and P9–P10 cover oversampling, neural amp, convolution, spectral work and both
   voice engines. Compare the first three fixtures above live and offline. Identify each workload that cannot
   run live. Check the same-engine null, tail, latency and every owned release.
4. **Streaming.** P12–P14 cover resident mixing, cold disk and pool pressure. Measure copied bytes and delayed
   requests at each voice count. Check a changed file and generation swap. Require clean offline audio or
   explicit failure. Distinguish a preload that cannot fit from eviction of an ordinary cached page.
5. **Helper and scale.** P15–P16 compare empty hops and exclusive helper scaling. Verify impulse delay per node
   under load and no callback wait. P18 stresses a full session. Require an uninterrupted reference run and
   record all misses. Withhold a failing live path pending a design review.
6. **Web and replay.** P19 and P21 repeat the selected fixtures in two browsers. Check the metered worklet,
   including runaway stop and a decaying tail. Compare identical bytes on the same engine and `audio.agreement`
   (−120 dBFS) between engines.
7. **Editor and delivery.** Run the pitch fixture through pause, resume, stale commit and disable. Reject an
   unadmitted model before inference. Compare two reconstructed offline signals with the source. Fail the last
   file move, restore the originals and verify every receipt on retry. Keep row 26 blocked until fresh tracks
   and regions can be adopted together.
