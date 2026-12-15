# RV-CP1 m1 · 2026-12-15 · pinned observations
CP1-final 8bb15c31d545c1f378d6e8f778f339d399ecbc407983911b3e480c5980817f6d verified before review.
Brief 335546c4730634d9, FP1 24418803ccf476f3, V07 0391a0ff0e562739 match. Read CP1-m1 through m3.
Paths from each editor root. Counts are logical destination writes for CP1's stated route, no execution.

## EC 212e73e0a0af
- Correct L43 crates/render/src/pipeline.rs:1065,1145–1172,1468–1477. Eligible frame8 expands to P.
  Require successful frame8 and plain settings. No mask or extra source quantization here.
- Correct L44 crates/effects/src/lib.rs:471,479–482. Glow skips cover, aligned origin adds no plane.
- Correct L44 crates/effects/src/misc.rs:257–261 and crates/raster/src/lib.rs:208–217.
  Regular layer materializes cleared padded image, row-copies P, then clones padded image.
- Correct L45 crates/effects/src/misc.rs:262–295. Original RGB rewrites clone then adds into original.
- Correct L45 crates/raster/src/blur.rs:136–153,165–191. At sigma 9.216 both axes have three
  positive passes swapping two images. No copy per pass.
- Correct L46 crates/render/src/pipeline.rs:963–967 and crates/raster/src/lib.rs:38–53.
  Post-effect quantization uses rounded alpha, in place over padded extent.
- Correct L47 crates/render/src/pipeline.rs:731–747. One canvas, conditional conversions.
- Correct L48 crates/ui-egui/src/frames.rs:1006–1025,1070–1075 and
  crates/ui-egui/src/panels/viewer/frame.rs:153–161. SDR packs U, k=1 shares Arc, texture set/load.
  Logical upload only. No proof of driver moves.

## FC 9a5b06ca4b9f
- Correct L58 crates/render/src/lib.rs:648–652,744–748,775–779 and crates/frame/src/lib.rs:395–401,551–562.
  Both media routes decode into pooled f32. Require single frame without interpolation and full scale.
- Partly L59/95 crates/render/src/vfx.rs:462–476. Clone P always. At alpha ≤1e-6 clear and skip
  encoded luma. “Per native pixel” overstates work unless every pixel clears that threshold.
- Correct L60 crates/render/src/vfx/lights.rs:12–15,282–295. Three clones at sigma 6/24/72,
  one new accumulator, final in-place update. Parallel parts can overlap.
- Correct L60 crates/render/src/effects.rs:777–784,845–864. Each nonzero radius copies all rows.
- Correct L60 crates/render/src/effects.rs:819–835,858–864. Two allocating transposes per part.
- Correct L61 crates/render/src/mask.rs:189–200. Empty masks bypass original clone.
- Correct L61 crates/render/src/lib.rs:673–683,309–316. Identity moves image, opaque false forces blend.
- Correct L62 crates/render/src/lib.rs:113–128 and crates/ui-egui/src/frames.rs:91–109,1685–1690.
  Sequence monitor returns bytes, opaque view collects fresh Color32. Grid uses different packing.
- Correct L62 crates/ui-egui/src/app/textures.rs:20–32. New or changed key uploads, same key skips.

## PC f488dbacd4bb
- Correct L73 crates/ui-egui/src/dialogs/filter_dialog.rs:2058–2111. Proxy enters inline session.
  Require actual factor 1, see crates/ui-egui/src/canvas/filter_preview.rs:31–51,134.
- Correct L73 crates/engine-core/src/filters.rs:437–441,533–542 and crates/algo/src/lib.rs:633–638,
  1112–1127,1200–1205,1254–1262,1616–1623. Inflated output clips to extent. Require content bounds
  equal canvas, no selection, RGBA. Tiles read 7 extra per side.
- Correct L73 crates/algo/src/image.rs:50–85. Only crossing windows copy whole expanded destination.
- Correct L74 crates/algo/src/blur.rs:24–41,73–104,124–135,153–160. 6 taps either side.
  Alpha format forces copied row even on opaque samples. Temp and result are separate.
- Correct L75 crates/algo/src/lib.rs:1478,1574–1576,1693–1699 and
  crates/raster/src/lib.rs:275–281,392–402,849–854,1318–1326. Shared populated tile clones on
  first write, sample result takes write_region. Empty tiles would differ.
- Correct L76 crates/ui-egui/src/canvas/filter_preview.rs:211–215,336–353 and
  crates/compose/src/render.rs:151–181. Flatten before upload, large output receives copied tile rows.
- Correct L79 crates/ui-egui/src/canvas/gpu_canvas.rs:985–1026,1050–1063 and
  crates/gpu/src/health.rs:317–323. Synchronous full fallback submits bands, nonblocking poll.
  CPU choice alone cannot force full over deferred or rect.
- Correct L81–85 crates/engine-core/src/filters.rs:556–599. Changed handles only. Two float reads,
  replace alpha, one write, reinsert handles. Cancellation returns error.
