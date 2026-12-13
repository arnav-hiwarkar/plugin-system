# Time, tracking and measurement · SP200–229

[Primary tests](sapphire.tsv) · [Second checks](#second-checks) · [Host differences](sapphire-hosts.md)

**20 of these 30 tests fit both designs on paper.** Eight need FilmCraft to bind
another image, including SP216 which also exceeds the sample limit. SP212 and
SP217 have other gaps in both hosts. Across the 30 manuals, 26 secondary inputs
start unassigned and 19 pages list Mocha Project. The eight neighboring checks
below add no census entries. Links in the tables give the Adobe manuals.
Formulas, edge policies and refusal tests are Craft proposals.

## Thirteen changes to the assessment

| IDs | New result | Existing route for the primary proof |
|---|---|---|
| SP200 | core/core | Analyze one placed clip in a Job, save a cut, stretch two short runs already in the clip. |
| SP204, 213 | core/core | Reconstruct or shift intact woven rows at unchanged cadence under D98. |
| SP209 | core/core | Reduce a fixed 15-picture window in two chunks with one total ordering per pixel. |
| SP210 | core/core | Permute segment addresses using known span and rate. Read one exact anchor per output. |
| SP226–227 | core/core | Capture a rectangle on the bound input and save its level or RGB in one placement edit. |
| SP222–225, 228–229 | core/binding | Capture explicitly admitted peer pixels in EffectCraft and read the same direct layers at render. FilmCraft still needs [clip or track identity](changes.md#bind-an-image-without-pretending-every-document-has-layers). |

Use 64×64 full-resolution direct plates, aligned grids, the first effect
and constant frame rate for these proofs. Bind each occurrence explicitly. The grades require neither a new statistics
operation nor a new frame reader. Real adapter equivalence, cost and pixel agreement
remain open. Decline any larger or transformed case whose prerequisites fail.

## Which frame is held

[Premiere’s hold dialog](https://helpx.adobe.com/premiere/desktop/edit-projects/change-clip-speed/freeze-a-video-frame-for-the-duration-of-a-clip.html)
selects an In, Out, marker or timecode. Its [older reference](https://helpx.adobe.com/archive/en/premiere-pro/cc/2015/premiere_pro_reference.pdf#page=319)
explains Hold Filters and distinguishes a fixed In/Out snapshot from a moving
Marker 0. Test a trim and a marker move separately.
In the [FilmCraft test](../apps/filmcraft.md#clocks), let placement
steps 2, 3, 4 show source 2. A key ramp reads 2, 3, 4 with filters free and 2, 2, 2
with filters held. Feedback still advances by its declared local steps. SP205 instead
holds an upstream sample for each group. SP077 selects when to start a warp or pulse.

- For a zero-based local index i, first boundary b and length n > 0, SP205 reads 0
  before b, then b + n floor((i−b)/n). Translate the manual’s one-based example
  Start 3 to b=2. At the default start use b=0. SP214 partitions at the same
  boundaries, mirrors i in each actual [s,e) to s+e−1−i and optionally reverses
  the entire result. For SP210 sort ranges by a versioned hash of saved seed
  and original block index, breaking ties by that index. Locate i by cumulative **actual** lengths, then add its offset
  to the selected source start. A short tail can land first.
- Keep local index, parameter tick, exact mapped source time and presentation
  sample identity separate. Apply [D131](../compute.md#time-dependencies) once.
  On presentation times 0, 40, 100, 120 ms, 70 ms blends the middle pair equally.
  At 55 ms use (55−40)/(100−40) = ¼ of the later picture. A fractional
  **ordinal** 1.25 addresses those samples at 55 ms only if their time table
  is known. Break nearest half-index ties toward the earlier picture. Never multiply
  a variable-rate ordinal by a nominal duration. Require a proved ordinal map
  or withhold frame-index modes. A constant-rate exact anchor needs known bounds,
  origin and rate. Use the same upstream prefix before this placement.
- Exact hits use one picture. For a requested blend reject tied timestamps,
  excluded gaps, missing neighbors or distinct instants aliased by the public
  tick. Check authority before clamping. For strict sampling reject any clamp
  that changes the request. Count resolved brackets by port and stage against
  32 local samples within ±10 s and four exact anchors. One atlas admits 32 times.
  More atlases cannot rescue SP216’s 100 or SP217’s 64 distinct samples.
  For SP216 only an unassigned matte can use Source. Default to luma,
  apply any declared blur before mapping, and budget both neighbors when
  interpolation is enabled.
  [Frame repetition, blending and flow](https://helpx.adobe.com/premiere/desktop/edit-projects/change-clip-speed/apply-time-interpolation-methods-to-adjust-clip-speed.html)
  need separate proofs. Even [timeline.retime](../document-api.md#72-timeline)
  preserves the destination span. SP212’s new Out needs a separate duration edit.

**Woven input.** Require full-scale [field order and both times](../compute.md#time-and-stages).
Compare each parity to itself on the preceding frame for SP204. Threshold, scale and
soften that motion matte. Preserve static rows and interpolate missing rows from
the chosen parity in moving regions, or average both reconstructions. Show the matte
separately. Five inputs to four outputs and one output per field need cadence support.
SP213 reverses frame i to N−1−i. For the default upward shift read y+1, for downward
read y−1, for average take both, for no swap read y. Reflect a missing neighbor
inward at a real edge. Request the halo across crops. Keep parity relative to the
full origin. These are spatial operations on woven pictures, with no field metadata edit.

## Analysis and replay

**SP200.** Find Cut starts at the selected point and can continue after a short search.
For a deterministic fixture search a fixed candidate interval, compare adjacent opaque
luma grids by mean absolute difference and choose the earliest largest positive score.
No positive score leaves the cut unchanged. Carry the last grid and winner across
pages. Save the first incoming index c with the source stamp. For six slots from
c−3 through c+2 use j=0…5, interpolate at c−3+2j/5 and c+2j/5 and mix by j/5.
Each side uses only its own three real samples. Require all six before starting.
The manual suggests zero for linear easing despite a listed minimum of 0.1.
Keep the linear fixture independent of that control.

**SP209.** Use the current and 14 preceding frames after warmup. At Chroma
Weight zero rank by absolute working-luma distance to target, then original
sample ordinal. Carry the winning color too. Merge the best of seven
and eight candidates and compare with a direct 15-way minimum. Rebuild for each
sliding window. A retained winner alone cannot recover the runner-up after expiry.
For a longer fixed plate use an ordered Job only if the reduction state fits.
SP215 averages ten pictures including the current one. At startup divide by
the available count since origin. An interior hole still fails.

**Order matters.** The [general guide](https://borisfx.com/documentation/sapphire/ae/general-info/)
both describes a 2024 change to arbitrary render order with current-frame masking
and warns about sequential processing. SP201–203, 209, 215 and 219–220 still describe
resets. The five recursive pages list Max Steps 15, minimum two. The manuals do
not establish a common cutoff algorithm or extend this change to SP077.

Use [D130 replay](../compute.md#seek-equals-play) for a lag-one recurrence. Keep
the transformed and mixed result before outer coverage. A mask inside a vector
calculation belongs in the recurrence. Start from declared clear state, key each
step by the previous digest, exact resolved inputs including guides, keys, seed,
placement path, authority, backend, grid, quality and draft. Commit once after
complete output. A state-only checkpoint at n cannot display n. Replay forward
from a verified earlier step or origin, even on reverse seeks. Repaint, shutter
samples and cancelled crops never advance state. Invalidate at the earliest
dependent step, possibly before the edited frame. Depth eight bounds lag. Replay can extend to origin. For a scalar check start at zero and average previous state
with guide sample i+1 at step i. Editing guide k invalidates step k−1. Hiding
that step in the display must leave its state intact. A hard 15-cycle window
needs a separate bounded recomputation with every historical input available.
Test a flash just beyond that window.

## Job pages and private data

Use a verified placement action and the [Job contract](../sdk.md#514-job-and-placement-data).
Pin installation, digest, entry, placement generation, port, occurrence, upstream
stage, rendition, channel, grid, range, map, parameters and grant generations.
Check these before every delivery, checkpoint and adoption.

1. [Picture scans](../document-api.md#10-assets-and-media) request half-open
   placement indices. For [a,b) consume a nonempty contiguous ready prefix of
   length p and continue at a+p until b. Retry a pending first index on that
   snapshot or stop. Missing fails, empty request
   returns Empty. [OwnFrames](../permissions.md#own-placement-access) also says
   source order. These coincide for the identity fixture. With source ordinals
   5,3,3,1, sorting breaks occurrence order and filling gaps reveals 2 and 4.
   Withhold such scans pending explicit agreement on delivery order. Keep an
   ordered source scan and a placement replay distinct from single timed reads.
2. Report progress each unit. Budget 256 calls, 256 MiB memory, 30 s work,
   60 s call elapsed and the separate ten-minute wall limit including waits
   under [limits](../limits.md#7-jobs). Checkpoint read-only with next index,
   algorithm version and sufficient seam state within 1 MiB. Reacquire target
   and handles even on uninterrupted continuation. Finish any blob in one draft.
   Publish only the final answer under OwnData. A changed stamp aborts. After
   edits, recheck actual range and parameters even when D61 still reports Fresh.
3. A cursor, progress or result inherits restrictions from **all** accessible
   inputs. Apply [local recovery rules](../permissions.md#job-units-pause-and-resume).
   Never checkpoint people-derived data or persist one-time reads. Finish
   in one unit when eligible or refuse. Keep pixels, sample values and handles out of logs and
   shared UI state. Explicit Resume uses a fresh instance and revalidated scope.
   Cancel before commit drops the open unit. After commit keep the receipt and
   offer undo. Neither a lost acknowledgement nor reopen repeats the write.

### The 64 MiB boundary

[Frame reads](../sdk.md#78-files-clipboard-media) return whole frames. With packed
RGBA32f two 1080p pictures occupy 66,355,200 bytes. One UHD picture needs
132,710,400 bytes and DCI 4K needs 141,557,760. Both return TooLarge as the
first frame at the default limit, even in a one-frame request. A declared
[whole-frame span](../limits.md#4-memory) up to 1 GiB still needs explicit
offer and memory admission. Two UHD inputs alone leave only 2.875 MiB of
a default Job unit. A bigger kernel span does not establish a bigger scan page.

Prefer host reductions, or a declared proxy only for proxy-grade tracking.
A tiled evaluated target requires its own pixel grant. For exact ordered input
without that grant the [proposed strip reader](changes.md#read-large-inputs-without-loosening-limits)
would need 1,092 + 1,068 rows at UHD or 1,024 + 1,024 + 112 at DCI 4K.
Compute capacity from remaining bytes divided by actual pitch, rounding down.
Adding 256 bytes per UHD row lowers the first strip to 1,087. Require positive
contiguous strips, unchanged epoch, complete row coverage and final marker.
Consume one loan at a time. At a unit boundary finish the frame or restart it
from the last complete checkpoint. Never persist a loan or resume a partial sum twice.

## Selection and measurement

SP221 generates its own variation. Test a sinusoid at five cycles per second
on the effect clock with phase per channel. For random modulation interpolate
seeded values by absolute interval index, sharing one stream for brightness
and using distinct streams for color. A backward seek cannot draw new values.

SP222–225 transfer variation from Match. SP226–229 stabilize Source. Each Set
button copies the current measurement once into an editable level or color.
Scalar defaults are 0.5 with a 0.01 minimum. RGB starts at
(0.5, 0.5, 0.5), with no documented equivalent floor. SP224–225
mention Source in the matte blurb but both overview and button measure Match.
The following weight and edge rules are explicit Craft choices.

1. Pin the selected sample, measured port, optional matte and target control
   together. For rectangles transform both screen corners into the measured
   full grid, sort each axis, intersect with image bounds and select centers
   in the half-open box. Require authority for the whole resulting footprint.
   Never crop to the grant or measure the current viewer tile. For matte modes
   use the full measured plate and require an aligned matte or a specified
   resampling transform with admitted support.
2. Work in declared linear primaries. Unassociate positive alpha, take zero
   at zero alpha. Use straight RGB or the profile’s luminance. For an explicit
   matte choose alpha by default or clamped linear luma, then optionally invert.
   Multiply by measured alpha once. For rectangles use measured alpha inside
   and zero outside. For an unassigned matte use measured alpha **once**, with
   no inversion. A lost binding fails. Keep output coverage separate.
3. Accumulate positive count, W = Σw and S = Σ(wX) per channel using full-origin
   64×64 leaves, row-major within each leaf and [balanced index order](../compute.md#mixed-placement-and-reductions).
   Use the same finite f32 profile for capture and render. W=0 gives Empty.
   Otherwise M=S/W. Preserve signed values through reduction. For saved B,
   Match gain is M/B and Remove gain B/M. Require saved levels ≥0.01,
   positive saved RGB components and positive divisors. Reject negative means
   for this gain profile.
   Black Match can give zero gain. Black Remove fails. Reject invalid capture
   or overflow atomically. Scale premultiplied Source RGB everywhere, preserve
   alpha and apply outer coverage once. Equal capture and current values give identity.
4. Bind a button to a [command](../sdk.md#510-session-entries-and-command)
   with an explicit sample time and committed inputs. Prefer `cx.stats` under
   [media::Stats](../compute.md#render-and-statistics) when it expresses the
   same measure. For a direct Source use `cx.target()` and a point read on
   `placement.input()` under OwnFrames for local arithmetic. That marker
   cannot call `cx.stats`. For the small paired proof independently approve
   `cx.pixels` under media::Pixels for each external isolated direct layer,
   full scale, trim off. Check all revisions and match each layer to the exact
   render stage. A statistics-only approval cannot take this path.
   Show the proposed value before opening the edit. On acceptance revalidate
   and use `tx.set_placement_data` under OwnData for one undo. A
   [bound page](../ui.md#81-pages-bound-to-a-placement-or-a-commands-draft)
   can edit the saved value. Stale input, cancellation or changed target
   leaves the old value. Rendering never recaptures a baseline.
5. At render use [layers](../apps/effectcraft.md#22-extension-offers) under
   separate media authority for assigned peers and run the same reduction in
   a [whole-frame kernel](../sdk.md#64-writing-kernels). Three inputs and
   one output at 64×64 total 256 KiB. A [probe](../compute.md#content-probes)
   can replace this only with equivalent host operations. No guest reducer
   inside probes. No statistics from preview pixels. The weighted host-only
   [request](changes.md#capture-a-statistic) remains a proposal.

At levels 2 and 6 with alpha ¼ and ¾, omitted matte gives 5. Multiplying
alpha twice gives 5.6. With opaque signal and explicit weights ¼ and ¾,
inversion gives 3. Place those two samples on UHD rows 1091 and 1092.
With the original weights, averaging page means gives 4 instead of 5.

## Neighbor checks

[SP016’s ranking](sapphire-optics.md#five-changes-to-the-assessment) uses an
independent tracking plate when assigned. For a deterministic fixture preblur
first, then require a value above threshold that outranks its eight neighbors.
Break ties by full-grid row then column, merge top K and apply occlusion after
selection. This finds peaks afresh. It cannot promise persistent point identities.
In seven-pixel rows over {0, 0.6, 0.7, 0.9}, with blur off and threshold 0.6,
every two-tile split matched direct top-two selection when boundary neighbors
participated. Omitting those neighbors changed 8,112 of 98,304 results.

SP077 defaults to a 15-frame base flow interval with variation 0.7.
Pulse starts disabled, with interval ten and pulse before flow. For a Craft
replay store authored starts or generate a positive interval per event from
seed and event index. Reject a zero interval for repeating events. Save the next
event index and due step with the state.
Gate vectors by mask alpha in Flow mode. Alpha and Luma modes mix the entire
result. Keep the alternate-map gap. EffectCraft exposes motion on its own
input. The [SDK](../sdk.md#517-declared-inputs-layouts-and-extra-outputs) allows
named motion outputs, yet the [EffectCraft consumer list](../apps/effectcraft.md)
explicitly names only matte and depth.
Require an independently bindable motion plane with direction, units, both
times and confidence. A color visualization cannot supply it. The manual’s
CPU/GPU variation warning gives no tolerance for Craft replay. For an additive
pulse 0010 on retained 1000, a right shift by one with black fill gives 0101
when pulse precedes warp and 0110 in the opposite order.

| Manual | Distinguishing check | Failure control |
|---|---|---|
| [SP015 LensFlare](https://borisfx.com/documentation/sapphire/ae/lensflare/) | Average only the attached hotspot track and keep the pivot track sharp | Refuse a missing tracked point instead of following a bright reflection |
| [SP016 LensFlareAutoTrack](https://borisfx.com/documentation/sapphire/ae/lensflareautotrack/) | With blur off and threshold 0.6 reject an equal peak, then swap two peaks’ ranks on the next frame | No carry of the old winner when both fall below threshold |
| [SP017 LightLeak](https://borisfx.com/documentation/sapphire/ae/lightleak/) | Freeze all three element speeds and boil rates, then isolate brightness flicker | Black mask restores the background even at peak brightness |
| [SP076 Mosaic](https://borisfx.com/documentation/sapphire/ae/mosaic/) | Smooth alternating source stripes before sampling block colors | Gray coverage fades whole blocks without changing their extents |
| [SP077 PixelMosh](https://borisfx.com/documentation/sapphire/ae/pixelmosh/) | With interval variation off compare automatic starts with a manually keyed hold, then reverse pulse and flow order | Reject a map with the right grid but the wrong time pair |
| [SP078 PixelSort](https://borisfx.com/documentation/sapphire/ae/pixelsort/) | Keep restart seed fixed and compare a full line with the same line split across tiles | Reject a new restart at the tile seam |
| [SP199 NightSky](https://borisfx.com/documentation/sapphire/ae/nightsky/) | At fixed observer and minute disable flicker and twinkle before checking star coordinates | Changing flicker frequency alone must not move stars |
| [SP230 Effect](https://borisfx.com/documentation/sapphire/ae/effect/) | Preview a child on the parent’s sampled inputs and vary parent time | Refuse an unrepresented child-owned replay stream |

## Second checks

Each manual supplies the control. The second column describes a proposed
comparison and the third gives a negative control or required refusal.

| Manual | Distinguishing check | Failure control |
|---|---|---|
| [SP200 CutToDissolve](https://borisfx.com/documentation/sapphire/ae/cuttodissolve/) | Split view pins c−1 and c even when the playhead moves, then search across a page seam | A flat scan or fewer than three usable frames on either side cannot replace the saved six-slot result |
| [SP201 Feedback](https://borisfx.com/documentation/sapphire/ae/feedback/) | Follow an off-axis impulse through a 3° rotation at unit distance scale | A masked-out display must not erase retained energy |
| [SP202 FeedbackBubble](https://borisfx.com/documentation/sapphire/ae/feedbackbubble/) | With fixed seed compare moving and static bubble coordinates over two steps | Zero warp amplitude removes the effect of bubble shift |
| [SP203 FeedbackDistort](https://borisfx.com/documentation/sapphire/ae/feedbackdistort/) | Blur the lens before taking its gradient, rotate by 90° and negate amplitude to reverse the displacement | A spatially constant guide cannot deflect the echo |
| [SP204 FieldRemove](https://borisfx.com/documentation/sapphire/ae/fieldremove/) | Show the motion matte and change retained parity only in moving regions | Refuse rescaled fields or missing order |
| [SP205 FreezeFrame](https://borisfx.com/documentation/sapphire/ae/freezeframe/) | For five-frame holds starting at label 3 read 1 twice, 3 five times, then 8 | Reject a zero group length |
| [SP206 GetFrame](https://borisfx.com/documentation/sapphire/ae/getframe/) | At 8.25 default nearest gives 8 and interpolation weights 9 by ¼ | Missing 9 blocks interpolation even if nearest works |
| [SP207 JitterFrames](https://borisfx.com/documentation/sapphire/ae/jitterframes/) | Use a single seeded offset for three consecutive frames within the default ±10 window | Reject a chosen run extending past admitted support |
| [SP208 MotionDetect](https://borisfx.com/documentation/sapphire/ae/motiondetect/) | Brighter and darker isolate opposite edges at delay one | Zero delay gives zero at neutral settings, negative delay needs future support |
| [SP209 NearestColor](https://borisfx.com/documentation/sapphire/ae/nearestcolor/) | Place tied luma matches on opposite sides of the chunk split, then expire the first | A stale winner outside the window must lose |
| [SP210 RandomEdits](https://borisfx.com/documentation/sapphire/ae/randomedits/) | Move a short last segment first and seek inside the next segment | Reject an unknown duration or unresolvable frame ordinal |
| [SP211 RepairFrames](https://borisfx.com/documentation/sapphire/ae/repairframes/) | Hold the first bad frame in diagnostic view, then repair two slots from their outer neighbors at ⅓ and ⅔ | A missing outer frame blocks repair |
| [SP212 Retime](https://borisfx.com/documentation/sapphire/ae/retime/) | Key source positions 0, 50, 50, 10 and inspect vector direction through the reversal | Reject a requested length change when only the picture map is available |
| [SP213 ReverseClip](https://borisfx.com/documentation/sapphire/ae/reverseclip/) | Label rows by field and height, then distinguish averaging from shifting one row up or down | A crop starting at row one must not relabel it as even |
| [SP214 ReverseEdits](https://borisfx.com/documentation/sapphire/ae/reverseedits/) | Offset five-frame runs and enable Reverse All to recover forward motion inside reordered runs | Leave field exchange off by default even at a reversed boundary |
| [SP215 TimeAverage](https://borisfx.com/documentation/sapphire/ae/timeaverage/) | With ten complete inputs compare cold and sequential averages of a numbered ramp | Reject field-only processing and animated count in this fixture |
| [SP216 TimeDisplace](https://borisfx.com/documentation/sapphire/ae/timedisplace/) | At matte ¼ and shifts −10 and +10, frame 20 reads 15 in relative mode | Frame-zero mode requests −5 and fails without support |
| [SP217 TimeSlice](https://borisfx.com/documentation/sapphire/ae/timeslice/) | Rotate 12 slices from 0° to 90° and add one frame to every address | Reject missing support at either extreme before drawing the first band |
| [SP218 TimeWarpRGB](https://borisfx.com/documentation/sapphire/ae/timewarprgb/) | Test shifts +1, 0, −1 with opacity copied from the current input | A shifted red sample must not move alpha |
| [SP219 Trails](https://borisfx.com/documentation/sapphire/ae/trails/) | In additive mode a unit pulse at previous brightness 0.8 yields 1, 0.8, 0.64 | Repainting the second output cannot decay it again |
| [SP220 TrailsDiffuse](https://borisfx.com/documentation/sapphire/ae/trailsdiffuse/) | Diffuse along X alone at a reflective edge and compare with the full-width render | At zero diffusion changing axis scales has no effect |
| [SP221 Flicker](https://borisfx.com/documentation/sapphire/ae/flicker/) | Mute random luma and color, enable the periodic wave and offset only red phase | With wave amplitude at its default zero, changing wave frequency does nothing |
| [SP222 FlickerMatch](https://borisfx.com/documentation/sapphire/ae/flickermatch/) | Capture Match at 0.5 then measure 1 for gain two across Source | An empty rectangle cannot overwrite the reference |
| [SP223 FlickerMatchColor](https://borisfx.com/documentation/sapphire/ae/flickermatchcolor/) | Capture Match RGB and double just green, including on a target outside the sample box | Reject a zero saved divisor in any channel |
| [SP224 FlickerMatchMatte](https://borisfx.com/documentation/sapphire/ae/flickermatchmatte/) | Omit Matte and vary Match alpha over two unequal patches | A flash confined to Source must not change the gain |
| [SP225 FlickerMchMatteColor](https://borisfx.com/documentation/sapphire/ae/flickermchmattecolor/) | Give an explicit matte opposite luma and alpha patterns, then switch channels | A revised matte between measurement and OK invalidates all three values |
| [SP226 FlickerRemove](https://borisfx.com/documentation/sapphire/ae/flickerremove/) | Capture 0.5 and measure 1 for gain ½ even outside the rectangle | Refuse a zero current denominator even with a valid target |
| [SP227 FlickerRemoveColor](https://borisfx.com/documentation/sapphire/ae/flickerremovecolor/) | Change the blue target only and compare all three channel means | One zero current channel blocks the entire correction |
| [SP228 FlickerRemoveMatte](https://borisfx.com/documentation/sapphire/ae/flickerremovematte/) | Key the target level and invert a supplied matte, then compare with implicit Source alpha | Deletion of the assigned matte blocks the read |
| [SP229 FlickerRmMatteColor](https://borisfx.com/documentation/sapphire/ae/flickerrmmattecolor/) | Capture distinct channels through fractional coverage, then compare covered black with no weight | Revocation before OK preserves the entire prior triplet |
