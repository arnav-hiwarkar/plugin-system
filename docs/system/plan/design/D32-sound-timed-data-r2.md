# D32 · Sound and timed data (revision 2)

> **Integrator note (Fable, 15 December 2026).** Task D32-r2, returned by 08:12 UTC. Revision 2 of
> [D32](D32-sound-timed-data.md): 15 author concepts, pre-rendered guest blocks, no sidechain in the first release.
> Reviewed in [R31b](R31b-text-sound-r2-recheck.md): live guest blocks are blocked. Revision 3 is running.
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task D32-r2 · EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, SoundCraft `5497ed5a0b3b`,
PhotoCraft `f488dbacd4bb` (inventory), D04/D13b/cases from `design/three-editor/medium-ed2af48`.
Sol Medium draft, revision 2, not reviewed; source reading and arithmetic only.

## 1 · What an author writes

The common base keeps two request kinds, Evaluation and Change. A graph is a typed Evaluation result, a block
function uses prepared Evaluation, and a job orchestrates bounded Evaluation and, if needed, one Change.
“Prepared” applies to offline block evaluation as well. The runtime and permissions in D13b-runtime-permissions.md
§§1, 4, 6 apply on every route. A WebAssembly guest gets scoped values and checked buffers, with no network.

The examples use illustrative SDK syntax. Count one concept per distinct choice or obligation the author must
learn for that recipe, including author-facing routing labels where r1 taught them. Exclude package setup,
permissions UI, and the DSP or language algorithm itself. Count a named group of parameter or geometry choices
once in each version. The r1 counts reconstruct the nearest recipe from D32-sound-timed-data.md §§1.5, 2.4, 3.4,
4. R1 gave no live loudness plugin recipe, so the comparison uses its final-mix analyser.

| Author task | Shape and smallest body in r2 | R1 concepts | R2 concepts |
|---|---|---|---|
| Audio gain | **Graph.** Define one gain parameter. Return `gain(input, amount)` with a typed host node. | **4:** K label, parameter, node graph, separate parameter binding. | **2:** parameter, graph expression. Typed node arguments bind the parameter. |
| Carried-state look-ahead compressor | **Block function.** Define compression controls, initialize/reset the detector and delay line, and transform an input block with events. Declare supported geometry, latency, pre-roll and tail. | **7:** S/H choice, parameters, process, carried state/reset, prepared geometry, latency, tail. | **7:** parameters, process, carried state/reset, geometry, latency, pre-roll, tail. |
| Loudness meter | **Graph.** Return `loudness(tap)` from a selected track or mix tap. The host node supplies integrated/short-term/momentary values and a typed report. Its observation branch leaves the signal path intact. | **4:** analyser entry, folded-mix binding, measurement body, report schema. | **2:** tap, standard node including its output. |
| Caption generator | **Job.** Read a selected transcript or clip, form timed cues and return a typed proposal for a caption track. | **5:** M label, job, source selection, cue body, document edit. | **4:** job, scoped source selection, cue body, typed proposal. |

R2 total is 15 concepts across the four recipes versus 20 in r1. The compressor count trades schedule selection
for an explicit history obligation. A custom loudness algorithm would need a job or a later observation profile.
For gain, the first path is one typed recipe expression. It avoids an optimizer that guesses whether arbitrary
Wasm equals a built-in node. The same graph vocabulary also covers standard EQ and dynamics.

Authors see typed parameters, input/output meanings, capability reasons and, for stateful code, the processing
contract in §3. The SDK supplies ticket fields, lease IDs, ring geometry, device periods, worker transport, cache
keys, placement IDs, acceptance fencing, scheduling and permission plumbing. Job authors express their desired
edit, with the ticket captured and checked by the host. The editor exposes the actual route to the user.

## 2 · How the host schedules the three shapes

| Route | When it runs | What the user sees |
|---|---|---|
| Live host graph | An admitted graph executes on a host audio worker during playback. Graph construction and validation finish before arming. The same nodes run offline. | Placement or tap shows **Live**, with its stage and any startup preparation. |
| Ahead of the playhead | First release: render a block function off the live path into a checked rendition and play it when ready. Later: a qualified stateful offer can evaluate blocks ahead on an isolated runner. | **Rendering audio**, then **Rendered playback**, or **Live** for a qualified worker route. |
| Offline | Jobs run on bounded job lanes. Bounce evaluates the same graph or block function, or reuses an exact eligible rendition. Author jobs can yield data or stage an edit. | Progress and a report, with review for edits and a visible reason for any failed output. |
| Refusal or runtime miss | Refuse before placement when no supported route exists. If rendered playback is pending or a previously armed route misses, play prepared aligned dry, or silence where no legal dry path exists. | Show a reason at placement. On a miss, show **Bypassed: audio late** or **Muted: audio unavailable**, and log the affected span in transport diagnostics. |

A placement preflight checks grants, route and tap identity, channel layout, fixed rate/geometry, and declared
latency, history, tail and edge support. It then checks the qualified editor/platform limits on aggregate
work, memory, lead, reconstruction and fallback for that graph. This determines which routes the host can offer.
A runtime timing sample can report a miss and close an armed route. It cannot by itself turn a package into a
live offer. Keep that offer explicit even when two machines qualify for different routes. The meter has its own
tap selection and reports a gap in any substituted span. A complete offline measurement over the same admitted
tap can certify a result. Measuring the encoded file needs a separate decode-and-measure route.

A rendition is eligible only for its exact pin, current authority, input/source revisions, occurrence, tap,
routing, time-map, canonical rate, layout, profile, events, reset/edge policy, automation and requested coverage.
Seal transitive dependencies and recheck before reuse and hand-off. Stale audio may supply no fresh wet result.
Scrub, shuttle, reverse, direct web callbacks and monitoring of uncaptured input get only a separately qualified
buffered route or rendition, or an explicit refusal/marked substitute. An unavailable plug-in remains visible
on reopen. Required wet bounce fails with a reason. An authored bypass can be bounced as part of the edit.

## 3 · Stateful block function contract

`prepare(geometry)` seals the resolved facts below before admission. The author supplies the state initializer,
the reset behavior for those facts, and `process(input, controls, state)`. The SDK generates the typed block and
event views. Output is exactly the demanded number of finite planar PCM frames in negotiated channel order.

| Fact | Meaning |
|---|---|
| Rates, layouts and block sizes | Supported integer processing rates, channel layouts, absolute grid options and legal boundary cuts, with positive bounded frame lengths. Admission rejects unsupported geometry or cuts unless the profile defines equivalent, bounded padding and cropping. |
| Latency | Fixed nonnegative frames at that processing rate, including algorithmic look-ahead. It stays fixed within an arm. |
| Pre-roll | Finite input history needed to reconstruct state from reset, with legal preceding support and reset anchors. A bound is a correctness promise, not a convergence guess. Replay earlier canonical history when required. Refuse a route that cannot do it exactly within its bounds. |
| Tail | Finite frames of meaningful output after source end under the declared edge rule. Latency flush makes delayed in-range output available. Tail policy determines whether additional frames are emitted. |
| Reset points | Declare supported start, seek/replay, loop head and re-arm boundaries and required input/edge conditions. The host schedules them. A plug-in that requires uninterrupted history can still render offline from a supported canonical start. |
| Sidechain | An explicit input declaration. The first release accepts an empty key list and one main input bus. See §5. |

Host accounting composes history and future reads through a chain, including latency alignment, bounded
reset work and tails. A native cap cannot truncate a guest's required history and still call the result valid.
Use an absolute sample grid, deterministic boundary cuts, and a preallocated surplus buffer to normalize outer
pull sizes. Require equal output across legal cuts, including automation events at interior sample offsets.
Controls attach to the content the samples represent, even when upstream delay changes the evaluation position.
A live edit takes effect at its first admissible future event sample. Fence and rebuild affected queued work.

- **Start and seek.** Close the old continuation on a seek. Reset off-thread from the admitted anchor, replay
  sealed input plus events and suppress warm-up output. Only the first complete, checked destination block can
  become wet. A pending start is visible. A running preview with a gap consumes aligned fallback.
- **Loop wrap.** Use half-open sample ranges and split at the exact end. Arm the next round ahead with its own
  identity and canonical reset at the loop head, primed using the same authorized history as the first round.
  No previous-round state or tail crosses the cut. Finish delayed in-range samples with the admitted edge
  input, zero outside the cut unless the declared profile supplies an authorized alternative. A short loop whose
  repeated prep cannot keep up is rendered in advance or refused. An arbitrary wrap never invokes reset on
  the callback.
- **Rate, layout, routing or latency change.** The host closes the old arm and invalidates queued work at the
  effective boundary, including conversion pending under the old geometry. A worker captures again, prepares
  at the new rate/layout, recalculates delays, pre-rolls and primes. The new route begins on one aligned boundary.
  Before that boundary submit only eligible old-route work. After it use newly aligned dry or silence until
  new wet is eligible. An unsupported rate gets a reason. A device-only rate change can retain the processing
  rate if the adapter qualifies it, with a fresh output hand-off and conversion state.
- **Bypass and recovery.** Authored bypass keeps the reserved latency and computes state from the same input on
  the same timeline while its branch is running. It selects delay-matched dry at the event sample. A failure
  bypass closes the wet lineage. A future recovery uses reset and exact replay on a fresh lineage or waits for
  the next canonical reset. A bounded recovery window ends in a visible failure if exceeded. Undo restores
  authored values and invalidates the affected lineage. It never restores private DSP memory as document state.
- **End and bounce.** At the approved output end flush in-range delay. Clip/layer placements cut their extra
  tail at the owned boundary in the first offer. Bus or explicitly extended output can emit a finite declared
  tail only on qualified routes. Live and bounce must produce equal aligned PCM before device/output-rate
  conversion, for identical pin, sample rate, controls, input, authored bypass, traversal, boundaries and
  initial state wherever both are timely and healthy. Compare the same finite loop traversal. A miss or recovery
  without exact prior-state reconstruction marks the affected interval through the next common reset.

**The last revocable hand-off.** A unit carries lease and authority, continuity generation, content span,
round, monotonic sequence and predecessor, plus sealed dependency and event identity. A single worker owns
a chain's speculative state. Valid output and its lineage can advance only through an accepted prefix.
At device submission, including after resampling, a bounded lock-free claim orders acceptance against a
miss, stop, seek, edit, re-arm or revoke. On miss advance the cursor with aligned substitute, fence every
dependent successor even if already mixed, and discard late output and late state. If invalid wet cannot be
isolated in time, use the prepared aligned mix substitute or silence. Submitted samples are irrevocable.
Hold reservations until both worker and consumer retire the work off-thread. No allocation, lock, guest call,
RPC, wait or last-owner disposal on the callback. Settle each block and the parent lease once.
See A9-1-live-audio-kinds.md, “Prepared evaluation rules” and “Eight events”.

## 4 · Latency and adapter work

A reported delay L shifts processing demand forward by L at the processing rate and reserves alignment for
sibling paths and dry. It does not shift the audio's content timestamp. Sum serial delays and align each merge
to the largest accumulated delay. Scheduled work consumes L plus the admitted buffering and margin before
delivery. Device buffering remains a separate clock concern. A 5 ms limiter at 48 kHz reports 240 frames.
An impulse at a picture cut must still reach the matching content sample on every timely route. If a route
cannot provide the lead or alignment, it is rendered or refused. Never publish an uncompensated wet preview.

**FilmCraft.** Desktop Program fills a worker ring in 1,024-frame blocks toward 200 ms of lead
(`plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:20`, `:22`). Native clip chains already sum delay and read ahead
(`plugins-filmcraft/crates/render/src/audio_fx.rs:397`, `:418`, `:424`). The mixer computes insert and route
delays, bounds the compensation, and reads ahead (`plugins-filmcraft/crates/render/src/mixer.rs:567`,
`:582`, `:593`, `:955`). Current graph reuse keys on structure and next sample (`:929`, `:932`),
and pre-roll caps the native chain (`:505`). Add explicit admitted clip/strip placements to those two
files with stable occurrence and consumer identity, declared history/tail, delay-reserved bypass and typed
refusal. A refused plug-in must never disappear as an unknown native insert. Add exact boundary demands,
tagged PCM and recovery fencing at `plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:149`,
`plugins-filmcraft/crates/ui-egui/src/app/playback.rs:371` and
`plugins-filmcraft/crates/ui-egui/src/audio.rs:73`. The CPAL seam at
`plugins-filmcraft/apps/filmcraft/src/audio.rs:481` needs a lock-free pre-sized hand-off. Export currently
sets the sequence mix rate to output rate (`plugins-filmcraft/crates/export/src/audio_out.rs:66`) and
calls the mixer at `:236`. On the new plug-in route share the same canonical processing rate and
schedule with preview, then convert output. A requested different processing rate is a separate arm
and invalidates rendition reuse and parity across rates.

**EffectCraft.** Desktop preview has a feeder targeting about 200 ms in 1,024-frame blocks
(`plugins-effectcraft/crates/ui-egui/src/audio.rs:195`, `:222`). The comp mixer at
`plugins-effectcraft/crates/render/src/audio.rs:50` sums comp audio, with per-pull layer history
and no DSP-latency contract at `:293`. The device timestamp estimate in
`plugins-effectcraft/apps/effectcraft/src/audio_out.rs:153` is hardware latency. Add a delay-aware plug-in
layer/comp plan, continuation and alignment across siblings/nests in the renderer. Bind the approved layer
effects at `plugins-effectcraft/crates/effects/src/audio_fx.rs:214` and the layer boundary at
`plugins-effectcraft/crates/render/src/audio.rs:386`. Share that plan and content clock with
`plugins-effectcraft/crates/export/src/encode.rs:336`. The preview feeder at
`plugins-effectcraft/crates/ui-egui/src/audio.rs:195` and its pull at `:84` need a tagged producer/consumer
handoff and an output cursor that advances through aligned substitute. Replace the allocating, potentially
blocking device path at `plugins-effectcraft/apps/effectcraft/src/audio_out.rs:133` for the qualified route.
Run the limiter fixture before offering any positive-latency wet placement.

**PhotoCraft.** The timeline shows an empty audio row
(`plugins-photocraft/crates/engine-core/src/cmd/timeline_cmds.rs:139`,
`plugins-photocraft/crates/ui-egui/src/panels/timeline_ui.rs:175`). No audio compensation, live route, or timed
caption/marker authoring offer in this chapter. The still text path can consume ordinary raster content. The
adapter advertises the missing audio capability before any guest runs.

**SoundCraft.** Native inserts already contribute reported delay and run in the callback mix, with a separate
offline engine (`plugins-soundcraft/crates/mix/src/strip.rs:432`, `plugins-soundcraft/crates/mix/src/lib.rs:519`,
`plugins-soundcraft/crates/mix/src/offline.rs:67`). A later adapter would need off-callback prepared mix work,
bounded feeding/retirement, latency-preserving bypass, stable insert/consumer identity and shared live/offline
event, reset and tail semantics. Native seams are `plugins-soundcraft/crates/playback/src/stream.rs:72`,
`plugins-soundcraft/crates/playback/src/callback.rs:330`, `plugins-soundcraft/crates/mix/src/lib.rs:346` and
`plugins-soundcraft/crates/engine/src/io.rs:440`. D36a-soundcraft.md §§4, 8 and A9-1-live-audio-kinds.md,
“Host and kit changes required”, give the portability evidence. This is no SoundCraft release offer.

## 5 · Sidechain and multiple buses

**First release: one main input bus, one main output bus, and no sidechain.** A bus can have multiple channels
in an admitted layout. Reject any required key input or extra bus at bind with “External key and multi-bus
routing unavailable”. This applies to graphs, live blocks and pre-rendered blocks. Never wire a silent key,
reinterpret the main bus as a key, or silently reduce a layout. Explicit offline jobs may read separately
authorized source selections and produce proposed records or stems if those bindings exist. This gives no
routed insert input. Built-in detector filtering and offline ducking are native paths
(`plugins-filmcraft/crates/audio-dsp/src/effects/essential.rs:30`,
`plugins-filmcraft/crates/audio-dsp/src/ducking.rs:1`).

Before a later offer, require explicit typed ports, content-aligned delay compensation, a cycle rule that
rejects feedback, and identical key dependency closure in mix and stems. A muted-by-solo key can remain
a bound dependency of an otherwise eligible stem without becoming audible. Missing authority always refuses.
Test a kick-keyed compressor with the kick excluded from the audible stem, then add a routing cycle.
D36a-soundcraft.md §6 F5 supplies the counterexample. A linked two-sided A/V transition is also deferred.

## 6 · Captions, markers, and timed records

Read named, immutable projections under a scoped grant. A cue owns a stable host ID, clock and half-open
span, text, optional speaker/language/style, and origin. A marker owns a host ID, owner and exact point or
span. Identity never comes from list position, time or text. Source beats, feature curves and transcripts
are versioned derived records and can be projected through the occurrence map. Authored cues use sequence
time and the editor's sync-lock rules. Derived cues follow the source occurrence through slip, ripple and
retime. When explicitly adopted they become editable authored cues with provenance. A changed source marks
them out of date and preserves user text. FC split retains the left ID and assigns a fresh right ID. Merge
retains the first cue's ID and retires the others. Neither implies an edit against a pre-split or pre-merge
cue is still valid (`plugins-filmcraft/crates/edit/src/captions.rs:57`, `:91`). Inline markup is outside
grapheme counts and remains typed structure or protected markup. Text changes cannot modify it by accident.

A change ticket captures document/sequence ID, base revision, stable target and expected cue/marker evidence,
review generation, principal (entry and digest on behalf of the user), authority, protection and allowed
operations. A job may compute privately against the snapshot. The host checks the whole typed diff, verifies
complete coverage of its explicit target, then rechecks ticket, grant and revision inside native apply.
First release conflicts on any revision change. Later remapping requires proof from host-owned anchors and
matching evidence for the whole target. Never infer that proof from a surviving ID. A successful adoption is
one atomic undo step. Undo affects only that adoption. Cancellation, revoke, conflict or a failed validation
leaves no project, history or dirty-state change. See D36b-wordcraft.md §§3, 9 and D13b-runtime-permissions.md §4.3.

**Translation during a split.** Capture cue A and all the requested target IDs. While translation runs, the
user splits A. A completion against the old revision shows “Captions changed while translating. No captions
applied”, with the conflicting old cue and its split when known. Keep the current track intact. A stale
preview, if offered, is read-only and labeled with its base. If a job returns only 12 of 15 requested cues
without an edit conflict, show “12 of 15 ready · incomplete” and list three gaps in the job report. It stages
no document mutation and counts as no complete output. The user may explicitly pick a smaller scope and start
a fresh ticket on the current document. A publish or export expecting the whole set cannot treat a prefix as
complete. Insertions, marker writes and adoption of generated features use the same change path.

**Native seams.** FC has exact native cue ticks, caption tracks and sync lock
(`plugins-filmcraft/crates/project/src/caption.rs:122`, `:155`, `:169`). Build the projection and atomic
apply from existing caption edits and marker commands (`plugins-filmcraft/crates/edit/src/captions.rs:38`,
`plugins-filmcraft/crates/engine/src/sequence_tools.rs:1139`). Add the admit/commit hook at
`plugins-filmcraft/crates/engine/src/lib.rs:1098`. EC comp/layer markers can bind through
`plugins-effectcraft/crates/engine/src/cmd/markers.rs:31` and the checked edit boundary at
`plugins-effectcraft/crates/engine/src/session/dispatch.rs:56`. EC caption tracks require a new native model
and stay unavailable. Caption styling is a picture evaluation over scoped cues once that binding qualifies.
FC native burn-in and SRT/VTT sidecars are separate routes
(`plugins-filmcraft/crates/export/src/pipeline.rs:227`, `plugins-filmcraft/crates/export/src/format.rs:376`).
A timed writer must disclose quantization, markup and channel/service loss before adoption or delivery.
No embedded 608/708 or exact broadcast round trip is credited.

## 7 · Reading sound at picture time

A picture effect names an allowed sound tap and a bounded window or feature profile. A source tap is pre-mix
and describes source samples or features. A rendered clip/layer tap follows that occurrence's audio processing.
A named track or mix tap includes its admitted upstream effects, gains and routing. First qualify the source
profile, then each rendered tap separately. An effect asking for the mix is refused until that tap qualifies.
A source feature record cannot stand in for mix ducking or limiter response.

The picture request carries its exact presentation coordinate. Resolve the revisioned D13a edge chain for the
chosen occurrence, once per edge and with the correct side at turns, holds and reversals. Sample spans use
exact rational clock origins and `[ceil((a-o)r), ceil((b-o)r))` at rate r, before any declared native lookup.
For a 50% forward varispeed clip with zero origins, picture time 1 s maps to source 1/2 s, sample 24,000
at 48 kHz. A one-frame support window that crosses a retime boundary uses the support of each piece.
A pitch-kept rendered tap instead reads output at picture time from its named time-stretch renderer, with its
actual analysis support and identity. A source feature at 1/2 s cannot claim the pitch-kept output. Reject
unqualified holds, reverse, pitch and handle rules for the requested tap.

Live uses ready qualified windows keyed by the same tap, clock and input revisions, including any admitted
future support, and a timestamped pending/unavailable outcome for absent or substituted data. No callback asks
a guest for data. Offline can wait within its limits for the same demand or fail delivery. Do not read a
device buffer, subtract DSP latency from picture time, or use an obsolete preview as fresh evidence. The tap
delivers compensated content time. Reject a dependency cycle between the visual and sound producers.

EC's native spectrum asks for a window at comp time
(`plugins-effectcraft/crates/effects/src/generate3/audio.rs:50`), and the host maps the start once and reads
raw footage (`plugins-effectcraft/crates/render/src/fx_host.rs:100`). Replace that shortcut for the new typed
profile with exact, piecewise projected reads. Keep native uncoupled audio unchanged. D13a-temporal-r2.md,
“Beyond pictures”, records EC's 0.48 s doubled-remap example: native audio sample 23,040 versus coupled
46,080 at 48 kHz. Refuse coupled sound for that route pending the owner's choice. FC needs an explicit tap at
`plugins-filmcraft/crates/render/src/audio.rs:213` or
`plugins-filmcraft/crates/render/src/mixer.rs:915`, including pitch policy at
`plugins-filmcraft/crates/render/src/stretch.rs:119`. A pre-mix feature job can unblock some picture previews
before the rendered taps qualify. D24 owns the audio map, support and rounding proof.

## 8 · Arithmetic and qualification

Planning inputs, all assumptions: serial stereo block functions, 50 μs fixed per plug-in call including
crossing, copies and checks, plus 0.10 μs per frame for DSP. Reserve half a block period for native work,
jitter and substitute. Assume one call per placement per block, no preparation and no extra cuts. These are
illustrative worker throughput ceilings, independent of the device period. Use period μs = 1,000,000 × frames/rate
and floor(0.5 × period / (50 + 0.10 × frames)). The cells give period in μs / simultaneous placements.

| Processing rate | 64 frames | 128 frames | 256 frames | 512 frames |
|---:|---:|---:|---:|---:|
| 48 kHz | 1,333.333 / 11 | 2,666.667 / 21 | 5,333.333 / 35 | 10,666.667 / 52 |
| 96 kHz | 666.667 / 5 | 1,333.333 / 10 | 2,666.667 / 17 | 5,333.333 / 26 |
| 384 kHz | 166.667 / 1 | 333.333 / 2 | 666.667 / 4 | 1,333.333 / 6 |
| 768 kHz | 83.333 / 0 | 166.667 / 1 | 333.333 / 2 | 666.667 / 3 |

768 kHz is a native mixer bound (`plugins-filmcraft/crates/render/src/audio.rs:394`), not a qualified offer.
Neither 384 nor 768 kHz needs an integer number of common ticks per sample. D13a-temporal-r2.md, “TimeMap amended”,
represents both as n/r. The old 2% per-placement rule at 384 kHz and 1,024 frames allows 53.333 μs. The r1
20–100 μs wake estimate spans that budget before DSP. It proves no universal fit or failure.

R31's seek example assumes 20 serial placements, 3 s history and a compute ratio of 2% per placement. Replay
cost = 20 × 3 s × 0.02 = 1.2 s. For FilmCraft's steady ring assume 9,600 frames target, 1,024 frame refills
and one 512-frame safety period at 48 kHz. Usable lead at the refill threshold is
(9,600 − 1,024 − 512)/48,000 = 168 ms. The example exceeds that lead on every wrap if replay starts at the cut.
EC r1's 10 s per-pull replay example is (480,000 + 1,024)/1,024 = 469.75 block-equivalents. None is measured.

**I-1 gate.** Audio adapter and runtime owners must measure the actual signed sandboxed runner and full
producer/resampler/device hand-off on each offered editor/platform/rate/layout/block envelope. Test realistic
loaded timelines plus worst admitted aggregate cost, clip and bus DSP, high-rate cases, shortest legal loops,
seek/re-arm, competing editor work, and deliberate late, trapped and revoked blocks. Publish observed device
period, p50/p95/p99 and worst block service and wake times, lead minimum, startup/recovery, xruns, substitute
spans, callback elapsed time and resource high-water marks including retirement. Pass only if qualified steady
runs and legal wraps show zero gaps/xruns at the declared load, measured minimum usable lead leaves at least
one measured device period after worst observed scheduled service, and bounded reset/re-arm meets its declared
window. Forced overload must submit a timely marked substitute, reject late output/state, and recover or fail
within the announced window. Verify callback constraints and parity fixtures in addition to measuring. Treat
figures as qualification of that envelope. Live guest counts currently qualified: zero.

## 9 · Disposition

“Accepted” adopts the review conclusion as a design decision. Fixture status remains unrun. R31 references
its D32 findings and recommendations. A9-1 references the named sections in A9-1-live-audio-kinds.md.

| Source and issue | Disposition | Resolution or deciding test |
|---|---|---|
| R31 C1 · EC look-ahead/picture drift | Accepted | Add EC compensation before enabling positive latency. F1. |
| R31 C2 · seek/loop history, 3 s cap and long tail | Accepted | Declare replay and tail separately, bound prep and define exact wraps. F2–F3. |
| R31 C3 · rate re-arm, cache rate and high-rate timing | Accepted with change | Host re-arms by geometry. Same canonical rate for parity. Runner failure at every high-rate geometry is unproven. F4, I-1. |
| R31 C4 · sidechain omitted | Accepted | Explicit first-release refusal and key/stem deciding test in §5. F9. |
| R31 C5 · caption split, undo and markup | Accepted | Base revision, all-or-nothing adoption, protection and markup handling. F7. |
| R31 C6 · retimed audio-to-picture, missing mix | Accepted with change | Named source versus rendered taps, exact map and separate pitch policy. D24 and F8. |
| R31 §6.2 §0 · author tiers | Accepted | Three shapes, scheduling by host. |
| R31 §6.2 §1 · native inventory and moved references | Accepted with change | Cite the function body or actual binding at the pinned source. |
| R31 §6.2 §§2.1–2.2 · arithmetic | Accepted | Correct EC factor and include 384/768 kHz. |
| R31 §6.2 §2.3 · block the live stateful offer | Open | Audio adapter/runtime owners, pass I-1 and F1–F6. |
| R31 §6.2 §2.4 · deterministic selection and release order | Accepted | Declared geometry and bounds plus qualified host envelopes. Rendered blocks first. |
| R31 §6.2 §3 · offline scope and fractional mic alignment | Accepted | Offline jobs remain. Sub-sample alignment is deferred. |
| R31 §6.2 §4 · timed text contract | Accepted | Whole ticket, stable IDs and structured markup. |
| R31 §6.2 §5 · linked A/V transition | Accepted | Deferred, no release credit. |
| R31 §6.2 §6 · native seams and key port | Accepted | EC compensation and explicit refusal in §§4–5. |
| R31 §6.2 §7 · case walks | Accepted with change | Keep first blockers by route in §11. Verify case IDs against cases.tsv. |
| R31 §6.2 §8 · fixtures, replay source, long tail and wrap | Accepted | F2, F3 and F6 exercise the history/tail distinction and repeated cuts. |
| R31 §6.2 §9 · D24 and register | Accepted | Register timing/re-arm and sidechain separately. |
| R31 §4 · stream class missing from D04 | Accepted | Prepared Evaluation is a first-class schedule with a lease and settled units. |
| R31 §4 · callback period vs runtime stop | Accepted | Gate publication at the deadline even when the runner needs longer to stop. |
| R31 §4 · census and substitute | Accepted | Name every offered consumer and mark aligned fallback by span. |
| R31 §4 · block-cut invariance | Accepted | Require canonical cuts and compare independent renders. F5. |
| R31 §4 · content-time controls | Accepted | Bind event times to aligned content. F1 and F5. |
| R31 §4 · insert identity independent of slot | Accepted | Stable placement occurrence and consumer ownership. |
| R31 §4 · time grid for all rates | Accepted | Rational sample coordinates, no compulsory common tick. |
| R31 §4 · DSP under undo | Accepted | Undo changes authored values and invalidates lineage. |
| R31 §4 · reset at loop wrap | Accepted | Exact wrap boundary and prepared reset round. F3. |
| R31 §4 · callback isolation leaves SC unqualified | Accepted | SC needs a new native feed seam before any offer. |
| R31 §4 · change ticket and diff check | Accepted | Compare revision and typed effects within one atomic commit. F7. |
| R31 §4 · change principal | Accepted | Record entry and digest on behalf of the user. |
| R31 §4 · host anchor ownership | Accepted | Cue and marker identity is allocated by the host. |
| R31 §4 · job undo amid user edits | Accepted | One native undo step on success, no checkpoint on conflict. |
| R31 §4 · automation replay and consent | Accepted | Current authority applies to recalled jobs and rendition reuse. |
| R31 §4 · hand-edited derived cues | Accepted | Adoption decouples the authored cue and preserves its provenance. |
| R31 §5 · let gain start as block code with recognition | Rejected | A one-node typed expression binds gain directly. Arbitrary Wasm lowering would need equivalence proof. |
| A9-1 verdict · two request kinds | Accepted | Prepared Evaluation arms once and settles each block separately. Change stays atomic. |
| A9-1 “Arm” · canonical cuts, events, fixed geometry | Accepted | Same content/event stream and cut normalization in live and bounce. F4–F5. |
| A9-1 “Identity and ownership” · accepted prefix | Accepted | Generation and sequence fence the state and transitive ready suffix. F3. |
| A9-1 “Order” · no-wait atomic device claim and retirement | Accepted | Check at the final revocable hand-off, with charges through retirement. F3, F6. |
| A9-1 “Recover” · fallback then bounded reset/replay | Accepted | No promotion of late state. Failed recovery ends visibly. F2–F3. |
| A9-1 “Eight events” · steady playback and loop reset | Accepted | Accepted prefix only. Prepare a new round at the cut without crossing tails. F3. |
| A9-1 “Eight events” · seek and limiter delay | Accepted | Host resets from the admitted anchor and keeps wet, dry and picture aligned. F1–F2. |
| A9-1 “Eight events” · one or several misses | Accepted | Advance with aligned fallback and retire the chain once bounded recovery fails. F3, F6. |
| A9-1 “Eight events” · interior events | Accepted | Bind authored sample offsets and fence invalidated future events. F5. |
| A9-1 “Eight events” · independent latency-aligned parity | Accepted | Same canonical render, no certification of substituted spans. F1, F5–F6. |
| A9-1 “Host and kit changes required” · FC/SC native work | Accepted | Carry seams into FC's patch order. SC remains a portability requirement. |
| A9-1 “Current native paths” · EC short feed and reset | Accepted with change | Add EC clock advance/fallback and compensation on the prepared route. |
| A9-1 “Deadline arithmetic” · runner costs and capacity | Open | Runtime owner measures I-1 on offered geometry with induced misses. |

## 10 · Fixtures to run on real routes

| Fixture | Expected observation | Cheapest wrong implementation rejected |
|---|---|---|
| F1 · 240-frame limiter, parallel dry, picture cut, bypass | EC and FC impulse and automation land at the cut on wet and aligned dry. Check playback, WAV and movie. | Instant dry wire, latency tracked only in a device timestamp, or wet audio 5 ms late. |
| F2 · Seek with a 5 s echo/history, then partial scope | Full-history replay and cold reference agree where admitted. Disallowed history gives marked fallback or refusal. Check independent tail trim versus drain. | Clip replay to the native 3 s mixer cap or treat tail as latency. |
| F3 · Short loop 96/64 grid, wrap miss with queued suffix and revoke | Last call is 32 frames. No old tail at the head. Stale ready successors and racing revoked blocks lose at hand-off. Charges persist until retire. | Key by time alone, accept ready blocks by arrival, or release storage when cancel is sent. |
| F4 · 48→96 kHz re-arm with old reply in flight and 44.1 kHz export | No old-rate wet after cutover. Reprepare, reconstruct and compensate at the new rate. Convert only after canonical PCM for that export. | Reuse old delay line or rendition by placement ID, or change wet schedule with device rate. |
| F5 · Interior control event and timely bounce | Compare aligned PCM over different legal outer cuts and a finite loop traversal. Event hits its exact sample. Undo invalidates old automation state. | Sample controls at callback start or share live memory with bounce. |
| F6 · Loaded signed runner, sustained miss and recovery | I-1 envelope holds when admitted. Injected miss submits aligned substitute on time, counts the span and ends recovery by its bound. Wet-required bounce fails on fault. | Blocking receive, callback locks, unlimited retries or certifying dry fallback as wet. |
| F7 · Split a cue during translation and return a missing cue on a fresh run | First run conflicts with zero edits. Second shows explicit missing coverage. Fresh complete adoption is one undo; markup and user split survive. | Apply to surviving left ID or commit a successful prefix. |
| F8 · Half-speed tap, cut and pitch policy | At 1 s source maps to 24,000 at 48 kHz, rendered mix reflects ducking, and unavailable pitch/EC coupling is explicit. Live/offline match when eligible. | Use wall time or raw source as the mix, apply retime twice, or cross an unproved boundary. |
| F9 · Required external key and extra bus | Current bind refuses each with reason, including pre-render. Later key test preserves inaudible kick dependency in stems and rejects cycles. | Wire silence as the key, collapse buses silently, or derive the key from the soloed output mix. |

## 11 · Chapter and release impact

- **D04 revision 3 §1.** Adopt D39-astra-r3-position.md, “Audio blocks, prepared evaluation”. Specify
  final-hand-off ordering, dependency-fenced state, settlement and a distinct Change ticket. Preserve
  R36-probes-vs-foundation.md §3's schedule/result/profile distinction. Record the outcome per consumer.
- **D07 §§6, 9.** Use native FC latency alignment through clips, sends and buses. Replace the device-period/20 ms
  stop rule as a hand-off guarantee with a separate bounded runner stop and no-wait device deadline. Put tagged
  demand, lock-free hand-off, rate priming and canonical-rate export in P6. Add caption/marker apply to the
  guarded edit path. Exercise Program, scrub refusal, WAV/movie, and stale/revoke cases.
- **D06 §§2, 5, 8.** Add the audio consumer census and latency-aware plan shared by feeder and writer before
  delayed wet playback. Route device misses through the marked state reducer, bind typed source taps where
  D13a permits them, and add ticketed marker edits at the checked boundary. Keep durable cutover gated.
- **Release plan.** Foundation first: prepared Evaluation contract, guarded change, scoped timed data and
  saved placement/sink proof. Then qualify host graphs, offline block rendering and approved jobs in EC/FC
  where each adapter has the needed routes. Retain the bind refusal for key/multi-bus and unqualified monitors,
  render taps or editors. Advance the live stateful offer only after I-1 and F1–F6 pass. Register L-012 for that
  gate, plus separate rows for seek/wrap/re-arm, tails, EC delay, key/multi-bus and missing timed writer support.

**Case boundaries.** Case IDs below checked as set members of committed cases.tsv. PR080 can use host EQ/dynamics
plus analysis after the graph route qualifies. PR078–PR079 and PR076–PR077 need qualified offline model or DSP
jobs and, where they yield media, generated-media custody. PR011 needs an editable marker change and an
approved beat record. PR016–PR017 need admitted edit operations beyond the caption projection. PR018 can use
offline sample alignment; fractional multitrack alignment waits. AE074 and PR025 need cue import/representation;
PR019, PR024 and PR103 need a qualified picture cue binding. AE017 needs a valid audio tap and its separate
picture/camera binding. Time-frequency selection, per-band repair proof, full-output loudness and readback
of encoded audio each need dedicated sink evidence. No native implementation or paper walk earns plug-in
capability credit.
