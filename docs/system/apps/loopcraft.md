# LoopCraft

12 December 2026 · Design, not yet built · App chapter under [the spine](../00-spine.md)

LoopCraft is the suite's pattern workstation. Its reference is FL Studio: a channel rack of instruments, notes in
patterns, patterns placed on a playlist, and channels feeding mixer inserts with effect slots. This chapter says which
kinds LoopCraft hosts, what it adds to the shared audio contract in [soundcraft.md](soundcraft.md) §3, and what the app
must gain. Nothing here is built or measured yet. Numbers marked *target* are targets.

**Every fact about LoopCraft's code in this chapter is from study, not verified.** There is no LoopCraft repository in
this workspace. The facts come from the study of `storytold/loopcraft` at `ecb7062f08eaf81a3342d738ec7a806f8eb5dfba`
([redesign/apps/loopcraft.md](../../redesign/apps/loopcraft.md), [adapters-audio.md](../../redesign/pair/adapters-audio.md)).
Paths are relative to that revision. Each table row and paragraph that states such a fact says so. Before any change
starts, a session must add `loopcraft` to the workspace and check every path and line below.

Shared contracts: [adapter.md](../adapter.md), [document-api.md](../document-api.md), [ui.md](../ui.md),
[persistence.md](../persistence.md), [compute.md](../compute.md), [engine.md](../engine.md), [kinds.md](../kinds.md).

## 1. Snapshot

All rows: from study, not verified.

| Area | Fact | Source |
|---|---|---|
| Document | `Project` with `Channel { plugin: Plugin, .. }`; `Pattern::notes: BTreeMap<u32, Vec<Note>>` keyed by channel; `Note { start, len, key, vel, pan, fine, muted, slide }`; 96 ticks per quarter; bar map in `bars.rs` | `crates/project/src/lib.rs`, `crates/project/src/bars.rs` |
| Plugin data | `Plugin { kind, params: Vec<f32>, sample, samples, hosted }`; `PluginKind` has 49 built-in kinds plus `HostedInstrument` and `HostedEffect`; static `ParamDesc` tables through `params()` and `pages()` | `crates/project/src/plugins.rs` |
| Commands and undo | `Command { id, label, menu, shortcut, params, history, run }`; `Session::execute` works on a copy-on-write `Arc<Project>`, restores it on error, merges drags by a `"drag"` key | `crates/engine/src/commands.rs`, `crates/engine/src/lib.rs:613` |
| Repair and fuzz | `Project::sanitise` repairs loaded data; a fuzz suite checks the same invariants after every command | `crates/project/src/sanitise.rs:256`, `crates/engine/tests/fuzz` |
| Render | `Renderer::basis`, `install`, `snapshot`; the callback try-locks the kept copy and fades on contention; a warm render allocates nothing | `crates/audio/src/realtime.rs` |
| Hosted seam | `trait Plugin { process, silence, latency, save, handle }`, `trait Loader`, `Hosts::build` off the audio thread, `Hosts::failure`; a locked hosted copy sits out a block | `crates/audio/src/hosted.rs` |
| Latency | Plugin delay compensation planner | `crates/audio/src/pdc.rs` |
| Native formats | CLAP and VST3 in process, the only crate with `unsafe`; crash guard on Windows only (`guard.c`); main-thread pump; base64 state in `Hosted::state`; install, rescan and folder commands | `crates/plugins/src/*.rs`, `crates/engine/src/hosting.rs` |
| Automation | `Target` with 12 variants (`ChannelVolume` … `ChannelSetting`, `EffectParam` and `ChannelParam` by index); `apply_automation`, `can_link`, `routing::retarget`; hosted parameters are not automatable | `crates/project/src/lib.rs:331,466,516`, `crates/engine/src/routing.rs:355` |
| Controllers | `controller.tweaked` and `controller.input`; MIDI clock follow; `ControllerLink { channel, cc, target }`; midir input thread, frame-timed output | `crates/engine/src/controllers.rs:218,367`, `crates/midi/src/sync.rs`, `apps/loopcraft/src/midi_in.rs` |
| Built-in note tools | Chord, scale, arpeggiate, strum, quantise, randomise in the piano roll; arp, echo, layering in `ChannelSettings`; the Peak Controller writes one block late | `crates/engine/src/pianoroll.rs`, `crates/project/src/settings.rs` |
| Jobs | `trait Job`, `RenderJob`, `Session::poll_jobs`; a worker on desktop, one slice per frame on the web | `crates/engine/src/jobs.rs:70,134,441` |
| Agents | MCP server; `.loopscript` runs commands with variables as one undo step; `widgets::hit` registers automation IDs | `crates/automation`, `crates/engine/src/scripts.rs` |
| UI | One generic plugin editor from parameter tables; native editors for hosted plugins; egui 0.36.2 from crates.io; no craft-ui, craft-behavior or shared theme | `crates/ui-egui/src/plugin.rs`, [adapters-audio.md](../../redesign/pair/adapters-audio.md) |
| Determinism | Render fingerprints pin every built-in; offline renders equal realtime renders byte for byte | `tests_exact.rs`, `tests_realtime.rs` |
| Format version | `sanitise` warns on a newer project version and resets it to 3 | `crates/project/src/sanitise.rs` |
| Web | A web build exists; with no loader, hosted instruments play silence and hosted effects pass audio through | `crates/audio/src/hosted.rs` |

Three facts drive the chapter. LoopCraft already has the right shape: a hosted-plugin seam, off-thread preparation, a
delay planner and an allocation-free warm render. Its automation addresses plugin parameters by index. And it is
not on craft-ui, so it cannot show kit views until it is.

## 2. Kinds hosted and slots

Registration sites: from study, not verified.

| Kind | Slot | Built-in site the adapter mirrors | Level | Difficulty |
|---|---|---|---|---|
| `audio.instrument` | Channel rack generator | `Channel::plugin`, `PluginKind::HostedInstrument` in `crates/project/src/plugins.rs`; `hosted::Plugin` | L1 | XL. Ticks to samples, voices, multi-out, streaming |
| `audio.effect` | Mixer insert effect slot | `PluginKind::HostedEffect`; `crates/audio/src/hosted.rs` | L1 | L. Same seam as hosted effects, sidechain new |
| `audio.effect` with feeds only | Analyser in an effect slot (Wave Candy class) | Built-in analysers in `crates/project/src/plugins.rs` | L1 | M. Feeds to host widgets |
| `note.effect` | New `Channel::note_fx` chain before the built-in arp and echo | `ChannelSettings` arp and echo, `crates/project/src/settings.rs` | L1 | L. New slot and note IDs |
| Control outputs on any processor | Link from a processor's control port to a `Target` | Peak Controller, `apply_automation` at `crates/project/src/lib.rs:516` | L1 | M. Next-block rule kept |
| `asset.preset` | Generic editor preset menu | `crates/ui-egui/src/plugin.rs` | L0 | S |
| `asset.theme`, `asset.keymap`, `asset.template` | Appearance, shortcut editor, new-project templates | Arrive with craft-ui (change A1) | L0 | S after A1 |
| `command` | Piano roll Tools menu, channel rack context menu, step row | `crates/engine/src/pianoroll.rs`, `crates/engine/src/commands.rs` | L2 | M. Ghost-note preview |
| `job` | Stem split, sample analysis, offline audio edits | `crates/engine/src/jobs.rs:70` | L2 | M. Web slices per frame |
| `ui.inspector` | Custom view in the plugin window | `crates/ui-egui/src/plugin.rs` | L2 | M after A1 |
| `ui.panel` | Dock panel (control surface, notebook) | Needs craft-ui docking (A1) | L2 | M after A1 |
| `ui.param` | Custom cell in the generic editor | `crates/ui-egui/src/plugin.rs` | L2 | S |
| `hook.event` | After save, after render | `Session::execute` journal | L2 | S |
| `io.importer` | Project import (mobile project codec) | `sanitise` path | L2 | M. Output passes `sanitise` |
| `element.object` (audio region profile) | Clip editor on a playlist audio clip | Playlist clips in `crates/project/src/lib.rs` | L3 | XL |

**Not hosted.** Raster, vector, mesh, material, paint, motion, expression and page kinds: no such document.
`text.*`, `doc.checker`, `cite.source`: text is names only; a notebook is a `ui.panel` with state. `data.connector`,
`asset.source`: need `network`. Device scripts for hardware controllers (LP030, LP091, LP092, LP095) need the
`devices` permission, which ships after the core; LoopCraft keeps learn-and-link until then. A graph host
(Patcher class, LP019) is a host feature that hosts Craft entries as nodes, not a plugin kind.

## 3. The audio contract in LoopCraft

LoopCraft hosts the contract of [soundcraft.md](soundcraft.md) §3 unchanged: same traits, same events, same
parameter, state, latency, tail, bypass, feed and fault rules, same bytes. This section lists only how LoopCraft's
model feeds it. Model facts are from study, not verified.

### 3.1 Time and transport

- LoopCraft counts in ticks at 96 per quarter. The host converts once per block: `Transport::beats` is
  `tick / 96.0`, `position` is the sample at block start, and tempo changes inside the block arrive as `Tempo` events.
- Note starts are ticks. The host computes the sample offset of each note-on and note-off inside the block from the
  tempo map, rounding to the nearest sample. The same rounding is used offline and live.
- Pattern loops and playlist loops split blocks at the wrap, as SoundCraft does. `discontinuity` is set after a
  wrap, a seek or a pattern switch in pattern mode.

### 3.2 Notes and expression

```rust
pub struct NoteId(pub u32);

pub struct NoteExpr {
    pub tuning: Vec<(u32, f32)>,
    pub pressure: Vec<(u32, f32)>,
    pub timbre: Vec<(u32, f32)>,
}

```

- `Note` gains `id: NoteId` and `expr: Option<Box<NoteExpr>>`; its existing fields keep their types. `id` unique within its pattern, assigned by `Session::execute` and kept through edits. The renderer turns
  it into the per-track `NoteId` of the audio contract for each sounding instance of the note.
- `pan` and `fine` are sent as `Expression { kind: Pan }` and `Expression { kind: Tuning }` at the note-on offset,
  so a Craft instrument honours per-note pan and fine tune without reading LoopCraft's model.
- `slide` notes become a `Tuning` expression ramp on the note they glide from, which is how the built-in
  synths treat them. *Open:* match the built-in glide curve exactly (risk 4).
- `expr` lanes hold tick-stamped per-note expression for MPE input (LP098). They serialise only when present, so
  old projects and their fingerprints are unchanged.

### 3.3 Note effects in the channel

`Channel::note_fx: Vec<NoteFxSlot>` runs in order before the channel's built-in arp and echo. Input is the
pattern's notes due in the block, plus typing-keyboard and MIDI input, plus transport. Output goes to the built-in
`ChannelSettings` stage and then the instrument. The host's note-ownership table (SoundCraft §3.9) releases every
note an effect started on stop, seek, bypass, removal or fault.

### 3.4 Control outputs

A processor's `controls_out` port links to any `Target`. The host writes the value into the kept copy at the start
of the **next** block, exactly like the Peak Controller, so track order never changes the result. These writes are
not undo steps, like controller moves today. This should be the rule for control outputs in every app (spine change
request 2 below).

### 3.5 Sidechain and multiple outputs

- A mixer insert may take a key input from another insert. The routing command checks for cycles and the delay
  planner compensates the key path.
- A multi-out instrument declares `Aux` ports. Inserting one offers "route outputs to new mixer inserts"; accepting
  runs one command that creates and routes them, so one undo removes them.

### 3.6 Determinism

- A project with no Craft placement must render the same fingerprints as today.
- A project with Craft placements renders the same bytes on every offline run. Entries that declare
  `RenderSupport::Identical` also match realtime, given the same block partition. *Open:* how LoopCraft keeps realtime
  and offline partitions equal (risk 3).
- Guests have no clock. Randomness comes from `Prepare::seed`, which the host stores in the placement.

## 4. Real-time design

LoopCraft follows [soundcraft.md](soundcraft.md) §4 in full: one pinned Wasm instance per placement, called in the
audio callback; pre-grown, pre-touched memory; armed limiter; epoch runaway stop; the fault and suspend table;
budgets of 667, 1,333 and 2,667 µs for the graph at 64, 128 and 256 frames at 48 kHz; native code as an asynchronous
node with one block of declared latency. This supersedes the study's worker-backed design.

LoopCraft specifics (seams from study, not verified):

| Step | LoopCraft seam | Design |
|---|---|---|
| Prepare | `Hosts::build`, `Renderer::basis` | The kit's audio driver prepares the instance there, off the audio thread, with the warm-up calls |
| Install | `Renderer::install` | Prepared generations are adopted with the kept copy; never created in the callback |
| Process | `hosted::Plugin::process` | A `CraftPlugin` type implements the existing seam and forwards to the kit driver, so the renderer is unchanged for L1 |
| Contention | Callback try-lock and fade | Unchanged. A Craft placement that sits out a block takes the same latency-matched fade as a hosted copy |
| Latency | `crates/audio/src/pdc.rs` | Declared latency per generation enters the planner; bypass and faults keep it |
| Failure | `Hosts::failure` | Fault and suspend states share its badge path, with the reason from the kit |
| Multi-core | Renderer threads | The shared `craft-audio-rt` pool (soundcraft.md change C4); channels, then inserts in dependency order |
| Monitor | Performance monitor allocation counters | Add per-placement µs, overruns and faults beside them |

**Web.** Jobs already slice per frame on the web. How the web build renders audio was not in the study. Craft
processors run synchronously wherever the web render runs, with the kit's install-time metered modules
(soundcraft.md §4.7). *Open:* measure (risk 5).

**Native formats.** LoopCraft's CLAP and VST3 hosting stays as it is, in process and separate from Craft (from study,
not verified: crash guard on Windows only). The add-plugin menus show **Built-in**, **Craft plugins** and
**CLAP · VST3** as separate groups. Craft packages never take the in-process path. Moving native formats behind the
kit helper is a separate owner decision.

## 5. Document API

LoopCraft offers the `audio` family of [document-api.md](../document-api.md) §7.7 and adds a `pattern` view, because
its notes live in patterns rather than regions. `NotePatch` is the same type as SoundCraft's, so one piano-roll
`command` entry runs in both apps.

```rust
impl Read<'_> {
    pub fn channels(&self) -> Result<Page<ChannelInfo>>;
    pub fn patterns(&self) -> Result<Page<PatternInfo>>;
    pub fn pattern_notes(&self, pattern: PatternId, channel: ChannelId, span: TickSpan) -> Result<Page<Note>>;
    pub fn bars(&self, span: TickSpan) -> Result<BarsView>;
    pub fn scale(&self) -> Result<ScaleContext>;
    pub fn selection(&self) -> Result<NoteSelection>;
}

impl Edit<'_, '_> {
    pub fn pattern_notes(&mut self, pattern: PatternId, channel: ChannelId, patch: NotePatch) -> Result<()>;
    pub fn steps(&mut self, pattern: PatternId, channel: ChannelId, steps: &[StepEdit]) -> Result<()>;
    pub fn link(&mut self, source: ControlSource, target: Target) -> Result<()>;
    pub fn rename(&mut self, node: NodeId, name: &str) -> Result<()>;
}
```

| Edit | References | Operation |
|---|---|---|
| Riff and chord generators | Riff Machine, Scaler, Riffer, Captain Chords | `NotePatch` from a pure function of selection, bars, scale, seed and parameters, drawn as ghost notes, committed as one `Session::execute` |
| Note transforms | Strum, flam, quantise, randomise, LFO tool | Same, on selected notes; seeds stored so reruns repeat |
| Step generators | Advanced Fill, Playbeat | `steps` on one channel row; a step is a note |
| Slice to pattern | Slicex | `job` reads a sample through a handle, then `pattern_notes` |
| Batch rename | Channel and pattern renamers | `rename` over a selection |
| Stem export | Delivery | App command over `RenderJob` |

**App commands.** The study did not count command IDs. Exposure follows SoundCraft's rule: `Command` gains
`expose: Exposure`, piano roll, channel, pattern, playlist and mixer commands are exposed first, and processors reach
none. Each exposed command keeps its fuzz coverage, so plugin-driven edits keep `sanitise` invariants.

## 6. UI integration

**Prerequisite (change A1).** LoopCraft uses egui 0.36.2 from crates.io and has no craft-ui, craft-behavior or shared
theme (from study, not verified). Kit views, the generated parameter view and the Plugins window are craft-ui code.
LoopCraft must move to the suite's egui fork and craft-ui before L1 UI. Without A1 only headless proofs (renders,
saves, fingerprints) can run.

| Surface | Where (from study, not verified) | Design |
|---|---|---|
| Plugin window | `crates/ui-egui/src/plugin.rs` generic editor | Kit generated view first, then `ui.inspector`, then feeds; the channel-settings strip stays LoopCraft's |
| Channel rack | Rack rows | Craft instruments show like built-ins with a package badge; missing packages show a placeholder row |
| Piano roll | Tools menu | `command` entries with a parameter form and ghost-note preview; commit is one undo step |
| Mixer | Insert effect slots, meters | Craft effects with inline feeds; meters through triple buffers at 60 Hz |
| Custom views | `ui.inspector`, `ui.param` | Canvas curves, envelopes, XY pads and keyboards (LFO Tool and ShaperBox class); each control registers a `widgets::hit` automation ID so MCP agents can drive it |
| Dock panels | After A1 | `ui.panel` with placeholders when the package is missing |
| Never replaceable | — | Plugins window, consent sheets, routing, bypass, fault badges, save prompts |

## 7. Persistence

Model facts: from study, not verified.

- **Placement records.** `Plugin` gets `source: PluginSource` with `Builtin`, `Hosted(Box<Hosted>)` and
  `Craft(StoredPlacement)`, so one instance cannot be two kinds at once. `StoredPlacement` is the framed record of
  [persistence.md](../persistence.md) §2. `Channel::note_fx` holds note-effect records; playlist audio clips gain
  `attachments` for clip editors.
- **Automation.** `Target` gains `Placement { placement: PlacementId, param: ParamId }`. `routing::retarget` gains the
  arm. Index-based `EffectParam` and `ChannelParam` stay for built-ins.
- **Version.** `Project::VERSION` bumps once for these fields. The current rule that resets a newer version to 3 must
  become a refusal with a clear error (change A11): resetting would drop Craft records on an older build.
- **Missing packages.** `sanitise` keeps every record, link and lane whose package is missing, and writes it back
  unchanged. It drops a dangling link only when the package is present and the parameter ID is gone, and reports it.
  Playback follows [persistence.md](../persistence.md) §4: the frozen rendition if any, otherwise silence on the
  affected outputs, with a one-click bypass for a dry route. This differs from today's pass-through for hosted
  effects on the web, which stays for hosted formats only.
- **Freeze and bounce.** A channel render through `RenderJob` writes the rendition with its inputs digest. It is the
  fallback when the package is missing.
- **Sample-accurate recall.** Parameters by ID, state bytes, seed and prepare inputs. *Target:* identical offline
  bytes across runs and machines.

## 8. Required changes

LoopCraft needs the kit changes K1–K9 and the shared craft-libs change C4 of [soundcraft.md](soundcraft.md) §8 and
adds no kit change. Its project format is its own (A11). All file paths below are from study, not verified.

### 8.1 craft-libs

| # | Change | Where | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| C4 | `craft-audio-rt` worker pool, rings, triple buffers (shared with SoundCraft) | New crate | M | Multi-core RT | See soundcraft.md C4 |
| C6 | Shared `NotePatch`, `NoteSelection` and scale context types for the note family, used by both apps' adapters | `craft-midi` | S | One piano-roll command entry in two apps | A quantise entry gives identical results on the same notes in both apps |

### 8.2 LoopCraft

| # | Change | Files | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| A1 | Move to the suite egui fork, craft-ui, craft-behavior and the shared theme | `crates/ui-egui`, `apps/loopcraft`, `Cargo.toml` | XL | Every kit view | Existing UI tests pass; screenshots match within the suite's tolerance |
| A2 | `crates/plugin-adapter`: offer, slots, binding to the kit audio driver | New crate | M | All Craft kinds | Conformance suite passes; offer lists the slots of section 2 |
| A3 | `PluginSource` and `CraftPlugin` behind `hosted::Plugin`; preparation in `Hosts::build`, adoption in `install` | `crates/project/src/plugins.rs`, `crates/audio/src/hosted.rs`, `realtime.rs` | M | L1 audio | Counting allocator: zero audio-thread allocations while adding 50 Craft inserts during playback |
| A4 | Owned per-session parameter descriptor snapshot beside the static tables | `crates/project/src/plugins.rs`, `crates/ui-egui/src/plugin.rs` | M | Generic editor, MCP, automation for Craft parameters | MCP sets a Craft parameter by ID; the editor and render agree |
| A5 | `Target::Placement` with sample-accurate ramps from automation clips | `crates/project/src/lib.rs:331,516`, `crates/engine/src/routing.rs:355` | M | Automation that survives reordering | An upgrade that reorders parameters keeps every lane on its parameter |
| A6 | Tick-to-sample event scheduler with note IDs, `pan`/`fine`/`slide` as expression | Renderer, `crates/project/src/lib.rs` | M | Instruments and note effects | A note at tick 48 at 120 bpm lands at sample 12,000 at 48 kHz in every block size |
| A7 | `Note.id` and `Note.expr`; MPE input | `crates/project/src/lib.rs`, `crates/midi`, `midi_in.rs` | L | MPE instruments | Two overlapping equal keys keep separate bends; old projects keep their fingerprints |
| A8 | `Channel::note_fx` chain with note ownership | `crates/project/src/lib.rs`, renderer, `settings.rs` | L | Arps, chord tools, scripters | No stuck note after stop, seek, overflow, bypass or a forced trap |
| A9 | Control outputs linked to targets, applied next block | `crates/engine/src/controllers.rs`, `apply_automation` | M | LFO and envelope tools | A 1 Hz control on a cutoff matches the reference shifted one block, in any track order |
| A10 | Sidechain key routing and multi-out instrument routing command | `crates/engine/src/routing.rs`, `pdc.rs` | L | Keyed effects, multi-out drums | 8-output drum lands on 8 inserts aligned; key path compensated ±1 sample |
| A11 | Project version bump; refuse newer versions instead of resetting; keep missing-package records | `crates/project/src/sanitise.rs:256`, project IO | M | Safe saves | A project from a newer build is refused; a missing package's record round-trips byte for byte |
| A12 | Latency-matched bypass and fault states in the mixer and rack | Renderer, `Hosts::failure`, UI | M | Safe failure | Bypass on a 1,000-sample insert keeps a parallel click aligned |
| A13 | Piano-roll and step `command` hosting with ghost-note preview; `Command.expose`; fuzz coverage for plugin commands | `crates/engine/src/pianoroll.rs`, `commands.rs`, `crates/engine/tests/fuzz` | M | L2 note tools | Commit then undo returns an equal project; fuzz with plugin commands keeps `sanitise` invariants |
| A14 | Plugin jobs on the job queue, with web slicing | `crates/engine/src/jobs.rs:70-441` | M | Stem split, analysis | Cancel mid-job leaves the project unchanged |
| A15 | UI: Craft groups in rack and mixer menus, plugin window with kit views, placeholders, Plugins window entry | `crates/ui-egui` (after A1) | L | L1 and L2 UI | Keyboard-only insert, edit, bypass and remove of a Craft effect |
| A16 | Fingerprint guard: CI renders `tests_exact.rs` and `tests_realtime.rs` with the adapter compiled in | Tests | S | Determinism stays provable | Fingerprints equal to the pre-change revision |

Order: A16 first (it guards everything), then A3, A6, A12 and A11 headless, then A1 and A15 for UI, then A5, A8,
A9, A10, A7, then A13 and A14.

## 9. Reference plugins

Level means the adapter level at which the core function is buildable; Host means a host feature, not a plugin.

| Reference | Kinds | Code | Special needs | Level |
|---|---|---|---|---|
| Riff Machine (LP001) | `command` | Wasm | Seeded generator, scale and chord context, ghost preview | L2 |
| Arpeggiator tool (LP003) | `command` | Wasm | Transform over selection with tick grid | L2 |
| Randomize tool (LP007) | `command` | Wasm | Host seed stored with the result | L2 |
| Quantizer (LP009) | `command` | Wasm | Groove template, bar map | L2 |
| Piano roll scripts (LP010) | `command` | Wasm | User-authored transforms with a declared form | L2 |
| Advanced Fill (LP011) | `command` | Wasm | Step generator on one row | L2 |
| VFX Sequencer (LP012) | `note.effect` | Wasm | Transport, preset banks | L1 |
| VFX Script (LP013) | `note.effect` | Wasm | Fixed event queues, state blob | L1 |
| VFX Envelope (LP018) | `note.effect` + control output | Wasm | Per-voice control output | L1 |
| Patcher (LP019) | — | — | Graph host of Craft nodes | Host |
| Control Surface (LP021) | `ui.panel` | Wasm | Controls bound to targets, automation IDs | L2 |
| Formula Controller (LP025) | `audio.effect` + control output | Wasm | Expression evaluator | L1 |
| Peak Controller (LP026) | `audio.effect` + control output | Wasm | Next-block rule | L1 |
| MIDI controller scripting (LP030) | — | — | Ports and feedback | Blocked: `devices` |
| Stem Separation (LP039) | `job` + `asset.model` | Wasm or native | Model asset, progress, cancel | L2 |
| Edison (LP040) | `job` + `ui.panel` | Wasm | Selection in, buffer out | L2 |
| FPC (LP043) | `audio.instrument` | Wasm | Multi-out, pad map | L1 |
| Sytrus (LP044) | `audio.instrument` | Wasm | Many parameters, pages, per-voice modulation | L1 |
| Harmor (LP045) | `audio.instrument` | Wasm | Image and audio import through the files grant | L1 |
| Gross Beat (LP049) | `audio.effect` | Wasm | Transport per block, time buffer reserve | L1 |
| Vocodex (LP050) | `audio.effect` | Wasm | Key input and note input | L1 |
| Wave Candy (LP053) | `audio.effect` feeds only | Wasm | Spectrum and scope feeds | L1 |
| Scaler 3 (LP056) | `command` + `note.effect` | Wasm | Key context, drag notes into a pattern | L2 |
| Cthulhu (LP057) | `note.effect` | Wasm | Chord memory, arp | L1 |
| Playbeat 4 (LP060) | `audio.instrument` + `command` | Wasm | Step generator, multi-out, sample folder grant | L1 |
| BlueARP (LP068) | `note.effect` | Wasm | Step program, transport | L1 |
| LFOTool (LP070) | `audio.effect` + control output | Wasm | Curve editor view | L1 |
| ShaperBox 3 (LP072) | `audio.effect` | Wasm | Key input, transport, curve view | L1 |
| Serum 2 (LP073) | `audio.instrument` | Wasm | Wavetable import, per-note modulation | L1 |
| Omnisphere (LP075) | `audio.instrument` | Wasm or native | Library streaming (soundcraft.md K9) | L1 |
| Kontakt 8 (LP077) | `audio.instrument` | Native for large libraries | Streaming, multi-out, internal scripting | L1 with K9 |
| Snap Heap (LP080) | `audio.effect` | Wasm | Internal module rack, macros | L1 |
| Plug'n Script (LP082) | `audio.effect` + `note.effect` | Wasm | Script engine inside the module | L1 |
| Reason Rack (LP083) | `audio.instrument` | Native | Large state, multi-out, note players | L1 |
| Superior Drummer 3 (LP085) | `audio.instrument` | Native | 16+ outputs routed with approval | L1 |
| AutoTune Pro 11 (LP086) | `audio.effect` | Wasm | Note input, key context, latency | L1 |
| Melodyne (LP087) | `element.object` + `job` + `ui.lane` | Wasm | Clip model, rendition | L3 |
| Pro-Q 4 (LP088) | `audio.effect` | Wasm | Cross-instance analysis needs a host bus | L1 |
| MPE (LP098) | Note IDs and expression | — | `Note.expr`, MPE input | L1 with A7 |
| CLAP (LP099) | — | — | Existing native hosting, kept separate | Host |

**Counts for all 100 rows** (FL Studio inventory LP001–LP100):

| L0 | L1 | L2 | L3 | Blocked | Host |
|---|---|---|---|---|---|
| 1 (LP078) | 48 | 27 | 1 (LP087) | 12 | 11 (LP019, LP032–LP035, LP037, LP038, LP093, LP094, LP097, LP099) |

Blocked: foreign plugin hosting (LP020, LP081); `devices` after the core (LP023, LP029–LP031, LP091, LP092, LP095);
`network` (LP036, LP090, LP096).

## 10. The first five plugins to prove

1. **Gain**, the same package bytes as soundcraft.md §10 item 1, in a mixer insert. Proves the shared contract in a
   second host and that projects without Craft placements keep their fingerprints (A16).
2. **Strum and quantise** `command` entries, the same bytes in both apps. Proves `NotePatch`, ghost-note preview,
   one-step undo and fuzz invariants with plugin commands.
3. **Arpeggiator** `note.effect` in `note_fx` before a built-in synth. Proves tick-to-sample scheduling, note IDs,
   note ownership and stuck-note safety.
4. **LFO shaper** with a control output linked to a built-in filter cutoff. Proves control outputs, the next-block
   rule and `Target::Placement` automation.
5. **Multi-out drum instrument** with a step generator command. Proves aux outputs, the routing command, delay
   compensation per output and two kinds in one package.

## 11. Risks and open questions

| # | Risk | Measurement that settles it |
|---|---|---|
| 1 | The study is stale: paths, lines or behaviour changed after `ecb7062f` | Add `loopcraft` to the workspace and check every path in this chapter; record the diff |
| 2 | The craft-ui move (A1) is larger than XL and delays all UI | Count compile errors and changed lines in a spike branch moving `ui-egui` to the fork |
| 3 | Realtime and offline block partitions differ, so `Identical` entries cannot match byte for byte | Render a ramp fixture realtime and offline and compare; read how the renderer picks block sizes |
| 4 | `slide` as a tuning ramp does not match the built-in glide | Null test of a slide phrase between a built-in synth and a Craft port of it |
| 5 | The web build's audio path cannot call Wasm synchronously within budget | Play the gain and EQ fixtures in the web build and count glitches over 10 minutes |
| 6 | `Note.id` and `expr` grow project files and slow pattern edits | File size and edit latency on a 50,000-note project before and after |
| 7 | Next-block control outputs feel late at large buffers | Latency from a control change to audible effect at 1,024 frames; compare with the built-in Peak Controller |

## Spine change requests

1. Same as [soundcraft.md](soundcraft.md) requests 1–8; LoopCraft depends on all of them.
2. Appendix A or [kinds.md](../kinds.md): control outputs take effect at the start of the next block in every host,
   so render order never changes the result.
3. Document API families: add a `notes` view shared by SoundCraft MIDI regions and LoopCraft patterns, with one
   `NotePatch`, so note `command` entries run unchanged in both apps.
4. Appendix A: reserve a `device.script` kind for hardware controller scripts, gated by `devices`, to ship after the
   core. Four LoopCraft rows and the controller integrations depend on it.
