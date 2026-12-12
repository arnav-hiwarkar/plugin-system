# DeckCraft

Revision 2 · 12 December 2026 · Applies D57–D68, D71, D76–D79, D81, D87–D91, D94–D95 and D98–D105.

## 1. Snapshot

This chapter describes proposed plugin support. [Pass 13](../needs/checks/publishing-contract.md#pinned-source-checks) verifies selected paths.
Other paths and estimates below are from the study. The historical snapshot is `720c81d951b5e74f4c3d547334a27fc89d952405`. See the
[study](../../redesign/apps/deckcraft.md), [paired seam study](../../redesign/pair/adapters-office.md#deckcraft)
and [100-case inventory](../../redesign/apps/deckcraft.tsv). Paths use the earlier study's source anchors.

| Area | From study, not verified |
|---|---|
| App and crates | Presentation editor. `crates/engine` handles commands, `model` holds the deck, `format` owns native packaging, `pptx` handles interchange, `render` draws slides and `ui-egui` owns editor and show. |
| Pins and web | craft-libs `c7f3ca30aba60683533097983e3a3a18eace6348` with the `craft::ui` facade. egui 0.37.0 at `07c20531f89717e461c0f387dd1f9649553f9321`. `apps/deckcraft-web/src/presenter.rs` contains the popup path. |
| Model and format | `Presentation`, `Slide`, `Shape`, grouped geometry, masters and layouts in `crates/model/src/lib.rs`. Native bundles isolate chart parts in `crates/format/src/chart_parts.rs`. The study gives no numeric native format version. |
| Commands and undo | `crates/engine/src/cmd.rs::{command_specs,find_command}` describes a static registry. Its count is unavailable. `Session::execute` and `Session::edit` own guards, journal, undo, group refit, connector routing and selection. |
| Layout and render | Owner transforms and inherited masters/layouts resolve to slide geometry. `crates/render/src/slide.rs::render_slide` draws slides. Show code advances builds and media. `presenter.rs::Snapshot` carries notes and image deltas. |
| Legacy code | The study found no local Craft guest loader. Imported add-in tags and retained package parts are file data. |

Carry the [adapter](../adapter.md), [engine](../engine.md), [kind drivers](../kinds.md) and [UI](../ui.md) into
a new `crates/plugin-adapter`. Keep guest transport and view lifetimes in the kit. The
[EffectCraft audit](../research/effectcraft-audit.md) shows the cost of multiple projections and raw command
policies. DeckCraft needs one guarded editing path and one public-frame evaluator.

## 2. Kinds hosted and slots

All named built-in seams in this table are from study, not verified. New slots attach at the listed owner.
Level follows [spine §13](../00-spine.md#13-adapter-levels).
The tables define `offers/deckcraft.desktop.json`. `offers/deckcraft.web.json` starts at L0 with
`asset.palette`, `asset.gradient`, `asset.theme`, `asset.keymap` and `asset.locale` in the same slots.
The web offer has no extensions or code entries.
The generated offers use `@1.0` for the kinds and extensions below.

| Kind | Slot | Built-in seam | Level | Grade and reason |
|---|---|---|---|---|
| `asset.preset` | Shape/chart presets | `cmd/insert/chart.rs` | L0 | M · inherited properties |
| `asset.palette` | Theme color list | `model/src/lib.rs` | L0 | M · theme remap |
| `asset.gradient` | Shape fill presets | `model/src/lib.rs::Shape` | L0 | S · bounded paint |
| `asset.template` | New deck and slide reuse | `engine/src/cmd/reuse.rs` | L0 | M · remap dependency closure |
| `asset.theme` | Editor appearance | `ui-egui/src/app.rs::AppShell` | L0 | S · native tokens |
| `asset.workspace` | Editor panes | `ui-egui/src/panels.rs` | L0 | M · persistent task pane keys |
| `asset.keymap` | Ribbon shortcuts | `ui-egui/src/menus.rs` | L0 | M · scoped chords |
| `asset.shader` | Preset transition for L1 | `ui-egui/src/show/ui.rs::prepare` | L0 | M · runtime-specific support |
| `asset.dictionary` | Proofing language | `model/src/lib.rs::Shape` | L0 | M · rich-text runs |
| `asset.snippet` | Slide and graphic library | `engine/src/cmd/reuse.rs::reuse` | L0 | M · references at insert |
| `asset.macro` | Ribbon recipe actions | `engine/src/cmd.rs::find_command` | L0 | M · validation at L2 |
| `asset.model` | Local drafting/translation | `ui-egui/src/panels.rs` | L0 | M · bounded admission |
| `asset.font` | Font resources for the current session | `render/src/slide.rs::render_slide` text layout | L0 | M · font resolution and fallback |
| `asset.locale` | Localized entry views | `ui-egui/src/app.rs` | L0 | S · locale |
| `raster.effect` | Shape image effects | `render/src/slide.rs::render_slide` | L1 | L · show and export fidelity |
| `raster.transition` | Slide transition choices | `ui-egui/src/show/ui.rs::advance` | L1 | XL · frame timing and replay |
| `vector.effect` | Shape appearance | `render/src/slide.rs::render_slide` | L1 | L · editable path export |
| `vector.generator` | Generated slide shape | `model/src/lib.rs::Shape` | L1 | M · native geometry fallback |
| `motion.modifier` | Animation build steering | `ui-egui/src/show/ui.rs::prepare` | L1 | L · derived property sampling |
| `text.checker` | Proofing and language review | `model/src/lib.rs::Shape` | L2 | M · run and owner scope |
| `text.completion` | Selected text suggestions | `ui-egui/src/panels.rs` | L2 | M · settle composition |
| `doc.checker` | Brand and accessibility audit | `ui-egui/src/panels/selpane.rs::show` | L2 | L · master inheritance and reading order |
| `geometry.snap` | Guides and Arrange | `ui-egui/src/canvas.rs::show` | L2 | M · nested transforms |
| `cite.source` | Source references and agenda links | `engine/src/cmd/reuse.rs::renumber` | L2 | M · stable slide links |
| `asset.source` | Icon, stock and template task pane | `engine/src/cmd/reuse.rs::reuse_list` | L2 | L · secure library projection |
| `data.connector` | Chart grid source refresh | `engine/src/cmd/insert/chart.rs::chart_data` | L2 | L · stable series and date types |
| `io.importer` | Open and reuse | `pptx/src/lib.rs::import_report` | L2 | L · foreign content fidelity |
| `io.exporter` | Backstage export | `pptx/src/lib.rs::export_as` | L2 | L · staged conversion |
| `io.codec` | Media or snapshot encoding | `render/src/slide.rs::render_slide` | L2 | L · frame and output validation |
| `io.preview` | Template and chart file thumbnails (`FilePreview`) | `engine/src/cmd/reuse.rs::reuse_list` | L2 | M · versioned previews |
| `command` | Ribbon, context and action palette | `ui-egui/src/ribbon/arrange.rs`, `menus.rs::palette_entries` | L2 | L · guarded shared edits |
| `ui.panel` | Editor task pane, private show review and selectable Selection body | `ui-egui/src/panels.rs` | L2 add, L3 replace | L · separate projections |
| `ui.inspector` | Selection and shape properties | `ui-egui/src/panels/selpane.rs::show` | L2 | M · mixed and inherited fields |
| `ui.param` | Options, chart controls and transition timing | `ui-egui/src/dialogs/chart_data.rs::ChartGrid` | L2 | M · typed units and keys |
| `ui.page` | Backstage export/options, bound dialogs and diagram workspace | `ui-egui/src/app.rs` | L2 | M · native chrome |
| `ui.status` | Review and private show cue | `ui-egui/src/presenter.rs::Snapshot` | L2 | M · audience segregation |
| `ui.overlay` | Editor guides and separate private presenter and public audience marks | `ui-egui/src/canvas.rs::show`, `show/frames.rs::ShowFrames` | L2 | XL · show access and composition |
| `ui.lane` | Animation build and selection rows | `ui-egui/src/show/ui.rs::advance` | L2 | L · project editable timing safely |
| `tool.pointer` | Shape positioning in the editor and `show@1` ink in the private presenter toolbar | `ui-egui/src/canvas.rs::show`, `show/ui.rs::advance` | L2 | L · separate edit and show capture |
| `job` | Deck generation and export | `engine/src/cmd/reuse.rs::reuse` | L2 | M · staged outputs |
| `hook.event` | Committed deck changes | `engine/src/lib.rs::Session` | L2 | M · revisioned changes |
| `hook.timer` | Presenter clock and refresh | `ui-egui/src/presenter.rs::Snapshot` | L2 | L · per-show lifecycle |
| `hook.check` | Brand checks at export | `pptx/src/lib.rs::export_as` | L2 | M · target-aware findings |
| `element.object` | Inline equation or live diagram | `model/src/lib.rs::Shape` | L3 | L · source and static fallback |
| `element.field` | Slide slots and dynamic labels | `engine/src/cmd/reuse.rs` | L3 | L · identity across deck copies |
| `element.widget` | Poll, quiz and audience exercise | `ui-egui/src/show/frames.rs::ShowFrames` | L3 | XL · show authority |
| `element.chart` | Editable chart on a slide | `model/src/chart.rs::{Chart,Series,ChartKept}` | L3 | XL · linked series and PPTX parity |

The L2 `asset.source` slot serves local libraries and bundled resources. The animation offer works on authored
builds and sampled values. Kinds and extensions outside these tables are unoffered. Network, local-service
and device brokers are refused in the core. The host replays only typed recipe steps.

### Extension offers

| Extension | Kind and slot | Level |
|---|---|---|
| `anim@1` | `raster.effect` and `motion.modifier` on animated shapes and builds | L1 |
| `inference@1` | `text.completion` and `job` for offline text work | L2 |
| `preview@1` | `command` with a host-bound draft | L2 |
| `batch@1` | `io.importer`, `io.exporter`, `command` and `job` for reuse, deck generation and output | L2 |
| `show@1` | `tool.pointer` in the private presenter toolbar | L2 |
| `baseline@1` | `element.object` and `element.field` in slide text | L3 |
| `shared@1` | `element.widget` with opaque or `public-choice@1` records only under [D134](../persistence.md#shared-widget-recovery) | L3 |
| `show@1` | `element.widget`, `element.object` and `element.chart` in show projections | L3 |

## 3. Document API

Offer **common model**, families `page`, `vector`, `text`, `image`, `table` and `motion`, and selected
**app commands**. See [document API](../document-api.md). A slide, layout, master, notes master and handout
each owns a coordinate tree. Publish ordered child refs, placeholder inheritance, sizes in points, text runs,
fill and lock properties, row/series keys, connectors and derived reading order. Use stable slide IDs.
Page bulk projections with `query.project::<T>()` and lease edit handles with `query.page()`. Keep presenter
notes, comments and hidden content separately scoped. Publish animation nodes with trigger, targets, duration,
ordered build position and sampled properties. The `motion` bridge maps supported native keys through
`tx.keys_set`, `tx.keys_shift`, `tx.keys_scale` and `tx.keys_remove`. Use `tx.apply_fragment` only for a compatible fragment supplied by an admitted source.
The offer lacks a personal build library. Reject unsupported triggers or interpolation before changing the deck.

Typed transactions cover copying slides and master dependencies, shape reorder/transform/style/text edits,
connector creation, icon/placeholders, semantic tags, chart-data edits and trigger changes. Resolve ancestor
transform and lock before preview and again when committing. Settle native text composition before checking the
revision. Apply all changes through the existing guard and include refitted groups and rerouted connectors in the
same edit. Preserve redo and journal on failure. Selection-only results have no document undo. `tx.rows_write`
patches keyed chart data in the `table` family. `table.fork` gives a Job a pinned copy of the allowed range.
The command count requires enumeration on an app checkout. The 20 entries below are exposure priorities.
Names marked as operations are proposed descriptors pending census.

| Priority | Class | Studio operation or study anchor |
|---:|---|---|
| 1 | Edit | `slide.reuse` from picked bytes and stable source refs |
| 2 | Read | Slide summary and order |
| 3 | Edit | Reorder slide by anchor |
| 4 | Read | Effective master/layout and theme |
| 5 | Edit | Assign a layout and remap placeholders |
| 6 | Read | Selection summary with scoped ancestry |
| 7 | Edit | Align shape transform in slide space |
| 8 | Edit | Set checked shape lock mask |
| 9 | Edit | Set shape stacking order |
| 10 | Edit | Apply style to scoped shapes |
| 11 | Edit | Replace scoped styled runs |
| 12 | Edit | Set language and proof runs |
| 13 | Edit | Set alt text and reading order |
| 14 | Read | Chart values and current series identity |
| 15 | Edit | Update keyed chart source via `chart_data` primitives |
| 16 | Edit | Set native chart type via `chart_type_cmd` primitives |
| 17 | Edit | Set a typed animation trigger |
| 18 | Edit | Insert editable diagram with checked connector targets |
| 19 | I/O | Export selected slides with a fidelity report |
| 20 | Host show request | Navigate to authorized slide at current show sequence |

Classify descriptors as Query, Edit or Job. Only Normal descriptors with typed arguments enter the offer.
Command questions are choice, node, text and number. Geometric picks belong to the pointer tool.
Route I/O through brokered jobs. Keep raw paths, subprocesses, general UI input, popup routing, display/camera
controls and permission administration host-owned. Give a show request fresh host authorization, independent
of document edits. Restrict the navigation target to the authorized show and visibility state.

## 4. Evaluation integration

- **Slides and shapes.** Capture the target revision, fonts, theme, master, layout, hidden-state policy and
  design-to-pixel transform. Vector processors work over typed paths in points. Raster effects receive
  premultiplied linear buffers with explicit scale, alpha and profile. Render resolves geometry and text on
  immutable data. Use the same plan in thumbnails, editor, show stills and export.
- **Transitions and builds.** The show controller resolves previous and next slide, trigger identity, build
  step, start time and sampled property values, then hands bounded surfaces/properties to the Processor.
  The host owns replay time. Transition progress is `(t − start) ÷ duration`. The end point is checked separately.
  A missing side is accepted only when declared empty. Include show visit, build state, time and output scale
  in cache keys where relevant. A custom transition flattens only with a target-specific loss notice.
- **Providers.** Use scoped read snapshots for text and brand findings, approved file bytes for library
  reuse, UTF-8/runs for proofing and typed tables for data. A `Connector { schema, pull }` returns typed pages
  with row keys, missing or error values, units, date system and source revision. Refuse formulas, links or
  macros that require execution on read. The L2 `inference@1` slot for `text.completion` and `job` uses
  `craft-nn-1`, bundled `asset.model` or user-installed `.craftmodel` weights, and a CPU fallback. It supports
  a local model that fits its declared profile and budget. Named translation and generation models remain
  unqualified. Use `cx.fonts()` for admitted font matching, metrics and outlines. An equation plugin prepares
  its own layout. DeckCraft offers no host text recognition model.
- **Charts.** `element.chart` binds stable category and series IDs. Resolve native chart parts and retained
  geometry on the slide. Refresh a chart through a `DataLink` to the source range. Bind editable slide text
  with `tx.link_range` and `TextRange` and expose computed labels in the text projection. Validate waterfall
  delta, subtotal and total roles even when rows reorder. Preserve overrides by series id and point key.
  Keep imported verbatim charts read-only until the user accepts a fidelity loss conversion. On export prefer
  native editable chart types, else materialize paths/text and mark native-data fidelity loss.
- **Live elements.** The show controller delivers `ShowEvent::{Visit, Reveal}` under `show@1`. Visit identifies
  the admitted show and current slide visit. Reveal identifies the current build. A widget keeps one record per
  author and merges by author. An enabled local exercise uses preloaded or presenter-entered data. The audience
  gets the approved reveal and saved fallback. Notes and device capture stay private. A show event carries no
  authority to collect audience traffic or drive the show.
- **Cache and scheduling.** Key chart, slide and overlay results by revision, resolved inputs, placement/entry
  digest and relevant show/visit, output scale and theme. Stale replies after blank/hide, capture loss or
  revocation are discarded before compositing. Recheck before warm-cache output. See [compute](../compute.md).

| Sink | Boundary and required validation |
|---|---|
| Native save, recovery and previews | Encode typed shapes, opaque records and bounded chart parts. Compare opening without a package and version-safe save. |
| PPTX open/save-as | Use studied `pptx::import_report/export_as`. Remap native transforms and dependencies. Preserve opaque foreign parts and report unavailable chart/live/animation semantics. |
| PDF and raster export | Freeze slide list, visible state, fonts and build policy · materialize through the same scene. Page order, crop and hidden slides are explicit. |
| Thumbnails, clipboard, handout and print | Inventory actual sinks on the writable snapshot. Each published projection uses an output-specific gate distinct from authoring selection. |
| Show frames, presenter popup and web downloads | Keep audience and presenter results separate. On resync send only frames owned by that show and view. Browser delivery checks the initiating request. |
| Media and background batches | Stage final files after checking the pinned deck and approved output scope. Recording and device capture stay host-owned. |

The named routes come from the earlier study. The adapter must enumerate CLI, web and Backstage sinks at its
implementation pin. Browser worker, font, file and popup proofs belong to later web code adoption.

Jobs commit checked units under one run undo group. Save the cursor with `cx.checkpoint(&cursor)` and reacquire
handles on explicit Resume through `cx.cursor::<T>()`. The host can offer `JobEnd::Partial(result)` at the last
checkpoint on cancel. The exporter may check its own staged bytes by range before publication.
`Publication` stages output files on the destination volume. Require [guarded recovery](../permissions.md#output)
for `Publish::AllOrNone` in an existing folder. `Publish::PerItem` allows a long exporter batch to keep
successful items when declared in `const PUBLISH: Publish`. Each file has a `Receipt`.

### Show identity and reuse

The presenter snapshot at this pin includes notes, the next frame and a slide grid. It uses
deltas. Build the public frame from admitted slide content, never by clearing fields on that
snapshot. Use separate instance, texture, accessibility, input and fallback owners. The host
retains show generation, mount, audience, visit, reveal, visibility generation and grant
generation through final presentation. Give the entry only the [event identities](../sdk.md#516-elements)
for its projection. An unrevealed element gets no public call or accessible node. On first
exposure after a hidden build, deliver its Visit then Reveal in order. A repeated build gets a
new reveal. Settle a notification before advancing its state or retire the outstanding reply.
A presenter's private tally cannot update a public record. Public choice requires the editor's
explicit action. Playback, recording and export cannot vote.

Blank, audience switch, lost display or resync invalidates outstanding composites and captures.
Clear the target first. Require a complete fresh frame before accepting deltas in the new
generation. A missing delta can retain a frame only within its acknowledged public baseline.
A reconnect retains the logical visit when still current, without replaying record changes.
Compare an out-of-order reveal, blank and return to the same slide across the popup, projector,
recording, thumbnails and screen reader. No private note, future frame or stale ink may escape.

For slide reuse take the complete referenced set, including group descendants, trigger shapes,
paragraph occurrences, media, layouts and masters. Allocate a source-to-destination map before
inserting. Reject a missing trigger even if its numeric ID exists in the destination. Preserve
build order, timing, repeat and sound or refuse before one edit. A future personal library
needs typed capture, durable inert storage and reopening of this closure. EffectCraft's
`app.effectcraft.animation.capture` cannot supply DeckCraft builds.

## 5. UI integration

Use an editor task pane through `PaneArea` and a fixed slot before promising floats. Extend Selection with
search, and allow its body to be replaced at L3. Host retains close, restore and selection controls. Add ribbon
Arrange, context actions and palette from the same catalog. Use logical screen → slide → nested shape
coordinates, with clipped ghosts below native handles. Cancel when switching to sorter, notes or another owner.
Bind presenter and audience overlays as different slots. Editable points belong to `tool.pointer` or a native
element's grips. Select a `show@1` tool in the private toolbar. For shared ink, map deliberate drawing
samples in slide space to a separate public invocation bound to this visit. Mirror only its accepted public
marks to the presenter. Never copy a private tool's output. Without separation keep the marks private. Blank, escape, navigation, visit changes and revocation cancel stale show gestures. See [UI](../ui.md)
and the [study-only slots](../../redesign/pair/adapters-office.md#deckcraft).

A command opens `cx.open_page(page, Bind::Draft(draft.id()))` as its last act. The host holds the draft for OK or
Cancel. `Bind::Placement(id)` opens a placement editor. The host shows pending changes in the page and canvas
using `ui.preview(..)` and the shared `Preview` types.

## 6. Persistence

Add a versioned native extension section with placement owner, digest, params/tracks, opaque state and fallback.
Use an owner type plus local ID. Save current labels/marks, chart roles and last-good public values as host-native
content. Inline records carry exact ascent, descent, baseline and advance with accessible text. Keep active
grants, note projections, timers and broker leases out. The study reports retained foreign
chart parts. Native unknown extension survival is unverified. Use the [distinct deck envelope](../persistence.md#additional-document-envelopes)
before allowing a placement write. Check the header before repair or typed decode. Test recovery and native bytes alongside regular save. A copy remaps masters,
shape and series identities and strips show state. Persist the `DataLink` descriptor, schema and last-good
value with the chart or text. The user selects or confirms file access on Refresh. An unattended file refresh
needs a saved `Location` and a recipe started in this session. The host refreshes sibling links under both
documents' policies. Transfer delivers one snapshot. Missing or revoked sources mark the saved data stale and
offer Relink. Opening a deck runs nothing. The Opened notification waits for the first admitted demand.
Qualify record merges before collaboration and materialize native appearance on export.
See [persistence](../persistence.md).

## 7. Required changes to the app

Grades estimate domain work. The adapter uses `adapter.lines` (2,500 handwritten non-test lines).
The pin is available for read-only checks in the sibling workspace.

| Shared obligation | Level | DeckCraft owner from study |
|---|---|---|
| Paged reads, list edits and linked content | L2; L3 chart and field | `crates/model/src/lib.rs::{Presentation,Shape}` carries stable owners, text ranges and computed labels. `crates/model/src/chart.rs::Chart` and `crates/engine/src/cmd/insert/chart.rs::chart_data` carry source ranges, keyed rows, linked refresh and overrides. `Session::edit` applies reviewed lists. |
| Motion and parameter bridge | L1 Processor; L2 document edits | `crates/ui-egui/src/show/ui.rs::{advance,prepare}` maps show time and native builds. `Shape` and `Session::edit` map supported keys, triggers and reusable animation fragments. |
| Job units, files, locations, store and licence | L0 licence; L2 Job and file services | `crates/engine::Session` groups native units and supplies project identity. `crates/engine/src/cmd/reuse.rs` and `crates/pptx` read brokered ranges, report `FileError::Changed` and list saved folders by page. `crates/ui-egui/src/app.rs::AppShell` mounts progress, Resume, Locations, store Clear and licence controls. The kit owns scoped cache, index and sensitive-data policy. |
| Placement data, blobs and source stamps | L1 reads, L2 writes; L3 elements | `crates/model::Presentation` and `crates/format/src/chart_parts.rs` map attachments to native owners. `render_slide` pins the rendition and slide/build sample identity. Same-package writes declare `common::OwnData`. `cx.data_state()` distinguishes stale, fresh and missing blobs after source or placement edits. |
| Inference, font and raster services | L0 resources, L2 services | `AppShell` lends a compute context and mounts model resources. `crates/ui-egui/src/panels.rs` starts admitted local text Jobs. `crates/render/src/slide.rs::render_slide` supplies pinned font and image context, evaluated tiles and statistics under `media.read`. `Session::edit` attaches a staged `RasterSource` to a native picture. |
| Bound pages and show | L2; L3 elements and replacement | `AppShell` and `crates/ui-egui/src/dialogs/chart_data.rs::ChartGrid` mount the draft or placement. `show::frames::ShowFrames` and `presenter.rs::Snapshot` deliver visit and reveal, separate public and private projections and keep private content out of public render. |
| Publication | L1 guarded sinks; L2 Session exports | `crates/pptx::export_as` and `render_slide` feed native writers through the broker. Reuse and output commands reconcile receipts with the destination ledger before retry. |

### Changes to make once in craft-libs

1. **L · `format`, `document-bundle`, `doc`.** Add header inspection, opaque round trip and reader refusal.
   Test independent retention of chart bundle parts and plugin bytes.
2. **L · `ui-contract`, `ui-patterns`, `menu`, `behavior`.** Add stable owned descriptors and pane lifecycle.
   Test closed-pane cancellation, keyboard activation across repeated passes and native restore.
3. **M · `time`, `frame`, `atomic`.** Share time conversion, buffer validation and staged publication.
   Test exact animation boundaries plus failed publication of a split export batch.

### Changes in this app

1. **M · `Cargo.toml`, `crates/plugin-adapter`, app startup.** Add offer, L0 and local install test.
   Keep any retained PPTX add-in parts inert. Verify open never activates an entry.
2. **L · `crates/model`, `crates/format`, `crates/pptx`.** Save native record/fallbacks and map PPTX loss.
   Test template reuse, transformed groups and chart round trip with package absent.
3. **L · `crates/render/src/slide.rs`, `ui-egui/src/show`, file export.** Integrate a raster effect and shared
   scene evaluation. Test same baked pixels on clip, slide and offline export, including revocation after warm render.
4. **L · `crates/engine/src/{lib,cmd}.rs`, `cmd/reuse.rs`.** Wire scoped snapshots and one guarded edit.
   Test a stale locked parent, nested failure, rollback, undo and rerouted connectors from ribbon/headless.
5. **L · `crates/ui-egui/src/{panels,canvas,menus}.rs`, `ribbon`.** Add task pane, Arrange command and
   Selection body integration. Test pane restore and capture cancellation on notes/sorter switch.
6. **L · `crates/engine/src/cmd/insert/chart.rs`, `crates/model/src/chart.rs` and the chart data dialog.**
   Bind keyed data and chart marks. Test sorted input, duplicates, missing date and verbatim fidelity warning.
7. **XL · `crates/ui-egui/src/show`, `presenter.rs`, `apps/deckcraft-web/src/presenter.rs`.** Separate show
   visit, time, presenter and audience authorization. Test simultaneous shows, revisit, missing popup delta,
   private note canary and safe revocation while a poll is open.
8. **L · file output and headless adapters.** Join staged PDF/PPTX, raster and batch publication, and qualify
   worker and font parity. Test permission removal after preview and a failed final output with no partial files.

## 8. Reference plugins

The [study](../needs/design-deck-pdf.md) and [independent check](../needs/checks/design-deck-pdf.md#4-verdicts-retested)
count each checked teardown group once. The [inventory](../../redesign/apps/deckcraft.tsv) is a separate set of
workflow samples. The [individual checks](../needs/checks/deckcraft-workflows.md) remain proposed tests.

**0 buildable · 4 buildable with a stated loss · 5 blocked.**

| Checked product | Revision 2 verdict | Shared contract and remaining loss |
|---|---|---|
| K1 think-cell | With loss | Native keyed overrides and `DataLink` refresh require validated mappings. Guest edits to individual chart marks remain unavailable. D68 allows offline entitlement. Automatic native text-box layout, edit-anyway reconciliation and enterprise seat management remain outside the offer. |
| K2 PPT Productivity / BrightSlide | With loss → Buildable → With loss | The ribbon, shortcuts and shape edits fit. Applying a supplied fragment does not provide capture, storage and later reuse of a personal animation sequence. See [show identity and reuse](#show-identity-and-reuse). |
| K3 Templafy | Blocked | Local brand kits can supply reusable assets and checks. D67 keeps the tenant, directory and managed library closed. D68 supplies no seat rollout or forced policy. |
| K4 Mentimeter / Slido | Blocked | D134 allows one public choice per verified editor. A presenter cannot write audience records. Audience phones and live vote collection still need the refused network or local-service broker (D67). |
| K5 Noun Project | Blocked | D95 backs a local icon browser. The changing service catalogue and account need network (D67). |
| K6 draw.io / Lucidchart | With loss | D20 and D35 back a local diagram with native fallback and a workspace editor. Reinsert from an updated source file. Account-linked browsing and refresh stay closed (D67). |
| K7 UpSlide | With loss | D64 and D88 cover linked editable text, chart refresh and reviewed local data changes. Persistent links to arbitrary native tables and workbook-specific relinking behavior are outside the offer. |
| K8 Plus AI | Blocked | D66 admits qualified local text models, but the plan has no qualified arbitrary prompt-to-deck or document-to-deck model. The hosted generation and team service stay closed (D67). |
| K9 ClassPoint | Blocked | D81 and D87 back presenter ink and local visit/reveal. Student submissions need the refused network broker (D67). Show-time editing of arbitrary native shapes also stays outside the offer. |

### Recommended inventory additions

| Add or update | Detail |
|---|---|
| Add iSpring Suite | E-learning export, quizzes, narration and screen recording. |
| Add Lucidchart | Account-linked diagram browser and refresh. |
| Add draw.io | Local diagram-file editing and reinsertion. The checked route does not establish recovery of the source from the slide picture. |
| Split DK024 and DK041 | Give the AI features separate rows from the base products. |
| Annotate DK017 | Distinguish the classic embedded equation and vendor font from the add-in's selected-equation editing. |
| Annotate DK081 | Record the studied desktop add-in path and its account and network requirements. |

## 9. First five proofs

EffectCraft comes first in the suite. Reuse its package, guard, headless runner, install and revocation fixtures
and staged output path when they qualify. Inspect DeckCraft's actual source owners and sinks before writing the adapter.

1. **Records and install.** Preserve unknown native records and retained PPTX parts through open, recovery and
   save with the plugin absent. Prove local install-off and inert open at L0.
2. **Render and builds, L1.** Use EffectCraft's glow on the same slide in editor, show and offline export.
   Revoke after warming the cache. Check transition boundaries and sampled build keys. Compare output against
   the pinned fonts and layout.
3. **Commands, panes and local sources, L2.** Add a ribbon action and bound page with one guarded draft.
   Remap an admitted build chain with its source slide. Reject an unbound trigger. Reject a stale parent lock, restore the pane and place an
   editable item from a local asset source. Fail a multi-file export and verify rollback. Run a local text
   model under the same review constraints as manual edits.
4. **Linked waterfall, L3.** Bind a GridCraft range through a host link. Reorder CSV and preserve chart roles
   and keyed overrides. Revoke a saved location, use last-good data and reopen with the package absent.
5. **Poll and presenter ink, L2/L3.** Draw ink from the private toolbar and check it on both show surfaces.
   Revisit and reveal a local poll, merge two author records and reject a late previous-visit event. Test blank,
   revoke and popup resync with a private-note canary kept out of all public bytes.
