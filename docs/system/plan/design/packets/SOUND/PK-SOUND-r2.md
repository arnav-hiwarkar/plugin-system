# PK-SOUND-r2 · Host gain and EQ in Program and export

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-SOUND-r2, file written 09:01 UTC, sha256 of
> the original `cb008e8480c5ee9a…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:05 RV2-PK-SOUND · w5/RV2-PK-SOUND/RV2-PK-SOUND-final.md · 15209a5a7baa28d1 · THREAD
> STOPPED. Residual: correct PK-SOUND-r2:66–67 (EC precomp layer carries the whole inner mix and its effects run on
> it, render/src/audio.rs:252–259,293–313, so native EQ reaches the full mix when the output comp has one audible
> precomp layer; refuse otherwise) and reword :130–131 (forbid only state carried between calls; EC re-renders up to
> 30 s history). Then ready. Patch counts native 3 vs graph 7 confirmed; FC already refuses a 6th master insert
> (mixer.rs:865–866); native EQ works on FC 5.1 master, graph re **Delivered, not accepted.** Votes are in the V
> records; findings in the [register](../../LIMITS.md).

15 December 2026 · PK-SOUND-r2 · GPT-6.3 Astra Medium · Archbox · plugins-home 1ac31f9
EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f · PhotoCraft f488dbacd4bb (outside audio scope).
source reading and arithmetic only; nothing built or run
Input SHA-256 values below. Revisions, lines and case IDs are identifiers.

    bd81c35f6d03a930772949a3092a0a686ff8cbedd3afa4ded2939651f8b52326  PK-SOUND-final.md
    61a5c1db812b86770d1ac4524f8c0298a4657967e3ab318baac66be193b7ea96  RV-PK-SOUND-final.md
    c0c31441ae8dc932c9c17af94d3780e5ff89b3f1eb5851b6e4eefa71371a9a7e  RV-PK-SOUND-m1-citations.md
    c3a31902d4cae852af32030b1a705d1a9071812a5e528be9b80b39c9351b9fd8  RV-PK-SOUND-m3-replay.md
    dd43911491cff12539b9030bcf03c0e81fd3a3a0f4c3facfa92d89c7f6fb1fc2  RV-PK-SOUND-m4-breaks.md
    0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445  PACKETS.md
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
Refuse every non-stereo master at bind, including FilmCraft 5.1. Proposed host limits (counts, inclusive)
are linear gain 0 through 10^(12/20), including exact mute and unity, EQ gain ±18 dB, Q 0.1–10 and
frequency 20 Hz through 0.45r Hz at r frames/s. Authors may narrow these limits only. Check automation too.
Accept only a versioned host recipe with bounded finite controls, valid frequency below Nyquist,
positive Q and qualified stable smoothing. Reject unsupported values, graphs, extra buses and external
keys on create, restore and export. Keep unsupported saved settings inert.
For invalid saved settings Program plays aligned native
dry labelled with the reason. Export refuses until repair or explicit saved bypass. Bypass uses native dry.
Authority loss during active playback instead mutes until renewed consent and re-arm.
No guest edit starts work, even on Stop. No custom wet, meters, taps or stem claims.

Illustrative alternatives, one expression each (count). Author owns parameters and expression,
two concepts (count, D32-sound-r3.md:212–226). Host supplies input, UI, filter, state and scheduling.

    gain(input, param("gain", unity))
    peak_eq(input, params("frequency_hz", "gain_db", "Q"))

Resolve on approved placement and pin only. No sample access for author code, extra Media Read,
Files, document edit, device or network grant. Recheck authority at use. Separately selected media
would need scoped authority (D13b-runtime-permissions-r3.md:95–100). No new request kind.

Counts from cases.tsv:2–301 loaded as a set and R31b-text-sound-r2-recheck.md:155.
All 21 sound IDs occur among 300 distinct IDs. Zero complete tasks. One conditional component,
PR080 (cases.tsv:180), manual EQ only. Missing noise estimation, automatic EQ and compression.
Remaining 20 get no insert credit. PR077 PR078 PR079 PR081 lose even prospective audition credit
for launch. AE017 AE090 AE095 PR011 PR015 PR016 PR017 PR018 PR020 PR023 PR076 PR084 PR085 PR090
PR092 PR093 stay outside. Preserve PR011's separate paper route and C5 timed-data rules.
See R32c-sound-r3-replay.md:117–143 and D32-sound-r3.md:252–265. No mobile, PC or SoundCraft release.

D32-sound-r3.md:212–226 comparison counts in both models are gain 2, compressor 7, meter 2 and
captions 4, arithmetic 15 each. Only the gain recipe in that comparison ships here. Peak EQ also costs
two concepts. No author code runs on the audio thread.

### RV required change 1 · Closed · Launch choice

Choose the new final host node conditional on matched feeds. Native typed Change is cheaper and gets the
same conditional manual PR080 credit. FilmCraft has master inserts with a slot limit
(plugins-filmcraft/crates/render/src/mixer.rs:381–392). EffectCraft evaluates effects per layer before
levels and sums into the return buffer (plugins-effectcraft/crates/render/src/audio.rs:1–5,50–53,84–87).
No equivalent final slot appears on this path. A layer EQ misses the second speaking layer. A native edit
also needs approved document mutation and leaves different writer rates and cuts. Choose native only if
the leads drop the shared final-pair guarantee and accept editor-specific targets. Never silently substitute.

Patch estimates in dependency order. M is a local integration with fixtures. L crosses scheduling or sinks.
Native option, 3 M total. N1 SDK typed Change and bounds, N2 FilmCraft master edit and undo with full-slot
refusal, N3 EffectCraft selected-layer edit and undo. N2 and N3 depend on N1. No audio engine patch.
Graph option, 7 total (3 M and 4 L). G1 SDK recipe and refusal M. G2 shared schedule and DSP reference M.
G3 FilmCraft mixer and writers L and G4 EffectCraft mixer and writers L follow G2. G5 FilmCraft device L
and G6 EffectCraft device L follow their respective mixer. G7 shared qualification harness M follows both.
Counts exclude all deferred work and actual installed runs. No release if qualification fails.

## M2 · Same sealed feed, separate consumers

Observed at the pins. FilmCraft Program chooses sequence rate and converts for the device
(plugins-filmcraft/crates/ui-egui/src/audio.rs:86–103). Live graph or stored preview can supply PCM
(plugins-filmcraft/crates/engine/src/previews.rs:435–451). Plan reuse depends on graph and cursor
(plugins-filmcraft/crates/render/src/mixer.rs:928–934). Take the trimmed master at
plugins-filmcraft/crates/render/src/mixer.rs:1036 before layout. Export clones at output rate and floors
both endpoints (plugins-filmcraft/crates/export/src/audio_out.rs:65–69), pulls through layout at
plugins-filmcraft/crates/export/src/audio_out.rs:236 without overrides (plugins-filmcraft/crates/render/src/audio.rs:50)
and applies delivery gain and limiting at plugins-filmcraft/crates/export/src/audio_out.rs:268.
WAV, AIFF and FLAC take range at plugins-filmcraft/crates/export/src/run.rs:150–151. AAC and MP3
dispatch at plugins-filmcraft/crates/export/src/run.rs:148–149 and construct AudioOut at
plugins-filmcraft/crates/export/src/aac_out.rs:86 and plugins-filmcraft/crates/export/src/mp3_out.rs:32.
Movie uses picture-aligned sound_span
(plugins-filmcraft/crates/export/src/job.rs:342–343). Preserve that distinction when deriving demand.

EffectCraft Program chooses preview/device rate and feeder cuts, then may resample
(plugins-effectcraft/crates/ui-egui/src/audio.rs:260,449,474). Take stereo at the comp sum
(plugins-effectcraft/crates/render/src/audio.rs:50–53). Pull start controls layer parameters and history
(plugins-effectcraft/crates/render/src/audio.rs:293–301). Movie at plugins-effectcraft/crates/export/src/encode.rs:499,
Opus at plugins-effectcraft/crates/export/src/webm.rs:254 and file at
plugins-effectcraft/crates/export/src/webm.rs:422–436 reach a rate-selected mix before optional mono fold
(plugins-effectcraft/crates/export/src/encode.rs:335–337). Different cuts can sample different automation.
A common function alone cannot guarantee identical samples.

### RV required change 3 · Closed · G3–G6 entry condition

Only an enabled, valid, approved placement selects canonical processing, including new device handling.
Test before changing any rate, demand, cache, mixer, clock or writer. Absent, removed or explicitly bypassed
uses the original native path throughout. Invalid and revoked states follow M1. Fence transitions before
switching paths. EC project rate comes from plugins-effectcraft/crates/project/src/settings.rs:217.
For each writer below and both Programs, compare a pinned native reference with absent, removed and bypassed
runs. Use identical state, deterministic sources, seeds and pulls, a 48 kHz project and 44.1 kHz preview
or delivery where supported. Keep codec-required rates. Demand byte identity at native mixer output and
actual writer input, same frame indices and timestamps, and identical deterministic encoded payloads.
Exclude changing container metadata. A forced project-rate resample on an empty project path fails.

### RV required change 2 · Closed · G2 reset and comparison

Seal immutable project and source identities, pin, placement, routing, resolved controls, DSP version,
rational origin o, project rate r, layout, absolute grid, ordered exact events, reset anchors and span.
Fix EC rate in project plan, FC at sequence rate. Normal speed only. Each adapter supplies an indexed
stereo f32 stream with deterministic native upstream cuts, then the final node, then sink conversion.
For [a,b) own indices [ceil((a−o)r),ceil((b−o)r)) by a ≤ o+i/r < b. Use checked rational arithmetic.
Derive native ticks from absolute indices and check round trips. Keep writer padding outside demand.
Bypass legacy preview and mutable mixer caches on this route. Capture overrides as events or refuse parity.
Separate consumer tickets and mutable state. Reuse bytes only with complete matching dependencies.
Normalize independent outer pulls by slicing fixed inner blocks. Never reset EQ at a writer cut.
For a requested transport span [i,j), set H = 3r frames (proposed count, three seconds), A = i − H.
This is the only reset anchor. Zero initial state at A, with silence before the timeline. Resolve controls
at A, replay events and native processing from A through i exclusive, discarding warm output. Use the same
sealed grid from A for every consumer, including the last short cut. No additional implicit native pre-roll
or global state reuse. Preserve declared latency compensation. Refuse unrepresentable history or support.
FC currently resumes at next_out or primes fresh state (plugins-filmcraft/crates/render/src/mixer.rs:932–952).
Its pre-roll cap motivates H (plugins-filmcraft/crates/render/src/mixer.rs:64,505–507). No equivalence to
unbounded history is assumed. A seek starts a new span. Outer reads keep their parent span and A.
Demand equal pre-delivery bytes only for the same seal, anchor and span, excluding device substitutions.
Repeat only a disclosed reset loop with identical pre-roll and explicit tail cut. Refuse unsupported cuts.
Stop fences the old round. Scrub uses labelled prepared dry or marked silence.

Preflight committed state at request and revalidate at actual start. Keep native export scheduling.
No plugin-exclusive grant or wait for Stop. Isolate state even during overlap. Preserve the frozen revision.
Cancel before start prevents writer work. Cancel or revoke before publication discards private output.
Recheck authority at use and atomically at publication. Missing input or required wet failure fails export.
Never use substituted Program audio. Stress concurrent export where supported and withdraw Live if it misses.

### Device owners and falsifiers

FC counts shortages but try-lock failure can silence without advancing
(plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:177–185, plugins-filmcraft/apps/filmcraft/src/audio.rs:482–488).
EC locks and counts real frames only (plugins-effectcraft/crates/ui-egui/src/audio.rs:84–98), with callback
resize at plugins-effectcraft/apps/effectcraft/src/audio_out.rs:134–137. Replace with preallocated bounded
claim after conversion. Atomically order invalidation against device generation, authority, seal, round,
sequence and accepted predecessor (A9-1-live-audio-kinds.md:150–162). Never wait, lock or allocate.
A winning claim finishes. Otherwise invalidate descendants including converted buffers. On miss advance
over aligned approved dry or silence, marking branch, device interval and exact content support including
converter history and phase. Hold substitute until explicit re-arm. On revoke mute.
Dry could undo attenuation and jump in level. Require fresh consent.
Rate change stops, fences and primes or fails visibly within 2 s (proposed count), then requires Play.
Device-only change keeps canonical rate and anchors conversion to next content position.

Fixture arithmetic at zero origin. Half-sample to one-and-a-half samples owns [1,2), not [0,1).
Put a left impulse at index 1, right zero. Unity must preserve it. Repeat with linear gain 0.5,
expect 0.5 left for unit input. Then feed sustained stereo with gain automation at index 37 and an EQ
impulse before a split. Compare independent pulls of 31+97 versus 128 frames (counts) and a seek through
the decay. Run both the native regression and the placed comparison separately for each of these nine writers (count).

| Editor | Each writer tested against its Program | Compare placed stream before |
|---|---|---|
| FilmCraft | WAV, AIFF, FLAC, AAC, MP3, movie | layout, rate conversion, delivery gain, limiting and encoding |
| EffectCraft | movie, Opus, audio file | rate conversion, fold and encoding |

At 48 kHz compare fresh Program and each writer on [30,40) seconds with A at 27 s (arithmetic).
Use a stateful upstream insert and a transient before 27 s. Continuous [0,40) has A at −3 s (arithmetic).
Its suffix is ineligible for reuse even if bytes coincide. Require separate reconstruction, never inequality.
At 50 minutes warm 144,000 frames versus 144,000,000 from zero (arithmetic). Measure seek cost and decay.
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

**Independent sync gate.** R31b-text-sound-r2-recheck.md:112 and R32c-sound-r3-replay.md:135–146.
Arithmetic, a declared zero with actual 240-frame delay at 48 kHz shifts sound by 5 ms even if both
sinks agree. Use known class-specific response, both polarities and offsets 0, b−1, b (indices).
A mismatch disables wet and invalidates cache. No valid witness means inconclusive. A pulse-pass
processor can still delay sustained speech. Require independent fixed-delay evidence, parallel and
bypass compensation, actual picture and writer parity before any guest sync. No proof by impulse alone.

R31b C1 remains held for guest delay, C2 for live, C3 narrows to host response and explicit refusal.
C4 keeps bus refusal, C5 carries whole-ticket conflict, markup and broadcast limits. C6 requires D24
retime/pitch and actual matching tap and stem evidence. See D32-sound-r3.md:250–264. Neither reopening
grants wet timeline, export, key or tap rights automatically.

### Six sessions replayed against launch · D32-sound-r3.md:167–174

| Input counts | Audible outcome and status |
|---|---|
| Twelve guests at 48 kHz | Refuse guest bind. Existing native audio continues. Show unavailable, zero guest calls. |
| Half-second loop with two-second reverb | Guest reverb refused, no wait. Only an admitted host reset loop with explicit tail cut plays repeatedly. At 48 kHz, 24,000 = 187 × 128 + 64 frames (arithmetic). Refuse illegal residual. |
| Cold scrub | Label dry or silence even with warm wet cache. No audition after Stop. |
| 48 to 96 kHz | Fence and silence, show new rate and readiness or refusal within M2 cap. No inherited Live. Require Play again. |
| False zero delay | Reject guest. A failed host witness disables wet and blocks required delivery. Show mismatch, never play shifted wet. |
| Uncached export while playing | Refuse guest wet immediately. Qualified host export reports native progress on frozen state. No new playback wait. |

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

The 44.1 and 96 kHz ring columns are counterexamples to profile inheritance only. Neither admits Live.
The proposed Live timing applies after priming. Seek readiness is a separate measurement.

## Review replay · design dispositions only

RV-PK-SOUND-final.md:57–62 required changes, counts 3 closed and 0 refused. Normative text in M1 and M2.
RV-PK-SOUND-m4-breaks.md replay below. Outcomes are required observations, all unrun.

| Attempt | Revised outcome |
|---|---|
| B1 long seek | Same bounded warm length at every start. Refuse unavailable history, never replay from zero by default. |
| B2 range export | Same fresh span matches. Refuse continuous suffix reuse across anchors. |
| B3 surround | Refuse 5.1 placement before DSP. |
| B4 saved 16 kHz EQ at 32 kHz | Arithmetic ceiling 14.4 kHz. Label aligned dry, refuse export until fixed or bypassed. |
| B5 extreme boost | Refuse +60 dB gain, +30 dB EQ or Q 0.05 independently. Test inclusive limits and nonfinite values. |
| B6 revoke attenuator | Mute unclaimed output, never jump to dry. |
| B7 no plugin | Same native bytes per Program and writer. |
| B8 Play during long export | Same native scheduling. No added exclusion. |

R32c-sound-r3-replay.md:217–241 via RV-PK-SOUND-m3-replay.md. Counts below classify the design response.
Closed means specified for a vote. Held means the named implementation or evidence is still required.

| Item | Result | New or retained deciding text |
|---|---|---|
| Required 1 | Closed | M1 host only. M3 guest cases lose launch credit. Tail counts toward admission. |
| Required 2 | Held | G2–G7 split and priced. Device qualification outstanding. Supersede exclusive scheduling with native overlap tests. |
| Required 3 | Held | M2 checks every writer before conversion. Actual matching bytes outstanding. |
| What you hear | Closed | M3 replay specifies no guest wait or automatic render. |
| Release and EQ | Closed | M1 limits and M4 receipt-to-output targets per geometry. |
| Admission and hand-off | Closed | M2 final claim includes converted suffix. M3 blocks guest admission. |
| Tap/export parity | Held | M2 anchor and span govern export. No tap route or installed evidence. |
| Six sessions | Closed | M3 restates each audible result. M4 costs are deferred only. |
| Native owners | Closed | M1 G1–G7 replace the earlier combined estimate. |
| Author view | Closed | M1 separates two launch concepts from the conditional comparison. |
| Falsifiers | Closed | M2 independent cuts and races, M3 witness and retirement, M4 loopback. |
| R31b disposition | Closed | M1 set and M3 C1–C6 preserve held routes. |

Counts, 9 closed design responses and 3 held evidence rows out of 12. No qualification granted.
Next owners are the two leads for scope, then editor audio owners for G3–G6 if implementation is authorized.

## Vote sheet

| Decision | Choose | Alternative | Installed editor must settle |
|---|---|---|---|
| Launch | Final stereo graph, 7 estimated patches | Native typed Change, 3 estimated patches | Does layer-only EQ suffice on mixed dialogue, and can both final paths qualify? |
| Controls | Host bounds and stereo refusal | Layout-aware processing | Stability and output levels at limits |
| Inert setting | Label dry and refuse export | Stop Program | Audible transition and label timing |
| Reset | Span start minus fixed H | Sequence-start history | Seek cost and audible truncation |
| Parity | Same seal, anchor and span | Continuous suffix equality | Independent pre-delivery words at every writer |
| Routing | Active placement only | Global rate change | Native byte identity without placement |
| Export | Native scheduling | Exclusive after Stop | Host overlap contention and cancellation |
| Live host | Qualify 48 kHz/128 first, mute on revoke | Omit Live | Physical onset, settling and final claim races |
| Audition | Defer | Admit bounded offline | Cold capacity, legal cuts and retirement |
| Live guests | Defer | Prepared blocks | Signed runner deadlines and fault handling |
| Sync and taps | Hold separately | Infer from matching renders | Delay, bypass and mapped stem parity after D24 |
