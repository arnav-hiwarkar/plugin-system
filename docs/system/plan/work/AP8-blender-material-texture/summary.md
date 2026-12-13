# AP8 · Blender material graphs and texture baking

**Keep both host plans and the first kit scope.** Add two acceptance fixtures to the planned work. MaterialCraft should distinguish a shared group, an independent copy and a library reference. TextureCraft should reject a late bake after the user adopts new UVs. Neither sample establishes five independent products needing the same unsupported operation.

## What the second source adds

**MaterialCraft · hypothesis.** [BM001–BM020](materialcraft.tsv) test the lifetime of a reusable graph. [MC003, MC004, MC014, MC103, MC105 and MC106](../../joins/materialcraft.tsv) already cover copied fragments, search, map assignment, parameters, detachment and rewiring. The [original inventory](../../../../redesign/apps/materialcraft.tsv) also has MC046 library browsing and MC049 packaged nodes. The new combination is repeated insertion by origin, followed by a default change while instances have overrides. [Asset Browser](https://docs.blender.org/manual/en/3.3/editors/asset_browser.html) distinguishes Link, Append and Append with reuse. [Node Group Utilities](https://extensions.blender.org/add-ons/node-group-utilities/) promotes current values to defaults. [Node Group Presets](https://extensions.blender.org/add-ons/node-group-presets/) gives a concrete collision case for equal socket labels in different panels.

Use BM002, BM004 and BM005 together. Create two calls to one admitted local child and one copied graph. Override only the second call. Change a shared unbound input in the definition, reorder two same-label controls and reopen. Only the inheriting call should follow the changed input. The override and independent copy must remain distinct. Apply the saved subset by key. Reject a changed type before any edit. A copy-everything implementation leaves the first call stale. A label lookup changes the wrong port.

[Graph operations](../../../document-api.md#78-graph) and [the host plan](../../../apps/materialcraft.md) lines 110–150 and 178–212 support the local test. Use `cx.app` for classified exposure, binding, parameter edits and instance creation. [Local asset search](../../../kinds.md#assetsource1) supplies a native drop. The append-by-origin policy, rewriting an existing shared default and maintaining the host catalog are distinct gaps. Package storage cannot confer library write access. BM007's requested remote push stays blocked. Five group-interface rows include one manual workflow and four add-ons. The common need already has graph operations. The largest identical missing operation occurs twice, in BM016 and BM017, and repeats MC014's bitmap admission gap.

**TextureCraft · hypothesis.** [BT001–BT020](texturecraft.tsv) connect tasks that [TC019, TC037, TC102 and TC106](../../joins/texturecraft.tsv) treat separately. [The earlier inventory](../../../../redesign/apps/texturecraft.tsv) already includes tile addressing (TC057), multi-channel brush work (TC071) and automatic unwrap (TC099). The new failure is a correct-looking map for the wrong geometry after combining objects. A second case is BT015's connected-face selection followed by immediate handoff to a different active brush. A mask edit alone cannot transfer a live gesture.

### The bake that changes its own input

**Public excerpts, 2026-12-13.** [NK Combine & Bake](https://extensions.blender.org/add-ons/nk-combine-bake/) combines evaluated objects into a new mesh, builds a unified UV layout and bakes selected channels. This changes the output geometry. It need not overwrite the originals. [Bake To Single Material](https://extensions.blender.org/add-ons/bake-to-single-material/) also joins meshes and offers projection before diffuse baking. [Web3D Asset Compiler](https://extensions.blender.org/add-ons/web3d-asset-compiler/) packs UVs and bakes collection atlases. Its listed optimization comes **after** baking. Count three atlas workflows and two explicit pre-bake joins.

**Paper.** [SDK §5.4](../../../sdk.md#54-vectoreffect-vectorgenerator-mesheffect-cadfeature) lines 1364–1367 and 1430–1435 allow a single input mesh and detached output with vertex, corner and face correspondence. [Scene §7.9](../../../document-api.md#79-scene) lines 1983–2009 withholds replacement of a painted mesh without a host decision. [TextureCraft](../../../apps/texturecraft.md) lines 64, 147–148, 211–212, 357, 397–420 and 422–456 separate preview, review, native baking and publication.

1. Inspect authorized surfaces with `doc.scene`. Preview a detached unwrap with `mesh.effect`. Refuse an automatic multi-object join, replacement and reprojection. A remap alone grants no right to move old paint.
2. Start a separate `job` only from an approved mesh and UV layout. Use `cx.app` for the host's classified bake.run. The host owns rays. Use `cx.pixels` and `io.exporter` for already resolved material channels. Roughness is a channel export here. A mesh normal bake cannot synthesize arbitrary shader outputs.
3. Give two islands different roughness ramps and put a ridge on only one. Swap island locations without changing vertex count during review. Refuse stale adoption, retain the previous maps and paint, and leave no new file receipts. After fresh review check the ridge and both decoded ramps at their new coordinates. Cancel the second map before publication and retain the old directory. A cache keyed only by mesh size puts the ridge on the old island. A first-map shortcut exposes a partial pack.

**Decision test.** BT004–BT009 all concern baking or publishing material outputs. Typed channels, host bake jobs and export serve that common task. Three need a new atlas mapping, two need a mesh join, one explicitly requests lighting passes, one traces mixed shader closures and one needs animated material evaluation. Counting six missing renderers would conflate those needs. BT010 and BT016 also expose generated attributes. No missing operation reaches five independent add-ons. Keep scene lighting, arbitrary evaluated fields and live gesture handoff outside the passing tests.

## Counts and method

**Measured** from the two TSVs on 2026-12-13 UTC. Each host has 17 distinct add-on listings and 3 native manual cases. One family and one verdict per row. A family describes the primary workflow. Missing operations can overlap. Native tasks do not count as independent products. These are purposive cases, with AP2 as a candidate list. The results do not estimate prevalence.

| Host | Paper | Named loss | Blocked | Total |
|---|---:|---:|---:|---:|
| MaterialCraft | 7 | 11 | 2 | 20 |
| TextureCraft | 10 | 9 | 1 | 20 |
| Both | 17 | 20 | 3 | 40 |

| MaterialCraft family | Cases | TextureCraft family | Cases |
|---|---:|---|---:|
| group interface | 5 | paint layers | 4 |
| asset reuse | 3 | atlas preparation | 3 |
| layout | 3 | brush tips | 3 |
| map setup | 3 | channel bake | 3 |
| rewiring | 3 | surface paint | 3 |
| graph history | 1 | mesh bake | 2 |
| graph navigation | 1 | animated bake | 1 |
| scene binding | 1 | attribute bake | 1 |

**Measured overlap.** Zero exact product-name matches for each host in **each of the 24 studies** in the [product guide](../../../products/README.md). Compared the product column literally with the name column of the complete local export, including publisher text. It contained 2,400 selected rows and 112 reserves. MaterialCraft contributed 118 and TextureCraft 132 including reserves. Also zero matches against the raw name columns of all 23 original app tables, the AE, PR and Sapphire tables and product additions (3,854 rows before deduplication or exclusions). This checks spelling, not aliases, shared authors or functional independence. For example, the old TC054 already describes a related map setup.

To reproduce from the repository root, use the existing `tools/xtask/target/debug/xtask products docs ''` export. Group by column 1 and compare column 3 to each table's column 2. For the raw check take column 2 from [the app tables](../../../../redesign/apps/), [the three video inventories](../../../video/) and [additions](../../../products/additions.tsv), skipping each header. In each AP8 table count rows by columns 4 and 12. For the threshold split column 9 on commas, keep tokens beginning with `missing:`, then count distinct add-on names per token and review related tokens together.

**Public** denotes what the manuals and listings describe. All 40 reads used indexed excerpts, including the versioned manuals where direct latest-page opens failed. The exact URL and access date are on each row. **Paper** means the selected workflow fits the proposed operations. **Named loss** identifies a useful subset and a refused operation. **Blocked** means the requested result cannot be delivered. The tests and permission mappings are hypotheses for a Craft implementation. For blocked rows a silent no-op fails the required explicit refusal. The credentials or permissions of the listed products were not inferred.

[Extension offers](../../../kinds.md#32-additions-and-the-extension-list) lines 1765–1778 and the host tables at MaterialCraft lines 91–108 and TextureCraft lines 93–113 govern the projections. Batch applies to commands, importers, exporters or jobs. A brush gets bound hits and admitted tips. BT013 uses the host's captured solid channel values. K44 at kinds.md line 1900 excludes independent guest lanes per dab. [Permissions](../../../permissions.md) lines 77, 120–124 and 157–162 separate private storage, bound inputs, document edits and session pixels. No source URL is a guest network grant.

## Source boundaries

**Source.** The TSV keys resolve through [seams.tsv](../../joins/seams.tsv) at plugins-materialcraft `66008fcf601f` and plugins-texturecraft `9db7c11ba5a5`. I checked each cited symbol there and at the following pinned main checkouts with offline Git object reads. Line numbers below are for materialcraft `98c6be8ff8aaae700fe711faaeb692cb6be31082` and texturecraft `9c352ba017d4df61ca84df8524c4e1855bb18dff`. TC-08 is line 903 at the join pin. These sites locate native responsibilities.

| Seam | Main source | Symbol |
|---|---|---|
| MC-01 | `crates/nodes/src/node_definition.rs:5` | `NodeDefinition` |
| MC-07 | `crates/engine/src/graph_edit/links.rs:4` | `edit_links` |
| MC-08 | `crates/engine/src/document_history.rs:6` | `DocumentHistory` |
| MC-09 | `crates/core/src/node.rs:10` | `Node` |
| MC-10 | `crates/formats/src/project.rs:164` | `write_files` |
| MC-12 | `crates/core/src/output_format.rs:6` | `OutputFormat` |
| MC-14 | `crates/core/src/graph.rs:34` | `GraphData` |
| MC-16 | `crates/nodes/src/port_kind.rs:3` | `PortKind` |
| MC-18 | `crates/eval/src/graph_digest.rs:17` | `write_graph_cook_content` |
| MC-20 | `crates/eval/src/node_output.rs:5` | `NodeOutput` |
| MC-22 | `crates/engine/src/node_cmds.rs:115` | `move_nodes` |
| MC-23 | `crates/engine/src/parameter_function_commands.rs:120` | `bind` |
| MC-25 | `crates/nodes/src/atomic/blend.rs:64` | `blend_with_opacity` |
| MC-33 | `crates/eval/src/graph_instance.rs:44` | `cook_instance` |
| MC-34 | `crates/engine/src/node_library.rs:111` | `NodeLibrary` |
| TC-01 | `crates/core/src/project.rs:148` | `udim_at` |
| TC-02 | `crates/core/src/channel.rs:226` | `kind` |
| TC-03 | `crates/compose/src/eval.rs:4745` | `composite_evaluation_tiles` |
| TC-06 | `crates/formats/src/export/mod.rs:2078` | `write_files` |
| TC-08 | `crates/engine/src/session.rs:909` | `edit_if_changed` |
| TC-09 | `crates/bake/src/bake_request.rs:7` | `BakeRequest` |
| TC-10 | `crates/engine/src/painting.rs:633` | `begin_stroke_uv` |
| TC-11 | `crates/engine/src/filter_lib.rs:27` | `FilterDef` |
| TC-16 | `crates/engine/src/set_cmds.rs:471` | `add_channel` |
| TC-18 | `crates/engine/src/bake/mesh_map_command.rs:291` | `apply_streamed_bake` |
| TC-19 | `crates/engine/src/resource_cmds.rs:82` | `import_resource_bytes` |
| TC-21 | `crates/compose/src/baked_maps.rs:17` | `sample_working` |
| TC-23 | `crates/compose/src/channel_store.rs:16` | `stored_value` |
| TC-25 | `crates/core/src/layer.rs:254` | `Projection` |

Other native sites under `crates/engine/src/` at the same main pins clarify the limits.

- MaterialCraft registers graph.exposed.add at `exposed_input_commands.rs:21`, graph.instance.add at `graph_instance_commands.rs:23` and graph.node.param at `node_cmds.rs:28`. BM003 has no matching face-edit seam. `view_cmds.rs:54` offers view.3d.loadMesh for preview.
- TextureCraft's `file_cmds.rs:917–950` (replace_mesh) checks materials and clears a cage on changed geometry. `bake/mesh_map_command.rs:291–300` (apply_streamed_bake) checks mesh and texture set before storing maps. This does not establish complete UV and provenance validation. `layer_cmds.rs:176` (add_paint) and `mask_cmds.rs:931` (add_filter) complement the stack seams. BT019 has no joined conversion seam. `brush_preset_cmds.rs:37` (load_brush_presets) loads native presets.

**Unverified.** No add-on, renderer or app ran. I could not verify vendor implementation details, complete format conversion, identity across renamed products, shader equivalence, actual adapter availability, performance or the proposed cancellation and replay results. The source check establishes symbol locations. No delivery grade changes.
