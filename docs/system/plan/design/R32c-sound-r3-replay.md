# R32c · Replay of the sound contract, revision 3

> **Integrator note (Fable, 15 December 2026).** Task R32c, file written 08:38 UTC. Replay of [D32 revision
> 3](D32-sound-r3.md): the numbers match; ship host gain and EQ first. **Delivered, not accepted.** Findings are
> tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R32c · EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, SoundCraft
`5497ed5a0b3b`, craft-libs `51a9d4eea55d`. Sol Medium independent review; source reading and arithmetic only.

## Timing replay

D32 r3:63–81, 113–118, 163–174. Let `r` be frames/s, `b` the processing grid and device period in frames,
`P = 1000b/r` ms and `C = 50 + 0.10b` µs per insert call. Charge a legal short cut at the full-block price.
Host onset = `5P` (coalesce, grid, worker, one sealed block, submission to audible); settle = `6P` for a held
target (one more period for interpolation). For one second, use `N = ceil(r/b)` calls per insert. At duty
`d = 0.5`, ready time is `NC/(1000d)` ms, speed is `1000/ready`, audible start is `ready + 2P`. Assume
warm setup, decoded source, no history, flush, queue or extra conversion, and a legal end cut. These call
counts assume a grid-aligned start. Non-aligned starts, interior cuts and dependencies must be priced by
admission. The alternative-rate rows are replays, with a matching processing grid and device period assumed.

| Rate / grid | P ms | Host onset / settle ms | C µs / N | Guest ready / audible ms | Speed × real time |
|---|---:|---:|---:|---:|---:|
| 48,000 / 128 | 2.666667 | 13.333333 / 16 | 62.8 / 375 | 47.1000 / 52.433333 | 21.2314 |
| 44,100 / 512 | 11.609977 | 58.049887 / 69.659864 | 101.2 / 87 | 17.6088 / 40.828755 | 56.7898 |
| 96,000 / 64 | 0.666667 | 3.333333 / 4 | 56.4 / 1,500 | 169.2000 / 170.533333 | 5.9102 |
| 96,000 / 128 (draft rate-change replay) | 1.333333 | 6.666667 / 8 | 62.8 / 750 | 94.2000 / 96.866667 | 10.6157 |

48k/128 matches 13.33 ms, 16 ms and 52.43 ms at the reported precision. The 44.1k audition uses
`44,100 = 86 × 512 + 68` frames. Its modeled CPU saving comes from fewer fixed-cost calls despite the longer
handoff. If an admitted profile cannot use the residual cut or equivalent pad/crop, refuse this replay.
The numbers model actual sound only if each host stage has the stated cap and a latest setting survives to
handoff. Identify what counts as gesture receipt and bound the age of the surviving sample when coalescing.
The two-second (2,000 ms) ready-or-fail and re-arm limits are chosen caps. They supply no worst-case audible
start, stop time or watchdog/runner bound. The separate two-period handoff is an assumption.

For the load replay, `I = 4 × 3 = 12` serial inserts. Ready is `INC/(1000d)`. The reset-loop length is
`L = r/2` frames, with `M = ceil(L/b)` calls. Optional legal two-second history is `H = ceil(2r/b)`
separately cut calls. Loop and loop-plus-history work are `MC/(1000d)` and `(H+M)C/(1000d)` ms. Reverb's
two-second declared tail gives no history or flush input. The denied 60 s export is
`ceil(60r/b) × I × C / 10^6` seconds exclusive. Its compute is hypothetical.

| Rate / grid | Twelve ready ms | Loop whole + residual / M | H | Loop / with history ms | Export calls per insert / exclusive s |
|---|---:|---|---:|---:|---:|
| 48,000 / 128 | 565.2000 | 187 × 128 + 64 / 188 | 750 | 23.6128 / 117.8128 | 22,500 / 16.956000 |
| 44,100 / 512 | 211.3056 | 43 × 512 + 34 / 44 | 173 | 8.9056 / 43.9208 | 5,168 / 6.2760192 |
| 96,000 / 64 | 2,030.4000 | 750 × 64 / 750 | 3,000 | 84.6000 / 423.0000 | 90,000 / 60.912000 |
| 96,000 / 128 | 1,130.4000 | 375 × 128 / 375 | 1,500 | 47.1000 / 235.5000 | 45,000 / 33.912000 |

The draft's 565,200 and 1,130,400 µs, loop and history prices, and denied export price match their inputs.
At 96k/64, the modeled full twelve-insert render already exceeds the cap by `2,030.4 − 2,000 = 30.4` ms.
Refuse if the reservation cannot fit. A two-period audible handoff would take another `2 × 0.666667` ms
even if the result were admissible. The 32-frame cut in fixture C inherits D32 r2:371's 96-frame loop on a
64-frame grid (`96 = 64 + 32`), separate from the 64-frame remainder of the half-second loop at 48k/128.

Probe replay keeps the draft's literal frame offsets 0/127/128, two polarities (3 × 2 = 6 probes),
512-frame observation window and 240-frame candidate delay ceiling. Work exclusive is
`6 × ceil(512/b) × C` µs, doubled at half duty. Early mismatch assumes a zero-offset input, zero declared
delay, and a visible pulse at index 240, requiring `ceil(241/b)` calls. The timing error is `1000 × 240/r` ms.
The latest fixture witness is at `128 + 240 = 368 < 512`; setup/reset, replay and extra cuts cost separately.

| Rate / grid | Calls per full probe | Exclusive / half-duty ms | Early calls / exclusive µs | Timing error ms |
|---|---:|---:|---:|---:|
| 48,000 / 128 | 4 | 1.5072 / 3.0144 | 2 / 125.6 | 5 |
| 44,100 / 512 | 1 | 0.6072 / 1.2144 | 1 / 101.2 | 5.442177 |
| 96,000 / 64 | 8 | 2.7072 / 5.4144 | 4 / 225.6 | 2.5 |
| 96,000 / 128 | 4 | 1.5072 / 3.0144 | 2 / 125.6 | 2.5 |

The base probe numbers match. The 512-frame trial at b=512 covers just one processing call, so it
cannot witness a cross-call transition. For per-grid offsets use `0,b−1,b` and a whole-call window
of at least `ceil((b+240+1)/b) × b` frames. At b=512 that is `ceil(753/512) × 512 = 1,024` frames,
two calls/trial, `6 × 2 × 101.2 = 1,214.4` µs exclusive or `2,428.8` µs at half duty.
Use a legal qualified cut/window and bound replay separately.

The desktop ~200 ms is a queue target. FC uses `max(floor(0.2r), 2 × 1,024)` frames. EC uses
`floor(r/5)`. Both give 9,600 / 8,820 / 19,200 frames at 48k / 44.1k / 96k, or 200 ms each.
FC's refill threshold leaves `(9,600 − 1,024)/48,000 = 178.667` ms before any device safety reserve.
With r2's illustrative extra 512 frames it leaves 168 ms. Neither target is an immutable device queue
or an onset measurement. See `plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:20`,
`plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:132` and `plugins-effectcraft/crates/ui-egui/src/audio.rs:224`.

Counts match by inspection: one main input and output bus, one grant, one plan delay per placement/rate,
`2+7+2+4 = 15` author concepts in each matched set, one illustrative gain expression, A–I = nine fixtures,
`5M+4L = 9` patches, and `7 revised + 2 carried + 3 held = 12` dispositions. Matched design counts include
withheld or separately gated activities. Newly verified end-to-end cases = zero.

## Six listening sessions

Times below are illustrative wall-clock seconds from the named action at t=0. Assume admitted 48k/128
hardware, an explicitly bypassed guest in Program, and no unrelated engine fault unless stated.

| Session | 0–1 s | 1–2 s | 2–3 s and beyond | Judgment |
|---|---|---|---|---|
| Sweep host EQ while playing | Old tone during already submitted audio. A surviving audible change has up to 13.33 ms to begin under the caps. If held it settles by 16 ms. | Continuing sweep follows latest eligible values in time with picture. A new held target settles under the same bound. | Stops sweeping when the control is held. A miss plays aligned dry/silence in the affected branch with the exact interval marked, persisting until re-arm. | Predictable on the qualified route. An overwritten gesture may never be heard. |
| Release custom EQ during playback | Dry Program continues. Commit saves settings for a future audition. | Dry Program continues, with no change in context. | Stop and explicitly start the isolated audition. A warm modeled render can begin ~52.43 ms after that request under the same assumptions. | Surprising. Time to hear the effect **in context** has no finite value in this offer. |
| Half-second loop, two-second reverb | With cut accepted, first complete round plays once ready, then resets at each 0.5 s of audible time. The old tail drops at the wrap. | Same prepared round repeats twice per elapsed audible second (`1/0.5`); the seam can be audible. | Same repetitions. No tail accumulates. Illegal cut/history refuses. A linear listen with the full tail is only possible if the output-span rule permits it. | Predictable with explicit tail-cut choice. Full linear-tail availability is undefined for this example. |
| Scrub across guest insert | Each move gives prepared dry at the requested position or silence if dry is missing. | Scrub other positions, including a wet-cache hit. Still dry or silence. | Release/stop, then explicitly audition if wet is wanted. | Predictable with visible dry/unavailable status. |
| Press export during playback | Program keeps playing. Permitted export captures its revision and waits. Required guest wet fails preflight. | Program keeps playing even if a later edit changes what is heard. The queued capture stays frozen. | If stopped now, Program ceases and export starts after quiescence. With no Stop, it can wait indefinitely. Play may then wait for export checkpoint or finish. | Predictable for the stated queue policy. |
| Impulse pass, signal-dependent delay | Program remains dry. Stop Program and request audition. After ready, the first part can sound shifted or have smeared attacks. | Second audition segment can shift differently, including silence after a complete short selection ends. | Program stays dry on return. Required wet delivery remains unavailable. | Predictable route eligibility. Undefined alignment inside isolated wet. A passing probe can surprise if UI presents it as sync. |

D32 r3:25–26 applies the two-second cap to an armed render. State explicitly that a timeline commit
queues no render or clock and requires a separate audition action. For loop and linear modes specify
whether the one-second cap includes audible tail, how latency-only flush is accounted for, and when
the requested two-second tail is refused. A half-second input plus a two-second audible tail is 2.5 s
of output if the tail begins at the cut. A complete reset round and a full linear tail are different asks.

## Usefulness and case credit

Isolated dry/wet on the same sealed input and cuts can judge tonal balance, denoising/artifact tradeoffs,
spectral repair, and obvious peak control, pumping or reverb colour. A compressor's attack/release needs
representative sustained input and correct detector history. A short excerpt cannot settle sustained
dynamics, dialogue against music, mix-bus compression, parallel phase/coherence, or ducking from an
external key. Reverb can show early reflections/colour. Decay, transitions, masking against other tracks
and cues to picture require the full tail and context. Phase-dependent correction, long-window/pitch
effects and multibus workflows lose the decisive timing or routing reference. Standard host gain/EQ
serves contextual playback and delivery after qualification. Local custom EQ and bounded single-input
restoration are useful for diagnosis and choosing settings, with the same-source A/B worth specifying.

Joined the committed `docs/system/plan/design/cases.tsv` ID set (300 unique) to XAE.tsv and XPR.tsv by exact
ID. Used R31b's sound scope (explicit audio/speech input or output, including compound workflows).
There are 21 sound cases (3 AE + 18 PR + 0 PC). All 21 join to 35 crosswalk rows (21 + 14 repeat IDs).
XAE:118,191,196 and XPR:112,116–124,176–192 contain the relevant case rows. Rank variants retain their
own requested behavior. For example XPR:79 explicitly requires live PR079 and gets no live credit.

| First-release judgment | Distinct / joined rows | IDs and limit |
|---|---:|---|
| Complete target via r3 insert offer | 0 / 0 | No case's entire task is served by these insert offers. |
| Host graph component routed, conditional | 1 / 1 | PR080 standard EQ only. Noise estimation, automatic settings and compressor still needed. |
| Conditional isolated audition component only | 4 / 7 | PR077 cleanup, PR078 separation sound with internal gains into one main output, PR079 repair, PR081 dereverb. Needs admitted implementations, fits and legal replay. No live, wet timeline or media delivery credit. |
| Gaps for r3 insert offer | 16 / 27 | AE017 AE090 AE095 PR011 PR015 PR016 PR017 PR018 PR020 PR023 PR076 PR084 PR085 PR090 PR092 PR093. |

PR011 retains a separate conditional whole-task paper route via approved beat analysis and typed marker
Change (R31b:159, D32 r2:397). Counting that carried route separately leaves 15 gaps / 25 joined rows
with no r3 insert credit or carried whole-task route, some with carried partials. AE017 still lacks
the eligible tap and picture/camera binding (XAE.md:92). The audition components leave the crosswalk
whole-task gaps in place. Mobile, PhotoCraft and SoundCraft receive no release credit.

## What the impulse gate decides

| Ordinary DSP | Why a transparent-pulse judgment fails | Host decision under a defined witness |
|---|---|---|
| Look-ahead limiter | An above-threshold pulse may be attenuated. A witness outside the supported control/level class says little about the look-ahead under compression. | A lawful subthreshold delay witness or known limited response can sanity-check a fixed offset. Without one, Inconclusive. An actual disagreement with its valid witness disables wet. Passing allows only eligible isolated audition here. |
| Long-window linear-phase EQ | Pre-ringing can start before the group-delay reference peak. A long window can hide the useful response past this fixture. Some filtered pulses lack a distinct peak. | Undefined/insufficient onset is Inconclusive. Use a known full response and sufficient bounded window for a class-specific check. Keep eligible audition Sync unverified, with positive-delay sync held. |
| Content-adaptive pitch shifter | A pulse may pass a startup path at the declared offset while sustained voiced material takes a different analysis window, phase or transient path. | A pass on those probes is compatible with variable delay. No sync admission. Allow only eligible isolated audition, with full costs/cuts and Sync unverified. A defined mismatch disables wet for the configuration and invalidates its output. |

Add an explicit `Sync unverified` label for every isolated guest without independent proof, including
passes. Never report a configuration as a definite mismatch by applying the transparent pulse shape
to a filter without a valid, observable witness. An opaque DSP can remain Inconclusive and audition
subject to its render gate. The SoundCraft reference's offline retry then trim illustrates a different
policy for moving latency. See `plugins-soundcraft/crates/mix/src/offline.rs:101` and
`plugins-soundcraft/crates/mix/src/offline.rs:123`. It supplies no sync qualification.

## Canonical PCM boundaries

**FilmCraft.** The proposed feed belongs at the compensated native-width sequence Mix after its master
strip and history trim, before `to_layout`, device conversion or writer DSP. The native graph builds the
chain at `plugins-filmcraft/crates/render/src/mixer.rs:928` and returns the trimmed master PCM at
`plugins-filmcraft/crates/render/src/mixer.rs:1036`. Program calls previews at sequence rate and converts
to the device as needed. Previews use the live graph and overrides or substitute stored preview PCM.
See `plugins-filmcraft/crates/ui-egui/src/audio.rs:86` and `plugins-filmcraft/crates/engine/src/previews.rs:435`.
Export clones the sequence at the output rate and calls the graph with no live overrides via the layout
wrapper. Export may fold channels and apply delivery gain/limiting. See
`plugins-filmcraft/crates/export/src/audio_out.rs:66`, `plugins-filmcraft/crates/render/src/audio.rs:50`,
`plugins-filmcraft/crates/export/src/audio_out.rs:236` and `plugins-filmcraft/crates/export/src/audio_out.rs:268`.
WAV and movie use that export owner through `plugins-filmcraft/crates/export/src/run.rs:151` and
`plugins-filmcraft/crates/export/src/job.rs:343`. They share mixer code. They have no common sealed feed.

**EffectCraft.** The proposed feed belongs at the post-layer/comp-sum interleaved stereo return, before
resampling, folding or encoding. The native anchor is `plugins-effectcraft/crates/render/src/audio.rs:50`,
with a per-pull parameter/history seam at `plugins-effectcraft/crates/render/src/audio.rs:293`. Playback
chooses preview/device rate and feeder cuts, then can resample. Export pulls at delivery-selected rates
and sink cuts and can fold stereo to mono. Native shares `mix_comp` but has no shared compensated PCM plan.
See `plugins-effectcraft/crates/ui-egui/src/audio.rs:260`, `plugins-effectcraft/crates/ui-egui/src/audio.rs:449`,
`plugins-effectcraft/crates/ui-egui/src/audio.rs:474` and `plugins-effectcraft/crates/export/src/encode.rs:335`.
Movie and audio-file pulls reach conversions at `plugins-effectcraft/crates/export/src/encode.rs:499`,
`plugins-effectcraft/crates/export/src/webm.rs:254` and `plugins-effectcraft/crates/export/src/webm.rs:436`.

Ownership `a ≤ o+i/r < b` yields `[ceil((a−o)r), ceil((b−o)r))`. Seal the rational origin before
conversion. For example at zero origin `a=1/(2r), b=3/(2r)` owns `[1,2)`; floor/floor gives `[0,1)`.
Neither app's native export floor cuts demonstrate the new ownership rule. See
`plugins-filmcraft/crates/export/src/audio_out.rs:68` and `plugins-effectcraft/crates/export/src/webm.rs:422`.
Demand playback/export parity on the host-only route too, with different outer pulls, a non-grid start,
actual writer inputs, and exact pre-delivery bytes. Keep rendered taps and D24 retime/pitch routes held.

## Limits and patch scope

D13br3:199–232 specifies guest linear memory and a proposed live profile of 48k/128 mono/stereo f32.
`16 MiB / 64 KiB = 256` pages, `64 MiB / 64 KiB = 1,024` pages for the qualified raised ceiling.
Stereo input and output each use `128 × 2 × 4 = 1,024` B per block and `3 × 2 × 1,024 = 6,144` B
for both three-block rings before metadata or substitute. Mono uses `128 × 1 × 4 = 512` B per block.
Nominal one-second stereo output is `8r` B, giving 384,000 / 352,800 / 768,000 B at the three rates.
That output size establishes neither plugin state/model fit nor a bound on host-retained bytes.

At 48k/128, `P − 2 = 0.666667` ms remains after the live cutoff, and `20/P = 7.5` periods of
off-thread retirement escalation. The twelve-call synthetic CPU charge is `12 × 62.8 = 753.6` µs per
block, within the 2 ms cutoff arithmetically. Full probe CPU spans 24 calls, and the half-duty render
price spans 375 calls. Neither is one live block. The worker stage in the host sweep allows one period
with measured headroom, so the 2 ms live guest figure is compatible as a stricter limit at 48k/128.
A three-slot ring is capacity. Only one sealed period of lead can enter the sweep bound.

At 44.1k/512, `512 × 8 = 4,096` B per stereo direction exceeds 1 KiB by 4×. The arithmetic margin
`11.609977 − 2 = 9.609977` ms does not change the fixed profile. At 96k/64, `64 × 8 = 512` B fits,
but `0.666667 − 2 = −1.333333` ms leaves no claim budget. Even r3's 96k/128 replay has
`1.333333 − 2 = −0.666667` ms margin. Alternate geometries require their own budgets if ever offered
live. At 96k/64 the 12 serial calls alone cost `12 × 56.4 = 676.8` µs, above the 666.667 µs period
before transport or claim. The host graph uses no guest linear memory. The audition needs a named offline
permission and accounting profile, precedence between its per-call/total caps and the two-second UX cap,
plus bounds for bytes, replay, flush and retained retiring work. The live profile cannot supply those.

Nine medium/large patches are disproportionate for the additional case coverage from audition. Ship
fixed-zero-delay host gain and standard EQ in the qualified editors. Keep one canonical event/reset
schedule, revocable hand-off, aligned misses, dry scrub and re-arm, writer feed and export isolation,
route refusal and physical qualification. Split those parts out of the shared adapter/surface and
qualification patches. Defer guest reservation/runner retirement, replay/flush and rendition storage,
guest witnesses, prepared wet loops, guest edit and audition UI, and tap/stem publication plus parity
fixtures for taps. Keep canonical playback/writer comparisons. No arbitrary guest, isolated custom EQ,
compressor/reverb audition or restoration audition ships in that cut. The host latency and writer work
is substantial on its own. Re-estimate after splitting responsibilities.

## Section verdicts and required changes

| D32 r3 section | Verdict | Exact change or missing evidence |
|---|---|---|
| What you hear | Revise | State no contextual guest wet and no queued render after a Program commit. Set explicit tail-inclusive limits and labels, including the full-tail refusal. Define when export preflight checks eligibility and when queued work may start. |
| Release offer and EQ | Revise | Ship the host subset after qualification. Label timings by geometry, conditional warm costs, and arrival-to-physical-output qualification, including coalesced gestures. |
| Admission, hand-off and latency | Revise; block guest offer | Bind an offline accounting profile and numerical budgets for admission/retirement before guest release. Require class-correct observable witnesses and keep all unproven guest sync unverified. Before Live, prove last-claim fencing and mark substituted device support back to exact content positions. |
| Rendered tap/export parity | Block route | No proved shared canonical stream in either editor. Name the pre-delivery boundaries above, unify sample ownership and the state/event/cut schedule, and match real writer feeds. D24 and an actual matching tap/stem remain prerequisites for taps. |
| Six-session replay | Revise | Separate in-context wait from audible audition, separate tail from flush, and price both alternative geometries with cut and cap refusals. |
| Native owners and patches | Revise | Split the host release from optional guest/tap work. Current FC underrun bookkeeping and try-lock, and EC locked pull with real-only clock plus callback resize, are inadequate for the claimed hand-off. |
| Author view | Accept | The comparative recipe arithmetic is coherent. Keep conditional recipe counts visible alongside the actual release offer. |
| Falsifiers | Revise | Add non-grid span ownership, cold/retiring budget exhaustion, valid versus absent probe witness, passing input-dependent delay, and no guest render during Program. Measure actual loopback, canonical bytes, and miss spans including conversion. |
| R31b sound disposition | Revise | Attach the route counts to the case row. Preserve timed-data rules. Keep the three held routes and every unrun qualification gate open. |

Native hand-off anchors are `plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:177`,
`plugins-filmcraft/apps/filmcraft/src/audio.rs:482`, `plugins-effectcraft/crates/ui-egui/src/audio.rs:84` and
`plugins-effectcraft/apps/effectcraft/src/audio_out.rs:134`. A9-1's accepted-prefix fence must also cover
already mixed/resampled editor-owned suffixes. No source check establishes device latency or actual PCM equality.

1. Freeze the launch offer at host gain/EQ. Specify what guest edits, loops, and dry scrubs sound like.
   Carry audition credit as conditional component credit and define a tail-inclusive offline profile before
   admitting it, with explicit capacity, cancellation and witness outcomes.
2. Land the shared canonical schedule and final device hand-off in FC and EC. Qualify gesture onset/settle,
   rate/revoke fencing, exact substitute spans and export exclusion on real devices at stated geometry/load.
3. Put the canonical check before each writer's own delivery transforms. Compare identical sealed spans
   across preview and WAV/movie feed paths, including independent pulls. Keep taps, positive-delay sync and
   required guest wet gated until their own sink and latency evidence exists.
