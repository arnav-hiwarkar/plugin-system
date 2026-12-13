# FigCraft

12 December 2026 · Design, not yet built · App chapter of `docs/system/`, under [the spine](../00-spine.md)

**Revision 2 · 12 December 2026.** Applies D12, D22, D24, D25, D27, D31, D33, D42, D51, D56–D68, D70, D71, D75–D79,
D81, D87, D88, D91, D93–D95, D98, D99, D102, D104–D106, the names of revision 2 and the rows of
needs/CONTRADICTIONS.md that name this file (X-033, X-034, X-064 for `workspace@1`, X-102, X-103, and the check's X8
and X9). Section 2 is renamed "The offer" and holds the whole offer; section 4's widget text follows D87; section 7.3
says where each revision 2 seam lands; section 8 (was "Reference plugins") is "Coverage" and recounts against the
checked study; section 9 (was "First five proofs") lists the first work packages. The spine change requests are
removed: kinds.md `element.object` now obliges the host to re-evaluate anchored geometry after layout and remote
edits, and D25 and D87 define placement records in collaboration.

FigCraft is the Craft interface design app; its reference ecosystem is Figma's. Its plugins are mostly commands over
layers, styles and variables, design checks, data and asset providers, exporters to code, and shared board widgets.
Nothing here is built. Shared contracts are in [adapter.md](../adapter.md), [document-api.md](../document-api.md),
[ui.md](../ui.md), [persistence.md](../persistence.md), [compute.md](../compute.md), [engine.md](../engine.md),
[kinds.md](../kinds.md), [permissions.md](../permissions.md) and [limits.md](../limits.md).

## 1. Snapshot

Source observations refer to the clean FigCraft snapshot `3edf3755897f43165a997b715e1c8bc99f77027e` (mirror
`plugins-figcraft`). Paths and line numbers below are relative to that repo. The Figma workflows come from the
[study](../../redesign/apps/figcraft.md), the [inventory](../../redesign/apps/figcraft.tsv) and the checked
[needs study](../needs/vector-fig.md). No build, run or benchmark was done.

| Area | Source and behaviour |
|---|---|
| App | Interface design, component libraries, prototypes and shared boards. The desktop app starts at `apps/figcraft/src/main.rs:386`. |
| Crates | `figcraft-engine` executes commands. `figcraft-doc` owns the scene and `figcraft-format` serializes it. `figcraft-layout`, `figcraft-text` and `figcraft-render` lay out and draw the scene. `figcraft-ui-egui` owns the editor. |
| Other boundaries | `crates/collab` and `crates/collab-net` cover collaboration. The engine coordinates sharing at `crates/engine/src/sharing/live.rs:71`. PDF, SVG and Android drawable output have separate crates. The legacy guest is `crates/plugin`. |
| Pins | Craft UI 0.1.0 comes from craft-libs `6086036ba1adcaca4dc460da2810a870b02a837a` (`Cargo.toml:69`, `Cargo.lock:1972`). egui 0.37.0 is `c4550042e06a4bb43b2c453464b21e247e295dff` and wgpu is 30.0.1 (`Cargo.toml:256`, `Cargo.lock:2685`, `Cargo.lock:8745`). |
| Browser | `apps/figcraft-web/src/web.rs:33,78` starts WebRunner. Byte pick and download are at `apps/figcraft-web/src/web.rs:591,722`. The legacy guest is unavailable on wasm32 (`crates/plugin/src/sandbox.rs:690`). |
| Commands | 789 distinct literal IDs by the [source census](../research/app-seams.md#counting-commands). `CommandSpec` carries a textual parameter description, flags and run pointer (`crates/engine/src/cmd.rs:39,76,161,165`). |
| Model | `Document` stores pages and nodes. `NodeId` and `IdAlloc` are document-local. A tagged, flattened `NodeKind` provides typed payloads (`crates/doc/src/lib.rs:96,173,252`, `crates/doc/src/node.rs:115,495`). |
| Format | Native `.figcraft` v1 accepts flat JSON and ZIP archives. The archive has separate images, thumbnails and version history. Loading can defer archived image reads (`crates/format/src/lib.rs:53,526,583,618,1155`). |
| Undo | History stores the document and selection. `Session::grouped` manages the outer checkpoint and rolls back on error or panic (`crates/engine/src/doc_state.rs:8,161`, `crates/engine/src/session/undo.rs:349,362,372`). |
| Layout | `layout_page`, `layout_up` and `layout_frame` compute layout with text measurement, including nested frame and grid sizing (`crates/layout/src/lib.rs:149,159,674,1123`). |
| Render | `render_view`, `render_view_single` and `render_part` draw CPU premultiplied RGBA, with backdrop radii for glass. Some paths partition by columns or bands. Procedural shader handling has separate time and pointer inputs (`crates/render/src/lib.rs:143,170,209,245,261,326`, `crates/render/src/shader.rs:22,95,180`). |
| Canvas input | `PointerKind::Hover` exists for native tools (`crates/engine/src/canvas/tools.rs:251,256`). |
| Assets | Assets tab (components and styles, `crates/ui-egui/src/panels/assets_panel.rs`) and Icons tab (downloaded icon libraries, desktop only, `panels/icons_panel.rs:1-5`). |
| Legacy widgets | API 3–14 widgets: a locked frame built from the plugin's description, a JSON state in layer data, callbacks in a fresh sandbox, timers (`crates/engine/src/extensions/widgets.rs:1-15,298,765`). |
| Collaboration data | `Entry::PluginData(String, String)` syncs each plugin data key on its own (`crates/collab/src/change.rs:183,274,277`). |

Use the kit for runtime, grants, instance lifetime, registry publication, UI and planning. FigCraft owns layout,
render inputs, typed edits, undo and collaboration. The [EffectCraft audit](../research/effectcraft-audit.md) found
4,357 Rust lines in its adapter and 1,538 further lines for document projection. Keep a single edit projection and one
render integration here, within `adapter.lines` (2,500).

## 2. The offer

The offer is the truth (D27); this section is its only statement in this chapter. Each row is offered at the named
level or not at all (D95). FigCraft publishes `offers/figcraft.desktop.json` and `offers/figcraft.web.json` (D105);
apply the last column and the [platform gates](../adapter.md#61-what-an-app-publishes) to each web row. Levels follow
[spine §13](../00-spine.md#13-adapter-levels). Grades apply to the app-side integration: S bounded projection,
M adds an app hook, L crosses editing, persistence or evaluation, XL changes scheduling or fidelity.

### Kinds hosted

| Kind | Slot | Built-in seam | Level | Grade and reason | Web |
|---|---|---|---|---|---|
| `raster.effect` | Layer Effects stack | `crates/engine/src/cmd/edit.rs:503` | L1 | L · offscreen bounds and exports | Same |
| `raster.generator` | Generated fill or image layer | `crates/render/src/shader.rs:180` | L1 | L · tile and archive parity | Same |
| `raster.transition` | Prototype transitions; progress is (t − start) ÷ duration (D98) | `crates/doc/src/node.rs:563` | L1 | XL · playback and HTML parity | Same |
| `raster.blend` | Layer compositing choice | `crates/doc/src/node.rs:510` | L1 | L · bounded backdrop and masks | Same |
| `color.transform` | Effects and accessibility proof | `crates/engine/src/cmd/file.rs:413` | L1 | M · preview and export colour separation | Same |
| `vector.effect` | Outline appearance stack, output within `vector.segments` | `crates/doc/src/node.rs:527` | L1 | L · path effects across writers | Same |
| `vector.generator` | Generated vector layer | `crates/engine/src/cmd/create.rs:107` | L1 | L · stable contours and bounds | Same |
| `motion.modifier` | Motion tracks and per-layer animation | `crates/engine/src/cmd/animation.rs:21` | L1 | L · time sampling and geometry | Same |
| `expr.function` | Expressions on Motion properties, through `ExpressionPlan` (D70) | `crates/doc/src/anim/motion/track.rs:95` | L1 | L · new pure evaluator and cycle checks | Same |
| `text.checker` | Copy review for text layers | `crates/engine/src/cmd/text.rs:704` | L2 | M · revisioned ranges | Same |
| `text.completion` | Selected text suggestions | `crates/engine/src/cmd/text.rs:669` | L2 | M · exact diff and acceptance | Same |
| `doc.checker` | Design and accessibility findings in Inspect | `crates/ui-egui/src/panels/right/inspect.rs:218` | L2 | L · resolved styles and structure | Same |
| `geometry.snap` | Guides during placement, asked per view region and page revision | `crates/ui-egui/src/canvas/guides.rs:336` | L2 | M · region cache | Same |
| `asset.source` | A Sources section of the Assets tab and the Icons tab: local folders and packs (D95) | `panels/assets_panel.rs:281`; `panels/icons_panel.rs` | L2 | L · library scope and previews | Same |
| `data.connector` | Variables and design data from a picked file or a saved location, `Connector { schema, pull }` (X-018) | `crates/engine/src/cmd/variables_io.rs:35` | L2 | L · keyed rows and typed binds | Same |
| `io.importer` | Open or place supported content | `crates/engine/src/cmd/file/load.rs:13,71` | L2 | L · loss and import scope | Same |
| `io.exporter` | Export and developer handoff, as one publication (D76) | `crates/engine/src/cmd/file/export.rs:78` | L2 | L · staged multi-file output | Same |
| `io.codec` | Image and motion encoding | `crates/engine/src/cmd/file.rs:399` | L2 | L · immutable buffers and validation | Still images only |
| `io.preview` | `FilePreview` thumbnails in Assets and import (D104) | `crates/ui-egui/src/panels/assets_panel.rs:651` | L2 | M · visible list paging | Same |
| `ui.decorations` | Layer badges in the Layers panel (D33) | `crates/ui-egui/src/panels/layers.rs:1412` | L2 | S · at most `ui.badges.shown` (2) per layer | Same |
| `command` | Menus, palette and context actions, user buttons with arguments (D98) | `crates/ui-egui/src/menus.rs:474` | L2 | L · atomic edits and roles | Same |
| `ui.panel` | Plugins tab and docked views | `crates/ui-egui/src/dialogs/plugins_ui.rs:339` | L2 | L · stable body and capture | Same |
| `ui.inspector` | Design and Inspect fields | `crates/ui-egui/src/panels/right.rs:162` | L2 | M · typed mixed values | Same |
| `ui.param` | Effect, Motion and command parameters | `crates/ui-egui/src/dialogs/plugins_ui.rs:122` | L2 | M · bind validated values | Same |
| `ui.page` | `dialog` slot (designers bound to a placement or a draft, D78), export and preferences sections | `crates/ui-egui/src/dialogs/export.rs:88`, `crates/ui-egui/src/dialogs.rs:282` | L2 | M · bound page and host preview | Same |
| `ui.status` | Inline review summary | `crates/ui-egui/src/panels/right.rs:162` | L2 | S · local mount | Same |
| `ui.overlay` | Passive canvas marks: findings, guides, readouts; editable points are tool handles (X-103) | `crates/ui-egui/src/canvas/overlays.rs:442` | L2 | M · transform after layout | Same |
| `ui.lane` | Motion rows | `crates/ui-egui/src/motion/timeline.rs:171` | L2 | M · keyed rows and time | Same |
| `tool.pointer` | Bottom toolbar canvas tools with hover and part hits (D81) | `crates/engine/src/canvas/tools.rs:43,251`, `crates/ui-egui/src/toolbar.rs:302` | L2 | L · capture and preview routing | Same |
| `job` | Asset, audit and export work with progress, pause, Resume and cancel | `crates/engine/src/cmd/animation/video.rs:60,80` | L2 | M · worker and cancel | Same |
| `hook.event` | Committed selection and scene changes | `crates/engine/src/session/exec.rs:174,192` | L2 | M · coalesce and redact | Same |
| `hook.timer` | Session timers | `crates/engine/src/extensions/widgets.rs:61,765` | L2 | M · revoke and cancel by generation | Same |
| `hook.check` | Save and export notices | `crates/engine/src/cmd/file.rs:108,129` | L2 | M · host validation stays required | Same |
| `element.object` | Live connectors and structured frames | `crates/engine/src/cmd/component.rs:113` | L3 | L · anchor remap and fallback | Same |
| `element.field` | Prototype field within a screen | `crates/doc/src/node.rs:563` | L3 | L · edit and playback state apart | Same |
| `element.widget` | Interactive shared board content | `crates/engine/src/extensions/widgets.rs:61,234` | L3 | XL · per-author records and guarded undo | Same |
| `element.chart` | Editable chart with data and marks | `crates/engine/src/cmd/create.rs:60,107` | L3 | L · stable series and scene fallback | Same |
| `asset.preset` | Effect and export presets, one payload with Merge and Replace (X-074) | `crates/doc/src/props.rs:1028`, `crates/engine/src/cmd/file/export.rs:340` | L0 | M · typed choices | Same |
| `asset.lut` | Colour-effect resources | `crates/engine/src/cmd/file.rs:490` | L0 | M · profile metadata | Same |
| `asset.palette` | Colour styles and swatches | `crates/engine/src/cmd/styles.rs:34` | L0 | M · working space | Same |
| `asset.gradient` | Fill style picker | `crates/doc/src/node.rs:521` | L0 | S · native paint | Same |
| `asset.pattern` | Reusable fill and artwork assets | `crates/ui-egui/src/panels/assets_panel.rs:281` | L0 | M · immutable references | Same |
| `asset.template` | New document and local assets | `crates/ui-egui/src/home.rs:175` | L0 | M · copy dependency closure | Same |
| `asset.theme` | Editor appearance: built-in Light, Dark and System only | `crates/ui-egui/src/dialogs.rs:383-387` | Not at L0: no user theme library | S · theme tokens once the host links one | Same |
| `asset.workspace` | Workspace presets | `crates/ui-egui/src/panels/layers.rs:174` | L0 | M · stable panel keys | Same |
| `asset.keymap` | Shortcut preferences | `crates/ui-egui/src/shortcuts.rs:58` | L0 | M · collisions and focus | Same |
| `asset.shader` | Effects or generated fills when L1 is active | `crates/render/src/shader.rs:95` | L0 | M · declarative admission | Same; shader-only entries need a device |
| `asset.dictionary` | Copy review word lists | `crates/engine/src/cmd/text.rs:704` | L0 | M · text projection at L2 | Same |
| `asset.snippet` | Asset browser insertion | `crates/ui-egui/src/panels/layers.rs:174` | L0 | M · resolve style dependencies | Same |
| `asset.macro` | Actions palette recipes with typed stops and conditions (D94) | `crates/ui-egui/src/menus/palette.rs:37` | L0 | M · checked operations at L2 | Same |
| `asset.model` | Weights for `inference@1` | `crates/engine/src/cmd/text.rs:669` | L0 | M · bounded admission | Not offered |
| `asset.font` | Fonts registered for the session through `cx.fonts()` (D91) | `crates/text` | L0 | S · session registration | Same |
| `asset.locale` | Localized entry UI | `crates/ui-egui/src/app.rs:124` | L0 | S · locale lookup | Same |

**Not hosted, confirmed against kinds.md.** `mesh.effect`, `material.node`, `asset.mesh`: the adapter projects a 2D
scene. `paint.brush`, `asset.brush`, `develop.stage`: drawing tools and image fill edits cover the workflows.
`audio.effect`, `audio.instrument`, `note.effect`, `asset.bank`: page audio is a playback input, not an authoring
slot. `table.function`: the app does not evaluate formulas. `cite.source`: no citation workflow.

### Extension offers

| Extension | On which kinds and slots | Level | Web |
|---|---|---|---|
| `geometry@1` | Withhold extra paths and glyph outlines for raster, vector and modifier entries pending typed bindings | L1 | Same |
| `anim@1` | Every kind with parameters, in Motion: the host owns the keyframe button and curves (D43) | L1 | Same |
| `inference@1` | `raster.effect`, `raster.generator`, `raster.transition` (`inference.infer`), and `job`, `command`, `text.checker`, `text.completion`, `doc.checker` (`cx.services().infer`) with a `craft-nn-1` model (D66) | L1 for Processor nodes, L2 for Session entries | Not offered |
| `live@1` | `doc.checker`: incremental findings on committed changes in a watched scope (design lint) | L2 | Same |
| `preview@1` | `command` with a bound page or question | L2 | Same |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job` | L2 | Same |
| `shared@1` | `element.widget` with opaque or `public-choice@1` records under D134 | L3 | Only with durable journal and verified identity |
| `show@1` | `element.widget` and `tool.pointer` during prototype presentation: `ShowEvent::{Visit, Reveal}` | L3 | Same |

**Refused, against kinds.md.** `workspace@1` is not offered (X-064, check row 8). A FigCraft check or command has one
document in scope; published libraries enter as imported, read-only definitions in that document, and an alias check
over one file needs no workspace. Comparing or editing several files is not a reference workflow here. `interact@1`:
processor handles are declared handles; anything richer is a `tool.pointer`. `inline@1`: suggestions follow a
selection, not typing (check row 9). `nest@1`, `feedback@1`, `temporal@1`, `outputs@1`: no reference row needs them.

**Added beyond kinds.md.** `ui.decorations` for layer badges (D33; the old plan put them in `ui.lane`). `asset.font`
was in kinds.md and is now in this plan.

Both targets propose the [L2 operations](#checked-design-operations) individually under D135 and D139.
Require native draft isolation and a complete effect resolver per binding. Omit preview where a
separate, constrained player cannot be provided. No raw registry dispatch.

At L3 propose desktop send and receive for [static paths](../document-api.md#static-vector-transfer)
only. Rebuild explicit vertices and closure. Translate relative handles as vectors and preserve
distinct coincident endpoints. No implicit region fill, component, interaction, widget or timer.
[Commit the adoption receipt](../persistence.md#11-copy-drag-and-transfer) with the native edit.
Withhold the web endpoint until both reviews, consumption and adoption survive worker loss.

## 3. Document API

### Families offered

The offer carries the common model plus `vector`, `text`, `image` and `motion` (D71). `table` is a read of keyed rows
for connectors at L2 and chart bindings at L3. Page tree access belongs to the common model. The app has no print
composition or node-graph authoring slot. Prototype links and variable aliases are typed app data. See
[document API](../document-api.md).

| Common model node | Key properties and references |
|---|---|
| Document and page | Ordered pages, active page as session state, page background, guides, flow roots and opening page. |
| Frame, group and section | Ordered children, local transform, computed bounds, clips, layout constraints and explicit mode overrides. |
| Vector and basic shape | Geometry, compound fills, stroke and mask policy, inline or referenced paints, effects and export settings. |
| Text layer | UTF-8 and styled runs, font handles, language, direction, wrapping and measured layout. |
| Component, set and instance | Definition and property keys, source references, effective overrides and imported library identity. |
| Styles and variables | Typed value, alias, collection and mode. Expose the direct and resolved value as separate properties. |
| Motion properties | Stable property ID, typed key values, easing and milliseconds mapped to host time. |
| Placement and generated content | Owner and schema, host-readable fallback and placement-local child anchors. A generated grid exposes native children by stable slot and child id (D98). |

Publish only nodes and references reachable in the grant. A selected instance can expose its effective paint without
handing the entry the library document. Preserve local and page-space geometry separately. Paint, role and token links
across entries are typed document references (D98); private placement bags stay private.

### Bulk reads and list edits

Whole-page scans read `query.project::<T>()` pages of plain values (`query.page.rows`, 4,096 rows or 1 MiB a page)
with no handles; handle pages (`query.page()`, `query.page.handles`, 512) are leased (D57). Many independent edits are
list edits: `tx.set_many` for one property on many layers (rename 1,001 layers) and
typed lists such as `style.apply` for different targets. `tx.items_patch` belongs to `catalog`. Each list costs one step
against `draft.steps` and its full encoded size against `draft.bytes`. The whole draft commits through one
`Session::grouped` checkpoint: one undo step.

### Typed edits

Typed transactions create, rename, reorder, reparent, transform and delete by handle. Add vector-network replacement
with topology validation, run-safe text replacement, paint edits and checked image placement. Expose typed style
create and apply and variable create, set, bind and remap. Validate alias graphs and component cycles on the full
draft. Keep foreign-definition placement and instance swaps as app commands over checked handles. For selection
commands validate returned IDs and update selection on the UI lane without document history. Children of a generated
grid are edited with common edits; regeneration keeps overrides by slot or reports a conflict for a removed edited
slot (D98). `duplicate(id, place, CopyMode)` copies placements with remapped ids (X-076).

### Rendering on request

Under `media.read`, session code asks for the evaluated pixels of a frame, group, node or region with
`cx.pixels(target, RenderSpec { region, scale, isolate, trim })` and gets a `RasterSource` (D79). `render_part`
(`crates/render/src/lib.rs:170`) serves it with the file's largest backdrop radius, so glass and blur behind an
isolated frame match the canvas. `cx.stats(target, StatSpec)` gives contrast inputs (luminance per region, extrema)
without pixels. Require `media::Stats` under `media.read` even for the checker. A preview shown in the plugin's page needs no permission
(D78).

### App commands

Classify each descriptor as Query, Edit, Action or Job. Only commands marked Normal can enter the guest offer. Resolve
arguments and all indirect reads and writes per invocation, including substituted asset values. Keep raw export,
preferences, plugin admin, collaboration controls, library publishing and script evaluation in the host. Regenerate
and check the live ID census for desktop and web before publishing the offer. Unknown IDs stay closed. The following
20 IDs are the first exposure review. Paths are under `crates/engine/src/cmd/`.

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

Use `select.area` as a typed query over the same geometry helper because its native handler can change selection.
Keep `layout.suggest` read-only too. Its native handler can wrap layers, update sizing and change selection.
The [source check](../needs/figma-ops.md#authoring-failures-at-the-native-boundary) also covers grid track
indices, nearest-variant substitution and unoffered prototype operations. Check those before binding commands.
Treat `instance.swapAt` (`component.rs:258`) as an editor action backed by the same swap mutator. A plugin targets a
previously resolved instance and expected definition. Keep version restore and branch merge in native UI. Opening a
document, receiving remote updates and previewing branches run no plugin code; the Opened event arrives at the first
admitted demand of the session (D24, X-011).

### Checked design operations

D135 extends the initial review with generated `app.figcraft.*@1` imports. Use the
[SDK app bindings](../sdk.md#75-app-commands). All reads are paged in the captured projection.
An edit names exact targets and their expected generations in one document. Check snapshot,
selection when used, field revisions, locks, dependencies and the final resolved draft. A list
costs one step, including the full encoded payload in the draft byte limit. An unavailable
required field, unsupported variant or stale last row rejects the entire list. Native identifiers
below locate source seams. None of their permissive argument parsers become guest APIs.

| Generated operation | Inputs and observable result |
|---|---|
| `select.layersAt` Query | View, page point and captured epoch. Return selectable hits in front-to-back order with deepest eligible descendant before its enclosing frame. Respect masks, clipping, locks and withheld ancestors. Use `tx.select` separately. |
| `layout.suggest` Query | Ordered siblings and parent slot. Return a candidate wrap rectangle, child order, frame and child sizing rules, measured dependency stamp and proposed placement. No mutation, dirty bit, selection change or undo. |
| `layout.apply` Edit | Existing frame or captured sibling wrap candidate, expected parent order, frame rules and keyed child rules. Return the frame target, including a draft handle on creation. Recompute dependent text and layout. Refuse an unstable solve or missing font. |
| `layout.setTrack` Edit | Frame, grid revision, axis, stable track key and finite positive fixed extent. Compare the ordered track list before converting to a native index. |
| `paint.solids` Edit | List of shape, expected stack revision, append or replace a named unlinked solid occurrence, tagged colour and opacity. Preserve all other paints. No implicit unlinking, editing a source style, text override or gradient replacement. |
| `image.place` Edit | Ordered list of picked stills paired to distinct shape targets. Append an image fill or replace a keyed existing image with its framing intact. Return the ordered target and fill keys. |
| `style.apply` Edit | List of layer, expected prior link or absence, fill, stroke, text or effect role and compatible style definition. Show any displaced direct styling. Reject hidden changes to character overrides and protected uses. Radius remains a separate lint finding. |
| `variable.bind` Edit | Typed pairs of variable and target. Permit colour → keyed gradient stop, number → layout gap, string → plain characters, Boolean → visibility. Verify stack, stop and run revisions and reject loss of styling. `variable.setMode` takes a collection and either a member mode or `Inherit` to remove the override. |
| `instance.swap` Edit | Instance, expected definition, new definition or set with full axis tuple, and a one-to-one override map. Return the resolved definition. Apply the same exact lookup in `instance.setProperties`. |
| `proto.read` Query | Page and revision. Return keyed flows with start, name and description, ordered source interactions with triggers and ordered actions, and the graph revision. Withheld or unknown branches make that scope incomplete. |
| `proto.patch` Edit | Expected graph revision and ordered changes. Add a flow with a fresh key, update a named flow, replace the complete interactions of explicit sources, or clear a fully authorized page. Return created flow keys. An empty interaction list removes edges only. |
| `proto.preview` Action | Fresh foreground action, view, flow key and committed graph revision. Start a private inline player and return admission status only. Stop on navigation out of preview, invalidation, revocation or close. |

**Layout.** Expose the same rules on the frame projection and edit. A frame has clipping,
horizontal or vertical flow, wrap, finite gap and four insets. Child rules name participation
(flow or absolute), per-axis fixed extent, content size or fill, and optional finite ordered
minimum and maximum. On a free axis expose start, end, fixed opposing insets or proportional
constraints with the original parent extent and offsets. Refuse a zero proportional reference
or circular content and fill dependency. Preserve omitted fields. Grid spans, reserved holes,
baseline rules and border participation stay outside this write. Never call the mutating
suggestion handler to answer the query.

**Image placement (D139).** Require the target, expected stack generation, single brokered
`FileRef`, source stamp and either `Append(Fit)`, `Append(Fill)` or `ReplaceKeepCrop(fill_key)`.
Project the expected paint and framing under document read scope. On replace keep the same
occurrence, opacity, layer position, mode and normalized source-to-object mapping after applying
orientation. Refuse unsupported modes, invalid crops, hidden or linked paint dependencies and
unrepresentable mappings. Leave all neighboring fills untouched. Resolve and decode each source
into managed staging under its own file grant, with size, profile, memory and undo checks. Charge
references and metadata to the draft. Validate the last target and all stamps again before one
commit. On failure discard new assets. Save native image members with their references and
profiles, never picker authority. This binding does not accept raw paths, encoded bytes or URLs.

**Components.** Project the set revision, axes, value keys, each sibling's complete tuple
and the overridden property keys by nested occurrence. Match by identity and exact equality,
independent of display order. Refuse zero or multiple matches, type changes, collisions,
omitted overrides, ambiguous child correspondence or cycles. Revalidate the definition and
each mapped occurrence after resolving the full draft. A literal text override outside the
axes stays a text edit. Creating sets, fixing duplicate tuples, mode-driven variant switching
and updating a foreign master stay unavailable. The point-based editor swap may filter
overrides, so reuse only its validated mutation after these checks.

**Prototype.** Persist stable flow, interaction and action keys through native save, branch
and recovery. A start must be a distinct top-level frame on that page. Moving it preserves
flow identity. Hotspots have one list per trigger. Offer click, drag and elapsed milliseconds
from frame entry. Execute in order from a closed vocabulary. Permit setting or toggling a
Boolean, adding a finite number to a numeric value, changing a page collection mode, testing
a Boolean with two lists of actions, and terminal navigation to an admitted frame or Back.
Use current effective mode for value changes. Permit one conditional level. Validate **both**
branches, reject trailing actions after navigation and refuse unknown actions even on a branch
that would not run. Preserve unsupported edges outside the replaced sources. Refuse replacing
opaque content. Clear requires complete page visibility and explicit review of the removed set.
Navigation loops between frames are legal. Never recursively execute the destination on entry.

Keep the player on an immutable snapshot. Start each preview with design values, empty history
and a fresh visit ID. Evaluate one trigger privately against its captured visit, including prior
assignments in that list. Commit player state together or discard on invalid arithmetic, empty
Back stack or stale visit. Push only forward navigation onto history. Retire timers on exit,
check elapsed time on the host clock and admit only positive delays. Charge state, event work and
history to `player.preview` in [limits](../limits.md). Stop at exhaustion. No remote fetch, external URL, nested
widget call, file action or playback write to document, selection, history, journal or export.
This subset cannot record deterministic movies or simulate device, media or overlay behavior.

## 4. Evaluation integration

### Resolve the scene before planning

1. Capture the committed document, branch, mode selection and render options. Resolve instances and style and
   variable aliases with the same dependency graph as built-ins. Report unresolved aliases in handoff and review.
2. Apply motion sampling and geometry-generating or geometry-changing Processor output before the dependent
   measurement. Units and extent are local design pixels. Geometry that depends on final layout runs in the
   appearance stage with fixed bounds. Reject cycles between measurement and visual output.
3. Run `layout_page` and nested frames and grids. Approved layout candidates run on a separate draft. Resolve text
   with the same font snapshot and modes as render. A mode change invalidates affected instances, text metrics,
   chart labels, thumbnails and final render keys even when selection is unchanged.
4. Take the render snapshot. Resolve fills, paint masks and backdrop requirements per node. Plan raster effects
   before allocation, with explicit halo, mask and clip. Use the same snapshot for viewport, export and worker
   thumbnails. Output keeps the requested grid (D12).

`VectorNetwork` stores vertices, segments and regions (`crates/doc/src/vector.rs:220`). Use a typed network projection
for junctions and winding. The `path segments` layout (D22) carries flattened contours for comparison, previews and
generated vectors. A change to an existing network carries the source network identities and validates region
connectivity; SVG path round trips can lose shared junctions. `vector.effect` output is at most `vector.segments`
(1,000,000 segments; declarable to 16,000,000); instanced output does not count copies.

The raster boundary converts the native premultiplied output once to `Layout::Rgba32f` with extent, origin, profile,
scale and alpha explicit. Documents are RGB; an entry that accepts only another layout is refused with the reason and
an offer to convert (D93). PDF keeps RGB and CMYK print intent apart in the writer. A shader uses the kit's device
and declared inputs; a browser without the device reports the binding as unavailable. Native stays desktop-only.
Derived cache keys carry package digest, entry, parameters, image and profile identity, scene and mode revision, time
and region, plus transform and effect margin where depth or background glass reuse would otherwise be wrong
(`crates/render/src/glass.rs:584,592`). Keep partially covered bands out of full-surface caches.

### Providers

Asset, checker, data and I/O entries run in the session or Job lane with scoped immutable inputs: font and image
handles for libraries, UTF-8 and runs for text, resolved geometry and paint for audits, keyed tables for data, bytes
and media metadata for interchange. Imports and exports the user starts run in the Job lane; probes and thumbnails in
the Provider lane (X-017). A design lint with `live@1` gets `check(Changed { since })` after each committed change in
its watched scope; a whole audit gets `check(Whole)`. Data links to files refresh on the user's Refresh or through a
saved location (D88).

### Widgets and shows (D87, X-033, X-034)

An `element.widget` is a host frame with keyed materialized parts and a placement record (D25). Its state is records
with **one sub-record per author**, merged by author under `shared@1`; it is not event replay. A click on a part calls
the entry once, on the acting editor's machine, and the entry may change only that author's sub-record; the host
validates view, geometry, focus order and changed child layers together and commits one small edit. Peers apply the
host-authored edit with zero entry calls. An admitted render reads the merged records and must count both editors.
Authors are document-local keys assigned by the host. The entry never sees account identities.

Follow [D134](../persistence.md#shared-widget-recovery). For FG092 declare `PublicChoice` and a fixed
option list. Materialize the host count and its accessible text from live records after each merge
and conditional undo. A stale custom graph is labelled separately and cannot be exported as current.
Test the [two offline pictures](../needs/figma-ops.md#one-vote-each-two-different-pictures) on an
inert peer. The widget needs no general document grant for `mine`. Inserting a placement by command,
editing another layer and subscribing to background events are separate operations.

Anyone who opens the document sees the saved fallback: native shape and text children with an inert semantic
summary. The widget runs only where its package is installed and on, for editors with edit rights; opening runs
nothing (D24). Prototype playback keeps its own ephemeral state. During presentation `show@1` delivers
`ShowEvent::Visit` and `ShowEvent::Reveal` and may admit a pointer tool. Session timers expire on delete, unbind,
close and grant revocation. A local deadline cannot pause or reset the group's clock. A private simultaneous
reveal is not offered: per-author records are readable by every editor's host.

The same Element boundary serves connectors, chart marks and prototype fields. A connector binds endpoint handles
and bend intent; the host re-evaluates anchored geometry after layout and remote edits with no entry call, and keeps
a labelled broken-end fallback after deletion. A chart binds stable keyed series to generated marks, keeps its last
validated data snapshot and permits only native label edits with a checked mark mapping (D182).
Guest mark edits are unavailable. A transfer link cannot refresh it (D88, check X9). Prototype fields have an accessible text fallback.

### Output coverage

All sinks go through one dependency check and target-specific mapping. A placement that cannot run follows
[persistence.md §4](../persistence.md#4-fallbacks-by-kind): a saved rendition is used only when it matches the request,
with a warning and a receipt that names the substitution; otherwise the export blocks with the entry's name. An effect
the user hid is an authored bypass. An export is one publication (D76). Require
[guarded recovery](../permissions.md#output) in an existing folder. Only declared `Publish::PerItem`
batches retain independent successes. Both modes return a `Receipt` per file.

| Sink | Seam | Boundary and required check |
|---|---|---|
| Native save, versions, recovery and lazy archive | `crates/format/src/lib.rs:526,583,618,1155`, `crates/engine/src/cmd/file/version.rs:15` | Source records, dependency digests and fallback. Read without enabling any entry. |
| PNG, JPG, WebP, slices, batch ZIP and clipboard PNG | `crates/engine/src/cmd/file/export.rs:78,101,340,413`, `crates/engine/src/cmd/file.rs:393,450` | Preserve scale, region, visibility and profile. Flatten JPG on white in document space before colour conversion. Clipboard owns publication. |
| SVG and clipboard SVG | `crates/engine/src/cmd/file/export.rs:91`, `crates/engine/src/cmd/file.rs:413` | Materialized vector paths and text; report any rasterized or unsupported effect. |
| Frame PDF and design PDF | `crates/engine/src/cmd/file/export.rs:501`, `crates/engine/src/cmd/file.rs:424` | Vector and raster mixture; keep RGB and CMYK print intent distinct. |
| Android Vector Drawable | `crates/engine/src/cmd/file.rs:425` | Convert to sRGB and carry the native exact, best-effort or ignore policy and loss report. |
| Prototype HTML | `crates/engine/src/cmd/file.rs:163,399` | Initial still and declared host interactions; the host runs none of an exporter's web files (D98). Report inert widget controls. |
| MP4, WebM and SMIL | `crates/engine/src/cmd/animation/video.rs:121,138,226`, `crates/engine/src/cmd/animation/smil.rs:47` | Sample the same motion snapshot; check variable frame timing and target loss. Desktop only for video encoders. |
| Motion CSS and developer JSON | `crates/engine/src/cmd/animation.rs:707,747`, `crates/engine/src/cmd/animation/json.rs:14` | Keep hidden tracks in developer JSON where the native writer does. Report motion properties CSS cannot express. |
| FIG, Jam and Penpot | `crates/engine/src/cmd/file/export.rs:149,163,184` | Transform to native target structures with loss report. Materialize keyed layers without entry identity or state. |
| Tokens, Markdown, developer handoff and Uno | `crates/engine/src/cmd/variables_io.rs:19`, `crates/engine/src/cmd/file.rs:170`, `crates/engine/src/dev/asset_handoff.rs:185`, `crates/engine/src/dev/uno_export.rs:126` | Keyed tokens, layout, assets or text. Export only the scoped model; generated code is a file artifact. |
| Web download and plugin exporter | `apps/figcraft-web/src/web.rs`, `crates/ui-egui/src/services.rs` | Sealed bytes offered to the current request and destination. Drop replies for a closed tab, grant or binding. |

### Browser

Use [dedicated workers](../engine.md#123-browser). Limit wasmi to replay and pure migration.
Keep the shell independent of worker availability. Prove preservation and replacement before
removing legacy execution. Store verified packages locally by partition. If quota denies installation,
show the failure and keep inspection inert. No temporary execution without durable authority. Plugin memory counts against `memory.pool.web` (1 GiB). The web offer drops
`inference@1` and `asset.model`, and `io.codec` covers still images only, because native video encoders are
target-specific (`crates/engine/src/cmd/animation.rs:714`).

## 5. UI integration

| Surface | Decision and host owner |
|---|---|
| Panel | Reuse the existing Plugins tab mount. Keep a stable dock key per entry, and use the shared placeholder when missing (`crates/ui-egui/src/dialogs/plugins_ui.rs:339,380`). A panel's staged preview lives until commit, cancel or a document change (D78). |
| Designer pages | The `dialog` slot. An effect row's Edit opens the entry's `ui.page` with `cx.open_page(page, Bind::Placement(id))`; a command opens its page with `Bind::Draft(draft.id())` as its last act (D102). The page shows `ui.preview(&Preview { source, overrides, region, scale })` and the canvas the same pending state; OK commits once. |
| Inspection | Append a named component, variable or accessibility summary. Keep Inspect navigation and native section chrome (`crates/ui-egui/src/panels/right.rs:50,68,162,326`, `crates/ui-egui/src/panels/right/inspect.rs:9,218`). |
| Assets and sources | Local `asset.source` results in a Sources section of the Assets tab and in the Icons tab; library administration and branch controls stay native (`panels/assets_panel.rs`, `panels/icons_panel.rs`). |
| Commands | Project one kit registration to menus, actions palette, right-click actions and shortcuts. Keep eligibility and input origin consistent (`crates/ui-egui/src/menus.rs:474`, `crates/ui-egui/src/menus/palette.rs:37,207`, `crates/ui-egui/src/a11y.rs:235,523`). |
| Canvas | Map screen points through `to_page` and then to node-local coordinates. Keep hit regions in the visible page clip (`crates/ui-egui/src/canvas.rs:506,511`). `ui.overlay` draws passive marks with host tooltips (X-043); editable points are tool handles (X-103). |
| Tools | Use the bottom toolbar and native capture rules; give drag tools a keyboard action (`crates/ui-egui/src/toolbar.rs:215,302,666`). `PointerEvent::Hover` comes from the existing `PointerKind::Hover` (`crates/engine/src/canvas/tools.rs:256`) and never opens a transaction; hits carry `Hit { part }`; `PointerEvent::Tick` at `tool.ticks` (60 Hz) while the pointer rests (D81). |
| Snap | The host asks a provider for candidates when the view region or page revision changes, never per pointer move, at most `snap.items` (4,096) per query, and hit-tests each sample itself (`crates/ui-egui/src/canvas/guides.rs:336`). |
| Widget | Draw anchored controls above validated materialized layers. Keep focus on the same part key across layout; cancel on role, page, show or binding change. |
| Motion and badges | Motion rows through `ui.lane` with the existing virtualization and time scale (`crates/ui-egui/src/motion/timeline.rs:171,226`); layer badges through `ui.decorations`, at most `ui.badges.shown` (2) per layer (`crates/ui-egui/src/panels/layers.rs:1412`). |

For a component swap, freeze the target, ancestry, source revision and overrides before showing the ghost. Use the
native insertion and hit-test rules on the committed scene. Give every preview a revision of its own. If IME preedit
or a Motion gesture already owns the canvas, refuse the new capture. Release any owned capture on revocation, hand
focus back to the native invoker and discard late artwork. AccessKit, keyboard and pointer all dispatch the same
semantic intent. See the [UI contract](../ui.md) and
[slot audit](../research/ui-audit.md#figcraft--plugins-figcraftcratesui-eguisrc).

## 6. Persistence

Placements live in a typed extension section of the native document keyed by document-local owner node and stable
placement identity, in the shared record codec ([persistence.md](../persistence.md)). A record separates mergeable
parameter values from opaque entry state replaced whole (D25); a widget's state is per-author sub-records (D87).
Placement data is counted against `placement.records` (16,384 per document); blobs live as archive members in the
document's managed store, at most `data.document` (1 GiB per package per document) (D59). Fallback geometry is
ordinary native nodes or bounded image members so ordinary scene code can draw it. Installation, grants, private
settings and live view state live in the profile; package stores in `Scope::User` (D65).

Today `Node::plugin_data` and the document `PluginStore` keep their recognized string maps
(`crates/doc/src/node.rs:609`, `crates/doc/src/plugin_store.rs:43,49`). Typed serialization through
`crates/format/src/lib.rs:526,532,583` gives unknown fields no general round trip; test unknown record bytes
explicitly. Legacy widget artwork plus metadata opens as inert content, keeping its source anchor and ordinary child
nodes through copy and reopen. A new package starts a new placement unless the user asks for a supported conversion.
Legacy tags never grant permission or activate anything.

Bump the native envelope to v2 for plugin-bearing flat and archive documents, with the v1 writer for documents that
need no record anywhere in the retained archive. Gate the root even if the only record
is in a branch, base, retained version or its assets. A failed branch decode must preserve the
whole branch closure or block editable rewrite. Test [the mixed archive](../research/persistence-review.md#reader-examples).
Older readers fail before a destructive save, or open a rendition without an edit path. Test flat and
lazy ZIP readers at the consuming pin. Save recovery, versions, branch copies and templates through the same version
check. Copying allocates new identities, remaps owners and fallbacks and drops timers. Package upgrades run pure
migration on a draft and keep the original bytes on error.

`Entry::PluginData` (`crates/collab/src/change.rs:274,277`) already syncs one key at a time. It becomes a placement
change. Recheck the [complete candidate](../persistence.md#undo-and-shared-history) after merging
independent keys. Keep opaque values whole and surface displaced intent on conflict. Widget
sub-records merge by author. A committed widget edit carries its materialization, record revision and intent
identity. Retries deduplicate and changed keys apply in authoritative order. Require verified authorship
and expected write IDs for the whole inverse or redo. Value equality after reconnect is insufficient.
Reject a contested group intact, even if an individual target could be reverted. Branch merge includes owner and placement records with the normal
structural diff. Peers on older protocols get a native fallback view only where the negotiated mode keeps opaque
records; writes that would drop them need a current client. Neither branch switch nor join runs an entry.

For the [offline cases](../needs/figma-ops.md#disconnection-and-transfer) extend the local journal
beyond the client's pending batches. Persist the last acknowledged sequence plus outstanding intents
and their conditional inverses. Show pending, accepted, rejected or uncertain on the affected edit
in native history. On session replacement retain recoverable local work separately. Never silently
resubmit under the new identity. A guest cannot inspect account, branch or device-wide sync history.

## 7. Required changes

Sizes estimate handwritten code: S under 200, M under 800, L under 2,500 and XL 2,500 lines or more. Order each group
by dependency. The kit owns the shared runtime, Job units, package identity, generation checks, drivers and test
harness.

### 7.1 Once in craft-libs

1. **L · `format`, `document-bundle`, `figcraft-format`, `doc`.** The generic record codec and header inspection,
   with blobs as archive members. Test v1 and v2 round trip, unknown bytes, old-reader save refusal and lazy member
   references.
2. **M · `ui-contract`, `menu`, `keymap`.** Owned catalogue descriptors, exposure flags and origin routing. Test
   duplicate IDs, disabled dispatch and synthetic consent refusal.
3. **L · `behavior`, `ui-panels`, `ui-patterns`, `ui-canvas`.** Stable panel keys, generation-scoped actions and
   restore and focus hooks. Test missing and floating layouts, one activation across repeat passes and zero entry
   dispatch on unchanged repaint.
4. **M · `time`, `frame`, `texture`, `atomic`.** Parameter keyframe and surface conversion checks and staged
   publication primitives. Test coordinate and colour round trips and cancelled multi-file publication.
5. **S · `craft-geom`.** The `path segments` conversion shared with VectorCraft
   ([vectorcraft.md §7.1](vectorcraft.md#71-once-in-craft-libs), C1).

### 7.2 In FigCraft

1. **M · `Cargo.toml`, `crates/plugin-adapter`, desktop and web entry points.** Instantiate the kit store and publish
   both offer files. Test install-off, compatible and incompatible entries, grant changes across relaunch, data-only
   assets in native pickers, `.craftlicence` import (D68) and saved locations (D64).
2. **L · `crates/format/src/lib.rs`, `crates/doc/src/lib.rs`, file, version and branch writers.** Native records,
   blobs and fallback mapping, keeping IDs through save and recovery. Test uninstall, edit ordinary content, save,
   reinstall and compare opaque bytes and fallback.
3. **L · `crates/render`, `crates/layout`, `crates/doc/src/anim/motion`.** Plan and evaluate L1 render stages with
   the kit; unify viewport and offscreen results; `cx.pixels` and `cx.stats` over `render_part`. Test cropped against
   whole effects across tile boundaries, early output rejection, time shifts, order under masks, a profile change and
   an isolated frame over glass.
4. **L · `crates/engine/src/cmd/file`, animation writers, developer handoff and CLI export.** Fold every output route
   into dependency preflight, the rendition rule and one publication. Prove cold and warm parity, then revoke after
   preview for every sink and verify final artifacts stay absent or unchanged.
5. **L · `crates/engine/src/cmd.rs`, `session/exec.rs`, `session/undo.rs`, control and CLI MCP.** Publish only
   classified operations and one staged transaction mutator with list edits. Test identical menu and headless
   results, failure on the second edit, exact rollback including selection and peer event history, and one undo for
   a 3,000-row `tx.set_many`.
6. **L · `cmd/{edit,create,text,styles,component,layout}.rs`, `crates/doc/src/{node,styles,vector}.rs`.** Typed
   scene operations, text, library handles, generated-grid children and trial layout. Test alias cycle, stale swap,
   deleted component, mixed-value edit, a native edit inside a generated table, and copy and paste with remapped IDs.
7. **L · `crates/ui-egui/src/{menus,panels,toolbar,canvas,motion}`, `a11y.rs`.** L2 views, bound pages, status,
   passive overlays, decorations, tools with hover and part hits, Motion lanes, Sources in Assets. Test Escape, text
   composition, keyboard reorder, comparison at two zoom levels and revocation during a drag.
8. **L · `crates/engine/src/{cmd,dev}`, `crates/render/src/images.rs`.** L2 provider and Job projections for local
   assets, imports, text checks, contrast and data, with `live@1` and `inference@1`. Test contrast from host
   statistics, oversized capture rejection, refreshed series after row reorder and a paused Job resuming at its
   cursor.
9. **XL · `crates/doc`, `crates/collab`, `crates/engine/src/sharing`, `crates/ui-egui/src/canvas`.** Chart, connector,
   field and widget placement adoption with per-author records, peer negotiation and guarded undo. Test two editors
   voting at once, a viewer, an absent package, same-key conflicts, copy, deleted-target replies and duplicate intent
   replay.
10. **L · `crates/plugin`, `crates/engine/src/extensions`, `dialogs/plugins_ui.rs`, app startup.** Retire the API 14
    desktop loader, developer directory, legacy callbacks, old permission and HTTP plumbing, browser refusal shim and
    old Plugins manager. Keep authored artwork, safe editor file offers, panel discovery and session timer behaviour
    through kit routes. Test old file browsing, retained fallback, explicit local package install and no legacy
    invocation from CLI, web or presentation.
11. **L · `apps/figcraft-web`, `crates/ui-egui/src/services.rs`.** Bind file picker and download and worker
    invalidation. Prove initial page byte budget and first activation separately. Test store quota refusal, worker
    restart, no blocking paint, and the same selection, render and edit results under replay.

### 7.3 Where the revision 2 seams land

[adapter.md §3.1](../adapter.md#31-helpers) lists the seams revision 2 adds. Seams FigCraft does not need: render
queue (D72), `catalog` (D73), `cad` (D74), raster inputs (D80), temporal reads and simulation (D82, D83), nesting
(D84), audio (D85, D86), the `page` family (D90), external edit (D92).

| Seam | Level | FigCraft module or type | Work |
|---|---|---|---|
| Paged reads and list edits (D57) | L2 | adapter `doc/`; `Session::grouped` (`session/undo.rs:349`) | Projection encoding of layers, styles and variables; `tx.set_many` and typed `style.apply` lists in one grouped checkpoint |
| Job units (D58, D106) | L2 | `crates/engine/src/cmd/animation/video.rs:60,80` job runner | Units commit into one undo group per run; cursor saved per run; Resume in the job view |
| Placement data, blobs and stamps (D59–D61) | L1 | `PluginStore`, `Node::plugin_data`; archive members in `crates/format` | Per-document accounting; image source stamps; stale badge |
| Memory (D62) | L1 | kit pool on desktop; `memory.pool.web` (1 GiB) in `apps/figcraft-web` | Declared memory counted against the pool |
| Picked files and saved locations (D63, D64) | L2 | `variables_io.rs`, `file/load.rs`; web byte pick `web.rs:591` | Broker handles read by range; data links store location names |
| Scoped store (D65) | L2 | app profile; browser origin storage | Sizes, prompts and Clear in the Plugins window |
| Inference (D66) | L1 nodes, L2 Session | `crates/render` CPU executors; `cmd/text.rs:669` | `asset.model` and `.craftmodel`; desktop offer only |
| Licences (D68) | L0 | Plugins window of 7.2 item 1 | `.craftlicence` import and display |
| Expressions and motion (D70, D71) | L1 | `crates/doc/src/anim/motion/track.rs:95`; `cmd/animation.rs:21` | `ExpressionPlan` with diagnostics; motion keys as the family's `Key` |
| Plans and publication (D75, D76) | L2 | `cmd/file/export.rs`, `dev/asset_handoff.rs` | One publication per export; receipts per file |
| Large pixels (D77) | L2 | `crates/render/src/images.rs` | `cx.raster_writer(size, layout)` tiles become an image member |
| Bound pages and host preview (D78, D102) | L2 | `dialogs/plugins_ui.rs`, effect row Edit in `panels/right.rs` | Pair page and canvas state; render `PreviewSource::{Placement, Entry, Plan}` |
| Evaluated pixels and statistics (D79) | L2 | `render_part` (`crates/render/src/lib.rs:170`) | Isolated frame and group renders at a scale; contrast statistics |
| Tools (D81) | L2 | `crates/engine/src/canvas/tools.rs:251` `PointerKind` | Hover and ticks to plugin tools; part hits from the vector network |
| Widgets and shows (D87) | L3 | `crates/engine/src/extensions/widgets.rs:298,765`; `crates/collab/src/change.rs:274` | Per-author sub-records replace the JSON state blob; host-authored edits replicate; `ShowEvent` in presentation |
| Data links (D88) | L2 | `variables_io.rs:35`; chart bindings in `cmd/create.rs:60` | Refresh on Refresh or through a saved location; none through transfer |
| Fonts (D91) | L2 | `crates/text` font snapshot | `cx.fonts()` matching, metrics and outlines; package fonts for the session |
| Colour layouts (D93) | L1 | raster boundary in `crates/render` | `Rgba32f` only; refusal with an offer to convert |
| Macros (D94) | L0 | `menus/palette.rs:37` | Typed stops and conditions |
| Small operations (D98) | L1 to L3 | `node.rs:563` transitions; generated grids in `cmd/create.rs`; user buttons in `menus.rs` | Transition progress rule; native child edits by slot; new-document destination |
| `FilePreview` (D104) | L2 | `assets_panel.rs:651` | One trait for Assets and import |
| Offers (D95, D105) | L1 | adapter | Desktop and web offer files from the typed builder |

## 8. Coverage

Use the [311 operations](../needs/figma-ops.md) and [100 individual checks](../needs/checks/figcraft-workflows.md)
to challenge the revision 2 estimates below. The levels describe intended delivery. In particular, FG019 and
FG027 require exact overrides, FG049 has a local player subset, FG079 lacks a replay trace, FG090 lacks a group clock
and FG092 still needs the merged fallback proof. Use the [operation recount](../needs/checks/design-contract.md)
including the pass 20 limits on paragraph edits.

### 8.1 Reference plugins

Levels are the first adapter level that can reproduce the sampled workflow. "With loss" names what is missing.
Network is refused in the core (D67); each row that names `network` gives its offline result. API columns use
**common** (common model), **family** and **app** (app commands). Rights: R `document.read`, P `document.propose`, E
`document.edit`, M `media.read`, F `files`, B `background`. Graph, shader, kernel and native describe compute passes.
A dash is data or session logic. All example outputs are new implementations.

| Sample | Kinds | Compute by part | Document API | Rights and offline behaviour | Result |
|---|---|---|---|---|---|
| FG001 Iconify | `asset.source`, `command` | — | family vector | F + E · local packs | L2 with loss · no live catalogue |
| FG002 Unsplash | `asset.source`, `command` | graph resize | family image | network · picked photos offline | Blocked · live search and delivery |
| FG003 Content Reel | `asset.source`, `command`, `ui.panel` | — | family text, image, vector | F + R + E · local collections | L2 with loss · no team collections |
| FG008 SPELLL | `text.checker`, `asset.dictionary` | kernel dictionary scan | family text | R + P | L2 |
| FG013 Similayer | `command` | — | common | R + E · `common::SetSelection` | L2 |
| FG014 Rename It | `command` | — | common, `tx.set_many` | R + E | L2 · one undo for ordered names |
| FG015 Design Lint | `doc.checker` with `live@1`, `ui.overlay` | kernel predicates | common and `style.apply` | R + P | L2 partial, staged style fixes only |
| FG016 Find and Replace Colors | `command`, `ui.panel` | — | `paint.solids` | R + E | L2 partial, inline solids only |
| FG019 Design System Organizer | `command`, `ui.panel`, `doc.checker` | — | app | R + P + E | L2 |
| FG021 Tokens Studio | `data.connector`, `command`, `ui.panel` | kernel alias validation | app | R + E + F · local token JSON | L2 with loss · no repository sync |
| FG022 Styles to Variables | `command` | — | app | R + E | L2 |
| FG024 variables2css | `io.exporter` | — | app | R + F | L2 |
| FG027 Master | `command` | — | app | R + E | L2 |
| FG031 Google Sheets Sync | `data.connector`, `job`, `command` | kernel table parse | family table + app | F + R + E · CSV offline | L2 with loss · no live sync |
| FG032 data.to.design | `data.connector`, `command` | — | family table + app | F + R + E · local rows | L2 with loss · no source refresh |
| FG034 Table Creator | `element.object`, `ui.inspector` | graph layout | family table, vector + app; native grid children (D98) | R + E | L3 partial, no table structure edits |
| FG038 Chart | `element.chart`, `data.connector`, `ui.inspector` | host-bound rendition | family table, vector | R + E + F | L3 with loss for insertion and guest mark edits |
| FG042 Autoflow | `element.object`, `tool.pointer` | kernel route · graph geometry | family vector | R + E | L3 |
| FG045 Mermaid in Figma | `io.importer`, `command` | kernel diagram layout | family vector | F + E | L2 |
| FG047 ProtoPie | `io.exporter`, `job` | — | app | R + F · static bundles | L2 with loss · foreign interaction semantics |
| FG049 Prototyper | `command` | — | app | R + E, explicit preview | L2 partial, local flow subset |
| FG051 html.to.design | `io.importer` | kernel parse | family text, vector + app | F + E · picked capture | L2 with loss · no live capture |
| FG052 Figma to Code | `io.exporter`, `job` | — | common + app | R + F | L2 · code artifact and loss report |
| FG053 Anima | `io.exporter`, `job` | — | common + app | R + F · local bundle | L2 with loss · no publishing service |
| FG054 Builder.io | `io.exporter`, `job` | — | common + app | R + F · static local equivalent | L2 with loss · no hosted conversion |
| FG055 Zeplin | `io.exporter`, `ui.panel` | — | app | R + F · local assets and specs | L2 with loss · no remote review |
| FG058 Figma Exporter | `io.exporter`, `job` | `cx.pixels` per frame and scale | family image + app | R + M + F | L2 |
| FG060 pdf.to.design | `io.importer` | kernel parse · graph raster fallback | family vector, text | F + E | L2 · loss report |
| FG068 Brandfetch | `asset.source`, `command` | — | family vector | F + E · local logos | L2 with loss · no brand directory |
| FG072 Remove BG | `job`, `command`, `asset.model` | `cx.services().infer` in a Job and reviewed mask | family image | R + M + E · local model | L2 with loss · not the vendor's service or model |
| FG073 Artboard Mockups | `asset.source`, `raster.effect`, `io.exporter` | graph warp · shader effect | family image, motion | R + M + F · local mock-ups | L2 with loss · no hosted catalogue |
| FG075 Figmotion | `command`, `ui.lane`, `motion.modifier` | kernel ease | family motion | R + E | L2 |
| FG076 LottieFiles | `io.importer`, `io.exporter`, `io.preview` | kernel encode and decode | family motion, vector | R + E + F · local subset | L2 with loss · Lottie semantics, no cloud library |
| FG079 Export to GIF/Video | `io.codec`, `io.exporter`, `job` | graph render · kernel codec | family motion + app | R + M + F | Partial, desktop video lacks prototype trace |
| FG080 Stark | `doc.checker`, `ui.overlay`, `color.transform` | graph simulation · `cx.stats` contrast | common + app | R + P + M | L2 partial, missing semantic annotations |
| FG085 Include by eBay | `doc.checker`, `command`, `ui.overlay` | kernel checks | common | R + P + E | L2 |
| FG088 Text Resizer | `doc.checker`, `ui.overlay` | graph layout trial | family text + app | R + P | L2 |
| FG090 FigJenda | `element.widget`, `hook.timer` | — | common | Own record, `background` for unattended timer | L3 partial, no shared clock |
| FG091 Rock Paper Scissors | `element.widget` with `shared@1` | — | common | Own record | Blocked · private simultaneous reveal |
| FG092 lil poll | `element.widget` with `shared@1` | Native tally | common | Own record | L3 public single choice |

The brief also asks for text Find and Replace and an AI layout assistant; they add no inventory rows. Find and
Replace is `command` and `ui.panel` at L2 with R + E and range-safe list edits. The assistant is `job`,
`asset.model`, `ui.panel` and a reviewed `command` at L2, desktop only: an `inference@1` service call reads a scoped
layout and proposes a draft (R + P, E on accept). A hosted assistant needs network and is blocked (D67).

### 8.2 The checked rows

The counts below cover the 17 Figma rows (T19–T35) of [needs/vector-fig.md](../needs/vector-fig.md) §3 as retested
in [needs/checks/vector-fig.md](../needs/checks/vector-fig.md) §4. The Illustrator rows are counted in
[vectorcraft.md](vectorcraft.md). The earlier grouped table is withdrawn. Pass 09 supplies individual
proposed checks for all 100 inventory tasks.

| | Buildable | With a stated loss | Blocked |
|---|---:|---:|---:|
| After the check | 1 | 10 | 6 |
| After revision 2 | 5 | 6 | 6 |
| Pass 10 | 1 | 10 | 6 |

| T | Product | Check → revision 2 → pass 10 where changed | Current route | Loss that remains |
|---|---|---|---|---|
| T19 | Iconify | L → L | D95 local `asset.source`, D57 paging | No live catalogue or drag-time fetch (D67) |
| T20 | Unsplash | X → X | | Live search and delivery need network (D67) |
| T21 | Content Reel | L → L | | Private team collections need the account backend |
| T22 | Autoflow | B → B | §4 host anchors follow two endpoints after layout. Custom obstacle routing on every peer is outside this case | |
| T23 | Tokens Studio | L → L | D57 list edits, D98 token links | A pull connector does not push a repository commit |
| T24 | Stark | L → B → L | `media::Stats` for contrast, separate simulation | No complete focus order, landmark or alt annotation workflow |
| T25 | Design Lint | L → B → L | D135 lists link compatible styles | No radius style role. Independent fixes can exceed the reviewed union budget |
| T26 | Rename and replace | L → B → L | `tx.set_many` for names and D135 inline solids | No replace across all gradients, overrides and linked uses |
| T27 | Visual Copilot | X → X | | The hosted mapping and conversion service (D67) |
| T28 | LottieFiles | L → L | D76 | No mapping for interactive prototype state; no hosted upload |
| T29 | Chart | L → L | D88 local file refresh on a bound chart | D182 leaves insertion and keyed mark edits with the host. Remote refresh needs network |
| T30 | Table Creator | L → B → L | D98 native child edits by slot | Missing table constructor, structural row and column edits and cell spans |
| T31 | Remove BG | X → X | | The named service; a local model through D66 is a different product, and none is qualified |
| T32 | Lokalise | X → X | | Account projects and contextual screenshots need network |
| T33 | lil poll | L → L | D134 public single choice | Editors without the package see results only. No private reveal or shared close barrier |
| T34 | Artboard Studio | X → X | | The signed-in library needs network |
| T35 | Magician | X → X | | Hosted generators; no qualified local model |

Every verdict is on paper. No model has been run against `craft-nn-1`, and no widget merge has been tested.

### 8.3 Recommended inventory additions

From [needs/GAPS.md §6](../needs/GAPS.md#6-inventory-additions).

| Product | Why |
|---|---|
| Lokalise | Localisation round trip; Blocked until the network phase |
| An AI design assistant | `inference@1` on desktop with a stated model loss |
| A codegen plugin | Code as a file artifact from `io.exporter` |
| A text review plugin | `text.checker` with a local dictionary or model |
| Locofy | Hosted conversion; Blocked until the network phase |
| A perspective mock-up tool | `cx.pixels` of a frame into a warp; a live link to another frame is a snapshot |

Flags: FG006 and FG072 are unverified; FG091 and FG092 overlap native voting.

## 9. First work packages

Ordered. Each closes with the proof named. EffectCraft's adapter comes first in the suite; FigCraft reuses its
`raster.effect` driver, `ParamBridge`, `Guarded` sinks and publication journal, the bound-page and `Preview`
machinery, Job units, the conformance suite, and the `lumen-glow` package. The `path segments` conversion is
VectorCraft's C1.

| # | Package | Closing proof |
|---|---|---|
| 1 | 7.1 items 1–3, 7.2 items 1–2: codec, adapter crate, offers, L0 assets | Offer snapshots per target; v1 and v2 round trip with unknown bytes; a code-free package appears in native pickers |
| 2 | 7.2 item 3 with `lumen-glow` as a layer effect | Same bytes as in EffectCraft; offscreen bounds and warm cache; browser replay matches |
| 3 | 7.2 items 5–6: Rename It and Similayer (FG013, FG014) | 1,001 names in one `tx.set_many` are one undo step; equal IDs in a second tab stay untouched |
| 4 | 7.2 items 7–8: Design Lint with `live@1` and Stark contrast (FG015, FG080) | Findings follow a committed change in the watched scope; contrast over an image and a blend comes from host statistics |
| 5 | 7.2 item 4: Figma Exporter (FG058) | Isolated frames at 1× and 2× through `cx.pixels` in one publication. Cancel before broker handoff and require an unchanged folder. After handoff [reconcile the set](../permissions.md#output) before retry |
| 6 | 7.2 item 9: lil poll (FG092) | Two editors vote at once and both count; undo one; a viewer without the package sees the fallback and makes no call |
| 7 | 7.2 items 10–11: retire the legacy system; web | No legacy invocation from CLI, web or presentation; old widget files open inert |

## 10. Risks and open questions

- **Canvas latency.** Compare input-to-visible p50, p95 and p99 against native Assets at equal thumbnail count.
- **Layout cycles.** Test fit, hug and grid frames with resized text at every mode. Reject dependent cycles.
- **Renderer coverage.** Compare masked preview, SVG and PDF fallback and animation samples on one fixture.
- **Collaboration ordering.** Test retry, reconnect and conflicted inverse across negotiated protocol versions.
- **Opaque data loss.** Round-trip flat, archive, recovery, branch copy and older reader before enabling save.
- **Browser resources.** Measure initial bytes, cold worker activation, memory against `memory.pool.web` (1 GiB),
  dropped frames and restart.
- **Private reveal.** Per-author records are readable by every editor's host. A private simultaneous reveal needs a
  host secret and a reveal rule. Recommend withholding it, including FG091.
- **Accessibility drift.** Compare desktop and browser keyboard and screen-reader activation after reflow.
