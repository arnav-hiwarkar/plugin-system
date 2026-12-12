# DesignCraft

## 1. Snapshot

This chapter describes proposed plugin support for the page-layout editor. Source observations refer to
DesignCraft `3352c3c78dcbc194b4d59640c127bb1270b41b60`. Code paths are relative to that repo.
The InDesign workflows are from the [study](../../redesign/apps/designcraft.md) and [inventory](../../redesign/apps/designcraft.tsv).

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
| `io.preview` | Placement thumbnail or imposed proof | `crates/ui-egui/src/export_batch_dialog.rs:318` | L2 | M · bound and revision scope |
| `command` | Menu, context and Quick Apply | `crates/ui-egui/src/menus/quick_apply.rs:36` | L2 | L · atomic edit and policy |
| `ui.panel` | Dock Review and Data panels | `crates/ui-egui/src/dock.rs:11,59`, `crates/ui-egui/src/panel_docking.rs:118` | L2 | L · persistence and focus |
| `ui.inspector` | Properties and fields | `crates/ui-egui/src/panels/properties.rs:57,68,120` | L2 | M · spread/item scope |
| `ui.param` | Effect and merge parameters | `crates/ui-egui/src/dock.rs:169` | L2 | M · typed units |
| `ui.page` | Export and preferences pages | `crates/ui-egui/src/export_batch_dialog.rs:318`, `crates/ui-egui/src/dialogs/preferences.rs:171` | L2 | M · delegated sections |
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

Omit `raster.generator` for this offer. Printable texture assets may be placed separately and derived artwork
uses `vector.generator`. Omit `raster.transition`, `motion.modifier` and `expr.function`. Interactive PDF
has native transition options and the chapter has no authorable motion stack. Omit `mesh.effect`,
`material.node`, `paint.brush`, `develop.stage` and `asset.brush` for the page-layout profile.
Omit `audio.effect`, `audio.instrument` and `note.effect`. Placed media stays a document asset.
Printable and anchored content uses the other Element kinds. Omit `element.widget`.

## 3. Document API

Offer the common model and `page`, `text`, `vector`, `image` and `table` families. Scope
tables to document tables and single approved data sources. Offer composition, pagination, named style and
print controls through generated app commands. Keep PDF writer internals private. See [document API](../document-api.md).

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
set or refresh a merge binding and relink from a granted handle. Validate entire scope at commit, including
locked layers, note/cell boundaries, anchors, derived changes and changed paragraphs. Stage reflow, captions,
autosize and guide selection in the draft. Publish document, selection, history and events only after the
final validation. Keep native command behavior for existing callers while extracting the same mutators.

Classify the 577 source IDs as Query, Edit or Job with explicit caller exposure. Only Normal descriptors
enter the guest offer. Enumerate the live registry on desktop, web and headless before publishing.
Check concrete arguments, including sheet paths, book children and nested batch inputs. I/O rows identify
work for a brokered Job to reuse. Keep raw file and print commands, application/permission settings,
script evaluation and recursive dispatch in their existing authorized lanes.
The first 20 candidates below point to registration under `crates/engine/src/cmd/`.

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
| `data.preview` | Query isolated merge preview | `datamerge.rs:76` |
| `data.merge` | Edit or staged job by destination | `datamerge.rs:79` |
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
labels that share offsets. Keep table cells and protected markers separate. Show visible spelling and grammar
findings incrementally and run full-story work as a job. Drop findings after font reload, tracking changes,
reflow, undo, document switch or grant loss. An accepted fix uses the host's tracking-aware path from
`crates/engine/src/cmd/text/edit.rs` with current expected bytes, formatting and scope. It produces one undo step.
The [paired observer study](../../redesign/pair/adapters-design.md#designcraft--review-a-suggestion-against-final-composition)
describes the WordCraft package reused for this proof.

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

For `data.connector`, use approved file bytes or an authorized source snapshot. Normalize finite numbers,
strings, dates, missing values, image handles and stable row keys before passing them to Data Merge.
`DataSource`, `Placeholder` and `MergeOptions` are the native landmarks
(`crates/doc/src/datamerge.rs:115,180,192`). Materialize local L2 output through native frames and tables.
L3 fields retain a source key and snapshot, plus inline geometry or last-good text. Refresh stages all affected
rows and renders candidate pages before the user commits. Each image value resolves its own access.
Schema drift, duplicate keys and layout overrun are reported before any merge outcome is published.
For large jobs produce staged documents and page batches with explicit receipts instead of mutating the live document as it renders.

For an equation `element.object`, prepare glyph runs or paths, advance, ascent, descent, baselines and accessible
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

Refactor saddle stitch and consecutive 2-up into the same native imposition plan accepted from an `io.exporter`
session. Its inputs are immutable page/bleed boxes and layout metadata. Its output specifies sheet sides, cells,
page refs, affine transforms, clips, blank pages, repeat counts, creep and marks. The host validates enclosure,
counts, scaling and bleed/marks, then draws cells through the native PDF pipeline. Keep the physical print dialog
and submission host-owned. Freeze the final plan before preflight and publish only the verified bytes.

| Output route | Source seam and boundary |
|---|---|
| Native, recovery and previews | `crates/format/src/lib.rs:23,36,89`, `crates/engine/src/recovery.rs:642,855,1284`. Version check and opaque records run before compaction. |
| PDF, print and PDF standards | `crates/engine/src/cmd/export/registry.rs:7`, `crates/engine/src/cmd/export/pdf.rs:95,220,226`, `crates/engine/src/cmd/print.rs:13`. Keep tags, output intents, bleed, transparency and overprint. Recheck before save or print. |
| Booklets and imposed outputs | `crates/pdf/src/export/booklet.rs:45,54,74`, `crates/engine/src/cmd/export/registry.rs:40`. Test native and plugin plan rendering through the same writer. |
| Display, PNG and JPEG | `crates/render/src/driver.rs:56,186`, `crates/render/src/lib.rs:89,105`. Profile and alpha enter conversion at encoding. Include UI snapshots and headless raster variants. |
| Separations proof and headless inspection | `crates/ui-egui/src/separations.rs:250,280,306`, `crates/engine/src/cmd/prepress.rs:17`. Use the same PDF-derived ink coverage with recorded print and color settings. |
| HTML and PPTX | `crates/engine/src/cmd/export/formats.rs:148,168`. Carry supported text and native frames. Materialize unsupported effects explicitly and report loss. |
| Text, fixed/reflow EPUB | `crates/engine/src/cmd/export/formats.rs:211,305,336`. Resolve logical story order, anchors, links and fonts from final layout. Report nonportable interaction. |
| XML, IDML and snippets | `crates/engine/src/cmd/xml.rs:93,303`, `crates/engine/src/cmd/interchange.rs:28`, `crates/engine/src/cmd/file/snippets.rs:12`. Project typed authored content · report plugin data or effect loss. |
| Batch, Books and Package | `crates/engine/src/cmd/export_batch.rs:377,420`, `crates/engine/src/cmd/book.rs:141,443`, `crates/engine/src/cmd/package.rs:468`. Preflight every version and chapter · confine links, fonts and output roots. |
| Browser download and plugin exporter | `apps/designcraft-web/src/web.rs:37,62`, `crates/engine/src/cmd/export/registry.rs:5`. Use an immutable request, final delivery check and matching picker/download generation. |
| Direct save-as and automation aliases | `crates/engine/src/cmd/file/registry.rs:54,55,56`, `crates/ui-egui/src/control.rs:569,570`. IDML destinations and app export aliases converge on the same representation and gate as their explicit commands. |

Test each format, each return-bytes path and each path that writes directly. Keep cancellation and provider
loss tests after a warm render. Native save preserves unavailable placements. Final format policies warn or
stop before sending bytes to the sink. App-specific checks remain mandatory when a plugin fails.
Run desktop and browser worker proofs with fixed font and linked-resource fixture sets. Browser preflight
must move off the paint path before each new Provider is advertised on web.
Use byte offers on web. Qualify printing through the exported PDF and keep printer setup in the host.
For a book, compose and check each chapter snapshot under its own grants before joining outputs.
Use the final artifact's page map for page-number links and consistent error navigation.

## 5. UI integration

| Surface | Design |
|---|---|
| Review dock | Add a stable Review slot and shared Plugins window at `crates/ui-egui/src/dock.rs:11,59` and `panel_docking.rs:118,1280,1432`. Retain workspace even when a provider is missing. |
| Story | Allow a user-selected replacement of the Story settings body at `crates/ui-egui/src/panels/story.rs:68`. Preserve Story Editor, accept/reject and restore. |
| Properties and Preflight | Append scoped frame sizing and categorized findings at `crates/ui-egui/src/panels/properties.rs:120` and `panels/properties/links.rs:439`. Keep the native preflight count identifiable. |
| Menus and tools | Project entries into menu, canvas context, Quick Apply and toolbar from one catalog (`crates/ui-egui/src/menus/bar.rs:138`, `menus/context.rs:154`, `menus/quick_apply.rs:36`, `toolbar.rs:104,182`). |
| Overlay | Convert display points into spread coordinates with `Xf`, then to page and frame/line space. Clip highlights in normal mode and clear stale ranges (`crates/ui-egui/src/canvas.rs:29,152,279`). |
| Element | Double-click focuses the equation/field editor or chart marks session. Native fallback stays readable without the package. Pointer events in this surface belong to a placement and revision. |
| Status and rows | Use `crates/ui-egui/src/chrome/status_bar.rs:21`, Layer badges and Track Changes as review rows (`panels/layers.rs:124`, `panels/interactive.rs:647`). No timeline slot is needed. |
| Preferences and export | Add bounded options in Preferences and export pages (`crates/ui-egui/src/dialogs/preferences.rs:171`, `export_batch_dialog.rs:318`). Consent, final output confirmation and native color/print authority stay in host chrome. |

The kit draws widgets and owns the single event delivery. DesignCraft chooses one scroll owner per panel
and supplies the current theme and font setup. Keep the exact issue reason and whitespace diff accessible
with keyboard and screen reader. Compare accepted suggestions against the highlighted story range after
line reflow. See the [UI contract](../ui.md) and [slot audit](../research/ui-audit.md#designcraft--plugins-designcraftcratesui-eguisrc).

## 6. Persistence

Put placement records in a versioned extension section of the native payload keyed by item, stable story anchor
or document-owned binding identity. User-owned state stays under its placement. Use a native item or stored
inline fallback with exact metrics, accessible expression text, and a content-addressed vector or raster asset.
Store attachment provenance and required fallback assets before compaction. Use host-native reading order and
PDF tags so an accepted structural correction survives removal. Before saving, check references and unresolved
record bounds. The format reader can inspect dependencies without running a package.

The current typed writer rebuilds payload and compacts assets (`crates/format/src/lib.rs:36,41,89`).
Arbitrary unknown data is at risk of loss. Add v6 for plugin-bearing files, read v5 with an empty placement
set, and write v5 only if content fits. Test recovery and autosave as separate writers. An older reader must
refuse edit/save or render the safe rendition. Preserve unknown byte records and fields through import of native
snippets and safe copy. Remap local IDs and anchors deliberately on paste. A failed migration leaves old bytes
and fallback intact. Clear live findings and proposals on reopen. Grants, checked live sources and font
activation are session or profile state. See [persistence](../persistence.md).

Book/chapter output binds each chapter to its own document revision. The local code audit verified no
collaboration protocol for plugin state here. Keep placements document-local. For review imports use stable
page and story anchors with conflict reporting. Treat synchronization as a separate integration proof.

## 7. Required changes to the app

Sizes are handwritten code estimates. S <200, M <800, L <2,500 and XL ≥2,500 lines. Keep data parsing,
host-call enforcement, UI views, package management, generic jobs and staged output machinery in the kit.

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
    matching layout/export after uninstall. Ship an explicit unsupported-format result where a fallback loses required semantics.
12. **L · `crates/engine/src/script.rs`, `cmd/scripts.rs`, control and MCP.** Absorb supported bounded
    recipes as `asset.macro` plus the kit's typed command transaction. Retire app-private executable
    extension dispatch. Retain native internal automation only through its own scoped identity. Test script
    rollback parity, recipe reuse and refusal of recursive/unchecked dispatch from a guest.
13. **L · `apps/designcraft-web`, `crates/ui-egui/src/preflight_worker.rs`.** Wire worker execution,
    brokered byte input and stale result handling. Compare font-substitution and issue anchors across desktop
    and browser, including a worker fault and open of a newer document.

## 8. Reference plugins

Counts are design judgments for the inventory's sampled workflow at the first full level. Partial means a
useful local equivalent with a named gap. Blocked means the core needs an unsupported service, authority
or stage. Core launch leaves brokered network off. Rows list connectivity and offline behavior where relevant.
Document API labels are **common**, **family** and **app**. R is `document.read`, P is `document.propose`,
E is `document.edit`, F is `files`, M is `media.read`, B is `background`. Rights are scoped to the
selected content, document or authorized files as the row requires. A dash means no compute pass.

| Sample | Kinds | Compute by part | Document API | Rights and offline behavior | Result |
|---|---|---|---|---|---|
| DC001 InData (Em Software) | `data.connector`, `job`, `command` | kernel rules · graph compose | family text/page/table | F + R + E | L2 · Local record flow |
| DC002 InCatalog (Em Software) | `data.connector`, `element.field` | — | family table/text | F + R + E · network/native for database tier · spreadsheet offline | Partial · External database refresh |
| DC003 Xtags (Em Software) | `io.importer`, `io.exporter` | kernel tagged parse | family text | F + R + E | L2 · Mapped styles and tagged stories |
| DC004 WordsFlow (Em Software) | `data.connector`, `command` | — | family text + app | F + R + E | L2 · Picked-file refresh and conflicts |
| DC006 EasyCatalog (65bit Software) | `data.connector`, `element.field`, `ui.panel` | kernel normalization · graph compose | family table/text/page | F + R + E · reviewed local write-back via F | L3 · Keyed editable placeholders, source and page diffs |
| DC007 EasyCatalog Pagination Module (65bit) | `data.connector`, `job`, `command` | graph paginate | family page/text/table + app | F + R + E | L2 · Batched catalogue generation |
| DC010 EasyCatalog Enterprise Data Provider (65bit) | `data.connector`, `job` | — | family table | network + F · picked export offline | Partial · Live PIM and DAM refresh |
| DC012 BarcodeMaker 2D (Teacup Software) | `vector.generator`, `element.field` | kernel barcode paths | family vector/table | R + E + F | L3 · Field evaluated per approved row |
| DC015 Data Merge (InDesign built-in) | `data.connector`, `command`, `io.exporter` | graph compose | family page/text/table + app | F + R + E | L2 · CSV and scoped image insertion |
| DC016 ProWORX Imposition (Mark Andy) | `io.exporter`, `job` | kernel sheet placement · graph PDF draw | family page + app | F + R | L2 · Validated repeat and marks |
| DC017 Imposer11 (Sterling Computing) | `io.exporter`, `command` | kernel plan · graph draw | family page + app | F + R + E | L2 · Editable sheets or print artifact |
| DC020 Quite Imposing Plus (Quite Software) | `io.importer`, `io.exporter` | kernel PDF sheet mapping | family page + app | F | Partial · Layout-page subset · foreign raw-PDF imposition requires a PDF host |
| DC021 Output Factory (Zevrix) | `io.exporter`, `job`, `hook.check` | graph render | app | F + R | Partial · Automated file output offline · actual print submission stays host-owned |
| DC023 MadeToPrint (axaio) | `io.exporter`, `job`, `asset.macro` | graph render | app | F + R | L2 · One-click print preparation and exports |
| DC025 MadeToTag (axaio) | `doc.checker`, `command`, `io.exporter` | kernel structure checks · graph PDF | family page/text + app | R + P + E + F | L2 · Native reading order and tagged output |
| DC026 Typefi Designer plug-in (Typefi) | `data.connector`, `command`, `job` | kernel XML parse · graph compose | family page/text/table | F + R + E | L2 · Local rules-driven template composition |
| DC027 Typefitter (Typefi) | `job`, `command` | graph compose trials | family text/page + app | R + E | L2 · Bounded copyfit trial |
| DC028 AutoFit (Typefi) | `ui.inspector`, `command` | — | family page + app | R + E | L2 · Native frame autosize |
| DC029 MathTools (Movemen, sold by Typefi) | `element.object`, `io.importer`, `io.exporter` | kernel MathML parse/layout · graph paths | family text/vector | R + E + F | L3 · Durable equation metrics and accessible fallback |
| DC031 in5 (Ajar Productions) | `io.exporter`, `job` | graph draw | family page/text + app | F + R | Partial · Static HTML offline · interactive equivalence limited by target mapping |
| DC035 TextExporter (Rorohiko) | `io.exporter` | — | family text | F + R | L2 · Logical reading-order output |
| DC037 PDF2DTP (Markzware) | `io.importer` | kernel PDF read · graph fallback | family page/text/vector | F + E | Partial · Editable supported content with fidelity omissions |
| DC040 InPreflight (Zevrix) | `doc.checker`, `ui.panel`, `job` | kernel rules | common + app | R + P + F | L2 · Package and issue navigation on checked snapshots |
| DC043 LinkOptimizer (Zevrix) | `job`, `command`, `io.codec` | graph resample/color · kernel encode | family image + app | R + M + F + E | L2 · Staged replacement assets and identity check |
| DC045 PitStop Pro (Enfocus) | `doc.checker`, `io.exporter` | kernel PDF analysis · graph proof | family page + app | F + R + P | Partial · Inspect staged PDF · general editing needs a PDF host |
| DC046 Preflight panel (InDesign built-in) | `doc.checker`, `ui.status` | kernel profile checks | common + family page | R + P | L2 · Native and plugin checks visible separately |
| DC053 Suitcase Fusion auto-activation (Extensis) | `asset.source`, `hook.event` | native manager bridge deferred | family text + app | F · native for qualified bridge · picked faces offline | Partial · External manager activation |
| DC055 Accessibility for InDesign | `doc.checker`, `ui.overlay` | kernel semantic tests | common + family page/text | R + P | L2 · Native tags and report |
| DC062 FindChangeByList (sample script) | `command`, `asset.macro` | kernel bounded find | family text + app | R + E + F for rules | L2 · One reviewed and undoable replacement batch |
| DC064 GREP Query Manager (Peter Kahrel) | `ui.panel`, `command` | kernel bounded regex | family text + app | R + E | L2 · Persist checked queries and style operations |
| DC068 IndexMatic (Indiscripts) | `job`, `io.exporter`, `command` | kernel index logic | family text/page + app | R + E + F | L2 · Index with stable anchors and XML |
| DC071 BookBarcode (Indiscripts) | `vector.generator` | kernel barcode paths | — | none for pure inputs | L1 · Host-native vector shape fallback |
| DC072 Cross-References PRO (DTP Tools) | `cite.source`, `element.field`, `command` | kernel reference resolution | family text/page + app | R + E + F across chosen chapters | L3 · Cross-chapter PDF links and fields |
| DC073 Active Tables (DTP Tools) | `table.function`, `element.field`, `command` | kernel cells · graph dependency order | family table/text | R + E | L3 · Calculated cells and inline result |
| DC078 Power Styles (DTP Tools) | `doc.checker`, `command` | kernel classification | family text/page | R + P + E | L2 · Consolidate styles with native undo |
| DC089 APID ToolAssistant (Rorohiko) | `hook.event`, `command` | — | common + app | R + E + B if unattended | Partial · Restricted event recipes · arbitrary scripts unavailable |
| DC090 JSXGetURL (Rorohiko) | `job` | — | — | network · no offline URL retrieval | Blocked · Broker disabled and arbitrary script bridge closed |
| DC094 Redokun | `text.completion`, `io.importer`, `io.exporter` | — | family text/page | network for service · F + R + P + E for picked round trip | Partial · Online collaboration missing |
| DC095 Translation AIgent for InDesign | `text.completion`, `asset.model`, `ui.panel` | graph host inference and compose | family text/page | network for server · R + P or F for local review | Partial · Local model and copyfit equivalent, without service |
| DC100 priint:suite | `data.connector`, `element.field`, `job` | kernel mappings · graph compose | family table/page | network for PIM · F + R + E local snapshots | Partial · Live PIM reconciliation |

All 100 rows, grouped by first full level or by remaining gap. The ranges are inclusive.

| Result | Count | Inventory IDs (DC) |
|---|---:|---|
| L0 | 0 | — |
| L1 | 1 | 71 |
| L2 | 59 | 1 3-4 7-9 11 13 15-19 23 25-28 35 39-41 43 46-50 52 55-57 59-65 67-70 74-88 93 |
| L3 | 5 | 6 12 29 72 73 |
| Partial | 34 | 2 5 10 14 20-22 24 30-34 36-38 42 44-45 51 53-54 58 66 89 91-92 94-100 |
| Blocked | 1 | 90 |

Partial coverage includes off-host PDF editing, proprietary import fidelity, hot-folder service automation,
physical submission, font-manager hooks, raw scripts and multi-document edits. DC005, DC014, DC033–034 and
DC097–099 keep offline snapshots or picked-file outputs. Remote updates or publication require `network`.
DC030 uses a picked equation graphic. DC051 stages a renamed copy and proposed relink. DC058 accepts alt text
and can create a reviewed copy with metadata. DC066 can report across picked documents and commit per document.
DC090 has no equivalent offline URL fetch. Case counts grant no script or network access.

The inventory has no Grammarly or spelling product row. A portable Grammarly-class offline fixture uses
`text.checker`, `asset.dictionary` and optional `asset.model` with kernel scan or host graph inference,
family `text`, scoped R + P and L2. Online rewrite uses `text.completion` and requires `network`.
Expose suggestions and their missing context explicitly. Native Accept owns the text change.

## 9. First five proofs

1. **Standard object effect, L1.** Use the same glow package as EffectCraft and FilmCraft on RGB object artwork
   inside a spread. Compare high zoom, cropped still and PDF raster segment. Verify deliberate refusal of unsupported ink intent.
2. **Offline checker, L2.** Run the unchanged WordCraft package on a repeated word split across threaded frames.
   Accept a tracked change, undo and redo it. Reflow or change font before a second acceptance and reject it.
3. **Local merge, L2.** Run a picked JSON source with late duplicate key and missing image cases. Compare
   good source output to CSV and cancel a large pagination job before publication.
4. **Imposition and preflight, L2.** Combine a local rule with an n-up plan. Prove native booklet parity and
   output refusal after a previously green plugin rule becomes unavailable.
5. **Inline equation, L3.** Reuse DeckCraft's proposed equation package if both implement the same portable
   inline contract. Compare measured breaks, reopened fallback and accessible export. Exercise unknown state.

## 10. Risks and open questions

- **Draft isolation.** Compare complete pre/post state on returned error after a smart reflow and journal attempt.
- **Text anchor ambiguity.** Run a shaped fixture with repeated offsets, hidden notes, tables, UTF-8 and thread breaks.
- **Cache invalidation.** Compare display, uncached compose and staged export after a wrap, font or rule revision changes.
- **PDF print fidelity.** Inspect tagged order, spot plate coverage, overprint and PDF/X output intent independently.
- **Book and data scale.** Measure peak memory, failure recovery and publication throughput on a generated publication.
- **Browser font and worker parity.** Compare normalized findings with explicit font sets and kill a worker mid-review.
- **Legacy recipe migration.** Inventory script-only behavior and record a passing replacement or explicit inert outcome per case.
- **Old readers.** Test older release opening a v6 document and recovery before allowing plugin-bearing saves.

## Spine change requests

- Define a versioned measured inline fallback for `element.object` and `element.field` that survives reflow,
  with advance, ascent, descent and accessible text available without executing the entry.
- Confirm how an `io.exporter` can return a typed imposition plan for the native writer and receive a bounded
  staged PDF artifact for checks. Printing and final PDF validation remain host duties.
