# P13 · AniCraft AC116 converted under X66 and X67

Round 6 is current. The earlier rounds record the proposals and review hashes at their respective dates.

## Round 6 (P13f)

**13 December 2026 UTC · paper proposal, measured models.** [AC116](anicraft.tsv#L65) is the only changed study row. Both [gate entries](gates-anicraft.tsv) bind `35da3956aac887f6` for RB127 and RB128. [RB109](../RB109-ac-review.md) found two passing faults. Both now fail on fixed inputs in every run, independently of the draw. [RB110](../RB110-ac-review.md) checked the clock arithmetic and two historical draws. All eight original draws remain fixed regressions. The fresh admission rule below removes fault-based filtering.

**Source and workflow.** AniCraft `3466648aa806`. D and E denote `crates/doc/src` and `crates/engine/src`. Scrub a keyed wobbling outline, delete its owner, restore it and export the document. The proposed `vector.effect` slot takes the document-space path after tweening and before flattening at D/eval.rs:1096–1142, `eval_element`. `anim@1` uses D/lib.rs:1298 and D/eval.rs:367–438. The guest needs permission `none`. The host owns history and files. A no-op leaves path P. The runner must see B and the exact saved seed at the real consumer. [Repeatable seeds](../../../compute.md#repeatable-seeds), [placement identity](../../../persistence.md#identity-and-ownership), [adapter](../../../apps/anicraft.md#L287), [RN2 #25](../RN2-runner-contract.md#L121). The pin lacks this slot, `missing:anim.key.write` and `missing:placement.seed.set`. There is no live pass.

### The variation fault

**Measured.** Run case 1 at frame 9 with each integer v alone, in ascending order from 0 through 1,000. Keep P, the forced u64 seed `0x9e3779b97f4a7c61`, tick 264,600,000, step 3, amplitude 8 and R = 10,300 milli-steps/s. Use a fresh cold request each time. Require the complete returned path used by scrub, including off-stage anchors. The verifier recomputes every coordinate. Every pair of these 1,001 streams differs. The smallest maximum coordinate difference among 500,500 contour pairs was **11.154989243 units**, above twice the 0.001-unit tolerance. This distinguishes any substitution of one legal suffix for another at that input.

| Suffix hashed | Stream u32 | Anchor 0 x offset in stage units |
|---|---|---:|
| `1000` | `0x81add1f7` | 2.151078224 |
| `999` | `0x56a20305` | 3.496680260 |
| `000` | `0x539712aa` | −2.065397263 |
| `0` | `0x8d75dfdf` | 2.762986183 |

A three-digit **capacity** has several outcomes. Saturation hashes `999`. Retaining the last three characters hashes `000`. A modulo operation followed by shortest decimal hashes `0`. A formatter may also refuse the call. These are distinct failures. A formatter that always pads to three digits already fails at zero. A minimum field width that expands to four digits at 1,000 does not overflow. The probe's wrap control writes canonical strings through 999 and then `000`. The clamp, wrap and missing-return controls each fail exactly once. Maximum path errors at 1,000 were 14.045169 and 15.226147 units for clamp and wrap. Both maximum errors include the model's binary32 host transform. The table gives exact model offsets before adding P.

**Ablation.** Remove the variation sweep alone. The clamp and wrap pass the earlier fixed model and all nine distinct candidates in the two eight-draw transcripts. Every other new scalar or restored-seed fixture uses v = 0 or 7. All three v draws for each of the nine candidates are below 1,000. A refusal confined to 1,000 therefore also escapes. Separately, I reran RB109's reachability experiment at candidate 6,631,613. The reference passed and the clamp missed the painted frame 21 at logical frame 22 by **22.1643 units**. This diagnostic is outside the scored replay. With the sweep, the pass probability for each of these faults is **0 < 0.05**. No sampling estimate is needed.

### Scalar domains and limits

**Measured unless marked paper.** Use case 1 independently for each change. The variations and the entries below total **55,478 cold scrub requests**. They test the production resolver and vector slot at the consumed display list. They need no raster exports. Reset evaluation state for each request. The runner binds the actual entry digest, bypass P, resolved operands, full return and first use on that attempt. A substitute dispatch, stale return or missing request fails. Record byte-exact SHA-256 over the canonical inputs and verify again on reuse. [RN2 C1–C2](../RN2-runner-contract.md#L27). The counts measure model comparisons. They do not estimate live latency.

| Axis | Domain and fixed checks | What decides |
|---|---|---|
| Variation | All 1,001 integers at frame 9 | Full path as above. Unexercised suffix × seed or route pairs remain uncredited. |
| Boil rate R | All 12,001 integers from 3,000 to 15,000 milli-steps/s at frame 9 plus 24,000 boundary requests | Two requests per adjacent pair, using the construction below. |
| Placement seed | u64. Frame 9 at 0, all 64 powers of two, the case 1 seed and u64::MAX | 67 different streams. Preservation and guest packing have different proofs below. |
| Key positions | K₀ = 0. K₁ = 8…20, gap K₂ − K₁ = 6…12, shift −3…3 including no move. Keep K₂ and length K₂ + 4 unchanged. Shifted K₁ = 5…23. K₂ = 14…32. | 637 settings and 17,199 frames. Compare all frames 0…K₂+3 at each setting. No key collision since the final gap is at least 3. E/cmds_timeline.rs:604–623,710–746. |
| Other resolver inputs | Separate 22-frame sweeps of all six first-span eases, a₀/a₁/a₂ each at 2 and 12 units, each of x translation, y translation and path move at −4, −1, 1 and 4 units, and the 27 walk rates plus 1, 240, 239.001 and 40.96 fps | 55 settings, 1,210 frames. Keep other values at case 1. Amplitudes use a 10⁻⁶-unit grid. Signed sizes use that grid on [1,4] for either sign plus zero at baseline. The four larger bound moves stay separate. The second ease is Linear. |
| Stored stage rate, tick and playback | Binary32 from 1 to 240 fps. Frame 0…35 for geometry, end 1…36. Playhead K₁ − 3, the named moves and the separate past-end request. Barrier m = 1…K₂+2, jump j as defined below. | The guest receives the tick. It never selects a denominator or a presentation frame. Keep the Round 5 clock and APNG constructions below, including both endpoint rates. The alias, untied-pair and presentation exclusions still apply. No arbitrary playback schedule credit. |
| Identity, order and saved value | Element e and seed are u64. Placement p is u32. Owner index i and stack slot j are zero-based in the two-element and one- or two-placement fixtures. Flattened placement index is i+j there. | Exact restoration product and 160-bit test below. Other stack lengths and positions are uncredited. |
| Randomness | Candidate and generator words are u64. Walk order is a permutation of nine classes. | These select requests. The guest cannot read the attempt seed, walk order, history operation, e, p, i or j as additional entropy. Only the saved placement seed feeds the stream. |

**Rate boundary proof.** A single frame can put adjacent R values in the same step. For r = 3,001…15,000 take the least k from 1 through 21 whose stored fps is the nearest binary32 to `((r−0.5) × k)/1000` computed in binary64, inside [1,240], and whose pinned tick gives steps 0 and 1 for r−1 and r. Require both requests. Every boundary worked by k = 2. For r = 3,001 use k = 2, bits `0x40c00831` and ratio 5971/995. For r = 15,000 use k = 1, bits `0x416ffdf4` and ratio 15/1. Minimum separation was **4.547791 units**. A deterministic substitution R → R′ within the domain, independent of tick, must cross the lower boundary of R if R′ < R or the upper one if R′ > R. The step is monotone there. At the lower boundary a decreased value gives 0. At the upper boundary an increased value gives at least 1. To distinguish higher steps from 0 use the finite step check below. This argument covers substitutions in the stated domain only.

**Paper invariant for scalar interiors.** Check the exact loaded reference guest and the resolver at their reviewed digests. In the probe see `main.rs` at `stream_seed`, `guest_on` and `reference_on`. The only seed use is eight little-endian bytes at offsets 0…7 of a single SHA-256 input. The following length and ASCII bytes depend only on v. No seed-dependent branch, conversion, lookup or alternate stream is allowed before hashing. Byte b equals `(seed >> (8b)) & 255` for each b = 0…7. Reassembly by disjoint shifts gives the original value for **all** u64. The downstream code consumes only the verified low stream word, tick, R, anchor index, coordinates and resolved amplitude. In particular, seed zero has the same path. SHA-256 itself is nonlinear. There is no assertion of distinct hashes for every u64.

For fixed stream, step and index, each component is `P + a × h` with constant h in [−1,1). The frame weights for fixed keys and ease are independent of amplitudes. P depends affinely on the signed edits. Inspect that the guest uses the same multiply and add for the full interval and that no hidden input, position test, quantizer or clamp can alter this path. The reference computes in binary64. Real input conversion and stored results must also pass the stated tolerances. Stage fps, K values and eases enter the guest only through resolved operands. Verify these restrictions from the executable and the actual handoff before extending the structural result past the fixed samples. If that evidence is missing, untested interiors, nonlinear substitutions, sub-tolerance errors and untested pairs have no closure. An arbitrary black box can special-case an untested u64. Endpoints alone cannot prove otherwise.

**Finite step check, measured.** k ≤ 2 and fps ≥ 1 bound the in-range substituted step by 30. With the case 1 stream, take the maximum of `2 × |h(j,2n+b) − h(j,b)|` over j = 0…59 and b = 0,1 for each n = 1…30. The minimum of those 30 maxima is **3.410843372 units**. The tested amplitudes are at least 2. Thus an increase across the upper boundary cannot hide behind a different positive step with the same path.

### Restore a deleted placement

**Source.** A native `ElementId` wraps u64. `Document::alloc_id` takes at least 1 and saturates on increment. The initial layer already consumes an ID (D/lib.rs:584,2134–2146). The file scan includes element IDs and updates the high-water mark (D/lib.rs:2226–2244,2323). Use prepared records for zero and maximum IDs. They do not imply that a new document's allocator produces those IDs. No further allocation is needed in this history trial. A silent remap, inability to exercise such a record or an unavailable proposed format blocks that cell. Keep the earlier ordinary fixture with real allocated IDs and no seed override. D(e,p) for new placements remains a proposal under owner question 14. Preservation on restore is unconditional.

**Fixture, paper.** Load each cell as its own native document on one drawing-object layer (ID 5), one key, frame 0. Use case 1's C and transform. Target E has constant amplitude 8. Use the complete product below. The comparison records position in the layer separately from position in the effect stack and durable ID. The one other element stays present and has a single Boiler. Its shape is translated by (+12,+6) stage units. Select E alone.

| Field | Values |
|---|---|
| Owner e | 0, 1, 2, 3, 4,294,967,299 and 2⁶⁴−1 |
| Persistent placement p | 0, 1, 2, 2,147,483,649 and 2³²−1 |
| Index i of E in the layer | 0 or 1. The survivor has e = 4 and p = 9. |
| (Stack length, target slot j) | (1,0), (2,0), (2,1). The extra effect on E has p = 7. |
| Target saved seed | D(e,p), 0, `0x9e3779b97f4a7c61`, 2⁶⁴−1 |
| Other effects | Amplitude 2, variation 0, D for their respective IDs. Keep both the survivor and any extra effect unchanged when E is present. |

D is the first eight SHA-256 bytes read little-endian over `LE32(21) || ASCII("anicraft.placement.v1") || LE64(e) || LE32(p)`. An override is stored once before the sequence. Use exact ordered records in the native read, snapshot, restore and guest handoff. Bind every stage's output as the next stage's actual input. Two additive offsets can commute, so the final outline alone cannot establish order. Check bypass geometry and first delivery at each state. The extra slot disappears with E. The survivor must stay intact, including its saved seed and contour.

**Measured.** The product gives 6 × 5 × 2 × 3 × 4 = **720 fixtures**. The four history actions give 2,880 first deliveries, including 1,440 restorations. For each restoration the model also serialized and read back the ordered tuples. This uses a 20-byte model tuple and separate structure and settings, without assuming that the proposed native file uses this encoding. For fresh-process adoption use the four named cells in case 21, branching separately at each restored state. That is eight proposed real save/reopen trials beyond the ordinary test. Demand writer drain and close, independent field reads through EOF and the same frozen bytes installed with empty state, recovery and cache. No new override. E/cmds_file.rs:302–303,344–350 and [RN2](../RN2-runner-contract.md#L39).

| e = 3 at Undo, v = 7 | Saved seed | D(e,j) on restore | Absolute anchor 0 x error in units |
|---|---|---|---:|
| p = 0, slot 0 | `0x3aac1d5c9619888b` | `0x3aac1d5c9619888b` | 0 |
| p = 1, slot 0 | `0x144b15a70c4c7200` | `0x3aac1d5c9619888b` | 6.970431328 |
| p = 0, slot 0, forced | `0x9e3779b97f4a7c61` | `0x3aac1d5c9619888b` | 4.051006317 |
| p = 2, slot 1 | `0x238a04e5ff4c1031` | `0x144b15a70c4c7200` | 13.188652039 |

| Rule applied only when restoring the absent target | Rejected restorations out of 1,440 |
|---|---:|
| Preserve bytes | 0 |
| Recompute D(e,j) | 1,368 |
| Recompute D(e,i) | 1,368 |
| Recompute D(e,i+j) | 1,368 |
| Recompute D(e,p) even after a forced seed | 1,080 |
| Treat zero as missing and derive D(e,p) | 360 |
| Recompute D(e,j) only at a nonzero slot | 456 |
| Recompute D(e,j) only at maximum e and p | 48 |

For each wrong record the maximum absolute coordinate error over all intermediate contours exceeded twice tolerance. The smallest such maximum was **12.588802 units**. Exact record equality independently detects any changed field, even if a hash collides or a later stage masks the error.

**Bit transfer invariant.** In a separate one-owner, one-placement fixture remove both controls. Use the all-zero vector and each of the 160 vectors with one bit set in `LE64(e) || LE32(p) || LE64(seed)`. These 161 fixtures add 644 first deliveries. For a fixed affine bit transfer over GF(2), the zero vector determines the constant. Each basis vector then determines a column of its matrix. Exact agreement on all 161 implies identity on all 160-bit tuples for such a transfer in this layout. Check the implementation for a fixed copy, mask, shift, permutation, XOR or constant map before making that inference. A nonlinear restore or branch on a specific ID is covered only where exercised. The guest never reconstructs a seed from a slot or owner. The host must preserve the record even when its seed equals zero.

**Ablations and probability.** Drop all new restored-seed fixtures. With document-local p = 0 in the sole slot the earlier ordinary test accepts D(e,0). All other surviving placements avoid this absent-owner trigger. Removing only the 720-cell product also lets a slot-1-only recomputation pass. Removing only the basis lets a restore that copies owner bit 38 onto bit 37 pass the product, since those two bits agree for every listed e. It fails four basis restorations. Keeping all fixtures gives **zero probability of passing** for RB109's index-based restore and the listed alternatives, independently of the eight draws. Counts of bad cells are diagnostic. Every cell is required.

### X71

**Source and paper.** Deselect everything except E and call `edit.delete` (E/cmds_draw.rs:944–959). The selection and document are part of the snapshot. `restore` clears the logical display-list cache (E/lib.rs:1123–1137). Establish baseline v = 0 and compare, then record the v = 7 edit and deletion as two distinct entries. Compare each before any history action. Let H be the baseline history position. Keep the history entries resident and finish open gestures. On a normal unmodified History click the panel assigns the target, including zero for the opened document, and calls `Session::travel_to` once (`src/panels.rs:776–795,832–837`, E/lib.rs:1181–1196). The command registry also exposes individual Undo and Redo (E/cmds_file.rs:123–124, E/lib.rs:1153–1178).

| Action in order | Position | First scrub result |
|---|---:|---|
| `edit.undo` | H+1 | Original E and ordered attachments, target v = 7 |
| `edit.redo` | H+2 | E absent, no E dispatch or E contribution |
| One panel click back, returned steps = 2 | H | Original E and ordered attachments, target v = 0 |
| One panel click forward, returned steps = 2 | H+2 | E absent, no E dispatch or E contribution |

Arm before the action. Inspect every native transition inside each call and the first resulting delivery, including any premature intermediate result. A pair of standalone commands cannot substitute for the panel. For the original nine classes keep the Round 5 fixed candidate 6479 and the complete 9 × 4 × 4 product of classes, actions and routes. The four routes are scrub, SVG sequence, PNG sequence and APNG. The minimum full-contour separation remains **0.635950 units** in the 144 comparisons. A writer can begin at frame 0, where an fps change leaves tick zero. Require the actual restored origin at first use and inspect the whole sequence, including the discriminating frame. The probe compares the discriminating frame under four route labels. It cannot establish real writer origin.

**Pair scope.** Every identity cell crosses all four operations at first scrub use. All level pairs in the 720-cell product occur. Length and j form one legal layout axis. The K₁ × gap × shift × frame product includes every legal frame for each length. The nine baseline/walk classes keep the six unmasked states below, all four assignments for each of 36 pairs, confirmed on the nine distinct candidate fixtures (54 model states). Rate boundaries test both adjacent levels at one shared tick. No full v × R, seed × suffix, restoration × writer, arbitrary stage-rate × frame, history distance beyond two, or other untested pair is claimed. No closure for three-way conditions outside tested products. Playhead-only navigation has no separate Undo entry, copy history is outside the duplicate check and reorder still needs `missing:placement.reorder`. FrameCache, worker and texture reuse, unforced export caches, playback before its observable, tile and conversion exclusions remain as in Round 5. Only a forced and observed scrub display-list hit earns warm cache credit.

### Replay the eight admitted draws

**Amended X70.** Freeze the entire fault catalogue as separate controls. Do not redraw because a candidate fails to expose a particular mutant. The former sensitivity filter would discard 8843 because whole-frame hold differs by only 0.00001217 units on its baseline. The current schedule admits it. The earlier 30476 remains in the fixed Round 5 transcript. Keep the old candidate counts only for that historical generator. The current transcript has seven shared candidates and one additional candidate. Rechecking the 64 seed flips, low word, high word and binary64 round trip after selection gave 603 visible separations over all nine distinct baselines.

**Oracle for replay.** Start at (−80,−40) and take 20 right, 10 down, 20 left and 10 up steps of 8 units in local coordinates, positive y down. List the starting point of each step once. Scale x by 1.25 and y by 0.8, rotate by 10 degrees using (cx−sy,sx+cy) with c and s the cosine and sine, then add (80,60). Add the key-0 translation multiplied by w = max(0,1−k/K₁), and for the 11 original points on x = 80 add w times the path delta to stage x. This gives P. Key moves change K₁ and keep K₂ fixed. For each span interpolate a = aᵢ + (aᵢ₊₁−aᵢ) × ease((k−Kᵢ)/(Kᵢ₊₁−Kᵢ)), with the drawn ease only on the first span. Hold a₂ from K₂. For the stage rate use the pinned denominator loop in “Generate the clock and APNG plates” below. Tick is round-half-even of 705600000 × k × q / p once. Step n is floor(tick × R / 705600000000). Add amplitude times the pair of hash multipliers in step 5 to each P. No path rounding in this reference.

**Measured.** This is the complete deterministic reproduction used for the Round 6 witness, separate from fresh live seed draws. All integers below are unsigned unless marked otherwise. Floating draw arithmetic is binary64, with no fused multiply-add. Decode the fps list to nearest binary32. Candidate seed c starts at 1,213 and increases by 1 after **every** candidate, whether admitted or rejected. The printed count resets to zero after each admission. For the eight live draws take each candidate from eight independent random bytes interpreted as a little-endian u64. Use fresh bytes after a rejection. Keep fixed controls outside admission. The known eight values below are fixed regression controls and can also be replayed directly without resampling.

1. Start the 64-bit counter at `c × 0x2545f4914f6cdd1d` modulo 2⁶⁴. For each word increment the counter by 1 modulo 2⁶⁴. Set z to that counter plus `0x9e3779b97f4a7c15`. Replace z by `(z xor (z >> 30)) × 0xbf58476d1ce4e5b9`, then by `(z xor (z >> 27)) × 0x94d049bb133111eb`, with wrapping arithmetic each time. The word is `z xor (z >> 31)`. Each bounded choice of size n consumes a word and takes its remainder mod n. A real range [lo,hi] consumes a word and gives `lo + (hi-lo) × ((word >> 11) / 2⁵³)`. A rounded micro-unit value is `round(x × 10⁶)/10⁶` with ties away from zero. Amplitude is one range draw on [2,12] rounded this way. Signed size consumes a sign word (low bit zero means negative), then a [1,4] real draw, then rounds the signed result to micro-units. Rate is `3000 + below(12001)`. Variation is `below(1001)`.
2. Read draws in the following order. K₁ = `8 + below(13)`, K₂ = `K₁ + 6 + below(7)`, amplitudes a₀/a₁/a₂, baseline fps, rate and variation. The ordered baseline fps pool is `[13,17,19,22,23,26,29,31,34,37,38,41,43,44,46,47,52,53,58,59,29.97,23.976,59.94]`. The edit pool is that sequence followed by `[24,25,30,60]`. Baseline ease is Linear and baseline translation and path move are zero. Baseline playhead is K₁ − 3.
3. Draw walk a₀, walk a₁, third a₀, third a₁. Next draw walk then third for each class in the following order. K₁ delta from `[-2,-1,1,2,3]`, ease from `[Linear,QuadIn,QuadOut,CubicIn,CubicOut,QuadInOut]`, rate, variation, K₀ translation (x then y per pair), fps, K₀ path delta. For the K₁ delta, ease, rate, variation and fps, redraw within that class until the value differs from the baseline and, for the third value, from the walk value. Amplitude and signed-size draws have no within-class reroll in the replay generator. The tests below catch any indistinguishable value in its tested transition.
4. Shuffle class indices `[0,1,2,3,4,5,6,7,8]` with Fisher–Yates, swapping i with `below(i+1)` from i = 8 down through 1. The class index order is a₀, a₁, K₁ move, ease, rate, variation, K₀ translation, fps, K₀ path. Length is K₂ + 4, barrier m is `1 + below(length - 2)`, and the next full word is the placement seed.
5. Use the contour, clock and interpolation defined above. For the stream, hash the little-endian u64 seed, little-endian u32 length of ASCII `boiler.v1.<v in decimal>`, then the ASCII bytes, and take the first four SHA-256 bytes as little-endian u32. In wrapping u32 arithmetic `mix32` applies XOR-right 16, multiply `0x7feb352d`, XOR-right 15, multiply `0x846ca68b`, XOR-right 16. For each axis use `2 × ((mix32(mix32(stream xor j) xor y) >> 8)/2²⁴) − 1`, with y = 2n for x and 2n+1 for y. This is the offset multiplier at anchor j. The replay oracle uses binary64 at the contour and easing stages. QuadIn and CubicIn are t² and t³, Out is `1 − In(1 − t)`, and QuadInOut is `In(2t)/2` below ½ and `1 − In(2−2t)/2` otherwise. Difference is the maximum absolute x or y difference across corresponding anchors, then frames as applicable. “Visible” in admission means > 0.002 units and ≥ 0.5 units. It is the model's geometry test, with no claim about actual raster coverage.

Apply the replay admission steps below in order. Reject the whole candidate on the first failed condition. Fixed clock, APNG, identity and history controls score separately.

1. Require a fractional baseline tick period. For baseline, walk and third fps crossed with baseline, walk and third rate, require the fractional part of rounded-tick step time at each frame 1 to length − 1 to be at least 10⁻⁶ from an integer. Check that the seed high word is nonzero and its f64 round trip loses precision.
2. Require one baseline amplitude in [8,12] to be at least 0.0025 units from the half grid and 0.003 from the 0.01 grid, and both neighboring key differences to be at least 3 units. For the positive normal half grid use spacing `2^(floor(log₂(a))−10)` and round to that spacing. Check a boil step change after K₂.
3. Check the adjacent scrub and playback requests. Require visibility on each adjacent scrub path pair `[k*,k*+1,k*,k*+2,k*,K₁−1,K₁,K₁−1,K₁+1,K₁−1,0,K₂,length−1]`, where k* = K₁ − 3. Require the first frame j at or after k* + 2 with a different boil step from k* + 1. Require visibility between its oracle and the frame-j amplitude/contour with the time from k* + 1. For the time-shifted alternative compute the transform, path, weight, tween fraction and ease in binary32, promote to binary64 for amplitude interpolation and offsets, and compare with the binary64 reference. Then require visibility from frame m − 1 to m.
4. Check each legacy fixed step for visibility, both x-side extrema and geometric bands as applicable. The order is K₁ deltas `[+1,−1,+2,−2,+3,−3]`, then for each same delta one x translation, one y translation and one right-side path move. Then check the four key-0 positions (64.037517,60), (95.962483,60), (80,48.878666), (80,71.121334), the fps list `[1,24,25,30,60,240,29.97,23.976,59.94,239.001]` excluding the baseline fps, rate 3,000 then 15,000, and a₁ = 2 then 12. For each of 111111000, 111000111, 100110110, 010101101 and 001011011 in order (leftmost is class 0, 1 uses the walk value), check the 24 geometric steps in the same order, holding the stepped class at baseline before each step.
5. Visit the 512 binary masks from 0 to 511, bit 0 for a₀. For each mask check both x-side extrema in every frame and visibility of its edge to each mask that adds one walk class, in ascending class index. The extrema check is an anchor below −0.001 units and one above 160.001 units. Check bands for every edge that moves K₁, translation or path. Bands are `floor(x/8)` and `floor(y/8)` of each old or new input anchor whose path moved by > 10⁻¹² units on either axis. Each such band must contain a corresponding comparison with > 0.002 units of oracle change on some frame, allowing either the old or new position.
6. Undo the last walk class in the full drawn order and put in its third value. Require visibility against the Undo and full-walk states and check bands of the Undo-to-third change. Then restore the pre-walk values in reverse drawn order. Require visibility and bands at each restoration and an exact return to baseline. The printed minimum is the smallest maximum coordinate change among the visibility comparisons in steps 3–6, in stage units.

The first state of the six-state check is the all-zero baseline. The other five use the unmasked words in step 4. Record the actual full input hashes in any live attempt. The paper transcript gives every drawn value and derived timing value. It contains no purported capture hashes. Replay directly from these values or regenerate from 1,213. Frame ranges are half open. SHA-256 of these 80 lines including the final newline is `d481a37a03f68ba2e89ff3a8dfe075ab9e59cc5846e0f8791d1a314d34b16db6`.

```text
draw seed 6479 (admitted after 5267 tries), smallest admitted change 0.538533 units
  placement seed 0x6137c3e96be89f75, K0 0, K1 8, K2 14, frames 0..18, barrier frame 4
  amplitudes a0 8.175198 a1 3.821271 a2 10.356191, ease K0->K1 Linear, rate 6700 /1000 per s, variation 402
  fps 22 -> ratio 22/1, ticks per frame 705600000/22
  ticks 0,32072727,64145455,96218182,128290909,160363636,192436364,224509091,256581818,288654545,320727273,352800000,384872727,416945455,449018182,481090909,513163636,545236364
  boil steps 0,0,0,0,1,1,1,2,2,2,3,3,3,3,4,4,4,5
  stream seed 0xbe1233f0
  walk order ["translate-k0", "ease", "path-k0", "variation", "rate", "a1", "k1-move", "a0", "fps"]
  walk values [A0(9.629594), A1(5.434591), Move(1), Ease(QuadIn), Rate(4130), Var(718), Translate(2.784704, 3.633932), Fps(37.0), Path(2.700971)]
  third values [A0(4.32065), A1(10.764536), Move(3), Ease(CubicIn), Rate(12106), Var(415), Translate(-1.265071, 1.112421), Fps(38.0), Path(-3.406166)]
draw seed 8843 (admitted after 2364 tries), smallest admitted change 0.530080 units
  placement seed 0xd8a5a6ac67f34fd9, K0 0, K1 9, K2 17, frames 0..21, barrier frame 11
  amplitudes a0 3.356902 a1 10.355321 a2 2.996406, ease K0->K1 Linear, rate 5955 /1000 per s, variation 553
  fps 52 -> ratio 52/1, ticks per frame 705600000/52
  ticks 0,13569231,27138462,40707692,54276923,67846154,81415385,94984615,108553846,122123077,135692308,149261538,162830769,176400000,189969231,203538462,217107692,230676923,244246154,257815385,271384615
  boil steps 0,0,0,0,0,0,0,0,0,1,1,1,1,1,1,1,1,1,2,2,2
  stream seed 0x66908a16
  walk order ["k1-move", "translate-k0", "rate", "path-k0", "a0", "ease", "variation", "a1", "fps"]
  walk values [A0(2.5326), A1(7.803537), Move(-1), Ease(QuadInOut), Rate(3055), Var(388), Translate(-2.25522, 2.59315), Fps(34.0), Path(1.443808)]
  third values [A0(10.867777), A1(6.088988), Move(1), Ease(QuadOut), Rate(12132), Var(74), Translate(3.606244, 3.987795), Fps(46.0), Path(-2.695714)]
draw seed 19638 (admitted after 10795 tries), smallest admitted change 0.677854 units
  placement seed 0xd99c5cd105ef63a6, K0 0, K1 12, K2 19, frames 0..23, barrier frame 18
  amplitudes a0 9.496565 a1 3.671455 a2 11.35823, ease K0->K1 Linear, rate 12055 /1000 per s, variation 45
  fps 23 -> ratio 23/1, ticks per frame 705600000/23
  ticks 0,30678261,61356522,92034783,122713043,153391304,184069565,214747826,245426087,276104348,306782609,337460870,368139130,398817391,429495652,460173913,490852174,521530435,552208696,582886957,613565217,644243478,674921739
  boil steps 0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,11,11
  stream seed 0x1fb03458
  walk order ["ease", "path-k0", "a0", "rate", "translate-k0", "fps", "a1", "variation", "k1-move"]
  walk values [A0(11.69436), A1(5.741889), Move(3), Ease(CubicOut), Rate(7395), Var(316), Translate(-3.246916, -1.87884), Fps(13.0), Path(3.852854)]
  third values [A0(6.766309), A1(6.359671), Move(-2), Ease(QuadIn), Rate(7924), Var(198), Translate(-3.540318, -2.193202), Fps(59.0), Path(-1.67852)]
draw seed 21534 (admitted after 1896 tries), smallest admitted change 0.542257 units
  placement seed 0xed5491eb493466e1, K0 0, K1 10, K2 22, frames 0..26, barrier frame 4
  amplitudes a0 11.844103 a1 3.092767 a2 8.346963, ease K0->K1 Linear, rate 14575 /1000 per s, variation 587
  fps 23 -> ratio 23/1, ticks per frame 705600000/23
  ticks 0,30678261,61356522,92034783,122713043,153391304,184069565,214747826,245426087,276104348,306782609,337460870,368139130,398817391,429495652,460173913,490852174,521530435,552208696,582886957,613565217,644243478,674921739,705600000,736278261,766956522
  boil steps 0,0,1,1,2,3,3,4,5,5,6,6,7,8,8,9,10,10,11,12,12,13,13,14,15,15
  stream seed 0x2d57257d
  walk order ["translate-k0", "a1", "fps", "rate", "variation", "ease", "k1-move", "a0", "path-k0"]
  walk values [A0(10.897959), A1(5.262513), Move(-1), Ease(QuadIn), Rate(3099), Var(448), Translate(-2.905524, -1.113462), Fps(31.0), Path(-1.489542)]
  third values [A0(6.344138), A1(11.676586), Move(3), Ease(QuadInOut), Rate(14952), Var(630), Translate(-2.040038, -1.39574), Fps(46.0), Path(-2.082584)]
draw seed 22086 (admitted after 552 tries), smallest admitted change 0.542513 units
  placement seed 0xe93d91a0f21d5d13, K0 0, K1 9, K2 17, frames 0..21, barrier frame 17
  amplitudes a0 4.510962 a1 9.393755 a2 2.001594, ease K0->K1 Linear, rate 8007 /1000 per s, variation 585
  fps 26 -> ratio 26/1, ticks per frame 705600000/26
  ticks 0,27138462,54276923,81415385,108553846,135692308,162830769,189969231,217107692,244246154,271384615,298523077,325661538,352800000,379938462,407076923,434215385,461353846,488492308,515630769,542769231
  boil steps 0,0,0,0,1,1,1,2,2,2,3,3,3,4,4,4,4,5,5,5,6
  stream seed 0x658b905c
  walk order ["variation", "translate-k0", "rate", "a1", "ease", "path-k0", "a0", "fps", "k1-move"]
  walk values [A0(5.235073), A1(10.063087), Move(-1), Ease(CubicIn), Rate(5312), Var(677), Translate(1.336357, -1.08755), Fps(52.0), Path(-1.363553)]
  third values [A0(6.297098), A1(4.943945), Move(1), Ease(QuadInOut), Rate(14779), Var(460), Translate(1.573814, 3.036302), Fps(13.0), Path(3.88776)]
draw seed 25997 (admitted after 3911 tries), smallest admitted change 0.564506 units
  placement seed 0x0e79b180ded06372, K0 0, K1 8, K2 20, frames 0..24, barrier frame 18
  amplitudes a0 10.963828 a1 2.564942 a2 11.813781, ease K0->K1 Linear, rate 3793 /1000 per s, variation 85
  fps 29 -> ratio 29/1, ticks per frame 705600000/29
  ticks 0,24331034,48662069,72993103,97324138,121655172,145986207,170317241,194648276,218979310,243310345,267641379,291972414,316303448,340634483,364965517,389296552,413627586,437958621,462289655,486620690,510951724,535282759,559613793
  boil steps 0,0,0,0,0,0,0,0,1,1,1,1,1,1,1,1,2,2,2,2,2,2,2,3
  stream seed 0x37a554b3
  walk order ["a0", "path-k0", "translate-k0", "k1-move", "fps", "rate", "ease", "variation", "a1"]
  walk values [A0(8.950888), A1(3.819075), Move(-1), Ease(QuadOut), Rate(8434), Var(885), Translate(-2.837367, -2.538112), Fps(31.0), Path(-1.138712)]
  third values [A0(2.612964), A1(9.034914), Move(2), Ease(CubicOut), Rate(12201), Var(817), Translate(2.393083, -1.800346), Fps(60.0), Path(2.643567)]
draw seed 26979 (admitted after 982 tries), smallest admitted change 0.517954 units
  placement seed 0x95063bb7d4a23fd0, K0 0, K1 16, K2 23, frames 0..27, barrier frame 20
  amplitudes a0 11.213551 a1 2.839688 a2 10.132579, ease K0->K1 Linear, rate 13701 /1000 per s, variation 665
  fps 34 -> ratio 34/1, ticks per frame 705600000/34
  ticks 0,20752941,41505882,62258824,83011765,103764706,124517647,145270588,166023529,186776471,207529412,228282353,249035294,269788235,290541176,311294118,332047059,352800000,373552941,394305882,415058824,435811765,456564706,477317647,498070588,518823529,539576471
  boil steps 0,0,0,1,1,2,2,2,3,3,4,4,4,5,5,6,6,6,7,7,8,8,8,9,9,10,10
  stream seed 0x040e32f0
  walk order ["k1-move", "variation", "ease", "rate", "translate-k0", "a0", "a1", "fps", "path-k0"]
  walk values [A0(7.148367), A1(3.860866), Move(-2), Ease(CubicIn), Rate(6484), Var(405), Translate(1.530975, -3.318927), Fps(22.0), Path(-1.28973)]
  third values [A0(5.650295), A1(9.173596), Move(2), Ease(QuadOut), Rate(10001), Var(713), Translate(-2.774856, -2.582391), Fps(38.0), Path(1.892513)]
draw seed 30272 (admitted after 3293 tries), smallest admitted change 0.637620 units
  placement seed 0xfbced603945422fe, K0 0, K1 13, K2 22, frames 0..26, barrier frame 7
  amplitudes a0 8.596316 a1 2.639356 a2 11.831794, ease K0->K1 Linear, rate 12603 /1000 per s, variation 875
  fps 17 -> ratio 17/1, ticks per frame 705600000/17
  ticks 0,41505882,83011765,124517647,166023529,207529412,249035294,290541176,332047059,373552941,415058824,456564706,498070588,539576471,581082353,622588235,664094118,705600000,747105882,788611765,830117647,871623529,913129412,954635294,996141176,1037647059
  boil steps 0,0,1,2,2,3,4,5,5,6,7,8,8,9,10,11,11,12,13,14,14,15,16,17,17,18
  stream seed 0xbf8fbfab
  walk order ["fps", "rate", "ease", "path-k0", "translate-k0", "a1", "k1-move", "variation", "a0"]
  walk values [A0(10.482859), A1(3.478471), Move(-2), Ease(QuadIn), Rate(11834), Var(412), Translate(3.073966, -3.739129), Fps(34.0), Path(-3.210604)]
  third values [A0(4.680689), A1(2.386512), Move(3), Ease(QuadOut), Rate(13864), Var(45), Translate(1.934596, 1.990479), Fps(13.0), Path(1.695813)]
```

### Retained checks and ablations

**Measured.** `fixed`, `witness`, `all` and `round5` reproduced the four P13e files byte for byte. The historical transcript SHA-256 remains `0ac310cf06df895da8eb9c94eefe5cf7bb1f582cb1c540c1c455ce868c6ca6f2`. The two streams checked by RB110 remain `0xbe1233f0` and `0x1fb03458` for candidates 6479 and 19638. The current and historical suites each pass the reference and reject all 47 earlier alternatives across fixed and drawn controls. Only the first reported grid failure frame for the small-offset flush changes between `all` and `all6` (10 to 14). Both reject it at case 1. These are fixed regression results. They do not estimate detection probabilities for arbitrary fresh draws.

- **Clock.** Retain 4,133 ratios, 40,262 ties through 36, 39,716 renderable and 7,615 last-index parity representatives, generated exactly as in Round 5 below. Cached binary64 period fails 26, half up 3,815, half down 3,800, half even only at 40.96 then up 3,814 and half even through frame 33 then up 1,269. At bits `430178a5`, frame 11 is 59,948,438 ticks against 59,948,437 cached. At `43124925` and `42c04934`, frame 35 remains 168,820,312 and 256,867,188 ticks. The 40.96 fps contour ties and all 13 APNG end rows below remain fixed. Pinned half up passes the two delay layouts. Half even fails five ends and half down all 13. At `430f2ab9` the ratio is 66000/461 and end 33 is 231 ms. The nearest encoding to the ratio gives 47961/335.
- **Identity and history.** The old reallocation, duplicate-ID alias, renumbered original and four stale-first controls still fail. The clock-use, APNG, owner and history ablations in Round 5 reran unchanged. Their old rate ablations use the original 31 rates. They make no claim about an enlarged rate set.
- **Other scalar controls.** Without the adjacent pairs, changing only 14,999 to 15,000 leaves case 1 frame 9 at step 5 for both. The boundary at 15,000 changes the contour by 4.547794 units. Without the K sweep an effective K₁ of 22 for (23,32) escapes. It changes frame 22 by 0.347021 units. With the endpoint sweeps, substituting 11 for a₂ = 12 at frame 18 or +3 for x translation +4 at frame 0 changes B by 0.999037 or 1.000012 units. Without those sweeps the two replays lack those inputs. Treating seed 1 as zero at case 1 frame 9 changes B by 15.427204 units. A fault confined to that step and seed escapes without the frame-9 seed sweep, since the restored bit fixture uses frame 0. These are witness-specific comparisons. Inputs used by other fixtures do not count as full products.

I also recomputed the five envelope rows **inside** the Round 5 search bounds using the pinned denominator loop. RB109 independently checked outside those bounds. Hexadecimal endpoints are inclusive. First and last do not imply a continuous interval.

| Ratio | Search bounds | First and last match | Matches | Fallback only |
|---|---|---|---:|---:|
| 11264/87 | 43017893–430178b7 | 4301789d–430178a7 | 11 | 0 |
| 66000/461 | 430f2aaf–430f2ad6 | 430f2ab9–430f2ab9 | 1 | 0 |
| 1024/25 | 4223d686–4223d78f | 4223d700–4223d714 | 21 | 0 |
| 64512/671 | 42c04926–42c0495b | 42c04934–42c04934 | 1 | 0 |
| 1001/1000 | 3f801059–3f803130 | 3f801063–3f803118 | 4,225 | 4,217 |

### Model and validator

**Measured.** In `~/.cache/p13f-1213/` I used the following commands. The probe needs no dependencies. The transcript and generator support independent replay without the cache. I separately regenerated all eight sets of printed inputs, orders, ratios, ticks, steps and stream words with an adaptation of the Round 5 transcription (`verify.py`, SHA-256 `ec46b646865edfe80914c5d7db238e3c648d38bc86d27679d5735c45146f4b2a`). That second pass did not test admission. `round6` prints admitted draws to stdout and ablation diagnostics to stderr. `witness` and `all` use the archived admission rule only to reproduce the historical run.

```sh
export TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target"
cargo build --manifest-path probe/Cargo.toml --release --offline -j 3
for mode in scalars restore round5 fixed witness round6 all all6
do
    target/release/p13dprobe "$mode"
done
rustc --edition 2024 rates.rs -o rates
./rates
```

| File | SHA-256 |
|---|---|
| `probe/src/main.rs` | `b8bd161efc15df87257a922ed92cb08b56e919a6d016e29c398db1b3a8ed6b75` |
| `probe/src/pinned.rs` | `21b205db06fcbc3ce2271bb75039e2e914b9f073abb1659ac51ae9688d2f4cec` |
| `probe/src/restore.rs` | `289b6f683587ee51d8e366f7d4821d4a27fb2437630d05b3837db9784696a1fc` |
| `probe/src/round5.rs` | `92ad7f49211f6d4444061cf3900d4b10082a132bcbe8ac8583524a8750584b67` |
| `probe/src/round6.rs` | `0ccfb1c5c390f1ea585f5e16f6155e513ee9cb153d61202d1e559d2181093a4d` |
| `probe/src/scalars.rs` | `5d5f129c434ddd229a87e8094d1ab993fb0853ec83e6970b0886a10585615617` |
| `rates.rs` | `26ef58467ad44877ceb1c90ffca3e242496f60e39fde29fc801b185d6fabbbe6` |
| `round5.final` | `b2e2d15d381501b69aa0fc3e864afe74abd864fb90e20744991b8bb426ad3c07` |
| `all.final` | `8a4b3b4def2c3d061d5bb52324587fea0c675354cde0b89657b5ee4ae778a93d` |
| `all6.final` | `6508f3baea59e89042baa16c7a3896f2a562541e2b25ffab8e6e7432b0b9ddee` |
| `scalars.final` | `fe089929dd575492a411cbdc286fd8a7984016e7502e227021b6b0d6bf412f74` |
| `restore.final` | `eba2eba77657ca5f87dc2b08d0d2a94bff46d9e3dbd01a193404ed78c891a56f` |

I compared the candidate against the installed join. All 101 lines have 12 columns. Only line 65 differs. From plugins-home I ran `tools/xtask/target/debug/xtask joins docs` with the installed set and with the scratch `~/.cache/p13f-1213/plan/joins` after copying both joins and gates and installing only the proposed pair there. Both succeeded. Only AniCraft missing operations (51 → 55), AC-03 (74 → 75) and AC-25 (11 → 12) changed in the count report. `seams <copy>/joins ..` returned **780 verified**.

The current validator requires roles (`tools/xtask/src/joins.rs:682–720`). The manifest assigns correctness to RB127 and recomputation to RB128 following the previous pair. `joins docs --gates anicraft <copy>/joins` rejected the absent reviews, passed with two temporary files each containing only `Verdict AC116: accept 35da3956aac887f6` and rejected the prior hash in either file separately. Both stand-ins were removed. No review acceptance is asserted.

**Unverified.** No live app, loaded guest, native fixture adoption, true history action, renderer, encoder, reimport, trusted capture or runner ran. The model uses shared hash primitives and simulated native fields. Reorder, placement policy, executable uniformity, real first deliveries, producer and conversion custody, and both independent reviews remain open. Neither the installed joins nor delivery grades change.

## Round 5 (P13e)

**13 December 2026, UTC.** This proposal changes only AC116 in the full [study TSV](anicraft.tsv). Both [gate entries](gates-anicraft.tsv) name RB109 and RB110 for hash `95dca5d03e4b446a`. [RB81](../RB81-ac-review.md) found a wrong tick, reachable APNG ties and an unavailable placement move. [RB82](../RB82-ac-review.md) independently reproduced the earlier figures. The model passes the inherited eight draws and rejects the new clock, APNG, identity and stale-history controls. The live gates still need the proposed adapter, runner and two reviews.

**Source.** AniCraft `3466648aa806`. E, D and R mean `crates/engine/src`, `crates/doc/src` and `crates/render/src`. The APNG writer is craft-libs `75cec4842c5d`, `crates/image-codecs/src/apng.rs:45–94` (AniCraft `Cargo.lock:1765–1767`). The workflow is a keyed Boiler contour scrubbed and exported through `vector.effect` and `anim@1`. Use E's post-tween contour before flattening at D/eval.rs:1096–1142. Guest permission is `none`. Stage settings, History, duplication and files are native host operations. A no-op leaves the input contour P in each compared result.

### Generate the clock and APNG plates

**Source and measured.** E/params.rs:14–23 parses the supplied rate as f32. E/cmds_file.rs:158–163,1164–1168 stores it for 1 to 240 fps inclusive. Feed the exact stored bits to the pin's `fps_ratio` (E/anim.rs:77–88). Its normal path tries denominators 1 through 1,001 in that order, rounds `f64(fps) × q` to the nearest integer with halves away from zero and accepts the first `p ≥ 1` with `abs(f64(p)/f64(q) − f64(fps)) ≤ f64(fps) × 10⁻⁶`. If no denominator passes, it rounds `1,000 × f64(fps)` and reduces that fraction over 1,000.

The normal result is reduced. If p and q shared g > 1, the smaller denominator q/g would produce p/g. Division gives the same rounded binary64 fraction and the tolerance times q/g is below 0.241, so that smaller candidate would round to p/g and pass first. The fallback reduces explicitly. In both paths `q ≤ 1001` and `q ≤ p ≤ 240q`. These bounds also follow from rounding a stored fps within [1,240] to the nearest numerator at that denominator.

For any candidate ratio p/q, let c be its binary64 center. Search **all** f32 encodings between the f32 conversions of `c ± c × 0.000002`, with one additional encoding at each end. When q divides 1,000, widen each side to at least 0.000501 fps to include the possible thousandth fallback. Intersect with 1 to 240 fps. The tolerance and binary64 rounding fit strictly inside this envelope. The thousandth fallback accepts only within 0.0005 fps of its reduced center. Keep the lowest encoding for which the actual pin returns (p,q). Earlier denominators are thus tested even if the nearest f32 to p/q selects a different fraction. Aliases with the same returned ratio are treated as one input to the clock arithmetic. Gate trials write the witness bits through `doc.set_stage` and check the stored bits before use.

- **Tick plate.** Set N = `705600000 × k × q` in unsigned integer arithmetic. Divide N by p into whole ticks a and remainder r. Add 1 if 2r exceeds p, or if 2r equals p and a is odd. A tie needs `2r = p`, and the power of two in reduced p must be one greater than in N. Because 705,600,000 has nine factors of two, enumerate p in multiples of 1,024 through 240 × 1,001, q from `ceil(p/240)` through 1,001 with `gcd(p,q)=1`, then k = 1 through 36. There are **4,133** reachable ratios and **40,262** tied pairs. **39,716** are renderable at k = 1 through 35. k = 36 is a movie end or an out-of-range playhead, never a geometry invocation for this fixture.
- **APNG plate.** The millisecond branch applies for p > 65,535 (E/anim.rs:99–131). A half-millisecond tie needs p to divide 2,000k because p and q are reduced. Through end k = 36 this can only occur at `p = 2000k`, with k = 33, 34, 35 or 36. The same stored-bit search finds **13** reachable cases. All thirteen are export-end checks through `obs.file_fields@1`. Their exact sum of closed-file delays must equal the reference end even when equal consecutive pictures merge. The arithmetic probe checks both every frame isolated and one merged hold with the pin's delay routine (E/anim.rs:106–131,385–424). APNG `p ≤ 65535` still uses exact rational delays.

| Stored f32 bits | p/q | End k | Half up (ms) | Half even (ms) | Half down (ms) |
|---|---:|---:|---:|---:|---:|
| `0x434c558c` | 66000/323 | 33 | 162 | 162 | 161 |
| `0x430f2ab9` | 66000/461 | 33 | 231 | 230 | 230 |
| `0x4301aa88` | 66000/509 | 33 | 255 | 254 | 254 |
| `0x43552a96` | 68000/319 | 34 | 160 | 160 | 159 |
| `0x43464023` | 68000/343 | 34 | 172 | 172 | 171 |
| `0x43394932` | 68000/367 | 34 | 184 | 184 | 183 |
| `0x431f401c` | 68000/427 | 34 | 214 | 214 | 213 |
| `0x43197fc0` | 68000/443 | 34 | 222 | 222 | 221 |
| `0x433baad9` | 70000/373 | 35 | 187 | 186 | 186 |
| `0x4312c019` | 70000/477 | 35 | 239 | 238 | 238 |
| `0x42f8aae8` | 70000/563 | 35 | 282 | 282 | 281 |
| `0x42b2ccb7` | 70000/783 | 35 | 392 | 392 | 391 |
| `0x432e557f` | 72000/413 | 36 | 207 | 206 | 206 |

The explicit witness at 143.16689 fps is `0x430f2ab9`. The nearest f32 to 66000/461 instead selects 47961/335. The exact end is 230.5 ms. `start_ms(32)` is 224 ms and the end is 231 ms, placing a distinct final frame at 7/1,000 s. Both wrong global rules end at 230 ms. The fixed suite needs 13 short exports totaling 445 source frames, scored once outside the eight draws.

### Small clock trial and its fault class

Use one scalar comparison for the **largest k in each reachable (p, q, parity of a) bucket** for k = 1 through 35. Build the buckets from the enumerated ties, sorted by ascending p and q and parity 0 then 1. There are **7,615** scalar calls to the actual production clock, shared by the post-tween vector slot. There is no render loop over this plate. It is about one fifth of the renderable tied product.

On a tie with lower integer a even, half up differs by one tick. When a is odd, half down differs by one tick. A constant direction chosen per ratio must fail in one of that ratio's parity buckets if it is wrong anywhere. The same conclusion holds if a ratio first uses exact half-even through some index, then uses a fixed fallback direction. If a wrong answer exists in a bucket after the cutoff, its largest index also comes after the cutoff. This covers arbitrary subsets of ratios that use a wrong fixed direction. It covers one correct prefix with a fixed fallback per ratio, even when both the cutoff and fallback vary by ratio. If both fallback directions are allowed independently per ratio, dropping a parity bucket can leave a host that differs only at that ratio in that parity. A handful of scalar comparisons cannot close that broader fault class.

The cached binary64 period is a separate candidate with a different proof. Calculate `f64(705600000 × q)/f64(p)` once and round its binary64 product with k half to even. In this measured set it fails 26 of 39,716 renderable ties, including 26 generated representatives. One explicit disagreement is sufficient for this fixed formula. This proof does not extend to other floating-point formulas or a host that switches formulas at selected interior indices.

| First delivery control | Required consumed tick | Fault |
|---|---:|---|
| `0x430178a5`, 11264/87, k = 11 | 59,948,438 | Cached binary64 period gives 59,948,437. Both printed receipt and real consumption have to match. |
| `0x43124925`, 1024/7, k = 35 | 168,820,312 | Half up gives 168,820,313 at the last renderable index. |
| `0x42c04934`, 64512/671, k = 35 | 256,867,188 | Half down gives 256,867,187 at the last renderable index. |

These three controls visit each of scrub, SVG, PNG and APNG with their own attempts. They kill the specific RB81 constructions at first use. Frame 11 kills the cached period and the even lower integer at frame 35 kills both half-even only at 40.96 and half-even through frame 33 when they fall back to half up. The odd lower integer at frame 35 kills a half-down fallback after any shorter correct prefix. The scalar plate is what supports the wider arbitrary-ratio claim. Run them on the 22-frame fixture and the two 36-frame fixtures (K₁ = 20, K₂ = 32 for the longer cases). Use `obs.handoff@1` to observe the actual post-tween input bytes, frame and tick consumed by the invocation and the output the sink takes. On a return, join its actual lookup, fill, eligible producer and use to the same requested state. Use `obs.first_delivery@1` to reject a wrong first result followed by a correct retry. The guest's or host's printed tick alone could agree while the real operand differs. Have the clock construct one integer tick value for each stored rate and frame and pass that value into the post-tween invocation. Route-specific code requests the frame and cannot substitute a second clock value. The runner has to confirm that custody at use. [RN2 #25](../RN2-runner-contract.md#L121).

Keep the fixed 40.96 fps witness at bits `0x4223d70a`. Its stored f32 is 40.95999908447265625 fps. The pin maps it to 1024/25, giving exactly 17,226,562.5 ticks/frame, whereas direct division by the stored binary32 value gives 17,226,562.885043684 ticks/frame. At R = 8,192 milli-steps/s, frames 5 and 15 therefore consume 86,132,812 and 258,398,438 ticks and give steps 0 and 3. The neighbors at 4, 6, 14 and 16 retain ticks 68,906,250, 103,359,375, 241,171,875 and 275,625,000, with steps 0, 1, 2 and 3. Half up or exact-time stepping changes frame 5 by 9.095582 units on the x axis. Half down changes frame 15 by 13.342139 units on that axis. These distinguish a guest that computes the step from the wrong tick even with a correct host receipt.

### Identity and first use

- **Delete and restore.** Use a one-key scene with one owner E and its sole ordinary placement. Hold amplitude at 8 units. Save the original (element ID, placement ID, seed) from the live state. Change variation 0 to 7 as one undo entry, then `edit.delete` at frame 0 as another. E/cmds_draw.rs:944–959 removes the selected element from the key. The first result after deletion or Redo has no owner or placement and no dispatch. Undo restores variation 7 and the original tuple at first use. The History panel's two-step Back restores variation 0 with the same tuple and Forward removes the owner again. Repeat through single Undo in a fresh fixture and save the restored state. Freeze and read the closed destination and check the original tuple in its first actual consumption in a fresh process. A wrong allocator gives placement 1 and a different seed in the illustrative restoration of placement 0.
- **Duplicate.** On a separate one-key fixture containing the same placement, select E and use `edit.duplicate {dx:12,dy:6}` (E/cmds_draw.rs:961–979). The command clones the element and calls `alloc_id`. Its proposed attachment must allocate a new placement ID and leave the original owner, ID, seed, settings and contour unchanged. Compare the two real IDs and actual handoffs at first use and again after save and fresh reopen. The duplicate seed policy and clipboard paths are outside this test. [Placement identity](../../persistence.md#identity-and-ownership).
- **Reorder remains blocked.** E/cmds_filter.rs:89–125,149–164 operates on filter lists belonging to other owners. E/cmds_draw.rs:982–990 arranges whole elements. Require the future `missing:placement.reorder` to move the two effects on E, reverse the actual ordered (ID, variation) list in the file and on adoption, and bind P into the first placement and its output into the second. Final geometry can miss a swap because the offsets are additive. RB82's paper values remain `D(3,0)=0x3aac1d5c9619888b` and `D(3,1)=0x144b15a70c4c7200` (32.2028 units of maximum error for the modeled seed swap). Ordinary derivation remains subject to [owner question 14](../README.md#L203).

### X71

**History operations.** Undo and Redo are native `edit.undo` and `edit.redo` (E/cmds_file.rs:123–124). A normal History panel click, including on a future entry, directly calls `Session::travel_to` (AniCraft `src/panels.rs:763–795,832–837`, E/lib.rs:1181–1196). That operation calls Undo or Redo until reaching the target and returns the actual step count and position. The runner must see two steps in one action, in each direction. Repeated standalone Undo or Redo would miss the panel path. The pinned snapshot stores frame and document, and its restoration clears the session display-list cache (E/lib.rs:1123–1137,1153–1178).

For each class on each credited route, set the following discriminating playhead frame and create two **separate** history entries in the fixed draw-6479 fixture. Apply its walk value and then its third value, using absolute targets (for relative edits use the increment from the current target). Keep the class's frame when creating snapshots. Compare baseline, walk and third states before history. From the third state issue Undo to walk, Redo to third, one panel click back to baseline and one forward to third. Arm first-delivery and handoff observations before each of the four actions. Inspect scrub's logical display list at its restored playhead before moving, and independently run the three writer routes after each action. Compare the first real return and the full oracle frames against the current state, including the previously seen states and the possible intervening state in a two-step move. A stale first result fails even if the second result is correct.

| Edited class | First scrub frame |
|---|---:|
| a₀ | 0 |
| a₁ | 3 |
| K₁ move | 10 |
| Ease | 4 |
| Boil rate | 4 |
| Variation | 0 |
| K₀ translation | 0 |
| Stage fps | 17 |
| K₀ path | 0 |

This is 9 × 4 × 4 = **144 first deliveries** across the four route models. The minimum full-contour separation across the modeled history triples is 0.635950 units. At each named first frame every pair also differs by at least 0.5 units. In a real run, separately observe the logical scrub tier hit by repeating one request without advancing its state, then observe the post-history lookup. E/lib.rs:1224–1237 caches a single display list. The stage `FrameCache` (E/render_service.rs:518–615), worker scene reuse (E/render_service.rs:879–900) and texture reuse (AniCraft `src/stage.rs:1416–1432`) need their own force-and-observe controls. Their warm paths stay uncredited. In the pin's PNG/SVG sequence and APNG paths the writer evaluates directly (E/cmds_file.rs:374–389,736–742,971–1030, E/anim.rs:375–384). Check first writer delivery. Do not require a native export cache hit. Playback still needs `obs.presented_frame@1`. `timeline.goto` has `mutates: false` (E/cmds_timeline.rs:35,835–838), so a playhead-only edit has no independent Undo or Redo entry and earns no history closure. The nine-class test holds it as a native snapshot field. Delete-restore issues all four operations separately in the identity fixture. Duplicate is a first-use and reopen test, with copy history uncredited.

**Interacting axes.**

| Pair of axes | Product or scope |
|---|---|
| Document class × native history operation | All 36 pairs on each of the four credited routes. Alternate distances greater than two and different history contexts for the same class are uncredited. |
| Document class × document class at baseline or walk value | Actually execute the six unmasked states `000000000,111111000,111000111,100110110,010101101,001011011` on each credited route. Each column is a distinct three-of-five word. Two columns share a 1 (at least 6 − 5), and because they differ and have equal weight each has its own 1 where the other has 0. The baseline supplies (0,0). This covers all four value pairs for every one of the 36 class pairs. No claim for another class assignment realizing the same pair, a pair of third values, or edit order. |
| Rate × tick frame index | Generate the whole reachable tied rational product first. The largest-index representative per ratio and parity decides the fixed-direction and fixed-prefix fault class by the proof above. The cached period has its measured fixed discriminator. Only the named downstream rate × frame trials are claimed at first delivery. Other rounding functions and an alias-conditioned defect are uncredited. |
| APNG rate × relative end index | All reachable millisecond end ties through 36, scored on closed-file totals. A shifted start, untested untied pair, or internal tie whose preceding and following pictures merge has no closure from this plate. |
| Other case-varying pairs | Credit only specifically exercised combinations, including the 40.96 fps × R 8,192 geometry witness. No general cross-product claim for geometry, history, boil rate, variation, stage rate, render route or cache state. G covers position alone in its stated transform. |

The X70 controls run after freeze and outside draw admission. A typed clock plus actual custody would let a scalar arithmetic result support that same function on the claimed routes. A dispatch path that uses another computation has to be detected at the named handoffs. Producer-plane mismatch hidden by conversion, near-tolerance pixels, tiles, SVG reimport and the unobserved playback route keep the exclusions from Round 4.

### Replay the eight admitted draws

**Measured.** This is the complete deterministic reproduction used for the inherited witness, separate from fresh live seed draws. All integers below are unsigned unless marked otherwise. Floating draw arithmetic is binary64, with no fused multiply-add. Decode the fps list to nearest binary32. Candidate seed c starts at 1,213 and increases by 1 after **every** candidate, whether admitted or rejected. The printed count resets to zero after each admission. Eight live draws should use independent fresh attempt seeds with the same draw/admit rules, with fixed controls kept out of the admission predicate. The known eight values below are fixed regression controls and can also be replayed directly without resampling.

1. Start the 64-bit counter at `c × 0x2545f4914f6cdd1d` modulo 2⁶⁴. For each word increment the counter by 1 modulo 2⁶⁴. Set z to that counter plus `0x9e3779b97f4a7c15`. Replace z by `(z xor (z >> 30)) × 0xbf58476d1ce4e5b9`, then by `(z xor (z >> 27)) × 0x94d049bb133111eb`, with wrapping arithmetic each time. The word is `z xor (z >> 31)`. Each bounded choice of size n consumes a word and takes its remainder mod n. A real range [lo,hi] consumes a word and gives `lo + (hi-lo) × ((word >> 11) / 2⁵³)`. A rounded micro-unit value is `round(x × 10⁶)/10⁶` with ties away from zero. Amplitude is one range draw on [2,12] rounded this way. Signed size consumes a sign word (low bit zero means negative), then a [1,4] real draw, then rounds the signed result to micro-units. Rate is `3000 + below(12001)`. Variation is `below(1001)`.
2. Read draws in this order: K₁ = `8 + below(13)`, K₂ = `K₁ + 6 + below(7)`, amplitudes a₀/a₁/a₂, baseline fps, rate and variation. The ordered baseline fps pool is `[13,17,19,22,23,26,29,31,34,37,38,41,43,44,46,47,52,53,58,59,29.97,23.976,59.94]`. The edit pool is that sequence followed by `[24,25,30,60]`. Baseline ease is Linear and baseline translation and path move are zero. Baseline playhead is K₁ − 3.
3. Draw walk a₀, walk a₁, third a₀, third a₁. Next draw walk then third for each class in this order: K₁ delta from `[-2,-1,1,2,3]`, ease from `[Linear,QuadIn,QuadOut,CubicIn,CubicOut,QuadInOut]`, rate, variation, K₀ translation (x then y per pair), fps, K₀ path delta. For the K₁ delta, ease, rate, variation and fps, redraw within that class until the value differs from the baseline and, for the third value, from the walk value. Amplitude and signed-size draws have no within-class reroll in the replay generator. The tests below catch any indistinguishable value in its tested transition.
4. Shuffle class indices `[0,1,2,3,4,5,6,7,8]` with Fisher–Yates, swapping i with `below(i+1)` from i = 8 down through 1. The class index order is a₀, a₁, K₁ move, ease, rate, variation, K₀ translation, fps, K₀ path. Length is K₂ + 4, barrier m is `1 + below(length - 2)`, and the next full word is the placement seed.
5. Rebuild B with the geometry, timing and ease in [AC116](anicraft.tsv#L65). For the stream, hash the little-endian u64 seed, little-endian u32 length of ASCII `boiler.v1.<v in decimal>`, then the ASCII bytes, and take the first four SHA-256 bytes as little-endian u32. In wrapping u32 arithmetic `mix32` applies XOR-right 16, multiply `0x7feb352d`, XOR-right 15, multiply `0x846ca68b`, XOR-right 16. For each axis use `2 × ((mix32(mix32(stream xor j) xor y) >> 8)/2²⁴) − 1`, with y = 2n for x and 2n+1 for y. This is the offset multiplier at anchor j. The replay oracle uses binary64 at the contour and easing stages. QuadIn and CubicIn are t² and t³, Out is `1 − In(1 − t)`, and QuadInOut is `In(2t)/2` below ½ and `1 − In(2−2t)/2` otherwise. Difference is the maximum absolute x or y difference across corresponding anchors, then frames as applicable. “Visible” in admission means > 0.002 units and ≥ 0.5 units. It is the model's geometry test, with no claim about actual raster coverage.

Apply the replay admission steps below in order. Reject the whole candidate on the first failed condition. Fixed clock, APNG, identity and history controls score separately.

1. Require a fractional baseline tick period. For baseline, walk and third fps crossed with baseline, walk and third rate, require the fractional part of rounded-tick step time at each frame 1 to length − 1 to be at least 10⁻⁶ from an integer. Check that the seed high word is nonzero and its f64 round trip loses precision.
2. Require one baseline amplitude in [8,12] to be at least 0.0025 units from the half grid and 0.003 from the 0.01 grid, and both neighboring key differences to be at least 3 units. For the positive normal half grid use spacing `2^(floor(log₂(a))−10)` and round to that spacing. Check a boil step change after K₂ and a frame where k times a once-rounded period differs from the exact tick.
3. Require baseline separation > 0.002 units from each of these sensitivity controls, in order: a whole-frame hold of `max(1,round(fps/(R/1000)))`, 24 fps step calculation, amplitude rounded to binary16 spacing, amplitude rounded to 0.01, local-space offsets transformed by C's scale and rotation, and stream seed `low32(seed) xor v`. For these controls use the binary32 stage transform, tween weight, tween fraction and ease with binary64 amplitude interpolation and hash offsets, then compare against B. Use the same modeled input precision for the jump alternative in the next step. The dropped-1,000 divisor is also a fixed fault control.
4. Require visibility against each of the 64 single-bit seed flips, low word only, high word shifted down and f64 round trip, then on each adjacent scrub path pair `[k*,k*+1,k*,k*+2,k*,K₁−1,K₁,K₁−1,K₁+1,K₁−1,0,K₂,length−1]`, where k* = K₁ − 3. Require the first frame j at or after k* + 2 with a different boil step from k* + 1. Compare its oracle to the frame-j amplitude/contour with the time from k* + 1. Then require visibility from frame m − 1 to m.
5. Check each legacy fixed step for visibility, both x-side extrema and geometric bands as applicable. The order is K₁ deltas `[+1,−1,+2,−2,+3,−3]`, then for each same delta one x translation, one y translation and one right-side path move. Then check the four input-bound moves in the row, the fps list `[1,24,25,30,60,240,29.97,23.976,59.94,239.001]` excluding the baseline fps, rate 3,000 then 15,000, and a₁ = 2 then 12. For each of the five covering states in table order, check the 24 geometric steps in the same order, holding the stepped class at baseline before each step.
6. Visit the 512 binary masks from 0 to 511, bit 0 for a₀. For each mask check both x-side extrema in every frame and visibility of its edge to each mask that adds one walk class, in ascending class index. The extrema check is an anchor below −0.001 units and one above 160.001 units. Check bands for every edge that moves K₁, translation or path. Bands are `floor(x/8)` and `floor(y/8)` of each old or new input anchor whose path moved by > 10⁻¹² units on either axis. Each such band must contain a corresponding comparison with > 0.002 units of oracle change on some frame, allowing either the old or new position.
7. Undo the last walk class in the full drawn order and put in its third value. Require visibility against the Undo and full-walk states and check bands of the Undo-to-third change. Then restore the pre-walk values in reverse drawn order. Require visibility and bands at each restoration and an exact return to baseline. The printed minimum includes visibility tests, with units measured on the model contour.

The transcript lists all eight admitted attempts, all walk and third values, and all printed derived ticks, boil steps and stream seeds. `frames 0..N` is the half-open range [0,N). A second, standalone transcription of the generator regenerated every printed input value from the eight candidate seeds. The full Rust replay, including admission and derived values, is byte-identical to the inherited witness, SHA-256 `0ac310cf06df895da8eb9c94eefe5cf7bb1f582cb1c540c1c455ce868c6ca6f2`.

```text
draw seed 6479 (admitted after 5267 tries), smallest admitted change 0.538533 units
  placement seed 0x6137c3e96be89f75, K0 0, K1 8, K2 14, frames 0..18, barrier frame 4
  amplitudes a0 8.175198 a1 3.821271 a2 10.356191, ease K0->K1 Linear, rate 6700 /1000 per s, variation 402
  fps 22 -> ratio 22/1, ticks per frame 705600000/22
  ticks 0,32072727,64145455,96218182,128290909,160363636,192436364,224509091,256581818,288654545,320727273,352800000,384872727,416945455,449018182,481090909,513163636,545236364
  boil steps 0,0,0,0,1,1,1,2,2,2,3,3,3,3,4,4,4,5
  stream seed 0xbe1233f0
  walk order ["translate-k0", "ease", "path-k0", "variation", "rate", "a1", "k1-move", "a0", "fps"]
  walk values [A0(9.629594), A1(5.434591), Move(1), Ease(QuadIn), Rate(4130), Var(718), Translate(2.784704, 3.633932), Fps(37.0), Path(2.700971)]
  third values [A0(4.32065), A1(10.764536), Move(3), Ease(CubicIn), Rate(12106), Var(415), Translate(-1.265071, 1.112421), Fps(38.0), Path(-3.406166)]
draw seed 19638 (admitted after 13159 tries), smallest admitted change 0.677854 units
  placement seed 0xd99c5cd105ef63a6, K0 0, K1 12, K2 19, frames 0..23, barrier frame 18
  amplitudes a0 9.496565 a1 3.671455 a2 11.35823, ease K0->K1 Linear, rate 12055 /1000 per s, variation 45
  fps 23 -> ratio 23/1, ticks per frame 705600000/23
  ticks 0,30678261,61356522,92034783,122713043,153391304,184069565,214747826,245426087,276104348,306782609,337460870,368139130,398817391,429495652,460173913,490852174,521530435,552208696,582886957,613565217,644243478,674921739
  boil steps 0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,11,11
  stream seed 0x1fb03458
  walk order ["ease", "path-k0", "a0", "rate", "translate-k0", "fps", "a1", "variation", "k1-move"]
  walk values [A0(11.69436), A1(5.741889), Move(3), Ease(CubicOut), Rate(7395), Var(316), Translate(-3.246916, -1.87884), Fps(13.0), Path(3.852854)]
  third values [A0(6.766309), A1(6.359671), Move(-2), Ease(QuadIn), Rate(7924), Var(198), Translate(-3.540318, -2.193202), Fps(59.0), Path(-1.67852)]
draw seed 21534 (admitted after 1896 tries), smallest admitted change 0.542257 units
  placement seed 0xed5491eb493466e1, K0 0, K1 10, K2 22, frames 0..26, barrier frame 4
  amplitudes a0 11.844103 a1 3.092767 a2 8.346963, ease K0->K1 Linear, rate 14575 /1000 per s, variation 587
  fps 23 -> ratio 23/1, ticks per frame 705600000/23
  ticks 0,30678261,61356522,92034783,122713043,153391304,184069565,214747826,245426087,276104348,306782609,337460870,368139130,398817391,429495652,460173913,490852174,521530435,552208696,582886957,613565217,644243478,674921739,705600000,736278261,766956522
  boil steps 0,0,1,1,2,3,3,4,5,5,6,6,7,8,8,9,10,10,11,12,12,13,13,14,15,15
  stream seed 0x2d57257d
  walk order ["translate-k0", "a1", "fps", "rate", "variation", "ease", "k1-move", "a0", "path-k0"]
  walk values [A0(10.897959), A1(5.262513), Move(-1), Ease(QuadIn), Rate(3099), Var(448), Translate(-2.905524, -1.113462), Fps(31.0), Path(-1.489542)]
  third values [A0(6.344138), A1(11.676586), Move(3), Ease(QuadInOut), Rate(14952), Var(630), Translate(-2.040038, -1.39574), Fps(46.0), Path(-2.082584)]
draw seed 22086 (admitted after 552 tries), smallest admitted change 0.542513 units
  placement seed 0xe93d91a0f21d5d13, K0 0, K1 9, K2 17, frames 0..21, barrier frame 17
  amplitudes a0 4.510962 a1 9.393755 a2 2.001594, ease K0->K1 Linear, rate 8007 /1000 per s, variation 585
  fps 26 -> ratio 26/1, ticks per frame 705600000/26
  ticks 0,27138462,54276923,81415385,108553846,135692308,162830769,189969231,217107692,244246154,271384615,298523077,325661538,352800000,379938462,407076923,434215385,461353846,488492308,515630769,542769231
  boil steps 0,0,0,0,1,1,1,2,2,2,3,3,3,4,4,4,4,5,5,5,6
  stream seed 0x658b905c
  walk order ["variation", "translate-k0", "rate", "a1", "ease", "path-k0", "a0", "fps", "k1-move"]
  walk values [A0(5.235073), A1(10.063087), Move(-1), Ease(CubicIn), Rate(5312), Var(677), Translate(1.336357, -1.08755), Fps(52.0), Path(-1.363553)]
  third values [A0(6.297098), A1(4.943945), Move(1), Ease(QuadInOut), Rate(14779), Var(460), Translate(1.573814, 3.036302), Fps(13.0), Path(3.88776)]
draw seed 25997 (admitted after 3911 tries), smallest admitted change 0.564506 units
  placement seed 0x0e79b180ded06372, K0 0, K1 8, K2 20, frames 0..24, barrier frame 18
  amplitudes a0 10.963828 a1 2.564942 a2 11.813781, ease K0->K1 Linear, rate 3793 /1000 per s, variation 85
  fps 29 -> ratio 29/1, ticks per frame 705600000/29
  ticks 0,24331034,48662069,72993103,97324138,121655172,145986207,170317241,194648276,218979310,243310345,267641379,291972414,316303448,340634483,364965517,389296552,413627586,437958621,462289655,486620690,510951724,535282759,559613793
  boil steps 0,0,0,0,0,0,0,0,1,1,1,1,1,1,1,1,2,2,2,2,2,2,2,3
  stream seed 0x37a554b3
  walk order ["a0", "path-k0", "translate-k0", "k1-move", "fps", "rate", "ease", "variation", "a1"]
  walk values [A0(8.950888), A1(3.819075), Move(-1), Ease(QuadOut), Rate(8434), Var(885), Translate(-2.837367, -2.538112), Fps(31.0), Path(-1.138712)]
  third values [A0(2.612964), A1(9.034914), Move(2), Ease(CubicOut), Rate(12201), Var(817), Translate(2.393083, -1.800346), Fps(60.0), Path(2.643567)]
draw seed 26979 (admitted after 982 tries), smallest admitted change 0.517954 units
  placement seed 0x95063bb7d4a23fd0, K0 0, K1 16, K2 23, frames 0..27, barrier frame 20
  amplitudes a0 11.213551 a1 2.839688 a2 10.132579, ease K0->K1 Linear, rate 13701 /1000 per s, variation 665
  fps 34 -> ratio 34/1, ticks per frame 705600000/34
  ticks 0,20752941,41505882,62258824,83011765,103764706,124517647,145270588,166023529,186776471,207529412,228282353,249035294,269788235,290541176,311294118,332047059,352800000,373552941,394305882,415058824,435811765,456564706,477317647,498070588,518823529,539576471
  boil steps 0,0,0,1,1,2,2,2,3,3,4,4,4,5,5,6,6,6,7,7,8,8,8,9,9,10,10
  stream seed 0x040e32f0
  walk order ["k1-move", "variation", "ease", "rate", "translate-k0", "a0", "a1", "fps", "path-k0"]
  walk values [A0(7.148367), A1(3.860866), Move(-2), Ease(CubicIn), Rate(6484), Var(405), Translate(1.530975, -3.318927), Fps(22.0), Path(-1.28973)]
  third values [A0(5.650295), A1(9.173596), Move(2), Ease(QuadOut), Rate(10001), Var(713), Translate(-2.774856, -2.582391), Fps(38.0), Path(1.892513)]
draw seed 30272 (admitted after 3293 tries), smallest admitted change 0.637620 units
  placement seed 0xfbced603945422fe, K0 0, K1 13, K2 22, frames 0..26, barrier frame 7
  amplitudes a0 8.596316 a1 2.639356 a2 11.831794, ease K0->K1 Linear, rate 12603 /1000 per s, variation 875
  fps 17 -> ratio 17/1, ticks per frame 705600000/17
  ticks 0,41505882,83011765,124517647,166023529,207529412,249035294,290541176,332047059,373552941,415058824,456564706,498070588,539576471,581082353,622588235,664094118,705600000,747105882,788611765,830117647,871623529,913129412,954635294,996141176,1037647059
  boil steps 0,0,1,2,2,3,4,5,5,6,7,8,8,9,10,11,11,12,13,14,14,15,16,17,17,18
  stream seed 0xbf8fbfab
  walk order ["fps", "rate", "ease", "path-k0", "translate-k0", "a1", "k1-move", "variation", "a0"]
  walk values [A0(10.482859), A1(3.478471), Move(-2), Ease(QuadIn), Rate(11834), Var(412), Translate(3.073966, -3.739129), Fps(34.0), Path(-3.210604)]
  third values [A0(4.680689), A1(2.386512), Move(3), Ease(QuadOut), Rate(13864), Var(45), Translate(1.934596, 1.990479), Fps(13.0), Path(1.695813)]
draw seed 30476 (admitted after 204 tries), smallest admitted change 0.801351 units
  placement seed 0x8433e66389cf6f13, K0 0, K1 20, K2 26, frames 0..30, barrier frame 4
  amplitudes a0 4.3681 a1 8.825302 a2 3.152899, ease K0->K1 Linear, rate 13805 /1000 per s, variation 300
  fps 22 -> ratio 22/1, ticks per frame 705600000/22
  ticks 0,32072727,64145455,96218182,128290909,160363636,192436364,224509091,256581818,288654545,320727273,352800000,384872727,416945455,449018182,481090909,513163636,545236364,577309091,609381818,641454545,673527273,705600000,737672727,769745455,801818182,833890909,865963636,898036364,930109091
  boil steps 0,0,1,1,2,3,3,4,5,5,6,6,7,8,8,9,10,10,11,11,12,13,13,14,15,15,16,16,17,18
  stream seed 0x2b2b19aa
  walk order ["a1", "variation", "fps", "rate", "ease", "translate-k0", "a0", "k1-move", "path-k0"]
  walk values [A0(3.246462), A1(11.139889), Move(2), Ease(CubicIn), Rate(3003), Var(167), Translate(3.755402, 1.703695), Fps(46.0), Path(2.512512)]
  third values [A0(8.2025), A1(6.709376), Move(3), Ease(QuadOut), Rate(14310), Var(65), Translate(-3.206586, -1.633379), Fps(47.0), Path(-1.330361)]
```

### Controls, ablations and verification

**Measured in the dependency-free models.** The Round 4 reference again passes the fixed suite and all eight draws. Its 47 wrong implementations fail as before, including the model-only reorder. `fixed`, `witness` and `all` match the Round 4 outputs byte for byte. The reorder result is retained as a control for the proposed seam. It earns no runtime credit.

| New clause | Fault stopped | Ablation |
|---|---|---|
| Generated clock plate | Cached period fails 26 representatives. Half up fails 3,815, half down 3,800, half-even only at 40.96 with half-up fallback fails 3,814, and half-even through frame 33 with half-up fallback fails 1,269. | Removing the generated cases and the new fixed delivery rates leaves the 31 old rates. Cached period, only-40.96 half even and through-33 half even pass the old rate × index domain even from 0 through 35. The old geometry tie still kills the two global wrong directions. |
| Consumed-clock handoff | A correct receipt accompanied by the off-by-one consumed tick at bits `0x430178a5` fails the first delivery. | A comparator using the receipt alone accepts the same modeled delivery. |
| Reachable APNG ends | Half even fails five of 13 closed-delay models. Half down fails all 13. Pinned half up passes all 13 with the short and merged hold layouts. | The old rate set has no millisecond tie through end 36. Both alternatives pass the old round controls with the new plate removed. |
| Owner deletion and history | A host that allocates a replacement ID and seed on restore changes the illustrative tuple from (3,0,`0x3aac1d5c9619888b`) to (3,1,`0x144b15a70c4c7200`). | Ordinary placement and duplicate fixtures alone never delete the owner and restore it. The restore-only fault has no deciding check with that sequence removed. |
| Duplicate identity and original custody | One model reuses ID 0 on the duplicate. Another renumbers the original. Both fail. | Without duplication neither fault is invoked by the identity fixtures. |
| History operation product and first delivery | The stale-Undo, stale-Redo, stale-two-step-Undo and stale-two-step-Redo controls each return the pre-action contour once. Each fails its own operation in all nine class rows on the four modeled routes. The next return matches in each control. | Omit any operation column and the corresponding control passes the other three. Checking the next result instead of the first accepts each stale-first control. |

**RB82/RB65/RB47 replay.** The inherited model retains the 24 fps tick 264,600,000 with step 3 and amplitude 8 at frame 9, the 23 fps tick 276,104,348 with step 4, and the 29.97 fps ticks 47,087,087 and 117,717,718. The contour anchor 0 remains (−10.161047, 6.782328) at the case 1 playhead. Anchor 18's y offset is −0.001565 units. The 239.001 fps APNG still uses 191918/803, starts with 4 ms and ends at 92 ms for the 22-frame case. G keeps all 450 anchors from (−36,4) through (196,116), one center in each half-open 8 × 8-unit window inside the stated region. Its local coordinates are those centers minus (80,60). The prior loop-count and default-image checks remain. RB82's draws 6479 and 19638 keep stream seeds `0xbe1233f0` and `0x1fb03458` and all printed values above.

The scratch probe is in `~/.cache/p13e-1213/probe/`. From its parent I used `TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo build --manifest-path probe/Cargo.toml --release --offline -j 3`, then `target/release/p13dprobe round5`, `fixed`, `witness` and `all`. SHA-256 values:

| File | SHA-256 |
|---|---|
| `probe/src/main.rs` | `6abf076f64c8bf060f5ccc60c413612d0ab40b6ab9bf1048c68238114d676a86` |
| `probe/src/pinned.rs` | `21b205db06fcbc3ce2271bb75039e2e914b9f073abb1659ac51ae9688d2f4cec` |
| `probe/src/round5.rs` | `3055d60899d4d9ae066c1cc0f2c1dfb351c30bf7e1b716d21c04d848b8405670` |
| `round5.txt` | `b2e2d15d381501b69aa0fc3e864afe74abd864fb90e20744991b8bb426ad3c07` |
| `all.txt` | `8a4b3b4def2c3d061d5bb52324587fea0c675354cde0b89657b5ee4ae778a93d` |

**Validator.** I copied installed joins and gates under `~/.cache/p13e-1213/plan/` and ran the prebuilt `tools/xtask/target/debug/xtask` from plugins-home. The full study has 101 lines including the header, with 12 columns. Every study line other than AC116 matches the installed join. `joins docs <copy>/joins` exits 0. Its report differs from installed only on AniCraft's missing operations (51 → 55), AC-03 (74 → 75) and AC-25 (11 → 12), the same aggregate delta as Round 4. `seams <copy>/joins ..` prints **780 verified**. `joins docs --gates anicraft <copy>/joins` fails with both reviews absent, passes with just the two one-line matching verdicts and fails when either verdict uses a stale hash (tested with RB110). The temporary stand-ins were removed.

**Proof owed.** The adapter, runner, native history commands, actual first deliveries, renderer, real APNG encoding and static import did not run. The delay and identity controls check modeled fields only. The production tick and the live ownership seams still need instrumented trials. The reorder, ordinary seed policy, playback, producer-plane, tile and near-tolerance pixel exclusions above remain in the proposal.


## Round 4 (P13d)

**Writer P13d (Opus High), 13 December 2026, 19:59–20:17 UTC (`date -u`).** Proposal only, not committed. Only AC116 changed. Every other line of [anicraft.tsv](anicraft.tsv) equals the installed join (101 lines, 12 columns each). New hash **`6c934b1a9966d89c`**. [gates-anicraft.tsv](gates-anicraft.tsv) keeps AG1/AC-T1 and AG2/AC-T1 and names RB81-ac-review.md and RB82-ac-review.md. Sources are plugins-anicraft `3466648aa806` (E, D and R are `crates/engine/src`, `crates/doc/src` and `crates/render/src`) and craft-libs `75cec4842c5d` (AniCraft `Cargo.lock:1765–1767`).

**Answer.** Yes for all four RB64 families, each with row text that a correct host passes. The half-tick case is reachable through ordinary sinks, so it needs no runner observable and is credited. Two of RB64's side notes stay partly open. The X67 (17) producer-plane comparison needs `obs.delivered_plane@1`. The X67 (14) pixel near-tolerance witness needs a rasterizer run. Both are declared uncredited in the row. Every RB65 and RB47 figure still reproduces. The eight admitted draws are byte-identical to round 3.

### Mapping: each RB64 family to its deciding clause

| RB64 family | Deciding clause (round 4) | Probe, first failure (measured) | Ablation (measured) |
|---|---|---|---|
| 1a. APNG writer changes `acTL.num_plays` | Export case: the runner reads `num_plays` from the closed file (`obs.file_fields@1`). It must equal the loop input: 0 for the default export with no `loop` argument (E/anim.rs:328–339 `plays`), and 1 and 3 for two further exports with `loop` false and `loop` 3. The pinned writer stores `plays` in acTL (craft-libs apng.rs:45, 82). | `ApngPlaysOnce`: case 9, num_plays 1 ≠ 0. It fails all 8 draws. | Without this clause, only `ApngPlaysOnce` passes. |
| 1b. Separate wrong default IDAT | Export case: the runner decodes the default image independently. The pinned writer emits frame 0's fcTL and then the IDAT as full canvas (apng.rs:45–94), so the default image must match frame 0's oracle picture within 2 codes. The runner then imports the same `.png` with `file.import` in a fresh process. `is_image` accepts png (E/cmds_file.rs:399–402), and `import_image` adopts `Bitmap::from_image` (E/cmds_file.rs:711–716), which keeps the PNG bytes and decodes the static image (D/bitmap.rs:72–85, 117–127). The runner reads the adopted RGBA8 bitmap (`obs.native_state@1`), which must equal the decoded default image exactly. | `ApngWrongPoster` (poster painted before the effect): case 9, the decoded default IDAT differs. It fails all 8 draws. | The decode clause and the reimport clause each catch it alone. Without both, only `ApngWrongPoster` passes. |
| 1c. Blend or dispose change that keeps the pictures | Declared in the row: blend and dispose bytes are bound only through the composited pictures. A change that leaves every picture, delay, num_plays and the default image unchanged is uncredited. A correct host passes. | — | — |
| 2. Ordinary seeds rederived from current stack order after reopen | D(e, p) now takes the **persistent placement ID** p, not the ordinal: allocated once, unique in the document, kept by a move, restored by history ([persistence.md §2](../../persistence.md#identity-and-ownership)). This is owner question 14's recommendation. New reorder case: place two ordinary Boiler placements on E (the second with variation 7), save and reopen, reorder them through `missing:placement.reorder`, then save and reopen again. Each closed file must carry D(e, p_i) on p_i (`obs.file_fields@1`). Each adopted seed and its receipts must match its own ID (`obs.native_state@1`), and every frame must match the stacked oracle. | `ReorderRederives`: case 6b after the reorder, placement 0 carries `0x144b15a70c4c7200`. The swapped seeds change B by 32.2028 units. It fails the fixed case, which every gate run executes. | Without the reorder step, only `ReorderRederives` passes. |
| 3. Half-tick rounding | New tie pair at **40.96 fps** (fps_ratio 1024/25, 17,226,562.5 ticks per frame) with **R = 8,192**, as a fixed case and as a fixed witness on every sink. Frame 5 is exactly 86,132,812.5 ticks; half to even gives 86,132,812 and step 0. Frame 15 is exactly 258,398,437.5 ticks; half to even gives 258,398,438 and step 3. Both frames sit exactly on a step boundary (1.0 and 3.0 steps). | `HalfUpTick` (step 1 at frame 5), `ExactTimeStep` (no tick rounding, step 1 at frame 5) and `HalfDownTick` (step 2 at frame 15) fail on geometry by 9.0956, 9.0956 and 13.3421 units. They fail all 8 draws, not only on receipts. | Without the tie pair, all three pass. |
| 4. Conditioned two-band geometric error | New case 1b: grid plate G, 450 anchors at the centres (−36 + 8i, 4 + 8j) of every 8-unit cell of the credited input region, compared cold on every sink at every frame. Any half-open 8-unit interval holds exactly one point of an 8-pitch lattice, so every axis-aligned 8 by 8-unit window inside the region holds exactly one anchor. The row declares any fault conditioned on a region with no anchor of C or G (smaller windows included) uncredited, and likewise one conditioned on G's position together with another input. | `CellConditioned` (+1 unit in x for inputs in [−32,−24) × [0,8)): case 1b, 1.0000 units off. It fails all 8 draws. | Without the grid plate, only `CellConditioned` passes, confirming RB64's claim. |

### Hard counterexample: the half-tick host

**It is reachable through credited sinks, so it is credited, not declared.** A brute-force search over every stored rate that `fps_ratio` yields in [1,240] (2,281,710 distinct ratios with q ≤ 1001, checked against the pinned `fps_ratio` round trip) covered frames 1 to 36 and found:

- 1,632 rates with a half-tick tie, over 20,744 tie frames;
- 289 ties where some integer R in [3,000, 15,000] puts a step boundary between the two candidate ticks. All of them use R = 8,192, because 8,192 × 86,132,812.5 = 705,600,000,000 exactly;
- **no tie at all for the APNG millisecond schedule** at rates with p > 65,535, so that rule's tie cannot occur in the credited range and is declared uncredited.

RB64's 204.8 fps frame 1 (3,445,312.5 ticks) is a real tie, but it is visible only in the receipt tick, because step 0 is the same on both sides. The 40.96 fps pair is visible in geometry and pixels, so a host that writes correct receipts but steps from the wrong tick still fails. The pair is fixed, so admission (1) does not apply to it; the row says so. Search: `~/.cache/p13d-1213/tie/src/main.rs`, SHA-256 `6b28a6e8…`, output `tie.txt` `be1c508c…` (**measured**).

### Rounding rules the row states (X67 (18))

| Rule | Tie witness |
|---|---|
| tick(k) half to even | Tie pair, both directions (frames 5 and 15) |
| APNG millisecond start, ⌊(2000kq + p)/(2p)⌋ | None exists at credited rates for frames 1 to 36. Uncredited. |
| SVG `num`, f32 at 4 decimals (R/svg.rs:233–239) | A tie moves 1e-4 units, inside 1e-3. Uncredited. |
| `Pixmap::to_rgba8` `(v × 255 + 0.5) as u8` (R/lib.rs:62–70) | A tie moves half a code, inside 2 codes. Uncredited. |

### X67 (14), (15), (17) and the producer plane after round 4

- **(17) and RB64's producer note.** The row names the producer, the premultiplied f32 `Pixmap` (R/lib.rs:41), and the pinned conversion `Pixmap::to_rgba8` (R/lib.rs:62–70: alpha clamped to [0,1], colour ÷ alpha above 1e-6 then clamped, else 0, then `(v × 255 + 0.5) as u8`). Under `obs.delivered_plane@1` every PNG and APNG frame is compared at two points. The captured plane is compared with the CPU-oracle plane within 2/255. The delivered bytes are compared exactly with `to_rgba8` of that same capture, hits and reopen included. **Until that observable exists, a producer error hidden by a matching converter error is declared uncredited.** It cannot be stated as a sink-only clause, because the delivered bytes are identical by construction.
- **(14) pixel near-tolerance witness.** Still open. A geometric offset near 1e-3 units moves edge coverage by about 0.4 codes, well inside 2 codes, so no geometric witness serves the pixel tolerance. A fixed 2-code pixel witness needs a rasterizer run to place it. Residual: the row's in-tolerance exclusion covers it.
- **(15) tile seam and stored format.** Unchanged. Uncredited until `obs.delivered_plane@1` exists. The stage fits one 512-pixel tile at scale 1 (src/stage.rs:37–39).
- **(16) reimport.** The APNG is now reimported, as above. PNG sequence frames are decoded from their IDAT, the image the static reader adopts. **SVG reimport is declared uncredited**, because the importer's placement and paint mapping (E/cmds_file.rs `import_to_stage`) are not traced here.

### Closures kept (RB65, RB47)

Case 1 is unchanged. It gives tick 264,600,000, step 3, amplitude 8, anchor 0 at (−10.161047, 6.782328) and anchor 18's y offset at −0.001565. Also unchanged:

- the 29.97 fps ticks 47,087,087 and 117,717,718;
- the four cold contours at x = −40 and 200 and y = 0 and 120;
- the 239.001 fps APNG schedule: ratio 191918/803, first delay 4/1000 s, end 92/1000 s;
- steps 9–13 = 3, 4, 4, 5, 5, with jump target 12;
- the covering states;
- D(1..4, 0), including D(3, 0) = `0x3aac1d5c9619888b`. The formula's bytes are unchanged; only the meaning of the last field changes from ordinal to persistent ID.

`p13dprobe fixed` prints all of these. `p13dprobe witness` reproduces round 3's eight draws byte for byte (SHA-256 `0ac310cf…6ca6f2`, the same as rounds 2 and 3), so RB65's draws 6479 and 19638 and RB47's draw-6479 check still apply.

### MX3 checklist, item by item

1. **Trace.** Every new clause cites file:line at the pin: `plays` E/anim.rs:328–339, writer apng.rs:45–94, `is_image` and `import_image` E/cmds_file.rs:399–402 and 711–716, `Bitmap::from_image` and `decode_png` D/bitmap.rs:72–85 and 117–127, `to_rgba8` R/lib.rs:62–70, and placement IDs persistence.md §2. `missing:placement.reorder` is the adapter seam the reorder needs. Met for the new routes. The SVG importer is not traced (declared).
2. **Scope.** The closed class list is unchanged. New exclusions: regions without an anchor, G's position combined with another input, ties whose effect stays within tolerance, SVG reimport, blend and dispose bytes beyond the pictures, and producer errors hidden by the converter before `obs.delivered_plane@1`. Met.
3. **Admission.** Unchanged. The tie pair and G are fixed, outside admission. None of the eight draws changed. Met.
4. **Draws and replay.** Eight draws, replayed from recorded values, witness unchanged. Met.
5. **Per-sink walk.** Unchanged. The tie pair is added to each sink's fixed witnesses, compared and undone. Met.
6. **Reuse binding.** Unchanged. Met.
7. **History and return.** Unchanged. The reorder case adds save, reopen, reorder, save and reopen. Met.
8. **Geometric and boundary witnesses.** G adds an anchor to every 8-unit cell of the credited region. Tile witnesses stay uncredited (one tile at scale 1). Partly met, as round 3.
9. **Value witnesses.** A tie sample for every stated rounding rule, or a stated reason it cannot exist or is in tolerance. Endpoints unchanged. The pixel near-tolerance witness is still missing. Partly met.
10. **Two-point delivery.** The producer and pinned conversion are named. Decided by `obs.delivered_plane@1` and uncredited until then. Paper.
11. **Written files.** APNG num_plays, delays and default image are bound, with reimport through the static reader. The native file now includes the persistent placement ID. SVG reimport is declared. Met for APNG, PNG and native files.

### Probe (measured)

- **Source:** `~/.cache/p13d-1213/probe/src/main.rs`, SHA-256 `6939e0c93bd62bcc…`. It is round 3's probe copied, with no comments and no dependencies. Round 3's copy at `~/.cache/p13c-1213/` is untouched. Built with `cargo build --release --offline -j 3` (9 s).
- **New model parts:**
  - acTL num_plays against the loop input;
  - the default image and its static import;
  - a half-up, half-down and exact-time tick host with the 40.96 fps / R 8,192 tie pair;
  - two stacked ordinary placements with persistent IDs, a reorder and reopens;
  - the 450-anchor grid plate;
  - a clause switch `P13D_ABLATE` for ablations.
- **`p13dprobe all`** exits 0 in 89 s. Reference passes. All 47 wrong implementations fail: round 3's 40, plus `ApngPlaysOnce`, `ApngWrongPoster`, `HalfUpTick`, `HalfDownTick`, `ExactTimeStep`, `ReorderRederives` and `CellConditioned`. Output `all.txt`, SHA-256 `8a4b3b4def2c3d06…`. Every draw-dependent fault fails 8 of 8 draws. The seed faults `OrdinaryNotSaved`, `WallClockSeed` and `ReorderRederives` fail the fixed ordinary cases, which run once per gate run, as in round 3.
- **Ablations:**

  | Ablated clause | Passing implementations besides Reference |
  |---|---|
  | `apng-plays` | `ApngPlaysOnce` |
  | `apng-default` | none |
  | `apng-import` | none |
  | `apng-default,apng-import` | `ApngWrongPoster` |
  | `tie` | `HalfUpTick`, `HalfDownTick`, `ExactTimeStep` |
  | `reorder` | `ReorderRederives` |
  | `grid` | `CellConditioned` |

  Files `ablate-*.txt` in `~/.cache/p13d-1213/`.

### Validation (measured, 20:12–20:14 UTC)

The joins and gates were copied to `~/.cache/p13d-1213/plan/`, with this row and manifest installed. The prebuilt `tools/xtask/target/debug/xtask` was used and not rebuilt.

- **`joins docs <copy>/joins` exits 0.** The report differs from the unmodified copy only in the anicraft line (missing_operations 51 → 55), AC-03 (74 → 75) and AC-25 (11 → 12). That is round 3's diff plus one missing operation, `missing:placement.reorder`. A first attempt exited 1, because three semicolons inside the held clause split it. They were replaced with full stops.
- **Hash:** `--hash anicraft AC116` gives `6c934b1a9966d89c`, on the copy and on this folder.
- **`--gates anicraft`:**
  - It exits 1 with no reviews ("No such file").
  - It exits 0 with stand-ins RB81 and RB82 holding `accept 6c934b1a9966d89c`.
  - It exits 1 when RB82 names a hash one digit off ("does not accept").
  - The stand-ins were deleted.
- **`seams <copy>/joins ..`** prints `seams 780 verified`.

### Not verified (hypothesis)

- No app, guest, runner, rasterizer, codec or exporter ran. The probe models geometry, receipts, the APNG fields, placement seeds and the grid plate only.
- That the static import of the exported APNG adopts exactly the IDAT image is read from source, as RB64 also read it. It was not run.
- `missing:placement.reorder`, persistent placement IDs in AniCraft and their file field are proposed adapter seams. The illustrative e = 3 and IDs 0 and 1 are assumptions. The real values are read from the file.
- Whether a self-crossing 450-anchor fill renders identically under the oracle and the stage rasterizer was not run. The pixel comparison is against an oracle render of the same display list, so it needs no particular picture.
- The X67 (14) pixel near-tolerance witness and the (17) producer-plane binding remain open (above).

## Round 3 (P13c)

**Writer P13c (Opus High), 13 December 2026, 19:26–19:41 UTC (`date -u`).** Proposal only, not committed. Only AC116 changed. Every other line of [anicraft.tsv](anicraft.tsv) equals the installed join and round 2. New hash **`95c8649edfbd7d96`**. [gates-anicraft.tsv](gates-anicraft.tsv) keeps AG1/AC-T1 and AG2/AC-T1 and names RB64-ac-review.md and RB65-ac-review.md.

**Answer.** Yes for six of RB34's seven findings. Each now has a row clause that a correct host passes at plugins-anicraft `3466648aa806`. Finding 2 cannot be stated that way. At the pin no named command or setting fixes the playback clock step, so the forced repeat, the observed frame 11 and the forced jump move to `obs.presented_frame@1`. **The app playback sink is uncredited until that observable exists.** Every closure RB47 relied on is unchanged. Case 1 numbers, the 29.97 ticks, the seed admission, the covering states and the eight admitted draws are the same (the witness file hash is unchanged, below).

### Finding 2 decided from the pinned clock (source)

- `tick_playback` adds `min(stable_dt, 0.25)` to `play_acc` and advances `Session.frame` once per whole frame period inside one update (src/app.rs:4593–4654). There is no fixed-step preference and no paused-step command on this path. Without a sound device the picture follows the wall clock.
- The stage renders 12 look-ahead frames while playing (src/stage.rs:32–33, 1390–1407). A barrier armed late can miss tiles of frame m that are already cached.
- When the playhead moves past a pending frame, the stage keeps targeting it until it is ready, unless the playhead frame is already complete (src/stage.rs:1245–1258). It repaints the prior complete set meanwhile (1416–1432).
- So frame m − 1 is painted twice only if the runner (a) feeds egui input-time steps of exactly one frame period and (b) blocks every job for frame m, look-ahead included, before Play starts. Both are runner controls, not product commands. RN1 row 6 and RN1r already place this barrier in `obs.presented_frame` (RN1r stage 4).
- The row now states that schedule inside the playback case and marks the sink uncredited until `obs.presented_frame@1` exists.

### Mapping: each RB34 finding to its deciding clause

| RB34 finding | Deciding clause (round 3) | Probe, first failure (measured) |
|---|---|---|
| 1. Past-end scrub conflates the retained playhead with the clipped stage frame | New case 7. Cold stage (fresh process, `timeline.goto 22` first). The logical display list at frame 22 holds no E and no receipt names 22. The stage paints frame 21 with a receipt naming frame 21 and tick 617,400,000. Held: the same rule at K₂ + 4, cold after each reopen. Credited range: a past-end playhead is kept logically while the stage shows K₂ + 3. Source: E/cmds_timeline.rs:835–838, E/lib.rs:1224–1237 and 1292–1297, E/editing.rs:278–287. | `PastEndBlankStage`, `PastEndPlayheadTime` (frame 21 contour at frame 22's tick) and `PastEndLogicalE`: each fails case 7 |
| 2. Clock skips frames, look-ahead fills m before a late barrier, no required missed presentation | Case 8 names the runner schedule: one-frame-period input steps, a barrier armed before Play on every frame-10 job including look-ahead, release on the tile-readiness event at frame 11, an unblocked loop, and a loop with one update of three periods (9 → 12). The first paint after the jump must match a cold render at tick 352,800,000. Admission (9) requires a jump target and (3) requires it to separate a one-frame-gap guest. **Decided by `obs.presented_frame@1`, uncredited until it exists.** | `GapCountsOneFrame`: case 8, frame 12 off by 19.1102 (RB34 measured 19.110156) |
| 3. Report detached from the paint, and keys from the wrong view | Case 8 and held: `obs.presented_frame@1` resolves each paint's texture IDs to tile keys and producing renderer. It binds them, the consumed display list and the paint's state to one sink, frame and attempt. Painted keys must equal the report and the `frame_key` recomputed from each painted tile's own View and the paint's state (CPU raster, camera preview off, no reference video, so the plain `make_job` key). Frames 19 and 20, which have equal pictures, must each bind their own keys. Source: src/stage.rs:1227–1236, 1416–1432 and 1500–1506, E/render_service.rs:382–414. | `DetachedReport`: case 8, painted keys ≠ report at frame 20. `RepeatReportsNext` now fails on painted keys too. |
| 4. APNG can extend the last delay, and 239.001 fps uses milliseconds | Case 9: the runner reads every fcTL delay (`obs.file_fields@1`). Over each logical interval from start(k) to start(k + 1) the picture equals frame k's oracle, and the file ends at start(22) = 22/24 s. start(k) = k·q/p when p ≤ 65,535. Otherwise it is the native millisecond schedule ⌊(2000kq + p)/(2p)⌋/1000 (E/anim.rs:99–131). 239.001 fps is a fixed witness on every sink: ratio 191918/803, first delay 4/1000 s, end 92/1000 s. | `ApngLongLast`: case 9, ends at 23/24 s. `ApngNoMsBranch`: frame 1 starts at 803/65535 s, not 4/1000 s. |
| 5. A narrower input clamp passes, and the change threshold is not per band | Four fixed cold input contours: E's K₀ position set to (64.037517, 60), (95.962483, 60), (80, 48.878666) and (80, 71.121334). These put P(0)'s extreme anchors at x = −40 and 200 and y = 0 and 120 within 1e-6 units (measured). New admission (8): every geometric edit (fixed, covering, walk, Undo-then-third and return steps of the K₁, T₀ and m₀ classes, and the four bound moves) must change B by > 2e-3 units in every 8-unit x band and y band holding a moved anchor's input position before or after the edit. | `InputClamp` (x to [−33, 193], y to [7, 113]): fixed "input x to −40", frame 0 off by 7.0000 |
| 6. Injected seeds skip ordinary creation | New case 6. The same command script runs from `file.new` in two fresh processes. Each places Boiler with no seed override, saves, and reopens in a further fresh process. The runner reads e and the u64 seed from each closed file. Both must equal D(e, 0) (defined below), and every receipt and frame must use it. The forced high-bit seed stays as the precision witness (case 5). | `OrdinaryNotSaved`: case 6, no seed field in the file. `WallClockSeed`: case 6, seed ≠ D(3, 0). |
| 7. Boil rate scale implicit | Held: R is an integer in milli-steps per second. n(k) = ⌊tick(k)·R/(705,600,000·1,000)⌋. Case 1 gives R = 10,300 and step 3 = ⌊3.8625⌋. Case 3 gives step 4. Admission (1) and (4) use R. The walk, third draws and fixed samples are stated in R. | `UnscaledRate` (drops the 1,000): case 1, step 3,862, off by 13.5425 |

### Hard counterexample: wall-clock seed saved as u64

**The row requires the repeatable derivation, and case 6 catches the counterexample.** compute.md:1480–1485 says "Derive a placement seed once and save its u64 value … Never seed from a worker, tile or wall clock". It gives no derivation, so a relation test alone cannot reject a coarse clock: two runs in the same second, or the same day, would agree. The row therefore pins

D(e, n) = the low little-endian u64 word of SHA-256 over: the byte length of the ASCII ID `anicraft.placement.v1` as 4 LE bytes, that ID, the element ID e as 8 LE bytes, and the placement ordinal n as 4 LE bytes.

The ordinal n counts the placements made on that element before this one. Element IDs come from the document's saved counter (`alloc_id`, crates/doc/src/lib.rs:2143–2145, **source**), so the same script gives the same e.

- A wall-clock host saves its clock seed exactly and reopens it exactly. It fails case 6 in the first process because its saved seed is not D(e, 0). On this fixture a different seed changes B by 18.78 units (measured).
- The two-run equality is a second check. It catches only clocks that differ between the runs.
- **Owner or kit decision.** D is a row choice, like the round-2 wire framing. If the kit picks another stable derivation, replace D in case 6 and keep the clause.
- The probe illustrates with e = 3, giving D(3, 0) = `0x3aac1d5c9619888b`. The real e is read from the file. That AniCraft gives E the ID 3 is a **hypothesis**.

### X67 (14)–(17) after round 3

- **(16) file fields.** New held sentence: after every save the runner reads, from the closed native file, each field `file.open` consumes for this row. These are the u64 seed, R, v, the amplitude keys with their eases, and E's transform keys and path. Each must equal the current input (`obs.file_fields@1`). APNG fcTL delays are read the same way.
- **(14) pixel witness.** E now has a fixed fill: opaque black with no stroke on white. The pixel probe compares every channel of every pixel. There is still **no fixed pixel witness at the 2-code threshold**, because no rasterizer ran. The geometric near-tolerance witness (anchor 18, −0.001565 units) lies outside the stage at x = 164.34. Residual.
- **(15) tile seam and stored format.** At scale 1 the stage fits one 512-device-pixel tile (src/stage.rs:37–39). The row declares tile-seam faults and the stored tile format uncredited until `obs.delivered_plane@1` exists. Residual.
- **(17) two-point comparison.** Not added. Pixel sinks compare the delivered bytes with a cold oracle render only. Residual, for the lead to weigh.

### Probe (measured)

- **Source:** `~/.cache/p13c-1213/probe/src/main.rs`, SHA-256 `36936d941cb9ac8d59ff2fe9fcc09067be71c07fa167249ce26887b4d5579701`. It is the round-2 probe copied and extended, with no comments and no dependencies. Built with `cargo build --release --offline -j 3` under `~/.cache/p13c-1213` (3–4 s).
- **New model parts:**
  - painted texture keys separate from the report;
  - the runner playback schedule with the barrier, the unblocked loop and the jump;
  - APNG fcTL delays ported from E/anim.rs:99–131 and checked as exact fractions;
  - the cold past-end stage;
  - the ordinary placement over two runs and reopens, with the file seed field;
  - the four input-bound moves and the per-band admission.
- **Results:**
  - `p13cprobe all` exits 0 in 29 s. Output `all.txt`, SHA-256 `a04675a6…ce4c8f`.
  - `p13cprobe <name>` exits 0 for `Reference` and 1 for all 40 wrong implementations. Output `exits.txt`, SHA-256 `806d92b5…d2c6`.
  - The 40 are the 29 earlier ones plus 11 new ones: `PastEndBlankStage`, `PastEndPlayheadTime`, `PastEndLogicalE`, `GapCountsOneFrame`, `DetachedReport`, `ApngLongLast`, `ApngNoMsBranch`, `InputClamp`, `OrdinaryNotSaved`, `WallClockSeed` and `UnscaledRate`.
- **Witness:** `p13cprobe witness` gives the same eight draws as round 2 (6479, 19638, 21534, 22086, 25997, 26979, 30272, 30476). Output SHA-256 `0ac310cf…6ca6f2`, identical to round 2. The new admissions (8) and (9) rejected none of them, so RB47's draw-6479 check still applies.
- **`p13cprobe fixed`** prints every new number in the row:
  - the bound-move positions;
  - D(1..4, 0);
  - steps 9–13 as 3, 4, 4, 5, 5, with jump target 12;
  - frames 19 and 20 equal;
  - the APNG starts at 24 and 239.001 fps;
  - the past-end tick 617,400,000.

### Validation (measured, 19:38–19:40 UTC)

The joins and gates were copied to `~/.cache/p13c-1213/plan/`, with this row and manifest installed. The prebuilt `tools/xtask/target/debug/xtask` was used and not rebuilt.

- **`joins docs <copy>/joins` exits 0.** The report differs from the unmodified copy only in the anicraft line (missing_operations 51 → 54), AC-03 (74 → 75) and AC-25 (11 → 12). This is the same as round 2.
- **Hash:** `--hash anicraft AC116` gives `95c8649edfbd7d96`, on the copy and on this folder.
- **`--gates anicraft`:**
  - It exits 1 with no reviews ("No such file").
  - It exits 0 with stand-ins RB64 and RB65 holding `accept 95c8649edfbd7d96`.
  - It exits 1 when one stand-in names a hash one digit off ("does not accept").
  - The stand-ins were deleted.
- **`seams <copy>/joins ..`** prints `seams 780 verified`.

### MX1 classes changed in round 3 (all others as in round 2 below)

| MX1 class | Round 3 change |
|---|---|
| Missing side, endpoint or boundary | Fixed cold contours at all four input bounds. The past-end frame is split into the logical and stage views. 239.001 fps covers the APNG millisecond branch. |
| Partial refresh or one direction | Per-band admission (8) on every geometric edit |
| Declaration stands in for consumption | Painted texture keys are bound to the paint. The seed is read from the closed file. |
| Header or canonical field unchecked | Every APNG fcTL delay and the file end. Native file fields under (16). |
| Ambiguous expectation or units | Integer R in milli-steps per second. D(e, n) is pinned. |
| Wrong sink, reopen source or missing positive run | The ordinary placement runs in two processes plus reopens. App playback is uncredited until `obs.presented_frame@1`. |

### Not verified (hypothesis)

- No app, guest, runner, rasterizer or exporter ran. The probe models geometry, receipts, painted keys, APNG delay arithmetic and file seed fields only.
- That the runner can drive egui's input time in the real app, and that look-ahead jobs can be blocked by key before Play starts, is read from source and not run.
- That the stage dispatches frame 21 once at playhead 22 in a cold process follows from `stage_picture`'s clip. It was not run.
- The element ID of E in the scripted fixture is unknown, and e = 3 is only illustrative.
- D(e, n) is a row choice awaiting a kit or owner decision.
- The pixel-threshold witness, tile seams and (17) remain open.

---

**Writer P13 (Opus High), 13 December 2026, 18:19–18:45 UTC.** Proposal only, not committed. Only AC116 changed. Every other line of [anicraft.tsv](anicraft.tsv) equals the installed join (diff: 2 changed lines, one row). [gates-anicraft.tsv](gates-anicraft.tsv) proposes gates **AG1/AC-T1** (stage scrub and app playback) and **AG2/AC-T1** (exports), hash **`559c994cdc1ef01e`**, reviews RB33-ac-review.md and RB34-ac-review.md.

**Answer.** Yes. The template carries over to a host whose output depends on the frame, with three host-specific changes. The comparison domain is vector geometry at each sink's consumed display list, plus pixels. Time adds two cached classes PR071 and AE029 lack: the playhead and the stage clock (fps). The native AniCraft caches are already sound for edits at other frames, so the hard counterexample lives in the plugin result cache the adapter will add, not in the native cache.

## Why AC116

AC116 is Boiler, a seeded per-frame wobble of a contour (`vector.effect`, `anim@1`, status `paper`, in the A1 sample). It is procedural motion applied to keyed input:

- Its output changes with time through the boil step, which depends on the exact tick.
- Its amplitude is a keyed parameter that the host interpolates between keys, so a key at another frame changes the current frame.
- Its input contour is tweened, so it is an upstream input that a cache can omit.

AC074 (motion blur) needs `missing:velocity.keys` and sub-frame evaluation, which AniCraft does not have (below). AC045 and the other ease rows are commands with no per-frame cache.

## What the source says (plugins-anicraft `3466648aa806`)

All tagged **source**. D, E and R are `crates/doc/src`, `crates/engine/src` and `crates/render/src`.

| Fact | Where |
|---|---|
| Evaluation takes whole frames only (`frame: u32`). There is no shutter, motion blur or sub-frame path. A grep for shutter, motion blur and sub-frame in `crates` and `src` finds none. | D/eval.rs:239–307 `evaluate*` |
| A classic tween's progress is `(frame − start)/duration` in f32, eased per property group. Filter lists interpolate with the `filters` group. | D/eval.rs:367–438 `evaluate_tweened`, `Progress::of`. D/filter.rs:874 `lerp_filters` |
| Moving a key re-spans its neighbours: "each span runs to the next key". So moving the key after frame k changes the progress at k. | E/cmds_timeline.rs:604 `move_keyframes`, :710–746 `move_keys` |
| Every edit makes a fresh global `StateId`. Undo restores the old id, so a hit after Undo is correct. | E/history.rs:16–22 `fresh_state` |
| The session display list is cached per (state, scene, frame, open level). The RenderService keys pictures by state, frame, view and onion. | E/lib.rs:1224 `display_list`. E/render_service.rs:363,382 `scene_key`, `frame_key` |
| App playback keeps its own view and presented-frame record. Scrub goes through the same session and RenderService caches as the stage. | src/stage.rs:62–84 `PlaybackView`, `Playback`, `PresentedFrame` |
| PNG and SVG sequences and APNG evaluate the document directly per frame, in parallel batches. They do not use the stage caches. APNG merges a frame equal to the one before it into its delay. | E/cmds_file.rs:971 `export_sequence`, :1006 `export_svg_sequence`. E/anim.rs:342–420 `export` |
| The stage rate is a stored f32 (1–240), turned into p/q by `fps_ratio`. APNG delays are exact fractions of p/q. GIF uses centiseconds. WebP uses whole milliseconds rounded from exact starts. Video passes the rate to an external encoder. | E/anim.rs:77,99,106,135. E/cmds_file.rs:1039 `gif_delays`, :856–882 `export_video`, :1164 `set_stage` |
| SVG writes f32 numbers rounded to 4 decimals. | R/svg.rs:233 `num` |

**Consequence (source → hypothesis).** The native caches key on `StateId`, so a moved neighbour key misses them correctly. The risk is the adapter's plugin result cache. AniCraft's plan asks to extend keys with "evaluated parameters … camera, frame" ([apps/anicraft.md §4](../../../apps/anicraft.md)). A cache keyed on the frame and the governing key's stored parameters looks complete and is wrong.

## The four time decisions

1. **Time is a cached input class.** The closed list contains the playhead frame. On the scrub sink the playhead moves from k* = K₁ − 3 by +1, −1, +2 and −2. It then crosses the key K₁ by +1 and −1 (K₁ − 1 ↔ K₁) and by +2 and −2 (K₁ − 1 ↔ K₁ + 1). Each move is compared. The stage clock (fps) is a second time class in the walk, because it changes the tick of every frame without changing any frame number.
2. **Edits at another frame are an edit class.** The walk changes the amplitude at K₁ and moves K₁, with k* three frames before it. Both leave frame k*'s own key untouched. Fixed witnesses move K₁ by ±1, ±2 and ±3 frames.
3. **Sinks.** Five are credited, each restored and walked on its own:
   - **Scrub:** `timeline.goto`, the session list and FrameCache. Scrub shares its caches with the stage, so it is one sink.
   - **App playback:** separate `PlaybackView` and presented-frame state.
   - **PNG sequence, SVG sequence and APNG.**

   Video launches an external encoder and is uncredited. Onion skin is held off.
4. **Fractional frame time.**
   - **Sub-frame time:** AniCraft has none. `temporal@1`, which carries the shutter, is offered on raster entries only ([apps/anicraft.md §2.2](../../../apps/anicraft.md)). A Boiler build that requires it is refused at bind (case 6). No receipt on this slot may carry a time other than tick(k) of a whole frame.
   - **Where fraction remains:** The only fractional time is a frame's tick at a rate whose period is not a whole number of ticks. The row rounds it once, half to even ([compute.md "Project absolute times to D53 ticks once, nearest even"](../../../compute.md)), from the same p/q as the APNG writer.
   - **Export:** No sink converts frame rate.
   - **Catching the whole-frame guest:** Boil step boundaries fall between frames. That catches the brief's whole-frame guest: holding each step for round(fps/r) frames passes only when the boundaries land on whole frames. The tie rule and admission (4) exclude those draws.

## The row (summary; the row text is normative)

**Oracle B (Boiler v1).** Every quantity is defined at frame k:

- **Tick:** tick(k) = round-half-even(k × 705,600,000 × q/p).
- **Boil step:** n(k) = ⌊tick(k) × r / 705,600,000⌋, with r in thousandths.
- **Amplitude:** a(k) follows the key spans with the span's filters-group ease and holds after K₂.
- **Input contour:** P(k) = C + T₀(1 − k/K₁) before K₁ and C after it.
- **Output:** anchor j is P_j(k) + a(k)·h(seed, v, n, j), where h is the kit's `hash2` at the frozen digest.

A cold bypass capture must equal P(k). The six cases cover:

1. A worked frame: tick 264,600,000, amplitude 8.0 and step 3.
2. The key three frames ahead moved by +1: amplitude 7.538462.
3. fps changed to 23: tick 276,104,348 and step 4.
4. Playback.
5. The three exports: APNG starts at k/24 s, and the held span changes at frames 19 and 21.
6. The `temporal@1` refusal.

The held clause carries the draw, the admission check, the five sinks, the fixed witnesses, the walk, Undo then a third value, the return pass, the closed list and the receipts.

**Gate names (proposed).** AG1/AC-T1 covers scrub and app playback. AG2/AC-T1 covers PNG, SVG and APNG exports. AC-T1 is the time rule this row defines.

**Seams.** AC-03 (`execute_command`, Undo snapshots) and AC-25 (`Easing`, the ease of keyed parameters) are added. Both are product needs. No seam was dropped.

## Feasibility witness (measured)

Probe: `~/.cache/p13-1213/probe/src/main.rs` (dependency-free Rust, no comments, SHA-256 `375c8eecf4c7d74a496004ea44f26f973ad2c88a46c1dee436d27c37e228e928`). It was built with `cargo build --release --offline -j 3` under `~/.cache/p13-1213`. `p13probe witness` printed eight admitted draws from draw seeds 1213 onwards to `~/.cache/p13-1213/witness.txt` (SHA-256 `78ff820b…a5a27e`). The probe's hash is a SplitMix64 stand-in for the kit's `hash2`, which does not exist at the clean kit pin (**hypothesis** that admission rates carry over).

**First admitted draw (draw seed 2167, admitted after 955 tries).** Every drawn value:

| Item | Value |
|---|---|
| Placement seed | `0x1e4f633e19e9ea88` |
| Keys and length | K₀ 0, K₁ 14, K₂ 21, frames 0–24, k* 11 |
| Amplitudes | a₀ 9.310756, a₁ 2.207206, a₂ 11.815939 (a₂ is 0.0034 from binary16 and 0.0041 from the 0.01 grid) |
| Ease, rate, variation | Linear, 10.764 /s, 860 |
| fps | 23 (ratio 23/1, period 30,678,260.87 ticks) |
| Ticks k = 0…24 | 0, 30678261, 61356522, 92034783, 122713043, 153391304, 184069565, 214747826, 245426087, 276104348, 306782609, 337460870, 368139130, 398817391, 429495652, 460173913, 490852174, 521530435, 552208696, 582886957, 613565217, 644243478, 674921739, 705600000, 736278261 |
| Boil steps | 0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,7,8,8,9,9,10,10,11 |
| Walk order | a₁, variation, ease, a₀, translate-K₀, K₁ move, rate, fps |
| Walk values | a₀ 5.553622, a₁ 7.127965, move +2, CubicIn, 9.716 /s, 860→810, T₀ (−2.404104, 2.386762), fps 38 |
| Third values | a₀ 10.823473, a₁ 3.202497, move +1, QuadOut, 9.536 /s, 628, T₀ (−2.440699, −2.460846), fps 43 |

**Admission at this draw.** All 1,024 one-edit transitions, the 18 fixed witnesses, the 9 playhead moves, the Undo-then-third step and the 8 return steps change B by more than 2e-3 units and by at least 0.5 units. The smallest change is **0.505303 units**. Every boil step is at least 1e-6 from a tie for all 9 reachable fps and rate pairs. The step changes inside the held span (frames 22–24: 10, 10, 11).

The other seven admitted draws are 2334, 2521, 5117, 6479, 7022, 10150 and 12920. Their smallest changes range from 0.508 to 0.850 units. They use fps 13, 17, 17, 22, 13, 53 and 29.97. Full values are in `witness.txt`.

## Wrong implementations (measured by the probe over the eight draws)

`p13probe <implementation>` exits 0 for `Reference` (passes all 8 draws) and 1 for every wrong one below. `p13probe all` exits 0 (reference clean, every wrong one fails all 8 draws). The probe models geometry at every sink. It does not rasterize.

| # | Wrong implementation | Class | First failing step on draw 2167 |
|---|---|---|---|
| 1 | **Cache keyed on frame and the governing key's own parameters** (hard counterexample) | key omits neighbour key | scrub, fixed K₁ +1: frame 11 off by 0.371 |
| 2 | Cache keyed on frame number, not tick (stale after an fps change) | key omits clock | scrub, walk fps: frame 11 off by 10.13 |
| 3 | **Cache omitting the input contour** (P04/P06's cache missing the source plane, adapted) | key omits upstream | scrub, fixed translate x +1: frame 11 off by 0.214 |
| 4 | Key move refreshes only frames between the old and new key | partial refresh | scrub, fixed K₁ +1: off by 0.371 |
| 5 | Cache keyed on history length (restored by Undo) | Undo counter collision | scrub, fixed K₁ −1 after the +1 was undone: off by 0.799 |
| 6 | Playback shows the previous frame | wrong delivery | playback first delivery: frame 1 off by 0.504 |
| 7 | APNG merges frames whose pre-effect lists are equal | coalesce before effect | APNG first delivery: frame 22 off by 20.03 |
| 8 | Ticks accumulated from a rounded frame period | clock rounding | receipt tick 122,713,044 at frame 4 (exact 122,713,043) |
| 9 | **Guest holding each boil step for whole frames** (round(fps/r)) | whole-frame time | frame 2 off by 15.31 |
| 10 | Guest assuming 24 fps | wrong clock | frame 11 off by 7.14 |
| 11 | Guest storing the amplitude in binary16 | reduced precision | frame 0 off by 0.0017 (tolerance 1e-3) |
| 12 | Guest rounding the amplitude to 0.01 | grid rounding | frame 1 off by 0.0033 |

Row 9 passes whenever fps/r is a whole number, because n(k) = ⌊k/N⌋ exactly then (arithmetic). The tie rule rejects those draws, since every boundary is then exact, and admission (4) requires separation. Row 11 is the narrowest margin, at 1.7 times the tolerance on the first draw. Admission (4) only requires more than 2e-3 at some frame of the baseline.

## MX1 class checklist

| MX1 class | Closed by | Residual |
|---|---|---|
| Known fixtures admit a lookup | Held draw after freeze, replayed from recorded values, 8 draws (X65, X67 (4), (8)) | A guest recognising the fixed cases 1–6 still fails the held draws |
| Key omits a dependency | Closed list of 9 classes walked on every sink. Wrong 1, 2 and 3 | Held inputs (onion, camera, nested symbols, filters, GPU) are uncredited |
| Partial refresh or one direction | K₁ moves ±1, ±2, ±3 and translations ±1, ±2, ±3 in x and y from the restored baseline. Every frame is compared after every step. Contour anchors every 8 units on four sides. Wrong 4 | Damage inside one 8 px band is pixel-only and not modelled |
| Undo counter collision | Undo then a third value, and undo after each fixed witness. Wrong 5 | Redo is not exercised |
| History boundaries or failed draft | Each walk edit is one native command. A refusal fails the step | No failed-command retry path is tested (not applicable to this slot's edits) |
| Damaged hit hidden by the final mix | Each sink compares the display list its rasterizer or writer consumed, not only pixels. No mask follows the effect | — |
| Legal edit with no observable effect | Admission (2) and (3): more than 2e-3 and at least 0.5 units on every transition | — |
| Value on the rounding grid | Amplitude off the binary16 and 0.01 grids. Rates whose period is not whole ticks. Tie rule. Wrong 8, 11, 12 | Errors below 1e-3 units pass by design |
| Wrong arithmetic within tolerance, zero sign | Tolerance 1e-3 units against offsets of 2–12 units. No signed zero in geometry | Sub-tolerance arithmetic |
| Missing side, endpoint or boundary | Key crossing in both directions, frame 0, the held span after K₂, boil boundaries between frames, contour on all four sides | The stage is 160×120, inside one 256 px tile, so tile seams are not exercised |
| Declaration stands in for consumption | Receipts carry the SHA-256 of the consumed contour bytes and the exact tick, recomputed. Cold bypass capture | No read-capture runner yet (MX1 mechanism 4). No guest echo of its input hash |
| A guard ignores a field | APNG merge compares final pictures (wrong 7). Receipt tick compared exactly (wrong 8) | No writer refusal case on this row |
| Wrong sink or missing positive run | Five sinks restored separately, receipts name their sink, no other sink's hit counts | Video and reopen are uncredited |
| Header or canonical field unchecked | APNG frame starts summed from fcTL delays must equal k·q/p exactly | PNG and SVG headers are not checked beyond file names and numbers |
| Operation outside the declared surface | Only `vector.effect` and `anim@1`. `temporal@1` appears only as a refusal. Native commands are host operations | The key parameter write is adapter work (below) |
| Obligations outside the row | Oracle, draw, admission, sinks, walk and receipts are all in the held clause | — |
| No replayable joint witness | Eight admitted draws with every value listed. The amplitudes are exact at 1e-6 resolution | `hash2` stand-in (below) |
| Ambiguous expectation or units | Units are document units (stage px at scale 1), codes per channel, ticks at 705,600,000/s and seconds k·q/p | Filters-group ease for plugin parameters is this row's choice |
| Fixtures cannot separate algorithms | Admission (4) separates four named guest algorithms | A boil algorithm outside those four may coincide on some draws |

## Validation (measured, 18:34–18:38 UTC)

The joins and gates were copied to `~/.cache/p13-1213/plan/`, with this row installed in the copy. The prebuilt `tools/xtask/target/debug/xtask` was used and not rebuilt.

- `joins docs <copy>/joins` exits 0. Against the installed run the only report changes are AC-03 74→75 and AC-25 11→12. The anicraft summary line is unchanged.
- `--hash anicraft AC116` gives **`559c994cdc1ef01e`**.
- `--gates anicraft` exits 1 without reviews ("No such file"). With two stand-in files containing `accept 559c994cdc1ef01e` in `<copy>/work/` it exits 0 (AG1/AC-T1 1, AG2/AC-T1 1). With a one-digit-changed hash it reports "stale hash". The stand-ins were deleted.
- `seams <copy>/joins ..` reports 780 verified.

## What is not verified (hypothesis)

- No app, guest, runner, renderer or exporter ran. The probe compares geometry only. Pixel tolerances (2 codes) and the 0.5-unit visibility rule rest on arithmetic, not on a render.
- **Adapter work that does not exist yet.** The row assumes the following adapter pieces:
  - a key parameter write for `anim@1` on classic keys;
  - plugin parameters following the tween's filters-group ease;
  - a playback hook that reports each presented frame.

  The owner or lead should confirm the filters-group choice.
- The translation input assumes a drawing-object shape under a classic tween interpolates position linearly. The row checks this with a cold bypass capture and fails the run if it does not hold.
- The kit's `hash2` is not at the clean kit pin `7c9c70be34e1`. The probe uses SplitMix64.
- The fixed-case numbers (264,600,000, 3.8625, 276,104,347.83, 4.0304, 7.538462) are arithmetic checked with awk. The probe's tick list at 23 fps matches 276,104,348.
- My joins copy was taken at 18:34. Other studies' installed files changed afterwards (filmcraft, effectcraft). This proposal touches only anicraft.

## Round 2 (P13b)

**Writer P13b (Opus High), 13 December 2026, 18:53–19:11 UTC.** Proposal only, not committed. Only AC116 changed: `diff` against the installed [joins/anicraft.tsv](../../joins/anicraft.tsv) shows one changed row. New hash **`45e44b06e97b4c23`**. [gates-anicraft.tsv](gates-anicraft.tsv) keeps AG1/AC-T1 and AG2/AC-T1 and names RB34-ac-review.md and RB47-ac-review.md.

**Answer.** Yes. Every finding in [RB33](../RB33-ac-review.md) (F1–F5 and its four smaller notes) and every X67 amendment (10)–(13) now has a deciding clause. The probe fails all 29 wrong hosts and guests, including both hard counterexamples, and passes the reference. The row still runs on plugins-anicraft `3466648aa806`, except for three operations the row names as missing: `missing:anim.key.write`, `missing:placement.seed.set` and `missing:playback.presented.report`. These are now in the operations column. Before, the gate exercised them without declaring them (MX1 "operation outside the declared surface").

### What changed in the row

- **Fixture geometry.**
  - The local contour C has 60 anchors on the rectangle (−80,−40)–(80,40). It is placed at (80,60) with rotation 10°, scale 1.25 × 0.8 and no skew on every key.
  - `Decomposed::compose` is T·R·Shear·S (crates/geom/src/affine.rs:140, **source**). `Affine::rotate` maps (x, y) to (x cos − y sin, x sin + y cos) (affine.rs:29–31, **source**).
  - The document-space contour spans x −24.0375 to 184.0375 (**measured**), so two fixed corners lie outside the 160-unit stage on both sides.
- **Oracle.**
  - The slot consumes document space (sdk.md:1380).
  - P(k) is written out in closed form, including the new path-move class.
  - The hash packing is pinned to compute.md:1480–1486 (below).
- **Cases.**
  - Old cases 1–3 keep their numbers. Case 1's seed is now `0x9E3779B97F4A7C61`.
  - New: a 29.97 fps receipt case, a save-and-reopen seed case, and a playback case bound to `PresentedFrame` with a render barrier.
  - Exports pass `background: true`, and the SVG reference goes through the writer's own `num`.
- **Held clause.**
  - A ninth walk class: `path.move_points` on key K₀.
  - Fixed rates, fixed endpoints, out-of-range refusals and five covering states.
  - The playhead now also goes to 0, K₂, K₂ + 3 and past the end.
  - Save and reopen in three processes.
  - Seed admission and out-of-stage admission.
  - Stated credited ranges and the uncredited sub-tolerance band.
- **Other columns.**
  - Refusal adds "a stage rate outside 1 to 240 fps".
  - Saved adds "the placement seed as a u64".
  - The seams column is unchanged from round 1 (AC-03 and AC-25 added, none dropped).

### Pinned hash (F5)

The row text pins the stream seed s as follows:

- s is the low little-endian u32 word of SHA-256 over three fields: the placement seed as 8 little-endian bytes, the stream ID's length as 4 little-endian bytes, and the stream ID's ASCII bytes.
- The stream ID is `boiler.v1.` followed by v in decimal.
- There is no clock sample, because time enters only through n. compute.md says "Omit time for static streams". **Row choice:** compute.md does not fix the wire framing of the tuple, so this framing is the row's own.

The hash is then h(x, y) = 2·top24(mix32(mix32(s xor x) xor y))/2²⁴ − 1, with x = j and y = 2n + axis.

The probe's SHA-256 gives `ba7816bf…f20015ad` for "abc", which is the standard test vector. For case 1, s = `0x8d75dfdf`.

### Rate set (F4 and the brief)

| Role | Rates |
|---|---|
| Baseline draw | The 23 rates with fractional frame periods (unchanged) |
| Walk and third draws | Those 23 plus **24, 25, 30 and 60** |
| Fixed witnesses on every sink of every draw | **1, 24, 25, 30, 60, 240, 29.97, 23.976 and 59.94**, each from the restored baseline, except a rate equal to the baseline's, which the baseline itself presents |
| Fixed case | 29.97: receipt ticks 47,087,087 at frame 2 and 117,717,718 at frame 5 |
| Refused | 0.5 and 241 (E/cmds_file.rs:158–163, **source**) |

**Measured** with `fps_ratio` (E/anim.rs:75–88): 29.97 → 2997/100, 23.976 → 2997/125, 59.94 → 2997/50. The f32-rate host gives 47,087,088 and 117,717,720.

The tie rule (admission 1) now covers only drawn pairs of rate and boil rate. The fixed rates use the oracle's exact integer floor, with no margin.

### Mapping: each finding to its deciding clause

| Finding | Deciding clause | Probe (first failure) |
|---|---|---|
| **F1** seed kept per session | Case 5 (`file.save_as`, then `file.open` in a fresh process that never calls `missing:placement.seed.set`). The held clause sets the seed once, saves and reopens before the first sink. After the last return pass it saves from process 2 and reopens in process 3. Every receipt carries the drawn 64-bit seed exactly. | `SessionSeed`: case 5, receipt seed `0xb2df…` ≠ `0x9e37…7c61`. `ResaveRederives`: draw 6479, the third process. |
| **Hard counterexample 1:** seed saved, read back as 32 bits | Case 5 names the low word, the high word and the f64 value. Admission (6) requires each of them, and each single-bit flip, to change B by ≥ 0.5 units. The drawn seed has a nonzero high word and is not exact as an f64. | `Truncated32Seed`, `HighWordSeed`, `F64Seed`: all fail case 5. On the fixture each variant changes B by ≥ 17.05 units (**measured**). |
| **F2** local-space contour plus a cache blind to the contour | The held oracle states document space and gives P(k) in closed form. E holds rotation 10° and scale 1.25 × 0.8. Admission (4) separates a guest that adds offsets in local space. The new `path.move_points` class changes the consumed bytes in either space. Each receipt's contour hash must equal the SHA-256 of the cold bypass capture's contour. | `LocalSpace` and `LocalNoContourCache`: case 1, contour hash ≠ bypass capture. `NoInputCache`: fixed translate x +1, off by 0.375. |
| **F3** hook reports the intended frame | Case 6 and the held playback clause. The report is `PresentedFrame.frame` and its keys (src/stage.rs:81–84). The verifier recomputes `frame_key` (E/render_service.rs:382–395). A render barrier on frame m is held until the playhead reaches m + 1, with no sleep. Frame m − 1 must be reported at least twice, and nothing is reported as m before m's tiles exist. A playhead that waits on the barrier fails. | `IntendedFrameReport`: keys ≠ `frame_key` of reported frame 4 (draw 6479, barrier 4). |
| **Hard counterexample 2:** presents k twice, reports the repeat as k + 1 | Same clauses. The repeated picture fails the comparison against frame k + 1's oracle, and k is reported only once. | `RepeatReportsNext` (keys forged to match): frame 4 off by 11.83. |
| **F4** tick from the f32 rate | Case 4 (29.97) and the fixed 29.97, 23.976 and 59.94 witnesses on every draw. Pass probability 0. | `F32RateTick`: case 4, receipt tick 47,087,088 ≠ 47,087,087. |
| **F5** packing unstated | The held oracle pins the packing (above). Admission (4) separates a guest that uses (seed as u32) xor v. Admission (6): every seed bit, the low word, the high word and the f64 value change B. | `LowWordPacking`: case 1, off by 13.93. `DispatchLowWord` (the host hands the guest the low word): case 1, off by 15.19. |
| Bypass capture only at zero translation (A5) | A cold bypass capture in every compared state equals P(k), or the run fails as a host fault. | Reference passes. Covered by the receipt check in the probe. |
| Key-parameter write unnamed (A1) | `missing:anim.key.write`, also in the operations column | — |
| APNG has no background by default | Export case: `file.export_apng` with background true (E/anim.rs:353) | — (not modelled) |
| 24, 25, 30 and 60 never drawn | Walk and third draws, and fixed witnesses | Witness draw 25997's third value reaches a whole-tick rate. The fixed witnesses run on all eight draws. |
| **(10)** covering array | The 24 geometric steps (K₁ ±1, ±2, ±3, translation x and y ±1, ±2, ±3, path move ±1, ±2, ±3) also run from the states 111111000, 111000111, 100110110, 010101101 and 001011011 over the nine classes in walk-list order. Each column is a distinct three-of-five word. The probe checks that all four value pairs occur for all 36 class pairs. Three-class faults and edit-after-edit faults are uncredited. | `EaseHidesTranslateCache` (a cache that keys translation only under a Linear ease): state 111111000, translate x +1, off by 0.444 |
| **(11)** out-of-range input, credited range | Credited ranges: fps 1–240, boil rate 3.000–15.000, amplitude 2–12, frames 0 to K₂ + 3, input anchors in x [−40, 200] and y [0, 120]. The fixed corners of P lie outside the stage. fps 0.5 and 241 are refused. The playhead past the last frame dispatches nothing. | `ClampToStage`: case 1, off by 29.92 |
| **(12)** third value, return pass | Every class has a third value, so the order never needs a redraw. The return pass skips classes already at baseline (none can be) and admits each return step. | Admission measured on 8 draws |
| **(13)** admitted by effect, fixed endpoints, writer transforms | Admission (7): in every compared state some output anchor lies below −1e-3 and some above 160 + 1e-3 after f32 storage. Fixed endpoint samples: fps 1 and 240, boil rate 3.000 and 15.000, a₁ 2.0 and 12.0, frame 0, a key frame (a(K₁) exactly a₁, D/eval.rs:382), K₂ and K₂ + 3. The SVG reference goes through `num` (R/svg.rs:233–239). Pixel references are clipped to the same 160×120 raster. | `ClampAmplitude` (11.99): fixed a₁ 12.0, off by 0.0099. `ClampFps120`: fixed fps 240, tick 5,880,000 ≠ 2,940,000. |
| **(14)** reimported fields | No exported file is reimported. Only the native document is reopened, and every one of its consumed inputs is compared after each reopen. | — |
| CV14: endpoints fixed, never only drawn | See (13) | — |
| CV15: a tolerance witness inside the band | Case 1's anchor 18 has a y offset of −0.001565 units (seed chosen by `p13bprobe pickseed`). Errors that never exceed 1e-3 units, or 2 codes, are declared uncredited. | `FlushSmallOffsets` (flushes below 2e-3): case 1, off by 0.0016. The draws alone catch it in only 7 of 8 draws. |

### Probe (measured)

- **Source:** `~/.cache/p13b-1213/probe/src/main.rs`, SHA-256 `10b2ce1c2b07b5996dcb1b65e19cf856eab9ab446b41593a0d660fde04dd57b9`. Dependency-free Rust with no comments, copied from round 1 and extended.
- **Build:** `cargo build --release --offline -j 3` in 2–3 s, under `~/.cache/p13b-1213` only.
- **What it models:**
  - five sinks, a save and reopen across three processes, and the barrier playback with recomputed keys;
  - the receipt contour hash against the bypass capture;
  - the fixed cases 1–5, the fixed witnesses, the covering states, the walk, Undo then third value, and the return pass.
- **What it does not do:** rasterize. Pixel sinks are compared as geometry.

**Commands and outputs.**

| Command | Result |
|---|---|
| `p13bprobe all` | Exit 0. Output `all.txt`, SHA-256 `2d09aec3…1349ba`. |
| `p13bprobe <implementation>` | Exit 0 for `Reference`, exit 1 for each of the 29 wrong implementations. Output `exits.txt`, SHA-256 `b975a656…6d7b`. |
| `p13bprobe fixed` | Prints the fixed-case numbers in the row. |

**Wrong implementations it fails.**
- Round 1's 12.
- RB33's hosts: `SessionSeed`, `Truncated32Seed`, `HighWordSeed`, `F64Seed`, `ResaveRederives`, `LocalSpace`, `LocalNoContourCache`, `IntendedFrameReport`, `RepeatReportsNext`, `F32RateTick`, `LowWordPacking` and `DispatchLowWord`.
- Guests and hosts for the amendments: `FlushSmallOffsets`, `ClampToStage`, `ClampAmplitude`, `ClampFps120` and `EaseHidesTranslateCache`.

**Admission.** `p13bprobe witness` gives eight admitted draws from seed 1213. Output `witness.txt`, SHA-256 `0ac310cf06df895da8eb9c94eefe5cf7bb1f582cb1c540c1c455ce868c6ca6f2`.
- The draw seeds are 6479, 19638, 21534, 22086, 25997, 26979, 30272 and 30476.
- Baseline rates: 22, 23, 23, 26, 29, 34, 17 and 22 fps.
- Barrier frames: 4, 18, 4, 17, 18, 20, 7 and 4.
- The smallest admitted changes range from 0.518 to 0.801 units.
- About 1 in 3,700 draws is admitted. Most rejections come from round 1's amplitude-grid rule (2,439 of 3,000).

The first draw (6479) in full:
- Placement seed `0x6137c3e96be89f75`.
- K₁ 8, K₂ 14, frames 0–17.
- a 8.175198, 3.821271 and 10.356191.
- Rate 6.700 /s, variation 402, 22 fps.
- Stream seed `0xbe1233f0`.
- Walk order: translate, ease, path, variation, rate, a₁, K₁ move, a₀, fps.

Every other value is in `witness.txt`.

### MX1 classes after round 2

| MX1 class | Closed by (round 2 changes in bold) | Residual |
|---|---|---|
| Known fixtures admit a lookup | Held draws, 8 draws replayed from recorded values | A guest that recognises the fixed cases still fails the draws |
| Key omits a dependency | Nine-class closed list on every sink. **Path class, seed through reopen, contour hash bound to the bypass capture** | Held inputs are uncredited |
| Partial refresh or one direction | K₁, translation and **path** steps ±1, ±2, ±3 from the baseline **and from five covering states** | Three-class faults uncredited |
| Undo counter collision | Undo then third value. Undo after each fixed witness | Redo not exercised |
| History boundaries or failed draft | One native command per edit. **Refused rate edits (0.5, 241) must leave the next delivery unchanged** | No retry after a failed command |
| Damaged hit hidden by the final mix | The consumed display list is compared, not only pixels | — |
| Legal edit with no observable effect | Admission (2), (3) and **(6)** over 2,304 transitions, fixed and covering steps, playhead moves, the barrier pair and seed variants | — |
| Value on the rounding grid | Amplitude off the binary16 and 0.01 grids. **Fixed fractional rates, seed not exact as an f64** | Errors ≤ 1e-3 units uncredited |
| Wrong arithmetic within tolerance | **The case 1 offset −0.001565 sits inside the flush band** | Sub-tolerance errors declared uncredited |
| Missing side, endpoint or boundary | **Fixed endpoints for fps, rate, amplitude and frames, and corners outside the stage on both sides** | One 256 px tile |
| Declaration stands in for consumption | **The receipt contour hash must equal the hash of the bypass capture. The seed is read from reopened documents** | No read-capture runner yet |
| A guard ignores a field | **The playback keys are recomputed.** APNG merge. Exact tick and seed | — |
| Wrong sink, reopen source or missing positive run | Five sinks restored separately. **Two reopens in fresh processes** | Video uncredited |
| Header or canonical field unchecked | APNG fcTL starts. **No reimport, so (14) does not apply** | PNG and SVG headers not checked |
| Operation outside the declared surface | **Three missing operations declared in the operations column** | They need adapter work |
| Obligations outside the row | **Hash packing, P(k), ranges, covering states and barrier rules are all inline** | The wire framing is the row's choice |
| No replayable joint witness | Eight draws with every value, the fixture's seed and stream seed, and anchor-0 numbers | — |
| Ambiguous expectation or units | **Document space stated**, units, ticks and seconds | The filters-group ease is an owner decision |
| Fixtures cannot separate algorithms | Admission (4) now separates six named guests | Other boil algorithms may coincide on some draws |

### Validation (measured, 19:06–19:08 UTC)

The joins and gates were copied to `~/.cache/p13b-1213/plan/`, with this row and gates file installed. The prebuilt `tools/xtask/target/debug/xtask` was used and not rebuilt.

- **`joins docs <copy>/joins` exits 0.** Against the unmodified copy only three things change in the report:
  - the anicraft line, where missing_operations goes from 51 to 54 (the three declared operations);
  - AC-03 goes from 74 to 75;
  - AC-25 goes from 11 to 12.

  The same row without the `missing:` operations validated too (hash `a7bd54596d1cae51`). Its only report changes were AC-03 and AC-25.
- **`--hash anicraft AC116`** gives **`45e44b06e97b4c23`**.
- **`--gates anicraft`:**
  - It exits 1 without reviews ("No such file").
  - With stand-ins `RB34-ac-review.md` and `RB47-ac-review.md` holding `accept 45e44b06e97b4c23` in `<copy>/work/`, it exits 0 (AG1/AC-T1 1, AG2/AC-T1 1).
  - With one stand-in changed by one digit it exits 1 ("does not accept").
  - The stand-ins were deleted.
- **`seams <copy>/joins ..`** reports 780 verified.

### Not verified (hypothesis)

- No app, guest, runner, renderer or exporter ran. The probe models geometry, receipts and presented-frame records only.
- **Adapter work that does not exist yet.** The row's three `missing:` operations, and a cold bypass capture in any compared state, are adapter work.
- **From source only:**
  - `PresentedFrame.keys` are the tile keys of `frame_key` (RB33 read this; I read src/stage.rs:74–84 only);
  - `path.move_points` maps a stage delta through the inverse transform (E/cmds_path.rs, `move_points`);
  - `timeline.goto` keeps a frame past the end (E/lib.rs:1292–1297).
- The "playhead reaches m + 1 before frame m + 2 starts" rule assumes the runner can read `PlaybackView`'s playhead. It was not run.
- **Row choices:**
  - The hash wire framing.
  - The choice of fixture seed, so that case 1 has a small offset.
  - The test-only seed seam. A reviewer may prefer to read a derived seed from the first receipt.
- Admission rates are measured with the pinned hash, but only from seed 1213 onwards.
