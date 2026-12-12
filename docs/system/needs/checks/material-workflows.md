# Material and surface workflows

The IDs below join to the names, actions, needs and access in the [MaterialCraft](../../../redesign/apps/materialcraft.tsv)
and [TextureCraft](../../../redesign/apps/texturecraft.tsv) inventories. Each inventory paragraph names the author route or missing host
operation. Each bullet identifies a distinct check. Sharing a route does not establish equal coverage.
These are requirements read from the inventories, with external behavior checked only where linked here.
For the other entries the original product claims and current versions remain unverified.

Use the [MaterialCraft](../../apps/materialcraft.md) and [TextureCraft](../../apps/texturecraft.md) §3
command lists as proposed host bindings. A command name in the app is insufficient until the offer gives
a typed input and result. Session reads need scoped document access, edits need a validated draft and
each independent image read needs media access. Use picked inputs for imports and the reviewed sink
for exports. Only the host supplies processor inputs. Save native edits as one undoable change. Keep a
missing live node's ports and parameters and stop dependent delivery without verified final coverage.
Copied assets and committed strokes must reopen with the original pixels or native data and no guest call.

## Product checks

| Rows | Test and verdict boundary |
|---|---|
| M1, M2 | Ten independently bindable operators and a separate sample graph. Disconnect a mask, then supply black and compare. For flood fill compare integer labels and bounds across a wrapped seam after changing the tile order. Reserve memory for the global merge before accepting the grid. |
| M3, M4 | Extract and relink with `graph.createFromSelection` and `graph.instance.add`. Reject a cycle across two packages and keep the first caller's override. A native `graph.function.set` cannot inject an arbitrary sampling program into an installed node. M4 stays partial. |
| M5–M8, M10 | Local browsing cannot sign in. A procedural material survives refusal of a learned variant. A standalone bake cannot replace the native tangent provider. A list of variants cannot manage project lifetimes. M6–8 remain partial and M5 and M10 remain blocked. |
| M9 | Count only baked outputs for a supported profile. The [export manual](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/substance-graphs/export-materialx) requires enabled, connected, compatible outputs. Refuse an empty eligible set. Check declared usage and type before staging XML and images. MC100 still needs graph semantics. |
| T1, T4 | Reopen an opaque black stamp without the pack. Paste a material twice, move one anchor after its consumer and reject the move. Neither copy should refer to the other. |
| T2, T3 | Host channel tips do not carry arbitrary per-dab channel values. A tool can intersect a bounded mesh copy with permission, but a brush sees only the host's first hit. Preserve both losses. |
| T5, T6 | Bind position and signed normals through explicit ports. Split a ten-map fixture into admitted passes if required. Remove one required map and block only its dependent results. Compare seam normals to a full render before approving a live filter. |
| T7, T8 | `bake.run` can use the current project's native baker. Exposing private paint for cage correction is separate work. The viewport shader cannot read painted channels or a light list. T7 stays partial, T8 blocked. |
| T9, T10 | Require a frozen pass per folder, an explicit tile list and a checked component plan before publishing. Cancel after encoding the last tile and preserve existing files. A live receiver remains blocked even after a successful snapshot. |

## Counterexamples from the contracts and snapshots

- At MaterialCraft `66008fcf601f`, `crates/engine/src/material_bake.rs:46–88` returns identifiers and
  usages from `material.info` and dimensions and means from `material.cook`. Neither supplies image bytes.
  Use a pinned graph output with `cx.pixels` or the host's classified `file.export` profile.
  Lines 161–286 map both diffuse and base colour to the same input. The first wins and the other is
  reported as unmapped. Require explicit selection on conflict. Reversing node order must never pick
  a different texture. For a fixture with displacement defined as
  `(height − 0.5) × 2`, input 0.25 must give −0.5 in scene units. Inverting a normal’s green
  channel once must take 0.75 to 0.25.
- At TextureCraft `9db7c11ba5a5`, `crates/paint/src/stroke.rs:21–45` defaults a missing material index to
  zero. The adapter must resolve an actual material assignment before granting a set hit. In
  `crates/core/src/project.rs:115–122`, missing bake provenance counts as never stale. Preserve the image
  for display, but require a verified rebake for a port demanding matching provenance. The native
  `crates/bake/src/bake_request.rs:7–18` accepts skew and cage paint. That struct gives a guest no edit route.
- Bounded calculation, independent of the apps. Seven fixed steps with marks at 3 and 6 have 64 ways
  to split at the six internal boundaries. A stock tip for each empty batch adds marks in 60 of them.
  A declared dab stage that can emit zero gives two marks in every partition. Integer IDs 16,777,216
  and 16,777,217 collapse to the same binary32 value. With minimum global index plus one, an isolated
  last pixel of a 65,536 by 65,536 grid needs 4,294,967,296. Reject an unrepresentable grid before tiling.
- For TC037, TC099 and TC100 compare the [UV reprojection manual](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/features/uv-reprojection)
  and [UV tile model](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/features/uv-tiles/uv-tiles).
  Preserve authoring space. A UV stroke on a rearranged chart cannot borrow a 3D stroke's correspondence.
  Pin old and candidate geometry, units, UVs and material assignments. Two equidistant faces or an
  unassigned face leave the old mesh and paint untouched. Invalidate affected bakes only after acceptance.

## MaterialCraft inventory

Read extents and edges, stage one `graph.node.move` batch. Reject a changed upstream selection or a locked node without moving the rest.

- **MC001 GraphAutoLayout (csprance)** · Move upstream nodes once. Revoke selection before publication and expect no motion.
- **MC028 BW Layout Graph (BW Tools)** · Verify moved bounds including comments under a locked frame.

Parse to a native function DAG. Check the host op catalogue and reject the first bad port. No injected scripts or arbitrary sampling.

- **MC002 sd-sex function graphs from code (Igor Elovikov)** · Compare a generated function on negative inputs and reject an unknown operator.
- **MC022 kojing sd expression scripts** · Check reusable variables for cycles without running a script.
- **MC027 Substance Automation Toolkit — Pixel Processor** · Reuse a typed pixel function and reject a lookup with unknown reach.

Remap snippet references on paste. For duplicate removal compare definitions, inputs and inherited values before rewiring and deleting. Equal rendered pixels alone cannot prove equivalence.

- **MC003 Node Snippets (Adobe)** · Paste the same snippet twice and check independent parameter references.
- **MC005 Remove Duplicates (Xolotl Studio)** · Keep visually equal nodes with unequal inherited seeds distinct.

A results panel can index authorized graphs. Withhold other open documents and jump only after a fresh handle resolves.

- **MC004 Search Plugin (Olivier Lau)** · Return a search result from an authorized graph only. Close it before navigation.

Validate picked geometry before binding a Mesh port, morph only compatible topology, export only a resolved mesh. A socket supplies no legacy model interpreter.

- **MC006 Mesh Importer (Xolotl Studio)** · Import a mesh with a UV seam and verify both sides in the rendered map.
- **MC008 MV Mesh Tools (Marco Vitale)** · Morph matching meshes and refuse a changed vertex correspondence.
- **MC034 sbsmtools** · Reject legacy model graph evaluation before opening a mesh sink.

A user-approved local publish can include roles, interface and presets. Reject a listener, tracker login, launcher control or receiver execution. Metadata alone cannot drive external runtime edits.

- **MC007 Substance Designer Live Link (Xolotl Studio)** · Changing a graph cannot trigger a push to another program.
- **MC015 tk-substancedesigner (Diego Garcia Huerta)** · Publish a local snapshot without issuing a tracking ticket.
- **MC016 AYON Substance Designer addon** · A project identifier cannot select a launcher or open an unapproved project.
- **MC024 sbsapi (Igor Elovikov)** · A library caller cannot obtain an external material runtime.
- **MC036 Substance 3D for Unreal Engine** · A baked game material cannot expose live authoring controls.
- **MC037 Substance 3D for Unity** · Withhold runtime instance edits even after map delivery succeeds.
- **MC038 Substance 3D add-on for Blender** · Refreshing maps cannot silently rewire an external shader.
- **MC039 Substance plugin for Houdini** · Require an explicit receiving image-network operation before claiming a cook.
- **MC040 Substance in 3ds Max** · Scene assignment requires a receiving object identity.
- **MC041 Substance in Maya** · Check each exported role without claiming native shader wiring.
- **MC042 Substance plugin for Cinema 4D** · A published preset cannot register a foreign menu.
- **MC043 Maverick SBSAR integration** · Compare local preview and baked channels without claiming a renderer binding.
- **MC044 Ventuz Substance integration** · A recorded parameter change cannot drive a live broadcast.
- **MC045 Unreal Engine Substance scripting** · Export instance descriptions without running a receiver script.

Carry ordered contours through Spline ports. Edit pen handles in a private tool draft. Refuse stale tangents, degenerate sweep paths and excess child instances.

- **MC009 MV Follow Me Curve Tools (Marco Vitale)** · Sweep an asymmetric section through a reversal and report an undefined frame.
- **MC010 Curve Drawing System** · Drag a pen handle and undo pattern placement and curve together.
- **MC087 Spline and Path nodes** · Retain contour order and closure after a path warp.
- **MC088 Scatter Splines on Splines** · Reject excessive child counts before expanding a parent spline.

Read the chosen trim layout, map collection or graph copy. Validate density, file roles and dependencies respectively. Refuse ambiguous resources and ungranted folder watching.

- **MC011 Propgon UV Trim** · Preserve one mask per strip and reject overlapping identifiers.
- **MC014 Megascan Link (Luca Faggion)** · Reject a picked scan set with two candidates for the same role.
- **MC047 Substance 3D Community Assets** · Review the chosen dependency closure and report missing resources.

Cook each requested mip or frame from a frozen graph and overrides. Require a size route through 1×1 for a complete mip chain. Downsampling a single cook fails this test.

- **MC012 Substance mipmaps exporter (Olaf Haag)** · Recompute a resolution-sensitive pattern even for the final single texel.
- **MC013 sd-flipbook (4LT)** · Check the frame index after cancelling midway through a flipbook.

The host owns transport and schema discovery. Recheck each confirmed edit against the caller's authority. Refuse MC019 main-thread code even with a token.

- **MC017 substance-designer-mcp (Matthieu Huguet)** · Reject a guest socket even for a local client.
- **MC018 Substance-3D-Designer-MCP (MikeLi-28)** · A destructive command cannot confirm its own review.
- **MC019 substance-designer-mcp (catalin-enache)** · A signed token cannot authorize main-thread evaluation of supplied code.
- **MC020 dcc-mcp-substance3d-designer** · Reject unregistered operations from a cross-app adapter.

A Job can queue reviewed variants. Separate form generation, graph specialization, publishing and rendering. Withhold external execution and unapproved package mutation. MC032 requires a host bake binding or bounded independent computation.

- **MC021 SDBatchToolsGUI (Yupsilon)** · Export inert arguments only. Never execute an assembled command line.
- **MC023 Substance Automation Toolkit samples (razluta)** · Render the requested variants with separate seeds and receipts.
- **MC026 Substance 3D Automation ToolKit** · Recheck dependencies between headless cook and publication.
- **MC029 Substance Automation Toolkit — Variations** · Distinguish two variants whose names normalize to the same filename.
- **MC030 sbscooker** · Require a supported reader for a published parametric package.
- **MC031 sbsrender** · Bind output files to the exact override set in the render request.
- **MC032 sbsbaker** · Record mesh, cage and sampling revisions in each map receipt.
- **MC033 sbsmutator** · Swap a graph input and invalidate only its dependent outputs.
- **MC035 SAT Batch Tools Demo** · Withhold the complete artifact when a transitive dependency disappears.

Instantiate a checked template closure. Refuse a refreshed dependency that changes a linked port. Preserve explicit local overrides.

- **MC025 Cyberpunk Substance Resources (WolvenKit)** · Change one instance override and compare its sibling's output.
- **MC073 Jefferson Smith free generators and materials** · Resolve the complete material before exposing a generator preset.

Page an approved local library. A cached thumbnail grants no account, download or import permission.

- **MC046 Substance 3D Assets library** · A missing local item stays unavailable when offline.

Validate role, transfer, units, basis and target model. MC092 can produce a baked description. For MC100 preserve typed ports, links and conversions or name the unsupported node and refuse editable exchange. Baking requires a separate choice.

- **MC048 Converting Substance outputs for renderers** · Verify roughness and metallic roles survive a channel reorder.
- **MC092 MaterialX export** · Reject missing required material roles before writing the first image.
- **MC094 OpenPBR material model** · Reject a colour output assigned to an incompatible scalar role.
- **MC100 MaterialX PBR specification** · Round-trip a typed edge and unit. Reject an unknown operator before any fallback bake.

Index operators lazily by stable ID. Test large packs, optional inputs, role-specific masks, seeds and presets. A shelf item cannot supply a new operator.

- **MC049 Dete Node Pack (Daniel Thiger)** · Remove one required operator and keep unrelated operators bindable.
- **MC050 STW Utility Node Pack 1 (Steppenwolf)** · Compare transformed signed vectors and exact integer IDs separately.
- **MC052 DOR Essential Node Pack** · Reject an operator key collision even in a free pack.
- **MC055 155 Substance Designer Extra Nodes** · Load descriptions without cooking every library entry.
- **MC060 50 Pattern Nodes and 50 Mask pack** · Distinguish a generated mask from the preset that configures it.
- **MC068 Panel and Vent Maker** · Verify a vent recess stays data through every colour conversion.

Bound iterations and source reach, including asymmetric wrap. Cancel between steps. MC069 also needs an atomic compatible node swap and MC070 has no implied redistribution permission.

- **MC051 STW Edge Wear 2 (Steppenwolf)** · Change the source slope near a wrapped border and compare wear.
- **MC054 Substance Designer Sculpter Node** · Keep height magnitudes through a negative sculpt adjustment.
- **MC064 Wave Filters Plateaus (Matt Taylor)** · Preserve intermediate precision through repeated erosion steps.
- **MC069 Better Slope Blur** · Reject an incompatible replacement without losing incoming connections.
- **MC070 Dilate Erode Distance Expand Bevel node** · Compare diamond and square structuring elements at a corner.
- **MC071 Non Uniform node pack** · Vary the blur radius at a tile boundary and require the full halo.
- **MC072 Substance Painterly Pack** · Seed stroke direction globally and compare adjoining regions.
- **MC085 Smart Auto Tile** · Compare a repeated scan across both boundaries and the four corners.

Seed by cell and ordinal, preserve mask and depth outputs, test tied splats. MC056 needs a separate alpha export. MC082 needs a bounded native pattern tree for editable subdivision.

- **MC053 Grid Tools** · Check uneven grid divisions across the last column.
- **MC056 Pattern Pack (node and alpha)** · Compare repeated pattern borders and exported alpha coverage.
- **MC059 Map Divider Node** · Check a dividing edge at an odd tile width.
- **MC061 Kizzle Splatter (Kai Mergener)** · Shuffle tile evaluation and preserve seeded splatter positions.
- **MC062 Tile Generator node (Daniel Swing)** · Change the horizontal tile size without rescaling vertical spacing.
- **MC063 VersaTile (Matt Taylor)** · Reject a tile function with an unbounded repeat.
- **MC082 FX-Map** · Reject subdivision beyond admitted work before emitting children.
- **MC083 Tile Sampler** · Keep cell rotation and colour stable when traversal changes.
- **MC086 Shape Splatter** · Sort equal-depth splats by stable instance identity.

Use exact Label ports, ordered component merging and explicit connectivity. Test cleanup as well as ID reuse. MC066 still needs editable package handling.

- **MC057 Nick Beaufait Flood Fill node package** · Merge a component straddling both axes before computing bounds.
- **MC058 Nick Beaufait Multi Shuffle and Flood Fill to Cleanup** · Shuffle a channel containing the label above the float precision boundary.
- **MC065 Utility Node Pack 02 (Josh Lynch)** · Check disconnected islands retain independent gradient coordinates.
- **MC066 MV Substance nodes II (Marco Vitale)** · Compare an aligned gradient before and after a UV change.
- **MC084 Flood Fill** · Check an isolated last pixel retains a nonzero global label.

A successor package needs an explicit replacement map. Resolve a missing port before changing any placement.

- **MC067 MV Substance tools (Marco Vitale)** · Withhold automatic migration when a successor drops a required port.

A dirt node consumes supplied maps. A baker must resolve cage, mesh and tangent basis separately. Refuse substitution of a viewport normal for a baked one.

- **MC074 Dirt generator** · Change curvature only and verify the dirt mask becomes stale.
- **MC090 Bake Model Information** · Withhold a bake after a cage change even when dimensions match.

Host owns installation and project policy, tooling owns packing and debugging. Unloading invalidates old entries. Refuse arbitrary console execution and automatic grants from a project file.

- **MC075 Python plugin entry point** · Unloading retires registrations without calling a foreign entry point.
- **MC076 Plugin Manager** · Revoke a running entry through host controls and discard its late cook.
- **MC077 Plugin packaging** · Reject a package member outside the declared content set.
- **MC078 Python Editor** · Refuse direct editor-console execution even from an active session.
- **MC079 Plugin debugging with VS Code** · Keep debugger attachment outside the guest operation set.
- **MC080 Pipeline and project configuration** · Reopening a project cannot restore an unapproved library path.

Freeze the supported native graph or review baked inputs with lost controls named. No implied third-party player.

- **MC081 Publishing SBSAR files** · Compare parameter overrides after reopening a supported material archive.

A bounded procedural field may generate a 2D map. Refuse a typed 3D volume edge or unbounded ray march.

- **MC089 3D SDF nodes** · Require a bounded field and report the absence of a volume socket.
- **MC097 Houdini Copernicus** · Refuse a required volume even on a device with compute support.

Report lost scene layers, vector resolution or foreign operators explicitly. A bitmap gives neither editable graph exchange nor automatic file refresh.

- **MC091 USD scene export with layers** · Report a lost scene layer before delivering a flattened file.
- **MC093 Illustrator artboard import** · Resolve artboard scale at each cook and withhold automatic external reload.
- **MC095 Material Maker** · Name the first unmapped foreign graph operation.
- **MC096 InstaMAT** · Report lost layer ordering independently of procedural graph loss.

Pin encoder and mip settings. Decode asymmetric alpha and data channels. Refuse an unavailable required variant before publishing any container.

- **MC098 NVIDIA Texture Tools Exporter** · Reject an unavailable encoder without leaving a partial mip chain.
- **MC099 KTX-Software** · Pin encoder and compression settings and compare the complete container.

## TextureCraft inventory

Bind context commands in a panel. Revalidate each macro step, refuse an unoffered display action or injected approval. Neither client transport nor global radial UI follows from a shortcut.

- **TC001 VG Painter Utilities** · Refresh the available actions after a set change and reject an obsolete menu target.
- **TC027 Substance Painter Toolkit** · Withhold an unavailable project utility while unrelated actions remain active.
- **TC041 Substance Painter MCP — Navelol** · Reject a remote tool request without invoking any layer command.
- **TC093 Substance Painter Commander — Wes McDermott** · Recheck context after searching and before invoking an action.
- **TC094 Substance Painter Commander — Macros** · Reject an unclassified middle step without executing subsequent steps.
- **TC095 Painter Pie Menu** · Keep a radial menu local to the mounted view.
- **TC096 Quick Shortcuts — Substance 3D Painter** · Resolve a shortcut against the current set and channel availability.

Resolve the selected subtree. Require typed palette writes, marker placement, mask defaults, collection bindings or fill literals as applicable. Reject a final locked target and preserve selection.

- **TC002 VG Painter Utilities — Create ID Map from Selected Group** · Preserve distinct IDs for two equally coloured layers in one group.
- **TC003 VG Painter Utilities — ID Color Swap** · Reject a palette swap if an affected fill became locked.
- **TC004 VG Painter Utilities — Create Reference Point Layer** · Create a reference layer without contributing to final colour.
- **TC005 VG Painter Utilities — Add Mask** · Reject an incompatible generator without leaving an empty mask.
- **TC008 VG Painter Utilities — Collections** · Paste an ID collection twice and keep its internal references local.
- **TC010 VG Painter Utilities — Base Color Manager** · Match fill values in their declared colour space before replacing them.

Preview high/low matching and freeze each set's actual dimensions before `bake.run`. Two high matches or cancellation leaves the affected group unchanged.

- **TC006 VG Painter Utilities — Quick Bake** · Rebake the active set without touching the next set.
- **TC007 VG Painter Utilities — Bake All** · Check two sets with different dimensions and one excluded tile.
- **TC047 Marmoset Toolbag — Quick Loader** · Report two high-detail matches without selecting by filename order.

Require host-created sessions for separate project work. Picking mesh inputs cannot open or replace projects. TC100 asks for a detached project. Stroke transfer is an additional stress test.

- **TC009 VG Painter Utilities — Batch Apply** · Changing one open file gives no authority over the next project.
- **TC019 AutoBaker Pro** · Require a unique high/low pairing and a host-created project per independent item.
- **TC034 Prism — Scene Building for Substance Painter** · An upstream delivery cannot replace the open scene implicitly.
- **TC038 Passivestar Substance Tools** · Check mesh scale and material names before handoff.
- **TC039 MayaToPainter** · A selection in another editor cannot start a local project.
- **TC058 Project Creation — Import Settings** · Require host review of the tile mode before creating a project.
- **TC100 Maxon ZBrush Substance Bridge** · Import a detached sculpt with explicit units. Withhold automatic project creation and any ambiguous paint transfer.

Resolve `export.plan` wildcards once. Distinguish baked slots, material planes and isolated folders. A dry run cannot write. Require frozen visibility for folder variants and refuse a stale manifest.

- **TC011 SurF** · Reopen an export preset with no folder authority.
- **TC012 SurF — Export Textures** · Export only the selected channels and existing tiles in the requested interval.
- **TC013 SurF — Export Mesh Maps** · Reject a stale baked map even if an identically named paint plane exists.
- **TC014 SurF — Preview Textures** · Compare the dry-run names with final receipts and require zero preview writes.
- **TC020 Folder Exporter** · Compare each isolated pass with a host solo render. Keep original visibility unchanged.
- **TC026 Substance Proteus Packager** · Reject two variant folders producing the same normalized member name.

Validate role, digest, set and tile before assigning a fill or `textureSet.meshMap.set`. A changed file or duplicate candidate invalidates the reviewed replacement.

- **TC015 Null Importer** · Show an unresolved role rather than assign the first ambiguous file.
- **TC016 PBR Texture Loader** · Attach each map to the selected fill in one transaction.
- **TC017 AutoMap — Mesh Maps Auto Linker** · A matching suffix cannot prove mesh or UV provenance.
- **TC018 Bake Map Linker** · Change a file after review and retain every previous assignment.
- **TC031 Adobe Painter Resources Updater** · Review the old and new resource digests before replacement.
- **TC060 Texture Set Settings — Mesh Maps** · Treat an unverified external map as an image unless its bake identity can be checked.

Check layer order and alpha, per-suffix codecs, material extension values, package schema and tile names. Require a separate approved destination for copying to an external folder.

- **TC021 Allegorithmic Photoshop Export** · Verify layered output preserves ordering and alpha on a translucent edge.
- **TC022 Universal Substance Painter DDS Exporter** · Apply distinct per-suffix codec settings and reject a missing codec.
- **TC023 SubstanceTools — KHR Extensions Exporter** · Reject an unsupported required material extension before encoding.
- **TC024 BMS Substance Plugin** · Check package identifiers and internal texture references as a group.
- **TC025 Substance to XIV** · Require separate approval to copy a converted file to another folder.
- **TC090 Vray UDIM Legacy (Metallic Roughness) output template** · Detect a filename collision when two sets both contain tile 1001.
- **TC091 PBR Metallic Roughness (Folder or PSD Groups) output template** · Check group membership in both directory and layered output.

A save event supplies no recovery snapshot or rotation policy. Keep backup and autosave host-owned.

- **TC028 Substance Painter Toolkit — Auto Backup** · A save notification cannot authorize reading or rotating backup files.
- **TC098 Adobe Painter Autosave** · Deny an attempt to change automatic recovery policy.

A host hit cannot capture a camera sequence. A geometric normal preview lacks painted normals and lighting. Withhold dependent final shots.

- **TC029 ASK_Turntable** · Reject a requested camera sequence without a frame capture operation.
- **TC097 World Space Normal — Substance Painter Shader** · Change only the painted normal and require the lit preview to respond. The surface interface lacks that input.

A first hit lacks colour samples, a projection depth buffer and island membership. Require authorized pixels and native projection or selection operations. Reject a changed camera before commit.

- **TC030 PikoBrush** · Resolve the visible surface and require a separate scoped colour read.
- **TC050 Mari — Paint Buffer** · Cancel the projection after staging its last tile and leave all layers unchanged.
- **TC069 Warp Projection** · Reject a folded decal cell and retain the preceding projection.
- **TC074 Projection Tool** · Invalidate projection when the camera changes during capture.
- **TC075 Polygon Fill** · A point hit alone cannot identify all polygons in the chosen island.

Check variant fields, channel layout, instance cycles and final coverage separately. A generated flat image cannot replace a subtree without reviewed adoption.

- **TC032 Variant Manager for Substance 3D Painter** · Switch variants without changing an unselected shared consumer.
- **TC059 Texture Set Settings — Channels** · Reject a duplicate channel role before modifying the stack.
- **TC061 Layer Instancing** · Reject an edit to an instance that would write into an unauthorized second set.
- **TC065 Flatten Layers** · Retain editable children after a failed final flatten tile.

Deliver a local manifest with reviewed files. TC037 needs a separate return import. Neither renderer wiring, remote tracking nor launching another editor follows from a receipt.

- **TC033 Prism Pipeline for Substance Painter** · Write an approved local version manifest without remote registration.
- **TC035 AYON for Substance Painter** · Withhold a tracking publish after successful local export.
- **TC036 Xolotl Studio Substance Painter Live Link** · Changing painted pixels cannot open a live transport.
- **TC037 Blender to Substance Painter Live Link Plugin** · Treat a returning mesh as a new reviewed import and check correspondence.
- **TC040 OD Tools Substance Painter Bridge** · Review each direction independently and preserve texture set keys.
- **TC054 Blender Node Wrangler — Principled Texture Setup** · A material file mapping cannot create external shader links.
- **TC055 Pixar Substance to RenderMan workflow** · Verify exported scalar lanes without assuming renderer-side shader execution.
- **TC092 Send to Substance 3D Stager** · A file receipt grants no authority to launch a receiving program.

Bind signed directional data and masks to explicit outputs. Check zero coverage, missing curvature, transformed positions and a seam at the halo edge.

- **TC042 ABN Painterly Normals** · Retain signed normal vectors across a tile seam.
- **TC043 Anisotropy Conversion Generator for Substance Painter** · Convert a full turn to the same direction as zero.
- **TC066 Mask Builder** · Reject a newly stale input even when the wear mask preview is cached.
- **TC067 Auto Stitcher** · Check stitch spacing around a closed mask with one short edge.
- **TC068 Fill Projections — Tri-planar** · Compare normals at a mirrored tri-planar seam.

Static tips may carry preset channels. For dynamic marks preserve phase, seed, path and symmetry lineage and test an empty batch. Independent channel values per emitted dab remain a loss.

- **TC044 Surface Crack Brush & Decal Pack Vol.1 — 3D Tudor** · Check coverage, height and normal channels for a single crack stamp.
- **TC045 WoodDetail Brush & Decal Pack Vol.1 — 3D Tudor** · Clip the rotated stencil to the selected material set.
- **TC046 Dynamic Stitch Brush for Substance Painter (SPPR) (Path Tool) Vol.5** · Continue the stitch phase across unequal tile resolutions.
- **TC071 Paint Brush** · A missing pressure channel must differ from a genuine zero.
- **TC076 Path Tool** · Re-edit the path and require pressure and spacing to follow its new length.
- **TC077 Dynamic Strokes** · Repartition a dynamic stroke without changing the seeded sequence.
- **TC078 Symmetry** · Check centerline marks are not accidentally doubled by symmetry.

Treat painted skew and offset as separate corrections. Require a typed adoption route and invalidate changed regions. A settings command alone cannot commit either plane.

- **TC048 Marmoset Toolbag — Paint Skew** · Withhold skew painting without a typed direction-field edit.
- **TC049 Marmoset Toolbag — Paint Offset** · Keep the old cage when a local offset cannot be adopted.

A procedural group can route typed channels. Require an editable graph binding for arbitrary branches and a supported material for parameterized output. No foreign runtime.

- **TC051 Mari — Node Graph** · Reject a graph cycle that crosses a reused calculation.
- **TC052 ArmorPaint** · Check each imported channel against the destination material socket.
- **TC056 Substance 3D Player** · Render only a supported material revision and parameter profile.

Query `textureSet.uvTiles` with units and real extents. Two sets may both contain 1001. Do not fill a hole at 1002. TC099 requires a separate reviewed UV replacement and correspondence.

- **TC053 Blender — UDIMs** · Report occupied tiles without synthesizing missing intermediate tiles.
- **TC057 UV Tiles** · Cross a tile boundary without changing the owning material set.
- **TC070 Physical Size** · Preserve the same physical pitch across two different texture resolutions.
- **TC099 Automatic UV Unwrapping** · Reject a missing UV correspondence without retiring the old bake.

Copy the layer or mask closure and remap internal anchors. Reject an unresolved external anchor or unavailable required bake.

- **TC062 Anchor Point** · Reject an anchor moved after its consumer.
- **TC063 Smart Materials** · Paste a group twice and remap its private anchors separately.
- **TC064 Smart Masks** · Refuse a missing required bake without substituting a black mask.

A fixed clone source and preceding private smudge step have different dependencies. Refuse a source beyond the scoped read window. Never expose draft pixels to another stroke.

- **TC072 Clone Tool** · Clone from the frozen source even across an overlapping destination.
- **TC073 Smudge Tool** · Read the preceding private dab result only after its barrier.

Pin the inputs for each native bake separately. A supplied map does not authorize ray queries.

- **TC079 Normal Baker** · Reject a tangent basis mismatch on a mirrored triangle.
- **TC080 World Space Normal Baker** · Rotate the mesh and invalidate a world-space normal.
- **TC081 Ambient Occlusion Baker** · Change one occluder while keeping the receiving UVs fixed.
- **TC082 Curvature Baker** · Check convex and concave signs on opposite sides of an edge.
- **TC083 ID Baker** · Retain exact IDs for two visually identical source materials.
- **TC084 Position Baker** · Recompute normalized positions after a bounds change.
- **TC085 Thickness Baker** · Preserve an explicit miss independently of a valid zero thickness.

Freeze component routes. Dilate within coverage before mips. For roughness 0.25 require a linear 0.25 lane in one profile and smoothness 0.75 in the other's alpha.

- **TC086 Export Output Templates** · Expand names before staging and reject a duplicate output.
- **TC087 Export Settings — Dilation and Padding** · Dilate within islands only and compare every mip.
- **TC088 Unreal Engine (Packed) output template** · Read back the three linear scalar lanes independently.
- **TC089 Unity Universal Render Pipeline (Metallic Standard) output template** · Verify roughness 0.25 becomes smoothness 0.75 in alpha.
