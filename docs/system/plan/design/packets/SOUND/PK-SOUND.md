# PK-SOUND · Host gain and EQ in Program and export

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-SOUND, file written 08:51 UTC, sha256 of the
> original `bd81c35f6d03a930…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:05 RV2-PK-SOUND · w5/RV2-PK-SOUND/RV2-PK-SOUND-final.md · 15209a5a7baa28d1 · THREAD STOPPED.
> Residual: correct PK-SOUND-r2:66–67 (EC precomp layer carries the whole inner mix and its effects run on it,
> render/src/audio.rs:252–259,293–313, so native EQ reaches the full mix when the output comp has one audible precomp
> layer; refuse otherwise) and reword :130–131 (forbid only state carried between calls; EC re-renders up to 30 s
> history). Then ready. Patch counts native 3 vs graph 7 confirmed; FC already refuses a 6th master insert
> (mixer.rs:865–866); native EQ works on FC 5.1 master, graph re **Delivered, not accepted.** Votes are in the V
> records; findings in the [register](../../LIMITS.md).

15 December 2026 · PK-SOUND · GPT-6.3 Astra Medium · Archbox · plugins-home 1ac31f9
EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f · PhotoCraft f488dbacd4bb (outside audio scope).
source reading and arithmetic only; nothing built or run
Input SHA-256 values below. Revisions, lines and case IDs are identifiers.

    42a002bac07f9eebd1d27bb15893c45ef50bff82650e43c6a518e83065907728  D32-sound-r3.md
    08b645d47f1e5c1aef85c4003e6f66f66efea6316a73270ed4a669e743db017a  R32c-sound-r3-replay.md
    d008049cf22652c233b3946a88e6c27c6fa5a14dbfeeae6e1216b03480e158fd  R31b-text-sound-r2-recheck.md
    6dedee5b19d769da56fd6801ce1f839b4ae56a9d1f25f54a94e4ddaf7178f197  A9-1-live-audio-kinds.md
    8285c21ab21da63a8ce3e37f1ed4c9a83099b54fcb71d8734359c0f6c37ea85b  D13b-runtime-permissions-r3.md
    3419f68c74cbea6db13097dd778d6f546193f084ed4ff1729d895cb54e1d5e1c  D36a-soundcraft.md
    2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23  cases.tsv

## M1 · Vote to narrow the release

D32-sound-r3.md:56–61 offers isolated guest playback too. Adopt R32c-sound-r3-replay.md:205–214's cut.
Propose one optional final stereo insert per desktop Program mix (count), after native processing.
Allow gain or a standard host peaking EQ, fixed zero added delay, one main pair in and out (counts).
This sacrifices track selection in a mixed sequence. Use a dialogue-only sequence for the EQ component.
Accept only a versioned host recipe with bounded finite controls, valid frequency below Nyquist,
positive Q and qualified stable smoothing. Reject unsupported values, graphs, extra buses and external
keys on create, restore and export. Keep unsupported saved settings inert. Require explicit saved bypass
to proceed dry. No guest edit starts work, even on Stop. No custom wet, meters, taps or stem claims.

Illustrative alternatives, one expression each (count). Author owns parameters and expression,
two concepts (count, D32-sound-r3.md:212–226). Host supplies input, UI, filter, state and scheduling.

    gain(input, param("gain", unity))
    peak_eq(input, params("frequency_hz", "gain_db", "Q"))

Resolve on approved placement and pin only. No sample access for author code, extra Media Read,
Files, document edit, device or network grant. Recheck authority at use. Separately selected media
would need scoped authority (D13b-runtime-permissions-r3.md:85–101). No new request kind.

Counts from cases.tsv:2–301 loaded as a set and R31b-text-sound-r2-recheck.md:155.
All 21 sound IDs occur among 300 distinct IDs. Zero complete tasks. One conditional component,
PR080 (cases.tsv:180), manual EQ only. Missing noise estimation, automatic EQ and compression.
Remaining 20 get no insert credit. PR077 PR078 PR079 PR081 lose even prospective audition credit
for launch. AE017 AE090 AE095 PR011 PR015 PR016 PR017 PR018 PR020 PR023 PR076 PR084 PR085 PR090
PR092 PR093 stay outside. Preserve PR011's separate paper route and C5 timed-data rules.
See R32c-sound-r3-replay.md:117–143 and D32-sound-r3.md:252–265. No mobile, PC or SoundCraft release.

## M2 · Same sealed feed, separate consumers

Observed at the pins. FilmCraft Program chooses sequence rate and converts for the device
(plugins-filmcraft/crates/ui-egui/src/audio.rs:86–103). Live graph or stored preview can supply PCM
(plugins-filmcraft/crates/engine/src/previews.rs:435–451). Plan reuse depends on graph and cursor
(plugins-filmcraft/crates/render/src/mixer.rs:928–934). Take the trimmed master at
plugins-filmcraft/crates/render/src/mixer.rs:1036 before layout. Export clones at output rate and floors
both endpoints (plugins-filmcraft/crates/export/src/audio_out.rs:65–69), pulls through layout at
plugins-filmcraft/crates/export/src/audio_out.rs:236 without overrides (plugins-filmcraft/crates/render/src/audio.rs:50)
and applies delivery gain and limiting at plugins-filmcraft/crates/export/src/audio_out.rs:268.
WAV uses range (plugins-filmcraft/crates/export/src/run.rs:151), movie uses picture-aligned sound_span
(plugins-filmcraft/crates/export/src/job.rs:342–343). Preserve that distinction when deriving demand.

EffectCraft Program chooses preview/device rate and feeder cuts, then may resample
(plugins-effectcraft/crates/ui-egui/src/audio.rs:260,449,474). Take stereo at the comp sum
(plugins-effectcraft/crates/render/src/audio.rs:50–53). Pull start controls layer parameters and history
(plugins-effectcraft/crates/render/src/audio.rs:293–301). Movie at plugins-effectcraft/crates/export/src/encode.rs:499,
Opus at plugins-effectcraft/crates/export/src/webm.rs:254 and file at
plugins-effectcraft/crates/export/src/webm.rs:422–436 reach a rate-selected mix before optional mono fold
(plugins-effectcraft/crates/export/src/encode.rs:335–337). Different cuts can sample different automation.
A common function alone cannot guarantee identical samples.

### Proposed patch for native mixer and writer owners

Seal immutable project and source identities, pin, placement, routing, resolved controls, DSP version,
rational origin o, project rate r, layout, absolute grid, ordered exact events, reset anchors and span.
Fix EC rate in project plan, FC at sequence rate. Normal speed only. Each adapter supplies an indexed
stereo f32 stream with deterministic native upstream cuts, then the final node, then sink conversion.
For [a,b) own indices [ceil((a−o)r),ceil((b−o)r)) by a ≤ o+i/r < b. Use checked rational arithmetic.
Derive native ticks from absolute indices and check round trips. Keep writer padding outside demand.
Bypass legacy preview and mutable mixer caches on this route. Capture overrides as events or refuse parity.
Separate consumer tickets and mutable state. Reuse bytes only with complete matching dependencies.
Normalize independent outer pulls by slicing fixed inner blocks. Reconstruct from the same reset anchor
with all prior events and native history, refusing over-budget seeks. Never reset EQ at a writer cut.
Repeat only a disclosed reset loop with identical pre-roll and explicit tail cut. Refuse unsupported cuts.
Stop fences the old round. Scrub uses labelled prepared dry or marked silence.

At Export check eligibility before queueing. Capture committed state only. No export work during Program.
After Stop and quiescence revalidate, then grant exclusive execution. Play waits for export completion.
No wait bound. Later edits leave captured bytes unchanged. Recheck authority before use and atomically
at publication. Discard private output on revoke, missing input or required wet failure. Never export a miss.

### Device owners and falsifiers

FC counts shortages but try-lock failure can silence without advancing
(plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:177–185, plugins-filmcraft/apps/filmcraft/src/audio.rs:482–488).
EC locks and counts real frames only (plugins-effectcraft/crates/ui-egui/src/audio.rs:84–98), with callback
resize at plugins-effectcraft/apps/effectcraft/src/audio_out.rs:134–137. Replace with preallocated bounded
claim after conversion. Atomically order invalidation against device generation, authority, seal, round,
sequence and accepted predecessor (A9-1-live-audio-kinds.md:150–162). Never wait, lock or allocate.
A winning claim finishes. Otherwise invalidate descendants including converted buffers. On miss advance
over aligned approved dry or silence, marking branch, device interval and exact content support including
converter history and phase. Hold substitute until explicit re-arm. On revoke mute and require fresh consent.
Rate change stops, fences and primes or fails visibly within 2 s (proposed count), then requires Play.
Device-only change keeps canonical rate and anchors conversion to next content position.

Fixture arithmetic at zero origin. Half-sample to one-and-a-half samples owns [1,2), not [0,1).
Put a left impulse at index 1, right zero. Unity must preserve it. Repeat with constant half gain,
expect 0.5 left for unit input. Then feed sustained stereo with gain automation at index 37 and an EQ
impulse before a split. Compare independent pulls of 31+97 versus 128 frames (counts) and a seek through
the decay. Demand identical indexed bytes before delivery at Program, WAV and movie for matching spans.
Check actual downstream fold, resampling, timestamps and encoded feed against those bytes transformed
once. Test unequal delivery rates and movie start alignment. A reset per pull or stale preview must fail.
Race revoke after conversion before claim on a repeated round. Expect silence, no old suffix or late
catch-up. Reverse order and only claimed frames survive. Cancel queued export and verify no writer starts.

## M3 · Separate reopening decisions

**Isolated audition stays deferred.** D32-sound-r3.md:19–26,74–89 prices warm work. It lacks an admitted
offline profile. Runtime and sound owners must bind a stopped, explicit, scoped source Evaluation to
a named permission and measured budget. No wet Program, delivery or automatic render after a commit.
Require complete same-source dry/wet playback, labelled Sync unverified, with a fresh arm and claim.
Proposed counts for reconsideration only, bounded by D13b-runtime-permissions-r3.md:205 Job maxima.
Use 256 MiB fixed guest memory, 1 s maximum slice and 2 s total wall from request to ready or visible
failure, including queue, reset, history, cuts, flush, conversion and cancellation handling. Earliest
deadline wins. Escalate off-thread by 500 ms after expiry or cancel, whichever occurs first. Keep all
retiring storage charged until exit and last reader. Refuse overlap without reservation. Require measured
host byte, model, history, call, stop and replay limits before reopening. No implied audible-start cap.

Count at most 1 s output including audible tail. Arithmetic, 0.5 s plus 2 s decay needs 2.5 s, so refuse
linear playback. Allow only a chosen reset loop with explicit tail truncation and legal residual cut.
Latency-only flush costs work and storage outside audible length. Force a cold render to overrun, supersede
while retiring and verify busy refusal, no partial sound and no stale success. Price the load in M4.

**Live guest blocks stay deferred (OD-30, L-012).** Require signed Wasmtime runner I-1 and actual installed
device evidence under saturation. Keep prepared Evaluation and Change as candidates pending contract vote.
No guest on callback. Prove bounded aggregate scheduling, independent capacity, exact state replay and
last-claim ordering through converted output. Force a miss, wrap, seek, bypass, rate switch and revoke
against a queued successor. Measure retirement and prove no stale acceptance or drift against picture.
D36a-soundcraft.md:302–317,336–337 motivates this gate. SoundCraft supplies no qualification here.

**Independent sync gate.** R31b-text-sound-r2-recheck.md:112 and R32c-sound-r3-replay.md:135–151.
Arithmetic, a declared zero with actual 240-frame delay at 48 kHz shifts sound by 5 ms even if both
sinks agree. Use known class-specific response, both polarities and offsets 0, b−1, b (indices).
A mismatch disables wet and invalidates cache. No valid witness means inconclusive. A pulse-pass
processor can still delay sustained speech. Require independent fixed-delay evidence, parallel and
bypass compensation, actual picture and writer parity before any guest sync. No proof by impulse alone.

R31b C1 remains held for guest delay, C2 for live, C3 narrows to host response and explicit refusal.
C4 keeps bus refusal, C5 carries whole-ticket conflict, markup and broadcast limits. C6 requires D24
retime/pitch and actual matching tap and stem evidence. See D32-sound-r3.md:250–264. Neither reopening
grants wet timeline, export, key or tap rights automatically.

## M4 · Qualification arithmetic

D32-sound-r3.md:63–79 and D13b-runtime-permissions-r3.md:194–206 supply assumptions, not measurements.
Propose only 48 kHz/128 for initial Live qualification. Other rows test portability. Counts r in frames/s,
b in frames equal to device period and processing grid for this model only. Arithmetic P = 1000b/r ms.
Budget one P each for coalescing, next grid, worker including headroom, sealed lead and physical output.
Timestamp at host receipt. Retain latest per interval, discard superseded gestures, show effective index.
For surviving control start by 5P and settle held value by 6P with stable one-period smoothing.
Preserve sample offsets of saved events. Test loopback on an excited band with receipt timestamps under
load, including continuous sweeps and final hold. Hide Live on failure. No claim for silent inputs.

| r / b counts | P ms | onset / settle ms | queue frames | stereo block / paired rings B | P minus 2 ms | 1 s stereo B |
|---|---:|---:|---:|---:|---:|---:|
| 48000 / 128 | 2.666667 | 13.333333 / 16 | 9600 | 1024 / 6144 | 0.666667 | 384000 |
| 44100 / 512 | 11.609977 | 58.049887 / 69.659864 | 8820 | 4096 / 24576 | 9.609977 | 352800 |
| 96000 / 64 | 0.666667 | 3.333333 / 4 | 19200 | 512 / 3072 | −1.333333 | 768000 |

Arithmetic columns rounded. FC max(floor(0.2r),2048) and EC floor(r/5) both target 200 ms here
(plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:20–22,132 and plugins-effectcraft/crates/ui-egui/src/audio.rs:224).
Keep bulk upstream dry work revocable. Never seal this whole queue as wet. Stereo f32 takes 8b bytes,
paired three-slot rings 48b, one second 8r. Capacity excludes metadata, fallback, conversion and retirement.
Host graph uses no guest pages. Deferred live profile alone fixes 16 MiB or qualified 64 MiB (counts),
256 or 1024 pages at 64 KiB (arithmetic), 2 ms cutoff and 20 ms escalation (counts). At 48 kHz that
is 7.5 periods to escalate (arithmetic). Other geometries fail size or deadline. Never inherit that profile.

Deferred audition arithmetic, warm aligned second, legal residual, no history or flush, half duty.
N = ceil(r/b), estimated C = 50 + 0.10b µs. Ready = NC/500 ms per insert. Probe window in frames
for the M3 witness = b ceil((b+241)/b), covering the last offset plus delay inclusively.

| r count | N calls | C µs estimate | one / twelve serial ready ms | probe frames |
|---|---:|---:|---:|---:|
| 48000 | 375 | 62.8 | 47.1 / 565.2 | 384 |
| 44100 | 87 | 101.2 | 17.6088 / 211.3056 | 1024 |
| 96000 | 1500 | 56.4 | 169.2 / 2030.4 | 320 |

Arithmetic, 44100 = 86 × 512 + 68. Refuse without legal short cut or equivalent pad/crop.
At 96000 the serial estimate exceeds 2000 ms by 30.4 ms before overhead. Refuse before dispatch.
These are synthetic guest prices. Host timing still needs separate device evidence.

## Vote sheet · Both leads · Design only, release blocked pending qualification

| Decision | Choose | Alternative | Installed editor must settle |
|---|---|---|---|
| Launch | Single final stereo host gain or EQ | Track and bus placements | Audible utility and stable sweeps in both editors |
| Feed | Same indexed plan, separate cursors | Independent native pulls | Exact Program and writer bytes, picture alignment and conversion |
| Device | Final claim, hold substitute until re-arm | Automatic wet recovery | Race outcomes, marked intervals and physical response under load |
| Export | Exclusive after Stop | Concurrent render | Contention and safe cancellation through publication |
| Limits | Qualify 48 kHz/128 first | Admit all modeled rates | Actual device period, queue and loopback bounds |
| Audition | Defer | Ship isolated guest render | Cold capacity, legal cuts, stale completion and retirement |
| Live guests | Defer | Prepared worker blocks | Signed runner deadlines and actual device faults |
| Sync and taps | Hold separately | Infer from matching renders | Parallel delay, bypass and mapped stem parity after D24 |
