# R13d · Review of the temporal chapter, revision 2

> **Integrator note (Fable, 15 December 2026).** Task R13d (Sol 6.2 Medium, Archbox), returned 08:03 UTC. Independent
> recheck of [D13a revision 2](D13a-temporal-r2.md). All 55 arithmetic checks matched; three bases cover every
> promised case; the time map composes forward but its exact inverse still needs certified endpoints or a typed
> refusal; seven points where the identity receipt can be lost. Verdict: revise before the shared contract freezes.
> Checked on receipt: no private paths, line lengths, links. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R13d · plugins-home design/three-editor/medium-ed2af48 ·
plugins-effectcraft 212e73e0a0af · plugins-filmcraft 9a5b06ca4b9f · plugins-photocraft f488dbacd4bb.
Sol Medium independent review; source reading and arithmetic only.

## Decision

Revise before freezing the shared contract. Keep the three picture selectors and fixed ports.
The arithmetic agrees under the fixture units intended by the chapter. Label the frame-valued
inputs explicitly, especially F-B. The chained forward map works within a checked profile.
Inverse certification and receipt custody still need types and observable acceptance rules.
I verified all four committed inputs, all eight draft files and the review hash 0a0f050f46b8.
All 55 ledger rows match with the chapter’s intended fixture units. Native traces describe the pinned code.
No editor, decoder, GPU, guest or fixture ran.

## Arithmetic ledger

Times are ms unless marked as frames, ticks or seconds. Each row gives the independent generator.
Here `pred` means strict presentation predecessor, `at` means the last start at or before the query
within support, and ordinals are zero-based. The expected values follow D13a-temporal-r2.md,
§ TimeMap amended, § Worked cases, § Identity, § Admission and UHD, § Beyond pictures and § Records.

| Fixture | Chapter | Independent | Inputs and generator | Check |
|---|---|---|---|---|
| A reverse exact | local times [40,80,120,160,200]; Before [400,320,240,160,80]; pictures [355,315,205,155,75] | Same | Starts [0,30,75,100,155,205,255,315,355,425,475]; k=−2…2; u=120+40k, q=480−2u, pred(q) | Match |
| A presentation ordinal | [100,155,205,255,315] | Same | Same index; pred(240)=205 at ordinal 5; slice 3…7 ascending | Match |
| A reverse nominal FC | [360,280,200,120,40] → [355,255,155,100,30] | Same | A's q; floor((q−one native tick)/40)×40; then at on fine unsnapped MP4 at those timestamps | Match |
| A reverse nominal EC | [370,290,210,130,50] → [355,255,205,100,30] | Same | FC fixture's prior-tick floors plus 40/4 then at on the same starts; this is an explicit EC input arm | Match |
| A earlier echo | [475,355,315,205,155] | Same | prepend pred(480)=475 to strict vector; max of each adjacent pair. First read assumes admitted same-occurrence support at u=0 | Match |
| A zero parity | Current and Local(0) 60; Source(0) 40 | 60,60,40 | t=60; native blend (40+80)/2; strict containment of 60 between 40 and 80 | Match |
| B simple hold | target 120; gains give 20 or 60; raw 120 | Same | 80+1000/25; 80×(1/4 or 3/4); on 40 ms grid successor of 80 and exact start 120 | Match |
| B reverse fixture held | 205×[1,2,3,4,5] or five 615s | [205,410,615,820,1025] or five 615s | Force picture 205 in A; moving gain index 1…5 or fixed gain 3 | Match |
| F-B FC reverse | [119,117,115,113,111,109,107,105,103,101]; reversed forward starts 118; Before 100 outside | Same in frame units | u=0…9 frames; pred of 120−2u on integer frames [100,120); 100+2×9 for reversed forward | Match in frames. Label units |
| F-B EC turn | [24,25,24,23,1]; wrong turn 24; roots 0.5,1.5 s | Same | u=[24,25,26,27,49] frames; q=min(u,50−u); pred(25)=24; solve min(s,2−s)=1/2 | Match |
| F-C hold and split | 1,185,408,000,000 ticks; [(112,120),(112,118),(112,113),(111,111)]; fixed 112; 118…122; raw 110; [12,48); split target 11 refuses | Same | 112×254016000000/24; u=[20,18,13,11]; moving 100+u; override picture on [12,48); optional parameter override; 100+20±[0,1,2]; 112−2; 13−2 outside right | Match |
| C 50% | 280/frame 7 versus 240/frame 6 | Same | (100+40)/(1/2), 100/(1/2)+40; divide on 40 ms grid | Match |
| C 37.5% | 226⅔→200 versus 160; lost phase 213⅓→200; tick 3 collapses via 1 to 2 | Same | (45+40)×8/3, 45×8/3+40, 80×8/3; floor on 40 ms grid; floor(3×3/8) then floor(1×8/3) | Match |
| C EC look-back | comp frame 8 versus 9 | 320/40=8; 360/40=9 | comp 400 at 200% gives layer 200; layer target 200−40=160; 160×2 versus 400−40; Local −2 versus −1 | Match |
| D integral | t=100, 125→120, 150→140, 100→100; at 140, 189 vs 215 | Same | 60+40; integral u+u²/400, instantaneous (1+2u/400)u, dormant u; floor to 20 ms; keyed line 125+(140−100)(800−125)/300 | Match |
| F-A ramp values | [5.4,12.6,16.35,16.6975,17.04,17.3775,17.71,22.0975,22.35] | Same | u=[6,18,28,29,30,31,32,47,48] frames; integrate slope −1/30 to 18 then −1/200; S= u−u²/60 then 63/5+(2/5)v−v²/400, v=u−18; 48 excluded | Match |
| F-A sampling and shortcuts | [16,16,17,17,17], [15,16,17,18,19]; 4.2,16.5,10.2 | Same | floor S(28…32); floor S(30)+k; linear at 6 and 30 from knots (0,0),(18,12.6),(48,22.35); speed at 30 is 2/5−12/200, multiply by 30 | Match |
| F-A inverse brackets | 98−√4640≈29.882455; first 30; lower 316275898812 and 316592174710; uppers +1 | Same | solve (u−18)²−160(u−18)+1760=0 on [18,48); multiply by 254016000000/(24 or 24000/1001); floor and ceil | Match |
| F-A output clocks | 180351360000,180531711360 ticks; samples [34080,44700] and [34114.08,44744.7] | Same | S(30)=426/25, S(48)=447/20; multiply by ticks/rate or 48000/rate at 24 and 24000/1001 fps | Match |
| E child clock | 83⅓ or 25/12 frames; preserved 80; 2.5 or 2 | Same | (6−1)/30×1/2 s; ×25 for child frame coordinate, floor then ×40 ms; same-rate frame 5×1/2 | Match |
| F-E rate conversion | [275/24,12.5,275/12,575/24,25] → [11,12,22,23,25]; 22 vs 23 vs copied 24 | Same | [11,12,22,23,24]×25/24; floor; floor((24−2)×25/24) vs floor(24×25/24)−2 vs input index 24 | Match |
| F-G nested retime | 3/2→5/2→5/4→45/16→11/4; skipped both→2, skipped remap→0; 2→2→1→2→2 | Same | v=4−u,w=v/2,q=w+w²; at(q) on [0,2,11/4,3]; substitute v or w for q to model skipped edges | Match |
| F long dwell | at 100: rows 30,150; weights 5/12,7/12; exact 100 fails, 150 hits; at 152 weight 1/20; EC probe 130→30, FC 152→150 | Same | starts [0,30,150,190]; fractional distances 70/120,2/40; floor(152/40)×40+10; shorten row 30 to end 80 to make 100 a gap | Match |
| F-D long picture | [0,1,2,3,3,4,5]; Local [2,3,3,4,5]; Source [1,2,3,4,5] | Same | bisect at 40×[0…6] into [0,40,80,120,200,240,280]; Local slice 2…6; base ordinal 3 plus k | Match |
| G endpoints | Require fails; repeat 0/80; empty; exact 120 fails | Same | [0,120), starts [0,40,80]; endpoint ordinal ±1 outside; no 120 start; only declared edge permits repeat/empty | Match |
| H missing transition handle | ordinary A fails at 120; with valid extension A3; absent A3 or bad decode fails | Same | u=80+40; 120∉[0,120) and 120∈[120,160); identity extension with A3 start 120. Delete row or emission, then no valid support on A | Match |
| I peer | 80/100/120→200/240/280; origins 8/10/12; legacy 100→240 | Same | given peer samples (affine check 40+2u); target 120−40; legacy peer bridge adds layer delta −20 directly to comp 120 to get 100, while applying the reader’s 200% stretch gives 120−20×2=80; origin and colours are fixture inputs | Match for the stated wrong-clock arm. Name it explicitly |
| J feedback | [1,2,3,4]; needs 3; prefix 1 | Same | inclusive prefix sums of four ones from seed zero; u=80 is third frame on 40 ms grid; ordinary upstream is unit input | Match |
| K repeat/empty | [0,0,0,40,80] or [∅,∅,0,40,80]; 3 rows, 5 taps; gains [3,3,3]; mean 3/5 | Same | u=40k from 0; clamp early samples to complete stage at 0 or assign empty. Gain at 0 is 3; sum three units with divisor 5 | Match |
| L stored paint | original [0,0,0,0,0], altered [0,0,1,0,0] | Same | separate five-zero stacks, set altered index 2 to 1; expected index control, no persistence run | Match |
| M proxy | original 40, proxy 0; exact 40 on proxy fails | Same | at(70) on [0,40,80] and [0,80]; membership for exact start 40 | Match |
| N cadence | lower of picture 0 at 20; next whole picture at 40; 41⅔ and 83⅓ → 83⅓ and 125 | Same | 1000/50 and 1000/25; WWSSW frame 2 supplies film indices 1,2 at 30×4/5 fps; add 1000/24 to each | Match |
| 384 kHz clock | 1837.5 old ticks/sample | 3675/2 old ticks/sample; exact 1/384000 s | 705600000/384000; rational 1/r | Match |
| 768 kHz clock | 918.75 old ticks/sample | 3675/4 old ticks/sample; exact 1/768000 s | 705600000/768000; rational 1/r | Match |
| Old projection | 360; [179,180,181]→[0,0,1] | Same | 254016000000/705600000; divide each by 360 and round ties to even | Match |
| Composed ramps and overflow | 1/8; √2; denominator 18446744078004518912 | Same | f(u)=u²/2; evaluate f(f(1)); solve f(u)=1; product 4294967296×4294967297 exceeds 2⁶⁴−1 | Match |
| Legacy and turning point | 100.49999999999999→100 vs 201/2→101; roots 1/2,3/2 at 3/8, root 1 at 1/2 | Same | binary64 multiplication 100×1.005 and half-away; solve u−u²/2 over [0,2) | Match |
| Side and named handle curve | at join 2, just after 0; identity join 2 vs projected 0; tangent 7/2 vs quadratic 15/4 | Same | v=2−u, child split at 1; on identity join 1/2 nearest even gives 0; Before(p+1/2) includes p, At(p−1/2) excludes it; q(2)+q′(2) vs q(3) for q=x/2+x²/4 | Match |
| EC decode probe | target 105→100 coding 2; nominal 90→75 coding 3 | Same | 65+40; floor(105/40)×40+10; index at each in PTS [0,30,75,100,155], then coding [0,30,100,75,155]; 95 also in nominal slot 2 | Match |
| FC decode and early snap | target 160→155 ordinal 2/coding 3; missing emits older 100 in legacy; frame 2×1.2→50 fps frame 5 vs frame 4 | Same | at(120+40), starts [0,100,155,205], coding [0,100,205,155]; drop 155 then latest earlier is 100; floor(2×(6/5)×50/24) vs floor(2×50/24) | Match |
| Q boundaries | 32 slots within ±10 s, 4 anchors; 3+2, 33, 10 s+tick refuse | Same | compare declared totals to inclusive maxima across one ticket; expansion, probes and aliases stay on ticket | Match |
| UHD plane and resident schedules | N=8294400; P=132710400 B=126.5625 MiB; 6P=796262400 B or 379.6875 MiB half | Same | 3840×2160; 16N; divide by 2²⁰; half=8N; six half planes >256 MiB | Match |
| UHD additional backing | 798359552; 1725235200; 6967296 per worker; total 803229696; 1592524800 | Same | 6P+2×256²×16; 13P; 16(5×272²+256²); 6P+halo; 12P | Match |
| Sliding/shuffled cost | n+4/1 seek; 5m/m seeks, up to 5m seeks separately; warm 0; n+4c; 6P/8P/12P, 8P=1061683200 | Same | five initially and one new per adjacent output; each disjoint run starts cold; adjacent live windows share four inputs and have two outputs, disjoint share none | Match |
| Count repeated taps | cap 268435456; simple 41472000; direct gather 373248000; search+gather 1907712000 | Same | cap=2²⁸; 5N, (5×9)N, (5+4×9×5+45)N. Simple passes, both gathers fail | Match |
| Count repeated taps plus preload | 93312000 shared; totals 466560000 and 2001024000 | Same | (3840/8)(2160/8) groups, five faces of (8+2×(1+1))²; add to each gather total | Match |
| Exclude shared tap reads | tiled visits 93312000; direct gather still 373248000 | Same | charge preload on tiled path and every actual read on direct path. Tiled headroom 268435456−93312000=175123456 before transfers | Match |
| Exclude shared taps, transfer stress | 42822000 upload, total 144428400 or 195544800; headroom 124007056 or 72890656; transfer 408931200 B | Same | ceil dims/256 gives 15×9; add 2×2 per tile axis to get 3900×2196; upload U=5×3900×2196. Add U+N or twice to preload for stress only; bytes=8(U+N) | Match |
| Tile backing and scratch | 6748032; 11520 or 5760 B | Same | five 260² half planes + one 256² half plane + five 260×2304 padded transfers + 256×2048 output + 256; shared=5×12² times 16 or 8 | Match |
| Drawing and sound clocks | drawing B at 3, A onset 0 or last at 2, blank at 7; sound owned 1,2; ranges 0…35999,36000…95999; reverse N−1; EC picture 24, audio 23040/46080 | Same | exposure labels given, 5−2=3; ceil endpoints of [1/4,9/4) at T=1; [0,18),[18,48)×2000; strict preceding integer; 0.48×2×25 and 0.48×48000×(1 or 2) | Match |
| F-F missing sound handle | 2000 samples/frame; at 42 positions 42,18 and progress 1/2,1/4; blue then (0.5,0.5,0,1); at 48 first excluded; at 54 short 12000, B sample 60000, tail 24000 | Same | 48000/24; B=24+42−48; progress from 36 over 12 or 24; wipe with midpoint 1/2 and positions 1/4,3/4; A over green via add 1/2×green; shortfall (54−48)×2000, (24+54−48)×2000, (60−48)×2000 | Match |
| F-F impulse gains | 47.5,50; p=23/48,7/12; 15625/110592,1603/1728; reversed 98425/110592,343/1728; picture control (1/24)³,1 | Same | uA=95000/2000, uB=48+52000/2000−24; p=(u−36)/24; evaluate (1−p)³ for A and 1−(1−p)³ for B, then 1−p³ and p³ with reverse+swap; picture progress clamped from [36,48] for wrong arm | Match |
| NF-1 trim | f→f+12 on 0…287 | Same | input [0,300), remove first 12, length 288; reindex starting at zero. Zero producer calls conditional on complete cached support | Match |
| NF-2 frame 61 | stays from 50; distances 11 vs 9; 70 unchanged, 30 stale | Same | f∈0…99; correction at 70 invalidates only [70,100); 61−50=11,70−61=9; no reverse edge from 70 | Match |
| Author controls and graph | median 2 vs centre 3; echo 85/8 vs 4; bracket 100 vs 150; caps 8/256, refuse 9/257 | Same | sort [1,9,3,0,2]; dot [8,4,2,1] with 2⁻ʲ and reversed weights; (5×30+7×150)/12; compare depth/count independently | Match |

F-B inherits frame units from D24-time-map.md § F-B. The r2 default of ms would put the ten results
in a 20 ms interval, shorter than a single 1000/24 ms frame period. A zero-phase 24 fps ms
index gives strict predecessor 250/3 ms for all ten requests, outside the stated media interval.
Declare record-frame and source-frame units explicitly in F-B, F-C, F-A and F-F.
For I, the legacy bridge adds the layer difference directly to comp time. Name that wrong-clock operation
in the fixture. See plugins-effectcraft/crates/effects/src/plugin.rs:674 and R13a-temporal-review.md § I.

## Three bases

The committed D13a-temporal.md § Discriminating fixtures has three bullets and no numbered fourteen-case list.
I split those bullets into fourteen observable assertions below. R13a-temporal-review.md § Worked attacks
has the fourteen titled A–N cases. `Local` always refers to the clock of the declared containing occurrence.

| r1 assertion | Expression and result |
|---|---|
| EC1 independent override instances | Expressible. Read Local(0) under each full occurrence path and override set. |
| EC2 fractional nested position | Expressible. Local(0) at parent frame 5 with exact child evaluation gives 5/2. |
| EC3 preserved child rate | Expressible. Same selector on a qualified preserved-rate port gives child frame 2. |
| EC4 raw masked peer at another time | Expressible. Local(k) on bound peer's raw cut. |
| EC5 collapsed peer stage | Refused if the named intermediate is absent. A declared, available stage with a real empty image is expressible. r1's unconditional transparent result would silently conflate the two. |
| FC1 reverse local sequence | Expressible. Local(−2…2) on declared strict indexed port. |
| FC2 source order through reverse | Expressible. Source(−2…2), positive always later in presentation order. |
| FC3 previous temporal echo | Expressible. Local(k) to full earlier prefix, recursively out to the legal support. |
| FC4 hold with advancing filter clock | Expressible. Local(k), same picture and target parameter evaluation. |
| FC5 hold with Hold Filters | Expressible. Same Local(k), declared hold policy freezes parameter evaluation too. |
| FC6 seek, warm playback and export parity | Expressible. Same capture/profile and actual-support proof at each use. Native parity remains unqualified. |
| PC1 altered paint and display switch | Native-only expressible as one displayed image, with document/store and altered-tile generation. A temporal request is refused. |
| PC2 export edited frame only | Native-only expressible as stored document snapshot, no temporal plugin port. |
| PC3 reopen both stacks | Native-only preservation control. Refuse temporal plugin reads after reopen as before. |

| R13a case | Expression and result |
|---|---|
| A reverse/prior echo | Expressible with strict Local(k), raw Source(k), and native-ordinary Local(0) on its own profile. |
| B held grade | Expressible via Local(+1) on prefix and Source(+1) or exact SourceAt(120) on raw. Refuse source-clock request for a processed prefix. |
| C stretch/phase | Expressible with Local(+1) on self or peer. Tick-3 parameter evaluation is a named host clock, independent of picture selectors. Arbitrary exact layer-time picture targets still need a representable Local lattice point. |
| D keyed speed | Refuse active intrinsic ramp on pinned FC. Expressible as Local(+1) after native activation. |
| E different-rate nest | Expressible with Local(−1) and named child projection. Refuse Source(+1) on the composite. |
| F variable-rate dwell | Expressible via Source(0/+1) and SourceAt(100) on bracket; exact port rejects 100. Reject a hole even if later row exists. |
| G endpoints | Expressible with fixed Require/Repeat/Transparent ports for Source; exact anchor refuses out of range. |
| H cut | Expressible as Local(+1) only on eligible explicit outgoing handle. Missing A3 fails even if B0 exists. |
| I remapped peer | Expressible with Local(−1) on four fixed cuts of one binding and correct target grid. |
| J feedback | Refuse own-result history. Ordinary Local(−1) is upstream; separate seeded replay would supply history. |
| K five taps at leading edge | Expressible with Local(−2…2); keep five slots under repeat/empty and three actual rows. |
| L still | Refuse clocked reads of an unplaced still. Ordinary still input has no temporal selector. A placed still may expose Local. |
| M proxy | Expressible using Source(0) and exact SourceAt(40) on original binding; refuse 40 on the stated proxy. |
| N fields/cadence | Expressible with Local per field phase and Source for whole coded picture on a qualified profile. Refuse other paths. |

| New pressure test | Expression and result |
|---|---|
| Processed-source anchor on held clip | Refuse `SourceAt(80)` on a graded prefix with multiple eligible presentation instants and different gains. If caller supplies a legal occurrence and relative lattice position, `Local(k)` reads that instance. An absolute off-lattice processed presentation anchor is intentionally unavailable. |
| Nested comp with its own retime | Expressible via Local(0) on the child's bound composite at F-G's first query, traversing every typed map. Source(+1) on that composite is refused. |
| Transition reading both sides | Expressible via two endpoint ports at one transition evaluation, each with its own occurrence, clock, grid and handle. Group admission before delivery. Missing A3 cannot be supplied by B0. |
| Adjustment over independently retimed clips | Expressible as Local(k) on an explicitly offered pre-adjustment backdrop cut, resolving the lower stack at target time. Refuse the inaccessible version. FC ordinary adjustment takes the composite below at plugins-filmcraft/crates/render/src/lib.rs:354. |
| Multicam angle | Expressible as Local(k) on the bound angle's composite, with angle in its path; Source(k) only on an explicitly bound raw leaf of a qualified angle. Refuse arbitrary angle selection or an audio-only angle on a picture port. Native selection is at plugins-filmcraft/crates/render/src/lib.rs:782. |
| Freeze inserted inside a ramp | Expressible via Local(k) with host hold overriding picture, and optional Hold Filters. Specify release against the original integral and explicit one-sided support. Source(k) or SourceAt(t) can read the bound raw leaf, not recover the processed freeze occurrence. |

No additional selector is needed by a case the chapter promises. A wrong-silent result remains possible
if an adapter treats a missing cut as empty, a processed anchor as raw, a composite as a leaf, or a
transition endpoint as the program canvas. These are refused outcomes under the stated rules.

## Forward composition and preimages

- Use ramp `r(u)=u²/2` on `[0,2)`, reverse `v=2−r` on the reverse edge's `[0,3)` input,
  then identity on child `[0,1)` and Hold(7) on `[1,3)`. At the child join `v=1` solve
  `u²/2=1` giving `u=√2`. For ordinary points the preimage of 7 is `[0,√2]`, the preimage
  of 1 is empty, and for `0<y<1` it is `{√(4−2y)}`. At the join the upstream left limit
  goes to the child's right limit and returns 7 as an exact point. The upstream right limit
  becomes the child's left limit and yields `Before(1)` through its increasing identity piece.
  A final decoder predecessor policy applies only at its lookup.
- Cut control on `u∈[0,2)` with reverse `v=2−u`, then Hold(0) on `[0,1)` and Hold(2)
  on `[1,3)`. The ordinary-point preimages are `(1,2)` for 0 and `[0,1]` for 2.
  At u=1 their left, point and right results are 2,2,0. With an identity parent on `[0,2)`
  the preimages become `[0,1)` and `[1,2)`; the join results are 0,2,2.
- Closure holds as a partial forward representation for composable typed edges: concatenate matching clocks
  and evaluate in order, retaining intermediate lookup sides and branches. The admitted set is not
  unconditionally closed under concatenation: even two individually admitted chains can together exceed
  the profile bounds. Forward evaluation may also refuse unsupported edges or an out-of-domain input.
- Exact inverse closure remains unspecified. A single isolating bracket identifies an approximation;
  independently generated isolating brackets can overlap for equal roots or for distinct roots.
  Membership in `[0,√2]` for a bound at the join requires a certified algebraic endpoint and
  equality/order, or a typed refusal. Projected edges also need inverse semantics: for `floor(u)`
  on `[0,2)`, the input set for output 0 is `[0,1)`, not a single root. Give projected preimages
  a distinct query mode or make such edges forward-only in the initial inverse profile.
  These are representation and admission gaps, not forward arithmetic failures.
- A first-plugin author sees the ordinary picture argument. The first temporal author sees the preset
  and selector; a custom port names its profile/cut and reach. Chain traversal, inverse, codecs and
  proof are host concerns. D38-simple-base.md §4 and §8, D36a-soundcraft.md §7 and §9, and
  D36c-anicraft.md § Freeze demands support keeping clocks typed and family sampling private.

## Receipt custody at the pins

Two arithmetic probes choose presentation identity before looking at native adaptation. FC expects row 155
at 160, where suppression of row 155 can yield 100. EC strict expects row 100 at 105, where the nominal
pool asks at 90 and can correctly return row 75 for the *different* native request. Neither observed row
can become the strict receipt by labelling pixels with 160 or 105.

| Hop | FilmCraft desktop H.264 movie | EffectCraft H.264 movie |
|---|---|---|
| Request and source choice | Export owns provider at plugins-filmcraft/crates/engine/src/export_tools.rs:570. Off-time bridge offsets request and skips earlier temporal effects at plugins-filmcraft/crates/render/src/vfx.rs:122 and plugins-filmcraft/crates/render/src/vfx.rs:143. Source choice and reverse nominal adaptation are at plugins-filmcraft/crates/render/src/lib.rs:714 and plugins-filmcraft/crates/render/src/lib.rs:726. Stamp provider, rendition and expected row here as expectation only. | Legacy bridge and off-time self at plugins-effectcraft/crates/effects/src/plugin.rs:660 and plugins-effectcraft/crates/render/src/fx_host.rs:112. Proxy and mapped sample at plugins-effectcraft/crates/render/src/pipeline.rs:1198. Nominal slot and quarter probe at plugins-effectcraft/crates/media/src/pool.rs:1384. These know intent and adaptation, not delivery. |
| Demux, submit and emit | Time conversion at plugins-filmcraft/crates/codecs/src/mp4.rs:486 and edit/presentation order at plugins-filmcraft/crates/codecs/src/mp4.rs:559. GOP submits coding sample PTS at plugins-filmcraft/crates/codecs/src/gop.rs:1084. VideoToolbox uses submitted PTS as callback refcon and ignores callback PTS at plugins-filmcraft/crates/platform/src/videotoolbox.rs:121, plugins-filmcraft/crates/platform/src/videotoolbox.rs:148 and plugins-filmcraft/crates/platform/src/videotoolbox.rs:316. A decoder-correlated unique access-unit token could qualify given an output binding proof. Submitted PTS here is insufficient alone. | Index lookup at plugins-effectcraft/crates/media/src/craft_source.rs:293, then plugins-effectcraft/crates/media/src/craft_source.rs:1971. Packet feed at plugins-effectcraft/crates/media/src/craft_source.rs:2030. Before `push_decoded` fills missing PTS with zero at plugins-effectcraft/crates/media/src/craft_source.rs:2512, capture actual emission, its row and quality via a qualified decoder token. Demux target or packet PTS alone cannot certify reordered output. |
| Native cache and recovery | `store_output` uses emitted PTS at plugins-filmcraft/crates/codecs/src/gop.rs:894; exact hit rebuilds Taken from wanted PTS at plugins-filmcraft/crates/codecs/src/gop.rs:992 and earlier fallback can succeed at plugins-filmcraft/crates/codecs/src/gop.rs:1097. `finished` returns pixels without Taken identity at plugins-filmcraft/crates/codecs/src/gop.rs:781. CPU recovery reselects from target and returns recovered backing at plugins-filmcraft/crates/codecs/src/gop.rs:807. Verify a qualified row on every arm, including warm hits and recovery. | PTS/quality-keyed hit returns just frame at plugins-effectcraft/crates/media/src/craft_source.rs:1985. At plugins-effectcraft/crates/media/src/craft_source.rs:2056 the final exact or stand-in also returns only frame; plugins-effectcraft/crates/media/src/craft_source.rs:2521 stores PTS and pixels without a unique row token. Produced frame PTS can survive here as metadata. Treat conversion and nominal time cache as a different boundary. |
| Media conversion and prefix | plugins-filmcraft/crates/media/src/lib.rs:267 exposes Arc frame or unturned frame; plugins-filmcraft/crates/codecs/src/mp4.rs:591 and plugins-filmcraft/crates/codecs/src/mp4.rs:598 erase the GOP envelope. Colour conversion/blend to Image may omit second contributor at plugins-filmcraft/crates/render/src/lib.rs:744. Bind actual child leases in order through masks, stack and sequence composition. | plugins-effectcraft/crates/media/src/pool.rs:1876 returns Q8 or F32 pixels; LRU at plugins-effectcraft/crates/media/src/pool.rs:1502 returns pixels and file notes. At plugins-effectcraft/crates/render/src/pipeline.rs:1418 the mix cache uses a planned key and can silently renormalize missing inputs. Prefix memo at plugins-effectcraft/crates/render/src/pipeline.rs:1708 returns Buf with file dependencies. Preserve ordered actual parents through all three. |
| Device and retry | plugins-filmcraft/crates/render/src/plan.rs:609 acquires unturned frames and plugins-filmcraft/crates/render/src/plan.rs:683 retries from request time. plugins-filmcraft/crates/gpu/src/lib.rs:639 uses backing address and dimensions, with CPU recovery or transparent substitution at plugins-filmcraft/crates/gpu/src/lib.rs:671–674. The GPU export plan/prepare seam is at plugins-filmcraft/crates/gpu/src/export_renderer.rs:155. Require exact row revalidation and fence ownership. | plugins-effectcraft/crates/gpu/src/upload.rs:49 and plugins-effectcraft/crates/gpu/src/upload.rs:66 key by Arc and conversion, with a live allocation check. Preserve receipt parent and device generation through upload, surface pooling and compositor output. A live Arc proves allocation identity only. |
| Packed or converted final backing | plugins-filmcraft/crates/export/src/pipeline.rs:297–320 accepts RGBA8 on geometry/byte length alone, optionally runs the limiter, or rerenders. The normal path also returns pixel vectors at plugins-filmcraft/crates/export/src/pipeline.rs:288. Bind resulting planes *after* conversion/limiter to checked result, ordinal and consumer. | plugins-effectcraft/crates/export/src/pipeline.rs:889–920 checks packed YUV length; plugins-effectcraft/crates/export/src/pipeline.rs:928 branches to CPU/ordinary rendering on absence. plugins-effectcraft/crates/export/src/encode.rs:386–400 converts or accepts packed planes and then pairs pixels with loop ordinal. Seal the actual result on both branches. |
| Prepare/encode and durable write | plugins-filmcraft/crates/export/src/job.rs:125–142 can prepare by index before batch pending is checked; plugins-filmcraft/crates/export/src/registry.rs:23 has no receipt. At plugins-filmcraft/crates/export/src/job.rs:796 ordinal is rebuilt from loop position; plugins-filmcraft/crates/export/src/job.rs:483 and plugins-filmcraft/crates/export/src/job.rs:777–787 pass queued packets to mux. Match prepared work by checked hand-off and guard the final output set, including early sidecar path at plugins-filmcraft/crates/engine/src/export_tools.rs:565. | plugins-effectcraft/crates/export/src/encode.rs:409–421 prepares first batch, drops input planes after encode; plugins-effectcraft/crates/export/src/encode.rs:483–485, plugins-effectcraft/crates/export/src/encode.rs:518–534 and plugins-effectcraft/crates/export/src/encode.rs:540–543 write normal and drained packets then finish/flush. Carry writer-custody identity through delayed output. Loop index, encoded packet timestamps and successful flush alone cannot certify which planes entered the encoder. |

A writer should consume a one-use typed render hand-off carrying exact ordinal, consumer generation,
authorized snapshot, output layout and plane backing identities, with derived receipt IDs. Define
encoder input acceptance, asynchronous retirement, mux attribution for reordering, and durable output-set
commit as separate checkpoints. Leases survive actual access, while a receipt record survives through
settlement. Writers need not embed this in the media bitstream. Inject a right-sized older row,
ambiguous PTS, resident retry, wrong proxy, post-cache plane swap, same-index prepared-plane swap and
revocation between acceptance and commit independently. D04-contract.md §1, R07-d07-review.md §3–5
and R13a-temporal-review.md § Identity distinguish those boundaries.

## Disposition sample

The table contains 89 data rows, 73 A, 5 C and 11 O. Sampling convention is data rows 3, 6, …, 75,
excluding the header and separator. Reflected means present in the chapter text, not verified in an editor.

| Row | Finding | Chapter check |
|---|---|---|
| 3 | Citation commands | Yes. The chapter’s Identity § PC separates sync, store and writer at plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:49, plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:73 and plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:687. |
| 6 | Owner 02 path | Yes. One request captures complete instance path; E exercises overrides in two instances. |
| 9 | Owner 05 Current | Yes. One request and A make Local(0) match ordinary interpolation. |
| 12 | Owner 08 SourceTime | Yes. F brackets in a long dwell and refuses a gap. |
| 15 | Owner 11 reverse adaptation | Yes. A separates strict, nominal and quarter probe. |
| 18 | Owner 14 still | Partial. Intro and L keep still input, but neither states the receipt/custody path for a bound static backing. |
| 21 | Owner 17 upstream | Partial. One request and A give recursive target-time prefix; key `(path,stop,time)` alone can alias raw/masked or strict/legacy resolved work. Bind the full resolved port tuple or specify that this is just a cycle key. |
| 24 | Owner 20 masked | Yes. Cut text names mask pass and I distinguishes it from raw. |
| 27 | Owner 23 visibility | Yes. TimeMap and G give owning intervals and occurrence/media precedence. |
| 30 | Owner 26 failure precedence | Yes. G refuses authority, gaps, ambiguous rows and decode errors before padding. |
| 33 | Owner 29 replay | Yes. J refuses recursion into ordinary prefix and calls for separate seeded replay. |
| 36 | Owner 32 capture | Yes. One request includes capture, grants, route context and original deadline. |
| 39 | Owner 35 workers | Yes. One request makes borrow immutable and rechecks at each named edge. |
| 42 | Owner 38 retirement | Partial. Identity step 5 includes last reader, fence and writer ack; ownership at prepare-ahead, encoder acceptance and final durable commit is missing. |
| 45 | Owner 41 PC refusal | Yes. L and Identity § PC keep native still apply and no temporal offer. |
| 48 | Attack C | Yes. Fractional coordinate and held parameter tick are separate controls. |
| 51 | Attack F | Yes. Bracket and ordinal cannot cross a hole, even when a later start exists. |
| 54 | Attack I | Yes. Four cuts, requested-time grid and current comparison are stated. Clarify the wrong-clock fixture delta. |
| 57 | Attack L | Yes. No synthetic clock; placed still can have Local prefix. |
| 60 | EC identity trace | Partial. Identity § EC names the correct seams and 105/90 probe; the native warm converted cache and fallback/repack edge need explicit custody checks. |
| 63 | EC1 AE010 | Yes as open. I and the EC patch list name the two-time cut/grid test; adapter work remains. |
| 66 | FC1 PR041 | Yes as open. Activation, A and F-A name the echo, ramp and writer conditions; no route is qualified. |
| 69 | AE037 PR041 | Yes. One request and B refuse processed source-order reads. |
| 72 | Sampling rules | Yes. A/F prove selectors differ; label units for the independent F-B fixture. |
| 75 | Five-frame UHD memory | Yes. Admission derives the schedule with writer backpressure; writer receipt still needs the prior custody condition. |

## Section verdicts and revision 3

| Section | Verdict and deciding change |
|---|---|
| What the author writes | **Accept.** Keep still input, three selectors, immutable presets and explicit anchor authority. Count preset as author-visible once per port. |
| One request | **Revise.** Align D04 Declare and Resolve with fixed offered port profiles. Use complete resolved-input identity for reuse and separate cycle detection. Separate expectation, verified lease and seal. |
| TimeMap amended | **Revise.** Define forward profile bounds and exact inverse endpoint protocol or typed refusal. Add the two-sided hold/reverse/ramp and cut tests above. |
| FilmCraft activation | **Block activation.** Needs one native integral and qualified schema floor across every old-reader, undo, linked carrier, audio and writer path. Shared contract can ship with ramps disabled. |
| Worked cases and six decisions | **Revise.** Label F-B, F-C, F-A and F-F units; name I's wrong clock; give a positive empty-stage and a separate missing-cut control. |
| Identity and native patch list | **Block native offers.** Define one mandatory checked custody type including stills and writer outputs. Qualification needs actual decoder token and end-to-end substitution tests on selected routes. |
| Admission and UHD | **Accept.** Specify repeated shared reads as charged in D04 and lowering, retain a separate transfer ledger, and preserve ticket totals across splits. R10-performance-check.md §1.2 and §5 agree. |
| Beyond pictures | **Revise.** Freeze family-owned sampling and one atomic grouped admission/refusal. Treat sound state, live substitute, phase and exposure as family profiles; withhold linked delivery until its routes are qualified. |
| Records and propagation | **Accept.** Producer dependency closure and consumer map are distinct stamps. Directed correction test fixes frame 61; replay remains an acceptance condition. |
| Disposition | **Revise.** Qualify the four partial sampled dispositions and separate contract wording from editor qualification. |
| Change order and stale conclusions | **Revise.** Land compatible wording across D04, D21, D24 and SDK before enabling profiles. Preserve distinct activation and adoption gates. |

| Open disposition | Blocks shared r3 or can wait |
|---|---|
| EC1 AE010 | Wait. Adapter must prove requested-time peer cuts before offering them. |
| EC2 AE081 | Wait. Frozen expression dependency changes are EC qualification. |
| EC4 AE004 | Wait. Exact anchor capability and grant semantics belong in r3; EC saved-binding reopen and denial tests gate its offer. |
| FC1 PR041 | Wait. Native echo/ramp and writer parity gate FC activation. |
| PC6 | Wait. Temporal PC remains disabled; isolated stored paint is its native qualification. |
| AE042 PR050 | Wait. The qualified field/cadence shape belongs in the picture profile; native interlaced export can be withheld. |
| FC2 | Wait. FC transition implementation and capability testing follow the shared grouped admission rule. |
| Edges, prefixes and cache | **Blocks.** The shared resolver must specify precedence and distinguish port semantics in identity. Native H/K/A proof can follow. |
| Objections | **Blocks.** D04/D21 must define receipt custody and guarded sink parity before r3. Native A1-O2/A2-O1/A2-O2 tests gate the respective routes. |
| R24 change 3 | Wait for native activation and qualification. r3 must still specify preserves-old-meaning and refusal, and name guarded sink obligations under the preceding blocker. |
| D24-O4 | **Blocks.** Define atomic linked admission, independent family clock/handle/shortfall and the single terminal outcome. FC/EC mix, scrub, waveform and export qualification can follow with the linked offer disabled. |

Three required changes before r3:

1. Publish the literal three-selector port contract in D04 Declare and the SDK. Put cuts, stage space, clock,
   sampling, scope and edge on versioned offers. Specify ordinary/strict zero parity per port, exact and bracket
   separation, one ticket ledger, and a single atomic linked outcome with per-endpoint family semantics.
   Fixtures A/F/H/I/Q and F-F distinguish the shortcuts. R03-simplification.md §2.2 and §6 support this surface.
2. Specify the bounded forward chain and its failure codes. Require certified endpoint order/equality for exact
   inverse normalization or refuse that profile, especially through projection. Preserve named extensions,
   sided joins and native compatibility. Add the two preimage fixtures and spell out worked-case units.
3. Make verified input leases and checked writer hand-offs mandatory across conversion, caches, prepare-ahead,
   retries, upload, encode and durable commit. Require result-bound decoder identity before sealing. Gate each
   route with independent substitution and revocation arms. D04-contract.md §1 already requires a guarded
   durable output set; the new hand-off must make that invariant enforceable.
