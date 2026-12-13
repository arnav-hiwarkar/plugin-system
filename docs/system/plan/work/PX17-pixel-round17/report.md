# PX17 · EffectCraft AE029 · Round 17 · 13 December 2026 UTC

**Additional fault controls.** Evict the oldest grey sibling on creating a third child, then recompute the right image with the newest child's input digest. Alias same-class children only at the first edit or only at the seventh edit. Keep the intermediate picture on the second counted Redo of a split return. Show the second Undo result on a third consecutive single Undo. Each fault must fail on its first wrong delivery.

**Result [measured model].** Submit [AE029](effectcraft.tsv#L30) `3422376312644699` for [CV28 and CV29](gates-effectcraft.tsv). Only the acceptance cell changes. The pinned f32 model passes the new admission. The reference history passes all 8,793 additional replays per input set. Each of the five [CV27 hosts](../CV27-gates-confirm.md#L59) fails. Removing its distinguishing cases lets each pass. The [catalogue](catalogue.tsv) keeps all 823 original lines and adds 13. The probe rejects all 836. PR071 stays at `872123ef68256186` with its existing reviews and catalogue. No live delivery credit.

## CV26 · Where to measure the endpoints

**Source.** Paths here and below start at `plugins-effectcraft@c365cc90aa69/crates/`. Use the [N2](../N2-writer-path.md#L74) software project at 32 bpc with linearised Rec.709 working space, Rec.709 output, Rec.709 footage profile, Interpret As Linear Light on, Preserve RGB and invert off. No proxy, fields or blending. The footage profile matters because managed footage without a profile defaults to sRGB.

1. `project/src/footage.rs:338–341` selects linear interpretation. `render/src/color.rs:67–92` selects stored float levels, the footage curve and the conversion into working space. `render/src/pipeline.rs:1044–1067,1340–1369` calls `interpret_pixels` before resampling.
2. `render/src/frames.rs:54–71` divides associated RGB by alpha a when a>1e−6 and uses +0 otherwise. For each resulting c compute E = copysign(abs(c).powf(1f32/2.4f32),c) × a. Keep alpha. `render/src/pipeline.rs:1098–1115` and `render/src/color.rs:287–299` then use d = E/a for a>0, W = copysign(abs(d).powf(2.4f32),d) × a. Keep E for a≤0. `color/src/space.rs:105–129,222–226,324–341,354–367` selects Gamma24, decode only, same primaries, no matrix. Round at every f32 operation, including the division in the exponent.
3. **[Ingress]** tests authored grids, ranges and exact fixed samples on independently decoded associated source words. Record and compare each of source, E and W bitwise. Apply the mask, placements, coverage discriminators and crop to W. The direct guest ramp and bypass operands enter at their own boundaries. C1–C5 spot ratios have the existing 1e−5 absolute linear tolerance. The independent exact comparisons still apply.

**Measured on x86_64 GNU/Linux, glibc 2.44.** The old exact working-10 test fails even with the right input. Adjacent encoded words `40270cd0` and `40270cd1` decode to `411fffff` and `41200001`. The red cluster at x=60..62, y=60 px reaches 10.000000953674. The grey at (14,84) px reaches the predecessor of the nominal word. The owner and replacement companion at level 2 also change. The probe uses that interpreted 2 in the stack and native corner and ring tests. These are measurements for the frozen target. On another target the runner must regenerate the expected words from the pinned operations.

| Source level or use | Decoded | E | W |
|---|---|---|---|
| Clear RGB and black | 00000000 | 00000000 | 00000000 |
| 1 | 3f800000 | 3f800000 | 3f800000 |
| Red and green low | bf000000 | bf3fc887 | bf000000 |
| −0.25 at alpha 0.5 | be800000 | bebfc887 | be800000 |
| 0.5, also N2 green and blue | 3f000000 | 3f3fc887 | 3f000000 |
| 0.95 grey | 3f733333 | 3f7a9636 | 3f733332 |
| (17,81) px red and blue | 3f001000 | 3f3fd284 | 3f001001 |
| (17,81) px green | 3f003000 | 3f3fe67b | 3f003000 |
| 2 | 40000000 | 3faadc08 | 3fffffff |
| 4 | 40800000 | 3fe411f0 | 40800000 |
| 4.5 | 40900000 | 3fef8ac7 | 40900001 |
| 5 | 40a00000 | 3ffa4ad3 | 40a00000 |
| 5.5 | 40b00000 | 4002374d | 40b00000 |
| 6 | 40c00000 | 4007060a | 40c00000 |
| 6.5 | 40d00000 | 400b9a4c | 40d00002 |
| 7 | 40e00000 | 400ffb0c | 40dfffff |
| 7.5 | 40f00000 | 40142e03 | 40efffff |
| 10, also both N2 impulses | 41200000 | 40270cd1 | 41200001 |
| Faint Z | 3f800d20 | 3f800578 | 3f800d20 |
| Weak at 0.337 | 3f801181 | 3f80074b | 3f801181 |
| Weak at 0.353 | 3f8010b7 | 3f8006f7 | 3f8010b8 |
| Weak at 0.383 | 3f800f67 | 3f80066b | 3f800f68 |

Alpha words at all three stages for 0, 0.25, 0.4, 0.5 and 1 are `00000000 3e800000 3ecccccd 3f000000 3f800000`. The [appendix](#line-words) gives every dense-line value. On N2 at (25,24) px the model gives (red,alpha) = (0.50000006,0.50000006) after A at 0.50, then (0.76388896,0.63194454) after B at 0.25, (1.0277779,0.76388896) after changing B to 0.50 and (0.76388896,0.63541675) after changing A to 0.25. A bypass leaves this neighbour dark.

**Precision [Conversion].** Inject opaque linear `3e423d3b` on each RGB lane at the output transform. The model observes `3f001001 → 3801`. A wide transfer and one final f32 cast give `3f001000 → 3800`. The exact encoded triple `3f001000 3f003000 3f001000` still gives `3800 3802 3800` at the direct packer. As footage its W would pack directly to `3801 3802 3801`. With the required output encoding the isolated unchanged triple packs to `39ff 39ff 39ff`. Keep both finite repair paths and the EXR floor. [CV26 source checks](../CV26-gates-confirm.md#L15) cover `render/src/pipeline.rs:734–746`, `ui-egui/src/frames/f16.rs:29–58`, `frames.rs:936–942,2041–2049` and `export/src/lib.rs:433–467`.

**Other CV26 checks.** [Padding] fixes the [ambiguous seam anchor](../CV26-gates-confirm.md#L33). For example, after y reflection the lit row is y=55 px. A 23×27 px grid uses (46,27) px instead of (23,54) px. Of 200 grid and pose pairs, 60 moved from the preferred anchor. All 1,600 placements have clear support and all eight cross-tile directions per grid and pose. [Tiers] retains 15 trials per route. Serial picture reads drop the four unnamed channels. Channel RAM stays outside credit and its six short or stale injections remain mandatory. See [PX16](../PX16-pixel-round16/report.md#cv24--pinned-positives) and [CV26](../CV26-gates-confirm.md#L17).

## X71 · Which commands and state pairs are covered

**Source and workflow.** Edit a mask and two ordered placements of the supplied-pixel [`raster.effect`](../../../sdk.md#L80), permission family none. Check the CPU layer and composite on the software preview and both ZIP float EXR paths. `render/src/pipeline.rs:1469–1497,1656–1673` joins `masked_source`, layer lookup and effect dispatch. `render/src/masks.rs:99–117,256–268,300–345` uses one linear box pass with radius r=1,2,3 for 2,4,6 px horizontal feather. The walk puts the other mask edges 4 px beyond the frame. `engine/src/cmd/layer/replace.rs:50–100` edits only the source for these matching silent items with the label “Replace Layer Source”. Preload all alternatives before saving and opening the baseline. A no-op guest leaves clear neighbours dark. A stale host can restore the right document and show the previous picture once.

**Source.** `engine/src/cmd/edit.rs:965–966,1052–1104` exposes native singles and goto, and `cmd/app_more.rs:87–107,733` exposes counted commands. `history.rs:4–12,47–55,157–187,191–229,279–368` keeps abandoned futures and rebuilds the active line. IDs persist while snapshots are retained. The list index can change after a switch. Use a fresh listing for each index. Position i is the number of edits from the root. The listing's depth field is branch indentation. On an internal target the continuation becomes Redo. Keep at least 16 levels, no merged gestures and no unrelated operations. Every target is valid. No request occurs inside a command.

**Coverage [Walk], [Branches], [Cursor], [Switch].**

- Retain the ordered two-edit tests for 7×6 distinct classes, isolated checks on six covering states, both seventh-edit forks and original reverse returns. For each of the seven possible isolated edits the six columns of the other classes have weight three and begin with zero. Distinct columns give both unequal settings. Two triples among the five remaining positions intersect, so all 15 column pairs also contain 11. Every strictly nested pair of binary states has three choices per class less the equal pairs, 3⁷−2⁷=2,059. These include 7×64=448 one-edit edges.
- For siblings use 7×7 ordered class pairs, both directions, two addressing modes. The diagonal uses different values under the same label. On each original seventh-edit fork visit the discarded tip U and return to V before making inverse edits. Also run independent three-child forks at the root for every class and at both seventh-edit forks. From T follow U,V,U,T,V,T. This reaches all six directed edges and visits the oldest first.
- For each of seven rotations test every ordered pair among positions 0..7 except equal positions. Use counted history, signed goto, goto by id, goto by refreshed index and at unit distance native single commands too. Back uses `{steps:k}` or goto `{steps:−k}`, forward uses `{redo:k}` or goto `{steps:k}`. Each rotation puts every class at each fixed edit position across the seven runs. The 56 directed transitions × 4 paths plus 14 single steps give 238 replays per rotation. Include split returns and the separate seven singles in each direction.
- Repeat immediately after a branch switch for lengths 3 and 7. The root belongs to both lines, so a switch can land at positions 1..L only. Every such origin has L destinations on the new line. For length L this is 4L² + 2L−1 tests, times two line orders, two switch methods and seven rotations. At L=3 this includes switch to 3, Undo 2 to 1 and Redo 2. It also includes switch to 1 then partial Redo 1, then Redo 1. Each independent replay builds and observes both lines. The labels and levels below make the two final pictures distinct.
- Count 98 two-child root cases, 14 three-child root cases, 8 seventh-edit cases, 7×(238+1) linear cases and 28×(41+209) switched cases. Total 8,793. The additional schedule includes the prior sibling checks. It costs 129,312 first deliveries per input set before multiplying by routes, tiers or poses. This is a test plan cost, not a throughput measurement.
- Measure the maximum absolute channel difference on the final placed, cropped composite at n for **every** pair of distinct value states in each replay. Repeated visits to the same state must match its reference. In the model, 73 distinct pictures gave 640 distinct pairs in this schedule, minimum 0.002247810364 linear, including the new branches. The separate 2,059 nested pairs have minimum 0.011258214712. Both exceed 2e−5. The prior top versus the replacement differs by 0.781580924988 on the fixed case. The previously tested different-class siblings still differ by at least 0.006274700165.

**Products.** Repeat the schedule for each applicable route, sink and tier. Check first and subsequent uses, including the active native stack, via [RN2](../RN2-runner-contract.md) and [RN2r](../RN2r-review.md#L56). Keep the eight poses × five plates × 289 shifts, both policies per active side, all 25 grids with each direction, all 30 strengths on the entire ramp, and scalar × lane bypasses. No factorisation is assumed for untested products. The precise residuals below apply even where a full test would be expensive.

## CV27 · Failures and ablations

**Measured.** The probe builds a tree of immutable seven-value states, an active line and a cursor. An edit stores the old continuation as a branch. An addressed switch rebuilds the path and continues along the selected child's unique suffix in these trees. List indices are regenerated with the active child first. A separate reference keeps snapshots of the paths built by edits and restores the saved path on a switch. The probe checks destination, active continuation and first returned value state. It computes full reference planes once per value state and checks each distinct pair before using the state labels. A wrong picture counts only if that pair passed the margin check. The digest-only case compares actual SHA-256 values. The model uses one transition for commands with the same semantics. Live trials must use the separate native paths.

For each wrong host count replays with at least one bad first result. Run the same model again after removing the indicated cases. “Pass” in the last column means zero failures on all remaining replays. Each row reproduced on the fixed, weak and eight supplementary sets.

| Finding and failure | Closing clause | Failed of 8,793 | Removal and result |
|---|---|---:|---|
| [F1 / W3](../CV27-gates-confirm.md#L71) reads a goto picture by parent and label | [Walk] discarded tip and [Branches] same-class siblings | 36 | Remove all same-class switches, pass 8,757 |
| F2 / W1 pushes or pops a picture per command regardless of distance | [Cursor] partial Redo after a longer Undo | 630 | Remove partial returns including the single-step chain, pass 6,196 |
| F3 / W2 measures Undo from the tip | [Cursor] and [Switch] issue Undo below the tip | 3,549 | Remove below-tip Undos including the chain, pass 5,244 |
| F4 / M0b serves the snapshot most recently seen at the requested depth on Undo of at least two | [Switch] reactivates the first line after observing the second | 1,792 | Remove switched command replays, pass 1,793 |
| F5 / W4 serves the tip on any Redo | [Cursor] and [Switch] compare even a nonterminal Redo | 2,597 | Remove partial returns including the chain, pass 6,196 |
| Evict oldest grey sibling, use stale digest | [Branches] T→U and [Custody] | 2 | Remove three-child cases, pass 8,775. Keep them but omit the digest check, pass 8,793 |
| Alias only the discarded seventh result | [Walk] goto after both forks | 8 | Remove seventh-edit switches, pass 8,785 |
| Alias only at root | [Branches] diagonal and three-child root cases | 28 | Remove same-class root switches, pass 8,765 |
| Return the intermediate picture on second counted Redo | [Cursor] split return through the tip | 595 | Omit completion after partial Redo, pass 8,793 |
| Third consecutive native Undo keeps second picture | [Cursor] seven singles each way | 7 | Remove the chain, pass 8,786 |
| Reference | All | 0 | Pass in every removal run |

**Hard counterexample.** On the fixed stack create grey children at (15,85), (15,84), (14,85) px, returning to the parent between edits. T evicts U's picture. Both goto modes request U immediately. At A the independently masked, row-major RGBA32F input for U hashes to `024368399e2c928356a6f8ca81a9034d7e68e14dc69bc6c3eea4e1682e36eca7`. T hashes to `2f27160e62463f85657ec0ff27a006669867432901283d980151227eaf0519f1`. The two inputs to B also hash differently. A recomputation returning U's exact pixels with T's digest fails on both first visits. A purely private stale digest with no effect on a mediated observation remains outside credit.

**Latent positive-control issue [Admission], [Tiers].** [CV27](../CV27-gates-confirm.md#L82) and [CV23](../CV23-gates-confirm.md#L68) identify the same-stamp problem. `render/src/disk_cache.rs:1015–1050,3310–3314` checks recorded files and explicitly tests that a same-length rewrite with restored mtime can hit. Before a live run the positive control needs the integration's independent current-content check with the reference guest on the pin. Verify rejection of stale reuse and separately successful fresh changed-source output. Retain every same-stamp fault. [F6](../CV27-gates-confirm.md#L76) concerns consecutive single commands in FilmCraft's declared residual. It changes neither that row nor this EffectCraft catalogue.

## Replay from repository data

**Fixed inputs [measured].** Reconstruct N2 from [N2 line 74](../N2-writer-path.md#L74). For H start clear at 128×96 px, 25 fps, associated linear Rec.709 D65 RGBA32F, square pixels, no offsets. Coordinates are zero-based (x,y) px. Store nearest f32 ties even. A lone level is red with alpha one and other colours zero. Let i=0..4 index P0,P1,P2,Q,P′. Set n=0, s=(0.337,0.353,0.383), with both replacements at s₀. Use tiles 23×25 px and the following decoded source samples.

| Feature | Exact recipe |
|---|---|
| Edges | At (0,10),(127,20),(10,0),(20,95) rotate [4,5,6,7] left i places on i=0..3. For i=4 use [4.5,5.5,6.5,7.5]. |
| Cluster | At (60,60),(61,60),(62,60) put 10. Black alpha 0.4 at (61,61). |
| Signed and faint | At (12,70) put 4. Put opaque red −0.5 at (11,70) and opaque green −0.5 at (13,70). P0 also has (−0.25,0,0,0.5) at (27,70), 2 at (28,70), and Z at (110,70). Z is 1+0.000135/0.337 rounded once. |
| Owner | Respective corners (46,25),(23,25),(69,25),(92,25),(46,50). At relative (−1,−1) put 2 and at (2,−1) put 4. For the walked stack replace the latter with 2 at (−2,−1). Apply interpretation after authoring. |
| Grey and triple | Grey (14,84) has opaque RGB 0.95 for P0 and 0.50 elsewhere. At (17,81) put opaque RGB (0.500244140625,0.500732421875,0.500244140625). |
| Dense lines | Fill y=40 then x=76, with the column taking the intersection. Let j=x on the row and j=128+y on the column. Use k=(37j+11i+phase) mod 1019 and red 1+(16384+16k+7)/65536. Fix phase 0 for fixed and weak inputs. |
| Weak exceptions | Replace only (119,40) and (76,1) with the plate's weak word above. Scan f32 words upwards from 1 to the first whose W gives (W−1)×(s/9)>f32(2e−5). Verify the predecessor fails. |
| Seam construction | Remove Z. For each posed grid pick the first clear anchor under [Padding] with the preference above. Move Z alone to (−1,−1),(0,0),(−1,0),(0,−1),(−1,5),(0,5),(5,−1),(5,0) relative to it in separate trials. For the separate ring tests on clear use p=(u if dx<0 else u−1, v if dy<0 else v−1) for unit direction (dx,dy). Use 2 at p+d then also p+2d. |

**State digits.** Start at the zero-turn two-placement stack with the following levels. Each listed U is the ordinary binary edit. The separate A-only strength is 0.383. Grey offsets are relative to (14,84) px. For the fixed and weak sets use order 4105362 and V opacity 0.64 (f32 `3f23d70a`).

| Digit | Class | Baseline | U | V | T |
|---:|---|---|---|---|---|
| 0 | A | 0.337 | 0.362 | 0.343 | 0.348 |
| 1 | B | 0.353 | 0.392 | 0.373 | 0.387 |
| 2 | Opacity | 0.70 | 0.76 | Draw below | 0.80 |
| 3 | Mask edge x in px | 46 | 43 | 44 | 45 |
| 4 | Horizontal feather in px | 0 | 2 | 4 | 6 |
| 5 | Translation in px | (0,0) | (−1,1) | (−1,−1) | (1,1) |
| 6 | Grey move in px | (0,0) | (1,1) | (1,0) | (0,1) |

**Generator and every supplementary draw.** Only phase, V opacity and order vary. The table gives every varying input and the measured maximum channel change from the discarded tip to its replacement. Use SplitMix64 with unsigned 64-bit wrapping and logical shifts. For each output add 0x9e3779b97f4a7c15 to state, copy state to z, set z=(z xor (z≫30))×0xbf58476d1ce4e5b9, then z=(z xor (z≫27))×0x94d049bb133111eb. Return z xor (z≫31). For pick(m) reject outputs less than 2⁶⁴ mod m and take the first retained output mod m. For j start afresh at 0xAE029000+j. Draw phase with pick(1019), then opacity in hundredths with 60+pick(10). Start with digits 0134562. For i=5 down to 1 swap positions i and pick(i+1). Opacity stays last in this experiment.

| j | Phase | V opacity | f32 word | Order | Tip change, linear |
|---:|---:|---:|---|---|---:|
| 0 | 372 | 0.65 | 3f266666 | 4560132 | 0.716449260712 |
| 1 | 244 | 0.69 | 3f30a3d7 | 6134502 | 0.455922126770 |
| 2 | 163 | 0.63 | 3f2147ae | 3140562 | 0.846712589264 |
| 3 | 597 | 0.68 | 3f2e147b | 5031642 | 0.521054267883 |
| 4 | 303 | 0.69 | 3f30a3d7 | 0561432 | 0.455922126770 |
| 5 | 195 | 0.67 | 3f2b851f | 0365412 | 0.586185932159 |
| 6 | 212 | 0.63 | 3f2147ae | 1360542 | 0.846712589264 |
| 7 | 79 | 0.62 | 3f1eb852 | 5603142 | 0.911844730377 |

**Admission order.** Check decoded source words, counts, grids, placement, clearance, reserved squares and legality of strengths and edits. Compute E and W. Check signs, partial-alpha gain, faint neighbour, cluster, borders and pairwise-different plates. Locate clear anchors per pose. Build the 128 binary states in increasing bit-mask order. Apply coverage per [Planes] and [Coverage v1](../../../../redesign/pair/README.md#L39), summing excess in row order in f32 before multiplying by s/9. Check nested differences, sibling and branch pairs, Undo, third values and returns, the six covering states and the 64 aligned grey pairs. Then check the direct ramp gaps, padding per crop, corner policies, crossed bands, single-axis movements and local seam discriminators. Apply all strict thresholds in the row. Abort this reproducibility experiment on a failed assertion. No redraw occurred. Catalogue checks can fail the probe but never influence selection. The eight restricted examples show model feasibility. A live run still needs a frozen proposal law, separate independent sampling until each of eight admissions, all input bytes and hashes, and replay from the complete recorded values.

**Converter complements.** Restart SplitMix64 with 0x15029, 0x25029 and 0x35029 for output, packing and EXR respectively. For each of 12,288 row-major sites draw alpha then R,G,B. Reinterpret each low 32 bits as f32, discarding until the value is in [0,1] for alpha or [−65536,65536] for RGB. Use RGB opaque and alpha separately on black. The scratch model runs all three streams through its half comparison and finite output and writer checks. These complements never rescue a fixed fault. The independent direct ramp uses the stated f32 bounds interpolated in f64 then rounded to f32, alpha (i+1)/1376. Reproduce the unchanged FilmCraft regression controls and their eight original draws from [PX16](../PX16-pixel-round16/report.md#generator-and-all-16-supplementary-draws).

## Probe output and limits

**Measured.** Rust 1.99.1, dependency-free probe in `~/.cache/px17-1213/`. SHA-256 of the output of `LC_ALL=C sha256sum Cargo.toml Cargo.lock src/*` in bytewise filename order is `c4658b77d1a55479934b2f7d15f3364031c362d8c1a5cf4c8f097d19342b85ae`. The history extension alone is `2cdd03e7316a8cd5a87aea5c46a32dea9573b082e8677c09ee126c39996caf6c`. From scratch run `TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 -- --samples` with the supplied catalogue copied to scratch. Exit 0. Independent reimplementation via libm powf and a second generator matched all 1,019 dense-line triples, opaque levels and eight AE029 draws.

~~~text
ingress n=5 cluster 10.000000953674 faint 0.000014998119 output 3f001001/3801 wide 3f001000/3800
anchors 1600 placements 60 moved
42 isolated Redo detections
84 sibling switches min 0.006274700165, all seven classes crossed at each depth 2..7
history 2059 comparable state pairs min 0.011258214712, 42 ordered pairs + 720 full orders, 5 faults 762/762 each, old Redo misses 720/720
extension 8793 trials 129312 deliveries 73 pictures 640 pairs min 0.002247810364 switch 0.002247810364 failures [36, 630, 3549, 1792, 2597, 2, 8, 28, 595, 7, 0]
1376 pitch-3 samples × 30 strengths, max RGBA gaps [0.007637024, 0.001054585, 0.00069093704, 0.00072675943]
including transposed and four orientations: 51680 active, min 0.009429097176
132 edge bands min 0.322168529034, 24 axis changes min 4.899999141693
25 grids, 200 isolated faint positions, 200 two-ring directional checks
253952 half probes, both parities in 31 magnitude groups per sign, 65536 raw words, 2048 repaired
last finite EXR magnitude 0x5a214508
468 mutually distinct catalogue IDs rejected
all fixture checks passed and catalogue matches byte for byte
~~~

This excerpt uses the fixed input. The 84 switches and 720 permutations are inherited model checks, counted separately from the new schedule. In the weak case the minimum active padding difference was 0.000020001084 linear. The fixed P0 guest agreed with a separate f64 calculation within 0.000000953674 linear. The EXR scalar model checked 2,884 finite cases and measured maximum P0 round-trip error 0.000001907349 linear. Each of OLD_GRID, NO_REDO, NO_JUMP, MOVE_TIE, RAM, OMIT_MIN_NORMAL and OPAQUE alone caused exit 101. They respectively restored the impossible exact working endpoint, missed PR071 stale Redo, missed AE029 stale Undo two, moved a tie, expected four retained channels when zero survived, missed a smallest-normal half fault and lost the partial-alpha gain. The first two FilmCraft controls to trip in this list stop the combined run before AE029.

**Catalogue.** SHA-256 `2d816d292084f1f8c12d3c668ce163480366602007ba10c603e676095307f24d`. The model measures numeric disagreements or incompatible observations, including explicit host fault controls. It checked the same catalogue byte for byte on the fixed and weak sets and all eight supplementary sets per study. The mandatory fixed failures give zero modeled pass probability for these faults under the specified observation assumptions. No estimate follows for uncatalogued live faults.

| Study | Plate | Host | Total | Added |
|---|---:|---:|---:|---:|
| AE029 | 345 | 123 | 468 | 13 |
| PR071 | 302 | 66 | 368 | 0 |
| Total | 647 | 189 | 836 | 13 |

**Scratch validation.** From plugins-home with X=`tools/xtask/target/debug/xtask` and S=`~/.cache/px17-1213`, copy the installed joins and gates directories, plus CV26 and CV27 under S/work. Replace only the EffectCraft study and manifest in the copies. Both `$X joins docs` and `$X joins docs "$S/joins"` produced identical 787-line reports, SHA-256 `a6237bc953316373348477853ade32ddc346970af62ce8ce56000080f084a17c`. The only cell difference was AE029 acceptance. `$X joins docs --gates effectcraft "$S/joins"` exited 1 with eight missing-review diagnostics across E4, E6, E7 and E8. It exited 0 with scratch CV28 and CV29 each containing only `Verdict AE029: accept 3422376312644699`. Both stand-ins were deleted. The equivalent FilmCraft command exited 0 and matched the installed gate output byte for byte. `$X seams "$S/joins" ..` printed `seams 780 verified`. The two real reviews are still required.

**Uncredited.** No app, plugin, guest module, installed profile, RN2 mediator, cache hit, GPU presentation, EXR file round trip or actual Undo command ran. The model checks arithmetic and observable fault discrimination. It does not certify host labels, hit feasibility, live cost, actual ABI path, timing, private evictions, provenance, same-stamp invalidation or file custody. Keep X69 open. No general coverage for unlisted tiers, wall-clock paths, EXR channel RAM, alternate histories, forks at arbitrary prefixes, larger sibling sets, switching from an interior cursor on the abandoned line, other path mixtures or longer lines outside the specified returns. Unproved axis pairs and faults needing at least three axes remain uncredited beyond explicit cases. This includes arbitrary strength and shift pairs, grid and edit pairs, narrow bands, arbitrary content triggers, errors always under the margins, other extents or colour domains, wide blur and dirt. No external research.

## Line words

**Measured.** For the line generator above each record is k, decoded source, E and W in hexadecimal f32. This includes every possible phase residue. Records use one ASCII space per separator and LF after each row. SHA-256 of the complete block contents is `931b6f8db9747b62d65eeb3f8100dad4220e015d73d193a396e1cd6e6eef59d4`.

~~~text
0 3fa00380 3f8c7a10 3fa00381
1 3fa00b80 3f8c7cfd 3fa00b81
2 3fa01380 3f8c7fea 3fa01381
3 3fa01b80 3f8c82d7 3fa01b81
4 3fa02380 3f8c85c3 3fa0237f
5 3fa02b80 3f8c88b0 3fa02b80
6 3fa03380 3f8c8b9d 3fa03380
7 3fa03b80 3f8c8e89 3fa03b7f
8 3fa04380 3f8c9176 3fa04380
9 3fa04b80 3f8c9462 3fa04b7f
10 3fa05380 3f8c974f 3fa05381
11 3fa05b80 3f8c9a3b 3fa05b80
12 3fa06380 3f8c9d27 3fa06380
13 3fa06b80 3f8ca013 3fa06b80
14 3fa07380 3f8ca2ff 3fa07380
15 3fa07b80 3f8ca5eb 3fa07b80
16 3fa08380 3f8ca8d7 3fa08380
17 3fa08b80 3f8cabc3 3fa08b81
18 3fa09380 3f8caeae 3fa0937f
19 3fa09b80 3f8cb19a 3fa09b80
20 3fa0a380 3f8cb485 3fa0a37f
21 3fa0ab80 3f8cb771 3fa0ab81
22 3fa0b380 3f8cba5c 3fa0b380
23 3fa0bb80 3f8cbd47 3fa0bb7f
24 3fa0c380 3f8cc032 3fa0c37f
25 3fa0cb80 3f8cc31e 3fa0cb81
26 3fa0d380 3f8cc609 3fa0d381
27 3fa0db80 3f8cc8f3 3fa0db7f
28 3fa0e380 3f8ccbde 3fa0e37f
29 3fa0eb80 3f8ccec9 3fa0eb80
30 3fa0f380 3f8cd1b4 3fa0f381
31 3fa0fb80 3f8cd49e 3fa0fb80
32 3fa10380 3f8cd789 3fa10381
33 3fa10b80 3f8cda73 3fa10b80
34 3fa11380 3f8cdd5d 3fa1137f
35 3fa11b80 3f8ce048 3fa11b81
36 3fa12380 3f8ce332 3fa12381
37 3fa12b80 3f8ce61c 3fa12b81
38 3fa13380 3f8ce906 3fa13381
39 3fa13b80 3f8cebf0 3fa13b81
40 3fa14380 3f8ceed9 3fa1437f
41 3fa14b80 3f8cf1c3 3fa14b80
42 3fa15380 3f8cf4ad 3fa15381
43 3fa15b80 3f8cf796 3fa15b7f
44 3fa16380 3f8cfa80 3fa16381
45 3fa16b80 3f8cfd69 3fa16b80
46 3fa17380 3f8d0052 3fa1737f
47 3fa17b80 3f8d033c 3fa17b81
48 3fa18380 3f8d0625 3fa18381
49 3fa18b80 3f8d090e 3fa18b81
50 3fa19380 3f8d0bf7 3fa19381
51 3fa19b80 3f8d0ee0 3fa19b81
52 3fa1a380 3f8d11c8 3fa1a37f
53 3fa1ab80 3f8d14b1 3fa1ab80
54 3fa1b380 3f8d179a 3fa1b381
55 3fa1bb80 3f8d1a82 3fa1bb80
56 3fa1c380 3f8d1d6b 3fa1c381
57 3fa1cb80 3f8d2053 3fa1cb80
58 3fa1d380 3f8d233b 3fa1d37f
59 3fa1db80 3f8d2623 3fa1db7f
60 3fa1e380 3f8d290c 3fa1e381
61 3fa1eb80 3f8d2bf4 3fa1eb81
62 3fa1f380 3f8d2edc 3fa1f381
63 3fa1fb80 3f8d31c3 3fa1fb7f
64 3fa20380 3f8d34ab 3fa20380
65 3fa20b80 3f8d3793 3fa20b80
66 3fa21380 3f8d3a7a 3fa2137f
67 3fa21b80 3f8d3d62 3fa21b80
68 3fa22380 3f8d4049 3fa2237f
69 3fa22b80 3f8d4331 3fa22b81
70 3fa23380 3f8d4618 3fa23380
71 3fa23b80 3f8d48ff 3fa23b7f
72 3fa24380 3f8d4be6 3fa2437f
73 3fa24b80 3f8d4ecd 3fa24b7f
74 3fa25380 3f8d51b4 3fa2537f
75 3fa25b80 3f8d549b 3fa25b7f
76 3fa26380 3f8d5782 3fa26380
77 3fa26b80 3f8d5a69 3fa26b81
78 3fa27380 3f8d5d4f 3fa2737f
79 3fa27b80 3f8d6036 3fa27b81
80 3fa28380 3f8d631c 3fa2837f
81 3fa28b80 3f8d6603 3fa28b81
82 3fa29380 3f8d68e9 3fa29380
83 3fa29b80 3f8d6bcf 3fa29b80
84 3fa2a380 3f8d6eb5 3fa2a37f
85 3fa2ab80 3f8d719b 3fa2ab7f
86 3fa2b380 3f8d7481 3fa2b380
87 3fa2bb80 3f8d7767 3fa2bb80
88 3fa2c380 3f8d7a4d 3fa2c381
89 3fa2cb80 3f8d7d33 3fa2cb81
90 3fa2d380 3f8d8018 3fa2d380
91 3fa2db80 3f8d82fe 3fa2db81
92 3fa2e380 3f8d85e3 3fa2e380
93 3fa2eb80 3f8d88c8 3fa2eb7f
94 3fa2f380 3f8d8bae 3fa2f381
95 3fa2fb80 3f8d8e93 3fa2fb80
96 3fa30380 3f8d9178 3fa30380
97 3fa30b80 3f8d945d 3fa30b80
98 3fa31380 3f8d9742 3fa31380
99 3fa31b80 3f8d9a27 3fa31b80
100 3fa32380 3f8d9d0c 3fa32381
101 3fa32b80 3f8d9ff0 3fa32b7f
102 3fa33380 3f8da2d5 3fa33380
103 3fa33b80 3f8da5ba 3fa33b81
104 3fa34380 3f8da89e 3fa34380
105 3fa34b80 3f8dab82 3fa34b7f
106 3fa35380 3f8dae67 3fa35381
107 3fa35b80 3f8db14b 3fa35b80
108 3fa36380 3f8db42f 3fa36380
109 3fa36b80 3f8db713 3fa36b80
110 3fa37380 3f8db9f7 3fa37380
111 3fa37b80 3f8dbcdb 3fa37b81
112 3fa38380 3f8dbfbf 3fa38381
113 3fa38b80 3f8dc2a2 3fa38b7f
114 3fa39380 3f8dc586 3fa39380
115 3fa39b80 3f8dc869 3fa39b7f
116 3fa3a380 3f8dcb4d 3fa3a380
117 3fa3ab80 3f8dce30 3fa3ab7f
118 3fa3b380 3f8dd114 3fa3b381
119 3fa3bb80 3f8dd3f7 3fa3bb80
120 3fa3c380 3f8dd6da 3fa3c380
121 3fa3cb80 3f8dd9bd 3fa3cb80
122 3fa3d380 3f8ddca0 3fa3d380
123 3fa3db80 3f8ddf83 3fa3db80
124 3fa3e380 3f8de266 3fa3e381
125 3fa3eb80 3f8de548 3fa3eb7f
126 3fa3f380 3f8de82b 3fa3f380
127 3fa3fb80 3f8deb0e 3fa3fb81
128 3fa40380 3f8dedf0 3fa40380
129 3fa40b80 3f8df0d2 3fa40b7f
130 3fa41380 3f8df3b5 3fa41381
131 3fa41b80 3f8df697 3fa41b80
132 3fa42380 3f8df979 3fa42380
133 3fa42b80 3f8dfc5b 3fa42b7f
134 3fa43380 3f8dff3d 3fa43380
135 3fa43b80 3f8e021f 3fa43b80
136 3fa44380 3f8e0501 3fa44380
137 3fa44b80 3f8e07e3 3fa44b81
138 3fa45380 3f8e0ac4 3fa4537f
139 3fa45b80 3f8e0da6 3fa45b80
140 3fa46380 3f8e1087 3fa4637f
141 3fa46b80 3f8e1369 3fa46b81
142 3fa47380 3f8e164a 3fa47380
143 3fa47b80 3f8e192b 3fa47b7f
144 3fa48380 3f8e1c0d 3fa48381
145 3fa48b80 3f8e1eee 3fa48b81
146 3fa49380 3f8e21cf 3fa49381
147 3fa49b80 3f8e24b0 3fa49b81
148 3fa4a380 3f8e2790 3fa4a37f
149 3fa4ab80 3f8e2a71 3fa4ab80
150 3fa4b380 3f8e2d52 3fa4b381
151 3fa4bb80 3f8e3032 3fa4bb7f
152 3fa4c380 3f8e3313 3fa4c380
153 3fa4cb80 3f8e35f3 3fa4cb7f
154 3fa4d380 3f8e38d4 3fa4d381
155 3fa4db80 3f8e3bb4 3fa4db80
156 3fa4e380 3f8e3e94 3fa4e380
157 3fa4eb80 3f8e4174 3fa4eb7f
158 3fa4f380 3f8e4454 3fa4f37f
159 3fa4fb80 3f8e4734 3fa4fb80
160 3fa50380 3f8e4a14 3fa50380
161 3fa50b80 3f8e4cf4 3fa50b81
162 3fa51380 3f8e4fd4 3fa51381
163 3fa51b80 3f8e52b3 3fa51b80
164 3fa52380 3f8e5593 3fa52381
165 3fa52b80 3f8e5872 3fa52b80
166 3fa53380 3f8e5b51 3fa5337f
167 3fa53b80 3f8e5e31 3fa53b81
168 3fa54380 3f8e6110 3fa54380
169 3fa54b80 3f8e63ef 3fa54b80
170 3fa55380 3f8e66ce 3fa55380
171 3fa55b80 3f8e69ad 3fa55b80
172 3fa56380 3f8e6c8c 3fa56380
173 3fa56b80 3f8e6f6b 3fa56b81
174 3fa57380 3f8e724a 3fa57381
175 3fa57b80 3f8e7528 3fa57b7f
176 3fa58380 3f8e7807 3fa58381
177 3fa58b80 3f8e7ae5 3fa58b7f
178 3fa59380 3f8e7dc4 3fa59381
179 3fa59b80 3f8e80a2 3fa59b80
180 3fa5a380 3f8e8380 3fa5a37f
181 3fa5ab80 3f8e865e 3fa5ab7f
182 3fa5b380 3f8e893c 3fa5b37f
183 3fa5bb80 3f8e8c1a 3fa5bb7f
184 3fa5c380 3f8e8ef8 3fa5c37f
185 3fa5cb80 3f8e91d6 3fa5cb80
186 3fa5d380 3f8e94b4 3fa5d380
187 3fa5db80 3f8e9792 3fa5db81
188 3fa5e380 3f8e9a6f 3fa5e37f
189 3fa5eb80 3f8e9d4d 3fa5eb81
190 3fa5f380 3f8ea02a 3fa5f380
191 3fa5fb80 3f8ea308 3fa5fb81
192 3fa60380 3f8ea5e5 3fa60381
193 3fa60b80 3f8ea8c2 3fa60b80
194 3fa61380 3f8eab9f 3fa61380
195 3fa61b80 3f8eae7c 3fa61b80
196 3fa62380 3f8eb159 3fa62380
197 3fa62b80 3f8eb436 3fa62b80
198 3fa63380 3f8eb713 3fa63381
199 3fa63b80 3f8eb9ef 3fa63b7f
200 3fa64380 3f8ebccc 3fa64380
201 3fa64b80 3f8ebfa9 3fa64b81
202 3fa65380 3f8ec285 3fa65380
203 3fa65b80 3f8ec561 3fa65b7f
204 3fa66380 3f8ec83e 3fa66381
205 3fa66b80 3f8ecb1a 3fa66b80
206 3fa67380 3f8ecdf6 3fa67380
207 3fa67b80 3f8ed0d2 3fa67b80
208 3fa68380 3f8ed3ae 3fa68380
209 3fa68b80 3f8ed68a 3fa68b80
210 3fa69380 3f8ed966 3fa69380
211 3fa69b80 3f8edc42 3fa69b81
212 3fa6a380 3f8edf1d 3fa6a37f
213 3fa6ab80 3f8ee1f9 3fa6ab80
214 3fa6b380 3f8ee4d4 3fa6b37f
215 3fa6bb80 3f8ee7b0 3fa6bb81
216 3fa6c380 3f8eea8b 3fa6c380
217 3fa6cb80 3f8eed66 3fa6cb7f
218 3fa6d380 3f8ef042 3fa6d381
219 3fa6db80 3f8ef31d 3fa6db81
220 3fa6e380 3f8ef5f8 3fa6e381
221 3fa6eb80 3f8ef8d3 3fa6eb81
222 3fa6f380 3f8efbae 3fa6f381
223 3fa6fb80 3f8efe88 3fa6fb7f
224 3fa70380 3f8f0163 3fa70380
225 3fa70b80 3f8f043e 3fa70b81
226 3fa71380 3f8f0718 3fa7137f
227 3fa71b80 3f8f09f3 3fa71b81
228 3fa72380 3f8f0ccd 3fa72380
229 3fa72b80 3f8f0fa7 3fa72b7f
230 3fa73380 3f8f1282 3fa73381
231 3fa73b80 3f8f155c 3fa73b81
232 3fa74380 3f8f1836 3fa74380
233 3fa74b80 3f8f1b10 3fa74b81
234 3fa75380 3f8f1dea 3fa75381
235 3fa75b80 3f8f20c4 3fa75b81
236 3fa76380 3f8f239d 3fa7637f
237 3fa76b80 3f8f2677 3fa76b80
238 3fa77380 3f8f2951 3fa77381
239 3fa77b80 3f8f2c2a 3fa77b80
240 3fa78380 3f8f2f04 3fa78381
241 3fa78b80 3f8f31dd 3fa78b80
242 3fa79380 3f8f34b6 3fa79380
243 3fa79b80 3f8f378f 3fa79b7f
244 3fa7a380 3f8f3a68 3fa7a37f
245 3fa7ab80 3f8f3d42 3fa7ab81
246 3fa7b380 3f8f401a 3fa7b37f
247 3fa7bb80 3f8f42f3 3fa7bb7f
248 3fa7c380 3f8f45cc 3fa7c380
249 3fa7cb80 3f8f48a5 3fa7cb80
250 3fa7d380 3f8f4b7e 3fa7d381
251 3fa7db80 3f8f4e56 3fa7db80
252 3fa7e380 3f8f512f 3fa7e381
253 3fa7eb80 3f8f5407 3fa7eb80
254 3fa7f380 3f8f56df 3fa7f37f
255 3fa7fb80 3f8f59b8 3fa7fb81
256 3fa80380 3f8f5c90 3fa80381
257 3fa80b80 3f8f5f68 3fa80b81
258 3fa81380 3f8f6240 3fa81381
259 3fa81b80 3f8f6518 3fa81b81
260 3fa82380 3f8f67f0 3fa82381
261 3fa82b80 3f8f6ac7 3fa82b7f
262 3fa83380 3f8f6d9f 3fa83380
263 3fa83b80 3f8f7077 3fa83b81
264 3fa84380 3f8f734e 3fa84380
265 3fa84b80 3f8f7626 3fa84b81
266 3fa85380 3f8f78fd 3fa85380
267 3fa85b80 3f8f7bd4 3fa85b7f
268 3fa86380 3f8f7eac 3fa86381
269 3fa86b80 3f8f8183 3fa86b81
270 3fa87380 3f8f845a 3fa87381
271 3fa87b80 3f8f8731 3fa87b81
272 3fa88380 3f8f8a08 3fa88381
273 3fa88b80 3f8f8cde 3fa88b7f
274 3fa89380 3f8f8fb5 3fa89380
275 3fa89b80 3f8f928c 3fa89b80
276 3fa8a380 3f8f9562 3fa8a37f
277 3fa8ab80 3f8f9839 3fa8ab80
278 3fa8b380 3f8f9b0f 3fa8b37f
279 3fa8bb80 3f8f9de6 3fa8bb81
280 3fa8c380 3f8fa0bc 3fa8c380
281 3fa8cb80 3f8fa392 3fa8cb7f
282 3fa8d380 3f8fa668 3fa8d37f
283 3fa8db80 3f8fa93e 3fa8db7f
284 3fa8e380 3f8fac14 3fa8e37f
285 3fa8eb80 3f8faeea 3fa8eb7f
286 3fa8f380 3f8fb1c0 3fa8f380
287 3fa8fb80 3f8fb496 3fa8fb81
288 3fa90380 3f8fb76b 3fa9037f
289 3fa90b80 3f8fba41 3fa90b80
290 3fa91380 3f8fbd16 3fa9137f
291 3fa91b80 3f8fbfec 3fa91b80
292 3fa92380 3f8fc2c1 3fa9237f
293 3fa92b80 3f8fc596 3fa92b7f
294 3fa93380 3f8fc86c 3fa93381
295 3fa93b80 3f8fcb41 3fa93b81
296 3fa94380 3f8fce16 3fa94381
297 3fa94b80 3f8fd0eb 3fa94b81
298 3fa95380 3f8fd3c0 3fa95381
299 3fa95b80 3f8fd694 3fa95b7f
300 3fa96380 3f8fd969 3fa96380
301 3fa96b80 3f8fdc3e 3fa96b81
302 3fa97380 3f8fdf12 3fa9737f
303 3fa97b80 3f8fe1e7 3fa97b81
304 3fa98380 3f8fe4bb 3fa98380
305 3fa98b80 3f8fe78f 3fa98b7f
306 3fa99380 3f8fea64 3fa99381
307 3fa99b80 3f8fed38 3fa99b80
308 3fa9a380 3f8ff00c 3fa9a380
309 3fa9ab80 3f8ff2e0 3fa9ab80
310 3fa9b380 3f8ff5b4 3fa9b380
311 3fa9bb80 3f8ff888 3fa9bb81
312 3fa9c380 3f8ffb5c 3fa9c381
313 3fa9cb80 3f8ffe2f 3fa9cb7f
314 3fa9d380 3f900103 3fa9d380
315 3fa9db80 3f9003d6 3fa9db7f
316 3fa9e380 3f9006aa 3fa9e380
317 3fa9eb80 3f90097d 3fa9eb7f
318 3fa9f380 3f900c51 3fa9f381
319 3fa9fb80 3f900f24 3fa9fb81
320 3faa0380 3f9011f7 3faa0380
321 3faa0b80 3f9014ca 3faa0b80
322 3faa1380 3f90179d 3faa1380
323 3faa1b80 3f901a70 3faa1b80
324 3faa2380 3f901d43 3faa2380
325 3faa2b80 3f902016 3faa2b81
326 3faa3380 3f9022e8 3faa337f
327 3faa3b80 3f9025bb 3faa3b80
328 3faa4380 3f90288d 3faa437f
329 3faa4b80 3f902b60 3faa4b80
330 3faa5380 3f902e32 3faa537f
331 3faa5b80 3f903105 3faa5b81
332 3faa6380 3f9033d7 3faa6381
333 3faa6b80 3f9036a9 3faa6b80
334 3faa7380 3f90397b 3faa7380
335 3faa7b80 3f903c4d 3faa7b80
336 3faa8380 3f903f1f 3faa8380
337 3faa8b80 3f9041f1 3faa8b81
338 3faa9380 3f9044c3 3faa9381
339 3faa9b80 3f904794 3faa9b7f
340 3faaa380 3f904a66 3faaa380
341 3faaab80 3f904d37 3faaab7f
342 3faab380 3f905009 3faab380
343 3faabb80 3f9052da 3faabb7f
344 3faac380 3f9055ac 3faac381
345 3faacb80 3f90587d 3faacb81
346 3faad380 3f905b4e 3faad380
347 3faadb80 3f905e1f 3faadb80
348 3faae380 3f9060f0 3faae380
349 3faaeb80 3f9063c1 3faaeb80
350 3faaf380 3f906692 3faaf381
351 3faafb80 3f906962 3faafb7f
352 3fab0380 3f906c33 3fab0380
353 3fab0b80 3f906f04 3fab0b81
354 3fab1380 3f9071d4 3fab137f
355 3fab1b80 3f9074a5 3fab1b81
356 3fab2380 3f907775 3fab2380
357 3fab2b80 3f907a45 3fab2b7f
358 3fab3380 3f907d16 3fab3381
359 3fab3b80 3f907fe6 3fab3b81
360 3fab4380 3f9082b6 3fab4380
361 3fab4b80 3f908586 3fab4b80
362 3fab5380 3f908856 3fab5381
363 3fab5b80 3f908b26 3fab5b81
364 3fab6380 3f908df5 3fab637f
365 3fab6b80 3f9090c5 3fab6b80
366 3fab7380 3f909395 3fab7381
367 3fab7b80 3f909664 3fab7b7f
368 3fab8380 3f909934 3fab8381
369 3fab8b80 3f909c03 3fab8b80
370 3fab9380 3f909ed2 3fab937f
371 3fab9b80 3f90a1a2 3fab9b81
372 3faba380 3f90a471 3faba381
373 3fabab80 3f90a740 3fabab80
374 3fabb380 3f90aa0f 3fabb380
375 3fabbb80 3f90acde 3fabbb81
376 3fabc380 3f90afad 3fabc381
377 3fabcb80 3f90b27b 3fabcb7f
378 3fabd380 3f90b54a 3fabd380
379 3fabdb80 3f90b819 3fabdb81
380 3fabe380 3f90bae7 3fabe37f
381 3fabeb80 3f90bdb6 3fabeb81
382 3fabf380 3f90c084 3fabf380
383 3fabfb80 3f90c352 3fabfb7f
384 3fac0380 3f90c621 3fac0381
385 3fac0b80 3f90c8ef 3fac0b80
386 3fac1380 3f90cbbd 3fac1380
387 3fac1b80 3f90ce8b 3fac1b80
388 3fac2380 3f90d159 3fac2380
389 3fac2b80 3f90d427 3fac2b81
390 3fac3380 3f90d6f5 3fac3381
391 3fac3b80 3f90d9c2 3fac3b7f
392 3fac4380 3f90dc90 3fac4380
393 3fac4b80 3f90df5d 3fac4b7f
394 3fac5380 3f90e22b 3fac5380
395 3fac5b80 3f90e4f8 3fac5b7f
396 3fac6380 3f90e7c6 3fac6381
397 3fac6b80 3f90ea93 3fac6b80
398 3fac7380 3f90ed60 3fac7380
399 3fac7b80 3f90f02d 3fac7b80
400 3fac8380 3f90f2fa 3fac837f
401 3fac8b80 3f90f5c7 3fac8b80
402 3fac9380 3f90f894 3fac9380
403 3fac9b80 3f90fb61 3fac9b81
404 3faca380 3f90fe2e 3faca381
405 3facab80 3f9100fa 3facab80
406 3facb380 3f9103c7 3facb381
407 3facbb80 3f910693 3facbb7f
408 3facc380 3f910960 3facc381
409 3faccb80 3f910c2c 3faccb80
410 3facd380 3f910ef8 3facd37f
411 3facdb80 3f9111c4 3facdb7f
412 3face380 3f911491 3face381
413 3faceb80 3f91175d 3faceb81
414 3facf380 3f911a29 3facf381
415 3facfb80 3f911cf4 3facfb7f
416 3fad0380 3f911fc0 3fad037f
417 3fad0b80 3f91228c 3fad0b80
418 3fad1380 3f912558 3fad1381
419 3fad1b80 3f912823 3fad1b7f
420 3fad2380 3f912aef 3fad2381
421 3fad2b80 3f912dba 3fad2b7f
422 3fad3380 3f913086 3fad3381
423 3fad3b80 3f913351 3fad3b80
424 3fad4380 3f91361c 3fad4380
425 3fad4b80 3f9138e7 3fad4b7f
426 3fad5380 3f913bb2 3fad537f
427 3fad5b80 3f913e7d 3fad5b7f
428 3fad6380 3f914148 3fad637f
429 3fad6b80 3f914413 3fad6b80
430 3fad7380 3f9146de 3fad7381
431 3fad7b80 3f9149a8 3fad7b7f
432 3fad8380 3f914c73 3fad8380
433 3fad8b80 3f914f3e 3fad8b81
434 3fad9380 3f915208 3fad9380
435 3fad9b80 3f9154d2 3fad9b7f
436 3fada380 3f91579d 3fada381
437 3fadab80 3f915a67 3fadab80
438 3fadb380 3f915d31 3fadb380
439 3fadbb80 3f915ffb 3fadbb7f
440 3fadc380 3f9162c5 3fadc37f
441 3fadcb80 3f91658f 3fadcb7f
442 3fadd380 3f916859 3fadd380
443 3faddb80 3f916b23 3faddb80
444 3fade380 3f916ded 3fade381
445 3fadeb80 3f9170b6 3fadeb7f
446 3fadf380 3f917380 3fadf381
447 3fadfb80 3f917649 3fadfb7f
448 3fae0380 3f917913 3fae0381
449 3fae0b80 3f917bdc 3fae0b80
450 3fae1380 3f917ea5 3fae137f
451 3fae1b80 3f91816e 3fae1b7f
452 3fae2380 3f918438 3fae2381
453 3fae2b80 3f918701 3fae2b81
454 3fae3380 3f9189ca 3fae3381
455 3fae3b80 3f918c92 3fae3b7f
456 3fae4380 3f918f5b 3fae437f
457 3fae4b80 3f919224 3fae4b80
458 3fae5380 3f9194ed 3fae5381
459 3fae5b80 3f9197b5 3fae5b7f
460 3fae6380 3f919a7e 3fae6381
461 3fae6b80 3f919d46 3fae6b7f
462 3fae7380 3f91a00f 3fae7381
463 3fae7b80 3f91a2d7 3fae7b80
464 3fae8380 3f91a59f 3fae8380
465 3fae8b80 3f91a867 3fae8b7f
466 3fae9380 3f91ab2f 3fae937f
467 3fae9b80 3f91adf7 3fae9b7f
468 3faea380 3f91b0bf 3faea37f
469 3faeab80 3f91b387 3faeab80
470 3faeb380 3f91b64f 3faeb380
471 3faebb80 3f91b917 3faebb81
472 3faec380 3f91bbde 3faec380
473 3faecb80 3f91bea6 3faecb81
474 3faed380 3f91c16d 3faed37f
475 3faedb80 3f91c435 3faedb81
476 3faee380 3f91c6fc 3faee380
477 3faeeb80 3f91c9c3 3faeeb80
478 3faef380 3f91cc8a 3faef37f
479 3faefb80 3f91cf51 3faefb7f
480 3faf0380 3f91d218 3faf037f
481 3faf0b80 3f91d4df 3faf0b7f
482 3faf1380 3f91d7a6 3faf137f
483 3faf1b80 3f91da6d 3faf1b80
484 3faf2380 3f91dd34 3faf2380
485 3faf2b80 3f91dffb 3faf2b81
486 3faf3380 3f91e2c1 3faf3380
487 3faf3b80 3f91e588 3faf3b81
488 3faf4380 3f91e84e 3faf4380
489 3faf4b80 3f91eb14 3faf4b7f
490 3faf5380 3f91eddb 3faf5381
491 3faf5b80 3f91f0a1 3faf5b80
492 3faf6380 3f91f367 3faf6380
493 3faf6b80 3f91f62d 3faf6b80
494 3faf7380 3f91f8f3 3faf7380
495 3faf7b80 3f91fbb9 3faf7b80
496 3faf8380 3f91fe7f 3faf8380
497 3faf8b80 3f920145 3faf8b81
498 3faf9380 3f92040a 3faf937f
499 3faf9b80 3f9206d0 3faf9b80
500 3fafa380 3f920996 3fafa381
501 3fafab80 3f920c5b 3fafab80
502 3fafb380 3f920f20 3fafb37f
503 3fafbb80 3f9211e6 3fafbb81
504 3fafc380 3f9214ab 3fafc380
505 3fafcb80 3f921770 3fafcb7f
506 3fafd380 3f921a35 3fafd37f
507 3fafdb80 3f921cfa 3fafdb7f
508 3fafe380 3f921fbf 3fafe37f
509 3fafeb80 3f922284 3fafeb7f
510 3faff380 3f922549 3faff380
511 3faffb80 3f92280e 3faffb81
512 3fb00380 3f922ad2 3fb0037f
513 3fb00b80 3f922d97 3fb00b80
514 3fb01380 3f92305c 3fb01381
515 3fb01b80 3f923320 3fb01b80
516 3fb02380 3f9235e4 3fb0237f
517 3fb02b80 3f9238a9 3fb02b81
518 3fb03380 3f923b6d 3fb03380
519 3fb03b80 3f923e31 3fb03b80
520 3fb04380 3f9240f5 3fb0437f
521 3fb04b80 3f9243b9 3fb04b7f
522 3fb05380 3f92467d 3fb05380
523 3fb05b80 3f924941 3fb05b80
524 3fb06380 3f924c05 3fb06381
525 3fb06b80 3f924ec9 3fb06b81
526 3fb07380 3f92518c 3fb0737f
527 3fb07b80 3f925450 3fb07b81
528 3fb08380 3f925713 3fb0837f
529 3fb08b80 3f9259d7 3fb08b81
530 3fb09380 3f925c9a 3fb09380
531 3fb09b80 3f925f5d 3fb09b7f
532 3fb0a380 3f926221 3fb0a381
533 3fb0ab80 3f9264e4 3fb0ab81
534 3fb0b380 3f9267a7 3fb0b381
535 3fb0bb80 3f926a6a 3fb0bb81
536 3fb0c380 3f926d2d 3fb0c381
537 3fb0cb80 3f926fef 3fb0cb7f
538 3fb0d380 3f9272b2 3fb0d37f
539 3fb0db80 3f927575 3fb0db80
540 3fb0e380 3f927838 3fb0e381
541 3fb0eb80 3f927afa 3fb0eb80
542 3fb0f380 3f927dbd 3fb0f381
543 3fb0fb80 3f92807f 3fb0fb80
544 3fb10380 3f928341 3fb1037f
545 3fb10b80 3f928604 3fb10b81
546 3fb11380 3f9288c6 3fb11381
547 3fb11b80 3f928b88 3fb11b80
548 3fb12380 3f928e4a 3fb12380
549 3fb12b80 3f92910c 3fb12b80
550 3fb13380 3f9293ce 3fb13381
551 3fb13b80 3f929690 3fb13b81
552 3fb14380 3f929951 3fb1437f
553 3fb14b80 3f929c13 3fb14b80
554 3fb15380 3f929ed5 3fb15381
555 3fb15b80 3f92a196 3fb15b7f
556 3fb16380 3f92a458 3fb16381
557 3fb16b80 3f92a719 3fb16b80
558 3fb17380 3f92a9da 3fb1737f
559 3fb17b80 3f92ac9c 3fb17b81
560 3fb18380 3f92af5d 3fb18381
561 3fb18b80 3f92b21e 3fb18b80
562 3fb19380 3f92b4df 3fb19380
563 3fb19b80 3f92b7a0 3fb19b80
564 3fb1a380 3f92ba61 3fb1a381
565 3fb1ab80 3f92bd22 3fb1ab81
566 3fb1b380 3f92bfe2 3fb1b37f
567 3fb1bb80 3f92c2a3 3fb1bb80
568 3fb1c380 3f92c564 3fb1c381
569 3fb1cb80 3f92c824 3fb1cb80
570 3fb1d380 3f92cae5 3fb1d381
571 3fb1db80 3f92cda5 3fb1db80
572 3fb1e380 3f92d065 3fb1e37f
573 3fb1eb80 3f92d325 3fb1eb7f
574 3fb1f380 3f92d5e6 3fb1f381
575 3fb1fb80 3f92d8a6 3fb1fb81
576 3fb20380 3f92db66 3fb20381
577 3fb20b80 3f92de26 3fb20b81
578 3fb21380 3f92e0e6 3fb21381
579 3fb21b80 3f92e3a5 3fb21b7f
580 3fb22380 3f92e665 3fb22380
581 3fb22b80 3f92e925 3fb22b81
582 3fb23380 3f92ebe4 3fb2337f
583 3fb23b80 3f92eea4 3fb23b81
584 3fb24380 3f92f163 3fb2437f
585 3fb24b80 3f92f423 3fb24b81
586 3fb25380 3f92f6e2 3fb25380
587 3fb25b80 3f92f9a1 3fb25b80
588 3fb26380 3f92fc60 3fb2637f
589 3fb26b80 3f92ff1f 3fb26b7f
590 3fb27380 3f9301de 3fb2737f
591 3fb27b80 3f93049d 3fb27b7f
592 3fb28380 3f93075c 3fb28380
593 3fb28b80 3f930a1b 3fb28b80
594 3fb29380 3f930cda 3fb29381
595 3fb29b80 3f930f98 3fb29b7f
596 3fb2a380 3f931257 3fb2a380
597 3fb2ab80 3f931515 3fb2ab7f
598 3fb2b380 3f9317d4 3fb2b380
599 3fb2bb80 3f931a92 3fb2bb7f
600 3fb2c380 3f931d51 3fb2c382
601 3fb2cb80 3f93200f 3fb2cb81
602 3fb2d380 3f9322cd 3fb2d380
603 3fb2db80 3f93258b 3fb2db80
604 3fb2e380 3f932849 3fb2e380
605 3fb2eb80 3f932b07 3fb2eb80
606 3fb2f380 3f932dc5 3fb2f381
607 3fb2fb80 3f933083 3fb2fb81
608 3fb30380 3f933340 3fb3037f
609 3fb30b80 3f9335fe 3fb30b80
610 3fb31380 3f9338bb 3fb3137f
611 3fb31b80 3f933b79 3fb31b80
612 3fb32380 3f933e36 3fb3237f
613 3fb32b80 3f9340f4 3fb32b81
614 3fb33380 3f9343b1 3fb33380
615 3fb33b80 3f93466e 3fb33b7f
616 3fb34380 3f93492b 3fb3437f
617 3fb34b80 3f934be9 3fb34b81
618 3fb35380 3f934ea6 3fb35381
619 3fb35b80 3f935162 3fb35b7f
620 3fb36380 3f93541f 3fb3637f
621 3fb36b80 3f9356dc 3fb36b80
622 3fb37380 3f935999 3fb37381
623 3fb37b80 3f935c55 3fb37b7f
624 3fb38380 3f935f12 3fb38380
625 3fb38b80 3f9361cf 3fb38b81
626 3fb39380 3f93648b 3fb39380
627 3fb39b80 3f936747 3fb39b7f
628 3fb3a380 3f936a04 3fb3a381
629 3fb3ab80 3f936cc0 3fb3ab80
630 3fb3b380 3f936f7c 3fb3b380
631 3fb3bb80 3f937238 3fb3bb80
632 3fb3c380 3f9374f4 3fb3c380
633 3fb3cb80 3f9377b0 3fb3cb80
634 3fb3d380 3f937a6c 3fb3d380
635 3fb3db80 3f937d28 3fb3db81
636 3fb3e380 3f937fe3 3fb3e37f
637 3fb3eb80 3f93829f 3fb3eb80
638 3fb3f380 3f93855b 3fb3f381
639 3fb3fb80 3f938816 3fb3fb80
640 3fb40380 3f938ad2 3fb40381
641 3fb40b80 3f938d8d 3fb40b80
642 3fb41380 3f939048 3fb4137f
643 3fb41b80 3f939304 3fb41b81
644 3fb42380 3f9395bf 3fb42381
645 3fb42b80 3f93987a 3fb42b81
646 3fb43380 3f939b35 3fb43381
647 3fb43b80 3f939df0 3fb43b81
648 3fb44380 3f93a0ab 3fb44381
649 3fb44b80 3f93a365 3fb44b7f
650 3fb45380 3f93a620 3fb45380
651 3fb45b80 3f93a8db 3fb45b81
652 3fb46380 3f93ab95 3fb4637f
653 3fb46b80 3f93ae50 3fb46b80
654 3fb47380 3f93b10a 3fb4737f
655 3fb47b80 3f93b3c5 3fb47b81
656 3fb48380 3f93b67f 3fb48380
657 3fb48b80 3f93b939 3fb48b7f
658 3fb49380 3f93bbf3 3fb4937f
659 3fb49b80 3f93beae 3fb49b81
660 3fb4a380 3f93c168 3fb4a381
661 3fb4ab80 3f93c422 3fb4ab81
662 3fb4b380 3f93c6db 3fb4b37f
663 3fb4bb80 3f93c995 3fb4bb7f
664 3fb4c380 3f93cc4f 3fb4c380
665 3fb4cb80 3f93cf09 3fb4cb81
666 3fb4d380 3f93d1c2 3fb4d37f
667 3fb4db80 3f93d47c 3fb4db80
668 3fb4e380 3f93d735 3fb4e37f
669 3fb4eb80 3f93d9ef 3fb4eb81
670 3fb4f380 3f93dca8 3fb4f380
671 3fb4fb80 3f93df61 3fb4fb7f
672 3fb50380 3f93e21a 3fb5037f
673 3fb50b80 3f93e4d4 3fb50b81
674 3fb51380 3f93e78d 3fb51381
675 3fb51b80 3f93ea46 3fb51b81
676 3fb52380 3f93ecff 3fb52381
677 3fb52b80 3f93efb7 3fb52b7f
678 3fb53380 3f93f270 3fb53380
679 3fb53b80 3f93f529 3fb53b81
680 3fb54380 3f93f7e1 3fb5437f
681 3fb54b80 3f93fa9a 3fb54b80
682 3fb55380 3f93fd52 3fb5537f
683 3fb55b80 3f94000b 3fb55b80
684 3fb56380 3f9402c3 3fb5637f
685 3fb56b80 3f94057c 3fb56b82
686 3fb57380 3f940834 3fb57381
687 3fb57b80 3f940aec 3fb57b81
688 3fb58380 3f940da4 3fb58380
689 3fb58b80 3f94105c 3fb58b80
690 3fb59380 3f941314 3fb59381
691 3fb59b80 3f9415cc 3fb59b81
692 3fb5a380 3f941883 3fb5a37f
693 3fb5ab80 3f941b3b 3fb5ab80
694 3fb5b380 3f941df3 3fb5b381
695 3fb5bb80 3f9420aa 3fb5bb7f
696 3fb5c380 3f942362 3fb5c380
697 3fb5cb80 3f942619 3fb5cb7f
698 3fb5d380 3f9428d1 3fb5d381
699 3fb5db80 3f942b88 3fb5db80
700 3fb5e380 3f942e3f 3fb5e37f
701 3fb5eb80 3f9430f6 3fb5eb7f
702 3fb5f380 3f9433ad 3fb5f37f
703 3fb5fb80 3f943664 3fb5fb7f
704 3fb60380 3f94391b 3fb6037f
705 3fb60b80 3f943bd2 3fb60b7f
706 3fb61380 3f943e89 3fb61380
707 3fb61b80 3f944140 3fb61b80
708 3fb62380 3f9443f7 3fb62381
709 3fb62b80 3f9446ad 3fb62b80
710 3fb63380 3f944964 3fb63381
711 3fb63b80 3f944c1a 3fb63b80
712 3fb64380 3f944ed1 3fb64381
713 3fb64b80 3f945187 3fb64b81
714 3fb65380 3f94543d 3fb65380
715 3fb65b80 3f9456f3 3fb65b7f
716 3fb66380 3f9459a9 3fb6637f
717 3fb66b80 3f945c5f 3fb66b7f
718 3fb67380 3f945f15 3fb6737f
719 3fb67b80 3f9461cb 3fb67b7f
720 3fb68380 3f946481 3fb68380
721 3fb68b80 3f946737 3fb68b80
722 3fb69380 3f9469ed 3fb69381
723 3fb69b80 3f946ca2 3fb69b7f
724 3fb6a380 3f946f58 3fb6a381
725 3fb6ab80 3f94720d 3fb6ab7f
726 3fb6b380 3f9474c3 3fb6b381
727 3fb6bb80 3f947778 3fb6bb80
728 3fb6c380 3f947a2d 3fb6c37f
729 3fb6cb80 3f947ce3 3fb6cb81
730 3fb6d380 3f947f98 3fb6d381
731 3fb6db80 3f94824d 3fb6db81
732 3fb6e380 3f948502 3fb6e381
733 3fb6eb80 3f9487b7 3fb6eb81
734 3fb6f380 3f948a6c 3fb6f381
735 3fb6fb80 3f948d20 3fb6fb7f
736 3fb70380 3f948fd5 3fb70380
737 3fb70b80 3f94928a 3fb70b81
738 3fb71380 3f94953e 3fb7137f
739 3fb71b80 3f9497f3 3fb71b80
740 3fb72380 3f949aa7 3fb7237f
741 3fb72b80 3f949d5c 3fb72b81
742 3fb73380 3f94a010 3fb73380
743 3fb73b80 3f94a2c4 3fb73b7f
744 3fb74380 3f94a578 3fb7437f
745 3fb74b80 3f94a82d 3fb74b81
746 3fb75380 3f94aae1 3fb75381
747 3fb75b80 3f94ad95 3fb75b81
748 3fb76380 3f94b049 3fb76382
749 3fb76b80 3f94b2fc 3fb76b7f
750 3fb77380 3f94b5b0 3fb77380
751 3fb77b80 3f94b864 3fb77b81
752 3fb78380 3f94bb17 3fb7837f
753 3fb78b80 3f94bdcb 3fb78b80
754 3fb79380 3f94c07e 3fb7937f
755 3fb79b80 3f94c332 3fb79b80
756 3fb7a380 3f94c5e5 3fb7a37f
757 3fb7ab80 3f94c899 3fb7ab81
758 3fb7b380 3f94cb4c 3fb7b381
759 3fb7bb80 3f94cdff 3fb7bb80
760 3fb7c380 3f94d0b2 3fb7c380
761 3fb7cb80 3f94d365 3fb7cb80
762 3fb7d380 3f94d618 3fb7d380
763 3fb7db80 3f94d8cb 3fb7db81
764 3fb7e380 3f94db7e 3fb7e381
765 3fb7eb80 3f94de30 3fb7eb7f
766 3fb7f380 3f94e0e3 3fb7f380
767 3fb7fb80 3f94e396 3fb7fb81
768 3fb80380 3f94e648 3fb80380
769 3fb80b80 3f94e8fb 3fb80b81
770 3fb81380 3f94ebad 3fb81380
771 3fb81b80 3f94ee5f 3fb81b7f
772 3fb82380 3f94f112 3fb82381
773 3fb82b80 3f94f3c4 3fb82b81
774 3fb83380 3f94f676 3fb83380
775 3fb83b80 3f94f928 3fb83b80
776 3fb84380 3f94fbda 3fb84380
777 3fb84b80 3f94fe8c 3fb84b80
778 3fb85380 3f95013e 3fb85381
779 3fb85b80 3f9503f0 3fb85b82
780 3fb86380 3f9506a1 3fb8637f
781 3fb86b80 3f950953 3fb86b80
782 3fb87380 3f950c04 3fb8737f
783 3fb87b80 3f950eb6 3fb87b80
784 3fb88380 3f951167 3fb8837f
785 3fb88b80 3f951419 3fb88b81
786 3fb89380 3f9516ca 3fb89380
787 3fb89b80 3f95197b 3fb89b7f
788 3fb8a380 3f951c2c 3fb8a37f
789 3fb8ab80 3f951ede 3fb8ab81
790 3fb8b380 3f95218f 3fb8b381
791 3fb8bb80 3f952440 3fb8bb81
792 3fb8c380 3f9526f0 3fb8c37f
793 3fb8cb80 3f9529a1 3fb8cb7f
794 3fb8d380 3f952c52 3fb8d380
795 3fb8db80 3f952f03 3fb8db81
796 3fb8e380 3f9531b3 3fb8e37f
797 3fb8eb80 3f953464 3fb8eb80
798 3fb8f380 3f953714 3fb8f37f
799 3fb8fb80 3f9539c5 3fb8fb81
800 3fb90380 3f953c75 3fb90380
801 3fb90b80 3f953f25 3fb90b7f
802 3fb91380 3f9541d6 3fb91381
803 3fb91b80 3f954486 3fb91b81
804 3fb92380 3f954736 3fb92380
805 3fb92b80 3f9549e6 3fb92b80
806 3fb93380 3f954c96 3fb93381
807 3fb93b80 3f954f46 3fb93b81
808 3fb94380 3f9551f6 3fb94381
809 3fb94b80 3f9554a5 3fb94b7f
810 3fb95380 3f955755 3fb95380
811 3fb95b80 3f955a05 3fb95b81
812 3fb96380 3f955cb4 3fb96380
813 3fb96b80 3f955f64 3fb96b81
814 3fb97380 3f956213 3fb97380
815 3fb97b80 3f9564c2 3fb97b7f
816 3fb98380 3f956772 3fb98381
817 3fb98b80 3f956a21 3fb98b81
818 3fb99380 3f956cd0 3fb99380
819 3fb99b80 3f956f7f 3fb99b80
820 3fb9a380 3f95722e 3fb9a380
821 3fb9ab80 3f9574dd 3fb9ab80
822 3fb9b380 3f95778c 3fb9b381
823 3fb9bb80 3f957a3b 3fb9bb81
824 3fb9c380 3f957ce9 3fb9c37f
825 3fb9cb80 3f957f98 3fb9cb80
826 3fb9d380 3f958247 3fb9d381
827 3fb9db80 3f9584f5 3fb9db80
828 3fb9e380 3f9587a4 3fb9e381
829 3fb9eb80 3f958a52 3fb9eb80
830 3fb9f380 3f958d00 3fb9f37f
831 3fb9fb80 3f958faf 3fb9fb82
832 3fba0380 3f95925d 3fba0381
833 3fba0b80 3f95950b 3fba0b81
834 3fba1380 3f9597b9 3fba1380
835 3fba1b80 3f959a67 3fba1b80
836 3fba2380 3f959d15 3fba2381
837 3fba2b80 3f959fc3 3fba2b81
838 3fba3380 3f95a270 3fba337f
839 3fba3b80 3f95a51e 3fba3b80
840 3fba4380 3f95a7cc 3fba4381
841 3fba4b80 3f95aa79 3fba4b7f
842 3fba5380 3f95ad27 3fba5380
843 3fba5b80 3f95afd4 3fba5b7f
844 3fba6380 3f95b282 3fba6381
845 3fba6b80 3f95b52f 3fba6b80
846 3fba7380 3f95b7dc 3fba737f
847 3fba7b80 3f95ba89 3fba7b7f
848 3fba8380 3f95bd37 3fba8381
849 3fba8b80 3f95bfe4 3fba8b81
850 3fba9380 3f95c291 3fba9381
851 3fba9b80 3f95c53e 3fba9b81
852 3fbaa380 3f95c7ea 3fbaa37f
853 3fbaab80 3f95ca97 3fbaab80
854 3fbab380 3f95cd44 3fbab380
855 3fbabb80 3f95cff1 3fbabb81
856 3fbac380 3f95d29d 3fbac380
857 3fbacb80 3f95d54a 3fbacb81
858 3fbad380 3f95d7f6 3fbad380
859 3fbadb80 3f95daa2 3fbadb7f
860 3fbae380 3f95dd4f 3fbae381
861 3fbaeb80 3f95dffb 3fbaeb80
862 3fbaf380 3f95e2a7 3fbaf37f
863 3fbafb80 3f95e553 3fbafb7f
864 3fbb0380 3f95e7ff 3fbb037f
865 3fbb0b80 3f95eaab 3fbb0b7f
866 3fbb1380 3f95ed57 3fbb137f
867 3fbb1b80 3f95f003 3fbb1b80
868 3fbb2380 3f95f2af 3fbb2380
869 3fbb2b80 3f95f55b 3fbb2b81
870 3fbb3380 3f95f806 3fbb337f
871 3fbb3b80 3f95fab2 3fbb3b81
872 3fbb4380 3f95fd5d 3fbb437f
873 3fbb4b80 3f960009 3fbb4b81
874 3fbb5380 3f9602b4 3fbb537f
875 3fbb5b80 3f960560 3fbb5b82
876 3fbb6380 3f96080b 3fbb6381
877 3fbb6b80 3f960ab6 3fbb6b80
878 3fbb7380 3f960d61 3fbb7380
879 3fbb7b80 3f96100c 3fbb7b80
880 3fbb8380 3f9612b7 3fbb8380
881 3fbb8b80 3f961562 3fbb8b80
882 3fbb9380 3f96180d 3fbb9381
883 3fbb9b80 3f961ab8 3fbb9b81
884 3fbba380 3f961d62 3fbba37f
885 3fbbab80 3f96200d 3fbbab80
886 3fbbb380 3f9622b8 3fbbb381
887 3fbbbb80 3f962562 3fbbbb80
888 3fbbc380 3f96280d 3fbbc381
889 3fbbcb80 3f962ab7 3fbbcb80
890 3fbbd380 3f962d61 3fbbd37f
891 3fbbdb80 3f96300c 3fbbdb82
892 3fbbe380 3f9632b6 3fbbe381
893 3fbbeb80 3f963560 3fbbeb81
894 3fbbf380 3f96380a 3fbbf380
895 3fbbfb80 3f963ab4 3fbbfb80
896 3fbc0380 3f963d5e 3fbc0381
897 3fbc0b80 3f964008 3fbc0b81
898 3fbc1380 3f9642b1 3fbc137f
899 3fbc1b80 3f96455b 3fbc1b80
900 3fbc2380 3f964805 3fbc2381
901 3fbc2b80 3f964aae 3fbc2b7f
902 3fbc3380 3f964d58 3fbc3380
903 3fbc3b80 3f965001 3fbc3b7f
904 3fbc4380 3f9652ab 3fbc4381
905 3fbc4b80 3f965554 3fbc4b80
906 3fbc5380 3f9657fd 3fbc537f
907 3fbc5b80 3f965aa7 3fbc5b81
908 3fbc6380 3f965d50 3fbc6381
909 3fbc6b80 3f965ff9 3fbc6b81
910 3fbc7380 3f9662a2 3fbc7381
911 3fbc7b80 3f96654b 3fbc7b81
912 3fbc8380 3f9667f4 3fbc8381
913 3fbc8b80 3f966a9c 3fbc8b7f
914 3fbc9380 3f966d45 3fbc9380
915 3fbc9b80 3f966fee 3fbc9b81
916 3fbca380 3f967296 3fbca37f
917 3fbcab80 3f96753f 3fbcab80
918 3fbcb380 3f9677e7 3fbcb37f
919 3fbcbb80 3f967a90 3fbcbb81
920 3fbcc380 3f967d38 3fbcc380
921 3fbccb80 3f967fe0 3fbccb7f
922 3fbcd380 3f968289 3fbcd381
923 3fbcdb80 3f968531 3fbcdb81
924 3fbce380 3f9687d9 3fbce381
925 3fbceb80 3f968a81 3fbceb81
926 3fbcf380 3f968d29 3fbcf381
927 3fbcfb80 3f968fd1 3fbcfb81
928 3fbd0380 3f969279 3fbd0382
929 3fbd0b80 3f969520 3fbd0b7f
930 3fbd1380 3f9697c8 3fbd1380
931 3fbd1b80 3f969a70 3fbd1b81
932 3fbd2380 3f969d17 3fbd2380
933 3fbd2b80 3f969fbf 3fbd2b81
934 3fbd3380 3f96a266 3fbd3380
935 3fbd3b80 3f96a50d 3fbd3b7f
936 3fbd4380 3f96a7b5 3fbd4381
937 3fbd4b80 3f96aa5c 3fbd4b80
938 3fbd5380 3f96ad03 3fbd5380
939 3fbd5b80 3f96afaa 3fbd5b80
940 3fbd6380 3f96b251 3fbd6380
941 3fbd6b80 3f96b4f8 3fbd6b80
942 3fbd7380 3f96b79f 3fbd7380
943 3fbd7b80 3f96ba46 3fbd7b80
944 3fbd8380 3f96bced 3fbd8381
945 3fbd8b80 3f96bf93 3fbd8b7f
946 3fbd9380 3f96c23a 3fbd9380
947 3fbd9b80 3f96c4e1 3fbd9b81
948 3fbda380 3f96c787 3fbda380
949 3fbdab80 3f96ca2e 3fbdab82
950 3fbdb380 3f96ccd4 3fbdb380
951 3fbdbb80 3f96cf7a 3fbdbb7f
952 3fbdc380 3f96d220 3fbdc37f
953 3fbdcb80 3f96d4c7 3fbdcb81
954 3fbdd380 3f96d76d 3fbdd381
955 3fbddb80 3f96da13 3fbddb81
956 3fbde380 3f96dcb9 3fbde381
957 3fbdeb80 3f96df5f 3fbdeb81
958 3fbdf380 3f96e205 3fbdf381
959 3fbdfb80 3f96e4aa 3fbdfb7f
960 3fbe0380 3f96e750 3fbe0380
961 3fbe0b80 3f96e9f6 3fbe0b81
962 3fbe1380 3f96ec9b 3fbe137f
963 3fbe1b80 3f96ef41 3fbe1b80
964 3fbe2380 3f96f1e6 3fbe237f
965 3fbe2b80 3f96f48c 3fbe2b81
966 3fbe3380 3f96f731 3fbe3380
967 3fbe3b80 3f96f9d6 3fbe3b7f
968 3fbe4380 3f96fc7c 3fbe4381
969 3fbe4b80 3f96ff21 3fbe4b81
970 3fbe5380 3f9701c6 3fbe5381
971 3fbe5b80 3f97046b 3fbe5b81
972 3fbe6380 3f970710 3fbe6381
973 3fbe6b80 3f9709b5 3fbe6b81
974 3fbe7380 3f970c59 3fbe737f
975 3fbe7b80 3f970efe 3fbe7b80
976 3fbe8380 3f9711a3 3fbe8380
977 3fbe8b80 3f971447 3fbe8b7f
978 3fbe9380 3f9716ec 3fbe9380
979 3fbe9b80 3f971991 3fbe9b81
980 3fbea380 3f971c35 3fbea380
981 3fbeab80 3f971ed9 3fbeab7f
982 3fbeb380 3f97217e 3fbeb381
983 3fbebb80 3f972422 3fbebb80
984 3fbec380 3f9726c6 3fbec380
985 3fbecb80 3f97296a 3fbecb80
986 3fbed380 3f972c0e 3fbed380
987 3fbedb80 3f972eb2 3fbedb80
988 3fbee380 3f973156 3fbee380
989 3fbeeb80 3f9733fa 3fbeeb80
990 3fbef380 3f97369e 3fbef381
991 3fbefb80 3f973941 3fbefb7f
992 3fbf0380 3f973be5 3fbf0380
993 3fbf0b80 3f973e89 3fbf0b81
994 3fbf1380 3f97412c 3fbf1380
995 3fbf1b80 3f9743d0 3fbf1b81
996 3fbf2380 3f974673 3fbf2380
997 3fbf2b80 3f974916 3fbf2b7f
998 3fbf3380 3f974bba 3fbf3381
999 3fbf3b80 3f974e5d 3fbf3b81
1000 3fbf4380 3f975100 3fbf4380
1001 3fbf4b80 3f9753a3 3fbf4b80
1002 3fbf5380 3f975646 3fbf5380
1003 3fbf5b80 3f9758e9 3fbf5b80
1004 3fbf6380 3f975b8c 3fbf6380
1005 3fbf6b80 3f975e2f 3fbf6b81
1006 3fbf7380 3f9760d1 3fbf737f
1007 3fbf7b80 3f976374 3fbf7b80
1008 3fbf8380 3f976617 3fbf8381
1009 3fbf8b80 3f9768b9 3fbf8b7f
1010 3fbf9380 3f976b5c 3fbf9381
1011 3fbf9b80 3f976dfe 3fbf9b7f
1012 3fbfa380 3f9770a1 3fbfa381
1013 3fbfab80 3f977343 3fbfab80
1014 3fbfb380 3f9775e5 3fbfb380
1015 3fbfbb80 3f977887 3fbfbb7f
1016 3fbfc380 3f977b29 3fbfc37f
1017 3fbfcb80 3f977dcc 3fbfcb82
1018 3fbfd380 3f97806d 3fbfd37f
~~~
