# CP1 milestone 1 · Input and pinned route ledger · 2026-12-15

Worker brief 335546c4730634d9 verified. PK-PERF final f30ae2773e516089, FIRST r2
5d79e3abf108d32c, CHAIN 4d4f3701e2e6de5a and A13 D04 r4 47edf7e1352fdc4a match.
PK-PERF m1 observed a3c7d2a246e5aa71 with no expected digest supplied. V07 is absent from the
archbox working tree, cache search and local reachable plugins-home path history, including the
packets path at context 1ee6f19. Its expected 0391a0ff0e562739 is unverified. No available digest mismatch.
The other verified packets support a conditional CPU static graph analysis.

Pins EC 212e73e0a0af, FC 9a5b06ca4b9f, PC f488dbacd4bb. Paired native controls EC Glow cropped
by comp, FC Wonder Glow, PC raster Gaussian Blur radius 2. The controls measure different work. An identical
native-host recipe arm is necessary for speed qualification. Read from resident decoded source/surface, with
one effect, full demand, identity placement, no mask, no proxies. PC dense materialized RGBA8 tiles.
P = packed RGBA32F bytes and U = packed RGBA8 bytes. A copy preserves pixel words, even if reindexed.
Count domain/format transitions separately from copies. A pointwise conversion plus quantizer fused into
one store is one frame sweep but must disclose both transformations. Row/tile copies still count as traffic.

- EC resident level bytes expand to P at render/pipeline.rs:1046–1069,1144–1172 (crates/ prefix);
  no masks or additional source quantization at :1465–1478. Float source alternative is :1105–1128.
  Native Glow misc.rs:242–318 pads then copies bright, two scratch buffers for 6 nonzero passes at
  crates/raster/src/blur.rs:135–153,188. Radius 24 gives pad 38, Ppad=36,918,016 B. Layer effect quantizes
  before composition at pipeline.rs:963 and raster/lib.rs:38–53. Comp alloc/placement and quantization
  at pipeline.rs:731–755,761–784 and layers.rs:589–594,641–652. Viewer pack U at ui-egui/frames.rs:1006–1025
  then load/set at panels/viewer/frame.rs:153–163, same-sized Arc at frames.rs:1070. Apply adds an editable
  group at engine/cmd/effect.rs:273–300. Proposed plugin removes pad and bright copies; adds decode/encode
  and replaces same-domain integer quantization with named finish.
- FC decode at crates/render/src/lib.rs:744–746,775–779, colorman.rs:72–91 and frame/lib.rs:395–401.
  Wonder Glow lights.rs:282–295 uses highlight clone (vfx.rs:462–473), then 3 blur clones (lights.rs:12–15),
  6 transposes (effects.rs:819–834,854–864), up to 18 full-image-equivalent row copies through line scratch
  (effects.rs:777–784), accumulator and in-place light. Highlight test computes encoded luma per pixel.
  Mask/placement at lib.rs:673–683, one canvas at :309–316. Display RGBA8 at lib.rs:113–127 and image.rs:239–245,
  then rebuilt opaque Color32 at ui-egui/frames.rs:91–97,1689. Monitor upload textures.rs:18–32.
  Commit metadata in engine/commands.rs:3888–3905. Proposed plugin stays associated linear at core.
- PC filters.rs:405–547 runs the same raster operation for preview at factor 1 via
  ui-egui/dialogs/filter_dialog.rs:2044–2111. Native U8 stored → straight normalized f32
  via algo/src/image.rs:41–85 and raster/lib.rs:1304–1309. One clamped window per tile plus outer-window
  copy, row copy and association, X work, Y output and division at algo/src/blur.rs:71–135,153–160.
  Private native output seeded by COW on every dense tile, 16×12×256²×4 = 50,331,648 B
  (algo/lib.rs:1478,1693–1699 and raster/lib.rs:392–403,849–854,1318–1326). No second encoded merge for
  this native Gaussian; legacy plugin apply at plugins/src/apply.rs is a different route. Preview does
  CPU flatten and upload at ui-egui/canvas/filter_preview.rs:212–215,328–353; flatten copies all computed
  tiles into its dense buffer at compose/render.rs:161–180. PC255 proposal can build fresh complete changed
  native tiles rather than seed COW, with identity/hidden samples retained. Actual adopted display GPU or
  CPU path still needs its downstream ledger. No builds or app runs.
