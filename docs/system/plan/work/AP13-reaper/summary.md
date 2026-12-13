# AP13 · REAPER as a SoundCraft source

13 December 2026, 14:44–14:52 UTC. [20 cases](soundcraft.tsv). Planning evidence at
plugins-home `8e8aa42d1645` and plugins-soundcraft `6d26c3317e52`.

## Decision

Keep REAPER as the independent third source after Pro Tools and Logic. Put two SoundCraft
contracts on the plan. First, retain an explicit refusal for guest control of the project
transport and test it alongside reviewed edit and cue previews. Six rows need this control.
They come from five independent products once the two SWS modules count as one. Second,
define a read-only recording-state input for a qualified live audio offer, or state that automatic
record-aware monitoring is unavailable. The current audio wire cannot carry the distinction.
Neither finding moves the first audio gate beyond offline rendering. [AP2](../AP2-second-sources.md) ·
[W4](../W4-audio.md) · [Engine §§8.1, 11.6–11.7](../../../engine.md).

### Project transport

RP01–02 (SWS), RP08 (BuyOne), RP09 (cfillion), RP10 (ply) and RP11 (X-Raym) independently
require a plugin-triggered project jump, start or stop. Region playlists and marker triggers
use the same authority. The five-product count excludes ReaLoop's separate punch-recording
case and the SWS crop feature. RP11's workflow comes from the published index title. [SWS Marker Actions](https://sws-extension.org/markeractions.php) ·
[SWS changelog](https://sws-extension.org/whatsnew.php) ·
[ReaTeam script descriptions](https://raw.githubusercontent.com/ReaTeam/ReaScripts/master/index.xml) ·
[ply descriptions](https://ply.github.io/ReaScripts/index.xml) ·
[X-Raym public directory](https://www.extremraym.com/en/my-reaper-scripts/).

The SDK already has typed macro stops and predicates, reviewed edits, and host preview widgets.
Its sample clock and transport are inputs to processors. The clip viewer has its own host
transport. A hook can reply only with verbs offered by its host event, such as the AniCraft
player step vocabulary. SoundCraft offers save and export event sites, with no typed audio
marker-crossing event or guest project-transport action. Adding raw command dispatch would
bypass the scope and review of both halves. If the owner wants a later playback offer, first
test a host-owned audition of a reviewed cue list with explicit start, generation-bound targets
and cancel. Keep recording, background transport, remote control and marker-named dispatch
outside that proposal. [Command and Hook kinds](../../../kinds.md#211-hooks) ·
[SoundCraft §§2, 5.3](../../../apps/soundcraft.md#2-kinds-hosted-and-slots) ·
[Host preview](../../../document-api.md#10-assets-and-media).

### Recording-dependent processing

RP20 has a live signal requirement independent of the five-product count. The JSFX listing
describes muting the monitor channels during recording while leaving headphone output
available. A processor can split those signals into declared buses with `multi-out@1`. The
block context gives playing, tempo, signature and position. The only transport-event variants
are tempo, signature, playing and jump. Equal input audio and equal playing state give the
processor the same observable input in playback and recording. The native SoundCraft mixer
already has a separate recording flag. The proposed wire has no typed route for it. Host
device routing can serve the two outputs without any guest device grant. [JSFX descriptions](https://raw.githubusercontent.com/ReaTeam/JSFX/master/index.xml) ·
[SDK §5.9.2](../../../sdk.md#592-contexts-and-events) ·
[Engine event layout](../../../engine.md#81-layouts) ·
[Offered audio extensions](../../../kinds.md#32-additions-and-the-extension-list).

Hypothesis for the live gate. Use two otherwise equal playing fixtures at 48 kHz. Have the
host enter recording at frame 32 of a 64-frame block in one fixture. Require monitor audio to
switch to zero at that offset and the headphone samples to stay equal. Repeat on a split
block, on record stop, and with a retired generation. The 1.333 ms device period is an
advisory deadline for this fixture. Implementation would need a host-supplied initial state
and bounded transition, delivered in the existing prepared audio path. Count callback
allocations, waits, locks and host calls. Require zero of each. RP20's manual mute has a separate
positive test today. For RP16–19, prepared memory, bound buses, sample offsets and the
next-block control route already express the sampled DSP. Live timing and performance still
need qualification. [Engine §§8.1, 11.6–11.7](../../../engine.md#116-live-audio-timing) ·
[SoundCraft §§3.4–3.5, 3.14](../../../apps/soundcraft.md#34-the-process-call).

## What the existing studies cover

The installed Logic and Pro Tools joins each cover 100 cases. Logic's SC078 and SC095–096
already exercise editable MIDI. SC091 and PT057 exercise loudness measurement. RP06 adds
per-item normalization, where offline measurement fits and region gain adoption still needs a
typed writer. SC129 and PT117 recall tape-processor settings. RP04 recalls selected parameters
across track identities. PT026 follows edit transport for a cueing workflow and is blocked as an
external service. The REAPER cases require the additional authority to change that transport. PT007
and PT067 already expose a routing loss, so RP18 corroborates the need for stable admitted
control routes. RP05 and RP13–15 add repeatable organization and multi-item edits against
project revisions. PT024–025 already motivate live signal handling. RP20 adds a concrete input
that processing cannot infer from a signal or the playing bit. [Logic joins](../../joins/soundcraft.tsv) ·
[Pro Tools joins](../../joins/soundcraft-protools.tsv) · [W4](../W4-audio.md).

## Hard counterexample

RP12 is a project-spanning edit coupled to recording state. ReaLoop's listing documents
live recording into item-defined punch windows, reuse at loop windows elsewhere in the
project, and marker-driven track arming. The author gives a template with MIDI and audio
tracks and says recording starts and stops at the live item bounds. This changes what those
items contain and controls the live recording pass. I did not inspect how the script
implements those changes or represents them in undo. [ReaTeam description](https://raw.githubusercontent.com/ReaTeam/ReaScripts/master/index.xml) ·
[Author's public description](https://ilovemedia.es/looper-reaper/).

The session model allows a user-started command to read an admitted project snapshot and
stage one transaction across explicit writable targets, including linked or otherwise affected
targets after host validation. The gate rechecks revisions, locks, grants and expanded effects
before adoption. A known asset can be placed on an existing track. The proposal has no typed
way to mint editable regions from freshly captured sample planes. Document undo restores
content independently of transport. A native all-track cut and native play/locate commands
already exist at the pin, with distinct entry points and effects. An all-track ripple plus seek
fixture would need all affected tracks authorized for the edit and a separate user-owned
transport decision. The safe test withholds the recording-and-edit request as a unit and
requires no partial arm, take, transport request or item mutation. A scoped plan can still show
the exact slots. REAPER's user guide confirms the distinction between per-track and
project-wide ripple. [Document API §§5, 7.2, 7.7](../../../document-api.md#5-edit-once) ·
[SoundCraft §§5.1–5.3](../../../apps/soundcraft.md#5-document-api) ·
[REAPER User Guide 7.86, p. 139](https://dlx.reaper.fm/userguide/ReaperUserGuide786c.pdf#page=139) (excerpt).

## Seams and operation names

Source observations use the pinned SoundCraft file and symbol. Existing `SC-*` IDs resolve
through [seams.tsv](../../joins/seams.tsv) at the same revision. Labels below identify additional
native sites inspected for this study. Guest authority comes from the typed offer and permission gate.

| TSV seam label | Pinned source and symbol | What the source shows |
|---|---|---|
| transport | `crates/engine/src/cmd/transport.rs:8`, `specs`; `:50`, `locate` | Native non-undoable play, stop and record enqueue transport requests. Locate sets the edit playhead and may change selection. |
| markers | `crates/engine/src/cmd/event.rs:319`, `add_marker`; `:378`, `edit_marker` | Native project markers and ranges have stable identities, names, bounds and colors. |
| cut-time | `crates/engine/src/cmd/event.rs:189`, `cut_time` | Native cut traverses all tracks, clears and shifts content and automation, then shifts or removes markers and key signatures. Its scope is the whole session. |
| note-edit | `crates/engine/src/cmd/event.rs:226`, `midi_op`; `:271`, `velocity` | Native MIDI operations can update note values in selected material. |
| capture | `crates/playback/src/record.rs:287`, `Recorder::arm`; `:342`, `Recorder::finish` | Native recording arms selected inputs and finishes takes. |
| record-state | `crates/playback/src/callback.rs:674`, `render_next` (assignment at 720); `crates/mix/src/lib.rs:467`, `live_input`; `crates/dsp/src/lib.rs:174`, `Transport` | The host tracks recording separately and the native DSP transport type has a recording field. |
| track-color | `crates/engine/src/cmd/track.rs:929`, `color` | Native color writes target an explicit track list. |
| clip-gain | `crates/engine/src/cmd/clip.rs:399`, `gain` | Native clip gain has a write path. Audio §7.7 does not publish a typed region-gain setter. |
| mix | `crates/engine/src/cmd/mix.rs:11`, `specs` (mute and solo at 15 and 22) | Native mute and solo act on track arguments. |

Use `tx.audio` for the scoped lane edit in RP04/RP19. The short name `automate`
appears in the fenced audio-family signature and example in document-api.md:1926–1930.
The SDK chapter §7.7 writes the receiver inline as `tx.audio()?`. The same fenced
signature defines `region` and `route`. Each method needs separate scope and binding
evidence. RP03/RP07 use the receiver for note patches, where `audio.notes` and
`audio.patch_notes` also appear as documented operation names. The SoundCraft adapter
must offer the targets explicitly. RP13's direct extractor claim stays missing because
`timeline.extract` is offered first on FilmCraft. [Host joins operation rule](../../joins/README.md) ·
[Document API §§7.2, 7.7](../../../document-api.md#77-audio) ·
[SDK §7.7](../../../sdk.md#77-family-calls).

## Counts and tests

| Family | Paper | Named loss | Blocked |
|---|---:|---:|---:|
| Arranged recording | 0 | 0 | 1 |
| Command composition | 1 | 0 | 0 |
| Item arrangement | 0 | 2 | 0 |
| Live control routing | 0 | 1 | 0 |
| Live DSP | 2 | 0 | 0 |
| Live note processing | 1 | 0 | 0 |
| Mix recall | 0 | 1 | 0 |
| Note editing | 1 | 1 | 0 |
| Offline loudness | 0 | 1 | 0 |
| Record-aware monitoring | 0 | 1 | 0 |
| Session organization | 0 | 1 | 0 |
| Session transport | 0 | 1 | 5 |
| **Total** | **5** | **9** | **6** |

Measured from the TSV. Seven rows are features of one SWS extension, eight are ReaPack
scripts, and five are JSFX. Each test has a distinct cheapest-wrong result. `paper` means the
designed operation covers the stated workflow. `named loss` has a smaller positive test and
names the missing behavior. `blocked` requires refusal of the defining operation and, where
applicable, a scoped preview that still produces a testable result. For permission `none` on
RP10 there is no grant that supplies the missing action.

```sh
awk -F '\t' 'NR>1 { print $12 }' docs/system/plan/work/AP13-reaper/soundcraft.tsv | sort | uniq -c
awk -F '\t' 'NR>1 { print $4 "\t" $12 }' docs/system/plan/work/AP13-reaper/soundcraft.tsv | sort | uniq -c
```

### Exact-name overlap

Measured against all **24** studies in the [product catalogue](../../../products/README.md),
using the catalogue tool's selected names and its corrected eligible names including reserves.
Compared whole names after case folding, retaining punctuation and qualifiers. Dropping
the `SWS ` prefix as a sensitivity check changes no result. Exact-name overlap measures
catalogue identity and allows shared workflow shapes.

| Study | Selected checked | Reserves checked | Exact overlaps |
|---|---:|---:|---:|
| anicraft | 100 | 0 | 0 |
| cadcraft | 100 | 3 | 0 |
| craft-anything | 100 | 0 | 0 |
| deckcraft | 100 | 2 | 0 |
| designcraft | 100 | 5 | 0 |
| effectcraft | 100 | 0 | 0 |
| figcraft | 100 | 10 | 0 |
| filmcraft | 100 | 1 | 0 |
| gridcraft | 100 | 6 | 0 |
| lightcraft | 100 | 5 | 0 |
| loopcraft | 100 | 0 | 0 |
| mailcraft | 100 | 0 | 0 |
| materialcraft | 100 | 18 | 0 |
| notecraft | 100 | 0 | 0 |
| pdfcraft | 100 | 11 | 0 |
| photocraft | 100 | 1 | 0 |
| solidcraft | 100 | 9 | 0 |
| solidcraft-fusion | 100 | 0 | 0 |
| soundcraft | 100 | 1 | 0 |
| soundcraft-protools | 100 | 0 | 0 |
| stencilcraft | 100 | 0 | 0 |
| texturecraft | 100 | 32 | 0 |
| vectorcraft | 100 | 1 | 0 |
| wordcraft | 100 | 7 | 0 |
| **Total** | **2,400** | **112** | **0** |

```sh
tools/xtask/target/debug/xtask products docs --sample
tools/xtask/target/debug/xtask products docs '' |
  awk -F '\t' 'NR==FNR { if (FNR>1) names[tolower($2)]=1; next }
    FNR>1 { count[$1 FS $11]++; hit[$1 FS $11]+=tolower($3) in names }
    END { for (key in count) print key FS count[key] FS hit[key] }' docs/system/plan/work/AP13-reaper/soundcraft.tsv - |
  sort
```

## Evidence limits

Public pages were accessed 13 December 2026 UTC. Three rows use full text reads of the
SWS feature pages and 17 use excerpts from the feature page, release history or package
descriptions. I read the relevant user-guide passage from the indexed excerpt. ReaPack
indexes were used for title and description metadata. I did not fetch or read script or JSFX
source, install packages, open an app, or run the behavior fixtures. Package presence in an
index establishes listing evidence. Current installation, exact behavior, cross-host routing
timing, performance and bundle preservation remain unverified. Source symbols were checked
with `git --no-lazy-fetch show`. Only the table counts and name comparison are measured.
