# R45 · Review of whole-image raster work

> **Integrator note (Fable, 15 December 2026).** Task R45, file written 08:29 UTC. Recomputation review of
> [D45](D45-global-raster.md): 40 checks match. A revision is queued as packet PK-RASTER. **Delivered, not accepted.**
> Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R45 · EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f · PhotoCraft f488dbacd4bb ·
craft-libs 51a9d4eea55d · design ed2af48. Sol Medium independent review; source reading and arithmetic only.

## Arithmetic

UHD / 45 MP means 3840 × 2160 / 9000 × 5000 throughout. Integers were used until unit conversion or the
specified float quantizer. The four checkout pins and required inputs were present. Figures follow D45 rounding.

| Item | Generator and inputs | Claimed | Recomputed | Result |
|---|---|---|---|---|
| Pixels | 3840×2160 / 9000×5000 | 8,294,400 / 45,000,000 | 8,294,400 / 45,000,000 | Match |
| RGBA32F P | 4 channels×4 B×N =132,710,400 / 720,000,000 B; MiB=2²⁰ B | 126.5625 / 686.6455 MiB | 126.5625 / 686.6455 MiB | Match |
| Mask M | 4N B | 4N B | 33,177,600 / 180,000,000 B | Match |
| Tile grid | T=256, one worker; ceil(W/T)×ceil(H/T)=15×9 / 36×20 | 135 / 720 | 135 / 720 | Match |
| Visit cap and ratios | 2²⁸, then divide by N | 268,435,456; 32.36 / 5.97 | 268,435,456; 32.36 / 5.97 | Match |
| New GPU and storage caps | 256/2048 MiB step; 64/1024 MiB per array | 256 MiB / 2 GiB; 64 MiB / 1 GiB | 268,435,456 / 2,147,483,648 B; 67,108,864 / 1,073,741,824 B | Match |
| Guest and pool caps | Default 128 MiB Processor; 64/1024 MiB span; RAM/4 clamped to [1,16] GiB | Same | 134,217,728 B; 67,108,864 / 1,073,741,824 B span; [1,16] GiB pool | Match |
| Statistic visits | N×(2+1+1), source+mask, map and output check | 33,177,600 / 180,000,000 | 33,177,600 / 180,000,000 | Match |
| Pull-push visits | S push + 1 root + ≤5S pull + N check; S=11,059,301 / 60,001,065 | ≤74,650,207 / 405,006,391 | ≤74,650,207 / 405,006,391 | Match |
| Search visits | K=ceil(N/100)=82,944 / 450,000; K×(9+9N)+3N, mask/init/check | 6,191,762,052,096 / 182,250,139,050,000 | 6,191,762,052,096 / 182,250,139,050,000 | Match |
| Merge visits | 3N + N check | 33,177,600 / 180,000,000 | 33,177,600 / 180,000,000 | Match |
| Row visits | 5N frame reads + N apply + N check | 58,060,800 / 315,000,000 | 58,060,800 / 315,000,000 | Match |
| Naïve row visits | W×N, one frame | 31,850,496,000 / 405,000,000,000 | 31,850,496,000 / 405,000,000,000 | Match |
| Cold merge example | 4N + (3+1)N upload and copy | 360,000,000 at 45 MP | 66,355,200 / 360,000,000 | Match |
| Statistic peak | 2P+M+4096 B | 284.77 / 1,544.96 MiB | 284.77 / 1,544.96 MiB | Match |
| Pull-push peak | 16(2N+n₁) B; n₁=2,073,600 / 11,250,000 | 284.77 / 1,544.95 MiB | 284.77 / 1,544.95 MiB | Match |
| Search peak | 2P+M+11×16 B; nine query texels plus current and best | 284.77 / 1,544.95 MiB | 284.77 / 1,544.95 MiB | Match |
| Merge peak | 4P including three resident inputs | 506.25 / 2,746.58 MiB | 506.25 / 2,746.58 MiB | Match |
| Row peak | 6P+5H×16+4096 B; vectors and workspace=176,896 / 404,096 B | 759.54 / 4,120.26 MiB | 759.54 / 4,120.26 MiB | Match |
| Guest pixel loans | Host 0; whole P per span, 2P total; tiled 2×16×256² B live, 2P cumulative | 0; P=126.5625 / 686.65 MiB; 2P=253.125 / 1,373.29 MiB; tiles 2 MiB live | Same; 1 MiB per tiled span | Match |
| PR051 levels UHD | Ceil-halve each axis from (3840,2160) through (1,1); multiply pairs | 8294400,2073600,518400,129600,32400,8160,2040,510,135,40,12,4,1 | 8294400,2073600,518400,129600,32400,8160,2040,510,135,40,12,4,1 | Match |
| PR051 levels 45 MP | Ceil-halve each axis from (9000,5000) through (1,1); multiply pairs | 45000000,11250000,2812500,703125,176219,44274,11139,2840,720,180,45,15,6,2,1 | 45000000,11250000,2812500,703125,176219,44274,11139,2840,720,180,45,15,6,2,1 | Match |
| PR051 S and passes | Sum levels excluding root; L=12/14, L push+L pull+root+check | S=11,059,301 / 60,001,065; 26 / 30 passes | S=11,059,301 / 60,001,065; 26 / 30 passes | Match |
| PR051 new backing | 16(N+2Q) B, Q=S−N+1=2,764,902 / 15,001,066 | 210.94 / 1,144.44 MiB | 221,187,264 / 1,200,034,112 B = 210.94 / 1,144.44 MiB | Match |
| PR051 cold source | Add N visits and P new bytes to resident ledger | +N visits; 337.50 MiB new at UHD | 82,944,607 / 450,006,391 total visits; 337.50 / 1,831.09 MiB new | Match |
| PR041 training | 64×64 R codes read on CPU, range ≤64, gate max(1,max−min) | 4096 CPU visits | 4096; gate 1 for range 0 or 1, 64 for range 64 | Match |
| PR041 direct | N×(5+4×9×5+5×9)=230N | 1,907,712,000 / 10,350,000,000 | 1,907,712,000 / 10,350,000,000 | Match |
| PR041 gather only | 5×9×N | 373,248,000 / 2,025,000,000 | 373,248,000 / 2,025,000,000 | Match |
| PR041 preload | 8×8 group, halo 2; (480×270 / 1125×625)×5×12² | 93,312,000 / 506,250,000 | 93,312,000 / 506,250,000 | Match |
| PR041 upload | 5(W+4 ceil(W/256))(H+4 ceil(H/256)) =5×3900×2196 / 5×9144×5080 | 42,822,000 / 232,257,600 | 42,822,000 / 232,257,600 | Match |
| PR041 staging | N to staging; raw-word check on CPU | 8,294,400 / 45,000,000 | 8,294,400 / 45,000,000; no additional device visits for CPU check | Match |
| PR041 inclusive | 230N+preload+upload+N | 2,052,140,400 / 11,133,507,600 | 2,052,140,400 / 11,133,507,600 | Match |
| PR041 external-only | preload+upload+N | 144,428,400 / 783,507,600 | 144,428,400 / 783,507,600 | Match |
| PR041 slot | 16(5×260²+256²)=6,456,576 B; align(260×16,256)=4352; 5×260×4352=5,657,600 B; 256×4096=1,048,576 B; uniform 256 B | 13,163,008 B | 13,163,008 B both grids | Match |
| PR041 scratch and peak | 5×12²×16=11,520 B/group; 6P+13,163,008+11,520 | 11,520 B; 771.94 / 4,132.44 MiB | 11,520 B; 809,436,928 / 4,333,174,528 B = 771.94 / 4,132.44 MiB | Match |
| PR041 transfers | 16(U+N) B, U=42,822,000 / 232,257,600; padding extra | 16(U+N) B | 817,862,400 / 4,436,121,600 B | Match |
| PR033 auxiliary budget | 2 rounds×256² reads; 2×16 B including tokens; no guest spans | 131,072 reads, 32 B, 0 loans | 131,072 reads, 32 B, 0 loans | Match |
| PR033 composite/limits | 2×256²+3N; pinned 4 anchors, 2 rounds; edge snap 256−1; whole arm 2P | 25,014,272 / 135,131,072; 4/2; 255; 2P | 25,014,272 / 135,131,072; 4/2; 255; 2P | Match |
| Quantization | b=8/16, D=255/65535; x=f32(0.4/D); add twice; floor(D×v+0.5) at sink | Each pass 0; final-only 1 | Each pass 0; final-only 1; float sum 0.00313725485 / 0.0000122072179 | Match |
| External flags and fixtures | R28 §4.3 ranges expanded: 11 AE+8 PR+11 PC; D45 body lines 326–333 | 30; eight | 30; eight | Match |

The checkerboard control also recomputes. For [[0,1],[1,0]] and [[1,0],[0,1]], bins are [2,2], each row
and column sums to 1, all positive value-power sums are 2, and the coarsened box is 1/2. Upper-left is 0 vs 1.
Align the block within all compared partitions. A supplied upper-left region can distinguish this pair.

## Admission

The visit cap is fixed per placement step at one evaluation/sample. Charge upstream work, overlap, validation and
probes to that step. A declaration can increase new bytes only. Peak residency and concurrent reservations must
fit adapter and pool capacity separately. Contract citations refer to the pinned design tree.
plugins-home/docs/system/limits.md:53
plugins-home/docs/system/limits.md:101
plugins-home/docs/system/limits.md:115
plugins-home/docs/system/limits.md:122
plugins-home/docs/system/limits.md:133
plugins-home/docs/system/compute.md:418
plugins-home/docs/system/plan/design/D04-contract.md:126

| Claim | Generator and evaluated inputs | D45 | Recomputed | Result |
|---|---|---|---|---|
| Four resident UHD schedules | Statistic/pull/merge/row visits 33.18M/74.65M/33.18M/58.06M ≤2²⁸; new P+4096 / 16(N+2Q) / P / P+5H×16+4096 =126.57/210.94/126.56/126.73 MiB ≤256 | Both defaults pass | Named defaults pass, including listed arrays ≤176,896 B; adapter and peak are additional admission tests | Match |
| Statistic and merge, resident 45 MP | 180M≤2²⁸; new P+4096 / P ≈686.65/686.65 MiB, >256 and <2048; peaks 1,544.96/2,746.58 MiB | Declare larger output allocation; visits fit | Same; merge peak >2 GiB is compatible with the new-byte ceiling only with qualified residency and sufficient adapter budget | Match |
| Cold merge, 45 MP | 8N=360,000,000>2²⁸ | Shown route fails | Refuse this ledger | Match |
| Pull-push and row deflicker, 45 MP | 405,006,391/315,000,000>2²⁸; new 1,144.44/687.03 MiB | Drive would need higher visit caps; keep fixed cap | Both shown GPU routes refuse even with a larger allocation | Match |
| Cold UHD pull-push | 82,944,607<2²⁸; 337.50>256 MiB before staging | Default allocation fails | Same; visits fit | Match |
| Search | 6.19T/182.25T>2²⁸; retile preserves K and donor count | Interactive example fails | Both device visit tests fail; CPU latency unmeasured | Match |
| Whole guest input/output | Each P>64 MiB; 2P>128 MiB; tiled pixel loans alone total 2 MiB | Whole defaults fail | Same; tiled aggregate also needs instance and scratch admission | Match |
| PR041 inclusive and gather | Inclusive totals and 45N both exceed 2²⁸ at both sizes; slot 12.55 MiB | Inclusive visits fail | Same despite reusable slot | Match |
| PR041 external-only | 144,428,400<2²⁸; 783,507,600>2²⁸ | Counterfactual passes UHD visits alone | Same under that accounting; D13a charges repeated shared reads | Match |
| PR033 supplied geometry | 25,014,272/135,131,072<2²⁸; reply 32 B<64 KiB; ≤4 exact anchors | Bounded selector with extra work charged | Conditional visit/reply pass; still bound backing, search/track discovery and actual inputs | Match |

D14 §A's smaller PR041 budget assumes different accounting. D13a lines 360–373 and R13d's UHD rows charge
shared reads. Keep the fixed cap. “Smallest policy change” is unproved. PR051's passes count logical waves.
A physical lowering needs qualified formats, explicit fence retirement and proven exact arithmetic.

## Census

Read physical TSV order XAE, XPR, XPS. Split each 200-row table after row 100 and checked all 300 case-block keys
against the pinned case ID set. Select GAP1 rank two by D45's status and first-need/route predicates. EC is
0 gaps + 4 native, FC 5 + 0, PC 27 + 22, totaling 32 gaps + 26 native = 58. Expanding D45's T/C labels
reproduces 6 statistic, 14 iterative/multi-scale, 4 search, 0 merge, 4 temporal, 30 other. PR033, PR101, PC059,
PC101 and PC114 get zero package credit. PC113 consumes already-merged HDR pixels.

I graded even positions against the crosswalk experiment and check. D45's labels were visible on the initial input
read, so this is an evidence-only regrade with prior label exposure. S = statistic, I = iterative or multi-scale,
G = search/donor gather, F = temporal, O = other. Fixed radius/support alone is insufficient for I.

| # | Row | Crosswalk evidence | R45 | D45 |
|---:|---|---|:---:|:---:|
| 2 | T AE050 | Propagate over separated allowed islands | I | I |
| 4 | C AE065 | Union bounds over frames including the outlier | F | F |
| 6 | T PR051 | Fill beyond a tile with a whole-image reference | I | I |
| 8 | C PR051 | Same fill, with seam and donor preservation | I | I |
| 10 | T PC003 | Pinned control-point stack across replacement/export | O | O |
| 12 | T T-PS-017 | Raw stage before demosaic, editable placement | O | O |
| 14 | T PC025 | Train one profile and share across renders | S | S |
| 16 | T PC013 | Global grid, extent and seam-free resampling | O | O |
| 18 | T T-PS-015 | Refresh full-resolution mask after source change | O | O |
| 20 | T PC035 | Locate distant donor for missing corner | G | G |
| 22 | T PC123 | Remap hue ranges independently and protect skin | O | O |
| 24 | T PC111 | Key and despill with independent coverage | O | O |
| 26 | T PC026 | Recover support/response and apply deconvolution | I | I |
| 28 | T PC017 | Fixed seed and physical grain scale | O | O |
| 30 | C PC004 | Linear LUT, seeded grain, and selection | O | O |
| 32 | C PC012 | Aperture highlight plus light leak, no extra scale shown | O | I |
| 34 | C PC016 | Common profile and processing across frequency bands | I | I |
| 36 | C PC020 | Emitter coordinates and float rays | O | O |
| 38 | C PC026 | Deconvolution response across bands | I | I |
| 40 | C PC028 | Prescribed wrapped projection coordinates | O | O |
| 42 | C PC032 | Hatch direction/phase across tiles | O | O |
| 44 | C PC037 | Glow falloff and star centre; finite support can pass | O | I |
| 46 | C PC041 | Prescribed warp and colour under a selection | O | O |
| 48 | C PC043 | Neutral wedge and finite highlights | O | O |
| 50 | C PC045 | Local base, protected highlights and seam continuity | O | I |
| 52 | C PC047 | Directional trace, no iterative propagation shown | O | I |
| 54 | C PC108 | One isolated band; a fixed filter may pass | O | I |
| 56 | C PC111 | Soft key and despill preserving detail | O | O |
| 58 | C PC123 | Sampled hue mapping and protected skin | O | O |

24/29 agree. Five disagreements distinguish the acceptance check from a plausible multi-pass implementation.
PC026's grade assumes recovery before application, with iteration itself unproven. AE050 suggests propagation
in animated islands, an obligation beyond PR051's static alpha-hole profile.

| Primary obligation of the 30 D45 Other rows (all PC) | Count | Target/case keys |
|---|---:|---|
| Pin, freshness, or proxy-to-final custody | 7 | T/C PC003, T/C PC010, T T-PS-015, T T-PS-024, T PC004 |
| Native raw stage before demosaic | 1 | T T-PS-017 |
| Prescribed sampling, global coordinates or extent | 7 | T/C PC013, T/C PC027, T/C PC028, C PC041 |
| Local/point effects, including masks, layout and deterministic phase/seed | 15 | T/C PC017, T/C PC111, T/C PC123, C PC004, PC020, PC030, PC032, PC040, PC042, PC043, PC044, PC046 |

T/C PC010 also have raw-stage dependencies, especially explicit in the target. Count their primary custody
obligation once. PC004's target checks the pin and its case checks the pixel result.

## Reach

Three direct candidates are C PR061 and T/C PR051 (1+2). PR061 needs one bound training mask and independent
tint. PR051 needs a qualified exact GPU profile and seam oracle. Five further conditional rows make eight (3+5).
T/C PC025 need a sealed shared profile with the correct noise statistic. T-PS-009 needs a coordinate-aware fit
and solver outside the proposed closed list. T/C PC113 need the global HDR gain, canonical float sink and any
declared local-contrast path. Treat eight as a scenario including the fitting extension. Delivered credit is zero.

The largest single extension supported by these checks is a **qualified full-resolution PC raster adapter for
declared finite source footprints**. Bind source coordinates, edges, extent, precision, selection and the final
sink. It can address **22 additional candidate rows** within D45's Other class (7 coordinate/extent + 15 local).
Each needs its own exact footprint and reference. The five even-row regrades are outside this 22. The coverage
ceiling exceeds a pin/proxy eligibility gate (7), a pre-demosaic hook (1 primary row), or a donor primitive (4).
This is an adapter qualification of a raster route, with no vendor-equivalence credit.

## Stale descendants

**PC101 confirmed as a native-path counterexample.**

1. Embed a smart layer with a disk-linked leaf and a warm surface. Conversion copies nested layers and PSD
   resources, composites, encodes, and primes source and layer caches.
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:298
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:341
2. Change only the disk leaf. The watcher walks in-tree groups for active document links, excludes embedded UUIDs,
   and refreshes recorded direct IDs. Explicit child commit writes child bytes to parent instances. A disk leaf
   change inside a closed embed triggers neither path.
   plugins-photocraft/crates/doc/src/lib.rs:1313
   plugins-photocraft/crates/engine-core/src/link_watch.rs:49
   plugins-photocraft/crates/engine-core/src/link_watch.rs:203
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:353
3. Replace Contents decodes the replacement, fits the placement and refreshes direct shared instances. Data Sets
   flattens its source, then installs original bytes or a clipped raster bundle on the target with a fresh ID.
   The clipped arm can bake stale pixels before the new ID is assigned.
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:37
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:240
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:265
   plugins-photocraft/crates/engine-core/src/cmd/variables_cmds.rs:224
   plugins-photocraft/crates/engine-core/src/cmd/variables_cmds.rs:282
4. The source key includes outer bytes, format and decode context. Warm hits return before decode. Placed and
   filter keys inherit outer identity and placement/parameters. A hit bypasses composition. A miss can decode
   stored nested smart surfaces and composite the same stale pixels. Recomposition can certify equal stale planes.
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:102
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:384
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:40
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:299
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:592
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:626
   plugins-home/docs/system/plan/design/D18-gap-resolutions.md:110
5. Batch prepares a scratch copy. Recorded Save captures a snapshot that batch can encode if the document closes
   or another becomes active. Otherwise the final encoder can see edits made after Save. Check the exact chosen
   document at both writers. Preflighting before the action alone misses changes inside it. The ordinary flat
   JPEG path composites the prepared document before encoding. The linked-file option in Save governs PSD embedding.
   plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:487
   plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:516
   plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:1361
   plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:1394
   plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:278
   plugins-photocraft/crates/io/src/lib.rs:1512
   plugins-photocraft/crates/io/src/flat.rs:2046

**PC114 confirmed in the native reference-read analogues.** Match Color resolves an open reference, renders the
named layer or flattens the reference, computes Lab statistics, then edits. The compositor delegates smart
layers to their cached surface. Apply Image resolves and clones its reference snapshot, then reads the selected
surface or composite planes before editing. The same changed leaf can therefore leave derived statistics or
planes stale while the outer cache and document revision stay equal. This is source-path evidence for refusal.
plugins-photocraft/crates/engine-core/src/cmd/adjust_cmds.rs:1008
plugins-photocraft/crates/engine-core/src/cmd/adjust_cmds.rs:1033
plugins-photocraft/crates/engine-core/src/cmd/channel_cmds/calc.rs:47
plugins-photocraft/crates/engine-core/src/cmd/channel_cmds/refs.rs:107
plugins-photocraft/crates/engine-core/src/cmd/channel_cmds/refs.rs:361
plugins-photocraft/crates/engine-core/src/cmd/channel_cmds/refs.rs:449
plugins-photocraft/crates/compose/src/content.rs:82
plugins-photocraft/crates/doc/src/lib.rs:877

## Expressiveness and authoring

D45 lists **sum, mean, min, max, fixed histogram and fixed moments** on a bound source, mask/region and scope.
Named luminance or log-luminance binds the domain. Row/column modes reuse those accumulators in bounded vectors.
Pyramid levels are raster ports supplied by a named schedule. Five crosswalk needs exceed the closed list.

| Need | Small bounded tile fold |
|---|---|
| T-PS-009 masked spatial sky-gradient fit | Yes for sufficient statistics of a fixed basis, e.g. x·luma, y·luma and coordinate cross-products. Requires a bounded deterministic solve, singular-fit handling and an application pass. |
| T/C AE065 crop union including off-playhead alpha outlier | Yes for bounding-box unions over occupied coordinates and authorized frames. The closed value reductions lack spatial extrema of occupied coordinates. Temporal admission still applies. |
| T/C PC035 distant patch donor search | A score/index argmin fits for one predeclared query and donor set. Whole-image repair needs bounded query identities, neighborhood reads, scratch and per-query pixels. |
| T/C PR041 motion-aware five-frame denoise | A per-pixel argmin fits, but a per-tile summary cannot supply a displacement field and shifted neighborhood output. Needs a raster schedule with bound frame access. |
| T/C PR051 cross-scale alpha-hole fill | Needs ordered raster levels and barriers. A fixed-size summary cannot retain the spatial state needed to reconstruct the image. |

A host fold over immutable, prebound tiles can add typed spatial reductions. An author-defined fold adds
read-only tile loans, fuel, accumulator validation, checked arithmetic, cancellation and metered crossings.
Bound state and outputs, define empty masks, ties, overflow and non-finite values, and seal all inputs.
Proven associative integer accumulators can merge freely. Float folds need a canonical partition and merge tree
or exact accumulation for retile invariance. Pixel-dependent demands still spend declared probe budget.

**Image mean.** Learn the bound source/stage, channel or colour domain, whole-image scope and optional mask,
then feed the typed mean to the map. The profile states empty-mask behavior and numerical guarantees.
**Two-level pyramid blur.** Learn a named blur revision, bound input grid and stage, level count, radius/edge
parameters and result grid. The host owns barriers and lifetimes. D45's first edition only selects PR051
pull-push. A two-level blur needs its own qualified profile. plugins-home/docs/system/compute.md:565

## Verdicts

| D45 section | Verdict | Exact disposition |
|---|---|---|
| Package census | Revise | Publish the Other split and distinguish checks that require multiple passes from implementations that might use them. Keep the R28 count separate. |
| Admission arithmetic | Revise | Add per-step visits, cumulative new bytes, array and peak columns. Limit “fits” to named caps. Define HDR result alpha and invalid weights, row gain and empty rows before describing those stress profiles as exact. |
| Assignment 3, PR041 | Accept conditional refusal | Keep repeated shared taps charged. Delete “smallest policy change”; retain the smaller count as counterfactual. Bind patch provenance and D14 code domain in any CPU qualification. |
| Assignment 3, PR051 | Block GPU credit | Supply actual lowering, binary32 rounding/contraction/subnormal and donor-word proof, exact edge/zero conventions, last-use/fence ledger and odd-grid oracle through actual sinks. |
| Assignment 8, PR033 | Revise | Specify 16 B total per reply including token, bind all controlling observations and selected sample. Limit checkerboard construction to a common summary cell and value-only moments. Cite D38 §2/§8 and D39 §1 as proposals. |
| Assignment 5, PC101/PC114 | Accept initial refusal | Check demanded compounds before acquiring pixels. Recheck actual recorded or active batch output and derived-input/target closure before publication. |
| Write-back and precision | Revise | Name the quantized edition and distinguish native binary32 rounding. Require round-trip representability for any sink receiving a float-exact offer. |
| Options and recommendation | Revise | Show one mean declaration with empty behavior. State the blur availability. Publish 3 direct plus 5 further contingent candidates with the extra fitting dependency. |
| Fixtures | Revise | Keep eight groups. Split closed-Save/post-Save active arms; add flat reference success and raw donor-word checks. Pin row exclusion during estimation versus correction, HDR alpha and invalid weights, and true half ties plus adjacent values. |
| Exact amendment text | Revise | Use placement evaluation/sample scope in D04. Move the plate amendment into D07's actual consumer/writer sections (§2 and §5/§7 as applicable). In D08 require representability for float-exact delivery to integer sinks and check the exact encoder input. |

Native integer results clamp before selection mixing and the encoder scales/adds in binary32 before truncation.
For the U16 input f32(0.5/65535)=0.000007629510946571827, floor(f32(f32(65535·v)+0.5)) gives 1 and the draft's
binary64 operation gives 0. This is an expected difference between editions. The exact binary32 tie v=0.5 gives
128/32768 under the draft's rule with D=255/65535.
plugins-photocraft/crates/plugins/src/apply.rs:194
plugins-photocraft/crates/plugins/src/apply.rs:226
plugins-photocraft/crates/raster/src/lib.rs:489
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:647

### Three required changes

1. Publish step visits, new bytes and peak ledgers. Preserve the fixed visit cap and gate PR051 GPU credit on
   exact numeric parity, lifetime bounds and the actual consumer checks.
2. Classify demonstrated checks separately from plausible lowerings and name each candidate's remaining work.
   Define reduction domains and merge behavior. Require separate fitting and blur profiles to offer those paths.
3. Enforce leaf or qualified-closure proof at actual reference/derived reads and batch encoders, including
   recorded Save snapshots and active results. Recheck at publication and enforce the selected sink's precision.
