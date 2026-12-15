# A9-1 · Live audio under two request kinds

> **Integrator note (Fable, 15 December 2026).** Task A9-1, returned by 08:12 UTC. Astra's first assignment from
> [D39](D39-astra-r3-position.md): on paper, two request kinds are enough for live audio. Input to contract revision
> 3. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task A9-1 · pins verified: SoundCraft `5497ed5a0b3b`, FilmCraft `9a5b06ca4b9f`,
EffectCraft `212e73e0a0af`, D04 revision 2 at `ed2af48`. Sol Medium, not reviewed; source reading and arithmetic only.

**Verdict.** Two request kinds suffice on paper. The deciding event is a missed worker deadline just before a
wrap, with a later completion for a position that recurs next round. The hand-off must reject the late samples
and the state derived from them before accepting the next round. Prepared evaluation can express this with a
continuity fence and a host-owned reset. D39 needs the ordering and recovery rules below before it can offer a
live route. No editor, guest, or fixture ran.

## Current native paths

Numeric settings below are source counts (frames, samples, samples per second or elapsed time) unless labelled
arithmetic or estimate. Dates, pins, section identifiers and source coordinates identify the inputs.

**SoundCraft.** cpal marks the audio thread, fills preallocated scratch through `AudioState::fill`, and converts
to the device format. The requested output rate is tried before the session rate, then a device default or
usable format. The device can reject the requested period and get its default. The settings offer buffers
from 32 to 8,192 frames and rates from 44,100 to 192,000 Hz, filtered against the device.
See plugins-soundcraft/crates/playback/src/stream.rs:63,
plugins-soundcraft/crates/playback/src/stream.rs:112, plugins-soundcraft/crates/playback/src/lib.rs:308,
plugins-soundcraft/crates/playback/src/devices.rs:10 and plugins-soundcraft/crates/playback/src/devices.rs:84.

- **Callback and insert.** The callback computes step as session Hz / device Hz × transport speed, with speed
  clamped to 0.1–4×. The render quantum is ceil(callback frames × step), clamped to 1–512 session frames and shortened
  at a range or loop boundary. The callback can render several quanta and interpolates pending samples into the
  device buffer. `render_next` supplies input and MIDI to `MixEngine::render`. The strip renders clips or
  monitored/instrument input, applies trim, then runs inserts in place before fader/mute and pre-fader sends.
  Each active insert gets block-start parameters and transport, runs synchronously, and contributes its reported
  latency to compensation. See plugins-soundcraft/crates/playback/src/callback.rs:416,
  plugins-soundcraft/crates/playback/src/callback.rs:674, plugins-soundcraft/crates/playback/src/callback.rs:716,
  plugins-soundcraft/crates/playback/src/callback.rs:836, plugins-soundcraft/crates/playback/src/lib.rs:46,
  plugins-soundcraft/crates/mix/src/strip.rs:432, plugins-soundcraft/crates/mix/src/strip.rs:528
  and plugins-soundcraft/crates/mix/src/lib.rs:519.
- **Loop, locate and transport.** Wrap moves the position to loop start. `begin_block` releases instrument notes
  and clears live-note/fader bookkeeping on a position jump, but leaves insert processors running across the
  cut. Explicit Locate and Play clear pending data and interpolation position, then reset the mix. Stop resets
  the mix, clears the play range and loop, and stops timeline audio. The stopped callback can still monitor
  input/MIDI, otherwise it emits zeros. The mix reset reaches insert DSP and delay compensation.
  See plugins-soundcraft/crates/playback/src/callback.rs:352,
  plugins-soundcraft/crates/playback/src/callback.rs:676, plugins-soundcraft/crates/playback/src/callback.rs:823,
  plugins-soundcraft/crates/mix/src/lib.rs:280 and plugins-soundcraft/crates/mix/src/lib.rs:488.
- **Bypass.** Skips processing and stops counting that slot's latency immediately. Sync keeps the existing
  instance when id and channels match and no replacement is pending. Bypass alone leaves its state parked.
  A nonfinite output silences the strip block and flags the slot for containment.
  See plugins-soundcraft/crates/mix/src/lib.rs:375, plugins-soundcraft/crates/mix/src/strip.rs:440
  and plugins-soundcraft/crates/mix/src/strip.rs:570.
- **Rate, period and device.** A session-rate change prepares replacement external instances on the UI side,
  then the callback creates a new mixer, hands off the old plugins and adopts replacements. The rate branch
  alone does not flush the pending sample buffer, whose resize is separately tied to channel changes. A
  hardware rate, buffer or device setting stops and replaces the Player, locates the new one at the old
  position, and refuses changes during recording. A backend default-route change can continue. Lost or invalidated
  streams stop through the UI trouble path and can be reopened by Reconnect. An unavailable stream can use a
  silent clock. See plugins-soundcraft/crates/playback/src/callback.rs:330,
  plugins-soundcraft/crates/playback/src/callback.rs:1256, plugins-soundcraft/crates/ui-egui/src/app/audio.rs:15,
  plugins-soundcraft/crates/ui-egui/src/app/audio.rs:56, plugins-soundcraft/crates/ui-egui/src/app/audio.rs:119,
  plugins-soundcraft/crates/playback/src/stream.rs:87 and plugins-soundcraft/crates/playback/src/lib.rs:364.
- **Underrun.** There is no worker-output queue at this insert seam. Native callback over-period work and CPAL
  xruns have separate counters, with no per-insert substitute or DSP reset on xrun. The panic guard latches failure,
  stops transport and fills silence.
  See plugins-soundcraft/crates/playback/src/stream.rs:76,
  plugins-soundcraft/crates/playback/src/callback.rs:60 and plugins-soundcraft/crates/playback/src/callback.rs:122.
- **Bounce today.** Fresh offline engine, 1,024-frame engine blocks, head compensation for latency, and only
  the requested output range. The extra render for latency is distinct from emitting an effect tail beyond it.
  This path cannot establish parity with the callback's cuts and block-start parameter reads.
  See plugins-soundcraft/crates/engine/src/io.rs:440, plugins-soundcraft/crates/mix/src/offline.rs:67,
  plugins-soundcraft/crates/mix/src/offline.rs:95 and plugins-soundcraft/crates/mix/src/strip.rs:609.

**FilmCraft.** Desktop Program playback primes a block, then a worker mixes 1,024 device frames at a time,
targeting about 200 ms of ring lead (source setting). Default hardware requests are 512 frames and 48,000 Hz,
subject to device support. The mixer uses sequence rate and resamples for the device, rebuilding resampling
state on sequence-rate/layout change. Track/Mix inserts run pre/post fader, and clip FX run upstream. Disabled
or bypassed inserts leave the active graph. A pull continues a cached graph at matching next sample and
structure, else builds a fresh one with pre-roll. Automation grids are 64 samples for inserts and 256 for clip FX.
See plugins-filmcraft/crates/ui-egui/src/app/playback.rs:192,
plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:20, plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:126,
plugins-filmcraft/crates/engine/src/settings/prefs.rs:208, plugins-filmcraft/apps/filmcraft/src/audio.rs:360,
plugins-filmcraft/crates/ui-egui/src/audio.rs:73, plugins-filmcraft/crates/render/src/mixer.rs:3,
plugins-filmcraft/crates/render/src/mixer.rs:341, plugins-filmcraft/crates/render/src/mixer.rs:929
and plugins-filmcraft/crates/render/src/audio_fx.rs:357.

- Loop restart seeks to the marked start and restarts Play on the UI clock crossing the end. It is not a
  sample-cut inside the worker. A scrub stops running Program playback and pulls its own range. Stop drops the
  stream/fill and the ring worker sees its stop flag. A new Play builds a new feed, with no separate Program
  continuity key in the native mixer cache. Hardware settings stop/configure/restart active playback from the
  playhead. Lost/invalidated device recovery can reuse the fill at the same device rate and channel count.
  See plugins-filmcraft/crates/ui-egui/src/app/playback.rs:132,
  plugins-filmcraft/crates/ui-egui/src/app/playback.rs:173, plugins-filmcraft/crates/ui-egui/src/app/playback.rs:371,
  plugins-filmcraft/crates/ui-egui/src/audio.rs:52, plugins-filmcraft/crates/ui-egui/src/app/prefs.rs:99,
  plugins-filmcraft/apps/filmcraft/src/audio.rs:374, plugins-filmcraft/apps/filmcraft/src/audio.rs:392
  and plugins-filmcraft/apps/filmcraft/src/audio.rs:530.
- Ring underflow zero-fills missing frames and advances the device clock. The worker skips owed frames and
  drops late prefixes. A discontinuous mixer pull can rebuild and pre-roll, adding work when already behind.
  The device's separate `try_lock` contention or mixer panic returns silence without advancing that clock.
  Web Program and scrub currently have direct mix paths.
  See plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:149,
  plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:171, plugins-filmcraft/apps/filmcraft/src/audio.rs:481,
  plugins-filmcraft/crates/render/src/mixer.rs:929 and plugins-filmcraft/crates/ui-egui/src/app/playback.rs:208.

**EffectCraft.** Desktop cpal pulls a stereo feed from the mix-ahead worker. Feeder blocks are at most 1,024
frames and the target lead is about 200 ms (350 ms on web, source settings). The preview rate is used on device
when supported, otherwise output uses the device default and preview uses rate conversion. Linux/FreeBSD
request a supported short period (target arithmetic: rate / 100, clamped to 256–2,048 frames before driver
clamp), with default-period fallback. The out-of-range device selection falls back to default on open.
See plugins-effectcraft/crates/ui-egui/src/audio.rs:195,
plugins-effectcraft/crates/ui-egui/src/audio.rs:222, plugins-effectcraft/crates/ui-egui/src/audio.rs:258,
plugins-effectcraft/apps/effectcraft/src/audio_out.rs:21, plugins-effectcraft/apps/effectcraft/src/audio_out.rs:85
and plugins-effectcraft/apps/effectcraft/src/audio_out.rs:191.

- A loop clips the feeder block at the work-area end and wraps its cursor. Stop drops playback, while a new
  preview opens with current device preferences and a fresh feed at its start time. A timeline seek stops
  preview, and audio scrub requests a separate range. The native open path fixes device/rate/period for the stream, and
  the callback error handler logs.
  Layer effects run before Audio Levels, respect the effect switch and per-effect enable, and recompute from
  pre-roll on each pull. This applies at wrap and seek too and uses the same `mix_comp` entry as export.
  On a feed shortage the callback writes zeros, counts only real audio toward the clock, and resumes queued
  audio without a skip. The pull currently takes a blocking mutex.
  See plugins-effectcraft/crates/ui-egui/src/audio.rs:84, plugins-effectcraft/crates/ui-egui/src/audio.rs:438,
  plugins-effectcraft/crates/ui-egui/src/app/playback.rs:73, plugins-effectcraft/crates/ui-egui/src/app/playback.rs:100,
  plugins-effectcraft/crates/ui-egui/src/app/playback.rs:122,
  plugins-effectcraft/crates/ui-egui/src/panels/timeline.rs:3058,
  plugins-effectcraft/apps/effectcraft/src/audio_out.rs:133,
  plugins-effectcraft/apps/effectcraft/src/audio_out.rs:158, plugins-effectcraft/crates/render/src/audio.rs:86,
  plugins-effectcraft/crates/render/src/audio.rs:292 and plugins-effectcraft/crates/export/src/encode.rs:336.

## Prepared evaluation rules

D04-contract.md r2 §1 describes a pure render and whole-request publication. D39-astra-r3-position.md §1,
“Audio blocks, prepared evaluation,” and “Request model and evidence” put arming, state continuity and per-unit
outcomes inside evaluation. This preserves the need for a stream protocol from D36a-soundcraft.md §§4,9,
the family duties in D37-common-life-cycle.md §§3,6, R36-probes-vs-foundation.md §3's separate schedule and result
axes, and D38-simple-base.md §§2,7's carried-state opt-in. Where D32-sound-timed-data.md §2.3 proposes keeping
state through small skips, D39 forbids promoting late state. Replaying input in a fresh generation can yield
the same state when bounded exact reconstruction is possible.

- **Arm.** Off-thread capture and admit one pinned chain per placement and consumer continuity domain, with
  fixed rate, layout, grid, latency, allowed input and events, reset anchors, pre-roll and tail policy, deadline,
  worker lead, failure limit and fallback. Prepare before arming. Device periods and guest block sizes are
  independent. An absolute sample grid, deterministic boundary cuts and a preallocated surplus buffer normalize
  the guest calls across live and bounce. Read controls at the content time carried by the audio, accounting for
  upstream delay. Require equivalent output across legal cuts and the same deterministic processing in both
  consumers. Bound the aggregate worst case, including short loops, resets and
  old work still retiring.
- **Identity and ownership.** Tag each unit with lease/authority and continuity generations, content start and
  length, loop round, monotonic sequence and predecessor, plus the sealed dependencies and event revision.
  One worker owns the DSP per chain. It may run serially ahead on private speculative state and queue bounded
  descendants. Only a matching accepted prefix can become authoritative. No per-block guest checkpoint or
  callback state copy. If a predecessor fails, the dependent suffix loses eligibility even if already mixed
  into a device-ready buffer. Carry the dependency fence to the last revocable hand-off.
- **Order.** Acceptance and invalidation must have a defined linearization order at the device hand-off, using
  a bounded lock-free gate with a generation/sequence claim. A ready queue entry alone authorizes nothing.
  A competing miss, stop, edit, revoke, or rate/routing change that wins closes old acceptance first. A lost
  claim falls back in bounded time. Already submitted frames are irrevocable. Each demand and lease settles
  once. Retain old instance, output and memory charges until the worker and consumer release them, then
  retire off-thread. A revocation is closed until fresh authority is granted and a lease is admitted.
- **Recover.** A missed hand-off advances the output cursor using aligned dry or silence and invalidates the
  missed state and dependent successors. Move to a new continuity generation. Fresh worker reset and bounded
  replay from the declared anchor may target a future unit, suppressing replay output. Admit it only when
  the entire necessary history and lead are available. If no legal reconstruction can make the deadline,
  keep the marked substitute through a declared recovery window, then fail the placement (or refuse live at
  arm if this recovery cannot be bounded). Do not spend the callback's time chasing the cursor.

## Eight events

The calls below are schematic. `prepare` binds fixed geometry, `reset` initializes carried DSP at a host
boundary, and `process` sees only bounded audio, controls and offsets. None of the events needs a new result kind.

| Event | Guest calls, carried state and reset | What reaches the mixer and why it fits evaluation |
|---|---|---|
| Steady playback | Prepare once, reset at start for carried DSP, then process consecutive demands. Private worker state is carried through the accepted prefix. | Publish current checked audio. On miss use aligned dry or silence. Finite samples are the result. |
| Loop wrap with reverb | Finish the boundary-cut block. Host schedules reset at loop start before processing the next round. This offer cuts the old reverb tail at wrap. Worker can prepare the reset round ahead, tagged for that round. | Same content position next round has a distinct identity. If the new round is late, aligned substitute starts at the boundary. Reset is a schedule event. |
| Seek | Host closes old continuation and selects a new anchor. Worker resets and, where armed, processes pre-roll privately, then calls process at the destination. | Discard old-position results and successors. Hold to the declared substitute until a checked destination block is ready. No edit or history step. |
| Look-ahead limiter | Prepare reports fixed delay before admission. Worker keeps detector and delay line. Host aligns dry and sibling paths to DSP plus transport lead. At a declared boundary, bounded edge input flushes only the old round's delayed in-range frames. | The delayed dry path/silence occupies the same output span when wet is late. A new latency needs re-arm and boundary realignment. Delay is schedule metadata. |
| Worker misses one deadline | It may still return from process. Host closes that state lineage, fences its suffix and requests reset/replay for a future demand on a fresh lineage. | Substitute immediately. A late wet block is never replayed. If a fresh lineage misses the next deadline too, use the same miss rule. Per-unit failure is an evaluation outcome. |
| Worker misses several deadlines | Worker does only bounded recovery for a selected future target. If it cannot catch up within the armed limit, retire that chain off-thread. Reset again only on an admitted restart. | Play the marked substitute and eventually report failed. No repeated unbounded pre-roll or silent change in latency. The lease can settle as failed. |
| Parameter change mid-block | An authored event at offset k comes in process's event view, or the kit splits at k under one canonical rule. State continues across that cut. A UI edit arriving after cutoff gets the first admissible future event sample, with dependent speculative work fenced and rebuilt or substituted. | Samples before k use the old value, those from k use the new value. Never rewrite already submitted samples. On recompute miss use aligned substitute. Control data is evaluation input. |
| Offline bounce of the same chain | Prepare an independent instance with the same pin, initial state, sample rate, inputs, event timeline, reset sequence, cuts, pre-roll, edge and tail policy. Call the same process and wait off-thread under limits. | Compare latency-aligned PCM before device resampling, mapping and encoding. Healthy live and bounce must match. If live substituted, the affected interval cannot certify parity. A bounce either evaluates wet or fails, and cannot certify a substitute as wet. No shared live state or edit is needed. |

Parity includes successful recovery only where replay reconstructs the reference state, or from the next
canonical reset. An extra reset that changes the sound marks a discontinuity until a common anchor. Comparing
a clean bounce to an actual performance containing dry/silent gaps cannot give equality over those gaps.
Reproducing that performance would require capturing its input, control and fallback decisions as its own
record. A normal bounce with no loop compares the matching traversal; a loop parity fixture renders the same
finite sequence of rounds.

**Ordered wrap trace (counts, illustrative).** Loop `[0,96)`, grid 64 frames. Round A processes `[0,64)`
and `[64,96)` (arithmetic: 32 frames). The host accepts A's final unit, cuts its tail and expects round B,
new sequence at position 0. Worker resets before B's first process. An A completion arriving at B's
position 0 loses on round/sequence even if generation and length match. If revoke wins before B's device
claim, its ready output is ineligible and fallback sounds. The old state is freed only after worker/queue
ownership has returned. Re-arm with current authority uses a fresh lease.

**Ordered miss trace (same counts).** A's 32-frame final unit misses while the worker still owns its state.
The device claims the missing span for fallback and fences the old lineage, including B output already
queued under it. Any return from that worker is discarded before hand-off. Worker may build a fresh B
from the canonical loop reset if lead permits, otherwise the next admissible boundary or failure limit governs.
A concurrent revoke/rate change can invalidate that recovery too. Cancellation cannot release the old
instance's reservation while the old call is still in flight. A valid restart publishes only from the fresh
lineage. These traces exercise D39 “Agree these fixtures,” late audio, and “Next assignments,” item 1.
D36a-soundcraft.md §6 F2 separately motivates testing that controls follow the delayed content.

**Author surface.** A gain declares the gain parameter and writes the sample transform over the input block.
A compressor opts in to carried state, initializes/resets its envelope and delay line, and writes the block
transform. Declare bounded history and any look-ahead/tail. The host and kit own scheduling, generations,
transport cuts and fallback.

## Deadline arithmetic

Inputs: 48,000 frames per second per channel, blocks of 64, 128 and 512 frames (counts), one sandbox crossing
(count) priced at an assumed 5, 20 or 50 microseconds (estimates). Deadline µs = frames × 1,000,000 / 48,000.
Remainder = deadline − crossing estimate. Rounded to three decimal places (arithmetic).

| Frames (count) | Deadline (µs, arithmetic) | After 5 µs | After 20 µs | After 50 µs |
|---:|---:|---:|---:|---:|
| 64 | 1,333.333 | 1,328.333 | 1,313.333 | 1,283.333 |
| 128 | 2,666.667 | 2,661.667 | 2,646.667 | 2,616.667 |
| 512 | 10,666.667 | 10,661.667 | 10,646.667 | 10,616.667 |

Remainders are arithmetic ceilings for a hypothetical lone call. Mixing, copies, checks, scheduling jitter,
other chains, multiple crossings and fallback all consume the period or worker lead. No cost was measured.

## Host and kit changes required

**Callback contract.** No allocation, lock (including try-lock), wait, guest execution/RPC, unbounded retry,
logging or last-owner disposal. It performs bounded copies/mix, an eligibility claim, counters and a ready
substitute. Off-thread the kit pins and prepares sandbox instances, grows memory to its sealed cap, resolves
permissions and dependencies, and preallocates audio/event views, rings, staging and alignment buffers,
retirement capacity and fallback. It bounds stop/retirement, transfer costs, worst-case graph work and memory
including speculative suffixes and concurrent old leases. Explicitly refuse unavailable grants, unsupported
rate/layout/routing, unbounded reads/state/history/recovery, latency changes within a lease, excessive lead,
and routes whose graph, device or fallback cannot meet the bound. Scrub, reverse/shuttle, live monitoring with
unknown future input, and web/direct callback paths need their own admitted buffered offer, marked rendition
or refusal. If the final mix cannot isolate invalid wet dependencies in time, use prepared aligned mix
fallback or silence for the whole affected span.

- **SoundCraft native.** Move construction, sync, resets and guest-adjacent mixer work to a worker-backed
  path with bounded feeds and off-thread retirement. Replace callback meter mutexes and remove allocation
  paths when swapping graphs, rates and channels. Change plugins-soundcraft/crates/playback/src/stream.rs:72,
  plugins-soundcraft/crates/playback/src/callback.rs:330, plugins-soundcraft/crates/playback/src/lib.rs:155,
  plugins-soundcraft/crates/ui-egui/src/app/audio.rs:15, plugins-soundcraft/crates/mix/src/lib.rs:346
  and plugins-soundcraft/crates/mix/src/strip.rs:432.
  Put stable placement/consumer identity, canonical event timing and fixed delay-matched bypass at the insert
  seam. Share the schedule and latency/tail policy with plugins-soundcraft/crates/mix/src/offline.rs:67
  and plugins-soundcraft/crates/engine/src/io.rs:440. See D36a-soundcraft.md §§4,8.
- **FilmCraft native.** Add tagged, sample-exact segmented Program demand, a miss/recovery fence in the
  play-ahead path, and consumer-scoped chains instead of treating skip as a generic random pull. Enforce
  fixed delay and fallback through the resampler and output ring. Remove the device fill mutex and pre-size
  conversion scratch. Route export through the same prepared scheduler and fence callback-direct routes.
  Change plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:149, plugins-filmcraft/crates/ui-egui/src/audio.rs:73,
  plugins-filmcraft/crates/ui-egui/src/app/playback.rs:371, plugins-filmcraft/crates/render/src/mixer.rs:929,
  plugins-filmcraft/crates/render/src/audio_fx.rs:357, plugins-filmcraft/apps/filmcraft/src/audio.rs:481
  and plugins-filmcraft/crates/export/src/audio_out.rs:236. See D32-sound-timed-data.md §§2.3,6.

## Fixtures to run at the actual hand-off

| Fixture | Observe | Cheapest wrong implementation it rejects |
|---|---|---|
| A late block never waits | Hold worker beyond the deadline, then return the block while a later one is queued. Callback submits aligned fallback, counts the gap and never touches the held lock or waits for a reply. Prolong the hold to the armed failure limit. | Blocking receive, repeat-last block, or ready suffix accepted on arrival order. |
| Short loop reset with revoke | Use the wrap trace with a reverb impulse before the cut. Reuse the content address, race revoke and rate change against acceptance, hold old work through re-arm. No stale tail, old-rate acceptance or early release. | Key on content position alone, check grant only on enqueue, or free the buffer on cancellation. |
| Seek after a miss | Delay a wet reply across an explicit seek. Fresh destination matches an independently reset/pre-rolled graph with the same anchor; dry/silence covers the gap. | Resume the interrupted delay line or accept a stale successor at the seek destination. |
| Limiter latency under bypass | Impulse on a parallel path. Force a late limiter block and toggle bypass without re-arming. Sample alignment and a post-insert gain event stay on the intended content sample. Then test a latency change at a new arm boundary. | Instant dry wire or latency dropped on the first failed block. |
| Parameter on an interior sample | Step gain at an interior offset, with different consumer cuts and an edit racing a prepared block. Check exact first changed sample and report the scheduled offset. | Read once at callback start or accept obsolete queued audio after the edit's effective boundary. |
| Bounce equals live | Capture timely live PCM before device conversion. Compare independent bounce with the same reset/pre-roll/event sequence, ending/tail and different outer cuts. Inject a miss and require the affected span to lose its parity claim. | Use a different offline process mode/block grid, share live state, or certify fallback as wet. |
