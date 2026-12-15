# D45 · Whole-image and multi-pass raster work

> **Integrator note (Fable, 15 December 2026).** Task GAP-3, returned by 08:20 UTC. Whole-image and multi-pass raster
> work for a package of 58 crosswalk rows (49 of them PhotoCraft). Its own estimate of reach is 3 to 8 rows.
> Recomputation review R45 is running. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md);
> dispatch is in the [queue](QUEUE.md).

15 December 2026 · task GAP-3 · EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · design ed2af48.
Sol Medium draft, a proposal, not reviewed; source reading and arithmetic only.

## Package census

GAP1, “Packages in design priority order” and “Recount rules”, defines a primary-blocker package. Reproduce it in XAE,
XPR and XPS by selecting gap and routed-native-change rows, then taking first needs token `jobs` in EC, `compute` in FC
and the rank-two predicate in PC. In PC that predicate is T-PS-017, any routed-native-change, route beginning §3 except
PC114, exact §10, or PC013/PC017. Use the first and second blocks of each TSV as target (T) and case (C). Each block
has 100 rows (arithmetic count). Verify second-block IDs against the pinned cases.tsv set. Count editor, block and ID
as the row key. The kind below is a judgment about the check and its likely raster work.

| Kind | EC rows | FC rows | PC rows |
|---|---|---|---|
| One-pass statistic before mapping | — | C PR061 | T PC025, T-PS-009, PC113. C PC025, PC113. |
| Iterative or multi-scale | T/C AE050 | T/C PR051 | T PC104, PC026. C PC012, PC016, PC026, PC037, PC045, PC047, PC104, PC108. |
| Search or donor gather | — | — | T/C PC035, PC110. |
| Many-image merge | — | — | — |
| Temporal statistic or motion estimate | T/C AE065 | T/C PR041 | — |
| Other raster, including freshness, format or fixed support | — | — | T PC003, PC027, T-PS-017, PC010, PC013, T-PS-015, T-PS-024, PC123, PC004, PC111, PC028, PC017. C PC003, PC004, PC010, PC013, PC017, PC020, PC027, PC028, PC030, PC032, PC040, PC041, PC042, PC043, PC044, PC046, PC111, PC123. |

| Count (arithmetic, expand each T/C into two rows) | EC | FC | PC | Total |
|---|---:|---:|---:|---:|
| One-pass statistic | 0 | 1 | 5 | 6 |
| Iterative or multi-scale | 2 | 2 | 10 | 14 |
| Search or gather | 0 | 0 | 4 | 4 |
| Many-image merge | 0 | 0 | 0 | 0 |
| Temporal | 2 | 2 | 0 | 4 |
| Other raster | 0 | 0 | 30 | 30 |
| Total | 4 | 5 | 49 | 58 |

Gaps are 0 + 5 + 27 = 32 and native changes are 4 + 0 + 22 = 26 (arithmetic). AE065 scans frames for a crop union.
PR041 goes under temporal because motion search serves the five-picture estimate. PC110's donor class reflects its
protected speck check, with its actual search method unspecified. PC028 projects an existing panorama by coordinates.
PC113 tone-maps an already merged HDR plane. PC059's editable frequency separation is outside the package, as are PR033
clean plate, PR101 row deflicker, PC101 and PC114. R28 §4.3's 30 conditional rung flags are a separate arithmetic
count. Use HDR merge below as a stress workload. No focus-stack or stitch row receives package credit.

## Admission arithmetic

All quantities in the schedules, tables and fixtures are arithmetic bounds or explicit design inputs unless marked
estimate. Dates, revisions, case IDs, format names and citations are labels. UHD uses (W,H) = (3840,2160). The 45 MP
example uses (9000,5000), since aspect ratio affects row vectors, tile count and pyramids. Set N = W×H, P = 16N bytes
for one RGBA binary32 plane, M = 4N for one scalar binary32 mask, MiB = 2^20 bytes. Thus N = 8,294,400 / 45,000,000 and
P is 126.5625 / 686.6455 MiB, respectively. Use one worker and T = 256-pixel interiors, with ceil(W/T)×ceil(H/T) = 135
/ 720 tiles. No halo is assumed unless given.

D04 §3 and pinned limits §§3–7 independently cap `device.texels` at 2^28 = 268,435,456 (32.36 / 5.97 per pixel), new
device allocations at 256 MiB by default (declared up to 2 GiB), and storage arrays at 64 MiB by default (declared up
to 1 GiB). A Processor defaults to 128 MiB and a span to 64 MiB (declared whole frame up to 1 GiB per span, with
simultaneous memory still charged). The app pool defaults to a quarter of RAM bounded between 1 and 16 GiB. Check the
actual adapter, pool and concurrent reservations. Peak live bytes include resident inputs. Freeing then reallocating
counts again toward cumulative new device allocations.

The device tables use input texel visits, including repeated taps and the named validation reads. The resident-device
examples assume qualified input textures already resident and a device sink. Add any actual staging copies, decoder and
transitive visits to the same ticket. Writes and arithmetic have separate work costs even when they contribute no input
visits. Textures are distinct from storage arrays. The peaks below are named live payloads, before padding, runtime,
history, decoder, cache or retirement overhead. Exact CPU variants have zero device visits if the whole route is CPU.
Their CPU work is still admitted separately. No timing or deployment follows from these calculations.

### Five workloads

- **Statistic, PR061 shape.** Scan known source and mask for global luminance extrema, then map source pixels using the
  same extrema and preserve the independent tint. The example uses the mask for training only. Passes read 2N, N and N
  (output check). Reserve one reusable 4096-byte metadata area for staged partials, merge and checked result.
  Stream-combine partials in fixed tile order within that area. CPU reduction can also use exact running extrema.
- **Multi-scale, PR051.** The pull-push schedule below generates the exact ledger and payload.
- **Search, PC035 stress.** One pass validates a scalar hole mask (N) and initializes a private output from the source
  (N). For K = ceil(N/100) marked queries (assumed fixture input), cache the query 3×3 patch once and exhaustively
  score every pixel centre as a 3×3 donor (9 + 9N reads per query), retaining the best valid centre, in row-major tie
  order. An admitted donor mask would add reads. Use source-only donors and clamped edges. Retain the two centre
  texels (current and best) beside the query patch and write the best centre. Validate the private output (N). This
  models an exact exhaustive search over an immutable source, with vendor equivalence unestablished.
- **Merge stress.** Fuse three already aligned same-grid radiance captures in one scan. Fixed, declared exposure scales
  and per-pixel weights encoded in the fourth lane, fixed order, and reject zero total weight. Consume three inputs per
  output and check output separately. This assumes alignment and weights exist. Focus weights or panorama alignment,
  warps and expanded output grids all have additional work and live backing. The fused example takes weights from the
  input and scales from the profile.
- **Temporal, PR101 shape.** Reduce each of five resolved frames into row statistics, then derive correction per row
  and apply to centre pixels. Use a sealed stripe exclusion region (arithmetic rectangle predicate) and per-row
  sum/count in fixed order, with 16 bytes of state per row per frame. The correction is computed from those row values
  as they are read by a row worker. Stage vectors in at most five such arrays plus a 4096-byte workspace. Charge 5N
  frame reads, N centre reads and N check reads. Row vectors are bounded metadata with separate memory/work charges,
  accessed through scalar buffers. If materialized as textures, add their reads. The naïve one-frame row scan in each
  output lane costs W×N = 31,850,496,000 / 405,000,000,000 reads before any other frame, as each lane reads W samples.
  A row reduction shares the result.

| Workload | Visits generator (arithmetic) | UHD visits | 45 MP visits | Guest pixel loans, either size | Named peak formula and UHD / 45 MP MiB |
|---|---|---:|---:|---|---|
| Statistic | 2N + N + N | 33,177,600 | 180,000,000 | 0 in host kernel. Optional guest map loans input+output, ≤2 MiB live, 2P cumulative | 2P + M + 4096 B = 284.77 / 1,544.96 |
| Pull-push | 6S + 1 + N, S defined below | 74,650,207 | 405,006,391 | 0 in host kernel | 16(2N + n₁) = 284.77 / 1,544.95 |
| Exhaustive search | K(9 + 9N) + 3N | 6,191,762,052,096 | 182,250,139,050,000 | 0 in host kernel | 2P + M + (9+2)×16 B = 284.77 / 1,544.95 |
| Aligned merge | 3N + N | 33,177,600 | 180,000,000 | 0 in host kernel | 4P = 506.25 / 2,746.58 |
| Row deflicker | 5N + N + N | 58,060,800 | 315,000,000 | 0 in host kernel | 6P + 5H×16 B + 4096 B = 759.54 / 4,120.26 |

A full-frame guest input and output would loan 2P = 253.125 / 1,373.29 MiB, with each span P = 126.5625 / 686.65 MiB.
Both fail the default span and aggregate Processor tests. Contrast a tiled guest map with two 16T²-byte spans, totaling
2 MiB live and 2P cumulatively. Guest copies, staging, instance reservation and native surfaces are distinct if
allocated separately.

**Decisions.** With resident inputs, statistic, pull-push, aligned merge and row deflicker are inside the UHD visits
cap. The full-resolution output and the listed auxiliaries are inside the default new-device ceiling for those
schedules. For statistic and aligned merge at 45 MP the visits still fit. Their resident full-plane schedules require a
declared output allocation of at least P plus auxiliary bytes, and corresponding adapter and pool capacity. Otherwise
use a separately qualified CPU route or prove a streaming GPU ledger. For example, streaming all three merge inputs and
copying the output can add (3+1)N visits conservatively, so 8N = 360,000,000 at 45 MP fails. Pull-push and row
deflicker at 45 MP would require per-ticket ceilings of at least 405,006,391 and 315,000,000 respectively for these GPU
schedules, plus the memory admission. Keep the existing cap and use a qualified exact CPU/offline offer where
available. A named timing test must precede any interactive offer. The exhaustive search is too large for a reasonable
interactive cap at either size. A saved job still needs a bounded domain or an independently qualified faster search.
Tiling alone preserves the exhaustive count.

## Assignment 3 · Exact schedules for PR041 and PR051

### PR041 · Motion-aware spatial and temporal denoise

Keep both target and case conditional. Use D14 §A's bounded original filter and arithmetic domain as a test profile,
extended to identical binary32 storage for this analysis. A profile command scans a selected 64×64 patch once (4096
visits on CPU) at the declared training stage and saves the bound source and profile. For a concrete qualification arm,
read opaque finite R codes, require code range max−min ≤64 and use gate max(1,max−min) in the gather. The max-range arm
reproduces D14's gate. This is a specified flat-patch check, with no claim of equivalence to the vendor's profiling.
Reject a missing, textured or changed training patch.

Resolve five genuine stage-matched pictures, source indices t−2 through t+2 around the mapped centre, under D07 §5 and
D13a “Admission and UHD”. Require exact support or refuse at trims and missing decode. Train once per profile change,
then per output pixel load the centre cross once, compare nine integer shifts for each neighbour using five SAD terms,
and gather all five shifted 3×3 patches in fixed order. Fuse search and gather within an 8×8 workgroup with halo 2. Tie
order, weights, signed nearest-even division and alpha follow D14 §A. Use the CPU raw-word output check on readback.
The weighted spatial filter is joint and non-separable, so a temporal-then-spatial approximation cannot qualify (R28
§4.3).

| Motion ledger (arithmetic) | Generator | UHD | 45 MP |
|---|---|---:|---:|
| Direct visits before copies | (5+4×9×5+5×9)N = 230N | 1,907,712,000 | 10,350,000,000 |
| Shared preload | ceil(W/8)ceil(H/8)×5×12² | 93,312,000 | 506,250,000 |
| Haloed tile upload read | 5(W+4ceil(W/T))(H+4ceil(H/T)), clamped duplicate edge loads | 42,822,000 | 232,257,600 |
| Output to staging | N | 8,294,400 | 45,000,000 |
| Shared schedule, all reads charged | 230N + preload + upload + N | 2,052,140,400 | 11,133,507,600 |
| Counterfactual, count external image reads only | preload + upload + N | 144,428,400 | 783,507,600 |

Even gather alone needs 45N = 373,248,000 / 2,025,000,000 before preload. R10 §§1.2,5 and D13a “Admission and UHD”
require shared reads to count. D14's smaller figure explicitly depends on a different interpretation. The smallest
policy change that passes this UHD lowering is a trusted-kernel profile that meters device image backing reads under
the current cap and admits shared/register work under a separate finite bound (here at least 230N logical taps, plus
bounded fixed operations/barriers). That still needs a revisioned host lowering, IR and CPU oracle parity,
adapter/custody qualification and measured deadlines. An alternative numeric waiver for this very lowering needs at
least 2,052,140,400 inclusive visits at UHD and is unwarranted. Neither the shared-read exemption nor the original cap
admits this schedule at 45 MP. Keep the policy and the FC-GPU claims conditional. A bounded CPU exact Job is an
independent offer with a visible route and no playback claim.

Peak, one cold upload slot. Host retains 6P (five originals and private assembled output). Device textures use
16(5×260²+256²) bytes. Upload strides align 260×16 to 4352 bytes, yielding 5×260×4352, with 256×4096 output stage bytes
and 256 uniform bytes. Sum = 13,163,008 bytes. Workgroup scratch forecast is 5×12²×16 = 11,520 bytes per group,
reserved from device local resources. The named backing total including one group's scratch is 771.94 / 4,132.44 MiB,
with concurrent groups' local scratch and runtime extras accounted separately. Useful transfers are 16(upload+N) bytes,
with row padding additional. Guest pixel loans are zero. Tile/fence reuse provides the allocation bound and never
resets visits.

### PR051 · Exact alpha-hole pull-push

Qualify one host-owned schedule with an independent whole-image oracle. Bind binary32 RGB in [−16,16] (profile input)
and straight alpha in [0,1]. Use nearest-even binary32 operations with subnormals preserved, fixed order and no
contraction. At level zero an alpha-positive sample contributes its straight RGB and unit weight. Alpha-zero means
zero contribution and weight. The fused final pull copies all alpha-positive original samples unchanged.

Set w₀=W, h₀=H, wᵢ₊₁=ceil(wᵢ/2), hᵢ₊₁=ceil(hᵢ/2), nᵢ=wᵢhᵢ. Stop at the first 1×1, level L. Each push averages the four
weighted children and their weights in row-major order, at fixed factor 1/4 with missing children zero and no read.
Root divides by its weight or refuses a donorless input. Pull to each finer level. A positive-weight cell normalizes
its own stored value. Zero-weight cells take bilinear interpolation of four clamped centres from the coarser filled
level at the globally mapped coordinate ((x+1/2)/2−1/2, (y+1/2)/2−1/2), x then y. Output alpha for filled level-zero
holes is one. Read source directly at level zero and fuse normalization with the pull. The full extent, origin, odd
edges, tile seams and mixed alpha are part of the profile.

| Grid | n₀ through nᴸ (arithmetic) | S = sum(n₀…nᴸ₋₁) | Dispatch passes = 2L+2 with root and check |
|---|---|---:|---:|
| UHD | 8294400, 2073600, 518400, 129600, 32400, 8160, 2040, 510, 135, 40, 12, 4, 1 | 11,059,301 | 26 |
| 45 MP | 45000000, 11250000, 2812500, 703125, 176219, 44274, 11139, 2840, 720, 180, 45, 15, 6, 2, 1 | 60,001,065 | 30 |

Push reads exactly S because each actual child is visited once. Root reads one. Pull costs at most 5S (one fine and up
to four coarse per site, with repeated clamped taps counted). Check reads N. Hold push levels until consumed, reuse a
place for the checked root, and allocate separate pulled levels, releasing the two last-use inputs after their fences.
Peak is the finest pull, 16(2N+n₁), including the original resident input. Conservatively charge cumulative new bytes
as 16(N+2×sum(n₁…nᴸ)), counting both pushed and pulled nonzero levels even if reused or updated in place. That is
210.94 / 1,144.44 MiB, generated from sum(n₁…nᴸ)=S−N+1. At UHD it passes the two relevant device defaults on paper with
qualified resident input. A cold source copy adds N visits and P new backing if needed, taking new allocations to
337.50 MiB before staging, which needs a declaration or a different exact staging plan. 45 MP fails visits even on the
resident path. Zero guest pixel loans. A qualified CPU variant or offline job can retain identical order with host-kept
planes and needs sufficient pool, backing and deadline. A `PyramidLevel` input alone cannot express the pull,
intermediate lifetimes or completeness. Until both route and oracle qualify, keep PR051 conditional at D28's Node rung.
This profile implements the stated pull-push semantics, with no inferred proprietary equivalence.

## Assignments 8 and 5 · Selection and freshness

### PR033 · Clean plate

**Pass for a bound solve result, fail for unrestricted pixel-derived selection using declared statistics alone.** If a
sealed D22 track/result gives eligible plate IDs and patch coordinates, E4 in R28 §6 selects a record value and
resolves the chosen exact anchor. Zero pixel probe rounds. A fixed declared list of candidates with fixed masks and an
agreed score can also be reduced in one set. Preserve the record, mask and sample identities in the closure. If
candidates or support depend on pixels, D38 §8's fixed summaries cannot, in general, make the selection. For example,
swap the two 2×2 checkerboards with values zero and one inside a known 2×2 block. Full histograms, moments of pixel
values, row and column summaries and coarser box averages agree, yet the upper-left target has opposite occlusion.
Place this pair inside any same-summary tile. An explicitly authorized region statistic after locating the target
distinguishes them. Exposing level-zero pixels would be a pixel read with its own cost.

Keep D39 §1's explicit program route for those pixel-derived cases. Example admitted envelope: two probe rounds, one
each for the current candidate and its selected successor, each scanning at most a declared 256² score window with a
host predicate and returning a 16-byte score and branch token (32 bytes total, zero guest pixel loans). Reserve up to
2×256² = 131,072 pixel reads plus the final render and dependency work. E.g. a known-geometry one-tap plate composite
reads centre+plate and checks output, 3N, so total 25,014,272 / 135,131,072 before warps, tracking/region discovery,
transfers and upstream costs. This bounds a selector with supplied geometry and candidate-score kernel. General match
or segmentation needs its own offer. Count distinct declared frame slots and anchors per D13a, including probe
candidates, even if the selected sample hits a cache. At most four exact anchors and two rounds under pinned limits §6.
Output and admission use only the sealed selected plate; closure also includes every observation that determined the
branch. A missing, changed, revoked or unqualified candidate invalidates its dependent choice, with no substitute
frame. R38 §4's discovered histogram box has the same dependency problem, with up to 256−1 = 255 pixels of boundary
snapping per side or 2P whole-plane loans for its guest whole-frame arm.

### PC101 and PC114 · No recursive freshness proof on these routes

**Fail with D18 §1 and D08 W40–W44 alone.** D18 §1's delivery-unit certificate addresses recomposition and named
dependencies. Equal recomposition of already stale pixels gives no evidence about descendants. W40 names a derived-read
preflight, W41 names containment, W42 identity, W43 explicit child saves and W44 linked refresh. D08 §§3,5,6 needs a
host proof spanning these.

- PC101 native analogue. Replace Contents reads and decodes, then installs fitted shared bytes and refreshes each
  direct instance. Evidence, plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:240,
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:37. Data Sets instead embeds the fitted source
  for the target alone with a new contents ID and refresh. Evidence,
  plugins-photocraft/crates/engine-core/src/cmd/variables_cmds.rs:282,
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:265. A batch prepares a scratch document, runs
  actions (which can save) and otherwise encodes that copy. Both the action's saver and final batch saver need
  preflight before bytes. Evidence, plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:487,
  plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:500,
  plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:516.
- W41 can place an embedded document with smart descendants and a primed source composite cache. W43 replaces child
  bytes and refreshes direct instances when the child explicitly commits. W44 stamps linked paths found by walking the
  active document's in-memory layer tree. It excludes PSD embedded UUIDs and never walks embedded document payloads for
  their external links. Evidence, plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:298,
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:341,
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:353,
  plugins-photocraft/crates/engine-core/src/link_watch.rs:49,
  plugins-photocraft/crates/engine-core/src/link_watch.rs:203, plugins-photocraft/crates/doc/src/lib.rs:1313.
- Counterexample for PC101. Put a disk-linked leaf inside the embedded mockup. Change only the disk leaf. Outer bytes,
  transform and ancestry stay equal. The source composite cache keys on outer bytes, format and decode context. The
  placed and filter-stage keys likewise lack a verified leaf token. A warm refresh can hit before composing. On a miss,
  decoding and flattening may still use stored child pixels. Replacing a sibling variant or hashing the output leaves
  this hole. Evidence, plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:102,
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:384,
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:40,
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:592,
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:626.
- PC114 native analogue. Match Color resolves a named reference document and optional layer, renders that layer or
  flattens the document, computes Lab statistics and applies the target edit. The W40 Apply Image analogue also
  resolves a reference into planes before starting its edit. Both can observe a smart-layer surface via the compositor,
  which reads its cached pixels. Float conversion and statistics cannot reveal the missing child generation. Evidence,
  plugins-photocraft/crates/engine-core/src/cmd/adjust_cmds.rs:1008,
  plugins-photocraft/crates/engine-core/src/cmd/adjust_cmds.rs:1033,
  plugins-photocraft/crates/engine-core/src/cmd/channel_cmds/calc.rs:47,
  plugins-photocraft/crates/compose/src/content.rs:82, plugins-photocraft/crates/doc/src/lib.rs:882.

Choose **explicit refusal for unqualified nested inputs in the first release**. Qualify a direct, provably leaf raster
payload under ordinary D08 checks. Refuse a demanded nested or opaque compound document, or a linked/embedded input
whose leaf status, actual bytes or authority cannot be proved. A compound snapshot may preserve records and show marked
stale previews. Later recursive qualification would require a bounded authorized resolver at the actual stage, ordered
occurrence and input-content identities through every consumed leaf, cycle detection on the active path (shared
siblings are legal), and rechecks at every D04 eligibility boundary. Neither a document revision nor a stored cache
digest can stand in for that closure.

## Write-back and precision

PORT1 “C · curves” and “Minimum normative delta” separate the incoming and outgoing domains. PhotoCraft's legacy band
path clamps integer results before selection mixing and encodes the band in the surface's storage format. Its
normalized integer conversion scales by 255 or 65535, adds binary32 0.5, then truncates. Native smart masks mix after
the stack. Evidence, plugins-photocraft/crates/plugins/src/apply.rs:196,
plugins-photocraft/crates/plugins/src/apply.rs:226, plugins-photocraft/crates/raster/src/lib.rs:492,
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:647.

For the explicit quantized edition, decode stored inputs once and evaluate every pass, mask, blend and mix in the
declared float working representation. Bind both colour transformations, alpha and channel order. Publish using the
named destination transform once, then clamp normalized finite destination channels and use round-to-nearest with ties
upward `floor(D × clamp(v,0,1)+1/2)` with D = 2^b−1, b = 8 or 16, evaluated on the exact binary32 value in binary64.
This pins the rule separately from native binary32 multiply/add. Check validity before deliberate quantization. Refuse
a float-exact result in an integer sink unless representability and exact round trip are established for that result.
For example, let e = 1/D and add 0.4e in each of two passes to code zero (parameters rounded to binary32). Converting
each pass gives 0 then 0. Converting the final 0.8e gives code 1, and the float result retains 0.8e. In a frequency
split, a negative high-pass residual clips to zero if written as unsigned between passes. HDR values above one can
likewise clip before a later exposure correction. The float working rule prevents intermediate loss. An integer input
already lacks precision relative to an originally float capture.

## Options and recommendation

- **Closed reductions.** Author names a typed value on a bound source, mask/region and scope. Start with deterministic
  sum, mean, min, max, fixed histogram and fixed moments. A named luminance or log-luminance selector binds the domain.
  Row/column modes reuse these accumulators with bounded vectors. A pyramid level is a bounded raster port, supplied
  only by a named schedule. Cost is a scan per requested statistic or fused group and restricted state. Serves global
  profiles and row statistics. First-plugin syntax never needs a statistic.
- **Bounded probes.** Explicit programs write a bounded branch over typed score/record replies and a predeclared
  envelope for subsequent reads. Costs admitted scans, crossings, immutable slot reservations and provenance for losing
  candidates. Serves adaptive clean plates or regions, with full bounds for discovery. Normal nodes use unchanged
  declarations.
- **Tiled multi-pass.** Author initially selects a qualified versioned pull-push profile with declared inputs and
  parameters. Host owns the levels, fences, release and cumulative ledger. Serves multi-scale work and, with separate
  profiles, some merges. Costs intermediate backing, barriers and whole-result checks. First plugin keeps its one-pass
  route.
- **Whole-image saved Job.** Author declares a bounded input domain, exact work and memory, output and adoption
  semantics. User runs it explicitly. Cost includes private backing, checkpoint/restart, and saving one result with
  sealed dependencies. Useful for heavy search, merge and high-resolution CPU work after qualification. First plugin
  remains a node.

Choose closed reductions plus one host tiled schedule for PR051, with the existing bounded probe facility retained only
for explicit adaptive programs. Use the normal D04 lifecycle and keep the basic node path unchanged. Defer arbitrary
pass graphs, shared-tap exemptions, unbounded search and any new whole-image Job API in the first release. Existing Job
plumbing can qualify individual offline workloads separately. Estimate **3–8 candidate package rows** assuming
qualified stages and sinks. The lower scenario is PR061 plus both PR051 rows (1+2), and the upper adds the five PC
statistic rows if profile, fitting and HDR/precision conditions close. These are candidate routes. Native changes,
nested refusals and demonstration counts receive zero credit from this draft.

## Fixtures

| Fixture | Oracle and cheapest wrong implementation it rejects |
|---|---|
| Weighted statistic | Keep a far bright tile under zero weight. Tile order and output scale fixture are pinned. Compare one global weighted result across tiles. Rejects local histograms or ignoring the mask. |
| Motion and budget | D14 §A odd-grid moving impulses and tied shifts, gate at boundary, wrong decoder token at same timestamp, then UHD cap and revoke. Rejects 45-tap or preload-only metering and temporary CPU substitution for GPU credit. |
| Fill and pyramid | Odd grid with hole spanning tile boundaries, nonzero partial alpha, separate all-hole arm and shuffled tile order. Compare independent whole-grid words. Rejects per-tile pyramids, clamp at tile edges and overwriting donors. |
| Plate choice | Same summaries with opposite occlusion, then delete or revoke the winning exact anchor. Record-driven arm requires no probes. Rejects choosing from a global histogram, stale observation reuse and nearest-frame fallback. |
| Nested replacement | PC101 warm outer cache, change same-size linked leaf without changing enclosing bytes, then batch action Save and normal final save. Refuse before bytes. Rejects outer-only hashes and preflight solely in the final saver. |
| Nested reference | PC114 warmed reference containing a native/PSD embedded document and a changed grandchild. Refuse before derived edit. A proved flat raster reference succeeds. Rejects trusting the cloned document revision or refusing every reference. |
| Integer parity | Two 0.4/D increments from zero, a half-code tie and an over-range result at both depths. Check float intermediate and chosen sink. Rejects per-pass encode, ambiguous ties and silent clipping of a float-exact offer. |
| Merge and deflicker | Asymmetric exposure labels, a drifting band beside a fixed excluded stripe, and a missing input. Compare exact declared schedules. Rejects duplicate source for missing support, gain derived tile-locally and processing excluded pixels. |

## Exact amendment text

**D04 §3, replace the global-work sentences in Release points.**

> A raster profile that reads across tiles shall declare an exact bounded schedule. Bind each pass's input stage, grid,
> layout, precision, edge rule, read footprint, private output and last reader. Bound concurrent scratch, live and
> cumulative new backing, transfers, copies, computation and cumulative device input visits before reserve. Charge
> probes, repeated taps including shared-memory taps, overlap, validation, transitive reads and all passes to the same
> request. Backing reuse shall follow the last reader or fence and shall preserve the cumulative visit ledger. Refuse
> before execution if no qualified schedule fits. No implicit approximation, storage-precision downgrade, or restart of
> a budget at a tile or pass boundary is permitted.

**D04 §1, append to Resolve.**

> A declared reduction shall bind its kind, revision, source, exact scope and weights before reading. Only an explicit
> program may branch on a bounded admitted pixel probe. Reserve the probe envelope and subsequent demands under the
> ticket, and seal the identities and results of all observations that influence the branch. Selecting an
> already-authorized exact sample from a sealed result record requires no pixel probe.

**D28 §4, replace the declared Node cost rule.**

> For a fixed-footprint Node, compute the sum of charged visits over all bound inputs and passes at the requested
> extent, including repeated taps, validation and transitive work. A declared reduction binds a closed kind, exact
> domain and numerical rule, a bounded state and a cost ledger. A Node backed by a named whole-image schedule earns its
> rung only when the adapter, profile and all required consumers qualify that schedule under the ordinary limits. PR051
> remains conditional pending qualified pull-push. PR041 remains conditional for motion denoise. A separable substitute
> does not satisfy its joint-filter check.

**D07 §5, append to Time and picture identity for FC-GPU.**

> Profile training and frame evaluation are distinct requests. Bind trained statistics to their checked source and
> revision. Motion denoise requires the complete exact five-picture support, a qualified charged schedule and sink
> evidence for the advertised route. Until qualified, refuse that offer. A named pull-push profile may declare a finite
> global pyramid with exact push, pull, coverage, tile-edge and last-use rules. Its admission includes the complete
> expanded footprint and cumulative allocations at final quality. Refuse an unqualified resolution or route before
> submission. An offline CPU offer requires its own qualification.

**D07 §4, append to the writer and derived-output census for W04 and plate consumers.**

> A clean-plate reader may select an exact authorized anchor from a qualified immutable solve record. An explicit
> program may select from admitted bounded pixel observations where the record is insufficient. Carry both the
> observations that drove selection and the chosen decoded sample's identity through prepare, cache and writer
> hand-off. Refuse a missing or changed observation or unqualified sample before delivery.

**D08 §§3,5,6, append in order.**

> At Resolve, prove every demanded source is a qualified leaf raster or a qualified dependency closure. For the initial
> offer refuse a nested or unclassified compound input before pixel acquisition and name the first unqualified
> occurrence. In-tree groups do not by themselves imply a separate nested document.
>
> A Ready or saved rendition requires the same proof over its actual source at lookup, insertion, device submission and
> publication. Source names, outer container hashes, child caches and watcher stamps alone are insufficient. Keep
> intermediates and selection/mask mixing in the declared float profile and convert at the final qualified sink once.
> For a chosen unsigned normalized integer sink, use the destination transform, clamp to its domain and round to
> nearest with ties upward using floor((2^b−1) × clamp(v,0,1)+1/2) in binary64 for output bit depth b. An exact float
> sink requires an exact canonical round trip for the accepted output.
>
> Apply this preflight to the exact prepared batch copy before any action or final encoder writes a result, and to
> every source and dependent target of a derived edit before calculating or committing it. Repeat the ticket check at
> guarded publication. Preserve native records and allow only explicitly marked stale preview where the route permits
> it. On refusal, write no affected result and commit no derived edit.
