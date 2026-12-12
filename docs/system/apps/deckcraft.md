# DeckCraft

## 1. Snapshot

This chapter describes proposed plugin support. **All current-app facts and named source seams are from study, not
verified.** The historical snapshot is `720c81d951b5e74f4c3d547334a27fc89d952405`. See the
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
| `io.preview` | Template and chart thumbnails | `engine/src/cmd/reuse.rs::reuse_list` | L2 | M · versioned previews |
| `command` | Ribbon, context and action palette | `ui-egui/src/ribbon/arrange.rs`, `menus.rs::palette_entries` | L2 | L · guarded shared edits |
| `ui.panel` | Editor task pane, private show review | `ui-egui/src/panels.rs` | L2 | L · separate projections |
| `ui.inspector` | Selection and shape properties | `ui-egui/src/panels/selpane.rs::show` | L2 | M · mixed and inherited fields |
| `ui.param` | Options, chart controls and transition timing | `ui-egui/src/dialogs/chart_data.rs::ChartGrid` | L2 | M · typed units and keys |
| `ui.page` | Backstage export/options | `ui-egui/src/app.rs` | L2 | M · native chrome |
| `ui.status` | Review and private show cue | `ui-egui/src/presenter.rs::Snapshot` | L2 | M · audience segregation |
| `ui.overlay` | Editor guides or audience-safe show overlay | `ui-egui/src/canvas.rs::show`, `show/frames.rs::ShowFrames` | L2 | XL · show access and composition |
| `ui.lane` | Animation build and selection rows | `ui-egui/src/show/ui.rs::advance` | L2 | L · project editable timing safely |
| `tool.pointer` | Shape positioning and show ink | `ui-egui/src/canvas.rs::show` | L2 | L · separate edit and show capture |
| `job` | Deck generation and export | `engine/src/cmd/reuse.rs::reuse` | L2 | M · staged outputs |
| `hook.event` | Deck commits and show transitions | `ui-egui/src/show/ui.rs::advance` | L2 | M · typed show sequence |
| `hook.timer` | Presenter clock and refresh | `ui-egui/src/presenter.rs::Snapshot` | L2 | L · per-show lifecycle |
| `hook.check` | Brand checks at export | `pptx/src/lib.rs::export_as` | L2 | M · target-aware findings |
| `element.object` | Inline equation or live diagram | `model/src/lib.rs::Shape` | L3 | L · source and static fallback |
| `element.field` | Slide slots and dynamic labels | `engine/src/cmd/reuse.rs` | L3 | L · identity across deck copies |
| `element.widget` | Poll, quiz and audience exercise | `ui-egui/src/show/frames.rs::ShowFrames` | L3 | XL · show authority |
| `element.chart` | Editable chart on a slide | `model/src/chart.rs::{Chart,Series,ChartKept}` | L3 | XL · linked series and PPTX parity |

Omit raster generators, blend, LUTs, color transforms and pattern assets for first adoption. Native fills and
static theme assets cover the inventory's immediate needs. Use resolved table data and authored animations in
the initial offer and omit `table.function` and `expr.function`. Omit mesh, material, brush, develop and audio/note processors,
plus brush assets. This offer places media and hosts animation, with no dedicated material or audio authoring.

## 3. Document API

Offer **common model**, families `page`, `vector`, `text`, `image`, `table` and `motion`, and selected
**app commands**. See [document API](../document-api.md). A slide, layout, master, notes master and handout
each owns a coordinate tree. Publish ordered child refs, placeholder inheritance, sizes in points, text runs,
fill and lock properties, row/series keys, connectors and derived reading order. Expose slide IDs rather than
index as identity. Keep presenter notes, comments and hidden content separately scoped. Publish animation
nodes with trigger, targets, duration, ordered build position and sampled properties.

Typed transactions cover copying slides and master dependencies, shape reorder/transform/style/text edits,
connector creation, icon/placeholders, semantic tags, chart-data edits and trigger changes. Resolve ancestor
transform and lock before preview and again when committing. Settle native text composition before checking the
revision. Apply all changes through the existing guard and include refitted groups and rerouted connectors in the
same edit. Preserve redo and journal on failure. Selection-only results have no document undo.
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
  No guest controls the replay clock. Include show visit, build state, time and output scale in cache keys
  where relevant. A custom transition flattens only with a clear target-specific loss notice.
- **Providers.** Use scoped read snapshots for text and brand findings, approved file bytes for library
  reuse, UTF-8/runs for proofing and typed tables for data. Include row keys, explicit missing/error values,
  units, date system and source revision. Keep the last-good snapshot with a visible stale state after loss
  of grant. Refuse formulas, links or macros that require execution on read.
- **Charts.** `element.chart` binds stable category and series IDs. Resolve native chart parts and retained
  geometry on the slide. Validate waterfall delta, subtotal and total roles even when rows reorder.
  Keep imported verbatim charts read-only until the user accepts a fidelity loss conversion. On export prefer
  native editable chart types, else materialize paths/text and mark native-data fidelity loss.
- **Live elements.** Author a question and safe static fallback in the document. Presenter opens, closes and
  reveals a question per show visit. Audience gets only the revealed projection. Device, camera and presenter
  notes never enter the guest's public projection. An offline demo uses an approved preloaded exercise or
  presenter-entered tally.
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
| Recording, media and background batches | Use the host's approved capture path if available. Stage final files after checking the same pinned deck and approved output scope. |

The only verified scope for existing output routes here is the earlier study. Do not claim a complete live
sink census until CLI, web and backstage are inspected. Use the spine's browser worker and wasmi fallback
when the applicable font and picker fixtures pass. Web native helpers are unavailable.

## 5. UI integration

Use an editor task pane through `PaneArea` and a fixed slot before promising floats. Extend Selection with
search, and allow its body to be replaced at L3. Host retains close, restore and selection controls. Add ribbon
Arrange, context actions and palette from the same catalog. Use logical screen → slide → nested shape
coordinates, with clipped ghosts below native handles. Cancel when switching to sorter, notes or another owner.
Bind presenter and audience overlays as different slots. An overlay hit produces one semantic intent.
Native show navigation, blank and escape retain priority. Keep private cue overlays out of audience images and exported
frames. See [UI](../ui.md) and the [study-only slots](../../redesign/pair/adapters-office.md#deckcraft).

## 6. Persistence

Add a versioned native extension section with placement owner, digest, params/tracks, opaque state and fallback.
Use an owner type plus local ID. Save current labels/marks, chart roles and last-good public values as host-native
content. Keep active grants, note projections, timers and broker leases out. The study reports retained foreign
chart parts. Native unknown extension survival is unverified. Add a reader gate before typed decode and before
an older writer can discard data. Test recovery and native bytes alongside regular save. A copy remaps masters,
shape and series identities and strips show state. A source slot requires fresh consent after reopen or transfer.
Study evidence for collaborative editing is unavailable. Require conflict and protocol proof before replicating
placement records. Start with local edits and native materialization on export. See [persistence](../persistence.md).

## 7. Required changes to the app

Sizes are S <200, M <800, L <2,500 and XL ≥2,500 handwritten lines. Named existing modules are from study, not verified.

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
6. **L · `crates/engine/src/cmd/insert/chart.rs`, `crates/model/src/chart.rs`, `crates/ui-egui/src/dialogs/chart_data.rs`.**
   Bind keyed data and chart marks. Test sorted input, duplicates, missing date and verbatim fidelity warning.
7. **XL · `crates/ui-egui/src/show`, `presenter.rs`, `apps/deckcraft-web/src/presenter.rs`.** Separate show
   visit, time, presenter and audience authorization. Test simultaneous shows, revisit, missing popup delta,
   private note canary and safe revocation while a poll is open.
8. **L · file output and headless adapters.** Join staged PDF/PPTX, raster and batch publication, and qualify
   worker and font parity. Test permission removal after preview and a failed final output with no partial files.

## 8. Reference plugins

Inventory workflow evidence is from study, not verified here. R is `document.read`, P is `document.propose`,
E is `document.edit`, F is `files`, M is `media.read`. Scope reads and writes to selected shapes/slides,
except audits of a whole approved deck and per-show projections. A dash is no compute pass. Partial cases
have a useful offline workflow and named missing behavior. The core leaves the `network` broker off.

| Sample | Kinds | Compute by part | Document API | Rights and offline behavior | Result |
|---|---|---|---|---|---|
| DK001 BrightSlide | `command`, `tool.pointer` | — | family vector + app | R + E | L2 · Align grouped shapes in slide space |
| DK005 Slidewise | `doc.checker`, `command` | kernel font checks | common + app | R + P + E | L2 · Consolidate inherited and explicit fonts |
| DK006 OfficeOne Shape Locker | `command`, `ui.inspector` | — | common + app | R + E | L2 · Stable locks across masters and groups |
| DK012 LevelDocs for PowerPoint | `doc.checker`, `ui.overlay` | kernel reading order | family page/text | R + P | L2 · Anchored semantics and alt-text findings |
| DK013 Grackle WCAG Checker | `doc.checker`, `ui.panel` | kernel rules | common + family page | R + P | L2 · Local accessibility audit |
| DK017 MathType | `element.object`, `ui.inspector` | kernel layout · graph paths | family text/vector | R + E | L3 · Editable expression and measured fallback |
| DK018 Antidote Connector for Word, Excel, PowerPoint and OneNote | `text.checker` | kernel dictionary/rules | family text | R + P · native for companion bridge · local checking offline | Partial · Vendor companion integration |
| DK020 DeepL for PowerPoint | `text.completion`, `asset.model` | graph local inference | family text | R + P · network for service · local review offline | Partial · Online translation service |
| DK021 MLC PowerPoint Add-in | `asset.template` | — | family page | F to install · no runtime grant | L0 · Approved template insertion |
| DK023 BrandIn | `asset.source`, `command`, `ui.panel` | — | family page/vector | F + E · network for current brand source · cached pack offline | Partial · Remote approval and refresh |
| DK024 Templafy | `asset.source`, `asset.template`, `doc.checker` | kernel brand rules | family page + app | F + R + P · network for managed library · local packs offline | Partial · Central branding policy refresh |
| DK035 FastLane | `command`, `asset.source` | kernel map projection | family vector | F + E | L2 · Local editable region paths |
| DK036 Noun Project for PowerPoint | `asset.source`, `command` | — | family vector | F + E · network for search · bundled icon pack offline | Partial · Fresh catalog search |
| DK037 Adobe Stock Add-in for Microsoft PowerPoint | `asset.source`, `command` | graph image fit | family image | F + E · network for catalog · picked stock offline | Partial · Stock licensing and discovery |
| DK038 Pickit | `asset.source`, `ui.panel`, `command` | graph image fit | family image | F + E · network for managed catalog · picked library offline | Partial · Remote approval metadata |
| DK041 think-cell | `data.connector`, `element.chart`, `ui.panel` | kernel keyed mapping · graph draw | family table/vector | F + R + E · local workbook data | L3 · Stable refresh and revert |
| DK042 think-cell Waterfall | `element.chart`, `ui.inspector` | kernel waterfall · graph marks | family table/vector | R + E | L3 · Preserve subtotal and total roles |
| DK043 Office Timeline | `data.connector`, `element.chart` | kernel lane layout · graph draw | family table/vector | F + R + E | L3 · Track tasks and milestones |
| DK044 Mekko Graphics | `element.chart` | kernel chart layout · graph marks | family table/vector | R + E | L3 · Variable widths and stable labels |
| DK045 Zebra BI Charts for Office | `element.chart`, `doc.checker` | kernel variance · graph draw | family table/vector | R + E + P | L3 · Keyed baseline and actual series |
| DK047 OfficeReports | `data.connector`, `command` | — | family table + app | F + R + E | L2 · Reviewed refresh of native items |
| DK048 Power BI for PowerPoint | `element.widget`, `data.connector` | graph snapshot draw | family page/table | network + R · F for offline snapshot | Partial · Live report access |
| DK052 Datawrapper: Charts, Maps, and Tables | `element.chart`, `asset.source` | kernel chart layout · graph draw | family table/vector | network for hosted visual · F + E for local data | Partial · Hosted chart/embedding service |
| DK061 DataPoint | `element.field`, `data.connector`, `job` | graph draw | family page/table | F + R + E · local source refresh | L3 · Snapshot deck and show projection |
| DK062 PPTools Merge | `job`, `data.connector`, `io.exporter` | graph layout and render | family page/table + app | F + R + E | L2 · Typed slot expansion in staged deck |
| DK066 empower Suite | `asset.template`, `doc.checker`, `command` | kernel brand rules | family page + app | F + R + P + E · network for live library · cached rules offline | Partial · Managed brand workflows |
| DK068 deckrobot | `doc.checker`, `command`, `job` | kernel style matching | family page + app | R + P + E · network for enterprise rules · local rules offline | Partial · Enterprise service |
| DK069 Claude by Anthropic for PowerPoint | `job`, `asset.model`, `text.completion`, `command` | graph inference and preview | family page/text | R + P + E · network for hosted assistant · local model offline | Partial · Hosted model and collaboration |
| DK072 SPICE | `command` | — | family page + app | R + E | L2 · Agenda after reorder |
| DK077 LyncPro | `data.connector`, `element.chart`, `command` | kernel matching | family table + app | F + R + E | L3 · Validate replacement workbook identity |
| DK081 Mentimeter for PowerPoint | `element.widget`, `hook.event`, `ui.overlay` | graph reveal draw | family page + app | network for audience service · offline preloaded tally | Partial · Connected participant input |
| DK083 Poll Everywhere for PowerPoint | `element.widget`, `hook.event`, `ui.overlay` | graph result marks | family page | network for live votes · manually entered tally offline | Partial · Connected reveal |
| DK092 OfficeOne PowerShow | `ui.panel`, `hook.event` | — | app | R + per-show host authorization · offline single-show cue | Partial · Multi-display routing is host-only |
| DK094 OfficeOne TrackShow | `command`, `hook.event` | — | app | Per-show host authorization | L2 · Navigate visited slides by ID |
| DK095 OfficeOne Display Assistant | `ui.status`, `hook.event` | — | app | Per-show host authorization · offline status | Partial · Display mirroring is host-only |
| DK097 VideoPoint | `element.widget` | graph display of prerecorded media | family image + app | devices for live camera request · picked video as host content | Blocked · Live camera bridge closed |
| DK098 Camtasia PowerPoint Add-in | `job`, `io.exporter` | graph capture only through host | app | devices if host capture uses them · offline slide stills only | Blocked · Show capture/recording not exposed |
| DK099 Breaktime | `hook.timer`, `ui.overlay` | — | app | Per-show host authorization | L2 · Offline countdown and blank/hide semantics |

All 100 rows, grouped by first full level or by remaining gap. The ranges are inclusive.

| Result | Count | Inventory IDs (DK) |
|---|---:|---|
| L0 | 3 | 9 21 30 |
| L1 | 0 | — |
| L2 | 29 | 1-8 10-16 22 35 40 47 56-57 60 62 72 78 80 94 96 99 |
| L3 | 10 | 17 41-46 61 63 77 |
| Partial | 56 | 18-20 23-29 31-34 36-39 48-55 58-59 64-71 73-76 79 81-93 95 100 |
| Blocked | 2 | 97-98 |

Partial references cover connected template/asset libraries, data services, translation, enterprise brand
management and AI, shared live interaction, review services and multi-display control. For hosted reporting,
offer a timestamped local snapshot. For connected quizzes, exercise committed reveals from a preloaded tally.
DK097–098 need live capture and recording authority held by the host, so their defining behavior is blocked.
A preloaded image or video remains legitimate slide content.

## 9. First five proofs

1. **Shared glow, L1.** Same package as EffectCraft and FigCraft. Compare editor, show still and final
   output with one managed raster effect, then disable it after rendering.
2. **Offline icon picker, L2.** Same package as FigCraft. Place native editable paths by keyboard and preserve them in PPTX.
3. **Arrange and brand audit, L2.** Move a nested target, reject a stale parent lock, and match proof anchors after undo.
4. **Linked waterfall, L3.** Use the GridCraft chart package when its typed table/series contract qualifies.
   Reorder CSV, preserve roles and marks, then reopen without the package and still render.
5. **Local poll and rehearsal pane, L3.** Share the public poll core with FigCraft. Revisit a slide and reject
   a late tally, show only the authorized reveal, and keep private notes out of audience frames.

## 10. Risks and open questions

- **Evidence gap.** Re-audit a writable snapshot for live registry counts, format version, legacy loader and all sinks.
- **PPTX fidelity.** Compare native, verbatim and flattened chart variants against independent PPTX readback.
- **Stage parity.** Measure transition frame deadlines, compare timeline samples against file output and resync missed deltas.
- **Presenter privacy.** Test sent bytes with private notes and hidden-slide canaries during popup rejoin and blank.
- **Web parity.** Qualify worker, picker, font and presenter mode across two views.
- **Linked data.** Prove duplicates, dates, revoked source and stale snapshots without corrupting marks or deck history.

## Spine change requests

- Define how a show-scoped slot describes audience and private presenter projections, visit identity and
  permission checks. Keep notes and device capture out of the public path.
- Confirm the portable `element.chart` contract owns stable series roles, editable marks and last-good
  data alongside a visual fallback.
