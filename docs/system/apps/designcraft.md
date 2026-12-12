# DesignCraft

Revision 2 · 12 December 2026 · Applies D57–D68, D75–D79, D88–D95, D98–D99 and D102–D105.

## 1. Snapshot

This chapter describes proposed plugin support for the page-layout editor. Source observations refer to
DesignCraft `3352c3c78dcbc194b4d59640c127bb1270b41b60`. Code paths are relative to that repo.
The InDesign workflows come from the [study](../../redesign/apps/designcraft.md) and
[inventory](../../redesign/apps/designcraft.tsv).

| Area | Verified source seam |
|---|---|
| App and crates | `designcraft` is the desktop app (`apps/designcraft/src/main.rs:486`). `crates/engine` owns commands. `crates/doc` owns the model, `crates/compose` lays out text, `crates/render` displays spreads and `crates/ui-egui` owns the editor. Their package declarations are at line 2 of each manifest. |
| Interchange | `crates/format`, `pdf`, `idml`, `epub`, `pptx`, `textimport` and `images` hold codecs and output. `crates/tools` defines editor tools and `crates/mcp` supplies automation. |
| Pins | Craft UI 0.1.0 from craft-libs `586aec6c0f366e59cda7bd91d6e6c5d09c9a0a0c` (`Cargo.toml:133`, `Cargo.lock:1902`). egui 0.37.0 at `6efc317490d9aaac118cd7a2bc9471b0a2eca96d`. wgpu 30.0.1 (`Cargo.toml:202`, `Cargo.lock:2964,8353`). |
| Web | `apps/designcraft-web/src/web.rs:37,62` starts WebRunner. `file.print` refuses on web and directs users to PDF (`crates/engine/src/cmd/print.rs:220`). File and font availability require separate output qualification. |
| Commands | 577 distinct literal IDs by the [source census](../research/app-seams.md#counting-commands). `CommandSpec` has label, parameter text, flags and run pointer. `command_specs` and `find_command` share static entries (`crates/engine/src/cmd.rs:95,197,273`). |
| Document | `Document` holds spreads, pages, layers, items, stories, styles and assets. Item and page IDs survive reorder. Page number, frame position and composed offsets are projections (`crates/doc/src/lib.rs:691,747,992`, `crates/doc/src/item.rs:46`, `crates/doc/src/page.rs:170`). |
| Format | Native `.designcraft`, using the shared versioned format, v5 at the pin. The app writes a typed document, compacts assets and performs a readability check (`crates/format/src/lib.rs:15,23,36,41,89`). |
| Undo | `HistoryEntry` captures an `Arc<Document>` and selection. Success passes join the outer undo step. A returned error can still record a partial change. The panic guard has separate restoration (`crates/engine/src/lib.rs:69,877,885,908,1006`, `crates/engine/src/guard.rs:180,367`). |
| Composition | `compose_story` resolves stories into placement-specific frames and line/anchor data. Cache identity includes story, page context and wrapping (`crates/compose/src/lib.rs:289,344,1606,1627,1656`, `crates/compose/src/cache.rs:47,55`). |
| Render | Display draws spreads, and output calls `render_page`. Color and linked-image caches distinguish source, page and profile. Raster drawing is premultiplied (`crates/render/src/driver.rs:56,91,186`, `crates/render/src/lib.rs:47,63`, `crates/render/src/images.rs:385`). |
| Legacy automation | The command script reader limits depth and total steps, then dispatches JSON steps (`crates/engine/src/script.rs:26,242,245,249`). Native preflight is a fixed set of checks (`crates/engine/src/cmd/preflight.rs:20,398`). |

Share the [adapter](../adapter.md), [kinds](../kinds.md) and [engine](../engine.md). Keep the app adapter focused
on display projections and mutations. The [EffectCraft audit](../research/effectcraft-audit.md) found that
mutable callbacks, copied policy tables and a second held renderer pushed substantial code outside the adapter.
Use a single domain projection of the story and one gate for command arguments on every frontend.

## 2. Kinds hosted and slots

A cited seam is the current owner of the surface. New slots attach to that owner. Levels follow the
[spine](../00-spine.md#13-adapter-levels). Grades count domain work beyond the kit.
The tables define `offers/designcraft.desktop.json`. `offers/designcraft.web.json` starts at L0 with
`asset.palette`, `asset.gradient`, `asset.theme`, `asset.keymap` and `asset.locale` in the same slots.
The web offer has no extensions or code entries. Its font, worker and file paths have separate proof work.
The generated offers use `@1.0` for the kinds and extensions below.

| Kind | Slot | Built-in seam | Level | Grade and reason |
|---|---|---|---|---|
| `asset.preset` | Output and preflight preset lists | `crates/engine/src/cmd/export_batch.rs:174` | L0 | M · preset validation |
| `asset.lut` | Proof-only color presets | `crates/render/src/lib.rs:47` | L0 | M · explicit display intent |
| `asset.palette` | Swatches | `crates/engine/src/cmd/style.rs:262` | L0 | M · process and spot identity |
| `asset.gradient` | Gradient picker | `crates/engine/src/cmd/style.rs:226` | L0 | S · native stops |
| `asset.pattern` | Frame fill assets | `crates/doc/src/item.rs:46` | L0 | M · vector and print output |
| `asset.template` | New document and page templates | `crates/ui-egui/src/chrome/start_screen.rs:3` | L0 | M · parent and style remap |
| `asset.theme` | Appearance preferences | `crates/ui-egui/src/dialogs/preferences.rs:171` | L0 | S · host tokens |
| `asset.workspace` | Dock workspace list | `crates/ui-egui/src/panel_docking.rs:97` | L0 | M · missing panel keys |
| `asset.keymap` | Shortcut preferences | `crates/ui-egui/src/keys.rs:223` | L0 | M · focus and conflicts |
| `asset.shader` | Asset pack for an L1 object effect | `crates/render/src/fx.rs:44` | L0 | M · bounds and proof profile |
| `asset.dictionary` | Spelling and publication wordlists | `crates/engine/src/cmd/text.rs:200` | L0 | M · language scope |
| `asset.snippet` | Place reusable text or object | `crates/engine/src/cmd/file/snippets.rs:12` | L0 | M · style and link closure |
| `asset.macro` | Quick Apply recipes | `crates/ui-egui/src/menus/quick_apply.rs:36` | L0 | M · checked recipe actions at L2 |
| `asset.model` | Local text analysis resources | `crates/engine/src/cmd/text.rs:200` | L0 | M · bounded models and language metadata |
| `asset.font` | Fonts registered for the session | `crates/fonts/src/fontdb.rs::FontDb` | L0 | M · font identity, licence and fallback |
| `asset.locale` | Localized entry UI | `crates/ui-egui/src/dialogs.rs:15` | L0 | S · locale resource |
| `raster.effect` | Object Effects stack | `crates/doc/src/item/effects.rs:103`, `crates/render/src/fx.rs:44` | L1 | L · print and halo bounds |
| `raster.blend` | Object compositing | `crates/doc/src/item/effects.rs:103` | L1 | XL · PDF and ink semantics |
| `color.transform` | Proof view | `crates/ui-egui/src/panels/separations.rs:197` | L1 | L · color versus plate output |
| `vector.effect` | Printable path appearance | `crates/engine/src/cmd/paths.rs:43` | L1 | L · native paths and correct spots |
| `vector.generator` | Generated art in a frame | `crates/doc/src/item.rs:46` | L1 | M · path and extent validation |
| `table.function` | Authoring-table calculated values | `crates/doc/src/story.rs:143` | L1 | XL · new dependency and recalculation boundary |
| `text.checker` | Story Review and range highlights | `crates/engine/src/cmd/text.rs:200` | L2 | L · anchor mapping across threads |
| `text.completion` | Story Editor suggestion review | `crates/ui-egui/src/panels/story.rs:68` | L2 | L · track changes and reflow |
| `doc.checker` | Preflight and accessibility findings | `crates/engine/src/cmd/preflight.rs:398` | L2 | M · revisioned issues and reports |
| `geometry.snap` | Spread guides and frame alignment | `crates/ui-egui/src/canvas.rs:268` | L2 | M · bounds and capture |
| `cite.source` | References and index sources | `crates/engine/src/cmd/xref.rs:29,30` | L2 | L · anchors across book chapters |
| `asset.source` | Links, local fonts and snippet browser | `crates/engine/src/cmd/links.rs:36` | L2 | L · bytes and safe link resolution |
| `data.connector` | Data Merge source chooser | `crates/engine/src/cmd/datamerge.rs:38` | L2 | L · stable rows and refresh |
| `io.importer` | Open, place and import stories | `crates/engine/src/cmd/file/registry.rs:43,173` | L2 | L · layout loss and grants |
| `io.exporter` | Print and export configuration | `crates/engine/src/cmd/export/registry.rs:5` | L2 | XL · imposition and output coverage |
| `io.codec` | Tagged text, image and PDF interchange | `crates/engine/src/cmd/export/formats.rs:211` | L2 | L · units, profiles and validation |
| `io.preview` | Local file thumbnails (`FilePreview`) | `crates/ui-egui/src/export_batch_dialog.rs:318` | L2 | M · file scope and revision |
| `command` | Menu, context and Quick Apply | `crates/ui-egui/src/menus/quick_apply.rs:36` | L2 | L · atomic edit and policy |
| `ui.panel` | Dock Review and Data panels and selectable Story settings body | `crates/ui-egui/src/dock.rs:11,59`, `crates/ui-egui/src/panel_docking.rs:118` | L2 add, L3 replace | L · persistence and focus |
| `ui.inspector` | Properties and fields | `crates/ui-egui/src/panels/properties.rs:57,68,120` | L2 | M · spread/item scope |
| `ui.param` | Effect and merge parameters | `crates/ui-egui/src/dock.rs:169` | L2 | M · typed units |
| `ui.page` | Export and preferences pages and bound dialogs | `crates/ui-egui/src/export_batch_dialog.rs:318`, `crates/ui-egui/src/dialogs/preferences.rs:171` | L2 | M · delegated sections |
| `ui.status` | Preflight status bar | `crates/ui-egui/src/chrome/status_bar.rs:21` | L2 | S · issue status display |
| `ui.overlay` | Story highlights and spread guides | `crates/ui-egui/src/canvas.rs:152,279` | L2 | L · recomposition and transforms |
| `ui.lane` | Layers or Track Changes rows | `crates/ui-egui/src/panels/layers.rs:124`, `crates/ui-egui/src/panels/interactive.rs:647` | L2 | M · stable row hooks |
| `tool.pointer` | Frame and guide tools | `crates/tools/src/lib.rs:520,572` | L2 | L · capture and staged draft |
| `job` | Merge, book and export queues | `crates/engine/src/cmd/book.rs:141,443`, `crates/engine/src/cmd/export_batch.rs:377` | L2 | L · independent document stages |
| `hook.event` | Reflow, link or style changes | `crates/engine/src/lib.rs:908,1151` | L2 | M · post-commit scope |
| `hook.timer` | Foreground picked-directory refresh | `crates/engine/src/cmd/datamerge.rs:46` | L2 | M · generation and cancellation |
| `hook.check` | Before-save or before-output checks | `crates/engine/src/cmd/export/registry.rs:7`, `crates/engine/src/lib.rs:813` | L2 | M · bounded result and explicit timeout handling |
| `element.object` | Anchored equation or printable object | `crates/compose/src/lib.rs:289,344` | L3 | XL · compose metrics and writer parity |
| `element.field` | Inline live reference or merge field | `crates/doc/src/datamerge.rs:180`, `crates/engine/src/cmd/xref.rs:12` | L3 | L · stable anchors and fallback |
| `element.chart` | Data-driven anchored chart | `crates/compose/src/lib.rs:344` | L3 | L · vector fallback and stable rows |

The L2 `asset.source` slot serves bundled and user-picked resources. Printable and anchored content uses
objects, fields and charts. Kinds and extensions outside these tables are unoffered. Network, local-service
and device brokers are refused in the core. A typed recipe carries data only.

### Extension offers

| Extension | Kind and slot | Level |
|---|---|---|
| `inference@1` | `text.checker`, `text.completion` and `job` for offline text analysis | L2 |
| `live@1` | `doc.checker` in Preflight | L2 |
| `workspace@1` | `text.checker`, `text.completion`, `doc.checker`, `command` and `job` over selected book chapters | L2 |
| `preview@1` | `command` with a host-bound draft | L2 |
| `batch@1` | `io.importer`, `io.exporter`, `command` and `job` in book, merge and output workflows | L2 |
| `chain@1` | `io.exporter` in the staged output filter slot | L2 |
| `baseline@1` | `element.object` and `element.field` in a composed story | L3 |

At L3 propose desktop send and receive for [static paths](../document-api.md#static-vector-transfer).
Map the item's inner coordinates to spread space on send. Apply the inverse of the destination
item transform exactly once on import. Use a fresh item and undo group. Reject a required spot
plate or overprint that the profile cannot preserve. This does not transfer story bindings,
linked fields or font rights. No web endpoint is assumed.

## 3. Document API

Offer the common model and `page`, `text`, `vector`, `image` and `table` families. Scope
tables to document tables and single approved data sources. Offer composition, pagination, named style and
print controls through generated app commands. Keep PDF writer internals private. See the
[document API](../document-api.md).

| Common model node | Required properties and references |
|---|---|
| Document, spread, parent spread, page | Point units, page and bleed boxes, margins, guides, order, print scope and parent refs. |
| Layer and item | Layer ID, lock, visibility, z order, group ancestry and transform. Frame structure and bounds stay addressable when pages move. |
| Graphic and text frame | Fit, inset, columns, stroke, swatches, text wrap, anchoring, story ref, thread predecessor and successor. |
| Story and anchored runs | UTF-8 text, formatted ranges, language, revision, styled markers, protected elements and tracked-change state. |
| Composed projection | Stable story/frame refs, shown-on page, line and range offsets, visible glyph boxes, overset and provisional issues. |
| Style and swatch | Definition, ancestor, explicit and inherited values, tint, spot/process model, overprint and output space. |
| Table, cell and merge field | Stable owners and row keys, typed data values, spans, formula result and revision, source binding and last-good value. |
| Asset and link | Kind, content identity, status, frame uses, effective ppi and approved preview handle. Paths stay as host metadata. |
| Annotation and field | Explicit anchor, type, reader order and fallback · unknown placement data stays opaque. |

A story may be visible on multiple pages or parent projections. Scope text to the grant before supplying run
snapshots. Optional context cannot expose hidden text, linked files or unrelated occurrences of a reused parent
story. An anchor is derived from document identity, story, expected text and the relevant revision. A line index
or page number cannot address a durable edit.

Typed transactions must cover replace styled range, set attributes, create frame, thread and unthread, place
inline/floating object, create and apply styles, set reading order/alt text, insert anchor/reference,
set or refresh a merge binding and relink from a granted handle. Expose computed list labels and folios with
their layout revision. Use `query.project::<T>()` for scans and `query.page()` for leased edit handles.
The L2 `table` offer uses [document-rows@1](../document-api.md#76-table) for keyed reads
and `tx.move_rows`. Do not offer sheet writes, workbook edits or `table.fork` here.
`table.function` evaluates admitted row inputs separately. Offer [keyed text refresh](../document-api.md#keyed-range-refresh)
only after the host can keep occurrence identity across editing, save and recovery.
Use one write destination per transaction, including book workflows. Validate entire scope at commit, including
locked layers, note/cell boundaries, anchors, derived changes and changed paragraphs. Stage reflow, captions,
autosize and guide selection in the draft. Publish document, selection, history and events only after the
final validation. Keep native command behavior for existing callers while extracting the same mutators.

Classify the 577 source IDs as Query, Edit or Job with explicit caller exposure. Only Normal descriptors
enter the guest offer. Enumerate the live registry on desktop, web and headless before publishing.
Check concrete arguments, including sheet paths, book children and nested batch inputs. I/O rows identify
work for a brokered Job to reuse. Keep raw file and print commands, application/permission settings,
script evaluation and recursive dispatch in their existing authorized lanes.
Map print facts and `common::Structure` to scoped page, reading-order and tag data from the native preflight
and PDF export paths. Fixes can stage only the native source edits that the app offers. The PDF writer owns
the resulting tag tree and print facts for final delivery.
The first 20 candidates below point to registration under `crates/engine/src/cmd/`.
Command questions are choice, node, text and number (D45, D52). Canvas picks use the pointer tool.
The index workflow uses a typed wrapper for `hyperlink.create` in `interactive.rs:13`. It admits internal
page or story destinations pinned to the composed revision.

| ID | Exposure | Registration |
|---|---|---|
| `story.get` | Query scoped text/frame snapshot | `text.rs:200` |
| `story.replaceRange` | Edit through tracking-aware typed range | `text.rs:163` |
| `text.thread` | Edit stable frame pair | `thread.rs:17` |
| `text.unthread` | Edit thread while retaining story ownership | `thread.rs:26` |
| `find.find` | Query exact matches and anchors | `find.rs:63` |
| `find.change` | Edit one reviewed match set | `find.rs:67` |
| `style.list` | Query definitions in scope | `style.rs:161` |
| `style.paragraph.create` | Edit definition after acyclic validation | `style.rs:124` |
| `style.paragraph.apply` | Edit style on specified ranges | `style.rs:103` |
| `style.object.apply` | Edit frame style | `style.rs:172` |
| `links.list` | Query status, uses and handles | `links.rs:36` |
| `links.relink` | Edit with brokered source handle | `links.rs:44` |
| `data.source.select` | I/O staging plus typed source edit | `datamerge.rs:38` |
| `data.preview` | Query on a detached snapshot only, never the live handler | `datamerge.rs:76` |
| `data.merge` | Staged Job targeting a new document only | `datamerge.rs:79` |
| `preflight.run` | Query built-in and plugin findings for snapshot | `preflight.rs:32` |
| `anchor.create` | Edit anchored text identity | `xref.rs:21` |
| `xref.insert` | Edit field targeting resolved anchor | `xref.rs:12` |
| `index.generate` | Edit generated story at chosen placement | `index.rs:24` |
| `file.exportPdf` | I/O with fidelity check and sealed destination | `export/registry.rs:7` |

## 4. Evaluation integration

### Composition, styles and reflow

Use the native composer for both final text and trial changes. Each query captures the composed revision,
displayed parent page, fonts, wrap, language, conditional text and relevant styles. The common model carries
declared style separately from resolved style. Cache by those inputs and story identity, plus the plugin output
digest when an anchored placement changes. A shift in an unrelated wrap obstacle can invalidate this story's line
evidence. Walk the compose dependency set before publishing a reused result.

Text ranges come from story bytes. Use `FrameText`, `Line` and `ComposedStory` for visibility and geometry,
and the story model for valid replacement boundaries. Reject ranges that cross hidden/deleted runs or generated
labels that share offsets. Keep table cells and protected markers separate.
Require both grants and [fresh evidence](../adapter.md#510-per-keystroke-providers).
Preserve a selected paragraph across threaded frames without inventing a boundary at the seam. Show visible spelling and grammar
findings incrementally and run full-story work as a job. Drop findings after font reload, tracking changes,
reflow, undo, document switch or grant loss. An accepted fix uses the host's tracking-aware path from
`crates/engine/src/cmd/text/edit.rs` with current expected bytes, formatting and scope. It produces one undo step.
Offer [D145 rewrite pieces](../document-api.md#preserving-mixed-formatting) within one
admitted paragraph even across frame breaks. Keep the story as the source of offsets.
Recheck the recomposed lines and overset before accepting. Do not infer the WordCraft
change-decision operation from the shared checker.
The [paired observer study][wordcraft-pair] describes the WordCraft package reused for this proof.

[wordcraft-pair]: ../../redesign/pair/adapters-design.md#designcraft--review-a-suggestion-against-final-composition

Do copyfit off-lane against a disposable document and the same measurement code. Bound candidate count and pages.
Return last-line fill, break positions, overset and changed page IDs. Show differences before publication.
Use the same font snapshot for final compose. A change between trial and commit invalidates the preview.
After a plugin edit, run smart reflow, live captions, autosize and guide cleanup before publishing.

### Processors, providers and elements

Place `vector.generator` and `vector.effect` at the path stage with point-space extents and real path segments.
Run raster effects after item shape and filled artwork resolve, before spread composition. Update `effect_reach`
and expanded clip bounds alongside execution (`crates/render/src/fx.rs:44,51`). Use a typed premultiplied linear
buffer with profile, origin and scale at the kit boundary, and explicit conversion at encoding. Use shader only
where the rendering environment qualifies. Retain vector or spot-aware representations for output that requires
them. Blend and proof transforms require distinct proof versus printable color intent.

Connect `doc.checker` to the preflight worker and keyed display. The host owns default rules, aggregation and
status. Keep official built-in errors and plugin findings identifiable. Allow profile selection of rule entries
and policy. Native checks stay authoritative. Tag findings with revision, font environment, effective geometry,
link status and composed dependency values. A timed-out required rule is visibly unavailable and blocks the
required final policy. Optional advice yields a warning. Use `text.checker` for text ranges.
Applying a fix is an explicit user act and the app resolves it on the current document.

`data.connector` supplies `Connector { schema, pull }`. Pull pages carry the source revision and stable row
keys. Normalize typed data and check each image handle before Data Merge sees it. Use `tx.link_range` to bind
an editable `TextRange` to a `DataLink` with a record key and field. Keep persistent occurrence
identity separate from Data Merge's literal `Placeholder`. Adapt the range remap at
`crates/doc/src/edit.rs:879–926`. Skip marker search for linked ranges. Do not retarget a deleted
or split binding. Apply the [three-way comparison](../document-api.md#keyed-range-refresh) to
each occurrence. Only an approved file refresh or a user-started recipe with a saved location can
supply the new snapshot. The host alone refreshes sibling links. Show changed values, styles and
composed pages before acceptance. A separate file export can return reviewed rows.

Generate `app.designcraft.data.preview@1` and `app.designcraft.data.merge@1` under
[SDK §7.5](../sdk.md#75-app-commands). Both require a pinned template, sealed source generation,
ordered unique row keys, typed field to story or image-slot map, style keys and allowed overflow
policy. A Query takes one key and returns a detached proof with page count, paged overset ranges,
missing assets and a host-only preview. Refuse unknown keys. A Job rechecks the reviewed inputs
and builds a private new document in key order. Never substitute the ordinal-based live preview
or silently choose a nearby row.

Run alpha wrap, thread composition and final native reflow outside the live interaction. Recheck
page removals and pinned fonts. A checkpoint keeps only private staged work, input digests and
next key. Resume by user action with fresh handles and matching evidence. On a duplicate, failed
last page, unapproved overset or cancellation, publish nothing and keep the previous edition intact.
A partial Job report can describe completed work without opening the unfinished edition. Adopt all
pages in one new-document operation. File output has its own publication and receipts.

At L2 `cx.fonts()` leases native font handles with matching, metrics and outlines. The equation plugin lays
out math from admitted font data and prepares glyph runs or paths before its pure render. DesignCraft has no
host recognition model, so it does not offer `cx.recognise(raster)`. Local text models use the L2 text and Job
offer for `inference@1`. It uses `craft-nn-1` with GPU execution and CPU fallback. Bundled `asset.model` or a
user-installed `.craftmodel` supplies validated weights. A model that exceeds the interactive budget runs in
an admitted Job. The offer gives no guarantee for a named translation model.

For an equation `element.object`, prepare advance, ascent, descent, baselines and accessible
text before composition. Validate finite bounds and persist exact metrics with fallback. The composer consumes
a validated object projection. It never calls a session entry during line breaking. Same rule for live fields
and chart fragments. Use a cache keyed by placement, source data, resolved style and pinned fonts. Save original
math data and a native fallback. When a changed value alters break decisions, compose on a new draft and request
review. Use immutable row snapshots for `table.function`. Recalculate in dependency order with explicit
error/cycle behavior and a last-good value visible when its package is absent.

### Color, imposition and final output

Retain process and spot identity, tint, overprint, working ICC and PDF output intent through the render and PDF
boundaries. A display view can make an RGB proof of a named ink plate. For final PDF/X, run native prepress and
verify the resulting objects and plates. Keep proof colors out of print. New PDF transformations operate on a
scoped staged artifact with typed diagnostics, preserving native PDF writers. A PitStop-style tool can inspect and
propose supported changes. A general arbitrary PDF fixer needs a mapped PdfCraft document and output boundary.

The Separations panel already calls the engine on a versioned snapshot
(`crates/ui-egui/src/separations.rs:106,242`, `crates/engine/src/separations.rs:83`).
Project each process or spot channel by ink identity, sheet bounds, dpi, print options and profile.
Add the applicable placement and parameter dependencies to the existing cache key.
Test one spot over process artwork across Composite, plate isolation and PDF/X-1a flattening.
For a new `color.transform` entry, classify output as display proof or printable transformation before binding.
Keep display proof colors out of preflight coverage calculations and exported plates.

Route the native saddle-stitch and consecutive two-up writers through `FamilyPlan::Imposition(page::Imposition)`
in [document API §7.10](../document-api.md#710-page). The plan places pinned pages or blanks on ordered sheet
sides. Creep is part of each placement's transform. The host checks page boxes, transforms, clips, bleed and
marks. `ui.preview(..)` with `PreviewSource::Plan` draws the validated plan. The native PDF writer receives the
same plan and rechecks the source revision, grants and digest. Physical print remains a host action.

At this pin booklet PDF counts sides and uses the largest page for slot dimensions.
It does not establish equivalence with the normal effect export or PdfCraft's fit to
stock. Report both sides and physical sheets. Run the [paired booklet](../needs/checks/publishing-contract.md#booklet-and-scan)
with the same stock and transform policy, including a selected range, an intentional empty page,
a spot, an effect and a form. Resolve the latter's printable appearance or refuse. Require
the normal effect driver before imposing and the same sealed broker stage on every batch
path. Do not treat earlier successful native writes as rollback of a failed set.

At raster boundaries negotiate `Layout::{Rgba32f, Cmyka32f, Lab32f, Gray32f, Spot(n)}` and the profile and alpha
model. Convert for the requested proof or output intent, or refuse with an available conversion action.
Elements use one display list with `Target::{Screen, Print, Plot}`. Print paint keeps named inks, tint and
overprint through native separations. The app uses screen and print targets for its own sinks.

An `io.exporter` can read its own staged bytes by range for checks (D103). Returning an imposition
plan does not expose the native writer's PDF. Validate that result in the host. A filter on `chain@1` takes the
preceding exporter's staged output and declares its format and metadata policy. A `hook.check` supplies the
delivery decision from its own admitted facts. Default `Publish::AllOrNone` stages on the destination volume.
A file or new folder moves into place atomically. Require [guarded recovery](../permissions.md#output)
in existing folders. An exporter with `const PUBLISH: Publish = Publish::PerItem` keeps successful
items in a long batch. `Publication` returns a `Receipt` per file. Document commit and delivery stay separate.
The host reviews the file count and estimated bytes under `output.review` and checks `disk.reserve`.

| Output route | Source seam and boundary |
|---|---|
| Native, recovery and previews | `crates/format/src/lib.rs:23,36,89`, `crates/engine/src/recovery.rs:642,855,1284`. Version check and opaque records run before compaction. |
| PDF, print and PDF standards | `crates/engine/src/cmd/export/registry.rs:7`, `crates/engine/src/cmd/export/pdf.rs:95,220,226`, `crates/engine/src/cmd/print.rs:13`. Keep tags, output intents, bleed, transparency and overprint. Recheck before save or print. |
| Booklets and imposed outputs | `crates/pdf/src/export/booklet.rs:45,54,74`, `crates/engine/src/cmd/export/registry.rs:40`. Test native and plugin plan rendering through the same writer. |
| Display, PNG and JPEG | `crates/render/src/driver.rs:56,186`, `crates/render/src/lib.rs:89,105`. Profile and alpha enter conversion at encoding. Include UI snapshots and headless raster variants. |
| Separations proof and headless inspection | `crates/ui-egui/src/separations.rs:250,280,306`, `crates/engine/src/cmd/prepress.rs:17`. Use the same PDF-derived ink coverage with recorded print and color settings. |
| HTML and PPTX | `crates/engine/src/cmd/export/formats.rs:148,168`. Carry supported text and native frames. Materialize unsupported effects explicitly and report loss. The host treats exported web files as inert bytes. |
| Text, fixed/reflow EPUB | `crates/engine/src/cmd/export/formats.rs:211,305,336`. Resolve logical story order, anchors, links and fonts from final layout. Report nonportable interaction. |
| XML, IDML and snippets | `crates/engine/src/cmd/xml.rs:93,303`, `crates/engine/src/cmd/interchange.rs:28`, `crates/engine/src/cmd/file/snippets.rs:12`. Project typed authored content · report plugin data or effect loss. |
| Batch, Books and Package | `crates/engine/src/cmd/export_batch.rs:377,420`, `crates/engine/src/cmd/book.rs:141,443`, `crates/engine/src/cmd/package.rs:468`. Preflight every version and chapter · confine links, fonts and output roots. |
| Browser download and plugin exporter | `apps/designcraft-web/src/web.rs:37,62`, `crates/engine/src/cmd/export/registry.rs:5`. Use an immutable request, final delivery check and matching picker/download generation. |
| Direct save-as and automation aliases | `crates/engine/src/cmd/file/registry.rs:54,55,56`, `crates/ui-egui/src/control.rs:569,570`. IDML destinations and app export aliases converge on the same representation and gate as their explicit commands. |

Qualify each format, each return-bytes path and each path that writes directly. Keep cancellation and provider
loss tests after a warm render. Native save preserves unavailable placements. Final format policies warn or
stop before sending bytes to the sink. App-specific checks remain mandatory when a plugin fails.
Use fixed fonts and linked resources for desktop proofs. A later web code offer needs worker qualification and
browser preflight off the paint path, with byte inputs and outputs.
Qualify printing through the exported PDF and keep printer setup in the host.
For a book, compose and check each chapter snapshot under its own grants before joining outputs.
Use the final artifact's page map for page-number links and consistent error navigation.

## 5. UI integration

| Surface | Design |
|---|---|
| Review dock | Add a stable Review slot and shared Plugins window at `crates/ui-egui/src/dock.rs:11,59` and `panel_docking.rs:118,1280,1432`. Retain workspace even when a provider is missing. |
| Story | Allow a user-selected replacement of the Story settings body at `crates/ui-egui/src/panels/story.rs:68`. Preserve Story Editor, accept/reject and restore. |
| Properties and Preflight | Append scoped frame sizing and categorized findings at `crates/ui-egui/src/panels/properties.rs:120` and `panels/properties/links.rs:439`. Keep the native preflight count identifiable. |
| Menus and tools | Project entries into menu, canvas context, Quick Apply and toolbar from one catalog (`crates/ui-egui/src/menus/bar.rs:138`, `menus/context.rs:154`, `menus/quick_apply.rs:36`, `toolbar.rs:104,182`). |
| Overlay and tools | Clip read-only highlights and clear stale ranges (`crates/ui-egui/src/canvas.rs:29,152,279`). `tool.pointer` owns editable points, hover and hit parts. Convert display points into spread, page and frame space. |
| Element | Double-click focuses the equation/field editor or native chart marks session where stable mappings exist. Native fallback stays readable without the package. Pointer events in this surface belong to a placement and revision. |
| Status and rows | Use `crates/ui-egui/src/chrome/status_bar.rs:21`, Layer badges and Track Changes as review rows (`panels/layers.rs:124`, `panels/interactive.rs:647`). No timeline slot is needed. |
| Preferences and export | Add bounded options in Preferences and export pages (`crates/ui-egui/src/dialogs/preferences.rs:171`, `export_batch_dialog.rs:318`). Consent, final output confirmation and native color/print authority stay in host chrome. |

The kit draws widgets and owns the single event delivery. DesignCraft chooses one scroll owner per panel
and supplies the current theme and font setup. Keep the exact issue reason and whitespace diff accessible
with keyboard and screen reader. Compare accepted suggestions against the highlighted story range after
line reflow. See the [UI contract](../ui.md) and the [slot audit][designcraft-slots].

[designcraft-slots]: ../research/ui-audit.md#designcraft--plugins-designcraftcratesui-eguisrc

A command opens `cx.open_page(page, Bind::Draft(draft.id()))` as its last act. The host holds that draft for OK or
Cancel. A placement editor uses `Bind::Placement(id)`. Canvas and page show the same pending state. Preview
pixels stay in the host, and a panel's staged preview expires on commit, cancel or document change.

## 6. Persistence

Put placement records in a versioned extension section of the native payload keyed by item, stable story anchor
or document-owned binding identity. User-owned state stays under its placement. Use a native item or stored
inline fallback with exact metrics, accessible expression text, and a content-addressed vector or raster asset.
Save advance, ascent, descent, baseline and accessible text in the measured fallback. Store attachment
provenance and required fallback assets before compaction. Use host-native reading order and
PDF tags so an accepted structural correction survives removal. Before saving, check references and unresolved
record bounds. The format reader can inspect dependencies without running a package.

The current typed writer rebuilds payload and compacts assets (`crates/format/src/lib.rs:36,41,89`).
Arbitrary unknown data is at risk of loss. Add v6 for plugin-bearing files, read v5 with an empty placement
set, and write v5 only if content fits. Test recovery and autosave as separate writers. An older reader must
refuse edit/save or render the safe rendition. Preserve unknown byte records and fields through import of native
snippets and safe copy. Remap local IDs and anchors deliberately on paste. A failed migration leaves old bytes
and fallback intact. Clear live findings and proposals on reopen. The Opened event waits for the first admitted
demand. A paused Job requires explicit Resume. Grants and fonts are session or profile state. Persist only
the saved location name and [native link data](../persistence.md#saved-data-links) with a link.
Persist table row keys, story references and section identities through v6 compaction. Import v5
rows with fresh keys before exposing them. An imported duplicate needs a complete remap.

Book/chapter output binds each chapter to its own document revision. The local code audit verified no
collaboration protocol for plugin state here. Keep placements document-local. For review imports use stable
page and story anchors with conflict reporting. Treat synchronization as a separate integration proof.

## 7. Required changes to the app

Grades are estimates of domain work. The adapter is bounded by `adapter.lines` (2,500 handwritten non-test
lines). The kit owns host-call enforcement, UI views, package management, Job scheduling and staged output.

| Shared obligation | Level | DesignCraft owner |
|---|---|---|
| Paged projections, list edits and links | L2; L3 saved elements | Add native range and row keys to `crates/doc/src/{story,datamerge,table,edit}.rs`. `crates/compose::ComposedStory` maps folios and occurrence geometry. `crates/engine::Session` and `cmd/{text,datamerge,interactive}.rs` validate lists, refresh and internal destinations. |
| Job units and resume | L2 | `crates/engine::Session` and `HistoryEntry` join Job units by run. `cmd/{book,export_batch}.rs` use pinned chapters and receipts. `crates/ui-egui/src/export_batch_dialog.rs` carries progress and Resume. |
| Placement data, blobs and source stamps | L1 reads, L2 writes | `crates/doc::Document`, `item/effects.rs` and `crates/format` retain attachments and fallback assets. The renderer supplies the source rendition fingerprint. Same-package writes use `common::OwnData` and `tx.set_placement_data` or `tx.placement_blob`. Evaluate `cx.data_state()` before using `g.blob`; invalidate on relink and preserve referenced content through copies. |
| File reads, saved locations, scoped store and offline licence | L0 licence; L2 files and store | `crates/engine/src/{file_access,lib}.rs` supplies picker handles and stable profile/document scope. `crates/ui-egui/src/dialogs.rs` mounts licence, Locations and Clear in Plugins. The broker uses `FileRef::read(range)` and paged `FolderRef::list(page)`; `FileError::Changed` rejects a changed file. Recipes name locations and reconcile only their own ledger. The kit keeps scoped cache and index data and applies sensitive-data rules (D97). |
| Inference and fonts | L0 resources; L2 services | `apps/designcraft/src/main.rs` lends the startup compute context. `crates/engine/src/cmd/text.rs` and `crates/ui-egui/src/panels/story.rs` submit admitted local text work. `crates/fonts::FontDb` and engine `FontScope` resolve fonts for composition. |
| `RasterSource`, rendered reads and statistics | L2 | `crates/render/src/driver.rs::render_page` and the item render path pin profile, scale, isolation and trim for `cx.pixels` and `cx.stats` under `media.read`. The kit stages tiled replacement assets. `crates/doc::Document` stores the image reference. Linked file bytes use the file broker. |
| Bound pages and host preview | L2; L3 placement editor | `crates/ui-egui/src/{dialogs,export_batch_dialog,canvas}.rs` mounts the draft or placement and uses the native compose/render paths. |
| Imposition, read-back and publication | L1 guarded sinks; L2 exporter plans | `crates/pdf/src/export/booklet.rs` maps plan sides to native output. `crates/engine/src/cmd/{export,export_batch,print}.rs` routes output, verification and receipts through the staged writer. |
| Print paint and measured fallback | L1 colour; L3 elements | `crates/render/src/fx.rs` and `crates/ui-egui/src/separations.rs` map layouts and proof intent. `crates/compose`, `crates/doc::Document` and `crates/pdf` preserve inline metrics and paint. |

### Changes to make once in craft-libs

1. **L · `format`, `designcraft-format`, `document-bundle`, `doc`.** Add opaque record preservation,
   dependency-only inspection and newer-reader refusal. Test v5/v6 and unknown archive member round trips
   with linked and fallback asset closure.
2. **M · `ui-contract`, `keymap`, `menu`.** Share typed exposure flags and stable contribution identity.
   Test duplicate ID rejection and equivalent authority through Quick Apply, menu and headless dispatch.
3. **L · `ui-panels`, `ui-patterns`, `behavior`.** Support panel keys, placeholder, restore and input capture
   ownership. Test repeat-layout dispatch, missing placeholder, dock save and keyboard focus restoration.
4. **M · `frame`, `texture`, `time`, `atomic`.** Supply typed pixel/color conversion and parameter schemas,
   plus atomic staged outputs. Test profile-tagged premultiplication and cancellation of the second batch output.

### Changes in this app

1. **M · `Cargo.toml`, `crates/plugin-adapter`, `apps/designcraft`.** Register L0 and kit management.
   Prove install-off and appearance of native palette/template assets with repeat install and removal.
2. **L · `crates/engine/src/lib.rs`, `guard.rs`, `cmd.rs`, `cmd/text/edit.rs`.** Extract detached
   transactions and stage existing success passes. Keep text and typed command edits atomic.
   Test returned error and trap after first of two writes with exact equality of doc, history, selection and journal.
3. **L · `crates/format`, `crates/doc`, recovery, snippets and chapter writers.** Add v6 mapping and fallback
   asset reachability. Test read, save, recovery, native copy and old-version refusal with package absent.
4. **L · `crates/render/src/{driver,fx}.rs`, `crates/doc/src/item/effects.rs`, PDF render integration.**
   Add L1 processor slots and expanded bounds. Test scale, haloes, masked blend, spot in front of a transparent
   object and matching uncached/cached output. Pay the native-ink proof before enabling custom blend in print.
5. **L · `crates/compose`, `crates/engine/src/cmd/{text,thread,style}.rs`, review workers.** Expose committed
   range and composition projection, anchored edits and tracked acceptance. Prove the same package as WordCraft.
   Exercise stale findings, deleted text, broken threads, changed fonts, overset and UTF-8 boundaries.
6. **M · `crates/engine/src/cmd/preflight.rs`, `crates/ui-egui/src/preflight_worker.rs`.** Aggregate findings
   and collect profile decisions. Prove recorded plugin error location and visible timeout without suppressing
   any native result.
7. **L · `crates/ui-egui/src/{dock,panel_docking,canvas,toolbar,keys}.rs`, `panels`, `crates/tools`.**
   Add Review, Properties extension, Story replacement, accessible tools and shared host action delivery.
   Test dock restart, disable mid-drag, context/keyboard parity, clipping and one semantic action per input.
8. **L · `crates/engine/src/cmd/datamerge.rs`, `crates/doc/src/datamerge.rs`, `crates/compose`.**
   Use typed row identity, merge options and scoped image handles. Prove equal merged output from JSON and CSV,
   cancellation, duplicate-key/changed-column failure and independent row receipts.
9. **L · `crates/engine/src/cmd/{links,fonts,book,package}.rs`, `file_access.rs`.** Reuse typed input and
   output handles for local resource selection and batch jobs. Test a relink outside the authorized folder,
   changed source during render, and staged book/output failure.
10. **XL · `crates/pdf/src/export/booklet.rs`, `crates/engine/src/cmd/export`, formats and direct sinks.**
    Generalize imposition to plans and route all final sinks through one dependency check. Test booklet parity
    at fixed metadata, n-up sheet clipping, mismatched plate intent, failed tags, worker revocation after preview
    and no partial or unmarked output.
11. **XL · `crates/doc/src/story.rs`, `crates/compose`, `crates/render`, `crates/pdf`, `crates/epub`.**
    Resolve measured inline objects, fields and chart elements. Test baseline, wrapping, copied anchors and
    matching layout and export after uninstall. Report unsupported formats when a fallback loses required semantics.
12. **L · `crates/engine/src/script.rs`, `cmd/scripts.rs`, control and MCP.** Absorb supported bounded
    recipes as `asset.macro` plus the kit's typed command transaction. Retire app-private executable
    extension dispatch. Retain native internal automation only through its own scoped identity. Test script
    rollback parity, recipe reuse and refusal of recursive/unchecked dispatch from a guest.
13. **L · `apps/designcraft-web`, `crates/ui-egui/src/preflight_worker.rs`.** Wire worker execution,
    brokered byte input and stale result handling. Compare font-substitution and issue anchors across desktop
    and browser, including a worker fault and open of a newer document.

## 8. Reference plugins

The [study](../needs/design-deck-pdf.md) and [independent check](../needs/checks/design-deck-pdf.md#4-verdicts-retested)
count each checked teardown group once. The [inventory](../../redesign/apps/designcraft.tsv) is a separate set of
workflow samples. These verdicts judge the proposed desktop offer.

**0 buildable · 11 buildable with a stated loss · 1 blocked.**

[Pass 10](../needs/checks/design-contract.md#designcraft-products) keeps these twelve verdicts.
The [100 inventory checks](../needs/checks/designcraft-workflows.md) include additional tasks
and source-specific limits.

| Checked product | Revision 2 verdict | Shared contract and remaining loss |
|---|---|---|
| D1 EasyCatalog | With loss | D57, D64 and D138 support paged pull and editable keyed ranges, with reviewed refresh. A separate file export can return edited rows. ODBC, database write-back and live PIM stay closed under D67. |
| D2 XMPie uCreate Print | With loss | D58, D76 and D88 support local variable-data proofs and staged merge outputs. The plan has no production writer that streams a fresh layout for each recipient or unattended server run. |
| D3 IDImposer / Imposer Pro | Blocked → With loss | D75 and D78 give the exporter a typed plan and native sheet preview for PDF or host print. The plan does not produce a new editable layout document. |
| D4 MathTools | With loss | D20, D91 and X-035 in D99 give measured inline fallback and admitted font outlines. The object is atomic in a line. Built-in math assembly, breakable equations and numbering parity remain outside the offer. |
| D5 IndexMatic | With loss | D88 exposes computed folios, ranges and internal destinations. Local index links can use the native hyperlink edit. Book-wide destinations and ambiguous or overset matches still need separate handling. |
| D6 Kahrel scripts | With loss | D138 supports formatting-aware document row moves. D94 supports saved typed recipes. Arbitrary user scripts and general cross-book note and index restructuring remain outside the offer. |
| D7 BarcodeMaker / DataLinker | With loss | D57 and D93 support batched paths with native process or spot ink. File-backed jobs can regenerate codes. ODBC and live database-linked updates stay closed under D67. |
| D8 InPreflight | With loss | D57 and D103 support paged findings and checks on the exporter's own PDF. Original linked bytes still need admitted file input. Arbitrary nested font and ink facts are not guaranteed. |
| D9 Active Tables class | With loss | D138 defines formatting-aware row moves in one section without vertical merges. The offer does not promise arbitrary rich cell stories or full formula semantics. |
| D10 Redokun | Blocked → With loss | D88 provides stable editable ranges for local exchange. Export and reimport XLIFF with reviewed matches and copyfit. D66 allows admitted local models at L2 but gives no named model parity. Online memory, service drafts and collaboration stay closed under D67. |
| D11 MadeToTag | With loss | D30 and D90 back typed structure repairs. D103 covers only the entry’s own byte output. The native writer bounds tagging, style mapping and PDF/UA coverage. Unattended server production is outside the offer. |
| D12 WoodWing Studio | Blocked | D67 refuses the editorial service. Hooks have no authority to replace Save or enforce editorial checkout. Offline D68 licences do not provide managed deployment. |

### Recommended inventory additions

| Add or update | Detail |
|---|---|
| Add XMPie uCreate Print | Variable-data proofs, per-record layout and production print. |
| Add WoodWing Studio | Editorial checkout and server-managed assets. |
| Add Multi-Find/Change | Reusable sequences of find-and-change queries. |
| Add built-in Math Expressions | Baseline for editable MathML and native placement. |
| Update DC053 | Rename Suitcase Fusion to Connect Fonts. |
| Flag DC012, DC016, DC017, DC019 and DC072–DC080 | Record the study's support or current availability caveats. |

## 9. First five proofs

After FilmCraft F5, follow the [text comparison](../roadmap.md#the-text-pair).
Reuse the frozen coverage artifact in step 2. Step 3's checker proof stands on its own.
The catalogue, resumed Job and model cases each require additional evidence.

1. **Records and install.** Preserve unknown records and fallback assets through v5/v6, recovery and native
   copy. Verify install-off, palette placement, removal and inert reopen. Check an old reader refuses unsafe writes.
2. **Object effect and sinks, L1.** Use EffectCraft's unchanged glow on RGB object artwork. Compare high zoom,
   a cropped still and PDF output. Check overprint and spot separation after revocation with a warm render.
3. **Story review and catalogue merge, L2.** Run the WordCraft checker across two threaded frames. Accept a
   tracked fix and undo it once. Link an editable price range, change its interior style, move it and refresh
   with a diff. Check stale anchors, duplicate rows, changed files and saved-location revocation. Prove resumed
   Job undo and replay a capture from one unit. Exercise one admitted local text model on the same review path.
4. **Preflight and imposition, L2.** Share a booklet entry with PdfCraft. Compare preview, native booklet and
   staged PDF/X plates on one pinned plan through the host. Separately read back the byte exporter's
   own output, then inject a file-set failure and
   verify overwrite recovery and receipts. Refuse delivery when a required check has gone unavailable.
5. **Inline equation and chart, L3.** Prove the measured fallback after a font change, copy and reopen without
   the package. Check line breaks, accessible output, named inks and native chart override remapping. Reject a guest mark edit.
