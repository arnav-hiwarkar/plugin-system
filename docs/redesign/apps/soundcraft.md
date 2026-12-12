# SoundCraft plugin design from Logic Pro and Pro Tools workflows

The [inventory](soundcraft.tsv) covers 100 Logic Pro ecosystem workflows, SC001–SC100. The [Pro Tools supplement](soundcraft-protools.md) covers [100 more cases](soundcraft-protools.tsv), PT001–PT100, in SoundCraft’s own target ecosystem. This is a design study. No cross-format compatibility, app proof or performance result is claimed.

## 1. Scope and method

- Local `.craftplugin` files, Wasmtime first. The host owns the mixer, graph, device, session and UI. The optional native helper is unavailable until containment and deadline proofs pass on each platform. Existing foreign audio formats need a separate qualification decision. Guests have no network access. Marketplace, catalogue and signing remain deferred.
- Clean-room evidence comes from public guides, vendor product pages and first-party Craft sources. Product names are research references. No outside SDK, GPL code or proprietary install was used.
- **Source refresh.** The initial survey used `865baa99f1936130376a081029d536d8024c08d2`. The [current SoundCraft snapshot](https://github.com/storytold/soundcraft/tree/6d26c3317e52ffeee9b5b4bf55086c2207a1b4f5) at `6d26c3317e52ffeee9b5b4bf55086c2207a1b4f5` contains 387 additional commits. I compared the trees and checked the relevant code at this head. Both `Cargo.toml` and `Cargo.lock` resolve [craft-libs](https://github.com/storytold/craft-libs/tree/33da5638d0064983fb747f023e9b7e7e5aec3ada) at `33da5638d0064983fb747f023e9b7e7e5aec3ada`. The format observations below use that revision.
- Earlier questions came from `docs/reference/studies/apps-native.md` §§2 and 7 and D-SUITE §§2.9, 2.10 and K10 in plugins-home. The fresh source changes the answer for realtime scheduling, offline latency, session survival and window behavior.

## 2. Row selection and source quality

| Kind | Rows | What they are |
|---|---|---|
| `builtin` | 36 (SC001–SC035, SC037) | Logic Pro's bundled instruments, effects, MIDI effects and host features that set user expectations: PDC/Low Latency, Plug-in Manager validation, Atmos, control surfaces, AU hosting |
| `plugin` | 57 (SC038–SC044, SC049–SC056, SC058–SC099) | Real third-party plugins sold or given away for Logic Pro (AU) and other hosts |
| `suite` | 5 (SC045–SC048, SC057) | Multi-module products (iZotope Ozone/Neutron/Nectar/RX, Arturia V Collection) |
| `integration` | 1 (SC036) | Logic Remote: a companion app that drives plugin controls |
| `adjacent` | 1 (SC100) | RNBO: a tool that exports patches as plugins. Labelled stress case for packaging |

- **Real extension count.** 62 rows are third-party extensions (57 plugins and 5 suites). 36 are host
  built-ins, 1 is an integration and 1 is adjacent. The ecosystem is large, so no padding with small
  modules or scripts was needed.
- **Why these rows.** They cover each job a Logic user hands to plugins: instruments (sampled, synthesised,
  modelled, multi-out), insert effects, sidechained dynamics, MIDI effects and generators, analysers,
  clip-attached editors (ARA-style), offline repair and separation, nested plugin hosts, script runtimes,
  hardware inserts, spatial audio and control surfaces. A row was dropped when an earlier one already
  carried its stress (for example only one Waves compressor, and FabFilter Pro-DS was dropped).
- **No popularity ranking.** Inclusion does not claim market share. No ranking was used.
- **Source quality.**
  - Apple sources: the Logic Pro for Mac *Effects* and *Instruments* user-guide PDFs
    ([effects](https://help.apple.com/pdf/logicpromac-effects/en_US/logic-pro-mac-effects-user-guide.pdf),
    [instruments](https://help.apple.com/pdf/logicpromac-instruments/en_US/logic-pro-mac-instruments-user-guide.pdf)).
    Both were downloaded and text-searched: every built-in named in rows SC001–SC020 appears in one of them.
    The rest use the Logic Pro User Guide pages, each fetched with HTTP 200 and the right page title. Examples:
    [plug-in latencies](https://support.apple.com/guide/logicpro/work-with-plug-in-latencies-lgcpe11997ba/mac),
    [Plug-in Manager](https://support.apple.com/guide/logicpro/use-the-plug-in-manager-lgcp9e26ef17/mac),
    [MIDI plug-ins](https://support.apple.com/guide/logicpro/use-midi-plug-ins-lgcef1c11e8f/mac) (its text
    names Chord Trigger, Modulator, Note Repeater, Randomizer and Scripter), and
    [Scripter](https://support.apple.com/guide/logicpro/use-scripter-lgce728c68f6/mac).
  - Vendor pages: 88 of the first candidate URLs returned 200, and every 200 URL used was re-checked for
    redirects to a home page. Some vendor sites rate-limited or blocked automated fetches (HTTP 429/403):
    Native Instruments, iZotope, Universal Audio and Spitfire. For those, the URL is the one the vendor's
    own site returned in a domain-restricted web search (SC045–SC053, SC071, SC082). Those rows are
    search-verified, not fetch-verified.
  - Detail limits: Antares' own [ARA2-in-Logic help page](https://help.antarestech.com/hc/en-us/articles/41115595800084-How-to-Use-Auto-Tune-Pro-as-an-ARA2-Plug-In-in-Logic-Pro)
    says Logic must run under Rosetta on Apple Silicon for that mode. Clip-attached editing in Logic is
    therefore real but uneven across vendors. Our design does not depend on any vendor's protocol.

### Pro Tools adds different acceptance criteria

SoundCraft's [parity study](https://github.com/storytold/soundcraft/blob/6d26c3317e52ffeee9b5b4bf55086c2207a1b4f5/docs/plugin-parity.md) names Pro Tools Ultimate as the target. These comparisons establish additional acceptance criteria. The supplement counts separately and can overlap with Logic products.

| Workflow and evidence | What the shared contract must express | SoundCraft proof |
|---|---|---|
| [Pro Tools offline processing](https://apps.avid.com/ProToolsHelp/version2024.10/enu/Content/Pro%20Tools%20Reference%20Guide/Part8_Processing/AudioSuite_Window_Footer.htm), SC048 and SC027 | Separate audition from commit, describe individual clips versus continuous selection and bound the extra source material on both sides of a selection. A preview bypass affects monitoring only. | Process two separated clips, audition dry, commit wet, trim into the granted handles, then undo. No unauthorized surrounding audio is read. |
| [Pro Tools monitoring paths](https://apps.avid.com/ProToolsHelp/versioncurrent/enu/Content/Pro%20Tools%20Reference%20Guide/Part9_Mixing/DSP_Mode.htm) and [delay compensation](https://apps.avid.com/ProToolsHelp/versioncurrent/enu/Content/Pro%20Tools%20Reference%20Guide/Part9_Mixing/Delay_Compensation.htm), SC033 | Qualify a whole monitored route, including buses, sends, worker lookahead and instrument latency. Distinguish live input, playback and offline capabilities. Hardware acceleration is a property of the host. | Arm a track, punch in and out, and compare the aligned recorded click and monitor route. Show any unavailable insert before monitoring begins. |
| [Pro Tools editing and immersive mixing](https://www.avid.com/pro-tools/whats-new), SC034, SC064, SC075, SC097 | Clip-attached analysis, persistent editable results and a channel/object layout belong to distinct operations. The app owns renderer and monitoring policy. | Reopen a vocal timing edit without its processor, preserve the data and identify the missing result. Verify a monitor-only processor never prints into the stem. |

## 3. What SoundCraft does at 6d26c331

Paths in this section start at the SoundCraft repository root. The most consequential change since the first survey is that **the marked audio callback never dispatches strips to Rayon**. Waiting for a helper or running guest code synchronously there would reintroduce the priority inversion that the app deliberately removed.

| Area | Source and behavior to preserve |
|---|---|
| Processor and parameters | `crates/dsp/src/lib.rs:35–170,195–316` defines static `PluginInfo`, normalization, formatting, `Plugin: Send`, preparation, offline mode, planar process, transport, latency, tails, offset MIDI, sample source, editor and independent state reader. The new `Plugin::idle` permits blocking control work between calls during offline rendering. `crates/dsp/src/plugins.rs:20–53` lists 28 processors and 3 instruments. |
| Existing formats | `crates/{clap,vst3,au}-host` and `crates/mix/src/instances.rs:9–126` recognize CLAP, VST3 and AU in process. The AU host identifies missing editor and auxiliary bus support in `crates/au-host/src/lib.rs:28`. Preserve existing sessions and account for platform limitations. These formats establish no safe native mode for a Craft package. |
| Lifecycle | `crates/playback/src/callback.rs:1255–1295` prepares instances on the control side. `crates/playback/src/lib.rs:46` supplies a 512-frame block bound. `crates/mix/src/lib.rs:227–239` adopts and retires prepared instances. `create_instance_for` sets offline mode before preparation and records a refused state. |
| Scheduling | `crates/mix/src/threads.rs:31–52` runs marked realtime strips serially. Native offline work with at least four strips can use Rayon. Web executes serially. `crates/mix/src/stream.rs` adds bounded cached source blocks, cue hints and a read-ahead worker. Streaming and materialized sources must both support analysis. |
| Automation | `crates/mix/src/strip.rs:584–633` merges insert lanes by parameter ID and sends changes at block start. Instrument slots do not inherit insert automation. `apply_values` can resize storage when the parameter count changes. `crates/mix/src/send_automation.rs` separately handles send timing and source age. Its finer timing does not make insert parameters sample-accurate. |
| Compensation | `crates/mix/src/strip.rs:89,453,570–582` caps reported latency at 1,048,576 samples. `crates/mix/src/lib.rs::idle_plugins` and `crates/mix/src/offline.rs:96–128` revisit latency after processing. The first offline block can be reset and rendered again up to a bounded count. Continued instability logs a warning. |
| Failure | `crates/mix/src/strip.rs:543–555` silences a non-finite block and marks the slot failed until reset. Failed inserts stop contributing latency. `crates/mix/src/tests.rs:727,771,792,1070,1574,1729` contains regression cases for invalid outputs, caps and delayed latency. These are existing tests located by inspection. |
| MIDI | `crates/mix/src/live_midi.rs` handles live input, owner tracking and sustain. `crates/clap-host/src/plugin.rs:18,98–134` reserves 128 event slots for releases. Preserve controller chase and release handling. The parity document's no-live-MIDI claim is stale. |
| Offline clip jobs | `crates/engine/src/cmd/audiosuite.rs:46–69,116–135` accepts built-ins, refuses foreign insert IDs and now uses a checked track render. `crates/mix/src/offline.rs:174–247` bounds clip-effect tails at ten seconds or a low-level cutoff. General insert tail scheduling is still missing. |
| Windows and scanning | `crates/ui-egui/src/plugin_windows.rs` distinguishes reusable and kept windows including focus changes. `app/plugins.rs::open_inserted` pairs the reusable window with the hosted editor. `panels/plugins.rs:21,282–307` handles controls and protected preset writes. `mix_window/plugin_menu.rs:117–162,260–273` searches cached CLAP/VST3 results with explicit scan buttons, enumerates AU, and still invokes scans in menu paths. `docking.rs:24` has six fixed panels. Preserve keyboard navigation, focus, presets and `window.plugin*` automation alongside the new manager. |

### What survives a save

**Known insert state survives through an explicit format field. Unclaimed ZIP payloads do not survive an app round trip.** This result follows from the actual pinned readers and writers.

1. `crates/model/src/lib.rs` re-exports `craft-scraft-format`. At the pinned revision, [mixer.rs](https://github.com/storytold/craft-libs/blob/33da5638d0064983fb747f023e9b7e7e5aec3ada/crates/scraft-format/src/mixer.rs#L432-L480) declares the plugin ID, parameter map, bypass, activation, preset, optional base64 state and sample source. The instrument field in `track.rs:300–302` uses the same Insert. `b64.rs:5–6` caps decoding at 64 MiB. Malformed and absent values both decode to `None`. The app's JSON session limit is 256 MiB in `crates/engine/src/io.rs:150`. A 64 MiB blob expands to about 85.3 MiB before the rest of the session.
2. `crates/engine/src/cmd/plugin_state.rs:43–104` stores opaque state without a separate undo or journal entry and contains a bare-session save/load test. `crates/ui-egui/src/app/plugins.rs:1–63` batches editor gestures and captures live state. `crates/playback/src/callback.rs:1226–1252` skips refused state during capture **until the editor opens successfully**, which clears that protection. The new kit must require explicit replacement of rejected state. Opening a panel alone must never authorize replacement.
3. [Session serialization](https://github.com/storytold/craft-libs/blob/33da5638d0064983fb747f023e9b7e7e5aec3ada/crates/scraft-format/src/session.rs#L770-L845) derives the minimum file version from features, rejects versions above 3 and deserializes into typed fields. Neither `Session` nor `Insert` has a catch-all map for arbitrary extra JSON fields. Unknown extension fields therefore lack a round-trip guarantee.
4. The [archive reader and writer](https://github.com/storytold/craft-libs/blob/33da5638d0064983fb747f023e9b7e7e5aec3ada/crates/scraft-format/src/bundle.rs#L46-L134) return the first root session plus a temporary file map. [SoundCraft's open path](https://github.com/storytold/soundcraft/blob/6d26c3317e52ffeee9b5b4bf55086c2207a1b4f5/crates/engine/src/io/bundle.rs#L52-L96) consumes only referenced audio and drops leftover entries. The next writer constructs a fresh archive from session JSON and source audio. A new `Plugins/` file would disappear. Limits are 10,000 entries and 1 GiB unpacked, plus the session limit.

**Design consequence.** Keep bounded small state in a versioned instance envelope. Use a first-class typed format addition for stable instance IDs, digest pins, sidechains, MIDI chains, clip attachments and any large blob table. Update the minimum-version computation when older readers would lose data or change the mix. Preserve verified opaque payloads without loading the guest. Store a content digest and bounded length for each attachment. Account for session-wide size across all instances before committing an edit. Do not treat unknown ZIP entries as executable or blindly preserve arbitrary archive contents.

### Remaining capability gaps

| Gap | Rows that need it | Today |
|---|---|---|
| Sidechain / key input bus | SC038, SC040, SC044, SC085 | No separate key bus on the common processor seam |
| Multi-out instruments | SC004, SC077, SC079, SC055 | `Route::Instrument` exists in the format, but no render use was found |
| MIDI effect role (MIDI in, MIDI out, before the instrument) | SC021–SC025, SC062, SC095, SC096 | No independent guest MIDI transformation slot before the instrument |
| Sample-accurate param ramps and modulation targets | SC024, SC042 | Block-rate, offset 0 |
| Tail used by realtime stop and bounce | SC041, SC069, SC070 | `tail_samples` exists but the mixer never calls it. Clip effects stop at 10 s |
| Observer role with a lock-free stream to a panel | SC009, SC016–SC018, SC049, SC090–SC094 | Generic processing seam exposes gain reduction. Built-in meters are host code |
| Clip-attached processors (timeline editors) | SC029, SC030, SC064, SC065, SC097 | No shared guest contract |
| Offline jobs on hosted or kit plugins, with progress and cancel | SC027, SC048, SC026, SC031 | Built-in AudioSuite only |
| Nested hosting through the host | SC014, SC072, SC087, SC089 | In-process vendor code may host anything |
| Hardware I/O plugins and latency ping | SC019, SC020, SC099 | No shared guest contract |
| Out-of-process native hosting and validation | SC032, SC037, SC071 | In-process hosts and UI-triggered scan paths |
| Cross-instance peer channel | SC046, SC076, SC084 | No shared guest contract |
| Plugin panels in the dock | SC009, SC016, SC049 | `Panel` is a closed `Copy` enum |

## 4. Proposed host and adapter changes

### Shared audio contract

Use the same [data-plane rules](../performance.md) for SoundCraft and LoopCraft, and the same offline clip analysis for FilmCraft and AniCraft. The shapes below illustrate the control and processing contracts. The kit generates typed bindings. Private ring indices, memory addresses and OS resources stay inside the host.

```text
Role = Effect | Instrument | MidiEffect | Observer | ClipProcessor
Prepare = { sampleRate, maxFrames, layout, mode, eventCapacity, scratchLimit }
Layout = { mainIn, mainOut, optionalKey, auxOut[], speakerRoles, objectMetadata }
Prepared = { algorithmicDelay, workerLookahead, tail, parameterSchema, stateSchema }
Block = { generation, sequence, firstSample, frames, inputs, outputLeases, transport, events }
Event = { offset, order, owner, payload: Note | Midi | Param | Ramp | ReleaseAll }
Completion = { generation, sequence, frames, outputs, emittedEvents, meters, status }
Tail = None | Samples(count) | Infinite
```

- **Engine.** Only vetted bounded host operations and fixed handoffs run inside the audio callback. General Wasm processing runs in a prepared worker with bounded single-producer/single-consumer rings. Native processing, if independently qualified, uses an isolated process and the same scheduling contract. The callback never waits, allocates, performs I/O, wakes a blocking primitive, compiles a guest or invokes a guest editor. Use preallocated, prefaulted buffers. Forbid memory growth during streaming. Offline work may wait on workers outside the audio thread.
- **Timing.** Resolve string parameter IDs to indices during preparation and keep IDs in the session. Stamp every block with its absolute position and generation. Reject stale, late or incomplete results. Sort events by sample offset and explicit tie order. The host owns overflow handling and retains a guaranteed release path per owner. A reset or seek invalidates old events. A full observer ring may discard meter frames but cannot lose control releases.
- **Compensation.** Prepare the entire graph, including lookahead, algorithmic delay, key inputs, sends, downstream strips and parallel paths. At 48 kHz, two 128-sample lookahead blocks alone add 5.33 ms. Disallow a live route that cannot meet the session's monitoring limit. A latency or schema change requests a new prepared generation off-thread. Publish only at a block boundary with matched dry and wet delay. A plugin never changes compensation unilaterally mid-block.
- **Failure.** Drop unauthorized or non-finite results before publication. For a missed effect block, crossfade to delay-matched dry audio. Ramp a failed instrument to silence and release owned notes. Preserve declared delay until the host publishes a new graph. A final bounce must report missing or failed processors and require explicit approval for any degraded output. Unstable first-block latency after the bounded retry policy is a visible export failure.
- **UI and state.** A fixed meter snapshot and a bounded analysis stream feed retained panels at UI rate. The UI sends gesture-scoped parameter changes through host commands. An instance reader or immutable worker snapshot supplies serialized state off the callback. A rejected state remains an opaque original, with recovery or explicit reset offered in the plugin window.
- **Permissions.** Grant only bound audio ports, selected clip intervals, explicitly chosen event lanes or designated observation taps. A clip grant excludes neighboring takes and handles unless requested. Import local assets through the host and expose immutable sample pages. Hardware, shell, network and library scanning are unavailable to guest code. A host-approved device route may supply ordinary audio data. No device handles are passed.

### SoundCraft integration

| Seam | Required change |
|---|---|
| `crates/dsp/src/lib.rs`, `crates/mix/src/instances.rs`, `crates/playback/src/callback.rs` | Register owned, versioned descriptors beside static built-ins. Add an adapter backed by prepared queues. Extend instance discovery, control-side prepare, adoption, retirement and state readers together. Updating the factory alone would miss the format-prefix filter in `instance_specs`. Key instances by stable ID, pin, layout and generation so a same-slot state replacement cannot reuse stale processing. |
| `crates/mix/src/{routing,strip,lib,send_automation}.rs` | Validate acyclic sidechain routes with pre/post-fader semantics, process instrument auxiliary outputs, and prepare compensation for every path. Preserve existing send timing. Reserve all parameter and lane storage before adoption. |
| `crates/mix/src/{midi,live_midi}.rs` and the pinned format | Add ordered MIDI effect slots before the instrument. Route incoming, generated and released notes by owner. Introduce an explicit instrument automation target instead of aliasing slot A. |
| `crates/mix/src/{clips,offline,stream}.rs`, `crates/engine/src/cmd/audiosuite.rs` | Expose read-only clip windows, independently bounded handles and analysis jobs. Freeze source identity, tempo map, trims, fades and processing order. Stage new media, then apply one revision-checked edit or discard everything. Keep I/O outside the callback. |
| `crates/ui-egui/src/{plugin_windows,docking,panels/plugins,mix_window/plugin_menu}.rs` | Add a registry-backed panel slot. Preserve reusable and kept editors and accessible focus. The shared manager handles local install, per-app approval, enablement, failed-state diagnostics and removal. Opening a session never silently enables a package. |
| `crates/engine/src/cmd` and the shared session format | Provide the same insert, bypass, routing, job, reset and inspection commands to UI and authorized automation. Read-only discovery never runs unapproved code. Save, autosave, duplicate, freeze and bounce all use a consistent pinned instance snapshot. |

### Foreign formats

The archived D-SUITE §4 lists third-party audio hosting as an open exception. Treat it separately from the native Craft entry point. Preserve the existing CLAP, VST3 and AU workflows until a replacement has proof for discovery, instruments, inserts, presets, state, automation, editors, offline latency and failure recovery. Use disposable sandboxed scanning, then dedicated isolated processing with host-owned shared buffers, no ambient network and no unrestricted nested loading. A process boundary alone does not establish confinement. If the operating system cannot enforce the profile, expose the capability as unavailable. No transition may silently substitute an in-process guest or remove a working legacy workflow.

## 5. Inventory families mapped to the proposal

| Family | Rows | Profile and host piece |
|---|---|---|
| audio | SC001–SC010, SC012, SC013, SC015, SC019, SC020, SC033, SC038–SC047, SC050, SC052–SC061, SC063, SC065–SC071, SC073, SC074, SC076, SC077, SC079–SC083, SC085, SC098 | audio-rt `Effect`/`Instrument`. Sidechain, multi-out, latency, tail, offline flag |
| observer | SC011, SC016–SC018, SC026, SC031, SC049, SC084, SC090–SC094 | audio-rt `Observer`, `AnalysisStream`, offline analysis jobs, dock panel |
| timeline | SC022, SC023, SC025, SC028–SC030, SC062, SC064, SC078, SC095–SC097 | `MidiEffect` and `ClipProcessor`, clip reads, proposals, timeline write commands |
| graph | SC014, SC051, SC072, SC086, SC087, SC089, SC100 | Plugin-internal graphs, `ParamListChanged`, nested chains planned and authorized by the host |
| automation | SC021, SC024, SC035, SC088, SC099 | Script runtimes inside Wasm, modulation targets, control-surface parameter pages, host-managed device routing |
| action | SC027, SC048 | Offline jobs with progress, cancel, undo |
| scene | SC034, SC075 | Multichannel layouts to 9.1.6, object metadata, monitor-only inserts |
| codec / data | SC037, SC032 | Native helper and validation records |
| panel | SC036 | Host surface. Guests expose parameter pages only |

## 6. Demanding workflows

| Reference | Author experience and host obligations |
|---|---|
| SC064 Melodyne, SC097 VocAlign | Select a clip or a guide/dub pair and attach an analysis editor. The job receives independently approved snapshots. Its note or timing model persists per instance. Request future ranges with lookahead. Cache by source identity, rate, channel layout, time map, clip edits, render order, state, implementation digest and quality. Recheck dependencies before applying a gesture. A missing editor retains the attachment and identifies any bypass. |
| SC038 Pro-Q 4, SC040 Pro-C 3 | Let the user choose a key track. The app validates cycles and compensation. Switching to a linear-phase variant prepares a replacement graph. The spectrum goes to a read-only stream. Deleting a required key leaves a visible unresolved route and never silently switches the detector to its own signal. |
| SC050 Kontakt, SC077 Superior Drummer | Import chosen sample assets, index under bounded jobs and prepare fixed voice and streaming budgets. Store references to immutable content, separate from private preferences. Voice stealing, late pages and unavailable samples need explicit behavior. Give each auxiliary output an independently routable host port. |
| SC070 Blackhole and SC069 Supermassive | A freeze can request an infinite tail. Keep the live state under transport control. Require an explicit finite export end and disclose truncation. Compute finite tails by path through the graph rather than adding every parallel branch. |
| SC072 StudioRack, SC087 PatchWork, SC089 Metaplugin | A guest can propose a chain of installed contribution IDs. The host independently resolves each child's digest, consent, ports, depth, cycles, latency and resource cost. Neither parent nor child inherits another's rights. A foreign binary that requires unrestricted loading remains unavailable under this policy. |
| SC019 I/O, SC020 and SC099 | The host owns the device and chooses ports. Expose only a separately enabled audio route with host-measured delay. Hardware-dependent output is unavailable during offline rendering unless the user provides a recorded replacement or chooses an eligible realtime route. |
| SC027 Stem Splitter and SC048 RX | An offline job uses approved local model assets with bounded memory and explicit progress. Stage the stems or repair versions, then publish them in one edit. Cancellation removes staging. A job cannot overwrite the source. |
| SC021 Scripter and SC024 Modulator | A bounded event transformation takes notes and sample-indexed transport and returns events or ramps for approved targets. Limit instruction count and output cardinality. The host, independently of the guest, releases notes on overflow, seek or bypass. |
| SC046 Neutron and SC084 smart:EQ | A host-owned group exchanges opt-in, bounded feature summaries for named instances with the same approved implementation in one session. Equality of a package's text ID cannot authorize access. No arbitrary peer channel, unrestricted track inventory or callback-time messaging is required. |

## 7. Further creative uses

- Turn a chosen voice recording into a timing guide for FilmCraft markers or AniCraft poses. Export only a typed cue set, then request destination-side confirmation.
- Let an offline harmonizer read a chosen score range and propose a new MIDI lane. Compare the result before committing. No armed input is needed.
- Attach a loudness report to a bounce with its exact processing fingerprint and rerun only when its dependencies change. Writing the report to session notes is a distinct user action.
- Reuse a selected automation curve as a LoopCraft envelope or a motion timing preset. Preview any quantization loss before insertion.

## 8. Required in-app proof

| ID | Action | Acceptance and negative case |
|---|---|---|
| P1 | Install a gain processor and a synth from local packages. Save and reopen. | Compare aligned samples to a reference within declared tolerances. Remove both packages. Keep the effect visibly bypassed and the instrument silent, with both states preserved. |
| P2 | Route a compressor from a drum track. | Gain reduction follows the approved key. Reject cycles. Deleting the key reports an unresolved route. |
| P3 | Switch latency while playing and bouncing. | Parallel clicks remain aligned within one sample. Reject a delay beyond the provisioned graph before activation. A persistent latency oscillation fails the final export explicitly. |
| P4 | Use a MIDI effect with sustain on multiple inputs. | Every generated note has a matching release after stop, seek, overflow and guest failure. One owner's failure cannot release an unrelated owner's notes. |
| P5 | Bounce an infinite-tail effect. | The selected finite end and truncation warning agree. No unbounded job is admitted. |
| P6 | Repair a clip or split stems. | Preview, commit and undo preserve source bytes, fades and boundaries. Cancel or invalidate the selection before publication and verify no new media or history entry remains. |
| P7 | Qualify native and foreign helpers separately. | Compare against the host fixtures. Terminate a worker mid-play, discard stale completions and recover from approved saved state. An unqualified platform must refuse activation. |
| P8 | Inject a non-finite buffer and delayed completions. | No invalid output reaches the mixer. Delay-matched bypass or silence remains aligned. No callback waits or allocations under varying device block sizes. |
| P9 | Revoke an asset or observation grant while a panel and job are active. | Stop traffic, invalidate leases and discard unpublished results. A development load obeys the same grant checks. |
| P10 | Dock an analyzer, keep one editor and reuse another. | Full meter queues and closing the panel never stall audio. Focus returns to the correct insert. One parameter gesture creates one undo step. |
| P11 | Round-trip bare and bundled sessions with a missing package, refused state, unknown future state schema and attachment. | Preserve known opaque bytes and digest pins across save, reopen, duplicate and undo. An editor open cannot replace refused state. Reject incompatible minimum versions and over-budget attachments before replacing a valid document. |
| P12 | Compare a per-clip operation with a continuous multi-clip selection, under monitoring and export. | The exact granted handles and mode are visible. No unselected audio leaks. A monitor-only processor is absent from the final stem. |

## 9. Limits

Some vendor pages were verified through search results only, as listed in §2. Logic Pro and Pro Tools were assessed from public user material. The code refresh traced the pinned source and existing test cases. No build, executable round trip, native helper qualification, latency measurement or interactive proof was run. The archive behavior is a source-level finding. P11 remains required before shipping a new format.
