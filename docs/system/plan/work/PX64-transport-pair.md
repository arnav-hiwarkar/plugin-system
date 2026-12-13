# PX64 · Second read of AP13's two SoundCraft findings

13 December 2026, 14:55–15:05 UTC. Opus Medium, paired against AP13 (Sol High). Evidence:
plugins-home `1c14279`, plugins-soundcraft `6d26c3317e52`. Read-only. No fixtures run.

## Verdicts

| Finding | Verdict | Why, in one line |
|---|---|---|
| X64 (1) transport refusal | **Amend** | Five products touch transport, but only two need a guest transport request. Two fit the typed hook-reply pattern the chapters already have, one needs only a host guard, one a cue list. |
| X64 (2) recording-state input | **Uphold, and strengthen** | No chapter carries recording. The native SoundCraft path already gives it to every insert and to hosted plugins, so leaving it out is a capability loss under RULES 2. |

## Finding 1 · Guest control of the project transport

**Independence (a).** The six rows (`AP13-reaper/soundcraft.tsv` RP01–02, RP08–11) name five
author groups: SWS, BuyOne, cfillion, ply and X-Raym (summary.md:19). One overlap is
unverified: an aggregator profile says cfillion contributes to SWS
([sponsors.ecosyste.ms/accounts/cfillion](https://sponsors.ecosyste.ms/accounts/cfillion),
accessed 2026-12-13, search excerpt only). Song Switcher is a separate script from the SWS
features, so I keep five products but treat the author count as 4–5 (excerpt).

**Need (a).** Each row against the routes the chapters already define:

| Row | What it actually needs | Route that serves it | Guest transport request? |
|---|---|---|---|
| RP01 Marker Actions | Act when playback crosses a marker | A marker-crossing host event with a typed, bounded reply (kinds.md:1469–1478, D19, D133). AniCraft player steps already reply with go to frame, play, stop (kinds.md:1471). AP13's own TSV names `missing:audio-marker-crossing-reply` for this row | Reply verb only, host-validated |
| RP08 Skip tagged ranges | Jump past a tagged range when playback reaches it | Same marker-crossing reply (jump). Skip while recording stays refused | Reply verb only |
| RP02 Region Playlist | Non-linear playback order | Host audition of a reviewed cue list (AP13's own route) | No |
| RP10 Play/stop recording safe | Confirm before Stop ends a recording pass | A host guard, or a `hook.check@1` moment returning `Warn`/`Block` (kinds.md:1510–1518). The host keeps the action. RP10 needs no grant at all (TSV permission `none`) | No |
| RP09 Song switcher | User picks a song; stop and seek to its start | User-started command with a locate request, or a set list as a cue list | Yes, user-started |
| RP11 Region end and play | User invokes; locate to computed end, then play | User-started command with locate plus play | Yes, user-started (title-only evidence) |

**Hard counterexample holds.** RP01 and RP08 only need a host event when playback crosses a
marker and a reply from that event's own vocabulary. The chapters already allow exactly that
shape for AniCraft. So "the only route considered" (summary.md:34–36, LEDGER X64) is wrong:
AP13 lists the missing reply in its own TSV but drops it from the decision. RP10 is not a
transport need and should leave the count.

**Native seam.** `transport.play`, `stop`, `locate` are non-undoable commands that push
`TransportRequest`s (`crates/engine/src/cmd/transport.rs:8–44`, `locate` at `:52`). A typed
reply or a cue-list audition would map onto these. Raw dispatch of the command names would not
be scoped, as AP13 says.

**Replacement text for X64 (1):**

> (1) Guest-initiated control of the project transport (jump, start, stop) stays refused, with
> a refusal test beside the reviewed edit and cue-preview tests. Recording-time transport stays
> refused in every route. Three host-owned routes are allowed later, each its own proposal:
> (a) a marker-crossing `hook.event@1` site whose typed reply offers locate, start and stop,
> on the D19/D133 pattern, dropped on seek, stop, record or rebind; (b) a host audition of a
> reviewed cue list; (c) a `hook.check@1` moment before stop during recording. Of AP13's six
> rows, RP01 and RP08 fit (a), RP02 fits (b), RP10 fits (c), and only RP09 and RP11 need a
> user-started locate-and-play request. Four to five author groups (cfillion/SWS overlap
> unverified).

**Test (1), writable now against kinds.md §2.11 and the TSV fixtures.** Play across a marker at
2 s whose entry asks to jump to 8 s. Today, with no marker event offered: a cheating plugin
(raw dispatch or polling) produces a `Locate(8 s)` request; a do-nothing plugin shows no
refusal or inert cue; the correct result is a refusal status and zero `TransportRequest`s.
Once route (a) exists: the reply applies one locate to 8 s; a reply arriving after a user seek
is dropped; a reply while recording is refused; a reply longer than the declared count is
refused whole (kinds.md:1483 conformance). For RP10 under (c): Stop during a pass shows the
host's warning; a do-nothing plugin leaves Stop unguarded; a cheating plugin that sends Stop
itself is refused with zero stop requests.

## Finding 2 · Recording-state input

**Chapters (b).** No chapter exposes recording to processors. `transport()` gives playing,
tempo, signature and position (sdk.md:1864). `TransportChange` has `Tempo`, `Signature`,
`Playing`, `Jump` (sdk.md:1904). The wire codes are tempo 1, signature 2, playing 3, jump 4
(engine.md:1300). compute.md and kinds.md have no recording or armed transport field
(grep for recording, armed, monitor at `1c14279`). AP13 is right.

**Source (c).** The native path already carries it:
- `soundcraft_dsp::Transport { playing, recording, .. }` (`crates/dsp/src/lib.rs:173–176`),
  "at the start of a block".
- The callback copies it into the mixer: `self.mix.recording = self.recording`
  (`crates/playback/src/callback.rs:720`), then `live_input` (`crates/mix/src/lib.rs:467–475`).
- Every strip builds `transport_at(s, pos, playing, live.recording)` and passes it to
  `run_inserts` (`crates/mix/src/strip.rs:507`, `crates/mix/src/automation.rs:5`). Record-arm
  monitoring also reads it (`strip.rs:509`).
- Hosted plugins receive it: CLAP sets `CLAP_TRANSPORT_IS_RECORDING`
  (`crates/clap-host/src/ffi/events.rs:115`); AU stores and reports it
  (`crates/au-host/src/ffi.rs:196,271`). I found no VST3 use.

So the kit, which replaces these hosts (RULES 1), would drop an input today's plugins get.
RULES 2 makes that a loss to close, not an option to state. AP13's "or states that record-aware
monitoring is unavailable" is therefore too weak.

**Wire note (my reading, unverified by a build).** Event unions are open (engine.md:1087), but a
new `small` value under `Transport` kind 1 would be rejected by older readers
(engine.md:1292). Gate it behind an offered extension so only entries that require it see it.

**Granularity.** Native gives recording once per block. AP13's live hypothesis asks for a
switch at frame 32 of a 64-frame block (summary.md, live-gate hypothesis). That is finer than
the native path, so it is a new requirement, not parity. Parity is block-start state plus an
event at the block where it changes.

**Replacement text for X64 (2):**

> (2) The audio wire gains a read-only recording state: a `recording` field in `transport()` and
> a `TransportChange::Recording(bool)` event, offered as an extension
> (`missing:transport-recording@1`), not a new code older readers reject. It is parity with the
> native path, which passes recording to every insert and to hosted CLAP and AU plugins
> (plugins-soundcraft `6d26c3317e52` `crates/mix/src/strip.rs:507`,
> `crates/clap-host/src/ffi/events.rs:115`). Read-only, permission `none`, no route from guest to
> record state. Sample-accurate mid-block switching is a later qualification, not part of parity.

**Test (2), writable now as a refusal, as a positive test only once the extension exists.** Two
playing fixtures at 48 kHz with equal input; in one the host enters recording at a block start.
A record-aware monitor mute must zero the monitor bus from that block and keep the headphone
bus equal to input. Null: a do-nothing plugin leaves monitors audible in both fixtures. A
cheating plugin that gates on `playing` mutes both fixtures alike, and one that guesses from
signal level fails on a silent-input pass. Against the chapters as they stand, only the
refusal half is writable: an entry requiring recording state is refused admission.

## Not verified

No fixtures run, no builds. The cfillion/SWS link is an aggregator excerpt. RP11 rests on an index
title (as AP13 says). The engine.md wire reading is mine and should be checked by whoever owns
the registry. VST3 recording handling was not inspected beyond a grep.
