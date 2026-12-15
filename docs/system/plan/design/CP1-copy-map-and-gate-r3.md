# CP1-r3 · First-picture copy ledger and speed gate

15 December 2026 · Archbox · **Withhold speed claims.** Design estimates. No builds or editor runs.
Verified brief 335546c4730634d9, CP1 8bb15c31d545c1f3, RV-CP1 72f9b99c32fe2080, FP1 24418803ccf476f3
and V07 0391a0ff0e562739 (unavailable to CP1). Read both m1–m3 sets. By 09:34 UTC the lead countersigned
saved strength [0,1], fixed sigma 24 stored px (half 12), exact zero identity and RGB-only positive gain.

## 1. Full-demand ledger

Timed fixture: decoded CPU source, dense raster, default SDR, normal blend, identity placement, no mask or proxy.
P/U are packed RGBA32F/RGBA8: 33,177,600/8,294,400 B at 1080p and 192,000,000/48,000,000 B at 12 MP.
Both arms use CPU effect/compositing and ordinary GPU display upload. Count logical destinations once.
Track copies, conversions, waits, submits, staging and readbacks. Trace allocator and driver work.

**Design schedule.** Static host graph, once per evaluation, zero guest calls. Use FP1 strength [0,1].
Freeze signed crop and grid. Fetch full parent, area-reduce for half before testing straight Y709 ≥ .8
at positive alpha. Use ordered binary32 separable Gaussian with clear exterior and full denominator.
Full sigma/reach 24/72 stored px becomes 12/36 on the half grid. Match FP1:141–144 independently.
Zero strength preserves exact original. Positive strength scales spread RGB only, retaining spread
coverage for Halo. On clear, (.4,.4,.4,.5) at .5 yields (.2,.2,.2,.5). Keep output extent fixed.
At full demand threshold into A, X into B, Y into A. Stream add and any admitted single linear mask
mix into private finish. Verify store/reload. Budget the FP1 scan and charge every actual pass,
staging allocation and retained result. Recheck admission for the larger reach.

**Admission for positive strength.** N=WH, P=16N B, K=2r+1 terms/pixel/axis: 2×36+1=73 (old full,
revised half), 2×72+1=145 (revised full), +72 at full. Each RGBA term has four channel terms.
Shared f32 weights: 4K=292→580 B at full (+288 B), 292 B at half, plus 4 B denominator. If built on request,
charge K exp calls and K ordered adds. Independently check the quoted full D=60.00752258300781 (FP1:141–144).
Dense logical in-bound tap reads R=16[2KN−(W+H)r(r+1)] B. Virtual clear reads no exterior payload.
One 256² interior tile with materialized halo costs 16(256+2r)²=1,721,344→2,560,000 B at full
(+838,656 B), 1,721,344 B at half. Aggregate slots S=16(W+2r·⌈W/256⌉)(H+2r·⌈H/256⌉) B.
One clipped source read per tile repeats E=16[L(W)L(H)−N] B, L(d)=Σᵢ[min(d,i+256+r)−max(0,i−r)]
for i=0,256,…<d. R and E are different schedules, neither is measured DRAM traffic. Dense has no halo slots.
If tiled, also charge X halo rows, intermediate rereads and concurrent live worker scratch.

| Demand grid / r | Terms/axis KN | Dense scratch 2×16WH | Logical in-bound R | Tile slots S | Extra real tile reads E |
|---|---:|---:|---:|---:|---:|
| 1920×1080, old 36 → full 72 | 151,372,800 → 300,672,000 | 66,355,200 B | 4,779,993,600 → 9,369,216,000 B | 57,507,840 → 88,473,600 B | 19,878,912 → 43,653,120 B |
| 960×540 half / 36 | 37,843,200 | 16,588,800 B | 1,179,014,400 B | 15,095,808 B | 4,425,216 B |
| 4000×3000, old 36 → full 72 | 876,000,000 → 1,740,000,000 | 384,000,000 B | 27,882,816,000 → 55,091,328,000 B | 318,517,248 → 476,884,992 B | 116,213,760 → 259,799,040 B |
| 2000×1500 half / 36 | 219,000,000 | 96,000,000 B | 6,933,408,000 B | 79,629,312 B | 26,519,040 B |

Admit 2KN blur terms plus all passes. FP1:98–101 estimates EC/PC 4+1+2=7 full, 7+1=8 half and FC
4+1=5 full, 5+1=6 half. Reduction reads full P and writes reduced P. Reserve full P + reduced P (half only)
+ 2 demand P + finish + 4(K+1) B, plus overlapping native input, validation, staging, retention and display.
FC UHD half: Pfull=3840×2160×16=132,710,400 B; Pdemand=1920×1080×16=33,177,600 B, giving
Pfull+3Pdemand+4×74=232,243,496 B before finish and extras. Refuse before fetch/allocation with need and limit.

### EffectCraft · 212e73e0a0af · native Glow

CPU Glow uses full-size footage, radius 24 and changed RGB intensity. Pad=38 each side, Ppad=36,918,016 B.

| Stage | Built-in | Plugin candidate |
|---|---|---|
| Source | CPU resident associated level bytes → normalized associated encoded f32, P. Plain Bpc8 and no masks use the byte producer, so no separate post-source quantize. crates/render/src/pipeline.rs:1046,1064,1144,1171,1465 | Same source seam, then confirmed sRGB P → linear Rec.709 D65 P via divide, decode, associate, one converted P. |
| Effect support | Native Glow skips cover at a sized origin and U8 source extent. Padding allocates padded P, copies original P into it and fills clear exterior. crates/effects/src/lib.rs:471,479,495 and crates/effects/src/misc.rs:242,257 plus crates/raster/src/lib.rs:208 | Fixed rectangle and virtual clear exterior. No padded allocation or copy. |
| Effect work | Clone padded P, then overwrite bright using straight-channel threshold arithmetic in the same backing. 3 box passes per axis into 2 allocated padded P buffers. Add rewrites padded source in place. crates/effects/src/misc.rs:260,269,286,290,293 and crates/raster/src/blur.rs:135,188 | Threshold writes P scratch A, X writes P scratch B, Y overwrites A. Halo add is a computed write fused into private finish. No input clone. |
| Native return | Associated encoded f32 → alpha-first 255-level associated encoded f32 in place, clamps RGB to quantized alpha. crates/render/src/pipeline.rs:963 and crates/raster/src/lib.rs:38 | Linear P → divide, sRGB encode, reassociate and EC255 quantize to associated encoded f32 P. Named finish writes one P, bypasses unchanged native words and replaces the legacy quantizer at this cut. |
| Preview composition | One P canvas allocated before the layer walk. Direct affine sampling/blend into canvas, 255-level quantization in placement or changed region. No extra warp plane at one sample, no managed output transform in chosen path. crates/render/src/pipeline.rs:731,737,776,783, crates/render/src/layers.rs:589,641,708 and crates/render/src/color.rs:106,112 | Same designated layer-stage return and downstream canvas. |
| Display | P associated encoded f32 → premultiplied RGBA8/Color32 U. Arc handoff at 1:1, load/set U texture, one logical CPU→GPU upload U then draw. No app readback or explicit GPU wait on this branch. crates/ui-egui/src/frames.rs:1006,1017,1070,2445 and crates/ui-egui/src/panels/viewer/frame.rs:153 | Same downstream. Counts exclude dependency/driver staging shadows, measured at the gate. |
| Apply | Apply creates editable effect group/history, no raster write. First committed display evaluates same path on a miss. crates/engine/src/cmd/effect.rs:273,284,292 and crates/render/src/pipeline.rs:1652,1663 | Adopt only the guarded placement and then render current output through this path. Count one fresh evaluation for the first committed frame in CP1. |

### FilmCraft · 9a5b06ca4b9f · native Wonder Glow

Native radius 48 activates every branch and box radius. Clip equals sequence size. Compare before Motion.

| Stage | Built-in | Plugin candidate |
|---|---|---|
| Source | CPU straight sRGB U → associated linear Rec.709 f32 P in one materialization (pooled). Matching SDR needs no additional matrix. crates/render/src/lib.rs:615,648,744,775, crates/render/src/colorman.rs:72 and crates/frame/src/lib.rs:395,551 | Same source materialization at full demand, borrow resulting P. |
| Highlights | Clone P to highlight frame. Evaluate associated linear → straight linear → sRGB luma in registers, then scale original associated channels in place. Keep saturation 100 and tint off. crates/render/src/vfx.rs:462 and crates/render/src/vfx/lights.rs:282 | Linear luma uses a straight temporary per pixel; no display transfer. Threshold writes computed P scratch A. |
| Blur and light | Three cloned P branches; each uses two P transpose copies, three horizontal/three vertical sweeps with one row copy each, bounded line scratch per worker. Then one P accumulator plus in-place add. crates/render/src/vfx/lights.rs:12,19,288,290 and crates/render/src/effects.rs:777,819,838,854 | X writes P scratch B; Y overwrites A. Halo add writes one private P. Native return is identical associated linear f32, no texturing or cloned CPU Image return. |
| Canvas | No effect mask clone or Motion buffer here. Effected clip reports opaque=false, so canvas allocates P and composites; no extra display RGB transform in default SDR. crates/render/src/mask.rs:189,198 and crates/render/src/lib.rs:309,335,673,681 | Same canvas and downstream. |
| Display | Associated linear P → sRGB of associated RGB plus U8 alpha, U. Repack U into opaque Color32 U for default over-black view, upload U into new/reused texture. Transparency-grid arm instead straightens encoded RGB and associates as egui expects. No app readback or explicit GPU wait in CPU monitor branch. crates/render/src/lib.rs:113,122, crates/render/src/image.rs:239, crates/ui-egui/src/frames.rs:91,103,1689, crates/ui-egui/src/app/textures.rs:18 and crates/ui-egui/src/panels/monitor.rs:849 | Same downstream. |
| Apply | History adds clip effect metadata. Subsequent committed render uses the effect ahead of Motion. crates/engine/src/commands.rs:3888,3899 and crates/render/src/lib.rs:673 | Guarded placement only, then count one fresh evaluation. |

### PhotoCraft · f488dbacd4bb · native raster Gaussian Blur

Radius 2 uses the exact small separable kernel, 6 px tap radius, 7 px source-read reach, 256² filter tiles.
Primary dense U8 straight sRGB raster fixture is unlocked. Run the locked opaque Background
The native CPU path switches to boxes above radius 4 (crates/algo/src/separable.rs:24–29,83–97).
as a separate positive fixture with the native alpha repair priced below.

| Stage | Built-in | Plugin candidate |
|---|---|---|
| Bind and fetch | Factor 1 clones doc/Surface metadata and Arc tiles. Native command runs in private preview session or Apply worker. U8 stored straight → normalized encoded straight f32 per halo window. Clamped border windows first read the intersection, then copy/repeat into expanded scratch. crates/ui-egui/src/dialogs/filter_dialog.rs:2058,2085,2106, crates/engine-core/src/filters.rs:533, crates/raster/src/lib.rs:392,1304 and crates/algo/src/image.rs:41,50 | Resolve consumed profile and exact finish recipe, pin native tiles as immutable. Straight sRGB U8 → associated linear f32 in one P (normalize, decode, associate). Transparent outside frozen raster extent, no clamped-source copy. |
| Kernel | X reads one copied line at a time and associates encoded channels, writes horizontal tmp; Y writes interior, divides to encoded straight f32. Tile output group is bounded, no single full-frame kernel allocation. crates/algo/src/lib.rs:1106,1254,1615,1657, crates/algo/src/blur.rs:71,82,100,124,134,153 | Threshold, X, Y use 2P scratch, with virtual clear halo; add/mask/check fused into finish like EC. |
| Native finish | Clone metadata first, seed COW tile bytes on first write, write normalized straight encoded f32 → straight U8. No encoded-tile merge on this selected native branch. 192 dense tiles, 50,331,648 B padded backing. crates/algo/src/lib.rs:1478,1693, crates/raster/src/lib.rs:275,477,849,1318 | Associated linear f32 → unassociate, encode, clip/quantize straight U8 into one complete private native tile set of the same size. Preserve exact unchanged/hidden words and enforce pre-round and stored alpha for locked Background. No full tile seed pass. |
| Preview composite | Worker flattens private result. Per tile, U8 straight → normalized f32 layer scratch, backdrop/normal blend, copy tile rows into dense P. No full second composite allocation, one P of aggregate copy. U8 sRGB stays in encoded display working values. crates/ui-egui/src/canvas/filter_preview.rs:198,212 and crates/compose/src/content.rs:82,212 plus crates/compose/src/render.rs:65,151,161,176 | Use same compositor on finished private tiles. |
| Preview display | U8 texture route allocates U CPU texels for straight encoded f32 → associated RGBA8; texture base U plus mips, upload U, render mips on GPU then draw. No explicit completion wait or readback. Display LUT draw is downstream, not a CPU image replace. crates/ui-egui/src/canvas/filter_preview.rs:328,345, crates/ui-egui/src/canvas/gpu_canvas.rs:392,652,742, crates/ui-egui/src/canvas/gpu_canvas/texels.rs:25,33, crates/ui-egui/src/canvas/gpu_canvas/doc_textures.rs:109,149,181,275 | Same display leg. Texture or mip allocation when absent, later reuse. |
| Apply | OK reruns filter with fresh private tiles and current target; old preview can stay during job, new post-job active result adopted by guarded job finish. crates/ui-egui/src/canvas/filter_preview.rs:366 and crates/engine-core/src/jobs.rs:2338,2395 | Adopt the exact full-demand finished tiles once in the native history transaction, after live recheck. No second rerender or encode in the same-key ready case. If evidence is stale, abort and require fresh Try. |
| Applied display | CPU full refresh selected with PHOTOCRAFT_CPU_COMPOSE. For synchronous full refresh: same read/blend, band assembly/pack and transfer U aggregate, no dense P or U scratch plane. Submit/poll per band, mips then draw. Deferred refresh can use worker blocks; default GPU path may upload changed layer pages and compose on device (separate route, totals unverified). crates/ui-egui/src/canvas/gpu_canvas.rs:774,985,1003,1023,1050,1060, crates/ui-egui/src/canvas/background_redraw.rs:820 and crates/gpu/src/health.rs:316 | Use same committed-document refresh branch. Traces must establish actual block/prefix cache, presentation and staging. |

Locked PC Background separately reads old and new tiles into float (2×201,326,592 B), replaces alpha
and encodes 50,331,648 B before moving handles. Source: crates/engine-core/src/filters.rs:533,556,582,589,595.
Plugin checks locked alpha before rounding as well as after storage. The table excludes locked repair.
**Extra work per evaluation.** Count representation changes including row scratch, with fused conversions counted once.
These are selected copy families for these controls only. Require one non-interpolated FC frame and
PC RGBA with populated shared tiles, content bounds equal to canvas and no selection. Count selective
preservation separately. No total traffic, peak memory or matched-quality savings follow from these deltas.

| Editor | Extra same-word copies | Extra format/colour conversion sweeps | Extra bulk CPU↔GPU transfers / explicit waits |
|---|---|---|---|
| EC 1080p | −2 plane moves (−70,095,616 B) | +1 (1 → 2). Adds linear decode and sRGB encode; quantizer replaced, not repeated. | 0 / 0 |
| FC 1080p | −10 plane moves and −18 plane-equivalents of line copies (−928,972,800 B) | 0 (0 → 0). Removes one encoded threshold calculation per native pixel with alpha >1e−6. | 0 / 0 |
| PC 4000×3000 | −2 full-image-equivalent families (COW and row scratch) plus −1 partial edge-window family, −312,016,128 B total | −2 (4 → 2). Adds 2 transfer functions fused into existing read/return destinations. | 0 / 0 |
| PC if repeated at 1080p | Same families, −63,651,200 B | −2 | 0 / 0 |

PC 12 MP copies: 210,874,368 B row scratch, 50,810,112 B across 52 border tiles, 50,331,648 B COW.
EC/FC preview plus fresh commit doubles effect deltas. PC ready Apply saves 2×312,016,128=624,032,256 B
and 2−2×4=−6 sweeps across both events. Upload U per full refresh. Trace staging and selective preservation.
Plugin half reduces full canonical P. The separate isolated guest route would add 4P CPU copies before halo/GPU.

## 2. Box-blur challenge

Use a 16 stored-px radius and fixed 33² denominator on signed layer extent E. Read only E with virtual
clear outside. Dilate the output by 16, clip to the authorized writer and cover each pixel once. EC preserves
signed origin, FC qualifies Motion or refuses, PC clips to canvas and checks alpha lock. Test a corner impulse,
unrelated exterior colour and a tile seam. Each channel is 1/1089 at axial distance 16, clear at 17. Pin full
and half independently, reject stale transfer and require one Undo on valid Apply.
X spans output width × source height, Y the output. Update finish and verify/publication extents. Unclipped
growth costs 16[(W+32)(H+32)−WH]=1,552,384 B at 1080p and 3,600,384 B at 12 MP. At fixed original extent,
radius-16 tile slots add S−P=9,994,240/52,297,728 B respectively. Charge repeats, interior writes and live scratch.

## 3. Independent gate before speed wording

Use a built-in control with the same recipe, source cut, finish, demand, display and Apply semantics.
Independent QA pairs installed builds per device including Archbox (CP1-m3). Pin data, driver/backend,
threads, display, clocks and idle state. Use AC with no contention, swap or throttling.

**Eligibility before thresholds.** For every timed pair independently join stimulus and expected key
to observed parent occurrence, dimensions, grid, reduction, stage extents, cache decisions, producer
completions, adoption where applicable and presented frame ID. Require matching full demand, factor 1,
positive changed strength and fresh completed graph covering every interior once on both fresh arms.
Split source hits/misses, result hits and PC ready reuse. Require zero new graph runs on ready PC Apply.
Capture device copies, mappings, submits and waits below app instrumentation, including profiler work.
Reconcile with the declared route through retirement. Any timed image readback, missing observation
or route mismatch invalidates the run. In separate negative trials force a warm result under a new
request ID, half-size processing upscaled to full and a profiler-only readback. Reject each even on
a flat frame. Also require the FP1:121 checker on the separately labelled half route.

**Parity.** Compare all channels and pixels at canonical, finished/reloaded and applicable display cuts.
Canonical f32 and FC 0 ULP, U8 and any future qualified U16 0 stored and ≤1 displayed code. Exact geometry,
unchanged/locked words and Undo/Redo. Fail nonfinite, wrong alpha, stale publication or a silent skipped producer.
Carry FP1-G through P1 EC F4, P2 FC X14/F4, P4 PC F4/F9 and P5 F7. Include F6, wrong-key hits
and cancellation. Recheck binding and rights at every transfer including warm hits and queued Apply.
EC gamma change stales, unmatched 2.4 refuses. FC always fetches full parent before reduction.
PC offers built-in sRGB RGB8 only. Refuse malformed tags or failed consumed profiles by name.
Changing working RGB during queued Apply stales only the untagged twin. Replacing the consumed tag
stales the tagged twin. Reject locked post-mask .001 over zero before rounding. Preserve hidden red
200 on stored zero→zero. Refusal or stale use publishes nothing and adds no history.

First private picture requires admission, exact relevant parity, refusal, cancellation and stale-use
checks. Run a small full/half witness first. Defer adoption, Undo and reopen to the writable route.
Reserve the powered series, stress loops and advertised-device matrix for qualification.
Predeclare sample order, presentation deadlines and finite drain timeout. Count late, dropped and
missing presentations as misses. Never discard them as fast samples. Timeout before retirement fails.
Apply p95 ends at first committed present, with adoption separately reported. Apply latency limits
to simultaneous one-sided 95% upper bounds, including m3’s near-native stage p95. Keep unpowered
tails unqualified. Freeze retained pools and history allowance before stress.
Private witness: aligned 8×8 black/white checker at (−2,4), PAR 2:1. Half yields .5 before threshold and
no bloom. Compare an impulse on clear at both demands against independent fixed-grid goldens with
one worker and one partition. Check Halo and zero identity. Force budget and offer refusals, cancel
before completion and invalidate a fresh checked result before preview handoff. Require zero handoffs
on each closed exit. Guard any upstream hits. Require two splits and worker counts in C before variable
scheduling. Test stale warm Glow transfers only if a future reuse route is proposed.

- **Latency.** 20×400 changed warm requests/arm and 200 cold paired launches/arm/cache state. Report
  p50/p95/p99 and misses for preview, adoption and committed present. Near-native ≤1.10× p50/p95,
  faster ≤0.95× p95 and ≤1.00× p50, no added misses. Warm preview p99 ≤100 ms, Apply p95 ≤250 ms.
  Advertise 60 Hz only at whole-frame p99 ≤16.667 ms. Use native/native noise arm and scalar parity oracle.
- **Memory.** Peak CPU and GPU increments each ≤1.10× exact native + U, combined ≤512 MiB EC/FC or
  ≤1,536 MiB PC. Trace histories, pools, worker/device lifetimes, copies and fences. After 100 cancels and
  100 Apply/Undo cycles, residual ≤U above declared retained state within 2 s of retirement and GPU
  completion, with no growth. Extra crossings, bulk readback, CPU fence waits, missing ledger entries or
  excess allocation fail. Record readback in separate parity trials. Power or route mismatch invalidates.

## 4. Three cheap copies to remove or keep absent

| Move | Host-owned rule and deciding observation |
|---|---|
| Pad seed, 33,177,600 B EC control | Virtual clear over a frozen extent. Trace no padded source allocation with exact offset/corner words and invalid exterior samples. |
| CPU image return clone, 33,177,600 B if introduced at EC/FC handoff | Completing producer yields immutable backing by ownership under a fresh consumer guard. Trace the same backing ID with no payload copy; revoke after warm lookup and observe no adoption. |
| PC native tile seed, 50,331,648 B at 12 MP dense | Complete new tiles directly, preserving exact native words where required, then adopt by ownership. Trace zero full-tile seed/merge copies, and test edge words, hidden paint, cancellation and Undo. Selective preservation reads/writes remain charged. |

Kit/runtime and adapters own P1 EC, P2 FC, P4 PC and P5 actual transfer. QA owns scoped P6 qualification.
Installed checks remain open for L-026 speed, L-046/O-012 binding, L-053 custody, L-057 returns and P-016.

| RV-CP1 item | CP1-r2 lines | Disposition |
|---|---|---|
| B1 | 15–23, 25–47 (costs) | applied |
| B2 | 130–139 | applied |
| N1 | 97–99, 104 | applied |
| N2 | 144–150 | applied |
| N3 | 152–159 | applied |


## Revision 3 (lead, integration only)

The lead applied the single residual R1 of RV2-CP1 (sha256 `939fe8c0b9b29802…`) literally, replacing r2 lines 161–162 after
"Half yields .5 before threshold and". No other text changed. RV2-CP1 reproduced every figure.
