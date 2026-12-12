# LoopCraft plugin design from the pattern-workstation ecosystem

LoopCraft is a pattern-based music workstation. Notes live in patterns keyed by channel, patterns are placed on playlist tracks, and channels feed mixer inserts with effect slots. Plugins in this ecosystem mostly write and reshape notes, process note streams live, turn signals into control values, bind hardware controllers and play or process audio. LoopCraft owns the project model, ticks and bars, undo, the realtime render, MIDI ports and the mixer. A plugin proposes notes, events, control values, audio blocks or panels through typed operations. LoopCraft validates each one and commits it through its own command path.

Read with the shared [contracts](../contracts.md), [isolation](../isolation.md) and [data plane](../performance.md) proposals. This document covers only what is specific to LoopCraft. The inventory is [loopcraft.tsv](loopcraft.tsv).

## Evidence and selection

The [100-row inventory](loopcraft.tsv) covers the FL Studio ecosystem. LoopCraft follows the same channel rack, piano roll, playlist and mixer workflow ([ROADMAP](https://github.com/storytold/loopcraft/blob/ecb7062f08eaf81a3342d738ec7a806f8eb5dfba/ROADMAP.md)).

| Kind | Rows | What they test |
|---|---|---|
| builtin | 49 | Image-Line's own extension points: piano-roll tools, VFX note processors, Patcher, internal controllers, Wrapper, generators and effects. In this ecosystem these are what a plugin system has to be able to do. |
| script | 3 | Host scripting surfaces: piano roll scripts (LP010), VFX Script (LP013) and MIDI controller scripting (LP030). |
| plugin, suite | 32 + 1 | The deprecated first-party Minihost Modular and independent third-party products including chord, arp and riff generators, drum sequencers, MIDI-effect shapers, synths, samplers, modular hosts, pitch tools and cross-instance mixing tools. |
| integration | 8 | Hardware controllers (LP091, LP092), NKS, Loopcloud, MPE, CLAP, FL Studio Remote and FL Studio as a VST. |
| adjacent | 7 | Labelled stress cases outside the plugin slot: virtual and network MIDI ports, Link tempo sync, Bome, TouchOSC, Mixed In Key and the mobile app. |

Families: timeline 35 (generators, note transforms, live note processors, sequencers), audio 26, automation 18, graph 7, panel 4, data 4, scene 2, and one each for observer, raster, text and codec. "Timeline" here means work on notes and patterns. The 52 builtin and script rows describe functions. They are not third-party products, so the independent extension count is 32 (31 plugins and 1 suite). Integrations and adjacent tools are counted separately.

**Source quality.** 55 rows cite Image-Line's online manual, and two more cite image-line.com product pages (LP091, LP100). Each manual URL returned HTTP 200 on 2026-12-12, and a bogus page under the same path returned 404, so the server reports missing pages honestly. Vendor product pages returned 200 with one of these exceptions:

- native-instruments.com rate-limits scripted fetches (HTTP 429). Web search confirmed the Kontakt 8 and NKS pages.
- The AutoTune Pro 11 product URL returned 404, so LP086 cites the publisher’s release notes.
- orbplugins.com now redirects to LANDR Composer, and LP066 is named after the current product.

Rows describe visible workflows from manuals and product pages. Nothing was installed or run. There is no popularity ranking, and no row claims current version support or Craft compatibility.

**Clean room.** The scripting pages (LP010, LP013, LP030) were read only for their overviews: purpose, file location and what scripts can reach. No API names, symbols or help text were carried over. Every `needs` cell is a Craft design choice. RULES 15 keeps product names in research only. The shipped LoopCraft UI uses our own words.

## LoopCraft source

I reviewed `storytold/loopcraft` at `ecb7062f08eaf81a3342d738ec7a806f8eb5dfba` (2026-12-11, "Docs: correct Launcher and LoopCraft links (#97)"), read-only from the provided checkout. That checkout has only `origin/main`, and HEAD equals it. There is no `storytold/main` ref, and there is no `plugins-loopcraft` repo in this workspace. Paths below are relative to that revision.

| Surface | Current code | Keep and extend |
|---|---|---|
| Document | `crates/project/src/lib.rs`: `Project`, `Channel` (`plugin: Plugin`), `Pattern::notes: BTreeMap<u32, Vec<Note>>`, `Note {start, len, key, vel, pan, fine, muted, slide}`, at 96 ticks per quarter. `Project::bars()` is in `crates/project/src/bars.rs`. | Plugins see ticks and the bar map, never seconds. A step is a note, so a step generator and a note generator produce the same `NoteBatch`. |
| Plugin data | `crates/project/src/plugins.rs`: `Plugin {kind, params: Vec<f32>, sample, samples, hosted}`, `PluginKind` with 49 built-in kinds plus `HostedInstrument` and `HostedEffect`, and static `ParamDesc` tables through `PluginKind::params()` and `pages()`. | Add a third source beside built-in and hosted: an owned descriptor snapshot for Craft instances (below). Keep the static tables. |
| Commands and undo | `crates/engine/src/commands.rs`: `Command {id, label, menu, shortcut, params, history, run}`. `Session::execute` (`crates/engine/src/lib.rs:613`) works on a copy-on-write `Arc<Project>`, restores it on error and merges drag gestures. `Project::sanitise` (`crates/project/src/sanitise.rs:256`) fixes loaded data, and the fuzz suite (`crates/engine/tests/fuzz`) checks the same invariants after every command. | Every plugin edit becomes a typed command run through `Session::execute`, so it is one undo step, all or nothing, and fuzzed. |
| Render | `crates/audio/src/realtime.rs`: `Renderer::basis`, `install` and `snapshot`. The callback try-locks and fades on contention, and a warm render allocates nothing. `crates/audio/src/hosted.rs`: `trait Plugin {process, silence, latency, save, handle}`, `trait Loader`, `Hosts::build` (off the audio thread), `Hosts::failure`. Hosted copies sit out a block when locked. `crates/audio/src/pdc.rs` handles latency compensation. | The Craft audio entry implements the same `hosted::Plugin` seam, backed by a prepared worker (see [performance.md §5](../performance.md#5-realtime-audio-and-offline-ml)). Latency feeds the same delay planner (PDC, plugin delay compensation). |
| Third-party hosting | `crates/plugins/src/{lib,clap,vst3,scan,guard,main_thread,editor}.rs` is the only crate with `unsafe` (the workspace forbids it elsewhere). It loads CLAP and VST3 plugins in process under a crash guard that is Windows-only (`guard.c`), runs work on the main thread (`main_thread::pump`) and keeps state as base64 in `Hosted::state`. `crates/engine/src/hosting.rs` has the `plugin.addInstalled`, `installed`, `rescan` and `folders` commands. | This is the main capability to preserve (LP038, LP099). See the deep trace below. |
| Controllers and MIDI | `crates/engine/src/controllers.rs`: `tweaked` (`:218`), `controller.input` (`input`, `:367`), MIDI clock follow through `crates/midi/src/sync.rs`, and `ControllerLink {channel, cc, target}`. `apps/loopcraft/src/midi_in.rs` (midir callback thread) and `midi_out.rs` (frame-timed, never from the callback). `crates/ui-egui/src/midi.rs`: `MidiInputHost` and `MidiOutputHost`. | Device scripts sit between the ports and `controller.input` (LP030, LP091, LP092). |
| Automation targets | `Target` (`crates/project/src/lib.rs:331`) has ChannelVolume, ChannelPan, InsertVolume, InsertPan, EffectMix, EffectParam, ChannelParam, Tempo, SendLevel, EffectEnabled, ChannelPitch and ChannelSetting. `Project::apply_automation` (`:516`), `can_link` (`:466`), `routing::retarget` (`crates/engine/src/routing.rs:355`). | Add a parameter target addressed by stable id (below). Hosted plugin parameters are not automatable today: the ROADMAP lists that as "next" for M12. |
| Built-in generators | `crates/engine/src/pianoroll.rs` has chord, scale, arpeggiate, strum, quantise and randomise tools. `ChannelSettings` (`crates/project/src/settings.rs`) has arp, echo and layering. The Peak Controller kind is fed one block late. | Built-ins stay native and are the reference. Plugin generators use the same tick and scale helpers. |
| Long work | `crates/engine/src/jobs.rs`: `trait Job` (`:70`), `RenderJob` (`:134`), `Session::poll_jobs` (`:441`). Jobs run on a worker, or one slice per frame on the web. | Plugin analysis and offline audio jobs ride this queue (LP039, LP062, LP087). |
| Agents and scripts | `crates/automation` is an MCP server. `crates/engine/src/scripts.rs` runs `.loopscript`: commands with variables, `repeat` and `stop if`, as one undo step. `widgets::hit` registers automation ids. | `.loopscript` is user automation, not a plugin system, so keep it. Plugin panels must register automation ids too, so agents can drive them. |
| UI | `crates/ui-egui/src/plugin.rs` has one generic editor that lays out knobs from the parameter table, adds pages and a channel-settings strip, and opens native editors for hosted plugins. | The shared plugin window renders Craft parameters through the same generic editor first. Custom panels come from the kit's retained UI (PanelSpec). |

## What to preserve

1. CLAP and VST3 instruments and effects, with their state saved in the project, their editors, latency compensation, crash containment and scan cache (M12 in the ROADMAP).
2. Bit-exact repeatable renders. `tests_exact.rs` and the `tests_realtime.rs` fingerprints pin every built-in, and offline renders match realtime ones byte for byte. A project with no Craft instance must render identically.
3. The command, undo and fuzz contract. Failed commands change nothing, and controller moves are not undo steps.
4. Graceful absence. The web build already plays silence for a hosted instrument and passes audio through a hosted effect when no loader exists. Apply the same rule to a missing Craft package, and keep its state losslessly.
5. The Peak Controller's one-block-late write into the kept copy, so control signals do not depend on track order.
6. Main-thread-only work for native editors and lifecycle, and allocation counters in the performance monitor.

## Gaps the ecosystem exposes

| Gap | Rows | Today |
|---|---|---|
| Note generator or transform invoked from the piano roll and rack, with preview and commit | LP001–LP011, LP056, LP059, LP065–LP066, LP084 | Built-in tools only, with no extension point |
| Live note processor between note source and instrument | LP012–LP017, LP057, LP063, LP067–LP068 | Fixed arp and echo in `ChannelSettings` |
| Control source driving targets (formula, envelope, LFO, XY, peak) | LP018, LP025–LP028, LP070–LP071 | Peak Controller only, built in |
| Device scripts with MIDI feedback | LP030–LP031, LP091–LP092, LP095 | Learn-and-link only, note on/off, no feedback |
| Per-note expression (note id, bend, pressure, timbre) | LP098, LP086 | `hosted::Touch` has channel-wide bend and pressure. MIDI import drops bend and controllers. |
| Plugin parameters as automation targets with stable ids | LP032–LP033, LP078 | `EffectParam`/`ChannelParam` by index. Hosted plugins have none. |
| Multi-output instruments and sidechain input to plugins | LP043, LP050, LP072, LP085 | Stereo in and out only |
| Graph host (Patcher-like) | LP019–LP020, LP080–LP083 | None |
| Cross-instance messaging and clip-level audio access | LP058, LP087–LP088 | None |
| Custom panels | LP021–LP022, LP036 | Generic knob editor only |

## Exact host and adapter changes

Proposed shapes. The names are ours and illustrative, and the wire encoding comes from the kit contract.

### Model

```rust
pub struct CraftInstance {
    pub package: PackageId,
    pub digest: Digest,
    pub contribution: ContributionId,
    pub state_schema: u32,
    pub state: Vec<u8>,
    pub params: BTreeMap<ParamId, f32>,
    pub uid: u64,
}

pub enum PluginSource { Builtin, Hosted(Box<Hosted>), Craft(Box<CraftInstance>) }

pub enum Target {
    PluginParam { at: SlotRef, id: ParamId },
}

pub enum SlotRef { Channel(u32), Effect { insert: usize, slot: usize }, NoteFx { channel: u32, slot: usize } }
```

- `Plugin::hosted: Option<Box<Hosted>>` and the new Craft field become one `PluginSource`, so an instance cannot be both. Built-ins keep `params: Vec<f32>`. Craft parameters are keyed by `ParamId`, so upgrades and reordering cannot move automation onto a different parameter. `routing::retarget` gains the `SlotRef` arm.
- Parameter descriptors come from an owned per-session `Arc<[OwnedParamDesc]>` snapshot of the resolved manifest, not `&'static`. The generic editor, commands, MCP and `apply_automation` read that snapshot through one lookup.
- `Channel::note_fx: Vec<NoteFxSlot>` is an ordered chain of live note processors that runs before the channel's built-in arp and echo (LP012–LP017, LP057).
- `Note` gains `id: NoteId` and optional `expr: Option<Box<NoteExpr>>` lanes (bend, pressure, timbre) for MPE (LP098). They serialize only when present, so old files and renders are unchanged.
- `Project::VERSION` is bumped once for these fields. `sanitise` drops dangling `SlotRef`s and unknown `ParamId`s only when the package is present. While the package is missing, the values are kept.

### Contributions LoopCraft binds

| Contribution | Thread and phase | Host entry point |
|---|---|---|
| `NoteTransform` / `NoteGenerator` (LP001–LP011, LP056–LP066, LP084) | Wasm, on the UI or job thread. Pure function of (selection, `PatternView`, `BarsView`, `ScaleContext`, seed, params) → `NoteBatch {adds, removes: Vec<NoteId>, edits}`. | Command `pattern.applyPluginNotes`. Preview draws ghost notes without touching the project. Commit is one `Session::execute` with a provenance label. |
| `StepGenerator` (LP011, LP060) | Same as above, scoped to one channel row | The same command, restricted to `STEP` positions on the root key |
| `NoteProcessor` (LP012–LP017, LP057, LP063, LP067–LP068) | Prepared realtime worker. Fixed-capacity sorted `NoteEvent` spans in and out, carrying transport (tick at block start, ticks per frame, playing, loop). | Runs in the renderer where notes become voices. An overflow drops the newest events and sends note-offs for every note it started. |
| `Instrument` / `Effect` (audio rows) | Prepared worker. `AudioBlock` with planar f32, sidechain span, events and declared latency. | Implements `hosted::Plugin`. Latency goes to `pdc`. Multi-out ports map to mixer inserts after a routing command the user approves. |
| `ControlSource` (LP018, LP025–LP028, LP070–LP071) | Worker, once per block | Writes into the kept copy one block late through `apply_automation`. These writes are not undo steps, matching the Peak Controller. |
| `DeviceScript` (LP030–LP031, LP091–LP092, LP095) | Wasm on a device worker, never the audio callback | Input arrives from `MidiInputHost`. Output is an allow-listed set of typed operations (transport, select, set-param-by-target, launch, step toggle) plus `MidiOut` feedback to granted ports. There is no string dispatcher into `commands.rs` ([contracts §2](../contracts.md#2-keep-authors-on-typed-operations)). |
| `Panel` (LP021–LP022, LP036) | UI thread | PanelSpec rendered by ui-egui, with each control registered through `widgets::hit` so MCP can drive it. Controls bind to `Target`s, never to raw project writes. |
| `AudioJob` (LP039, LP040, LP047, LP062, LP087) | `jobs::Job` | Reads a clip or sample through a host handle. Output files are written under temporary names and placed by a command when the job finishes. |
| `Codec` (LP100) | Job | Bytes in, `Project` or patterns out. Results always pass `sanitise`, and repairs are reported as warnings. |

### Events, persistence, undo

- Subscriptions are bounded and coalesced: transport, selection revision, pattern revision and scale-highlight change. Rack and roll actions appear in the Tools menu from manifest entries, with shortcuts set in the existing shortcut editor.
- State is saved with the project. Each instance pins its package digest and schema ([contracts §5](../contracts.md#5-preserve-documents-independently-of-installed-packages)). A package that is missing or the wrong version renders as silence or pass-through and shows a typed "missing" badge in the rack and mixer, as `Hosts::failure` does today.
- Undo: generator commits and parameter edits are ordinary commands. Drags merge through the existing `"drag"` key. Device-script and control-source moves follow the current rule for controller moves: they are not undo steps.

### Safety

- Generators, processors, scripts and panels are Wasm by default, with grants per contribution ([isolation D2](../isolation.md#0-decisions-at-a-glance)).
- MIDI ports are granted one at a time by the user, and a device script cannot enumerate ports it was not granted.
- No plugin network. Network MIDI (LP094), Link (LP097), the phone remote (LP036) and Loopcloud sync (LP090) are host-owned or companion-app features, and plugins only ever see the resulting transport or events.
- Sample and preset files are reached only through handles. `Plugin::files` lists them for packaging.

### Performance and threads

- The callback never calls guest code. A worker block that misses its deadline produces a crossfade to delayed dry audio for effects and a ramp to silence for instruments. Misses are counted beside the allocation counters in the existing performance monitor.
- Offline export waits for worker blocks, so a bounce stays byte-for-byte repeatable. Guests have no clock, and randomness comes from a seed the host stores.
- Preparing a guest happens in `Hosts::build` or `Renderer::basis`/`install`, off the audio thread, like hosted copies today.

## Deep traces

**Riff generator (LP001, LP010, LP059).** The user selects a range in the piano roll and opens the tool. The host shows a form generated from the guest's `ParamSchema`. Each parameter change calls the pure `NoteGenerator` with a fixed seed under a fuel cap, and the returned batch draws as ghost notes. On Commit, the host validates the batch (keys 0–127, `len > 0`, starts inside the pattern, at most N notes) and runs `pattern.applyPluginNotes`, which is one undo step. Failure cases: the guest traps or runs out of fuel, so the preview shows an error and the project is untouched; the batch is invalid, so the command errors and the copy-on-write project is restored; the seed is replayed, so the batch is identical.

**Live chord and arp processor (LP057, LP013).** The processor is inserted in `Channel::note_fx`. On each block the renderer gives the worker the notes due in that block, plus input from the typing keyboard or MIDI keyboard, plus transport. The worker returns chord and arp events, and the renderer starts voices from them. Stopping the transport flushes note-offs. A missed block ramps held voices to silence. In an offline bounce the worker runs every block synchronously, so the result is repeatable.

**Controller script with lights (LP030, LP091, LP092).** A port is granted, and the script receives a pad press. It returns `StepToggle {channel, step}` and feedback lighting that pad. The host runs the step toggle as a command (an undo step, like a mouse click) and sends the feedback through `MidiOutputHost`. Failure cases: the port is unplugged, so the script receives `PortGone` and goes idle; the script floods feedback, so it is rate-limited per port; the script asks for a non-allow-listed operation, so a typed refusal is logged.

**Peak and formula controllers (LP025, LP026).** `ControlSource` reads the insert's block and returns a value. The host writes it to its `Target` in the kept copy one block later, the same path the built-in Peak Controller uses, so render order cannot change the result. If the target is removed, `retarget` drops the link and the controller shows unlinked.

**Multi-out drum instrument (LP043, LP085).** The manifest declares 8 stereo outputs. On insertion the host offers "route outputs to new mixer tracks". Accepting runs one command that creates the inserts and routes, and undoing it removes them. PDC plans each output path.

**Native third-party plugins (LP038, LP077, LP099).** This conflicts with the current design. `crates/plugins` loads native code in process, with crash containment only on Windows. Isolation D7 makes native code unavailable until containment is proven on the machine (Linux first). RULES 2 forbids losing a capability. Recommendation: keep the existing CLAP/VST3 path unchanged as the app's own format support until the kit's contained helper hosts CLAP on each OS. Then move it behind the helper, with the same `hosted::Plugin` seam and `Hosted` state, and delete `guard.c`. Craft `.craftplugin` packages never take the in-process path. Treat foreign format hosting as a separate compatibility obligation. The Craft runtime exposes no bridge to it.

**Clip-level audio editor (LP087).** An `AudioJob` reads one clip through a handle, and the analysis is kept as plugin state. Edits produce a new rendered file that `audio.op` places as one undo step. Live clip-linked rendering, as ARA offers, is deferred.

**Cross-instance EQ view (LP088, LP058).** A host bus publishes analyser snapshots per instance, read-only and limited to the same project. Instances cannot message each other except through this bus.

**Network-dependent rows (LP090, LP094, LP097).** These are denied in plugins by construction. The host may later own a Link or network-MIDI follower, implemented like `midi::sync::Follower`.

## Extra creative uses

- A generator that reads the arrangement's markers and writes a fill pattern at each section end.
- A device script that turns a grid controller into a performance-mode scene launcher with LED clip colours (LP035, LP091).
- A control source that follows the tuner or loudness meter to duck a pad by measured LUFS.
- An agent run through MCP that drives the same `pattern.applyPluginNotes` with a script's seed, so human and agent edits replay identically.

## Proof scenarios

1. A project with no Craft instances renders the same fingerprint as `tests_realtime.rs` at `ecb7062`.
2. A generator commit followed by undo returns a project equal to the original, and the fuzz suite including plugin commands keeps `sanitise` invariants.
3. A trapping, fuel-exhausted or oversized generator leaves the project unchanged and shows a typed error.
4. A note processor under forced worker misses produces no stuck notes after stop, and its miss count rises.
5. An offline bounce with a note processor and a Wasm effect is byte-identical across three runs and across worker counts.
6. Automation on `PluginParam` survives a package upgrade that reorders parameters, and a removed id is reported, not remapped.
7. A project saved with package A opens on a machine without A: the instance plays silence or passes audio through, its state is unchanged, and saving again keeps the bytes.
8. A device script stops cleanly when its port is unplugged mid-performance, and a request for an ungranted port is refused.
9. A CLAP instrument loads, saves state and is compensated for latency both before and after the move to the helper.
10. Revoking a package mid-playback silences its instances within one block, and no later edit from it commits.

## Phases

1. `PluginSource`, `ParamId` targets, the owned descriptor snapshot and the missing-package state. Then `NoteGenerator` and `NoteTransform` with preview (rows LP001–LP011).
2. The worker-backed `hosted::Plugin` for Wasm instruments and effects, plus `NoteProcessor` and `ControlSource`.
3. `DeviceScript` and `Panel` with MIDI port grants.
4. Multi-out and sidechain ports, then the graph host. Native helper parity for CLAP/VST3 goes last.

## Limitations

- No `storytold/main` ref, and no LoopCraft plugins mirror, in this workspace. The source is the provided checkout at `ecb7062`.
- Several native-instruments.com URLs could not be fetched by script and were confirmed by web search only.
- Builtin rows dominate because in this ecosystem the main extension points are built into the host.
- No product was run, and no hardware controller was tested. LoopCraft's own MIDI paths are marked "untested on hardware" in its ROADMAP.
