# R24 · Independent check of the time map

> **Integrator note (Fable, 15 December 2026).** Task R24 (Sol 6.2 High, Archbox), written 07:37 UTC. Independent
> check of [D24](D24-time-map.md): three citation corrections, every fixture number recomputed and confirmed, but
> `TimeMap` is not closed under composition and one ramp handle has two plausible values. Verdict: revise §0 to 2 and
> §5 to 8, block §3 and 4, accept §9. Checked on receipt: no private paths, line lengths, links. Goes to D13a revision
> 2, running. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task R24 · independent review; source reading and arithmetic only.
Pins: FilmCraft `9a5b06ca4b9f`, EffectCraft `212e73e0a0af`, PhotoCraft `f488dbacd4bb`.
Draft SHA-256 `5852c62113c6906c8ad4e47bd1243125ae1c6710e2126dd7db84d512108645af`.
All supplied pins and the checksum prefix matched. Design chapters were read at `edb3285`.
Numbers in calculations are arithmetic unless marked estimate. Dates, citations, pins, and labels identify evidence.

## Section verdicts

| D24 section | Verdict | Required change or deciding check |
|---|---|---|
| §0 Decision | Revise | Specify a typed map chain and picture and sound profiles. Keep both limits open. |
| §1 Inventory | Revise | Apply the source corrections below and state the fixture preconditions in W2, W4 and W7. |
| §2 TimeMap | Revise | Define sided boundaries, composition, preimages, explicit extensions and sampling identity. |
| §3 Native change | Blocked | Activate F-A once, autosave it through each carrier and open with both reader versions. |
| §4 Transition | Blocked | Reopen one linked cut with a missing audio tail and verify both sides and refusal. |
| §5 Records and trim | Revise | Compute D22 stamps over actual support and dependencies. Make validity conditional. |
| §6 Fixtures | Revise | Disambiguate A/C/E/F and add the fractional nested-retime fixture below. |
| §7 Refusals | Revise | Qualify inverse and prefix refusals. Define held sound and unsupported extension explicitly. |
| §8 Objections | Revise | Record the individual rulings below and update D13a's conflicting fixture. |
| §9 Investigations | Accept | Use the reader table for edge behavior. Keep the other investigation gates. |

The section verdicts concern the draft. L-008 still needs native integral parity and L-009 needs linked endpoint,
handle and publication evidence. See plugins-home/docs/system/plan/design/LIMITS.md:38 and :39.

## Inventory and evidence

I read every table row at the app pins, exceeding the requested sample. I separately drew a random third of the
nonessential rows, rounding up. The PRNG seed was the supplied checksum prefix, interpreted as hexadecimal.
The drawn rows were E12, E17, F7, F9, F11, F17, F19, F22, F24 and F29. Definition and call-site citations generally
land on the named code. The following changes distinguish citation placement from claims the source does not support.

- **F21, E9, E13.** The function definitions are at plugins-filmcraft/crates/ui-egui/src/panels/timeline/clips.rs:245
  for `tile_frame`, plugins-effectcraft/crates/media/src/pool.rs:1351 for `locate`, and
  plugins-effectcraft/crates/render/src/fx_host.rs:100 for `audio`. The original lines document the snap,
  `frame_index` and the audio conversion, respectively.
- **F6.** The nominal floor is clamped between `min(source_in, ft)` and `ft`.
  See plugins-filmcraft/crates/render/src/lib.rs:731.
- **F13.** The end is floored separately and the one-sided multicam branch also ignores reverse.
  See plugins-filmcraft/crates/render/src/audio.rs:124–131 and :145–166.
- **F14/F15.** The cap is declared at plugins-filmcraft/crates/render/src/audio.rs:400, applied at :403–404,
  and used at :189 and :421–424.
- **F16/F18.** Both call `source_time_at`, distinct from F3 under an unfiltered hold.
  See plugins-filmcraft/crates/render/src/audio.rs:263 and plugins-filmcraft/crates/render/src/audio_fx.rs:369.
- **F26.** The ordinary path delegates at plugins-filmcraft/crates/codecs/src/mp4.rs:561. The demux reads
  a converted request, possibly with coarse snap and nearest-unit rounding.
  See plugins-filmcraft/crates/codecs/src/gop.rs:139–140.
- **E16.** This is a bounded scan for the first frame with source time plus tolerance at least the marker.
  See plugins-effectcraft/crates/engine/src/cmd/markers.rs:104–119.
- **FC speed precision.** Decimals live in parameter metadata. The base speed is serialized as binary64.
  See plugins-filmcraft/crates/project/src/effect.rs:298–314 and :413, and
  plugins-filmcraft/crates/project/src/track.rs:78.
- **FC tick source.** The cited line states the frequency. The re-export is plugins-filmcraft/crates/time/src/lib.rs:10.
- **Design baseline.** D24's header names a different design snapshot. Update its review baseline to `edb3285`.
  D13a calls its host map “D131” at plugins-home/docs/system/plan/design/D13a-temporal.md:117.

### Disagreement traces

The input vectors for W1–W9 below are arithmetic. These are source deductions under the listed preconditions.

- **W1.** An animated intrinsic excludes match-frame comparison, while the clip mapper ignores its keys.
  At record frame 30 with base speed 1 and source-in 0, native source is frame 30 versus the F-A integral 17.04.
  Plugins-filmcraft/crates/engine/src/sequence_tools.rs:534 and plugins-filmcraft/crates/project/src/track.rs:193–216.
  The GPU plan reads this at plugins-filmcraft/crates/render/src/plan.rs:533. Audio and tiles reach the same
  underlying mapper with downstream differences. Avoid saying that all callers agree on the decoded sample.
- **W2.** Specify a centered span containing record frame 50, an aligned forward A with source-in 0 and matching
  picture and sound extents of 48 frames. Picture asks MP4 for source frame 50 and repeats frame 47. Sound asks
  beyond A's final sample and gets silence. Picture bypasses clip-span membership for the transition endpoints.
  The check is specific to those media and excludes remixed audio. Plugins-filmcraft/crates/render/src/lib.rs:263–285,
  plugins-filmcraft/crates/codecs/src/mp4.rs:559–566 and :632–635, and
  plugins-filmcraft/crates/render/src/audio.rs:173–190. Reverse behavior is separately verified in F-F.
- **W3.** Inputs are VFR PTS ms `[0,30,75,100,155,205,255,315,355,425,475]`, nominal 25 fps, source-in 0,
  reverse 2×, duration 240 ms, record ms `[40,80,120,160,200]). Mirrored inputs are
  `[400,320,240,160,80]` ms minus one tick. Exact containing PTS are `[355,315,205,155,75]`;
  nominal floors are `[360,280,200,120,40]` and select `[355,255,155,100,30]` on the stipulated fine-timebase file.
  Media timecode formats F1 at a nominal rate. Say “decode versus formatting basis”, since timecode is not a PTS
  receipt. Plugins-filmcraft/crates/render/src/lib.rs:726–731 and plugins-filmcraft/crates/render/src/vfx.rs:180–185.
- **W4.** With source-in 0, 24 fps record, 50 fps media, 120% forward speed and Frame Sampling, record frame 2
  yields 100 ms. The tile snaps that to 2/24 s; indexed CFR selection yields media frames 5 and 4 respectively.
  State Frame Sampling, a zero-origin CFR source, and that a tile requests this offset.
  Plugins-filmcraft/crates/ui-egui/src/panels/timeline/clips.rs:245–253 and :298–300.
- **W5.** Inputs are 48 kHz, ordinary reverse varispeed at 1×, and source-out on sample N.
  The picture request floors into sample N−1. Audio starts its read at N−1−span and outputs index span−1,
  hence N−2, one sample or about 20.833 µs (arithmetic). Plugins-filmcraft/crates/project/src/track.rs:214 and
  plugins-filmcraft/crates/render/src/audio.rs:424 and :434–446.
- **W6.** Inputs are 25 fps, active layer start 0, stretch 200%, record frame 10, requested active-layer time
  0.16 s. Self maps to (2 × 0.16 = 0.32) s, frame 8. Peer maps to (0.40 + (0.16 − 0.20) = 0.36) s,
  frame 9. Use a frame-labelled, zero-origin peer to turn these comp instants into a picture oracle.
  Plugins-effectcraft/crates/project/src/layer.rs:715–725, plugins-effectcraft/crates/render/src/fx_host.rs:117
  and plugins-effectcraft/crates/effects/src/plugin.rs:674.
- **W7.** Inputs are layer start 0, 100% stretch, linear remap 0 s→0 s and 1 s→2 s, record 0.48 s,
  CFR footage at 25 fps and sound at 48 kHz. Picture maps to 0.96 s, frame 24; sound to 0.48 s, sample 23,040
  versus intended sample 46,080. Protected-region remap is a separate precomp case.
  Plugins-effectcraft/crates/render/src/eval.rs:144–157, plugins-effectcraft/crates/render/src/pipeline.rs:1199
  and plugins-effectcraft/crates/render/src/audio.rs:199 and :217–218.
- **W8.** Inputs are zero-origin 200% peer stretch, 1 s comp start of the read, 0.1 s read and no audio effects.
  Host tap traverses source [0.50,0.60) s; the mix's raw source trajectory traverses [0.50,0.55) s.
  Match that raw tap explicitly, or specify whether gain, mute and audio effects belong to the offered tap.
  Plugins-effectcraft/crates/render/src/fx_host.rs:100–109 and plugins-effectcraft/crates/render/src/audio.rs:199–218.
- **W9.** Inputs are 24 fps and 48 frames, plus an independent 25 fps layer imported into an existing 30 fps
  timeline. The GIF delay is 4 cs, total 1.92 s versus 2 s. Layer clock consumption is 30/25 = 1.2×.
  The layer uses frame index and holds its last available index. GIF import collapses delays to the mode.
  Plugins-photocraft/crates/doc/src/video.rs:32 and :63, and
  plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:49–58, :277–298, :504–529 and :709–736.

## Independent fixture arithmetic

I integrated each linear rate segment as a trapezoid over its covered subspan using exact fractions. I used
exact frame floors, PTS bisection and integer-tick bisection for the inverse. No native call was executed.

**F-A.** Inputs: source-in 0, keys `(0,1), (18,2/5), (48,1/4)`, record and source rates 24 and 24000/1001 fps,
48,000 Hz. For queries `[6,18,28,29,30,31,32,47,48]`, exact source positions in frames are
`[27/5,63/5,327/20,6679/400,426/25,6951/400,1771/100,8839/400,447/20]`.
Floors are `[5,12,16,16,17,17,17,22,22]`. At 30, 17.04 frames is 180,351,360,000 or 180,531,711,360 ticks.
Sample positions at record 30 and 48 are `[34080,44700]` or `[34114.08,44744.7]`, respectively.
At 30, local offsets −2 through +2 yield `[16,16,17,17,17]`; indexed ordinals yield `[15,16,17,18,19]`
if the admitted source contains that support. For inverse q = 17 frames, the first crossing is
(98−sqrt(4640) ≈ 29.8824545363), with tick brackets `[316275898812,316275898813]` and
`[316592174710,316592174711]`, respectively. Frame 30 is the first integer record frame showing picture 17.
Specify post-key extent and source extent. If the clip is [0,48), the value at 48 is a boundary limit,
and a forward read there needs an admitted handle or an extended occurrence.

**F-B.** FC inputs: 24 fps both clocks, source [100,120), reverse 2×, record [0,10).
Strict-before at `120−2u` yields `[119,117,115,113,111,109,107,105,103,101]`.
This validates the lookup arithmetic once the media-end issue below is resolved. EC inputs: linear keys
in seconds `(0,0),(1,1),(2,0)`, 25 fps both clocks, footage [0,50) frames. At `[24,25,26,27,49]`,
at-or-before gives `[24,25,24,23,1]`; q = 1/2 s has exact ideal preimages 1/2 and 3/2 s.
The join owns u = 25 once. This is an ideal piecewise inverse; a native tick-rounded graph may have plateaus.
The native marker code returns a threshold crossing using its frame scan, as above.

**F-C.** Inputs: 24 fps; unit speed, source-in 100, record [0,48), forward, split at 12 and hold at 112.
Hold tick is 1,185,408,000,000. At u = `[20,18,13,11]`, picture and moving-param pairs are
`[(112,120),(112,118),(112,113),(111,111)]` in frames. Hold Filters makes the right parameter 112.
At u = 20, five moving parameter frames are `[118,119,120,121,122]`; ordinal −2 gives 110 given admitted
source reach. The preimage of the precise held instant is [12,48), excluding the left piece's end.
Native Add Frame Hold really creates two clip IDs. A read from u = 13 to 11 crosses the right occurrence's
support and cannot silently bind the sibling. Declare a shared logical occurrence/explicit cross-cut read, or
expect `OutOfDomain` under `Refuse` and test arithmetic on a synthetic two-piece map separately.
See plugins-filmcraft/crates/engine/src/clip_ops/video_options.rs:103–110,
plugins-filmcraft/crates/edit/src/lib.rs:110–126 and plugins-home/docs/system/plan/design/D13a-temporal.md:165–169.

**F-D.** Inputs: nominal and record 25 fps, 1×, source-in 0, PTS ms `[0,40,80,120,200,240,280]`.
Record frames 0 through 6 show indices `[0,1,2,3,3,4,5]`. At 4, local offsets −2 through +2 give
`[2,3,3,4,5]`; ordinal offsets give `[1,2,3,4,5]`. An EC nominal quarter-frame probe from 160 ms
requests 170 ms, within picture 3. A native-time adaptation is not an ordinal index.

**F-E.** Inputs: outer 24 fps, child and media 25 fps, source-in 0 on both maps, both rates 1×, Frame Sampling
with blending off, record indices `[11,12,22,23,24]`, both domains admitting the stated reads.
Child positions are `[275/24,25/2,275/12,575/24,25]` frames. Floors are `[11,12,22,23,25]`, skipping 24.
At outer 24, local −2 gives child picture 22. Child-frame arithmetic and the bound leaf's ordinal −2 give 23.
Preserve-rate EC evaluates child time 12 at outer 12, otherwise 12.5. Specify an explicitly bound leaf for the
ordinal case and refuse an ordinal on an unbound composite. Use a decoded reader with a stated sampling rule.
See plugins-home/docs/system/plan/design/D07-filmcraft.md:239–249.

**F-F.** Inputs: 24 fps, 48 kHz; A record/media [0,48), B record [48,96), source-in 24, both 1×;
video [36,48), sound [36,60), samples 95,000 in A and 52,000 in B. At u = 42, picture progress 1/2
and picture positions 42 and 18; sound progress 1/4. At u = 54, A demands 6 frames or 12,000 samples past EOF;
B's source sample is 60,000. The full missing tail of A is [48,60), or 24,000 samples. The first excluded
sample is at u = 48 where the overrun distance is zero. State B's media support and A's independent audio EOF.
At u = 47.5 and 50, progress is 23/48 and 7/12. For (g=( (1-p)^3,1-(1-p)^3 )), reverse with swap
and (1-p) gives chronological (g'=(1-p^3,p^3)). A gets 15625/110592 ≈ 0.141285 and reversed
98425/110592 ≈ 0.889983; B gets 1603/1728 ≈ 0.927662 and reversed 343/1728 ≈ 0.198495.
Constant-power sentinels are approximately 0.729864 and 0.793353 either way (arithmetic).
These are endpoint positions and gains. Run the two impulses under a legal silence policy, and use a separate
Refuse arm that admits neither side. Specify RGBA labels, pattern and expected composite pixels on both
directions for the wipe arm. See plugins-filmcraft/crates/render/src/transitions.rs:55–62 and :109–114.

## Composition, inverse and rounding

- **Closure fails.** Arithmetic input on [0,2): two ramps with at = 0 and endpoint speeds 0 and 2 give
  (f(u)=u²/2) and (f(f(u))=u⁴/8). At u = 1 the composed result is 1/8 tick, outside the integer-tick
  output promised by `Native`. Even rates alone overflow the rational type. At u = 1, rates
  (1/4294967296) and (1/4294967297) multiply to (1/18446744078004518912), denominator above u64.
  A child join at time 1 under the quadratic falls at sqrt(2), which `Span: Q` cannot store.
- **Reverse composition can change endpoint ownership.** Arithmetic input: parent (v=2-u); child Holds 0 on
  [0,1) and 2 on [1,3). For u = 1 the child outputs 2, and just after u = 1 it outputs 0. No half-open
  flat split with ordinary right ownership expresses that jump. An occurrence chain can evaluate it directly.
- **Smallest practical ambiguity.** It takes one ramp and one handle read. Arithmetic input: on [0,2), anchor 0,
  velocities 1/2→3/2, `Continue`, media [0,8), query u = 3. Continuing the quadratic gives 15/4 ticks;
  continuing with the velocity at the edge gives 7/2 ticks. D24 bounds the ramp law to the piece and gives
  “continuation” no out-of-piece formula. Give every extension its own curve, reach and rounding profile.
- **First reversed sample.** With F-B's media exactly [100,120), q=120 at u=0 is outside ordinary membership;
  interpreting `Before` as a left limit admits picture 119. Likewise `Before` at media start has no legal
  predecessor. Bind a side to the coordinate and define sided membership before sampling. Preserve native
  prior-tick and decode transforms in the compatibility profile. `Held` also needs a picture path, and a
  `Handle` result needs its piece, lookup and stage. A single hull for `need` misstates gaps and extrema.
- **Inverse.** For a hold, return its exact owned interval; an all-zero ramp canonicalizes to a hold. A constant
  nonzero ramp canonicalizes to a rate. A zero derivative at an isolated point remains a single preimage.
  Arithmetic input: length 2, rates 1→−1, at 0. (q=x-x²/2) gives q=3/8 at x=1/2 and 3/2, and q=1/2 only at x=1.
  Split at extrema or enumerate both roots. Test each root against its actual piece and domain before giving
  a bracket. At a join enumerate only the owning side. Normalize ordered points and sided intervals and keep
  branch identity on irrational brackets, even if two roots occupy one tick cell. Return a typed unqualified
  inverse for Native until it has a qualified inversion profile. Native rounding may produce intervals.
- **Boundary projection.** Arithmetic input: a join at u=1/2 tick with Hold 0 to the left and Hold 2 to the right.
  Exact membership returns 2 at 1/2; rounding u to the nearest even tick first selects 0. Likewise, at an integral
  PTS, q=PTS+1/2 tick under strict-before includes that picture, and subtracting one tick excludes it.
  Retain exact coordinates and side until each declared projection. A legacy half-away example uses u=100 ticks
  and speed 1.005. Decimal product 201/2 rounds to 101, whereas the binary64 product 100.49999999999999 rounds
  to 100 (arithmetic). The candidate compatibility profile must retain the legacy operation order.
- **Required API.** Use a checked, typed chain retaining each occurrence, join and native projection. Pin speed
  origin, key clock, endpoints, reverse and hold precedence, split/trim anchor and admissible interpolation.
  Explicitly bound node count, work and rational intermediates. The arithmetic cap in §2.1 bounds one numerator
  term only; it does not cover denominators, anchor addition, inversion or composition. Preserve D13a's resolved
  picture identities and weights for frame blend, fields and shutter. Separate forward answers from inversion.

## Sound and native migration

**Sound.** Specify record and source sample clocks, origins, rates and channels; input sample phase; output sample
ownership; signed rate or deterministic per-sample (q[n]); resampler/filter bandwidth, taps, lookahead and edge
padding. Pin pitch semantics and stretcher revision, state/reset, latency, reverse and zero-rate handling, and
block/seek invariance. The derivative predicts local speed; it does not define the rendered sample. For output
grid (o+nT) and piece [a,b), use `first=ceil((a−o)/T)` and `past=ceil((b−o)/T)`. Arithmetic input
`o=0,T=1,[a,b)=[1/4,9/4)` gives sample indices 1 and 2. Distinguish tap support from the nominal interval.
A forward sample can be unique even when its inverse is `Many`; tie refusal to a requested inverse or unsupported
sound policy. For linked transitions, specify per-side rate, clock origin, progress at the sample, direction
ownership, endpoint binding, shortfall and dry/disabled state. Bind cut and side spans in one edit. Publish or refuse
qualified results together. Qualify chunked and shuffled render against a one-pass sample-labelled ramp and a
snapshot/restart of the linked transition. D07's native overlap order differs between picture and audio.
See plugins-home/docs/system/plan/design/D07-filmcraft.md:181–215 and :386.

**FC.** Facade-first is viable if the first change preserves binary64 math, legacy reverse selection, holds,
interpolation and edge semantics on native routes. Gate the new renderer when the activation is committed.
A field added to the old schema could be ignored by old serde readers, which would play dormant keys and could
discard the flag on resave. A real envelope bump protects flat opens: pinned schema is 22 by migration-table count
(arithmetic), and `TooNew` precedes typed deserialization. The folder manifest checks its layout and reconstructs the
same envelope. Ring autosaves and flat recovery use the current encoder. Folder checkpoint writes native items
and encoded metadata, rebuilds the envelope on load, and goes through the same decoder. The pointer version alone
does not grant compatibility. See plugins-filmcraft/crates/project/src/track.rs:63,
plugins-filmcraft/crates/format/src/lib.rs:103–120 and :679–684,
plugins-craft-libs/crates/fcproj-format/src/lib.rs:16–22 and :133–135 at `9ed0b22e4e41`,
plugins-filmcraft/crates/format/src/project_folder/mod.rs:122–124 and :162–165,
plugins-filmcraft/crates/engine/src/autosave.rs:762–770, :1253–1275 and :1338–1343, and
plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:134–141 and :212–241.

Use a schema floor for all editable carriers and recovery, with a default of dormant for old projects. Persist
activation, rate graph and its anchor on one linked occurrence, or update linked video/audio members atomically in
the same immutable revision. Persist the transition's two bindings and validate dangling links at open.
The pinned paths support this design. The proposed fields are absent. Smallest deciding check:
take one old project with dormant F-A keys and linked sound; open under the new build, activate once, then
reopen a normal flat save, ring autosave, folder save and folder recovery in both builds. New build recovers
the same map revision and sample answer, and old readers refuse untouched. Interrupt the first post-activation
checkpoint publication and confirm the previous or new complete revision. See
plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:102–107 and
plugins-filmcraft/crates/engine/src/commands.rs:6029–6049.

**EC.** Route active-layer offset conversions through a typed host operation backed by the active layer's
`comp_time(requested_lt)`, then evaluate the peer in comp time with an explicit stage. Distinct source,
masked and effected paths must survive both current and off-time reads. Do not apply the peer's stretch to
the request itself. Here are the production clock-mixing call sites found by tracing `layer_at` and
`layer_masks_at`, including their shared callers.

| Caller | Source |
|---|---|
| Plugin peer bridge | plugins-effectcraft/crates/effects/src/plugin.rs:674 |
| Paint clone peer, shifted or locked layer time | plugins-effectcraft/crates/effects/src/paint.rs:707 and :723–724 |
| Match Grain peer, all source modes | plugins-effectcraft/crates/effects/src/grain_shared.rs:197–206 |
| Timewarp matte and warp, CPU/GPU | plugins-effectcraft/crates/effects/src/time_fx.rs:746–754 and :862–863 |
| Time Difference peer offset, CPU | plugins-effectcraft/crates/effects/src/time_fx.rs:355–371 |
| Time Difference peer offset, GPU | plugins-effectcraft/crates/gpu/src/fx_time.rs:98 |
| Foam flow-map first frame | plugins-effectcraft/crates/effects/src/sim2/foam.rs:162–167 |
| Wave World ground-map first frame | plugins-effectcraft/crates/effects/src/sim2/surfaces.rs:345–350 |
| Particle Playground exploder first frame | plugins-effectcraft/crates/effects/src/sim3.rs:776–780 |

For the three “first frame” callers, choose active-layer zero versus peer first visible frame explicitly.
Time Difference uses that offset on the layer clock in its self branch; declare consistent units for both branches.
Particle Playground's separate layer-map offset path uses comp-time offsets or absolute comp targets and should
be qualified as comp-clock policy. Its read is at plugins-effectcraft/crates/effects/src/sim3.rs:880–896 and :940.
The audio-window caller also explicitly asks for comp time.
See plugins-effectcraft/crates/effects/src/generate3/audio.rs:51–57.
Helper forwarding at plugins-effectcraft/crates/helper-host/src/client.rs:582 uses the same bridge. W6 and W8 can
be fixed while keeping the native remap sound contract. Test peer stages independently of time conversion.
plugins-effectcraft/crates/render/src/fx_host.rs:170–195 currently collapses source and masks for off-time peers.

## Objections and records

- **D24-O1 · Sustained in part.** D13a says “Resolve D131's host map and declared picture map once per local
  request” and requires explicit legal boundaries. Its result struct omits explicit mapping status and revision.
  Carry forward status and map identity. Return preimages on inverse requests.
  plugins-home/docs/system/plan/design/D13a-temporal.md:50, :75, :117 and :167.
- **D24-O2 · Sustained in part.** “FilmCraft” scopes the prior tick and the text says “Preserve that decode
  adaptation separately from the requested instant.” The fixture expects the ideal VFR vector against a path
  that nominal-snaps. Label it strict indexed, include the native vector and bind sided lookup per stage.
  plugins-home/docs/system/plan/design/D13a-temporal.md:123–127 and :214–218.
- **D24-O3 · Sustained.** D13a's `Sample` and `Need` encode picture bases, planes and a port. Its `Support` and
  `ResolvedInput` lack sound support and grouped admission. Add typed sound needs and a grouped result.
  plugins-home/docs/system/plan/design/D13a-temporal.md:16–39 and :66–84.
- **D24-O4 · Sustained.** D04 allows “pixels or samples” but calls a consumer “any code path that shows,
  samples or writes a picture.” Its table omits sound hand-offs. Extend D13a and D04 tickets and dispositions
  to mix, scrub, waveform and exporters. Trace the actual hand-offs.
  plugins-home/docs/system/plan/design/D04-contract.md:13, :58–65 and :69–101.

D13a's source-stage initial restriction applies even at a unique inverse (:113–115). Adjust refusal 5 accordingly.
Refusal 14 must distinguish rational roots from an unrepresentable exact request. Refusal 7 needs a declared sound
policy for holds and directional turns and should not reject inversion multiplicity during forward playback.
Add named refusals for unqualified nested projection, inverse or coalescing budgets, and undefined continuation.

D22 clocks are Source, Placement or Still. Set the producer's dependency contract first. For a pointwise
source-keyed analysis, a move or retime can reuse covered keys when rendition, input contributors and other
dependencies match. A causal or whole-span result can stale even when source extent stays equal. A reverse with
unchanged extent can reverse the order of every observed sample. Stamp the decoded identities in order, weights,
stage, exact keyed clock and dependency closure, including neighbour chunks, settings, upstream and producer.
Never infer same decode from equal content digest alone if interpretation, index or support changes. Apply
`KeepSuperset` only to its declared shrink case. Define the affine remap direction and give an explicit old→new key
example. Do not let unconditional “Valid” cells override these rules. See
plugins-home/docs/system/plan/design/D22-derived-data.md:192–206 and :242–261,
plugins-filmcraft/crates/render/src/vfx.rs:212–223 and
plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:205–228.

## Reader-by-edge result

“Before” means before presentation start and “after” means at or past the exclusive duration. These are
lookup outcomes for usable video. A failed decode is a distinct outcome. The FC render adapter can drop a failed
picture and substitutes transparency for a missing transition input. See plugins-filmcraft/crates/render/src/lib.rs:283
and :714–716. The EC pool converts failed or missing footage into no picture at
plugins-effectcraft/crates/media/src/pool.rs:989–1003. The EC pool transforms the input time before invoking
its decoder; the raw decoder rows below describe direct requests.

| Reader | Before | After |
|---|---|---|
| FC MP4/MOV | Clamp negative time to zero; first PTS if earlier than all. | Last presented held sample. |
| FC Matroska/WebM | Clamp to zero or first file sample. | Greatest PTS; VP8 may skip hidden pictures. |
| FC MPEG and MXF | First presentation index. | Last presentation index. |
| FC raw APV and Y4M | First index. | APV GOP tail fallback; Y4M last index. |
| FC AVI | Clamp to zero; absent slot can fall to decode-order tail. | Decode-order tail fallback. |
| FC animated GIF/WebP | First frame. | Last frame. |
| FC file sequence | Tries first then later candidates. | Tries last then earlier candidates; can fail. |
| FC still/DNG, offline, generator | Still, slate or generated output. | Same, with requested time for generators. |
| FC audio-only | Error. | Error. |
| FC nested clip | Empty where no child content covers. | Empty in a nest overhang. |
| EC pool movies, GIF/WebP | First interpreted index. | Last interpreted index of last loop. |
| EC pool image sequence | First index; bars for a leading hole. | Last loop index, with held-file lookup. |
| EC raw shared ISO BMFF, APV-in-MP4, Matroska | First indexed sample when no eligible PTS. | Greatest eligible PTS. |
| EC raw shared AVI, MXF, Y4M | Clamp to first index. | Clamp to last index. |
| EC raw shared MPEG | First timestamped unit if none eligible. | Greatest eligible PTS. |
| EC still or audio-only | Same still; audio-only fails. | Same still; audio-only fails. |
| EC precomp and comp proxy | No pixels at mapped child time below zero. | No pixels from child duration onward. |

FC citations by reader:

- MP4 plugins-filmcraft/crates/codecs/src/mp4.rs:559–566 and :591–592, ordinary lookup at
  plugins-craft-libs/crates/media/src/isobmff/demux.rs:272–281 at `9ed0b22e4e41`.
- Matroska plugins-filmcraft/crates/codecs/src/mkv.rs:782–796 and :824–830, presentation lookup at
  plugins-craft-libs/crates/media/src/matroska/track.rs:430–440 at `9ed0b22e4e41`.
- MPEG/MXF plugins-filmcraft/crates/codecs/src/mpeg.rs:823–834 and plugins-filmcraft/crates/codecs/src/mxf.rs:620–635.
- APV/Y4M/AVI plugins-filmcraft/crates/codecs/src/apv.rs:148–150, plugins-filmcraft/crates/codecs/src/y4m.rs:147–150,
  plugins-filmcraft/crates/codecs/src/avi.rs:495–512 and :536–544,
  and plugins-filmcraft/crates/codecs/src/gop.rs:970–973.
- Animated/sequence plugins-filmcraft/crates/media/src/animated.rs:281–282 and :363–368,
  plugins-filmcraft/crates/media/src/sequence.rs:242–255.
- Still/generator/offline plugins-filmcraft/crates/media/src/still.rs:314,
  plugins-filmcraft/crates/media/src/still/dng.rs:167, plugins-filmcraft/crates/media/src/generators.rs:154,
  plugins-filmcraft/crates/media/src/lib.rs:397. Audio-only examples at plugins-filmcraft/crates/media/src/wav.rs:87
  and plugins-filmcraft/crates/codecs/src/ogg.rs:213. Empty nest at plugins-filmcraft/crates/render/src/lib.rs:289
  and :780–794, and plugins-filmcraft/crates/project/src/lib.rs:352–357.

EC citations by reader:

- Pool plugins-effectcraft/crates/media/src/pool.rs:1337–1340, :1367–1394 and :1855–1876;
  plugins-effectcraft/crates/media/src/gif_anim.rs:144–146 and
  plugins-effectcraft/crates/project/src/sequence.rs:120–130.
  Animated output is subject to interpreted duration and the adapter's quarter-frame request. A clamp to the last
  interpreted index does not guarantee the last decoded VFR picture.
- Shared decoder plugins-effectcraft/crates/media/src/craft_source.rs:193–212, :293–339, :1921–1925 and :1961–1971.
  Indexed demux and Y4M at `33be35625e25`: plugins-craft-libs/crates/media/src/isobmff/demux.rs:229–238,
  plugins-craft-libs/crates/media/src/matroska/track.rs:355–365,
  plugins-craft-libs/crates/media-source/src/y4m.rs:140–143.
- EC fallbacks delegate at plugins-effectcraft/crates/media/src/stream.rs:49–56 to FC rev `e7345f6e04a9`.
  That pin has the corresponding upper/lower choices at plugins-filmcraft/crates/codecs/src/mp4.rs:489 and :508,
  plugins-filmcraft/crates/codecs/src/mkv.rs:597 and :639, plugins-filmcraft/crates/codecs/src/mpeg.rs:799,
  plugins-filmcraft/crates/codecs/src/mxf.rs:475, plugins-filmcraft/crates/codecs/src/y4m.rs:144,
  plugins-filmcraft/crates/codecs/src/apv.rs:163, plugins-filmcraft/crates/codecs/src/avi.rs:499 and :529,
  and plugins-filmcraft/crates/codecs/src/gop.rs:871.
- EC still/audio/precomp plugins-effectcraft/crates/media/src/pool.rs:1383 and :1453–1455,
  plugins-effectcraft/crates/media/src/craft_source.rs:2208–2209,
  plugins-effectcraft/crates/render/src/pipeline.rs:1008–1016
  and :1046–1052, and plugins-effectcraft/crates/project/src/comp.rs:214–215.

## Seventh fixture and freeze conditions

A cheap faulty implementation resolves only one nontrivial retime along a nested path. It can implement each leaf
fixture perfectly and descend through the ordinary rate/clock conversion in F-E. F-E has no retime below a
retimed ancestor. Add **F-G**, with the following exact arithmetic inputs on distinct clocks:

- Parent clip (v=4-u), reversed, u in [0,4), v admitted by the child on [0,5).
- Precomp stretch 200% and start 0 gives (w=v/2), with Preserve Rate disabled and w admitted on [0,3).
- Inner remap (q=w+w²) on [0,3) changes speed linearly from 1 to 7. Leaf PTS are [0,2,11/4,3] ticks.
  The leaf uses Frame Sampling and has media [0,8).
- At u=3/2, require v=5/2, w=5/4, q=45/16 ticks and picture PTS 11/4. Skipping child maps gives q=5/2
  and PTS 2. Skipping the remap gives q=5/4 and PTS 0. At u=2, q=2 and picture PTS=2.
  Run both reads in each order. For EC's native
  integer-tick graph, declare its rounding explicitly or scale fixture times so that these stages are exact ticks.

Before freeze, require three changes:

- Specify the typed map chain, exact sided membership, named extension curves, stage-aware picture support and
  normalized preimages. Add the boundary and nested-retime fixtures.
- Specify sampled audio and linked admission with per-side clocks, owned samples, DSP state and explicit handle
  policy. Add labelled A/V checks at the first and last sample of a ramp piece and at an asymmetric linked cut.
- Qualify FC's compatibility and recovery carriers with a real schema floor, migrate EC's mixed-clock callers
  and peer stages, and put the affected picture and sound routes under the D04 hand-off census.
