# FigCraft

## 1. Snapshot

This chapter describes proposed plugin support. Source observations refer to the clean FigCraft snapshot
`3edf3755897f43165a997b715e1c8bc99f77027e`. Paths and line numbers below are relative to that repo.
The Figma workflows come from the [study](../../redesign/apps/figcraft.md) and [inventory](../../redesign/apps/figcraft.tsv).
Use the [spine](../00-spine.md), [adapter](../adapter.md), [kinds](../kinds.md) and [engine](../engine.md) for shared contracts.

| Area | Source and behavior |
|---|---|
| App | Interface design, component libraries, prototypes and shared boards. The desktop app starts at `apps/figcraft/src/main.rs:386`. |
| Crates | `figcraft-engine` executes commands. `figcraft-doc` owns the scene and `figcraft-format` serializes it. `figcraft-layout`, `figcraft-text` and `figcraft-render` lay out and draw the scene. `figcraft-ui-egui` owns the editor. Each crate declares its name at the top of its manifest. |
| Other boundaries | `crates/collab` and `crates/collab-net` cover collaboration. The engine coordinates sharing at `crates/engine/src/sharing/live.rs:71`. PDF, SVG and Android drawable output have separate crates. The legacy guest is `crates/plugin`. |
| Pins | Craft UI 0.1.0 comes from craft-libs `6086036ba1adcaca4dc460da2810a870b02a837a` (`Cargo.toml:69`, `Cargo.lock:1972`). egui 0.37.0 is `c4550042e06a4bb43b2c453464b21e247e295dff` and wgpu is 30.0.1 (`Cargo.toml:256`, `Cargo.lock:2685`, `Cargo.lock:8745`). |
| Browser | `apps/figcraft-web/src/web.rs:33,78` starts WebRunner. Byte pick and download are at `apps/figcraft-web/src/web.rs:591,722`. The legacy guest is unavailable on wasm32 (`crates/plugin/src/sandbox.rs:690`). |
| Commands | 789 distinct literal IDs by the [source census](../research/app-seams.md#counting-commands). `CommandSpec` carries a textual parameter description, flags and run pointer (`crates/engine/src/cmd.rs:39,76,161,165`). |
| Model | `Document` stores pages and nodes. `NodeId` and `IdAlloc` are document-local. A tagged, flattened `NodeKind` provides typed payloads (`crates/doc/src/lib.rs:96,173,252`, `crates/doc/src/node.rs:115,495`). |
| Format | Native `.figcraft` v1 accepts flat JSON and ZIP archives. The archive has separate images, thumbnails and version history. Loading can defer archived image reads (`crates/format/src/lib.rs:53,526,583,618,1155`). |
| Undo | History stores the document and selection. `Session::grouped` manages the outer checkpoint and rolls back on error or panic (`crates/engine/src/doc_state.rs:8,161`, `crates/engine/src/session/undo.rs:349,362,372`). |
| Layout | `layout_page`, `layout_up` and `layout_frame` compute layout with text measurement, including nested frame and grid sizing (`crates/layout/src/lib.rs:149,159,674,1123`). |
| Render | `render_view` and `render_part` draw CPU premultiplied RGBA. Some paths partition by columns or bands. Procedural shader handling has separate time and pointer inputs (`crates/render/src/lib.rs:143,170,209,245,261`, `crates/render/src/shader.rs:22,95,180`). |

Use the kit for runtime, grants, instance lifetime, registry publication, UI and planning. FigCraft owns layout,
render inputs, typed edits, undo and collaboration. The [EffectCraft audit](../research/effectcraft-audit.md)
found 4,357 Rust lines in its adapter and 1,538 further lines for document projection. Keep a single edit
projection and one render integration here. Share kit drivers rather than copying host interfaces into the
renderer, panel and command paths.

## 2. Kinds hosted and slots

The built-in seam identifies where each slot joins the app. Where a slot is new, the cited site is its owner.
Levels follow [spine §13](../00-spine.md#13-adapter-levels). Difficulty applies to the app-side integration,
including the underlying domain changes each slot needs.

| Kind | Slot | Built-in seam | Level | Grade and reason |
|---|---|---|---|---|
| `asset.preset` | Effect and export presets | `crates/doc/src/props.rs:1028`, `crates/engine/src/cmd/file/export.rs:340` | L0 | M · typed choices |
| `asset.lut` | Color-effect resources | `crates/engine/src/cmd/file.rs:490` | L0 | M · profile metadata |
| `asset.palette` | Color styles and swatches | `crates/engine/src/cmd/styles.rs:34` | L0 | M · working space |
| `asset.gradient` | Fill style picker | `crates/doc/src/node.rs:521` | L0 | S · native paint |
| `asset.pattern` | Reusable fill and artwork assets | `crates/ui-egui/src/panels/assets_panel.rs:281` | L0 | M · immutable references |
| `asset.template` | New document and local assets | `crates/ui-egui/src/home.rs:175` | L0 | M · copy dependency closure |
| `asset.theme` | Editor appearance preferences | `crates/ui-egui/src/dialogs.rs:282` | L0 | S · theme tokens |
| `asset.workspace` | Workspace presets | `crates/ui-egui/src/panels/layers.rs:174` | L0 | M · stable panel keys |
| `asset.keymap` | Shortcut preferences | `crates/ui-egui/src/shortcuts.rs:58` | L0 | M · collisions and focus |
| `asset.shader` | Effects or generated fills when L1 is active | `crates/render/src/shader.rs:95` | L0 | M · declarative admission |
| `asset.dictionary` | Copy review word lists | `crates/engine/src/cmd/text.rs:704` | L0 | M · text projection at L2 |
| `asset.snippet` | Asset browser insertion | `crates/ui-egui/src/panels/layers.rs:174` | L0 | M · resolve style dependencies |
| `asset.macro` | Actions palette recipes | `crates/ui-egui/src/menus/palette.rs:37` | L0 | M · checked operations at L2 |
| `asset.model` | Local image and text job resources | `crates/engine/src/cmd/text.rs:669` | L0 | M · bounded admission |
| `asset.locale` | Localized entry UI | `crates/ui-egui/src/app.rs:124` | L0 | S · locale lookup |
| `raster.effect` | Layer Effects stack | `crates/engine/src/cmd/edit.rs:503` | L1 | L · offscreen bounds and exports |
| `raster.generator` | Generated fill or image layer | `crates/render/src/shader.rs:180` | L1 | L · tile and archive parity |
| `raster.transition` | Prototype transitions | `crates/doc/src/node.rs:563` | L1 | XL · playback and HTML parity |
| `raster.blend` | Layer compositing choice | `crates/doc/src/node.rs:510` | L1 | L · bounded backdrop and masks |
| `color.transform` | Effects and accessibility proof | `crates/engine/src/cmd/file.rs:413` | L1 | M · preview/export color separation |
| `vector.effect` | Outline appearance stack | `crates/doc/src/node.rs:527` | L1 | L · path effects across writers |
| `vector.generator` | Generated vector layer | `crates/engine/src/cmd/create.rs:107` | L1 | L · stable contours and bounds |
| `motion.modifier` | Motion tracks and per-layer animation | `crates/engine/src/cmd/animation.rs:21` | L1 | L · time sampling and geometry |
| `expr.function` | Expressions on Motion properties | `crates/doc/src/anim/motion/track.rs:95` | L1 | L · new pure evaluator and cycle checks |
| `text.checker` | Copy review for text layers | `crates/engine/src/cmd/text.rs:704` | L2 | M · revisioned ranges |
| `text.completion` | Selected text suggestions | `crates/engine/src/cmd/text.rs:669` | L2 | M · exact diff and acceptance |
| `doc.checker` | Design and accessibility findings | `crates/ui-egui/src/panels/right/inspect.rs:218` | L2 | L · resolved styles and structure |
| `geometry.snap` | Guides during placement | `crates/ui-egui/src/canvas/guides.rs:336` | L2 | M · revisioned snap candidates |
| `asset.source` | Asset supply in Assets | `crates/ui-egui/src/panels/layers.rs:174` | L2 | L · library scope and previews |
| `data.connector` | Design data import and refresh | `crates/engine/src/cmd/variables_io.rs:35` | L2 | L · keyed rows and typed binds |
| `io.importer` | Open or place supported content | `crates/engine/src/cmd/file/load.rs:13,71` | L2 | L · loss and import scope |
| `io.exporter` | Export and developer handoff | `crates/engine/src/cmd/file/export.rs:78` | L2 | L · staged multi-file output |
| `io.codec` | Image and motion encoding | `crates/engine/src/cmd/file.rs:399` | L2 | L · immutable buffers and validation |
| `io.preview` | Thumbnail and interchange preview | `crates/ui-egui/src/panels/assets_panel.rs:651` | L2 | M · visible list paging |
| `command` | Menus, palette and context actions | `crates/ui-egui/src/menus.rs:474` | L2 | L · atomic edits and roles |
| `ui.panel` | Plugins tab and docked views | `crates/ui-egui/src/dialogs/plugins_ui.rs:339` | L2 | L · stable body and capture |
| `ui.inspector` | Design and Inspect fields | `crates/ui-egui/src/panels/right.rs:162` | L2 | M · typed mixed values |
| `ui.param` | Effect, Motion and command parameters | `crates/ui-egui/src/dialogs/plugins_ui.rs:122` | L2 | M · bind validated values |
| `ui.page` | Export and preferences sections | `crates/ui-egui/src/dialogs/export.rs:88`, `crates/ui-egui/src/dialogs.rs:282` | L2 | M · trusted actions outside the view |
| `ui.status` | Inline review summary | `crates/ui-egui/src/panels/right.rs:162` | L2 | S · local mount |
| `ui.overlay` | Canvas findings and guides | `crates/ui-egui/src/canvas/overlays.rs:442` | L2 | M · transform after layout |
| `ui.lane` | Layer badges and Motion rows | `crates/ui-egui/src/panels/layers.rs:1412`, `crates/ui-egui/src/motion/timeline.rs:171` | L2 | M · keyed rows and time |
| `tool.pointer` | Bottom toolbar canvas tools | `crates/engine/src/canvas/tools.rs:43`, `crates/ui-egui/src/toolbar.rs:302` | L2 | L · capture and preview routing |
| `job` | Asset, audit and export progress | `crates/engine/src/cmd/animation/video.rs:60,80` | L2 | M · worker and cancel |
| `hook.event` | Committed selection and scene changes | `crates/engine/src/session/exec.rs:174,192` | L2 | M · coalesce and redact |
| `hook.timer` | Session updates | `crates/engine/src/extensions/widgets.rs:61` | L2 | M · revoke and cancel by generation |
| `hook.check` | Save and export notices | `crates/engine/src/cmd/file.rs:108,129` | L2 | M · host validation stays required |
| `element.object` | Live connectors and structured frames | `crates/engine/src/cmd/component.rs:113` | L3 | L · anchor remap and fallback |
| `element.field` | Prototype field within a screen | `crates/doc/src/node.rs:563` | L3 | L · edit/playback state segregation |
| `element.widget` | Interactive shared board content | `crates/engine/src/extensions/widgets.rs:61,234` | L3 | XL · atomic replication and guarded undo |
| `element.chart` | Editable chart with data and marks | `crates/engine/src/cmd/create.rs:60,107` | L3 | L · stable series and scene fallback |

Omit `mesh.effect` and `material.node` because the adapter projects a 2D scene. Omit `paint.brush`,
`asset.brush` and `develop.stage` because drawing tools and image fill edits cover this workflow inventory.
Omit `audio.effect`, `audio.instrument` and `note.effect`. Page audio is a playback input rather than an audio
authoring slot. Omit `table.function` until the app owns formula evaluation. Omit `cite.source` because the
design text surface has no citation workflow.

## 3. Document API

The offer carries the common model plus `vector`, `text`, `image` and `motion`. Use `table` for typed
connector data at L2 and chart bindings at L3. Page tree access belongs to the common model. The app has no
print composition or node-graph authoring slot.
Prototype links and variable aliases are typed app data. See [document API](../document-api.md).

| Common model node | Key properties and references |
|---|---|
| Document and page | Ordered pages, active page as session state, page background, guides, flow roots and opening page. |
| Frame, group and section | Ordered children, local transform, computed bounds, clips, layout constraints and explicit mode overrides. |
| Vector and basic shape | Geometry, compound fills, stroke and mask policy, inline or referenced paints, effects and export settings. |
| Text layer | UTF-8 and styled runs, font handles, language, direction, wrapping and measured layout. |
| Component, set and instance | Definition and property keys, source references, effective overrides and imported library identity. |
| Styles and variables | Typed value, alias, collection and mode. Expose the direct and resolved value as separate properties. |
| Motion properties | Stable property ID, typed key values, easing and milliseconds mapped to host time. |
| Placement and generated content | Owner and schema, host-readable fallback and placement-local child anchors. Plugin state stays scoped to its owner. |

Publish only nodes and references reachable in the grant. A selected instance can expose its effective paint
without handing the entry the library document. Preserve local and page-space geometry separately.
For scoped contrast checks the host computes the approved composited region and sends bounded evidence.

Typed transactions must create, rename, reorder, reparent, transform and delete by handle. Add vector-network
replacement with topology validation, run-safe text replacement, paint edits and scoped image token insertion.
Expose typed style create/apply and variable create/set/bind/remap. Validate alias graphs and component cycles on
the full draft. Keep foreign-definition placement and instance swaps as app commands over checked handles.
For selection commands validate returned IDs and update selection on the UI lane without document history.

Classify each descriptor as Query, Edit or Job. Only commands marked Normal can enter the guest offer.
Resolve arguments and all indirect reads/writes per invocation, including substituted asset values.
Keep raw export, preferences, plugin admin, collaboration controls, library publishing and script evaluation
in the host. I/O rows name native commands whose underlying work a brokered Job can reuse.
Regenerate and check the live ID census for desktop and web before publishing the offer. Unknown IDs stay closed.
The following 20 IDs are the first exposure review. Paths are under `crates/engine/src/cmd/`.

| ID | Exposure | Existing registration |
|---|---|---|
| `node.create` | Edit shape or frame | `create.rs:60` |
| `text.create` | Edit insert text layer | `create.rs:100` |
| `vector.create` | Edit validated vector | `create.rs:107` |
| `node.reparent` | Edit order and transform | `edit.rs:424` |
| `select.area` | Query scoped hit candidates without selecting | `edit.rs:289` |
| `layout.suggest` | Query layout from finite snapshot | `structure.rs:128` |
| `layout.setTrack` | Edit grid sizing | `layout.rs:18` |
| `text.style` | Edit styled runs through stable range | `text.rs:704` |
| `style.create` | Edit create style definition | `styles.rs:34` |
| `style.apply` | Edit apply a style | `styles.rs:41` |
| `variable.create` | Edit create typed variable | `styles.rs:177` |
| `variable.set` | Edit checked mode value or alias | `styles.rs:184` |
| `variable.bind` | Edit a permitted field binding | `styles.rs:209` |
| `variable.setMode` | Edit explicit container mode | `styles.rs:216` |
| `variable.export` | I/O through sealed output | `variables_io.rs:19` |
| `component.create` | Edit convert a frame | `component.rs:59` |
| `instance.place` | Edit from granted source | `component.rs:113` |
| `instance.setProperties` | Edit compatible override values | `component.rs:265` |
| `motion.keyframe` | Edit typed value at time | `animation.rs:21` |
| `file.export` | I/O scope and destination independently checked | `file.rs:129` |

Use `select.area` as a typed query over the same geometry helper because its native handler can change
selection. Treat `instance.swapAt` (`component.rs:258`) as an editor action backed by the same swap mutator.
A plugin targets a previously resolved instance and expected definition, since a second point hit can select
another instance after reordering. Keep version restore and branch merge in native UI.

## 4. Evaluation integration

### Resolve the scene before planning

1. Capture the committed document, branch, mode selection and render options. Resolve instances and style/variable
   aliases using the same dependency graph as built-ins. Report unresolved aliases in handoff and review.
2. Apply motion sampling and geometry-generating or geometry-changing Processor output before the dependent
   measurement. Specify units and extent in local design pixels. For geometry that depends on final layout,
   run in the appearance stage with fixed bounds. Reject cycles between measurement and visual output.
3. Run `layout_page` and nested frames/grids. Approved layout candidates run on a separate draft. Resolve
   text with the same font snapshot and modes as render. A mode change invalidates affected instances, text
   metrics, chart labels, thumbnail and final render keys even when selection is unchanged.
4. Take the render snapshot. Resolve fills, paint masks and backdrop requirements for each node. Plan raster
   effects before allocation, with explicit halo, mask and clip. Use the same snapshot for viewport, export and
   worker thumbnails. Reject any plugin output that cannot supply the promised bounds.

`VectorNetwork` stores vertices, segments and regions (`crates/doc/src/vector.rs:220`). Use a typed network
projection for editing junctions and winding. The portable `vector` path layout can express flattened contours.
Provide it for comparison, previews and generated vectors. When committing a change to an existing network, carry
the source network identities and validate region connectivity. SVG path round trips can lose shared junctions.

The raster boundary takes the current native premultiplied pixel output and converts once to the versioned
linear buffer in [compute](../compute.md). Carry extent, origin, profile, scale and alpha explicitly.
Use the graph for ordinary effects and shader for generated GPU fills. A shader uses the kit's device
and declared inputs. A browser without the needed device reports the binding as unavailable.
Use kernel for custom vector or tile math where host graph operations are insufficient. Native stays desktop-only
and needs independent qualification. Asset identity and profile already matter to image caches
(`crates/render/src/images.rs:32,776`). Carry package digest, entry, parameters, image/profile identity,
scene and mode revision, time and region in derived cache keys. Include transform and effect margin where
depth or background glass reuse would otherwise be wrong (`crates/render/src/glass.rs:584,592`).
Apply the publication gate after a warm cache hit. Keep partially covered bands out of full-surface caches.

### Providers and elements

Run asset, checker, data and I/O entries in the session or job lane. Give them scoped immutable inputs:
font and image handles for libraries, UTF-8 and runs for text, resolved geometry and paint for audits,
keyed tables for data, bytes and media metadata for interchange. Geometry snap uses already available
answers for the matching page revision and may refresh asynchronously. Native snapping remains responsive.

An `element.widget` is a host frame with keyed materialized parts and a placement record. Validate view,
geometry, focus order, state update and changed child layers together. Use native shape/text children as
the static fallback, with an inert semantic summary. Keep live controls in the plugin view. Actor-bound
choices use approved document-local actor identity. Treat public aggregations as derived from committed
choices. Shared countdowns use a host-approved deadline. One host mutation advances a durable phase.
Keep prototype playback interactions in a separate ephemeral state. Session timers expire on delete,
unbind, close and grant revocation. Hidden choices require a separate app-owned reveal mechanism.

Use the same Element boundary for connectors, chart marks and prototype fields. A connector binds endpoint
handles and bend intent. Recompute after scene layout from pure inputs, and keep a labeled broken-end
fallback after deletion. A chart binds stable keyed series to generated marks, retains its last validated
data snapshot, and edits labels through a typed transaction. Prototype fields have an accessible text fallback.
Peers apply host-authored edits. Opening, receiving remote updates and previewing branches execute no guest code.

### Output coverage

All sinks go through one document dependency check and target-specific mapping. For faithful final output,
block missing geometry or behavior when the format cannot represent the required result. Available fallback
output needs an explicit warning. Use sealed output bytes and recheck before writing. The matrix lists distinct
sinks found in source. Enumerate the live registry, CLI and web routes when adding integration tests.

| Sink | Seam | Boundary and required check |
|---|---|---|
| Native save, versions, recovery and lazy archive | `crates/format/src/lib.rs:526,583,618,1155`, `crates/engine/src/cmd/file/version.rs:15` | Source records, dependency digests and fallback. Read without enabling any entry. |
| PNG, JPG, WebP, slices, batch ZIP and clipboard PNG | `crates/engine/src/cmd/file/export.rs:78,101,340,413`, `crates/engine/src/cmd/file.rs:393,450` | Preserve scale, region, visibility and profile. Flatten JPG on white in document space before color conversion. Clipboard owns publication. |
| SVG and clipboard SVG | `crates/engine/src/cmd/file/export.rs:91`, `crates/engine/src/cmd/file.rs:413` | Materialized vector paths and text · report any rasterized or unsupported effect. |
| Frame PDF and design PDF | `crates/engine/src/cmd/file/export.rs:501`, `crates/engine/src/cmd/file.rs:424` | Vector/raster mixture · keep RGB and CMYK print intent distinct. |
| Android Vector Drawable | `crates/engine/src/cmd/file.rs:425` | Convert to sRGB and carry the native exact/best-effort/ignore policy and loss report. |
| Prototype HTML | `crates/engine/src/cmd/file.rs:163,399` | Initial still and declared host interactions. Preserve hidden-fill evaluation only where the prototype path requires it. Report inert guest controls. |
| MP4, WebM and SMIL | `crates/engine/src/cmd/animation/video.rs:121,138,226`, `crates/engine/src/cmd/animation/smil.rs:47` | Sample the same motion snapshot · check variable frame timing and target loss. Compare evaluated keys and bounds. |
| Motion CSS and developer JSON | `crates/engine/src/cmd/animation.rs:707,747`, `crates/engine/src/cmd/animation/json.rs:14` | Keep hidden tracks in developer JSON where the native writer does. Report motion properties CSS cannot express. |
| FIG, Jam and Penpot | `crates/engine/src/cmd/file/export.rs:149,163,184` | Transform to native target structures with loss report. Materialize keyed layers without guest identity or state. |
| Tokens, Markdown, developer handoff and Uno | `crates/engine/src/cmd/variables_io.rs:19`, `crates/engine/src/cmd/file.rs:170`, `crates/engine/src/dev/asset_handoff.rs:185`, `crates/engine/src/dev/uno_export.rs:126` | Keyed tokens, layout, assets or text. Export only the scoped model · generated code remains a file artifact. |
| Web download and external exporter | `apps/figcraft-web/src/web.rs`, `crates/ui-egui/src/services.rs` | Sealed bytes offered to current request and destination. Drop replies for a closed tab, grant or binding. |

### Browser

Use the kit's browser WebAssembly engine in a worker, with wasmi fallback and deterministic replay
as defined by the spine. Remove legacy interpreted guest code and the wasm32 unavailable shim together.
Keep the shell independent of the worker download. Install from bytes and retain a verified package in
origin-scoped storage. A denied quota yields a visible temporary install state. Compare desktop and browser
on an identical artifact, including event semantics, range access and export dependency checks. Exercise
worker restart mid-drag, origin storage exhaustion, missing fonts and display-list limits before advertising parity.
Native video encoders are currently target-specific (`crates/engine/src/cmd/animation.rs:714`). Publish a
separate browser output offer for supported still and motion formats. A guest codec gains no browser file access.

## 5. UI integration

| Surface | Decision and host owner |
|---|---|
| Panel | Reuse the existing Plugins tab mount. Keep a stable dock key per entry, and use the shared placeholder when missing (`crates/ui-egui/src/dialogs/plugins_ui.rs:339,380`). Qualify floating behavior per platform. |
| Inspection | Append a named component/variable or accessibility summary. Retain Inspect navigation and native section chrome (`crates/ui-egui/src/panels/right.rs:50,68,162,326`, `crates/ui-egui/src/panels/right/inspect.rs:9,218`). |
| Replacement | Offer Assets body replacement first at the existing left rail. Retain library administration and branch controls. Keep one-click restore and the user's workspace choice (`crates/ui-egui/src/panels/layers.rs:174`). |
| Commands | Project one kit registration to menus, actions palette, right-click actions and shortcuts. Keep eligibility and input origin consistent (`crates/ui-egui/src/menus.rs:474`, `crates/ui-egui/src/menus/palette.rs:37,207`, `crates/ui-egui/src/a11y.rs:235,523`). |
| Canvas | Map screen points through `to_page` and then to node-local coordinates. Keep hit regions in the visible page clip (`crates/ui-egui/src/canvas.rs:506,511`, `crates/ui-egui/src/canvas/overlays.rs:442`). |
| Tools | Use the bottom toolbar, preserve native capture rules, and give drag tools an equivalent keyboard action (`crates/ui-egui/src/toolbar.rs:215,302,666`). |
| Widget | Draw anchored controls above validated materialized layers. Keep focus on the same part key across layout · cancel on role, page, show or binding change. |
| Motion and badges | Register typed rows and layer badges with the existing list virtualization and logical time scale (`crates/ui-egui/src/motion/timeline.rs:171,226`, `crates/ui-egui/src/panels/layers.rs:1412`). |

For a component swap, freeze the target, ancestry, source revision and overrides before displaying the ghost.
Use the native insertion and hit-test rules on the committed scene. Give every preview a revision of its own.
If IME preedit or a Motion gesture already owns the canvas, refuse the new capture. Release any owned capture
on revocation, hand focus back to the native invoker and discard late artwork. AccessKit, keyboard and pointer
all dispatch the same semantic intent. See the [UI contract](../ui.md) and [slot audit](../research/ui-audit.md#figcraft--plugins-figcraftcratesui-eguisrc).

## 6. Persistence

Keep placements in a typed extension section of the native document payload keyed by document-local owner node
and stable placement identity. The section uses the shared opaque record codec. Keep the digest, entry version,
parameters, stable parameter tracks, plugin bytes and fallback together. Keep fallback geometry as ordinary native
nodes or bounded image members so ordinary scene code can draw it. Store placement-owned labels and metadata
under the placement identity. Store installation, grants, private settings and live view state in the profile.
Use the shared [persistence contract](../persistence.md) for archive encoding, migration and read-only inspection.

Today `Node::plugin_data` and the document `PluginStore` preserve their recognized string maps
(`crates/doc/src/node.rs:609`, `crates/doc/src/plugin_store.rs:43,49`). Typed serialization through
`crates/format/src/lib.rs:526,532,583` gives arbitrary unknown fields no general round trip. Test unknown record
bytes explicitly. Preserve legacy widget artwork plus metadata as inert content. Keep its source anchor and
ordinary child nodes through copy and reopen. A new package starts a new placement unless the user requests
a supported conversion. Never interpret legacy tags as permission or auto-activation.

Bump the native envelope to v2 for plugin-bearing flat and archive documents, with the v1 writer available for
documents that need no new record. Ensure older readers fail before a destructive save, or open a rendition
without an edit path. Test both flat and lazy ZIP readers at the consuming pin. Save recovery, versions, branch
copies and templates through the same version check. Copying allocates new identities, remaps owners and
fallbacks and drops timers. Package upgrades run pure migration on a draft and preserve original bytes on error.

`crates/collab/src/change.rs` already carries document plugin data through `Entry::PluginData`. Add negotiated
placement changes and validate typed, bounded state operations server-side. A committed widget operation includes
its materialization, updated state revision and intent identity. Deduplicate on retry, and apply changed keys
in authoritative order. Collaborative undo conditions each inverse on authorship and expected values. Branch
merge includes owner and placement records with the normal structural diff. Peers on older protocols can use
a native fallback view only where the negotiated mode can preserve opaque records. Require a current client for
writes that would drop those records. Neither branch switch nor join executes an entry.

## 7. Required changes to the app

Sizes estimate handwritten code. S <200, M <800, L <2,500 and XL ≥2,500 lines. Order each group by dependency.
The kit owns the shared runtime, job cancellation, package identity, generation checks, drivers and test harness.

### Changes to make once in craft-libs

1. **L · `format`, `document-bundle`, `figcraft-format`, `doc`.** Supply the generic opaque codec and header
   inspection. Unlock flat/ZIP dependency visibility. Test v1/v2 round trip, unknown bytes, old-reader save refusal
   and lazy member references.
2. **M · `ui-contract`, `menu`, `keymap`.** Add owned catalog descriptors, exposure flags and origin routing.
   Unlock one menu, palette and automation projection. Test duplicate IDs, disabled dispatch and synthetic consent refusal.
3. **L · `behavior`, `ui-panels`, `ui-patterns`, `ui-canvas`.** Add stable panel keys, generation-scoped
   actions and restore/focus hooks. Test missing and floating layouts, one activation across repeat passes
   and zero guest dispatch on unchanged repaint.
4. **M · `time`, `frame`, `texture`, `atomic`.** Supply parameter keyframe and surface conversion checks
   and staged publication primitives. Test coordinate and color round trips and cancelled multi-file publication.

### Changes in this app

1. **M · `Cargo.toml`, `crates/plugin-adapter`, desktop and web entry points.** Instantiate the kit store and
   describe offer slots for L0. Test install-off, compatible/incompatible entries, grant changes across relaunch
   and data-only assets appearing in native pickers.
2. **L · `crates/format/src/lib.rs`, `crates/doc/src/lib.rs`, file/version and branch writers.** Add native
   record and fallback mapping, preserving IDs through save and recovery. Test uninstall, edit ordinary content,
   save, reinstall and compare opaque bytes and fallback.
3. **L · `crates/render`, `crates/layout`, `crates/doc/src/anim/motion`.** Plan and evaluate L1 render
   stages with the kit. Unify viewport and offscreen results. Test cropped versus whole effects across tile
   boundaries, early output rejection, time shifts, order under masks and a color profile change.
4. **L · `crates/engine/src/cmd/file`, animation writers, developer handoff and CLI export.** Fold all
   output routes into dependency preflight and staged sinks. Prove cold and warm parity, then revoke after
   preview for every sink and verify final artifacts stay absent or unchanged.
5. **L · `crates/engine/src/cmd.rs`, `session/exec.rs`, `session/undo.rs`, control and CLI MCP.**
   Publish only classified operations and one staged transaction mutator. Test identical menu and headless
   results, failure on the second edit, exact rollback including selection and peer event history, and undo once.
6. **L · `cmd/{edit,create,text,styles,component,layout}.rs`, `crates/doc/src/{node,styles,vector}.rs`.**
   Expose typed scene operations, text, library handles and trial layout. Test alias cycle, stale swap, deleted
   component, mixed-value edit, and copy/paste with remapped IDs.
7. **L · `crates/ui-egui/src/{menus,panels,toolbar,canvas,motion}`, `a11y.rs`.** Add L2 views, status,
   overlay, toolbar tools and Motion lanes. Add L3 extension points and Assets body switching. Test Escape,
   text composition, keyboard reorder, comparison at two zoom levels and revocation during a drag.
8. **L · `crates/engine/src/{cmd,dev}`, `crates/render/src/images.rs`.** Add L2 provider and job projections
   for local assets, imports, text checks, contrast and data. Test scoped pixel evidence, oversized capture
   rejection, partial network workflow with a stale snapshot, and refreshed series after row reorder.
9. **XL · `crates/doc`, `crates/collab`, `crates/engine/src/sharing`, `crates/ui-egui/src/canvas`.**
   Add chart, connector, field and widget placement adoption. Include peer negotiation, widget state materialization
   and guarded undo. Test two editors, a viewer, an absent package, same-key conflicts, copy, concurrent choices,
   deleted-target replies and duplicate intent replay.
10. **L · `crates/plugin`, `crates/engine/src/extensions`, `dialogs/plugins_ui.rs`, app startup.**
    Retire API 14 desktop loader, developer directory, legacy callbacks, old permission and HTTP plumbing,
    browser refusal shim and old Plugins manager. Preserve authored artwork, safe editor file offers, panel
    discovery and session timer behavior through kit routes. Test old file browsing, retained fallback, explicit
    local package install and the absence of legacy invocation from CLI, web and presentation.
11. **L · `apps/figcraft-web`, `crates/ui-egui/src/services.rs`.** Bind file picker/download and worker
    invalidation. Prove initial page byte budget and first activation separately. Test store quota refusal,
    worker restart, no blocking paint, and the same selection, render and edit results under replay.

## 8. Reference plugins

Levels are the first adapter level that can reproduce the sampled workflow, subject to the stated app work.
Partial means a useful local workflow exists and material reference behavior is missing. Blocked means the
sampled core needs an unsupported authority or app boundary. Core launch keeps brokered network off.
Each row listing `network` describes the connected form and gives its offline result.
Document API columns use **common** (common model), **family** and **app** (app commands).
Rights: R `document.read`, P `document.propose`, E `document.edit`, M `media.read`,
F `files`, B `background`. Scope R and E to the selection unless the task names a broader scope.
Graph, shader, kernel and native describe actual compute passes. A dash is data or session logic without a
compute pass. All example outputs are new implementations.

| Sample | Kinds | Compute by part | Document API | Rights and offline behavior | Result |
|---|---|---|---|---|---|
| FG001 Iconify | `asset.source`, `command` | — | family vector | F + E · bundled icons offline | L2 · Editable paths |
| FG002 Unsplash | `asset.source`, `command` | graph resize | family image | network + E · picked photos offline | Partial · Fresh stock and license service |
| FG003 Content Reel | `asset.source`, `command`, `ui.panel` | — | family text/image/vector | F + E · network for shared library · local collections offline | Partial · Hosted collection sync |
| FG008 SPELLL | `text.checker`, `asset.dictionary` | kernel dictionary scan | family text | R + P | L2 · Local dictionary |
| FG013 Similayer | `command` | — | common | R · host applies selection | L2 · Match effective values |
| FG014 Rename It | `command` | — | common | R + E | L2 · One undo for ordered names |
| FG015 Design Lint | `doc.checker`, `ui.overlay` | kernel predicates | common | R + P | L2 · Stable issue anchors |
| FG016 Find and Replace Colors | `command`, `ui.panel` | — | common | R + E | L2 · Typed replace batch |
| FG019 Design System Organizer | `command`, `ui.panel`, `doc.checker` | — | app | R + P + E | L2 · Style and component audit and edit |
| FG021 Tokens Studio for Figma | `data.connector`, `command`, `ui.panel` | kernel alias validation | app | R + E + F · network for repo sync · local token JSON offline | Partial · Remote repository workflow |
| FG022 Styles to Variables | `command` | — | app | R + E | L2 · Stage bindings and reject cycles |
| FG024 variables2css | `io.exporter` | — | app | R + F | L2 · Deterministic CSS |
| FG027 Master | `command` | — | app | R + E | L2 · Preserve compatible overrides |
| FG031 Google Sheets Sync | `data.connector`, `job`, `command` | kernel table parse | family table + app | F + R + E · network for sync · CSV offline | Partial · Live update |
| FG032 data.to.design | `data.connector`, `command` | — | family table + app | F + E · network for product sources · local rows offline | Partial · Source refresh |
| FG034 Table Creator by Gavin McFarland | `element.object`, `ui.inspector` | graph layout | family table/vector + app | R + E | L3 · Editable keyed grid |
| FG038 Chart by Chart Plugin | `element.chart`, `data.connector`, `ui.inspector` | kernel layout · graph draw | family table/vector | R + E + F | L3 · Keyed editable marks |
| FG042 Autoflow | `element.object`, `tool.pointer` | kernel route · graph geometry | family vector | R + E | L3 · Reroute after peer edits |
| FG045 Mermaid in Figma | `io.importer`, `command` | kernel diagram layout | family vector | F + E | L2 · Inert source to editable paths |
| FG047 ProtoPie | `io.exporter`, `job` | — | app | R + F · network for service transfer · static bundles offline | Partial · Foreign interaction semantics |
| FG049 Prototyper | `command`, `element.field` | — | app | R + E | L3 · Host triggers |
| FG051 html.to.design | `io.importer` | kernel parse | family text/vector + app | F + E · network for URL capture · picked inert capture offline | Partial · Live capture |
| FG052 Figma to Code | `io.exporter`, `job` | — | common + app | R + F | L2 · Code artifact and loss report |
| FG053 Anima | `io.exporter`, `job` | — | common + app | R + F · network for publishing · local bundle offline | Partial · Service and dynamic layout fidelity |
| FG054 Builder.io | `io.exporter`, `job` | — | common + app | R + F · network for hosted conversion · static local equivalent offline | Partial · Conversion and deployment |
| FG055 Zeplin | `io.exporter`, `ui.panel` | — | app | R + F · network for review · local assets/specs offline | Partial · Remote review |
| FG058 Figma Exporter | `io.exporter`, `job` | graph scale | family image + app | R + F | L2 · Native scale and color intent |
| FG060 pdf.to.design | `io.importer` | kernel parse · graph raster fallback | family vector/text | F + E | L2 · Editable supported contents with loss report |
| FG068 Brandfetch | `asset.source`, `command` | — | family vector | F + E · network for catalog · local logos offline | Partial · Current brand directory |
| FG072 Remove BG | `job`, `command`, `asset.model` | graph inference and mask | family image | R + M + E · network for service · local model offline | Partial · Provider model and quality vary |
| FG073 Artboard Mockups and Animations | `asset.source`, `raster.effect`, `io.exporter` | graph warp · shader effect | family image/motion | R + M + F · network for service · local mockups offline | Partial · Hosted catalog |
| FG075 Figmotion | `command`, `ui.lane`, `motion.modifier` | kernel ease | family motion | R + E | L2 · Deterministic native tracks |
| FG076 LottieFiles | `io.importer`, `io.exporter`, `io.preview` | kernel encode/decode | family motion/vector | R + E + F · network for library · local subset offline | Partial · Lottie semantics and cloud catalog |
| FG079 Export to GIF/Video | `io.codec`, `io.exporter`, `job` | graph render · kernel codec | family motion + app | R + F | L2 · Record supported local flows |
| FG080 Stark | `doc.checker`, `ui.overlay`, `color.transform` | graph simulation · kernel findings | common + app | R + P + M | L2 · Contrast and authored semantics |
| FG085 Include by eBay | `doc.checker`, `command`, `ui.overlay` | kernel checks | common | R + P + E | L2 · Native annotations |
| FG088 Text Resizer | `doc.checker`, `ui.overlay` | graph layout trial | family text + app | R + P | L2 · Compute enlarged runs against actual frames |
| FG090 FigJenda | `element.widget`, `hook.timer` | — | common | R + E + B if headless timer | L3 · Agenda and one durable transition |
| FG091 Rock Paper Scissors by Alex Einarsson | `element.widget` | — | common | R + E · public choices offline | Blocked · Private simultaneous reveal requires host support |
| FG092 lil poll | `element.widget`, `ui.inspector` | graph marks | common | R + E · offline board | L3 · Authoritative ballot and total |

All 100 rows, grouped by first full level or by remaining gap. The ranges are inclusive.

| Result | Count | Inventory IDs (FG) |
|---|---:|---|
| L0 | 0 | — |
| L1 | 3 | 64-65 84 |
| L2 | 58 | 1 4-5 7-20 22-29 33 35-37 43-46 52 56-63 66-67 69-71 75 79-83 85-89 |
| L3 | 14 | 34 38-42 49-50 90 92-93 95-97 |
| Partial | 24 | 2-3 6 21 30-32 47-48 51 53-55 68 72-74 76-78 94 98-100 |
| Blocked | 1 | 91 |

Partial rows cover hosted libraries, cloud sync, live capture, foreign prototype behavior, camera access and
export subsets. FG047–048 can produce a native geometry bundle. FG074 works with a picked local mockup.
FG077 exports supported layers without service round trip. FG078 supports native animated banners in a reduced
format set. FG094 accepts a picked portrait. FG098–100 use stale-labeled local task records.
FG091 remains blocked on private reveal, including offline multiplayer.

The brief also asks for text Find and Replace and an AI layout assistant. These two cases add no inventory rows.
Use `command` and `ui.panel` at L2 for range-safe find/replace with R + E. Use `job`, `asset.model`,
`ui.panel` and reviewed `command` at L2 for an assistant. A graph host inference pass reads a scoped layout and
proposes a draft (R + P, E on accept). Local operation needs a qualified model and bounded layout trials.
Hosted inference requires `network`. The same preview and constraint validation applies to both.

## 9. First five proofs

1. **Shared glow, L1.** Use the same package as EffectCraft and FilmCraft. Prove offscreen bounds, warm cache,
   final export and browser replay. Disable it and verify visible fallback and export status.
2. **Selection tools, L2.** Package Rename It and Similayer-style entries together. Match scoped layers and commit
   one rename. Equal IDs in a second tab must remain untouched.
3. **Offline icon picker, L2.** Use the same package DeckCraft can host once it projects `vector` insertion.
   Test keyboard placement, thumbnail scope and browser quota refusal.
4. **Local token refresh, L2.** Compare a known set against a scene in two modes. Reject a late reply after a peer
   removes a mode. Prove stable IDs and undo without overwriting the peer's unrelated edit.
5. **Public poll, L3.** Apply two choices, undo one, reconnect and compare totals with a viewer lacking the
   package. Preserve artwork across native save and verify foreign export loss.

## 10. Risks and open questions

- **Canvas latency.** Compare input-to-visible p50/p95/p99 against native Assets at equal thumbnail count.
- **Layout cycles.** Test fit/hug and grid frames with resized text at every mode. Reject dependent cycles.
- **Renderer coverage.** Compare masked preview, SVG/PDF fallback and animation samples on one fixture.
- **Collaboration ordering.** Test retry, reconnect and conflicted inverse across negotiated protocol versions.
- **Opaque data loss.** Round-trip flat, archive, recovery, branch copy and older reader before enabling save.
- **Browser resources.** Measure initial bytes, cold worker activation, memory, dropped frames and restart.
- **Private widgets.** Decide whether private choices and deterministic reveal belong in the collaboration server.
- **Accessibility drift.** Compare desktop and browser keyboard and screen-reader activation after reflow.

## Spine change requests

- Specify whether `element.object` can use host-evaluated anchored geometry after layout and remote edits.
- Define how placement records and fallback materialization participate in collaboration and version negotiation.
  The app supplies merge semantics. The shared contract must distinguish host-owned merge data from opaque state.
