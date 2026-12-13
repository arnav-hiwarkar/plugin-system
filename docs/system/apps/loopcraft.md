# LoopCraft

Revision 2 · 12 December 2026 · D9–D10, D14, D51, D56–D69, D76, D78, D85–D86, D94–D95, D99, D102, D105–110 and D115–121.
Design only. No app proof or performance measurement yet. See the [spine](../00-spine.md) and
[decisions](../decisions.md).

LoopCraft maps the shared driver to a channel rack, pattern notes, a playlist and mixer inserts.
There is no LoopCraft checkout in this workspace. All source paths, symbols and behaviour below come from
the [LoopCraft study](../../redesign/apps/loopcraft.md) and
[audio adapter survey](../../redesign/pair/adapters-audio.md)
at `ecb7062f08eaf81a3342d738ec7a806f8eb5dfba`. Verify them before implementation.

## 1. Snapshot

All rows are from the study and await source verification.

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

## 2. Kinds hosted and slots

Generate `offers/loopcraft.desktop.json` and `offers/loopcraft.web.json` through the [adapter](../adapter.md).
These rows describe the desktop plan. Difficulty runs from local S to cross-pipeline XL.
For web retain only [independently qualified routes](../engine.md#123-browser), including a
separate test for session calls. Withhold live audio, saved folders and native variants.
Require qualified offline processing and a proven sink for bounce. A reviewed host download
can give the user a copy without confirming delivery.

| Kind | Slot | Built-in site the adapter mirrors | Level | Difficulty |
|---|---|---|---|---|
| `audio.instrument@1.0` | Channel rack generator | `Channel::plugin`, `PluginKind::HostedInstrument` in `crates/project/src/plugins.rs`; `hosted::Plugin` | L1 | XL. Ticks to samples, voices, multi-out, streaming |
| `audio.effect@1.0` | Mixer insert effect slot | `PluginKind::HostedEffect`; `crates/audio/src/hosted.rs` | L1 | L. Same seam as hosted effects, sidechain new |
| `audio.effect@1.0` | Analyser in an effect slot (Wave Candy class) | Built-in analysers in `crates/project/src/plugins.rs` | L1 | M. Feeds to host widgets |
| `note.effect@1.0` | New `Channel::note_fx` chain before the built-in arp and echo | `ChannelSettings` arp and echo, `crates/project/src/settings.rs` | L1 | L. New slot and note IDs |
| `asset.bank@1.0` | Indexed instrument and effect presets | `ui-egui/src/plugin.rs` | L0 | S |
| `asset.preset@1.0` | Generic editor preset menu | `crates/ui-egui/src/plugin.rs` | L0 | S |
| `asset.theme@1.0`, `asset.keymap@1.0`, `asset.template@1.0` | Appearance, shortcut editor, new-project templates | New shared shell after A1 | L0 | S after A1 |
| `asset.source@1.0` | Bundled and picked samples, typed import | `crates/project/src/plugins.rs` sample references | L2 | M |
| `command@1.0` | Piano roll Tools menu, channel rack context menu, step row | `crates/engine/src/pianoroll.rs`, `crates/engine/src/commands.rs` | L2 | M. Ghost-note preview |
| `job@1.0` | Offline separation analysis and clip jobs | `crates/engine/src/jobs.rs:70` | L2 | M. Worker progress via session queue |
| `ui.inspector@1.0` | Custom view in the plugin window | `crates/ui-egui/src/plugin.rs` | L2 | M |
| `ui.panel@1.0` | Dock panel (control surface, notebook) | Shared docking after A1 | L2 | M after A1 |
| `ui.param@1.0` | Custom cell in the generic editor | `crates/ui-egui/src/plugin.rs` | L2 | S |
| `hook.event@1.0` | After save, after render | `Session::execute` journal | L2 | S |
| `io.importer@1.0` | Project import (mobile project codec) | `sanitise` path | L2 | M. Output passes `sanitise` |
| `asset.model@1.0` | Local inference weights | New kit Plugins window | L0 | M |
| `audio.effect@1.0` | Playlist clip effect for a bound editor | `crates/project/src/lib.rs`, `RenderJob` | L1 | L |
| `ui.page@1.0` | Clip-editor and instrument-window pages | `crates/ui-egui/src/plugin.rs` and playlist | L2 | L |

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
| `clip@1.0` | `audio.effect` on playlist clips | L1 |
| `clip@1.0` | `job` for a placed clip effect | L2 |
| `preview@1.0` | `command` on a private edit | L2 |
| `batch@1.0` | `command`, `job`, `io.importer` on reviewed items | L2 |
| `inference@1.0` | `job` for offline audio analysis and separation | L2 |

The [kind definitions](../kinds.md) govern ports. A note effect has no sound output. Keep meter feeds,
multi-bus outputs and voice modulation on the sound-producing kinds. A clip editor belongs to the effect.
Its L2 page uses the host's `clip-editor` slot. LoopCraft has no lane, general-purpose page or exporter slot.
No `scripts@1` in the core (D94). Network, local-service and device brokers are refused. Host controller
learn can supply routed values. Guests cannot scan devices, load other plugins or execute a document script.
No other kinds or extensions are offered.

## 3. The audio contract in LoopCraft

Map the one [SDK](../sdk.md) `Audio` trait onto the [shared driver](../adapter.md). `layout` is resolved
at build time. `prepare` builds a generation off the callback. `process` receives preallocated planar buses
and generated events. `reset` clears signal state. `restate` consumes committed state at a block boundary.
`voices` reports active voices. Each placement keeps a pinned instance. Never checkpoint signal state.

### 3.1 Time and transport

Convert the study's 96 ticks per quarter through the same tempo map for live and offline playback. Compute
absolute sample positions before rounding to the nearest sample. Schedule each event once in a half-open block.
Split at a pattern or playlist wrap and reset discontinuous playback on a seek or switch. Use `Transport` for
tempo, signature and position changes. A split cannot shorten the device period.

### 3.2 Notes and expression

Preserve a stable note ID inside the pattern. Give each sounding occurrence its own identity, including
overlapping copies of one pattern. Use the kit's generated `Event` records and equal-offset order. Convert
`pan` to pan expression and `fine` to note tuning in cents. Map a slide to `Expression::Pitch`
on its original sounding ID. Add this to tuning only once. Require an explicit mapping of the native
curve and units before offering slides. Test two overlapping pattern copies with different pressure
channels and slide targets. Consume `NoteEnd` at the host. Use the [SDK event rules](../sdk.md#59-audioeffect-audioinstrument-noteeffect)
for raw input, ramp phase and per-direction limits. Bind automation by parameter ID. Keep modulation separate.

### 3.3 Note effects in the channel

Run note effects before the built-in arp and echo, then deliver their validated output to the instrument.
Track remapped note ownership. On overflow, stop, seek, bypass, fault or removal release owned notes without
disturbing another source's equal pitch. Keep same-block chains on the guarded path. A note effect can analyse
a key through `AudioLayout::side_input()`. Route note triggers to effects through `AudioLayout::note_input()`.
Keep one note output per effect. LP015 and LP017 need multiple routed destinations.
LP017 would also need a stable group field on each occurrence. Two notes of the same
pitch may target different instruments. Separate mixer returns cannot route the strikes.

### 3.4 Control outputs

Route an offered control port to a checked `Target` at the start of the following block, matching the Peak
Controller. Reverse the channel order to verify the delay stays unchanged. A live offset creates no undo step.

### 3.5 Sidechain and multiple outputs

Check routes for cycles and pass key arrivals to `audio/src/pdc.rs`. Route all selected instrument returns
in one reviewed command. Undo removes the new routes together. Use the same compensation for bypass and export.
For [LP050](../needs/checks/audio-workflows.md#three-distinctions-that-change-the-test) feed the
voice to the insert's main input and the external carrier to `key_input()` under `sidechain@1`.
Delay either branch and test alignment. Disconnecting a required carrier must show a missing route.

### 3.6 Determinism

Keep the built-in-only project fingerprints. Save the seed, parameter IDs and prepare inputs. Require the
same bytes on the same engine for identical requests. Across engines compare within `audio.agreement`
(−120 dBFS), including decay. Report the host flush mode at `prepare`. Use `craft::dsp` software flushing on web.

## 4. Real-time design

Use [engine §11.6](../engine.md#116-live-audio-timing) as the only timing rule, including D109.
Pass the same `DeviceCycle` across a pattern wrap and aggregate elapsed spans before metering. A wrap cannot advance a control output early. Keep valid late output for an open destination and mark the overload on the advisory
peak and 99th-percentile meter. Lateness never bypasses. When output is absent, take the engine's aligned dry
path, silence for an instrument or input notes for a note effect. Show stop and trap bypass through
`Hosts::failure`. A failed offline block stops the render. Use [offline render](../engine.md#117-offline-audio-and-cancellation)
for `RenderJob`. Compare a range after a pattern repeat with the matching slice from reset. Cancel during
tail drain and verify no file or stale progress reaches a replacement job.

| Stage | Proposed mapping from the study |
|---|---|
| Prepare | Bind `AudioHost` units at `Hosts::build` and `Renderer::basis`. Admit 32-bit Wasm `memory_max` under `memory.declared` (up to 4 GiB on desktop, subject to web engine and pool limits on web) and the target pool. Touch and reserve committed memory before arm. |
| Install | Swap ready generations with `Renderer::install` at a block boundary. Retire old state off-thread. |
| Live | Replace the hosted dispatch in `audio/src/hosted.rs` with guarded kit dispatch. No allocation, wait, lock, logging, I/O or host service in `process`. The renderer must not skip a placement because the editor holds a lock. |
| Latency and tail | Plan delays per join and keep them on bypass. Preserve `Tail::Frames` in `RenderJob`. Require a finite end for `Tail::Infinite`. |
| Web | A future live route needs an install-time metered module. Qualify device-cycle clocks, CPU stop, residency and bridge cost before live use. Otherwise offer qualified offline work only. Worker Jobs and UI scheduling stay outside the callback. |
| Desktop native | Require a grant and a [qualified helper](../native.md). Use `helper.count` (one 64-bit helper per package per document), `helper.memory` (512 MiB default) and `helper.threads` (1 worker by default, up to half the cores and at most 8 workers). Admit declared resources as a placement arms. A second placement of the same package cannot use that pinned helper. Qualify a separate Wasm path or decline the new arm (D117). Require real-time scheduling and device workgroup membership where available, otherwise offline only. |
| Helper timing | Require one fixed quantum per device cycle or decline live native. Present block N in block N + 1 without waiting. Add one block per serial node to the delay plan, including bounce. Discard a helper result after its presentation slot. |

Use [bank version 1](../persistence.md#bank-index-version-1) and [engine §6.6](../engine.md#66-stream-pages-streaming1).
Keep the full set order, even for repeated digests. Verify every candidate before swapping the program.
Exercise [Bells](../sdk-examples.md#l-bells-a-streaming-instrument-with-a-preset-bank) through
a rack channel, two pattern occurrences and playlist export. Check a swapped file, a split fade,
a fractional read with no new samples, a refused release burst and revocation after staging. Meter
capacity and disk separately. A changed source needs rebind. A cancelled offline wait cannot publish.

Remove the foreign scanner, loaders, main-thread pump, editor and installed-plugin commands in `crates/plugins`
and `engine/src/hosting.rs`. No foreign binary runs via the kit or a separate menu. Preserve old references as
inert unavailable data. Route built-ins directly and all Craft entries through the kit.
A3 depends on A11. Check a hosted rack generator used by two patterns and an insert used
by the master. Remove discovery, install, editor and rescan from commands and menus.
Test offline export and the browser stub. Legacy automatic dry pass-through cannot
represent an unresolved effect. Require [matching coverage](../persistence.md#15-old-documents).

## 5. Document API

Use one `notes` view with a pattern `NoteTarget`. Map channel, pattern, playlist occurrence and selection to
the pinned revision. A step is a note. The same `NotePatch` handles strum, quantise, riff insertion and slicing
into a pattern. Show ghost notes, check every changed span and use one `Session::execute`. Editing a pattern
affects all occurrences. Make the shared target clear before adoption. Use `automate` for lane intervals and
`route` for checked bus changes. Keep channel links, scale settings and playlist conventions in classified app
commands. Preserve `sanitise` invariants. Never give a processor command dispatch.

### Revision 2 adapter boundaries

Follow [adapter §3.1](../adapter.md) and [document API §7.7](../document-api.md). Paths within crates refer
to their `src` directories. All mappings are proposals based on the study in section 1.

| Level | App owner | Work |
|---|---|---|
| Before L0 | `Project::sanitise` and the project reader | Apply the format gate in section 7 before typed decode or repair. Preserve unknown records without activation. |
| L0 | `ui-egui/plugin.rs` and the shell after A1 | Mount the kit Plugins window, offline `.craftlicence` import, entitlement status, model validation and inert bank index. |
| L1 | `Hosts::build`, `Renderer::basis` and `Renderer::install` | Prepare `AudioHost` units, prebind `StreamSlot` resources and automation, adopt at a block boundary and retire off-thread. Supply the kit headless runner. |
| L1 | `Project`, playlist clips, `project/plugins.rs` and `RenderJob` | Attach typed data and blob references to placements. Supply source fingerprint, source range and time map. Bind only validated resources at preparation. |
| L1 | `engine/jobs.rs::RenderJob` and the playlist render path | Give `Guarded` the full dependency scope for each output. Stage a bounce or stem set as one `Publication`. |
| L2 | `Session::execute`, `Pattern::notes`, `engine/pianoroll.rs` and `routing.rs` | Pin the revision for `query.project::<T>()`. Expire unpinned `query.page()` leases on advance. Validate `NotePatch`, lane spans and route cycles on a private draft. |
| L2 | `engine/jobs.rs`, `Session::poll_jobs` and `Session::execute` | Map checkpoint commits to one run undo group and route progress to the shell. Use the kit compute context for offline inference. Keep completed units separate from the open unit. |
| L2 | `ui-egui/plugin.rs`, `project/plugins.rs` and `engine/jobs.rs` | Page local libraries and thumbnails, route drops to import and connect the broker picker. Resolve `cx.location(name)` after user start. Store only the name and content digests in the project. |
| L2 | `Project`, `Session` and the rack browser | Supply project, library and user scope IDs to `cx.store`. Separate evictable analysis caches and durable sample indexes. Mount usage and Clear. Keep sensitive derived data in its inherited scope. |
| L2 | `ui-egui/plugin.rs`, playlist and piano roll | Bind a draft or placement page to the same pending values as the editor. Render `ui.preview` on the host. Give no sample access through display. |
| L2 | `RenderJob`, `engine/commands.rs` and `Session::execute` | Route reviewed output through the broker. Stage imports and report losses before adopting a native edit. |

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

**Prerequisite (change A1).** LoopCraft uses egui 0.36.2 from crates.io and has no craft-ui, craft-behavior or shared
theme (from study, not verified). Kit views, the generated parameter view and the Plugins window are craft-ui code.
LoopCraft must move to the suite's egui fork and craft-ui before L0. Without A1 only headless proofs (renders,
saves, fingerprints) can run.

| Surface | Where (from study, not verified) | Design |
|---|---|---|
| Plugin window | `crates/ui-egui/src/plugin.rs` generic editor | Kit generated view first, then `ui.inspector`, then feeds; the channel-settings strip stays LoopCraft's |
| Channel rack | Rack rows | Craft instruments show like built-ins with a package badge; missing packages show a placeholder row |
| Piano roll | Tools menu | `command` entries with a parameter form and ghost-note preview; commit is one undo step |
| Mixer | Insert effect slots, meters | Craft effects with inline feeds; latest valid records at display rate |
| Custom views | `ui.inspector`, `ui.param` | Canvas curves, envelopes, XY pads and keyboards (LFO Tool and ShaperBox class); each control registers a `widgets::hit` automation ID so MCP agents can drive it |
| Dock panels | After A1 | `ui.panel` with placeholders when the package is missing |
| Never replaceable | — | Plugins window, consent sheets, routing, bypass, fault badges, save prompts |

Use `Bind::Placement(id)` on `clip-editor` and `instrument-window` pages. A command that opens a draft page
ends its turn with `cx.open_page(page, Bind::Draft(draft.id()))`. The host keeps the pending transaction, shows
the same preview in the editor, commits once on OK and discards it on Cancel or conflict. Use a private
host question for ghost-note preview. Synthetic input cannot approve grants or a publication.

## 7. Persistence

Gate the project format before `Project::sanitise`. Change the newer-version repair to refusal. A version bump
alone cannot protect against a reader that resets the version. Give projects carrying kit or inert hosted records a new outer
envelope the old reader rejects before reaching repair. Require previous-reader refusal before allowing saves.
Before repair retain the original hosted kind, identity, state text, sample links and owner.
Keep writing the legacy representation for unchanged built-in-only projects. Preserve unknown frames through
copy, save, recovery and undo. Never store grants or start a guest on open.

Store the [framed placement](../persistence.md) on each rack generator, insert, note slot or playlist effect.
Keep `Target::Placement` keyed by placement and parameter IDs. Index targets remain for built-ins. Preserve
unknown lanes and show unresolved links. Copy a program by value and share immutable blobs by digest.
A missing bank alone leaves applied values intact. Repair unresolved content through fresh authorization. A filename cannot substitute for a content digest.

The clip editor is an `audio.effect` with `clip@1`. A sibling Job reads the [bound map](../sdk.md#bound-audio-clip)
and scans source ranges in order under `common::OwnFrames`. Check two pattern repeats share one scan and
a clip move invalidates any in-flight commit. Under `common::OwnData` write the model with `tx.set_placement_data`
and large pages with `tx.placement_blob`. Check the same installation and package. Require `media.read` and
`document.edit` for other sources and edits. Compare stamps at commit. Split and duplicate share source-keyed
analysis but create independent owners. Trim, slip and move preserve it. A retime needs a source-keyed
declaration. Mark a relink or upstream change stale. Use `cx.data_state()` and badge stale or missing results.

Freeze through `RenderJob` with range, input digests and all affected outputs. Missing audio uses an exact
freeze or silence. Keep source notes. A missing note effect uses a saved result or resets and passes input
with notice. User bypass is explicit. Block delivery without valid coverage.

## 8. Required changes

Keep `adapter.lines` (2,500 handwritten non-test Rust lines) separate from the renderer, format and UI move.
Reuse the kit changes in [SoundCraft §8](soundcraft.md). The following sites need local source verification.

### 8.1 craft-libs

Share real-time ring primitives and the kit's note mapping with SoundCraft. Keep the wire `NotePatch` in the
shared document API. Run one quantise package against equivalent notes in a region and a pattern.

### 8.2 LoopCraft

| # | Change | Files | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| A1 | Move to the suite egui fork, craft-ui, craft-behavior and the shared theme | `crates/ui-egui`, `apps/loopcraft`, `Cargo.toml` | XL | Every kit view | Existing UI tests pass; screenshots match within the suite's tolerance |
| A2 | `crates/plugin-adapter`: offer, slots, binding to the kit audio driver | New crate | M | All Craft kinds | Conformance suite passes; offer lists the slots of section 2 |
| A3 | Remove foreign dispatch and use kit units; preparation in `Hosts::build`, adoption in `install` | `crates/project/src/plugins.rs`, `crates/audio/src/hosted.rs`, `realtime.rs` | M | L1 audio | Counting allocator: zero audio-thread allocations while adding 50 Craft inserts during playback |
| A4 | Owned per-session parameter descriptor snapshot beside the static tables | `crates/project/src/plugins.rs`, `crates/ui-egui/src/plugin.rs` | M | Generic editor, MCP, automation for Craft parameters | MCP sets a Craft parameter by ID; the editor and render agree |
| A5 | `Target::Placement` with sample-accurate ramps from automation clips | `crates/project/src/lib.rs:331,516`, `crates/engine/src/routing.rs:355` | M | Automation that survives reordering | An upgrade that reorders parameters keeps every lane on its parameter |
| A6 | Tick-to-sample event scheduler with note IDs, `pan`/`fine`/`slide` as expression | Renderer, `crates/project/src/lib.rs` | M | Instruments and note effects | A note at tick 48 at 120 bpm lands at sample 12,000 at 48 kHz in every block size |
| A7 | `Note.id` and `Note.expr`; MPE input | `crates/project/src/lib.rs`, `crates/midi`, `midi_in.rs` | L | MPE instruments | Two overlapping equal keys keep separate bends; old projects keep their fingerprints |
| A8 | `Channel::note_fx` chain with note ownership | `crates/project/src/lib.rs`, renderer, `settings.rs` | L | Arps and chord tools | No stuck note after stop, seek, overflow, bypass or a forced trap |
| A9 | Control outputs linked to targets, applied next block | `crates/engine/src/controllers.rs`, `apply_automation` | M | LFO and envelope tools | A 1 Hz control on a cutoff matches the reference shifted one block, in any track order |
| A10 | Sidechain key routing and multi-out instrument routing command | `crates/engine/src/routing.rs`, `pdc.rs` | L | Keyed effects, multi-out drums | 8-output drum lands on 8 inserts aligned; key path compensated ±1 sample |
| A11 | Gate the envelope before repair and keep missing records | `crates/project/src/sanitise.rs:256`, project IO | M | Safe saves | A project from a newer build is refused; a missing package's record round-trips byte for byte |
| A12 | Latency-matched bypass and fault states in the mixer and rack | Renderer, `Hosts::failure`, UI | M | Safe failure | Bypass on a 1,000-sample insert keeps a parallel click aligned |
| A13 | Piano-roll and step `command` hosting with ghost-note preview; `Command.expose`; fuzz coverage for plugin commands | `crates/engine/src/pianoroll.rs`, `commands.rs`, `crates/engine/tests/fuzz` | M | L2 note tools | Commit then undo returns an equal project; fuzz with plugin commands keeps `sanitise` invariants |
| A14 | Kit Job units on the job queue with a web worker | `crates/engine/src/jobs.rs:70-441` | M | Separation analysis | Cancel drops the open unit. One undo removes all completed edits. |
| A15 | UI: Craft groups in rack and mixer menus, plugin window with kit views, placeholders, Plugins window entry | `crates/ui-egui` (after A1) | L | L1 and L2 UI | Keyboard-only insert, edit, bypass and remove of a Craft effect |
| A16 | Fingerprint guard: CI renders `tests_exact.rs` and `tests_realtime.rs` with the adapter compiled in | Tests | S | Determinism stays provable | Fingerprints equal to the pre-change revision |

## 9. Reference plugins

Use the [100 LP checks](../needs/checks/audio-workflows.md#loopcraft-patterns-and-playback)
for individual inventory tasks. All LoopCraft bindings still need a source check.

Use the [audio study](../needs/audio.md) and its [independent check](../needs/checks/audio.md), section 4.
There is one shared set of 30 products. Compare each local rewrite against this host, including the proposed
additions. The checked baseline is 5 buildable, 13 with loss and 12 blocked. Performance, vendor file compatibility
and activation are separate proofs. The [speed study](../needs/audio-proof.md) supplies workloads, not results.

**After the [audio review](../needs/checks/audio-contract.md), 8 buildable, 17 with loss, 5 blocked.**
The 13 rows explicitly tagged LP in the study headings account for 3 buildable, 8 with loss and 2 blocked.
The LP rows are 01, 09, 11, 12, 15–17 and 23–28.
Shared rows count once within this plan. Do not add the two apps' totals. Row numbers refer to study section 3.

| Row | Result | Contract or remaining loss |
|---|---|---|
| 01 · Pro-Q 4 | With loss | Local EQ and key input. No bus taps. No linked instance editing or shared internal spectra. |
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
| 22 · Atmos Music Panner | Blocked | No spatial slot or external renderer. D67 refuses that connection. |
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

Reuse the [SoundCraft fixtures](soundcraft.md) byte for byte. Verify their routes against the study first.

1. **Keyed EQ.** Automate a gain step, delay the key upstream and compare aligned clicks after bypass and reorder.
2. **Expressive synth.** Overlap equal pitches, release one and verify the other keeps its own bend. Swap a bank.
3. **Chord sequencer.** Wrap at a tempo change, fault with notes held, then write and undo the same `NotePatch`
   in a pattern. Reverse track order and check the control output arrives in the following block.
4. **Streamed drum kit.** Use eight aligned outputs. Inject a stale page after a program change, revoke the root
   and force a cold seek. Check fades, releases and refusal of incomplete final sound.
5. **Pitch editor.** Split through an edited note, move one half and relink the other. Compare a valid rendition
   with a full render. Undo, cancel a pending edit and reopen without the package.

## 11. Risks and open questions

The source study may be stale. In particular, verify the version gate, UI dependency, render partitioning and
existing slide curve. Compare the curve sample by sample with the host glide. Measure file growth and edit latency
on a 50,000-note pattern. Preserve existing fingerprints for projects using only built-ins.
Measure staged bytes separately from cursor progress, misses, preload residency and callback scheduling.
Use the revised [proof set](../needs/audio-proof.md#5-the-proof-set).
A test must distinguish a completed late block from a missing helper reply and a trap.

## 12. First work packages

EffectCraft comes first. Reuse its inert open and revocation fixture, offer generator, headless runner, permission
gate, placement and blob round trip, bound drafts and guarded publication. Reuse SoundCraft’s driver and captures.
Use [audio-proof §5](../needs/audio-proof.md) for the P1–P21 fixtures, rate and block matrix, ragged calls,
durations and proposed comparisons. Interleave guarded Wasm and full-vector native builds of the same source on
two CPU families. Record the ratio, median, p99.9, maximum, faults, dropouts and actual output for each case.
Use the study’s workload targets to assess feasibility. Only [engine §11.6](../engine.md#116-live-audio-timing)
controls playback.

1. **Protect the project first.** Verify study paths and A16 built-in fingerprints. Gate the project format
   before repair and finish A1.
   Install a local bank without execution, preserve an unknown placement through recovery, require old-reader
   refusal and prove the driver detects a deliberately wrong sample.
2. **First guarded insert.** Run P1–P3, P8, P11, P17 and P20 in the rack and mixer.
   Check call floor, filter, decay, reverb, event positions and armed memory. Require no growth, waits or
   allocations. Force a late return, a trap and preemption separately. Under D120, P17 keeps a valid late result only for its authorized open slot.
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
