# D32 r3 · Sound, delta on revision 2

> **Integrator note (Fable, 15 December 2026).** Task D32 r3, file written 08:27 UTC. Revision 3 of
> [D32](D32-sound-timed-data-r2.md) after [R31b](R31b-text-sound-r2-recheck.md). Reviewed in
> [R32c](R32c-sound-r3-replay.md): the numbers match; the review recommends host gain and EQ first and guest audition
> later. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task D32r3 · verified pins: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`,
SoundCraft `5497ed5a0b3b`, craft-libs `51a9d4eea55d`.
Sol Medium design draft; source reading and arithmetic only; unreviewed.

This delta changes sound admission, scheduling and evidence. D32 r2's timed-record rules carry forward.
The request kinds remain Evaluation and Change. Guests run with checked permissions and no network.
Quantities are marked as counts or arithmetic. Dates, revisions, fixture IDs, hashes and source lines are identifiers.

## What you hear

1. **Choose the route before placement.** Live means a qualified host graph. Rendered audition means an
   isolated listen to a committed setting with picture and timeline audio stopped. The placement explains
   when live sweep, wet timeline playback or wet delivery is unavailable.
2. **Turn a live control.** You hear the newest setting on the first eligible content block, with click-safe
   interpolation for the standard EQ. We show Live and the effective position. Audio already submitted
   to the device finishes at its original position. The admitted device and load determine the response bound.
3. **Edit a guest control.** Dragging changes the pending setting. Release or Apply commits it. While an
   audition is armed, render the whole selected span, up to one second of output (count), plus its admitted
   history and flush. During timeline playback the commit saves the setting for a later audition. An earlier
   audition stops at the next revocable device boundary. The latest commit replaces any pending render.
   You hear silence until the whole current result is ready, then hear it from the span start if the
   audition is still armed. Show Rendering audition, then Rendered audition or the reason it failed.
   Within two seconds of commit (count, proposed cap) the request is ready or visibly failed. A superseded
   request is cancelled. Timeline transport never waits for this render or inserts a wet patch partway through.
4. **Loop.** A qualified live graph repeats the canonical reset round, including its required history.
   An isolated wet loop plays a complete prepared round on each wrap. At bind, show **Tail cut at loop wrap**
   when the tail extends past the cut and require the listener to choose that reset loop. An uninterrupted
   tail requires a linear audition or refusal. A changed audition starts a fresh round after render.
5. **Scrub.** Play a prepared dry snippet at the requested position, or silence if it is unavailable
   when due. Mark Dry scrub or Scrub audio unavailable. Scrubbing never starts a guest render, including
   on a cache hit. To hear wet at a new position, select a span and request an audition.
6. **Change rate.** A canonical processing-rate change stops the qualified route and fences old output.
   Reopen at the new rate, then press Play or Audition once Ready is shown. Show Re-arming or the refusal
   reason. A device-only change reopens and primes conversion with the same canonical PCM and phase
   anchored to the next content position. Both paths are silent until the new output is ready. Reopen and
   prime the replacement route, or show Re-arm failed, within two seconds (count, proposed cap). A new guest
   audition has its own render cap after re-arm.
7. **Export.** A permitted export captures the committed revision, even while playback continues. Show
   Queued until playback stops. Preparation, rendering, cache reads and encoding stay queued.
   If playback is requested during export, show Waiting for export to pause, or Waiting for export to finish
   for a backend that cannot yield safely.
   Missing required wet fails before any final file is published. Explicit authored bypass can be exported.
8. **Miss a deadline.** The playhead advances over prepared dry at the same content positions, or over silence
   if dry cannot be isolated and aligned. Mark the exact half-open interval and affected branch, with
   Bypassed: audio late or Muted: audio unavailable. A late block never catches up over heard time.
   After a live miss, hold that affected branch on the marked substitute until explicit re-arm.
9. **Keep time.** Wet audio in a sync route never shifts against picture, sibling audio or bypass.
   Unverified delay is confined to an audition without a sync reference. Edits, rate changes and loss
   of permission fence future output at the last revocable device boundary. The eligibility check covers
   the final buffer, including samples already mixed or resampled but still owned by the editor.

## Release offer and the EQ sweep

| Author surface | First-release offer after its gate | What the user hears or is told |
|---|---|---|
| Host graph nodes | Qualified fixed zero algorithmic delay (count) host nodes, including standard gain and EQ, on admitted desktop EC and FC configurations. Same nodes and canonical schedule for supported exports. | Sweep the host EQ continuously during playback. Latest control per grid interval, click-safe interpolation, measured response bound for that device and load. |
| Guest block function | Isolated rendered audition of approved source and committed settings. Uses the existing prepared Evaluation schedule offline. | Custom EQ plays a whole rendered selection after release or Apply. Live sweep and wet timeline delivery are unavailable. The timeline may play with explicit bypass. |
| Stateful guest blocks | Same isolated audition, if a legal reset, exact bounded replay, lawful cuts and complete render all fit the reservation. Independent state for each render. | A prepared round or linear rendition. A refusal names unsupported history, cut, geometry or capacity. Arbitrary live guest blocks are held. |
| Withheld | Timeline guest wet, positive-latency sync wet, rendered clip/track/mix features pending D24 and parity, and device-direct live guest routes. One main input and one main output bus (counts). External keys and additional buses refused before bind, including for audition. | No implicit insert bypass standing in for a requested wet export, no silent sidechain substitution, and no PhotoCraft or SoundCraft audio release claim. |

**EQ arithmetic.** Inputs (counts) are 48,000 frames/s, a 128-frame grid and device period, and at most one
sealed block ahead of the device queue. Allow one period each (counts) for input coalescing, the next grid
boundary, worker completion with measured headroom, the sealed block, and device submission-to-audible delay.
With those caps, first audible movement is at most `5 × 128 / 48,000 = 13.333 ms` (arithmetic, rounded).
A one-period smoothing ramp (count) reaches a held target by `6 × 128 / 48,000 = 16 ms` (arithmetic).
Measure from gesture receipt to actual output, including the OS and device. Hide Live if these caps fail.
This requires replacing revocable queued EQ blocks. The existing roughly 200 ms queue (arithmetic from
native settings) cannot be treated as immutable and still meet that bound. The graph applies the latest
sampled gesture to the next eligible position. Saved automation retains exact content offsets.
A transient knob gesture matches export only if it is captured in the same canonical event schedule.

**Guest arithmetic.** For the selected one-second span (count) and a single guest insert (count), assume
warm setup, available decoded inputs, legal cuts, no extra history or flush, no queue wait, and half worker
duty (counted share). Price each call at `50 + 0.10 × 128 = 62.8 µs` (arithmetic, assumed costs).
Render speed is `1,000 / (375 × 0.0628 / 0.5) ≈ 21.23×` real time (arithmetic).
Ready takes `375 × 0.0628 / 0.5 = 47.1 ms` (arithmetic). With two periods (count) to start and hear the
current buffer, commit to audible is `47.1 + 2 × 128 / 48,000 × 1,000 ≈ 52.43 ms` (arithmetic).
Setup, history, queue and conversion can add time. The proposed audition cap is a ready-or-fail bound,
and audible start also requires the qualified device hand-off. There is no continuous guest sweep guarantee.

## Admission, hand-off and latency evidence

Before dispatch, price complete audition coverage, exact replay, delay flush, conversion and retained work.
Reserve bounded time, storage and a runner stop allowance or refuse. Require the final cut to be legal, or
a profile with proven equivalent bounded pad/crop. A watchdog can settle the UI before the worker exits.
Retiring work stays charged. If the superseding request cannot get the reservation within its cap, show
Audition unavailable: worker busy. Completion after settlement cannot play.

Each queued unit carries the seal for authority generation, pin, placement, source, routing, rate, layout,
profile, events, reset/tail policy and span. Device units also carry device generation, loop round and output
sequence. A fresh wrap gets a fresh hand-off identity even when it reuses identical canonical PCM. Final claim
and invalidation have one order at the last editor-owned device hand-off, after conversion. Cursor and
diagnostics count substituted frames at their intended content positions. Preallocate buffers and reclamation.
The callback only claims and copies ready data or substitute and sets counters. Retirement and logging run
off-thread. A miss invalidates dependent queued state and successors. No guest runs or waits on the callback.

For playback/export resource isolation, use one audio work grant across the preview/audition and plug-in export
lanes (count). Queue exports while preview owns it, including cache-hit exports. Queue labels name the captured
revision. Let a running export release the grant only after a bounded cancellation or checkpoint and verified
quiescence, including encoders, writers, I/O and retirement. If an export backend cannot pause safely, tell
the user when Play must wait for export to finish. Check current authority on start, cache reuse and final
publication. Unapproved or revoked wet is unavailable even if a staged store or prior audition exists.

**Delay gate.** At first approved use, run a bounded offline impulse sanity check for the signed digest and
prepared rate, layout, grid and qualified control class. Run the normal process entry under scoped synthetic
input. Reset deterministically, replay required history and use a host-known delay witness or a known reference
response whose onset is defined. Probe across cut boundaries and channel mapping. Compare the observed onset
offset with the declared fixed integer delay. Missing, ambiguous or unobservable response is Inconclusive.
Recheck on any change to the qualification key. Cache the result under that key, with current grants required.

For a transparent-delay candidate, sample offsets `0, 127, 128`, both impulse polarities, a 512-frame window
and a 240-frame candidate limit are fixture counts. Read active channels and check the shifted known pulse
and intervening silence. At the assumed price, `6 × ceil(512/128) × 62.8 µs = 1.5072 ms` exclusive, or
`3.0144 ms` half duty (arithmetic per prepared configuration; reset, pre-roll and setup costs excluded).
A zero declaration and a pulse at frame 240 (counts) already disagree within
`ceil((240+1)/128) × 62.8 µs = 125.6 µs` exclusive (arithmetic).

The probe catches simple declaration errors. Filters can obscure onset, and arbitrary DSP can vary delay
with frequency, signal, controls, state or time, or recognize the probe. A passing guest probe earns no
sync admission. Sync needs host-owned fixed delay semantics or equivalent proof for the admitted DSP/profile.
First-release host sync uses the qualified zero-delay subset (count). Positive-latency wet stays gated on
delay provenance and actual end-to-end compensation evidence in both editors. An inconclusive guest may be
heard in isolated audition with **Sync unverified**. A definite mismatch disables wet for the affected
prepared configuration, shows declared and observed frames, invalidates its renditions, and fails required-wet
export. The host never learns a replacement delay from the probe and silently applies it.

One sealed plan delay per placement/rate (count), from host-trusted evidence, is consumed by playback,
canonical taps and export. Sum serial delays and align merges to the largest accumulated delay. Read ahead
or flush that amount while preserving the content timestamp, and reserve that alignment for dry too.
Device buffering is separate. Before enabling a positive-delay profile, place an impulse on parallel dry
and wet paths at a picture cut. Verify the same content sample in canonical PCM, output loopback, WAV and
movie timing and on forced bypass. Enable only where the declared geometry, alignment and deadline pass.

## Rendered tap and export parity

For the same compensated master stage, span and sealed schedule, a rendered PCM tap and the final export's
canonical PCM must match sample for sample, bitwise, in canonical channel order. Seal exact clock and spans,
transitive source and routing dependencies, effect pins, arithmetic mode, reset/cut schedule, events and
tail policy. For time span `[a,b)`, origin `o` and rate `r`, own sample indices
`[ceil((a−o)r), ceil((b−o)r))` (arithmetic). A subspan uses the same earlier state and future support. Tap
and export take the same immutable sealed chunks when eligible. Independent cache-miss renders must
produce the same words through the same canonical renderer, including its operation order and cuts.

Check at tap publication and at the export writer boundary immediately before delivery conversion.
Both check the seal, span, layout, format and chunk identity. Test cache reuse and independently rendered tap
and export PCM byte for byte in FC and EC, using actual sinks. Any discrepancy closes the parity route.
Compare a clip or track tap only to a matching qualified stem, never to a different mix. A substituted
playback span or an audition without verified sync cannot certify a tap or final file. D24 must resolve
map, support and pitch before rendered/mix taps are offered. A source feature remains identified as source.
Unqualified holds, reversals and doubled-remap coupling are refused.

Device-rate resampling, channel mapping, output quantization/dither, lossy encoding and export-only
loudness/limiting can change the delivered words. Guarantee the common canonical feed, and declare the
delivery transform, rate, layout, compensated range and codec timing separately. Qualify no frame drift at
the device and verify decode length, priming and alignment for supported export sinks. An export-only DSP
stage is a different tap unless its exact processing is part of that tap's seal. Claim decoded word
identity only for a verified lossless sink with matching sample representation and no conversion or dither.

## Replay of the six sessions

Inputs (counts): four stereo tracks, three guests each, 128 frames per block, 48,000 or 96,000 frames/s.
Arithmetic uses serial calls at 62.8 µs per call, including for legal short cuts, and half duty.
Costs exclude warm-up, queue, I/O, history or flush except where explicitly added, and device start time.

| R31b session | What plays, wait and display under this contract |
|---|---|
| Twelve stateful guests at 48 kHz (counts) | Timeline shows the guests unavailable for live wet. Play aligned authored bypass if chosen. Committing during playback does not punch wet/dry holes. Stopped, the user can request an isolated, bounded render of the selected span, if the chain admits. When all twelve (count) rerender from reset for one second (count), `375 × 12 × 62.8 / 0.5 = 565,200 µs` (arithmetic), then device start. No sound from that audition while pending. Show Rendering audition and then Rendered audition, or fail by the cap. |
| Half-second loop and two-second reverb (counts) | Prepared reset audition only, with an explicit Tail cut at loop wrap choice. `24,000 = 187 × 128 + 64` frames (arithmetic). Short cut admitted, cost `188 × 62.8 / 0.5 = 23.6128 ms` (arithmetic after unit conversion). If two seconds (count) of legal history also apply, `(750 + 188) × 62.8 / 0.5 = 117.8128 ms` (arithmetic after conversion). Neither is the tail cost. Complete round plays at every wrap without new guest work. Illegal cut/history or requested tail carry gives explicit refusal and no pending wet wait. |
| Cold scrub | Dry prepared snippet or silence on the next eligible output, with the scrub label. No wet wait or job, even on a hit. To hear the guest at that position, stop and request an audition. |
| 48→96 kHz canonical change (counts) | Stop and fence, then silence while re-arming. Old PCM and old prepared state are ineligible. On a supported fresh audition, the same twelve-guest one-second case (counts) costs `750 × 12 × 62.8 / 0.5 = 1,130,400 µs` (arithmetic), plus setup and device start. Show new rate, Rendering audition and Ready or fail by the cap. Unsupported geometry refuses. The calculation is no live capacity claim. |
| Wrong declared delay | With a zero declaration and a 240-frame witness at 48 kHz (counts), the uncompensated error would be `240/48,000 = 5 ms` (arithmetic). The short test disagrees after 125.6 µs exclusive process cost (arithmetic). No wet result published for the mismatched configuration. Show Latency mismatch, the values and wet-delivery failure. Other admitted timeline audio continues. |
| Uncached export while playing | Required guest wet fails preflight. With a qualified graph or authored bypass, playback continues on its own schedule, export stays Queued until playback stops, then renders its sealed capture. Queue wait equals time until stop plus quiescence, with no fixed maximum. For the review's hypothetical denied 60-second guest export (count), `22,500 × 12 × 62.8 µs = 16.956 s` exclusive (arithmetic); none of that guest work runs. Show the frozen revision and export progress after admission. |

## Native owners and patches

FC is FilmCraft and EC is EffectCraft. Owners below are native seams at the verified pins, not completed
plug-in routes. In FC the aged ring can skip underruns and the device uses try-lock. In EC the feed pull
locks, counts only real audio and the device callback can grow scratch. Both require the new hand-off for
the claimed bounds. The native FC export currently selects the output rate for mixing and can apply a
delivery limiter. EC export calls the comp mixer directly. Neither is current parity evidence.

Size classes are estimates: M changes one subsystem with adjacent call sites. L changes a pipeline boundary
or cross-consumer contract. Patch count is nine in total, five M and four L.

| Patch / size | Native owner and responsibility |
|---|---|
| Shared prepared audio / L | Kit audio adapter. Seals, canonical cuts, immutable PCM, bounded audition and synthetic delay probe. Coordinate playback/export ownership and carry resource charges through retirement. No request-kind change. |
| FC mixer / M | Clip chain `plugins-filmcraft/crates/render/src/audio_fx.rs:361`, graph delays `plugins-filmcraft/crates/render/src/mixer.rs:567`, graph entry `plugins-filmcraft/crates/render/src/mixer.rs:890`. Bind typed placements and keep history, alignments, taps and substitutions in the mixer plan. Check the native pre-roll cap at `plugins-filmcraft/crates/render/src/mixer.rs:505`. |
| EC mixer / L | Comp sum `plugins-effectcraft/crates/render/src/audio.rs:50`, per-pull layer history `plugins-effectcraft/crates/render/src/audio.rs:293`, layer DSP seam `plugins-effectcraft/crates/render/src/audio.rs:386`. Add a shared layer/comp plan with content time, continuation and sibling/nest alignment. Keep unqualified delay gated. |
| FC render-ahead and device / L | Program setup `plugins-filmcraft/crates/ui-egui/src/app/playback.rs:210`, ring/worker `plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:126`, scrub `plugins-filmcraft/crates/ui-egui/src/audio.rs:53`, device claim `plugins-filmcraft/apps/filmcraft/src/audio.rs:481`. Replace untagged publication and the fill mutex on this route. Fence device conversion and advance through substitute. |
| EC render-ahead and device / L | Feeder `plugins-effectcraft/crates/ui-egui/src/audio.rs:438`, pull `plugins-effectcraft/crates/ui-egui/src/audio.rs:84`, scrub `plugins-effectcraft/crates/ui-egui/src/audio.rs:505`, CPAL pull and conversion `plugins-effectcraft/apps/effectcraft/src/audio_out.rs:134`. Pre-size hand-off, tag converted blocks and advance through substitute; device timestamps do not compensate DSP. |
| FC writer / M | Export-rate selection `plugins-filmcraft/crates/export/src/audio_out.rs:62`, mix `plugins-filmcraft/crates/export/src/audio_out.rs:231`, delivery DSP `plugins-filmcraft/crates/export/src/audio_out.rs:257`, run and job bindings `plugins-filmcraft/crates/export/src/run.rs:151` and `plugins-filmcraft/crates/export/src/job.rs:343`. Consume canonical PCM before sink-specific work and enforce queue ownership. |
| EC writer / M | Export mix `plugins-effectcraft/crates/export/src/encode.rs:335`, movie consumption `plugins-effectcraft/crates/export/src/encode.rs:499` and `plugins-effectcraft/crates/export/src/webm.rs:254`, audio-file consumption `plugins-effectcraft/crates/export/src/webm.rs:436`. Consume the same canonical plan, then convert, quantize or encode. Enforce queue ownership. |
| Surface and route admission / M | Both audio editors' native placement and transport UI. Disclose route, cut and bypass before bind. Wire commit-only audition, effective live event position, exact marked spans, rate status and wet-delivery failure. |
| Qualification / M | Both editor adapters, platform audio owners and kit. Run the fixtures below through actual producers, device claims and writer sinks. Release flags attach to measured editor, route, platform, device and load envelopes. |

SoundCraft remains a portability reference. Its offline ownership is
`plugins-soundcraft/crates/mix/src/offline.rs:67`. Its native playback callback seam is
`plugins-soundcraft/crates/playback/src/callback.rs:330`. Within this release neither is a sink.

## Author view

Counts use the same recipes on both sides. Count each distinct author choice or obligation once, grouping
controls and geometry as in r2. Exclude package setup, permissions UI, algorithm internals, and editor-owned
release eligibility, buffers, tickets, qualification and scheduling. The cap and loop policy are editor
decisions and introduce no SDK choice. Route disclosure follows the chosen recipe.

| Matched recipe | Revision 2 concept count | Revision 3 concept count |
|---|---|---|
| Gain using a standard host node | 2: parameter, graph expression | 2: same obligations |
| Carried-state look-ahead compressor | 7: controls, process, state/reset, geometry, latency, history, tail | 7: same obligations, isolated audition subject to admission |
| Standard loudness meter | 2: tap and standard node with typed output | 2: same obligations, tap only when qualified |
| Caption generation | 4: job, scoped source, cue body and typed proposal | 4: same obligations |
| Total | 15 | 15 |

Use the standard meter in both columns. A custom analyser needs an author-defined measurement and report and
earns no reduction from the built-in recipe. Block EQ uses the same prepare boundary for its checks.
Smallest gain recipe, one line (count), illustrative SDK syntax with the input supplied by the host:

```text
gain(input, param("gain", unity))
```

Package boilerplate is outside the recipe line count.

## Falsifiers

Nine fixtures (count). All are unrun. These are gates for the claimed route, including refusal gates.

| ID | Falsifier and deciding observation |
|---|---|
| A · Live sweep | Saturate the admitted graph load; inject rapid gestures and sample-accurate automation. Measure physical output timestamps and coefficients. Missing the stated onset/settle caps or playing obsolete revocable blocks fails Live. |
| B · Supersession and deadline | Commit repeatedly across the release cap with a loaded twelve-guest audition (count). Force late return, trap and retirement. Only the latest complete result may play. Settle the visible status within the cap; a qualified live miss plays an aligned substitute, marks its exact interval and withdraws the branch until re-arm. |
| C · Reset and edge | Compare a half-second loop with a two-second reverb (counts) to the independent reset-round reference. Compare exact-history and forbidden-history cases, and distinguish tail trim from latency flush. Exercise the 64-frame and 32-frame cuts (counts). Clean repetition, proven equivalent pad/crop or explicit refusal; any old-round suffix or silently truncated history fails. |
| D · Cold scrub | Scrub disparate positions with empty and full wet caches and unavailable dry source. Only tagged dry or silence reaches the callback. Wet render starts and replay from an earlier position fail. |
| E · Final claim | Race a processing-rate change, device-only change, edit and revoke against a completed resampled buffer. At 48→96 kHz (counts), reject old-rate bytes after the fence, check rational origins and verify reopen/prime or timed refusal. Inspect callback for waits, locks, allocation and last-owner disposal. |
| F · Delay | True delayed host witness versus parallel dry and a picture cut, then wrong declared zero with observed 240 frames at 48 kHz (counts), plus silent and state-dependent probes. Compare compensated playback, bypass and writer PCM. A false qualification, a known mismatched wet result, or an uncompensated transient fails. |
| G · Tap/export | Compare same-span master tap and WAV/movie canonical inputs on cache hit and independent render with differing legal outer pulls. Include retime, pitch and the doubled-map refusal. Check actual decode/rate/dither limits separately. Different PCM words at the agreed stage, raw-source substitution or eligibility of a missed span fails. |
| H · Export exclusion | Request uncached and cached exports during playback, edit afterward, then stop, start again and revoke before publication. Verify playback reservation, frozen export revision, quiescence and no final file on required-wet failure. Test encoded writer and retirement contention. |
| I · Bind refusal | Required external key and extra bus, each in all entry routes. Refusal precedes execution. Approval and exact scope also gate audition cache reuse. |

## R31b sound disposition

Counts across the table: seven revised, two carried, three held. Revised means a design decision with
qualification pending. Held means the associated release route stays disabled. Carried preserves the accepted
decision. The table maps all sound section verdicts, scheduling replays, and the sound case-credit finding.

| R31b finding | Disposition | Delta and deciding evidence |
|---|---|---|
| §1 author surface, matched recipes and EQ by ear | Revised | Retain matched counts and give the two EQ experiences distinct response contracts. A, B. |
| §2 supersession, gaps under twelve guests, scrub, rate and contention; C3 | Revised | Commit-only isolated rendition, capped ready or failure, dry scrub, stopped re-arm, exclusive export grant. B, D, E, H. |
| §3 live blocks, exact state, short cut, loop-tail cut and device race; C2 | Held | No live guest blocks. Explicit reset-only audition choice and exact replay/cut refusal. C and E apply now. Signed-runner I-1 plus actual device and recovery evidence is required for any future mix-ahead guest offer. |
| §4 misdeclared or positive delay and EC/FC compensation; C1 | Held | Constrain sync wet to trusted zero delay (count). Probe flags mismatch and shares proven latency through the plan. F and the physical sink gate remain due for any positive-latency offer. |
| §5 external key and multiple buses; C4 | Carried | Explicit bind refusal, including before audition. I. |
| §6 timed records, split conflict and writer boundary; C5 | Carried | Keep r2 whole-ticket conflict, markup, and broadcast limit. |
| §7 rendered/track/mix tap, retime and pitch; C6 | Held | D24 plus G at named sinks. Source features carry source identity only. |
| §8 arithmetic, concurrent load and first wet | Revised | Separate modeled ready time, hand-off, UI cap and export exclusion. Give explicit false-delay cost. A, B, E, H. |
| §9 design closure versus demonstrated capability | Revised | Keep C1 and C6 release gates open. Host timing proof and package DSP evidence remain separate obligations. |
| §10 adversarial and cut fixtures | Revised | Add explicit oracles for invalidation, bad delay, legal short cuts and export under revision/rate/authority races. |
| §11 release labels and consumer coverage | Revised | Qualify Live and Rendered audition independently. Wet timeline, wet delivery and derived features each require their specific routes. |
| Case coverage and freeze criteria | Revised | PR080's standard EQ component is conditional on A and writer parity for delivery. PR081 still lacks custom live processing. AE017 still needs its admitted tap/picture binding. Count of newly verified end-to-end cases: zero. Keep R31b's other partial routes at their existing paper grade. |

**Unverified.** No timing, guest latency, loopback, PCM equality, sink behavior, sandbox or contention test was
run. The caps, reset/replay and single-grant behavior are proposed. Which devices and rates meet them, actual
runner stop budgets and safe export checkpoint support remain unverified. D24's coupled map, support and
pitch decisions, and the derived tap qualification, are open. This draft supplies no release qualification.
