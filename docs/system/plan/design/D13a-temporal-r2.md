# D13a · Reading other times (revision 2)

> **Integrator note (Fable, 15 December 2026).** Task D13a-r2 (Astra 6.3 Medium, Mac), returned 07:54 UTC. Revision 2
> of [D13a](D13a-temporal.md): three read bases, a `TimeMap` on exact rational clocks, a decoder-confirmed identity
> receipt. Astra reverses the five-base vote in [D25](D25-cross-contract-decisions.md). Revision 1 stays in place so
> that review citations keep resolving. The independent recheck [R13d](R13d-temporal-r2-review.md) matched all 55
> numbers and says revise before the shared contract freezes. Checked on receipt: no private paths, line lengths,
> links. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task D13a-r2 · plugins-home ed2af48 · plugins-effectcraft 212e73e0a0af ·
plugins-filmcraft 9a5b06ca4b9f · plugins-photocraft f488dbacd4bb.
Astra lead draft, revision 2, not reviewed; source reading and arithmetic only.

## What the author writes

All quantities throughout are arithmetic, including example inputs, proposed bounds and counts. Dates, pins,
citations, formats and case labels are identifiers. No timings or measured results. These are proposed sketches.
No editor earns plug-in support here. An ordinary still filter takes its input directly and learns zero time concepts.

~~~text
effect Denoise(input = upstream.repeat)
    return median_channels([input.local(k) for k in -2..=2])

effect Echo(input = upstream.transparent, decay = 0.5 in 0..1)
    return sum(decay^j * input.local(-j) for j in 0..=3)

effect Retime(clip = raw.bracket, target = source_time)
    a, b, w = clip.source_at(target)
    return lerp(a, b, w)
~~~

These presets bind the current occurrence, full matching grid, linear premultiplied pixels, strict indexed
presentation and window reach. Upstream stops just before this effect. Echo adds unclipped in float, first
coefficient always one. Denoise takes the middle value per channel. Target is an absolute keyed source coordinate,
defaulting to the mapped centre. Bracket gives earlier, later and later weight, or (a,a,0) on a hit.
No author scheduler, inverse, decoder ID or plan callback. Static expressions declare their reads.
For raw acquisition order by presentation use raw.source(k). For an exact distant plate use raw.anchor.source_at(t).
Those choices change pixels or authority and must stay visible.

**Counting rule.** Count selector names plus independently supplied policy fields on a read, excluding the
ordinary port, region, planes and algorithm. The r1 vocabulary costs 5+2=7, here 3+0=3. Each example uses
1 selector + stage + edge = 3 before, 1 selector + 1 preset = 2 now, counting the preset even though declared
once. A custom port still specifies cut, space, edge, reach and sampling. Removing two aliases saves no decode.
I reverse D25 V7. Local zero has the same upstream result as Current on the same profile. At 100 in F the same
binding needs both rejection and interpolation. Two fixed ports express that without a fourth selector.
B rules out implicit processed anchors. Q below closes the quota loophole. No case needs mutable port policy.

## One request

Follow plugins-home/docs/system/plan/design/D04-contract.md:25. Capture an immutable document revision, complete
instance path, stack stop, saved binding, grant generation, package pin, consumer generation and deadline.
Resolve each port against its versioned offer at Declare. Fix basis, clock, rendition, sampling profile, reach,
edge, stage, space, region and planes before lookup. Two names may refer to the same saved pick and consent.
Refuse a changed meaning on reopen. No widening after a miss. No network or unrelated source access.

* Local(k) advances k periods on the containing comp or sequence, preserving phase. At zero use exactly the
  ordinary input on that port, including native interpolation. Resolve the target's own clocks, expressions,
  masks, geometry, timecode and entire earlier stack. A strict indexed offer requires the ordinary path to
  use that profile too. A legacy adapted port identifies every snap. Never replace its centre silently.
* Source(k) selects the containing row of the mapped instant with the declared side, then adds k in increasing
  presentation order. Use the exact index before any nominal decode adaptation. Zero means one row.
* SourceAt(t) bypasses the occurrence map for the supplied source coordinate. Exact requires a unique start.
  Bracket requires the ordered pair and method in F. Neither uses implicit padding. Both source selectors
  require a bound raw leaf. Even a unique inverse grants no prefix. Refuse a graded source-order denoiser,
  a processed held anchor, unbound composite ordinals and inaccessible backdrop. Local can read a graded prefix.

A cut names an operation and a coordinate space. Source is managed raw before masks. Masked names a specific
mask pass. BeforePlacement stops before the identified node. PeerContent includes the peer's effects to its
declared output. Specify grid, transform, orientation and fit at the target. EC can promote shape processing.
FC effect masks mix with input and clip opacity precedes Motion. Refuse absent intermediates or undeclared fits.
See plugins-effectcraft/crates/render/src/pipeline.rs:1605 and plugins-filmcraft/crates/render/src/mask.rs:189.

Resolve an acyclic graph keyed by path, stop and exact sample. Expand prior effects recursively, including
their temporal reads. Authorize every dependency. Enforce 256 transitive needs and depth 8, including probes.
Reserve decoder, index, verification and probe costs before acquisition. Keep the original deadline when pending.
Only after verification may Admit seal actual inputs and total live and cumulative cost. Each probe follows the
same rules. Run borrows immutable views. Check coverage, finite values, layout and extent. Publish once to the
captured consumer after cancellation, pin, generation, snapshot, grant and dependency checks. A queued export
owns its snapshot. A stale live request cannot publish. Recheck on cache insert/hit, lend, submit and hand-off.

## TimeMap amended

Common contract for time-aware families only. Each adapter supplies a revisioned chain of typed edges with
input and output clock IDs, origins, units, occurrence, owned domain, piece, projection and extension policy.
Use exact sample index n at rate r, offset n/r seconds from origin, and checked reduced rational coordinates.
No compulsory tick conversion. For every accepted integer rate this represents each sample exactly, including
384000 and 768000 Hz where 705600000/r gives 1837.5 and 918.75. Native ticks remain on their own clocks.
The old display projection divides 254016000000 by 705600000 = 360. Nearest even maps 179,180,181 to 0,0,1.
A held key at 180 distinguishes the first pair. Reject lossy identity. See
plugins-effectcraft/crates/time/src/lib.rs:17,
plugins-filmcraft/crates/time/src/lib.rs:4 and plugins-craft-libs/crates/time/src/soundcraft/mod.rs:45 at abe14c96.

Apply the Local shift, then each host edge from container to child once, branching parameter clocks at their
own occurrences. A declared picture transform consumes its named input clock once at its declared cut and
passes its output to remaining edges. An absolute leaf request already supplies that output. Reject clock
mismatch, duplicate application or unspecified native rounding. Keep input, mapped and adapted coordinates.
Return chain revision, path, piece and lookup side per hop, moving/held status, parameter time, extension ID
if used and actual support or typed failure (domain, media side and distance, gap, denied, unsupported, budget).
A hold still needs sampling. Never replace a disjoint support set by its hull.

At x use a ≤ x < b. Before x uses a < x ≤ b, the left limit. A right limit uses a ≤ x < b.
Choose the owning piece before rounding. Transport limits through increasing edges unchanged and decreasing
edges reversed. A constant maps to its exact value. At a turn use the actual one-sided image. A point stays
a point until a declared lookup chooses a side. FC reverse's strict predecessor belongs at its picture lookup.
EC negative remap uses ordinary containment. Preserve native prior-tick math only on the compatibility path.
A handle requires a separately named curve, extent, side and rounding. No default continuation.

Keep the chain. Two ramps f(u)=u²/2 on [0,2) give f(f(1))=1/8 and the child join at 1 pulls back to √2.
Flattening to integer ticks or rational piece boundaries fails. Bound chain length, piece count, intermediate
bits, inversion subdivisions and result count in the admitted profile. Refuse absent bounds or overflow.
Rates 1/4294967296 and 1/4294967297 multiply to 1/18446744078004518912, beyond unsigned 64-bit denominator.
Legacy FC preserves binary64 evaluation order. 100 × 1.005 gives 100.49999999999999 rounding to 100,
while decimal 201/2 rounds half away to 101. Changing arithmetic in a facade changes saved projects.

Inverse is optional and host-side. Split at turns, solve on owned pieces, intersect each branch with actual
domains through the chain. Return sorted union of isolated points and sided intervals with branch provenance.
Merge duplicates and connected intervals only where membership allows. Keep distinct roots even in one tick
cell via disjoint isolating brackets and branch IDs. Return the empty set for no roots. Reject unsupported native
inversion, exhausted bounds or inexact answers to exact demands. Multiple roots never block forward playback.
Constant speed reduces to rate, zero to hold. On [0,2), x−x²/2=3/8 at 1/2 and 3/2 and reaches 1/2 only at 1.
Nearest root loses one and treating zero slope as hold invents an interval.

Boundary tests reject global flooring. Parent v=2−u feeds holds 0 on [0,1), 2 on [1,3). At u=1 get 2,
just after get 0. Moving the join to 1/2 on an identity parent gives 2 there, early nearest-even gives 0.
Before(PTS+1/2 tick) includes that start, subtracting a tick loses it. With speed 1/2→3/2 on [0,2),
q=x/2+x²/4 reaches 2. On an authorized extension to x=3 in media [0,8), tangent gives 2+3/2=7/2,
continued quadratic gives 15/4. Name which or refuse. An unqualified Continue can choose either.

## FilmCraft activation

Today only TrackItem.speed drives motion. Neither constant nor keyed intrinsic speed drives the map.
See plugins-filmcraft/crates/project/src/track.rs:193 and plugins-filmcraft/crates/project/src/effect.rs:409.
Before migration promise only explicitly qualified legacy constant motion, reverse and holds on proved routes.
Refuse requests depending on intrinsic speed or asking for active ramps. Preserve dormant data on old opens.
An EC position curve is a different input. Do not simulate a ramp inside a plug-in.

After explicit activation store record-relative keys, exact nonnegative magnitudes, linear or constant segments,
source anchor, original duration D, orientation and revision. Integrate from original zero by trapezoids.
Forward = in+S(u), reverse = in+S(D)−S(u) with Before lookup. Hold overrides picture, and parameter only
with Hold Filters. Preserve original coordinates and integral on trim/split, move the origin with the occurrence.
No extrapolation. Require a new schema floor across flat, folder, autosave and checkpoint recovery. Old readers
must reject before editing. Update linked members atomically. Activate only after source out, trim, handles,
tiles, nesting, scrubbing, CPU/GPU, sound and writers agree through reopen, undo and recovery.

## Worked cases and six decisions

The pinned r1 groups fixtures under three editors at plugins-home/docs/system/plan/design/D13a-temporal.md:210.
The fourteen lettered cases are in R13a. This matrix covers both, with the extra r1 probes below.
Yes means expressible on paper. Gap means the old wording permits a wrong answer. No means designed refusal.
Times below are ms unless labelled. Frame labels identify distinct pixels, zero-based, Frame Sampling unless stated.

| Case | Five in r1 | Three with fixed ports | Cheapest error caught |
|---|---|---|---|
| A reverse and prior echo | Yes, profile gap | Yes | Substitute snapped current |
| B held grade | Yes, no processed anchor | Same | Freeze both clocks |
| C stretched phase | Yes | Yes | Shift layer time |
| D keyed speed | No pending native | Same, future integral | Multiply by final speed |
| E different-rate child | Policy gap | Yes, no composite ordinal | Always floor child |
| F long frame | Yes, gap ambiguity | Yes, refuse holes | Return containing only |
| G endpoints | Precedence gap | Yes, no anchor padding | Clamp all |
| H cut | Scope gap | Yes only on named handle | Sample next clip |
| I peer | Space gap | Yes on qualified cuts | Alias stages |
| J feedback | No | No | Substitute upstream |
| K leading taps | Repeat gap | Yes | Renormalize |
| L clockless still | No in PC | No | Invent clock |
| M proxy | Yes | Yes | Reuse original index |
| N cadence | Unit gap | Qualified only | Duplicate first field |
| r1 EC two instances | Yes | Yes | Key by child alone |
| r1 FC hold at 205 | Yes | Yes | Reuse centre gain |
| r1 PC paint | No temporal | No temporal | Cache by shape |

**A.** FC, 25 fps, occurrence [0,240), source-in 0, reverse 2×, nominal 25 fps, media [0,480),
starts [0,30,75,100,155,205,255,315,355,425,475]. At 120, k=−2…2 gives [40,80,120,160,200].
480−2t gives Before [400,320,240,160,80]. Strict indexed Local yields [355,315,205,155,75].
Source around ordinal 5 gives rows 3…7 = [100,155,205,255,315]. Reversing k fails.
Legacy FC subtracts one native tick then floors to multiples of 40 giving [360,280,200,120,40].
Fine unsnapped MP4 lookup gives [355,255,155,100,30]. EC with the prior-tick inputs and quarter-frame
probe adds 10 to those floors giving [370,290,210,130,50] → [355,255,205,100,30].
An earlier max(current,previous) on the strict path starts with Before 480 → 475, so prefix =
[475,355,315,205,155]. Give its first sample legal support. Skipping temporal nodes fails.
Run shuffled, warm and export with the same declared profile. Also at 60, native equal blend of 40 and 80
gives 60 for Current and Local(0), while Source(0) gives 40. A raw-zero shortcut fails.

**F-B.** FC 24 fps, [0,10), source [100,120), Before(120−2u) → [119,117,115,113,111,109,107,105,103,101].
Reversing the forward list starts at 118. Before 100 is outside. EC 25 fps, positions in seconds through
(0,0),(1,1),(2,0), linear, media [0,50) frames. At [24,25,26,27,49] get [24,25,24,23,1] from
u then 50−u. Global Before gives 24 at the turn. Source 0.5 s has roots 0.5 and 1.5 s.

**B and F-C.** Freeze 80. Local(+1) at 80 reaches 120 at 25 fps. Gain 1/4→3/4 gives 20 held or
60 moving. Source(+1) and exact 120 give 120. In A hold 205, key gains 1…5 at the five moving parameter
coordinates in read order, 3 at held 205. Expect 205×[1,2,3,4,5] or five 615s. No unique processed inverse.
At 24 fps, unit forward, in 100, hold from 12 to exclusive 48. 112×254016000000/24=1185408000000 ticks.
Synthetic continuous occurrence at [20,18,13,11] gives (picture,parameter) pairs
[(112,120),(112,118),(112,113),(111,111)]. Hold Filters fixes right parameters at 112.
At 20 gains follow 118…122. Granted Source(−2) gives 110. Preimage of 112 is [12,48).
Actual split 13−2=11 refuses on the right port, even with identical source IDs.
See plugins-filmcraft/crates/engine/src/clip_ops/video_options.rs:103.

**C.** At 25 fps, 50% stretch, (100+40)/0.5=280 → frame 7, versus 200+40=240 → 6.
At 37.5%, (45+40)×8/3=226⅔ → 200 versus 120+40=160. Losing phase gives 80×8/3=213⅓,
also picture 200, so assert coordinates. Direct parameter tick 3 hits a Hold key. Truncating through comp
gives floor(3×3/8)=1 then floor(8/3)=2. At 200%, comp frame 10 = 400 → layer 200. A layer look-back
to 160 maps to comp 320 = frame 8 (Local −2). Adding −40 to 400 yields 360 = frame 9 (Local −1).
Test both targets on self and peer. See plugins-effectcraft/crates/render/src/fx_host.rs:147.

**D.** From 60 at 25 fps Local(+1) gives 100. Speed 1→3 over 400 integrates to t+t²/400.
At 100 get 125 → 120 on 50 fps footage. Instant speed × elapsed gives 150 → 140, dormant base 1 gives 100.
At 140 expect 189. Linear position keys (100,125),(400,800) give 125+40×675/300=215.

**F-A.** Equal record and source rates 24 or 24000/1001 fps, source [0,60), in 0, record [0,48).
Linear speeds (0,1),(18,2/5),(48,1/4) give S=u−u²/60 through 18, then 12.6+0.4v−v²/400, v=u−18.
At [6,18,28,29,30,31,32,47,48] get [5.4,12.6,16.35,16.6975,17.04,17.3775,17.71,22.0975,22.35].
48 is a limit only. Local around 30 gives [16,16,17,17,17], Source gives [15,16,17,18,19].
Linear positions give 6×12.6/18=4.2 and 12.6+12×9.75/30=16.5. Instant speed gives 30×0.34=10.2.
S=17 crosses at 98−√4640 ≈29.882455, first integer 30. Multiply by native ticks per frame and floor
for lower brackets 316275898812 and 316592174710, upper each +1. At 30 the exact ticks are
17.04×254016000000/rate = 180351360000 and 180531711360. At 48000 Hz multiply [17.04,22.35] by
2000 or 2002 → [34080,44700] or [34114.08,44744.7]. Nominal 24 passes pictures and fails sound phase.

**E · Nested clock rule.** Evaluate exact child time unless the named child edge explicitly floors to
preserved rate. At 30 fps parent frame 6, Local(−1), half speed gives 5/60 s = 83⅓ or 25/12 child
frames at 25 fps. Preserved gives 80. A switch at 82 separates them. EC at 25→25, stretch 200%,
frame 5 gives 2.5 or 2. Use overrides 1 and 2 in two instances and compare both orders.
F-E at 24→25, unit speed, parent [11,12,22,23,24] ×25/24 yields [275/24,12.5,275/12,575/24,25],
floors [11,12,22,23,25]. Parent −2 at 24 gives child 22, bound leaf −2 gives 23. Index copying gives 24.

**F-G.** Distinct clocks u in [0,4), v=4−u in [0,5), w=v/2 in [0,3), preserve off, q=w+w²,
media [0,8), starts [0,2,11/4,3]. At 3/2 → 5/2 → 5/4 → 45/16 → picture 11/4.
Skipping both child edges yields 5/2 → 2. Skipping only remap gives 5/4 → 0. At 2 → 2 → 1 → 2 → 2.
Test both orders. Scale each tick by 16 with corresponding coefficient conversion for integer stages.

**F · Gap rule.** Bracket adjacent distinct starts only within continuous admitted support, even during
a long dwell. No crossing holes by ordinal either. A missing neighbour or ambiguous hit fails.
Starts [0,30,150,190], at 100 Source(0,+1) gives 30,150. Bracket later weight (100−30)/120=7/12,
earlier 5/12. Exact refuses 100, accepts 150. At 152 weight 2/40=1/20. EC nominal 25 fps probe
3×40+10=130 gives 30, fine FC containment 150. End row 30 at 80 instead and 100 must fail.
F-D at 25 fps starts [0,40,80,120,200,240,280]. Record 0…6 ×40 yields indices [0,1,2,3,3,4,5].
Around 4 Local gives [2,3,3,4,5], Source [1,2,3,4,5]. Nominal stepping repeats row 3.

**G · Endpoint precedence.** Check grant, declared reach and scope first. Denial, protected crossings,
internal gaps, ambiguous rows and decode errors always fail. Then test occurrence or explicit handle,
then mapped media. Only an explicitly paddable boundary in that domain admits Repeat or Transparent.
Exact anchors always Require. For [0,120) at 25 fps, ordinal before 0 or after 80 fails under Require,
repeats 0 or 80, or gives typed empty. Exact 120 fails even beside a repeat port.

**H · Handle rule.** Bind transition ID, endpoint occurrence, direction, medium, side, interval and curve.
A [0,120), B starts 120. At 80+40 ordinary A fails. Outgoing A [120,160) with unit extension gives A3,
never B0. Remove A3 or fail decode and Require fails. A picture grant cannot extend sound.

**I.** Reader 200%, comp 120−40=80, peer maps 80,100,120→200,240,280. Raw red survives at 200.
Masked hides red, marker remains white. Prefix turns marker blue, final yellow. Move grid origin from 8 to
10 to 12 at those comp times. Assert origin 8 on each cut and repeat at current with origin 12.
Legacy layer delta −20 gives comp 100, peer 240, and current geometry can leak. Red alone misses merged cuts.

**J.** Unit input at 0,40,80,120 and seed 0 → cumulative 1,2,3,4. Asking at 120 for own result at 80
requires 3. Ordinary prefix gives 1 and must refuse history. Separate replay needs seed, reset and step bounds.

**K · Repeat rule.** Repeat the whole resolved stage at the nearest legal sample on the requested lattice
with the same phase (ordinal endpoint for Source). No such sample means refusal. At an interior media edge
without an identifiable stage sample refuse processed repeat. A hold within support still runs its clocks.
At 0 ask [−80,−40,0,40,80]. Require fails, Repeat gives [0,0,0,40,80], Transparent [∅,∅,0,40,80].
Three real rows, five taps. Raw unit with gains 1,2,3 at −80,−40,0 must repeat 3,3,3 instead of 1,2,3.
Unit mean with empties is 3/5, dropping taps gives 1. Valid zero alpha retains a receipt.

**L and PC.** Clockless still has no Local(−1) or SourceAt(0). A placed still may have a Local prefix
inside the placement. PC native raster apply can see displayed pixels once. In a five-frame private snapshot
paint index 2 from 0 to 1 without moving. Store before sync. Original [0,0,0,0,0], altered [0,0,1,0,0].
Toggle, export and reopen both. Equal-stack round trips miss swaps. No PC temporal offer.

**M.** At 70 original 25 fps [0,40,80] gives 40, proxy 12.5 fps [0,80] gives 0. Exact 40 fails
on proxy. Original-only must get original 40 even on a warm proxy hit. Equal bytes cannot authorize a swap.

**N · Field rule.** Source counts whole presented pictures before field separation. Local steps the declared
container clock separately from each evaluation phase. Bind parity, order, cadence phase, grid and contributors.
Upper-first 25 fps at 50 fps Local(+1) from 0 gives lower rows at 20 of picture 0. Source(+1) gives
whole picture 1 at 40. Woven frame 0 fails. At 30 fps WWSSW from zero, frame 2 takes film frames 1,2
at 30×4/5=24 fps → 41⅔ and 83⅓. On a 24 fps comp Local(+1) adds 41⅔ to each → 83⅓ and 125.
Never duplicate one field or step by writer rate. Refuse unqualified field or cadence paths.
See plugins-effectcraft/crates/project/src/render_queue.rs:392 and
plugins-filmcraft/crates/engine/src/clip_ops/video_options.rs:159.

## Identity and native patch list

No pinned editor produces this proof today. Separate the expected rows from what arrived.

1. Index ID binds source generation, track, actual rendition, edit offsets, interpretation and index revision.
   Its immutable row names unique sample/access unit, coding ID, presentation ordinal, exact start and end.
2. At emission attach actual row, decoder-confirmed output token, decoder revision, quality and immutable backing
   generation/layout. Unique emitted PTS suffices only with a proved bijection. Never synthesize zero for missing
   PTS, trust submitted time alone or equate coding order with presentation order.
3. Match actual to expected before seal. A legitimate preroll frame may stay private while awaiting the target.
   Wrong final row, ambiguous token, missing contributor or wrong quality fails the read and dependent result.
   No earlier substitute, padding or weight renormalization. Bounded fresh decode may retry under the same ticket.
4. Keep proof and pixels in one immutable lease. A derived view records ordered parent receipts, exact weights,
   method, field, shutter, mask and prefix dependencies, conversion, layout, grid and region. Key results also
   by capture, chain and exact clocks, parameter bits, entry/version, seed, plan, backend and implementation.
   Bind persistent or untrusted bytes and layout by verified digest against a trusted record. A pointer alone fails.
   Upload retains source lease to fence and binds device generation and subresource. Hold derived backing to
   last reader/fence. Recovery rechecks actual rows. Bind final planes and output ordinal to the checked result
   through writer acceptance and acknowledgement. Reject plane swaps, including direct bytes, and stale skips.

**EC.** Replace mixed-clock self/peer bridge and separate the cuts at
plugins-effectcraft/crates/effects/src/plugin.rs:665 and plugins-effectcraft/crates/render/src/fx_host.rs:170.
Use plugins-effectcraft/crates/project/src/layer.rs:715 and plugins-effectcraft/crates/render/src/eval.rs:144
for stretch, remap, protected regions and child projection. Seal overrides at
plugins-effectcraft/crates/render/src/pipeline.rs:1000. Replace nominal-only lookup at
plugins-effectcraft/crates/media/src/pool.rs:1351. Index at plugins-effectcraft/crates/media/src/craft_source.rs:293,
mint before PTS loss at plugins-effectcraft/crates/media/src/craft_source.rs:2501, forbid fallback at
plugins-effectcraft/crates/media/src/craft_source.rs:2056. Propagate through
plugins-effectcraft/crates/media/src/pool.rs:1876 and plugins-effectcraft/crates/render/src/pipeline.rs:1418
(strict mix, up to 16 contributors, fail a missing one), plugins-effectcraft/crates/gpu/src/upload.rs:66,
plugins-effectcraft/crates/export/src/pipeline.rs:889 and plugins-effectcraft/crates/export/src/encode.rs:386.
Probe starts [0,30,75,100,155], coding [0,30,100,75,155], edit zero. 65+40=105 expects 100, coding 2.
Nominal 25 fps gives floor(105/40)×40+10=90 → 75, coding 3. Same nominal slot as 95, different expected row.

**FC.** Replace mapper at the activation sites above and reverse adaptation at
plugins-filmcraft/crates/render/src/lib.rs:726. Replace skipped prefix/timecode at
plugins-filmcraft/crates/render/src/vfx.rs:122. Bind provider at plugins-filmcraft/crates/engine/src/media_pool.rs:855.
Index plugins-filmcraft/crates/codecs/src/mp4.rs:559 and plugins-filmcraft/crates/media/src/animated.rs:276.
Mint in plugins-filmcraft/crates/codecs/src/gop.rs:894 with confirmed output from
plugins-filmcraft/crates/platform/src/videotoolbox.rs:257 or refuse that decoder. Remove strict fallback at
plugins-filmcraft/crates/codecs/src/gop.rs:1097. Carry through plugins-filmcraft/crates/media/src/lib.rs:264,
plugins-filmcraft/crates/render/src/plan.rs:683, plugins-filmcraft/crates/gpu/src/lib.rs:639 and
plugins-filmcraft/crates/export/src/job.rs:796. Keep direct bytes at plugins-filmcraft/crates/export/src/pipeline.rs:288
disabled for affected sequences pending independent qualification.
At 120+40=160, starts [0,100,155,205], coding [0,100,205,155], expect ordinal 2 coding 3.
Suppress emission of 155. Earlier 100 with correct dimensions fails. Repeat with duplicate PTS, proxy,
warm backing swap, device retry and swapped writer planes separately. Checking requested time passes all wrongly.
Migrate plugins-filmcraft/crates/format/src/lib.rs:103, plugins-filmcraft/crates/format/src/project_folder/mod.rs:122,
plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:134 and
plugins-filmcraft/crates/engine/src/autosave.rs:762.
Include plugins-filmcraft/crates/render/src/audio.rs:400 and
plugins-filmcraft/crates/ui-egui/src/panels/timeline/clips.rs:245.
At 24 fps frame 2 ×1.2 gives 100 ms → frame 5 at 50 fps. Early floor to 2/24 s gives 4.

**PC.** No decoder receipt for stored surfaces. Future stored-row proof binds document revision, layer, stack,
index and tile generations at private store and sync in plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:73
and plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:49 through
plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:687. Avoid shape equality at
plugins-photocraft/crates/doc/src/video.rs:51. VideoData and Timeline are separate at
plugins-photocraft/crates/doc/src/video.rs:26 and plugins-photocraft/crates/doc/src/video.rs:63.
Preserve both stacks via plugins-photocraft/crates/format/src/convert.rs:116 and
plugins-photocraft/crates/format/src/convert.rs:382. Strengthen
plugins-photocraft/crates/format/tests/it/roundtrip.rs:1226.
Keep plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:118 still-only. No original VFR clock inferred.

## Admission and UHD

**Q.** Before padding or backing deduplication charge declared logical frame slots across all ports, probes
and expanded requests on one ticket. Window 32 within ±10 s, plus 4 exact anchors anywhere in admitted clip.
Local distance is on container time, source distance from mapped centre on that leaf. Check both bracket rows
and charge both when distinct. Native blend expansion charges actual contributors and graph work separately.
No free distant read by changing selector. An anchor port always spends anchor quota. Splitting 3+2 across
aliases fails at 5 even on cache hits. A 33rd window slot or +10 s plus one tick fails. Tiles never reset counts.
See plugins-home/docs/system/limits.md:133 and plugins-home/docs/system/limits.md:117.

N=3840×2160=8294400. P=16N=132710400 bytes=126.5625 MiB. Half storage P/2 requires qualification.
Five plus output = 6P=796262400 bytes or 379.6875 MiB half, already above 256 MiB device default.
CPU plus two 256² float planes = 798359552 bytes. Cold host+device+transfer = 13P=1725235200.
Wasm halo 8 adds 16(5×272²+256²)=6967296 per worker, one totals 803229696 before staging.
Duplicating six planes costs 12P=1592524800. Count actual runtime, scratch, caches and retiring jobs too.
Assume progressive one-packet rows, no reorder/prefetch. For n contiguous outputs decode n+4 with one cold
seek, five live and four retained, 6P serial with writer backpressure. m disjoint ascending windows need
5m decodes and m seeks versus up to 5m independent seeks. Warm same window adds zero. c cold chunks
need n+4c. Adjacent live windows cost (6+2)P=1061683200, disjoint 12P. Add sync preroll and drain in practice.

**Device visits.** Cap 268435456 per placement step across submissions. Count repeated shared reads.
Five simple taps cost 5N=41472000 and pass this test alone. Direct 3×3 gather costs 45N=373248000.
Search plus gather costs (5+4×9×5+45)N=1907712000. Both fail even before shared preload.
With 8×8 groups and reach 1+1=2, preload =480×270×5×12²=93312000. Charging preload as well gives
466560000 and 2001024000 respectively. Tiling or reuse cannot legalize either. Refuse or separately
qualify equivalent CPU or cheaper work. No precision or algorithm substitution.

Counterfactual excluding shared taps allows preload alone for that tiled shader, never the direct gather.
256² interiors, 15×9 tiles, clipped final height, half planes. Upload copies 5×3900×2196=42822000,
output N. Including transfers conservatively gives 144428400, doubled transfers 195544800, headroom
124007056 or 72890656. Transfers are separate from input visits, 8×(42822000+N)=408931200 bytes.
Tile backing 5×260²×8 + 256²×8 + 5×260×2304 + 256×2048 + 256 = 6748032 bytes.
Shared scratch 720×16=11520 bytes expanded or 5760 packed. Passing visits alone proves no latency or fit.
Changing this rule needs owner approval and a separate bound on local computation.

## Beyond pictures

Common kit owns clock identity, chained mapping when needed, authority, admission, lifetime, cancellation and
one terminal outcome. Picture family owns the three selectors, presentation index, fields, interpolation,
stage space, planes and decode proof. Drawing family needs authored exposure selection. At 24 fps B held
3…5, Local(−2) at 5 sees B at 3. Previous drawing A starts at 0, last visible at 2. Neither follows from
a decoded ordinal. A blank at 7 is real empty, never a repeated drawing.

Sound family owns sample spans, channels, phase, taps, latency, pitch, DSP state/reset and reverse/hold policy.
For origin o and period T, own [ceil((a−o)/T),ceil((b−o)/T)). At o=0,T=1,[1/4,9/4) own 1,2.
Flooring adds 0. Require first/last sample checks per F-A piece, continuous versus chunked and seek replay.
At 24 fps and 48000 Hz the pieces own 0…35999 and 36000…95999. Reverse ending at N starts N−1,
double subtraction gives N−2. EC at 0.48 s and doubled remap gives picture 24 at 25 fps but native audio
23040 versus coupled 46080 samples. Refuse coupling pending owner choice at
plugins-effectcraft/crates/render/src/audio.rs:199. Keep native uncoupled sound unchanged.

**F-F.** Group one linked offer with A and B per medium, independent clocks, bindings, progress, bypass and
shortfall. Admit all or refuse all before any hand-off. At 24 fps and 48000 Hz, 2000 samples/frame.
A record and media [0,48) including sound, B record [48,96), media [0,80), in 24, unit rates.
Picture [36,48), sound [36,60), explicit B head extension. At 42 positions 42 and 18, progress 6/12
and 6/24. Test two pixel centres 1/4,3/4 with wipe selecting B left of progress. B opaque blue,
A premultiplied (0.5,0,0,0.5) over opaque green. Expect blue then (0.5,0.5,0,1), reversed spatial
direction swaps them. Flattening A over black loses green. A audio first excluded at 48 with zero distance.
At 54 A short 6×2000=12000, B (24+6)×2000=60000. Full missing tail 12×2000=24000. Refuse group.
Separate authorized Silence arm tests impulses A 95000/2000=47.5 and B 48+52000/2000−24=50.
p=(u−36)/24 gives 23/48 and 7/12. Gains ((1−p)³,1−(1−p)³) give A 15625/110592, B 1603/1728.
Reverse once with swap gives (1−p³,p³), A 98425/110592 and B 343/1728. Shared picture progress
would give A (1/24)³ and B 1. Require restart and all sound sinks before claiming linked delivery.

## Records and propagation

**A6-O2.** Stamp producer support in its own clock with ordered actual rows, weights, interpretation,
settings, producer revision and dependency closure. Include maps it actually uses. Separately stamp consumer
mapping. NF-1 plate [0,300) trimmed 12 then slid gives f→f+12 for 0…287. Covered source tracks and
superset-qualified solve reuse with zero producer calls. Camera stale, hand Zoom at 100 preserved on update,
static text unchanged, whole-span stabilizer stale. Undo restores. Retime f→2f reuses covered source keys
only under the same dependency rule. Reversed order stales causal analysis. Relink changing one pixel per
frame invalidates records and blocks final. Hashing every consumer map into producer identity fails trim.

**A6-O4.** NF-2 base 50 propagates outward over 0…99. Directed forward correction at 70 replaces the
incoming dependency there and downstream through 99. Frame 61 stays on the chain from 50 although distances
are 11 versus 9. Nearest-anchor redirects it. Require 70 unchanged frames and 30 stale on guest-free reopen
and independent replay. See plugins-home/docs/system/plan/design/D22-derived-data.md:245 and
plugins-home/docs/system/plan/design/D22-derived-data.md:493.

**Author controls.** With upstream channel values [1,9,3,0,2] the median is 2, centre-only gives 3.
Echo on [8,4,2,1] newest first gives 8+2+1/2+1/8=85/8, reversing weights gives 4.
F with labels 30 and 150 gives (5×30+7×150)/12=100. A nearest-only retimer gives 150.
For graph limits admit depth 8 and 256 needs at their limits if otherwise legal. Reject 9 or 257 even
when all rows alias. A cycle across two peer ports fails before either borrows history.

## Disposition

A = accepted, C = accepted with change, O = open. Acceptance here concerns design findings only.
R13a owner findings follow the review's matrix order. Lettered attacks refer to the worked tests above.

| Finding | Decision | Resolution or owner and deciding check |
|---|---|---|
| R13a citation animated | A | frame_start at 276 |
| Citation Timeline | A | Separate declaration at 63 |
| Citation commands | A | Separate sync, store and writer |
| Citation loader | A | Load at 382, unequal stacks in L |
| Owner 01 ports | A | Fixed at Declare |
| 02 path | A | E instances |
| 03 clocks | A | B |
| 04 projection | C | Exact clocks replace compulsory grid |
| 05 Current | A | Local zero in A |
| 06 LocalFrame | A | C and prior echo |
| 07 SourceOrdinal | A | A and F-D |
| 08 SourceTime | A | F bracket |
| 09 Anchor | A | Q exact |
| 10 source-only | A | B refusal |
| 11 reverse adaptation | A | A profiles |
| 12 inert speed | A | D activation |
| 13 picture | A | Immutable index and proof |
| 14 still | A | L |
| 15 ordered mix | A | A blend |
| 16 missing contributor | A | EC strict mix |
| 17 upstream | A | E path |
| 18 empty | A | K |
| 19 raw | A | I |
| 20 masked | A | I |
| 21 stack stop | A | I |
| 22 peer | A | I grid |
| 23 visibility | A | G |
| 24 handles | A | H |
| 25 padding | A | K |
| 26 failure precedence | A | G |
| 27 reach | A | Q |
| 28 dependency graph | A | A |
| 29 replay | A | J separate |
| 30 resolved join | A | Chain and lease |
| 31 view | A | Bound layout |
| 32 capture | A | Snapshot and grant |
| 33 resolve | A | Original deadline |
| 34 acquire | A | Reserve then verify |
| 35 workers | A | Immutable borrow and rechecks |
| 36 cache | A | Ordered parents |
| 37 proxy | A | M |
| 38 retirement | A | Writer acknowledgement |
| 39 stacks | A | L |
| 40 tile edits | A | PC generation |
| 41 PC refusal | A | Preserve still apply |
| Attack A | A | Distinguish strict and snapped |
| B | A | Separate held gain |
| C | A | Preserve phase and parameter tick |
| D | A | Integral only after activation |
| E | A | Explicit child projection |
| F | A | Continuous dwell only |
| G | A | Exact before padding |
| H | A | Endpoint grant |
| I | A | Four cuts on one binding |
| J | A | No ordinary output history |
| K | A | Repeat entire stage |
| L | A | No synthetic timeline |
| M | A | Verify actual rendition |
| N | A | Whole ordinal and separate field contexts |
| EC identity trace | A | 105 versus 90 |
| FC identity trace | A | Missing 155 |
| Cost trace | A | Sliding and disjoint windows |
| EC1 AE010 | O | EC adapter, I at both times |
| EC2 AE081 | O | EC expressions, C with frozen dependency changes |
| EC4 AE004 | O | EC bindings, exact plate after reopen and denial |
| FC1 PR041 | O | FC render, prior echo plus F-A across writers |
| PC6 | O | PC document, isolated paint L |
| AE042 PR050 | O | Picture family, N export parity |
| AE037 PR041 | A | Refuse processed source neighbours |
| FC2 | O | FC transition, H and F-F |
| Section Proposal | A | Bounded decode and pre-seal swap |
| Sampling rules | A | A and F |
| Native owners | A | Corrected sites above |
| Edges, prefixes and cache | O | Adapter leads, H K A cold and warm |
| Five-frame UHD memory | A | Count writer-held backing |
| Discriminating fixtures | A | Coordinates and actual labels |
| Objections | O | D04 and adapters, A1-O2 path parity, A2-O1 I and A2-O2 swaps |
| Unavailable | A | Refusals retained |
| Five versus three | A | Q and F |
| R24 change 1 | A | Typed chain, boundaries and F-G |
| R24 change 2 | C | Sound family owns sample contract, D04 groups F-F |
| R24 change 3 | O | FC format and EC bridge leads, old-reader recovery, C I and sink census |
| D24-O1 | C | Forward status and revision always, preimage only on demand |
| D24-O2 | A | F-B per-edge side |
| D24-O3 | C | Typed family needs share grouped admission, no sound selector on pictures |
| D24-O4 | O | D04 lead, F-F mix, scrub, waveform and export in FC and EC |
| A6-O2 | C | Split producer and consumer, NF-1 replay required |
| A6-O4 | A | Directed NF-2 replay required |
| R03 §2.2 verdict | A | Two fixed ports share one binding in I and F |

## Change order and stale conclusions

Against ed2af48 and the named private reviews, the integrator should mark these dependencies before freeze.
No baseline or release gate changes here. Establish the shared fixture outputs first, then update in parallel.

* D03 M2, D04 Declare, D06 P4, D07 §4/P4, D09 SDK, D28 examples and D25 V7 must retire five selector
  names and mutable stage/edge. Kit and guide leads check A/F/I/Q together. No saved meaning may silently
  switch profile. Migrate Current to equivalent Local zero and Anchor to exact reach only with proved parity.
* D53 time projection and D131 mapping references need exact clock identities. D24 must replace flat
  composition, unspecified continuation and cross-split F-C. D36a/c own family selectors. Test F-G and N.
* D06 and D07 adapter leads must replace timestamp-only assumptions and qualify actual writer paths.
  D07 constant intrinsic wording is stale. R07 and R13a remain evidence of blockers. D08 retains PC refusal.
  D04, D19 persistence and D21 sink checks need linked endpoint and recovery coverage. D13e identity,
  D20 reuse and D22 records require observed support. D13c adoption and A1-O3 remain separate gates.
* D22 and D25 record leads reconcile NF-1 and NF-2 before promising trim or correction reuse.
  D13f/D14 fit, D10 performance assumptions and L-014 need R10's counted taps. No measured speed claim.
  D11 and D17 keep L-005/L-006 and L-008/L-009 open through independent adapter, activation and sink tests.
  Reconcile one installed reversed, graded five-frame request through edit, undo, reopen, seek and export
  with a substituted decoder row and revoked grant as independent failures before revising any promise.
