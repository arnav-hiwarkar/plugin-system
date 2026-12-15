# CP1 · First-picture copy ledger and speed gate

15 December 2026 · Archbox · Design research · **Withhold speed claims.** The closed CPU graph needs no
guest pixel bridge. Native controls identify traffic, but their algorithms differ from the proposed Glow.
Require an equivalent built-in recipe and independent installed evidence. Nothing was built or run.

**Inputs.** Worker brief 335546c4730634d9, PK-PERF f30ae2773e516089, PK-FIRST-r2 5d79e3abf108d32c,
PK-CHAIN-GLOW 4d4f3701e2e6de5a and A13 D04 r4 47edf7e1352fdc4a matched. PERF m1 hashes to
a3c7d2a246e5aa71 with no expected hash supplied. V07 (expected 0391a0ff0e562739) was missing from
the worktree, local cache search and reachable plugins-home path history. No corresponding packets copy
at the operating pin 1ee6f19. The schedule below is conditional on the available candidates, with the CHAIN
corrections to profile identity, transfer checks and PC alpha/hidden-word custody. No available digest mismatched.

## 1. Full-demand ledger

Sources are decoded resident CPU pictures. Pins and relative paths are scoped to each editor below. The timed
fixture uses one dense raster stage, normal blend, identity placement, default SDR, no mask, no proxy,
full-view presentation, and a changed strength. P is packed RGBA32F and U is packed RGBA8.
1080p P/U = 33,177,600/8,294,400 B. PC 4000×3000 P/U = 192,000,000/48,000,000 B.
CPU-only effect/compositing is selected on both arms. Display uses the ordinary GPU upload. Cold decoder,
driver staging, allocator pooling and compositor presentation internals need traces. Allocations below are
logical buffers in the selected branch. Destination bytes are counted once, with compositing/kernel writes,
copy traffic and conversion sweeps named separately. A row-copy series can move a full plane without
allocating one. An explicit wait means a CPU wait for GPU completion. Ordered submits, UI worker handoffs,
GPU barriers and readbacks are separate observations. Preserve common display steps in both arms.

**Design schedule.** Once × Evaluation, static host graph, zero guest calls. Use D04 §8.3 full extent,
Y709 >= 0.8, clear border, fixed tap denominator, separable ordered binary32 Gaussian, one Halo add,
fixed output rectangle. CP1 uses one gain control [0,1] with fixed σ=12 stored pixels (reach 36 per axis),
in place of the candidate example's σ control. Specify gain on both spread colour and coverage before Halo
add. For gain 0 pass the exact original. Freeze this variant in the exact comparator and oracle before
measuring. At full demand, two P scratch buffers suffice: threshold into A, X into B, Y back into A.
Use immutable canonical source and stream the final add, optional single linear mask mix, check and store.
Any unfused store/read, post-finish validation scan or retained canonical result is separately charged.

### EffectCraft · 212e73e0a0af · native Glow

Native control is CPU Glow in a regular full-size footage layer, radius 24, intensity changed, RGB mode.
Pad=38 each side, padded P=36,918,016 B. Fits the default budget.

| Stage | Built-in | Plugin candidate |
|---|---|---|
| Source | CPU resident associated level bytes → normalized associated encoded f32, P. Plain Bpc8 and no masks use the byte producer, so no separate post-source quantize. crates/render/src/pipeline.rs:1046,1064,1144,1171,1465 | Same source seam, then confirmed sRGB P → linear Rec.709 D65 P via divide, decode, associate, one converted P. Design, no code yet. |
| Effect support | Native Glow skips cover at a sized origin and U8 source extent. Padding allocates padded P, copies original P into it and fills clear exterior. crates/effects/src/lib.rs:471,479,495 and crates/effects/src/misc.rs:242,257 plus crates/raster/src/lib.rs:208 | Fixed rectangle and virtual clear exterior. No padded allocation or copy. Design, no code yet. |
| Effect work | Clone padded P, then overwrite bright using straight-channel threshold arithmetic in the same backing. 3 box passes per axis into 2 allocated padded P buffers. Add rewrites padded source in place. crates/effects/src/misc.rs:260,269,286,290,293 and crates/raster/src/blur.rs:135,188 | Threshold writes P scratch A, X writes P scratch B, Y overwrites A. Halo add is a computed write fused into private finish. No input clone. Design, no code yet. |
| Native return | Associated encoded f32 → alpha-first 255-level associated encoded f32 in place, clamps RGB to quantized alpha. crates/render/src/pipeline.rs:963 and crates/raster/src/lib.rs:38 | Linear P → divide, sRGB encode, reassociate and EC255 quantize to associated encoded f32 P. Named finish writes one P, bypasses unchanged native words and replaces the legacy quantizer at this cut. Design, no code yet. |
| Preview composition | One P canvas allocated before the layer walk. Direct affine sampling/blend into canvas, 255-level quantization in placement or changed region. No extra warp plane at one sample, no managed output transform in chosen path. crates/render/src/pipeline.rs:731,737,776,783, crates/render/src/layers.rs:589,641,708 and crates/render/src/color.rs:106,112 | Same designated layer-stage return and downstream canvas. Design, no code yet. |
| Display | P associated encoded f32 → premultiplied RGBA8/Color32 U. Arc handoff at 1:1, load/set U texture, one logical CPU→GPU upload U then draw. No app readback or explicit GPU wait on this branch. crates/ui-egui/src/frames.rs:1006,1017,1070,2445 and crates/ui-egui/src/panels/viewer/frame.rs:153 | Same downstream. Counts exclude dependency/driver staging shadows, measured at the gate. Design, no code yet. |
| Apply | Apply creates editable effect group/history, no raster write. First committed display evaluates same path on a miss. crates/engine/src/cmd/effect.rs:273,284,292 and crates/render/src/pipeline.rs:1652,1663 | Adopt only the guarded placement and then render current output through this path. Count one fresh evaluation for the first committed frame in CP1. Design, no code yet. |

### FilmCraft · 9a5b06ca4b9f · native Wonder Glow

Use native radius 48 so every blur branch and all three box radii per axis are active. Full stored clip
dimensions equal sequence. Compare at the clip cut before Motion.

| Stage | Built-in | Plugin candidate |
|---|---|---|
| Source | CPU straight sRGB U → associated linear Rec.709 f32 P in one materialization (pooled). Matching SDR needs no additional matrix. crates/render/src/lib.rs:615,648,744,775, crates/render/src/colorman.rs:72 and crates/frame/src/lib.rs:395,551 | Same source materialization at full demand, borrow resulting P. Design, no code yet. |
| Highlights | Clone P to highlight frame. Evaluate associated linear → straight linear → sRGB luma in registers, then scale original associated channels in place. Keep saturation 100 and tint off. crates/render/src/vfx.rs:462 and crates/render/src/vfx/lights.rs:282 | Linear luma uses a straight temporary per pixel; no display transfer. Threshold writes computed P scratch A. Design, no code yet. |
| Blur and light | Three cloned P branches; each uses two P transpose copies, three horizontal/three vertical sweeps with one row copy each, bounded line scratch per worker. Then one P accumulator plus in-place add. crates/render/src/vfx/lights.rs:12,19,288,290 and crates/render/src/effects.rs:777,819,838,854 | X writes P scratch B; Y overwrites A. Halo add writes one private P. Native return is identical associated linear f32, no texturing or cloned CPU Image return. Design, no code yet. |
| Canvas | No effect mask clone or Motion buffer here. Effected clip reports opaque=false, so canvas allocates P and composites; no extra display RGB transform in default SDR. crates/render/src/mask.rs:189,198 and crates/render/src/lib.rs:309,335,673,681 | Same canvas and downstream. Design, no code yet. |
| Display | Associated linear P → sRGB of associated RGB plus U8 alpha, U. Repack U into opaque Color32 U for default over-black view, upload U into new/reused texture. Transparency-grid arm instead straightens encoded RGB and associates as egui expects. No app readback or explicit GPU wait in CPU monitor branch. crates/render/src/lib.rs:113,122, crates/render/src/image.rs:239, crates/ui-egui/src/frames.rs:91,103,1689, crates/ui-egui/src/app/textures.rs:18 and crates/ui-egui/src/panels/monitor.rs:849 | Same downstream. Design, no code yet. |
| Apply | History adds clip effect metadata. Subsequent committed render uses the effect ahead of Motion. crates/engine/src/commands.rs:3888,3899 and crates/render/src/lib.rs:673 | Guarded placement only, then count one fresh evaluation. Design, no code yet. |

### PhotoCraft · f488dbacd4bb · native raster Gaussian Blur

Radius 2 uses the exact small separable kernel, 6 px tap radius, 7 px source-read reach, 256² filter tiles.
Primary dense U8 straight sRGB raster fixture is unlocked. Run the locked opaque Background
as a separate positive fixture. The locked native path has extra alpha repair work, itemized below.

| Stage | Built-in | Plugin candidate |
|---|---|---|
| Bind and fetch | Factor 1 clones doc/Surface metadata and Arc tiles. Native command runs in private preview session or Apply worker. U8 stored straight → normalized encoded straight f32 per halo window. Clamped border windows first read the intersection, then copy/repeat into expanded scratch. crates/ui-egui/src/dialogs/filter_dialog.rs:2058,2085,2106, crates/engine-core/src/filters.rs:533, crates/raster/src/lib.rs:392,1304 and crates/algo/src/image.rs:41,50 | Resolve consumed profile and exact finish recipe, pin native tiles as immutable. Straight sRGB U8 → associated linear f32 in one P (normalize, decode, associate). Transparent outside frozen raster extent, no clamped-source copy. Design, no code yet. |
| Kernel | X reads one copied line at a time and associates encoded channels, writes horizontal tmp; Y writes interior, divides to encoded straight f32. Tile output group is bounded, no single full-frame kernel allocation. crates/algo/src/lib.rs:1106,1254,1615,1657, crates/algo/src/blur.rs:71,82,100,124,134,153 | Threshold, X, Y use 2P scratch, with virtual clear halo; add/mask/check fused into finish like EC. Design, no code yet. |
| Native finish | Clone metadata first, seed COW tile bytes on first write, write normalized straight encoded f32 → straight U8. No encoded-tile merge on this selected native branch. 192 dense tiles, 50,331,648 B padded backing. crates/algo/src/lib.rs:1478,1693, crates/raster/src/lib.rs:275,477,849,1318 | Associated linear f32 → unassociate, encode, clip/quantize straight U8 into one complete private native tile set of the same size. Preserve exact unchanged/hidden words and enforce pre-round and stored alpha for locked Background. No full tile seed pass. Design, no code yet. |
| Preview composite | Worker flattens private result. Per tile, U8 straight → normalized f32 layer scratch, backdrop/normal blend, copy tile rows into dense P. No full second composite allocation, one P of aggregate copy. U8 sRGB stays in encoded display working values. crates/ui-egui/src/canvas/filter_preview.rs:198,212 and crates/compose/src/content.rs:82,212 plus crates/compose/src/render.rs:65,151,161,176 | Use same compositor on finished private tiles. Design, no code yet. |
| Preview display | U8 texture route allocates U CPU texels for straight encoded f32 → associated RGBA8; texture base U plus mips, upload U, render mips on GPU then draw. No explicit completion wait or readback. Display LUT draw is downstream, not a CPU image replace. crates/ui-egui/src/canvas/filter_preview.rs:328,345, crates/ui-egui/src/canvas/gpu_canvas.rs:392,652,742, crates/ui-egui/src/canvas/gpu_canvas/texels.rs:25,33, crates/ui-egui/src/canvas/gpu_canvas/doc_textures.rs:109,149,181,275 | Same display leg. Texture or mip allocation when absent, later reuse. Design, no code yet. |
| Apply | OK reruns filter with fresh private tiles and current target; old preview can stay during job, new post-job active result adopted by guarded job finish. crates/ui-egui/src/canvas/filter_preview.rs:366 and crates/engine-core/src/jobs.rs:2338,2395 | Adopt the exact full-demand finished tiles once in the native history transaction, after live recheck. No second rerender or encode in the same-key ready case. If evidence is stale, abort and require fresh Try. Design, no code yet. |
| Applied display | CPU full refresh selected with PHOTOCRAFT_CPU_COMPOSE. For synchronous full refresh: same read/blend, band assembly/pack and transfer U aggregate, no dense P or U scratch plane. Submit/poll per band, mips then draw. Deferred refresh can use worker blocks; default GPU path may upload changed layer pages and compose on device (separate route, totals unverified). crates/ui-egui/src/canvas/gpu_canvas.rs:774,985,1003,1023,1050,1060, crates/ui-egui/src/canvas/background_redraw.rs:820 and crates/gpu/src/health.rs:316 | Use same committed-document refresh branch. Traces must establish actual block/prefix cache, presentation and staging. Design, no code yet. |

Native locked Background runs additional old/new U8 → f32 reads, alpha overwrite and f32 → U8 rewrites
on changed tiles, bounded scratch, then moves handles. At dense 4000×3000, two 201,326,592 B reads into
f32 across the padded tile grid and one 50,331,648 B encode. No charge of this branch in the unlocked
comparison. crates/engine-core/src/filters.rs:533,556,582,589,595. A locked alpha mismatch in the plugin
must fail on the pre-round result, even when integer alpha would land back at the original code.

**Extra work per fresh effect evaluation** (plugin minus the named native control, excluding identical
source/display work). Conversion sweeps count where source representation changes across the frame,
including a row scratch transition; joined stages in one pass count once. Scalar threshold auxiliaries
and useful bytes are given separately. All deltas are schedule arithmetic.

| Editor | Extra same-word copies | Extra format/colour conversion sweeps | Extra bulk CPU↔GPU transfers / explicit waits |
|---|---|---|---|
| EC 1080p | −2 plane moves (−70,095,616 B) | +1 (1 → 2). Adds linear decode and sRGB encode; quantizer replaced, not repeated. | 0 / 0 |
| FC 1080p | −10 plane moves and −18 plane-equivalents of line copies (−928,972,800 B) | 0 (0 → 0). One encoded threshold calculation per native pixel removed. | 0 / 0 |
| PC 4000×3000 | −2 full-image-equivalent families (COW and row scratch) plus −1 partial edge-window family, −312,016,128 B total | −2 (4 → 2). Adds 2 transfer functions fused into existing read/return destinations. | 0 / 0 |
| PC if repeated at 1080p | Same families, −63,651,200 B | −2 | 0 / 0 |

PC copy bytes at 12 MP include 210,874,368 row scratch, 50,810,112 clamped-window copy/fill across 52
border tiles and 50,331,648 native COW. Native aggregate upload is U per shown preview or committed
full refresh in all editors under the chosen route. Treat reported upload bytes as useful payload.
EC/FC preview plus fresh committed display doubles effect deltas. PC valid same-key Apply removes a
second native effect eval entirely: minus 4 full-image-equivalent families plus 2 edge families,
624,032,256 B saved, −6 conversion sweeps across the two-event cycle, and unchanged logical uploads and
explicit wait count. Original-word passthrough on unchanged regions and actual driver moves need measurement.
Half preview adds area reduction from the full canonical P even when FC's native provider can return a
smaller producer. No half-demand comparison or mixed GPU path qualifies from this table. A guest kernel
under PERF's proposed isolated bridge adds 4P CPU copies before any halo or GPU crossings, a separate route.

## 2. Box-blur challenge

Use 16 stored-pixel radius, 33×33 denominator, with signed layer extent E offset within a larger canvas.
Keep original E as the authorized read extent and offer a new output extent dilated by 16 and intersected
with the approved writer extent. Glow already needs input halo. The new guarantee is grown **output**
with immutable origin/grid and exact once-only coverage. EC needs signed placement origin, FC needs a
qualified Motion mapping for the grown clip or must refuse, PC needs canvas-contained adoption, including
the same alpha-lock guard. Test one corner impulse, an unrelated exterior colour and a tile split. At axial
distance 16 from the impulse the associated result before finish is [1/1089;4]; at 17 it is clear.
Require full and half independently pinned outputs, no stale transfer and one Undo on valid Apply.

Replace threshold/Halo and fixed scratch shape with X over output width × source height, then Y over
full output. Change extents on the finish/verify/publication rows. Keep input decode on E, sample exterior
as virtual clear and keep identical denominator at every edge. Full growth costs +1,552,384 B per f32
output at 1080p and +3,600,384 B at 4000×3000 if the writer admits it. A 256² interior-tile schedule at
fixed original extent would materialize +9,994,240/+52,297,728 B of padded halo slots respectively
with radius 16. Admitted schedules count actual repeated reads, private interior writes and live scratch.
A virtual border removes the whole padded-source copy and allocation with neither a new read nor a grant.

## 3. Independent gate before speed wording

Separate shipping-control ledgers from a built-in host entry for the **same recipe** with identical source
cut, algorithm, finish, demand, display and Apply semantics. Compare paired installed builds on the same
frame. Without that comparator the performance verdict remains unqualified. A QA/performance verifier
independent of code, adapter and oracle authors runs it. Pin builds, data, recipe, device/driver/backend,
threads, display mode, power/clocks and idle baseline. AC, no competing jobs or throttling, no swap.
Qualify Archbox and each advertised configuration separately. See CP1-m3 for the measurement protocol.

- **Parity.** All channels and pixels at canonical, finished/reloaded, preview and committed display cuts.
  Canonical f32 and FC return 0 ULP with specified rounding. U8 stored 0 codes, display ≤1 code; U16 if
  later qualified likewise 0 stored and ≤1 displayed code in the named encoding. Exact unchanged/locked
  words and extent. Nonfinite values, wrong alpha, stale publication, silence on skipped producer,
  or any wrong Undo/Redo fail. Test F4/F6/F7/F9 including wrong-key hits, cancellation and a profile race.
- **Latency.** 20 independently randomized warm paired blocks ×400 changed requests/arm and 200 cold
  paired launches/arm/cache state. Measure event→present and Apply→adoption plus first committed present.
  Report p50/p95/p99, misses and paired simultaneous one-sided 95% bounds. Near-native ≤1.10× p50/p95,
  faster ≤0.95× p95 and ≤1.00× p50, no extra misses. Require warm preview p99 ≤100 ms, Apply p95 ≤250 ms
  and only advertise 60 Hz at whole-frame p99 ≤16.667 ms. Unpowered tails stay unqualified. The relative
  cap limits overhead, the 5% speed margin exceeds trivial movement, and the absolute limits bound feedback.
- **Memory.** Peak incremental CPU and GPU live bytes each ≤1.10× exact native plus one U
  (texture/staging granularity), combined ≤512 MiB EC/FC or ≤1,536 MiB PC (headroom for this schedule).
  Account old/new histories, pools, worker and device lifetimes, actual copies/transfers/fences.
  After 100 cancel and 100 Apply/Undo cycles, within 2 s of work retirement and GPU completion the
  residual is ≤one U above declared retained state, with no growth. An unexpected crossing, bulk readback,
  CPU GPU-fence wait, missing ledger entry or over-budget allocation fails. Instrumentation readbacks
  belong in a separately recorded parity run. Power or route mismatch invalidates the trial.

## 4. Three cheap copies to remove or keep absent

| Move | Host-owned rule and deciding observation |
|---|---|
| Pad seed, 33,177,600 B EC control | Virtual clear over a frozen extent. Trace no padded source allocation with exact offset/corner words and invalid exterior samples. |
| CPU image return clone, 33,177,600 B if introduced at EC/FC handoff | Completing producer yields immutable backing by ownership under a fresh consumer guard. Trace the same backing ID with no payload copy; revoke after warm lookup and observe no adoption. |
| PC native tile seed, 50,331,648 B at 12 MP dense | Complete new tiles directly, preserving exact native words where required, then adopt by ownership. Trace zero full-tile seed/merge copies, and test edge words, hidden paint, cancellation and Undo. Selective preservation reads/writes remain charged. |

Integration owners: kit/runtime and editor adapters before P1 EC, P2 FC, P4 PC, with actual-transfer
receipt checks in P5 and a scoped P6 qualification. L-026 speed remains open; L-046/O-012 binding,
L-053 custody, L-057 returns and P-016 first-picture reconciliation need the corresponding installed checks.
