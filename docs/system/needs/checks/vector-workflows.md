# VectorCraft workflow checks

Read all 100 [workflow records](../../../redesign/apps/vectorcraft.tsv) including their access columns against
the [seven earlier groups](../../../redesign/pair/studio.md) and [current host plan](../../apps/vectorcraft.md).
Each row identifies one author task and a required host check or missing operation. Only the manual links
below were rechecked here. Other product behavior and every implementation proof remain open. Keep the
uncertain provenance of VC051, VC090 and VC095–097 and the built-in status of VC099 visible.

## Which outcomes survive

The [18 product assessments](../../apps/vectorcraft.md#82-the-checked-rows) now use the [pass 10 recount](design-contract.md#vectorcraft-products). T08 and T16 move to Loss. The earlier [counterexamples](vector-fig.md)
still apply to T01, T09–12, T14–15 and T17–18. T02 needs two selected paths, pressure and a reversible trim.
T07 needs a no-button preview and a verified single endpoint selection. T08 requires a glyph candidate map and
one reviewed bulk repair. For T13 project selected artwork and draw a constrained line on each axis.
Undo the projection as one edit. Extrusion and view navigation are outside the assessed workflow.
For T16, use isolated raster output. Cancel after staging the first layer under all-or-none or publishing it per item. Keep its receipt
under `PerItem`. With `AllOrNone`, keep the original folder intact. Do not count the 100 rows as 100 passes.

- **T05, VC001.** The [rotation manual, Dragging](https://docs.astutegraphics.com/colliderscribe/rotate-at-collision-tool)
  distinguishes a dragged endpoint from a side contact. In a rotated view, transform both admitted contours
  to document points. For a horizontal stationary tangent, the moved open end must meet it perpendicularly.
  A side contact must align tangents. Keep the contact fixed during rotation. Recheck hover after release.
  Editing the stationary path during preview must cancel the draft without rolling back that other edit.
  At `98524ed58d7e`, `crates/tools/src/guides/snap.rs:112–137` caches targets per drag.
  The tool still needs the moving contour calculation. Cached point candidates alone cannot do it.
- **T03–04, VC005, VC009, VC098.** [Stipple, tone and clipping](https://docs.astutegraphics.com/stipplism/stipple-live-effect)
  includes stroke and prior-effect outlines in clipping. [Symbol variants](https://docs.astutegraphics.com/stipplism/symbol-stipple-live-effect)
  can contain grouped artwork. [Halftone, Sampled and clipping](https://docs.astutegraphics.com/phantasm/halftone)
  requires location-dependent paint in sampled mode. Swap two equal-size images with opposite dark halves.
  D111 must move the density and sampled colours, while a backdrop-only change leaves the isolated sample
  unchanged. A pre-stack sample supplies neither an arbitrary later clip nor editable symbol groups.
  In `crates/effects/src/geometry.rs:543`, `apply_one` returns only `Option<PathData>`. A path-only driver
  cannot retain painted copies. In `crates/doc/src/appearance.rs:261`, `effects_at` indexes the current list.
  Reordering it must invalidate an old row binding even if two rows have the same paint.
- **T06, VC012.** The [Texture Brush panel](https://docs.astutegraphics.com/texturino/texture-brush-overview)
  distinguishes local coverage from overall opacity. Put two textures on one path. D59 requires a
  native mask for each painted target. The current offer lacks that binding. Reject a blob substitute.
  To qualify a future route, invert one mask, cancel a stroke on the other and reopen without the
  package. Preserve both native masks, show unavailable output and verify independent undo after rebind.

## Workflow checks

A tool or command reads only the admitted objects and needs scoped edits to change them. Commit a whole
gesture or reviewed draft once, with undo. A checker needs separate proposal authority for fixes. Keep D111
pixels inside the Processor. Session pixel reads require `media.read`. Stage file outputs at chosen destinations.
Apply the host limits to the whole result, including copies and expansion. Preserve the last saved placement
and its marked fallback on failure. A declared app command still needs a verified schema and binding.

| Inventory ID and name | Task | Required operation and falsifying case |
|---|---|---|
| VC001 ColliderScribe | Snap and rotate paths | Tool solves contact, host maps the view and validates both contours. Invalidate on a competing edit. |
| VC002 DynamicSketch | Sketch and trim | Fit pressure knots and intersect two selected paths in one gesture. Cancel restores both. |
| VC003 InkScribe | Reshape cubic | Continue from a sole selected endpoint, then constrain a handle. Refuse segment-helper points and a stale split. |
| VC004 MirrorMe | Mirror art | Stage remapped duplicates about a movable axis. Reject a locked child before adding any copy. |
| VC005 Phantasm | Adjust colour and halftone | Separate pointwise colour from sampled vector dots. A conversion losing spot names cannot claim plates. |
| VC006 Randomino | Vary a selection | Seed ordered transforms and paint edits in one draft. Reordering the selection invalidates preview. |
| VC007 Rasterino | Crop or trim image | Isolated pixels support bounds detection. VC lacks an image edit binding for crop or relink. |
| VC008 Reform | Push a curve | Fit a local cubic replacement from the base. Refuse an ambiguous overlapping segment. |
| VC009 Stipplism | Shade with dots or symbols | D111 samples tone. Reject an unrepresentable clipped symbol group instead of substituting circles. |
| VC010 Stylism | Drag effect controls | Bind handles to one placement. Reordering rows must never retarget an index to another effect. |
| VC011 SubScribe | Construct tangent arc | Solve against picked spans, emit cubics within tolerance. Refuse degenerate picks and exact-arc claims. |
| VC012 Texturino | Brush a texture | Withhold the brush without a native mask per texture. A whole-effect opacity change must leave both masks untouched. |
| VC013 VectorFirstAid | Repair paths | Checker proposes, command edits reviewed targets. A changed final path cancels the whole repair. |
| VC014 VectorScribe | Slide anchors and tune corners | Recheck part topology. Transfer a multi-anchor selection to another part-aware tool. Reject unsupported handle sets. |
| VC015 WidthScribe | Brush variable width | Stage arc-length knots on one stroke. Reverse the spine and invalidate the old mapping. |
| VC016 InkFlow | Letter with vector ink | Fit pen samples to an editable stroke. Retain the final sample after coalescing. |
| VC017 InkQuest | Inspect coverage | Read print facts and admitted plate statistics. Withhold coverage when only composite data exists. |
| VC018 FindReplace | Find and replace | Panel resolves saved matches anew. Reject a newly locked match before replacing symbols. |
| VC019 Autosaviour | Save or remind | Timer needs background authority. Show reminders only, no in-place save or automatic backup. |
| VC020 DirectPrefs | Change nudge preferences | App preference writes are refused. A tool-local increment cannot change native nudging. |
| VC021 AstuteBuddy | Explain active modifiers | Needs effective shortcut and active-tool snapshots. Brush and colour topics do not supply them. |
| VC022 AG Offset (Stylism) | Offset paths live | Return bounded geometry with explicit join and tolerance. Reject self-crossing results that cannot be resolved. |
| VC023 AxoTools | Project artwork | Transform selected paths in a declared frame. A singular projection cannot support inverse editing. |
| VC024 Cleanup Tool (rj-graffix) | Smooth a join | Replace adjacent handles together. Reject a zero-length direction. |
| VC025 Concatenate (rj-graffix) | Join endpoints | Choose open ends and a style policy. Preserve both paths if style resolution fails. |
| VC026 Cutting Tools (rj-graffix) | Swipe to split | Stage all editable intersections in one gesture. A locked second target rejects the split. |
| VC027 IsoTool | Draw on isometric axes | Tool projects into drawing space. Test a rotated view and numeric distances. |
| VC028 Nudge Panel (rj-graffix) | Nudge artwork or paint | Distinguish object transform, pattern origin and dash phase. Withhold missing row fields. |
| VC029 SelectMenu | Select by type | Apply scoped selection algebra. Hidden guides must stay outside the result. |
| VC030 Square Up | Square outlines | Solve bounded anchor displacement. Refuse when deviation exceeds the preview tolerance. |
| VC031 TextSync | Round-trip text | Export frame links and runs to a chosen file. Resolve links and check revisions before merging. |
| VC032 ToolShed | Construct offsets or arcs | Keep open endpoints open. Reject a tangent fit with no solution. |
| VC033 Xtream Path 2 | Drag a segment | Replace both cubic handles from the base. Preserve adjacent constraints or cancel. |
| VC034 FILTERiT | Tile or trail artwork | Order repeated pieces and inherited paint. Refuse unsupported nested appearance. |
| VC035 GuideGuide | Create a guide grid | Bind to artboard bounds and guide creation. Reject stale margins after resize. |
| VC036 Clippers (Nimbling) | Build a clipping group | Preserve z order and mask ownership. Reject a locked member before regrouping. |
| VC037 MeshTormentor | Edit a gradient mesh | Requires editable patch topology and colour controls. Source children cannot substitute. |
| VC038 Kimbo | Draw rosettes or grids | Generate finite paths from numeric parameters. Refuse excess segments before adoption. |
| VC039 CADtools (Hot Door) | Attach dimensions | Store links on owned art. Inserting an anchor can break the attachment. Native dimensions are read-only. |
| VC040 BPT-Pro (Baby Universe) | Label an arc | Measure in drawing units. Withhold exact radius on an arbitrary cubic and flag broken references. |
| VC041 EXDXF-Pro | Exchange DXF | Stage mapped units and layers. Report curve conversion and reject unsupported exact round trips. |
| VC042 CADpatterns (Hot Door) | Install hatches | Bring in a local pattern with scale. Reopen without its library and check repeat dimensions. |
| VC043 Code Zebra Symbols for Illustrator | Place technical symbols | Resolve a template and place it. Loading the pack alone does not insert editable art. |
| VC044 SymmetryWorks | Edit a repeating motif | Keep a path lattice live. Text, image and native swatch dependencies need separate bindings. |
| VC045 Randomill | Batch variations | Freeze target order and seed. A locked target prevents partial variation. |
| VC046 Fontself Maker | Build a font | Map chosen outlines to glyphs, stage font bytes. Reject duplicate codes. Native use requires user installation. |
| VC047 CopyFlow Gold | Merge translations | Check every frame and styled range on return. A stale file rejects that review unit. |
| VC048 ArtOptimizer | Resize linked images | Derive effective resolution from authorized assets. Require a derivative and checked relink, never overwrite the source. |
| VC049 MagicPicker | Choose coordinated colour | Target the active paint row. Refuse an unavailable colour space or lost spot identity. |
| VC050 DB Palette (Baby Universe) | Browse a local art library | Page approved assets and insert a chosen copy. A revoked source cannot yield new thumbnails. |
| VC051 MultiPage (Hot Door) | Export pages to PDF | Freeze artboard order and boxes. Reject an unsupported page before publishing the file. |
| VC052 Fix 4-color black (rj-graffix) | Convert process black | Review actual process inks and overprint. Leave a similarly named spot untouched. |
| VC053 Data Exchange (Esko) | Import packaging lines | Map cut and crease roles into staged art. Unknown roles block production use. |
| VC054 boostX (Esko) | Repeat production edits | Bind each preset to a typed edit. Reject an exposed command lacking a matching schema. |
| VC055 Channel Mapping (Esko) | Map image channels | Needs original channels and writable ink mapping. A flattened preview offers neither. |
| VC056 Color Engine (Esko) | Convert with ink profiles | Check the exact admitted profile and ink resources. Missing characterization blocks a calibrated result. |
| VC057 Dynamic Barcodes (Esko) | Regenerate barcodes | Keep the value as a generator parameter. Reject invalid data before replacing the last good art. |
| VC058 Dynamic Marks (Esko) | Regenerate marks | Require ink and artboard changes to invalidate marks. A parameter-only generator lacks that dependency. |
| VC059 Image Extractor (Esko) | Extract embedded images | Need admitted original bytes and a chosen folder. Rendering cannot recover the embedded stream. |
| VC060 Instant Trapper (Esko) | Trap a boundary | Bind both regions and plate order. Refuse ambiguous overlap before adding paths. |
| VC061 PDF Import (Esko) | Import editable PDF | Build a staged scene and loss report. Do not present flattened clips or fonts as editable. |
| VC062 Packaging Preflight (Esko) | Check packaging | Use paged print facts and scoped findings. Require proposal authority for fixes and revalidate on acceptance. |
| VC063 Screening (Esko) | Set screen metadata | Requires writable per-ink frequency and angle with round-trip proof. Print facts are reads. |
| VC064 Viewer (Esko) | Inspect separations | Needs admitted plate proof tiles. Aggregate coverage cannot display local overprint. |
| VC065 White Underprint (Esko) | Generate an underbase | Union and choke contours with a named spot role. A missing plate blocks the edit. |
| VC066 Dynamic VDP (Esko) | Produce variable versions | Connector pages keyed records. Stage each reviewed version and reject duplicate keys. |
| VC067 PowerLayout Client (Esko) | Repeat onto a sheet | Validate placements and regenerate marks. Geometry alone misses changed ink dependencies. |
| VC068 PowerTrapper Client (Esko) | Exchange a trapping job | Use a reviewed file and compare returned identities. Remote execution is excluded. |
| VC069 Text Recognition (Esko) | Recover labels from outlines | Compare known font outlines. Missing glyph enumeration and point-text creation prevent full recovery. Ambiguous glyphs stay paths. |
| VC070 Trapper (Esko) | Trap a layer | Build an ink-ordered adjacency graph. A stale boundary rejects the generated layer. |
| VC071 Dynamic Content (Esko) | Link XML labels | Bind local fields to stable records. Missing keys leave the previous label flagged. |
| VC072 Studio Designer (Esko) | Preview a carton | Map a scoped render to identified panels. A flat preview cannot prove textured folding. |
| VC073 Studio Toolkit for Boxes (Esko) | Fold a dieline | Validate hinge adjacency. No editable mesh output slot in VC. |
| VC074 Studio Toolkit for Labels (Esko) | Fit a conical label | Compute a bounded planar warp. Refuse a singular mapping before expansion. |
| VC075 Studio Toolkit for Shrink Sleeves (Esko) | Correct a sleeve | Validate the picked deformation grid and source revision. Reject inverted cells. |
| VC076 Studio Visualizer for Adobe Illustrator (Esko) | Proof a finish | Needs material layers and calibrated rendering. Ink masks alone cannot certify foil. |
| VC077 Origami (Boxshot) | Hand off a folded structure | Stage cut and fold roles with mesh data. Reject unmatched edges and external app invocation. |
| VC078 AiVPack (ERPA) | Create a package | Generate the flat structure. A folded preview needs a separate face mapping and renderer. |
| VC079 RealPro Toolkit (FFEI) | Prepare traps and repeat | Check adjacency and sheet layout together. Stale plates invalidate both. |
| VC080 EAN13 Barcode Maker (Ten Agata) | Generate retail bars | Validate checksum and module width before path output. Preserve the previous valid code. |
| VC081 Cutting Master 5 (Graphtec) | Lay out cuts | Validate sheet placement and registration. Show unplaced quantities before file publication. |
| VC082 CutStudio Plug-in (Roland DG) | Export cut lines | Stage selected outlines to a local file. Direct device delivery is excluded. |
| VC083 FineCut/Coat9 (Mimaki) | Prepare coating data | Distinguish coat and cut roles. Refuse missing registration. |
| VC084 GoSign Plug-in (Summa) | Transfer sign contours | Preserve contour roles and marks in local exchange. No automatic external dispatch. |
| VC085 Sure Cuts A Lot Bridge | Transfer at scale | Round-trip an asymmetric shape and units. Reject unknown scale. |
| VC086 CoCut | Prepare vinyl outlines | Check direction and closure. Reject an unintended open contour. |
| VC087 AIPLOT-Pro (Baby Universe) | Export plot vectors | Bound all transformed coordinates. Reject overflow before publishing. |
| VC088 MAPublisher (Avenza) | Make attributed maps | Bind feature keys and coordinate reference. Unknown reference systems block placement. |
| VC089 MAP Web Author (Avenza) | Publish map data | Allowlist fields before staged bundle export. Exclude unapproved columns and live service access. |
| VC090 ArcGIS Maps for Adobe Creative Cloud (Esri) | Import geographic layers | Transform a chosen offline export. No account lookup or live synchronization. |
| VC091 Datylon for Illustrator | Refresh charts | Keep native keyed overrides on a bound chart. Reject a missing key. No guest insertion, mark edit or online refresh. |
| VC092 Overlord (Battle Axe) | Transfer editable motion shapes | Preserve hierarchy and paints in a local interchange. Require receiver proof before claiming editable delivery. |
| VC093 LiveSurface Context | Preview a surface mockup | A local render needs a perspective or UV mapping. Transfer cannot guarantee the requested preview. |
| VC094 Increment callouts (rj-graffix) | Renumber callouts | Change selected numeric ranges in one draft. Preserve styles and reject stale frame links. |
| VC095 SymbolPaint (Andrew's Vector Plug-ins Vol. 8) | Paint symbols | Capture pen samples and insert editable native instances. Repeated path output lacks symbol identity. |
| VC096 SymbolTexture (Andrew's Vector Plug-ins Vol. 9) | Scatter symbols | Seed density and rotation. Require referenced artwork or report path-only output. |
| VC097 PatternPrint (Andrew's Vector Plug-ins Vol. 17) | Compose repeat swatches | Need editable native swatch composition. Installing a pattern pack does not create a derived swatch. |
| VC098 Halftone (Phantasm) | Sample halftone dots | Use D111 and preserve per-dot paint. Refuse an unavailable source instead of using a flat fill. |
| VC099 Adobe Illustrator optimized SVG export | Optimize SVG | Built-in output. Check effect baking and internal references after ID rewriting. |
| VC100 Studio Toolkit for Flexibles (Esko) | Model flexible packaging | A picked model can supply a preview input. VC lacks a deformation solver and editable scene slot. |
