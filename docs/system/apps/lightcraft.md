# LightCraft

12 December 2026 · Design, not yet built · App chapter of `docs/system/`, under [the spine](../00-spine.md)

**Revision 2 · 12 December 2026.** Applies D12, D14–D16, D24, D33, D42, D51, D56–D61, D63–D68, D73, D75–D80, D92,
D95, D97–D99, D102 and D105, the names of revision 2 and the rows of needs/CONTRADICTIONS.md that name this file
(X-020, X-056, X-057, X-058, X-064, X-074, X-088, X-097, X-102, X-103, X-104, and the "originals" and raw-point
notes). Section 2 now holds the whole offer; section 3 uses the nine `catalog` operations of D73 and moves the rest
to `app.lightcraft.library@1`; section 7.3 says where each revision 2 seam lands; section 8 recounts coverage against
the checked study; section 9 (was "The first five plugins to prove") lists the first work packages. The spine change
requests are removed: D14, D16, D15 and D12 answered all four.

LightCraft is the Craft photo library and RAW developer; its reference ecosystem is Lightroom Classic's. Its
"document" is a catalogue of photos, each with a develop recipe, so most of its plugins edit records in batches and
deliver files, and a smaller set adds image-processing stages to the develop pipeline. Nothing here is built.
Shared contracts are in [adapter.md](../adapter.md), [document-api.md](../document-api.md), [ui.md](../ui.md),
[persistence.md](../persistence.md), [compute.md](../compute.md), [engine.md](../engine.md),
[kinds.md](../kinds.md), [permissions.md](../permissions.md) and [limits.md](../limits.md).

Paths are relative to the LightCraft repo at upstream `97d2fe48064c` (mirror `plugins-lightcraft`, branch
`plugin-system`). Line numbers were read from source on 12 December 2026 or come from
[app-seams.md](../research/app-seams.md) at the same commit. No build, run or benchmark was done.

## 1. Snapshot

| Fact | Value | Source |
|---|---|---|
| Crates | `catalog codecs color denoise denoise-core develop engine faces fetch film geocode geom gpu inpaint lensdb mcp merge meta pipeline preview raster raw scenes segment slideshow sysmem testkit ui-egui wincolor` | `crates/` |
| Apps | `lightcraft`, `lightcraft-cli`, `lightcraft-web` | `apps/` |
| craft-libs pins | Four revisions. UI at `cbb530cb7ab9`, develop at `b2d2a1e948c4`, nightly at `8945bdb09b36`, naming at `5f82a8131760`. [Seven duplicated packages](../research/delivery-review.md#host-lock-inventory) | `Cargo.toml:13–32,53` and `Cargo.lock` |
| egui, wgpu | egui 0.37.0 fork `07c20531f897`; wgpu 30.0.1 | `Cargo.toml:225`, `Cargo.lock:10582` |
| Web build | Own worker startup and font boot | `apps/lightcraft-web/src/web.rs:998`, `workers.rs:240` |
| Commands | 433 distinct literal ids by the app-seams scan; `CommandSpec` with enablement, journal and explicit-target flags | `crates/engine/src/cmd.rs:61,158,208` |
| Catalogue | `Catalog` of `Photo { id: PhotoId, source, meta: Meta, rating, flag, label, develop: Arc<DevelopSettings>, versions, history, … }`, `Album` (manual and smart, `Filter` and `Sort`), `Stack` | `crates/catalog/src/model.rs:10-18,337,361,365,734`, `query.rs:21,108` |
| Library folder | One folder per library holding the catalogue store | `crates/engine/src/import/files.rs:207` `library_dir_of` |
| Store | File-backed journal, format 17; ops are `Op` (about 38 variants, including `Batch`); a newer journal is refused (`Newer`) | `crates/catalog/src/journal.rs:127`, `lib.rs:78,95,284`, `store.rs:155` |
| Recipe | `DevelopSettings` (schema 1, `#[serde(default)]`, no unknown-field map): process version, profile, white balance, light, curves, mixer, grading, effects, detail, optics, geometry, crop, masks, spots | `crates/develop/src/settings.rs:9,180-230` |
| Process versions | 15 processes, latest V18; stage order depends on the process | `crates/develop/src/settings.rs:140,157` |
| Masks | `Mask { components: Vec<MaskComponent>, adjust: LocalAdjustments }`; shapes Brush, Linear, Radial, ColorRange, LuminanceRange, DepthRange, Subject, Sky, Background, Object, Prompt, People, Landscape | `crates/develop/src/settings.rs:1177,1268` |
| Undo | `Session::commit(label, Op)` with reversible ops; `merge_undo` and `undo_step`; an interactive adjustment is begun, ended or cancelled; `UndoEntry` records residual sidecar work | `crates/engine/src/lib.rs:177,847,1031,1197,1621-1677` |
| Atomicity | A failed `Batch` can leave part applied (`PartlyApplied { cause, remaining }`) | `crates/catalog/src/lib.rs:84,863-896` |
| CPU pipeline | Scene-linear Rec.2020 source, five stages: geometry; scene-linear (WB, exposure, dehaze, local tone, clarity, masks); tone map; colour; display. Spatial parameters are relative to the long edge | `crates/pipeline/src/lib.rs:1-23` |
| Render entry | `render`, `render_cached` with `StageCache`; `SourceInfo`, `RenderRequest` | `crates/pipeline/src/lib.rs:110,191,374,810,816` |
| GPU pipeline | `render_display` with device-resident `GpuStages` beside the CPU `StageCache` | `crates/gpu/src/lib.rs:662`, `crates/gpu/src/render.rs:20-35` |
| RAW decode | `crates/raw` with a demosaic step before the scene-linear source | `crates/raw` |
| Previews | Memory LRU over a disk cache, keyed by 128-bit SipHash of content, settings hash, process, profile, lens and decoder | `crates/preview/src/lib.rs:46`, `crates/engine/src/media/session.rs:200` |
| Export | `prepare_batch`, `PreparedExport::run`, `run_batch` with `export_parallelism`, `AfterExport`; JPEG, PNG, TIFF, PSD, WebP, AVIF, JPEG XL, DNG, original | `crates/engine/src/export/prepare.rs:163,175,306,422,493`, `batch.rs:22-38`, `options.rs:5-20` |
| Merges | `merge.hdr`, `merge.hdrBatch`, `merge.panorama`, `merge.hdrPanorama` | `crates/engine/src/cmd/merge.rs:46-84` |
| External edit | `photo.editExternal` | `crates/engine/src/cmd/convert.rs:343,392,794` |
| Backup | `file.backupLibrary` | `crates/engine/src/cmd` |
| XMP | Sidecar naming and lookup, parse, merge, write the packet | `crates/engine/src/sidecar.rs:81,209,340,791` |
| Built-in AI | Denoise models, segmentation masks, faces, inpaint; model download commands reach the network | `crates/denoise`, `crates/segment`, `crates/faces`; `denoise.models.download` |
| Existing plugin system | None. Presets, LUT and DCP profile imports, mask effect files and the Lightroom catalogue importer are data paths | `cmd/preset_files.rs:15`, `cmd/lut_profiles.rs:127`, `cmd/dcp_profiles.rs:98`, `cmd/mask_effect_files.rs:462` |

Two facts shape this chapter. The catalogue already has typed, reversible ops and a journal, so a plugin batch maps
onto `Op::Batch`; but a batch can stay partly applied today, and that must change before plugins write. And the
pipeline is one CPU reference with a GPU twin and a process-versioned stage order, so plugin stages attach at named
points inside it, never as free filters around it.

## 2. The offer

The offer is the truth (D27); this section is its only statement in this chapter. Each row is offered at the named
level or not at all (D95). LightCraft publishes `offers/lightcraft.desktop.json` and `offers/lightcraft.web.json`
(D105); apply the last column and the [platform gates](../adapter.md#61-what-an-app-publishes) to each web row. A develop stage is a slot for `raster.effect` and
`color.transform`, not a kind (D16). Grades: S bounded projection, M adds a catalogue or lifecycle hook, L crosses
editing, persistence or evaluation, XL changes scheduling or fidelity.

### Kinds hosted

| Kind | Slot, in user terms | Mirrors | Level | Grade and reason | Web |
|---|---|---|---|---|---|
| `raster.effect` | RAW sensor and camera points under `raw@1`, before the oriented source | `crates/raw/src/lib.rs:341–427` | L1 | XL. Preserve calibration and process order | Only with equivalent decoder and worker proofs |
| `raster.effect` | Develop › Plugin stage at the **input** point (before geometry: inversion, denoise, deconvolution) | `crates/pipeline/src/lib.rs:7-9,810` | L1 | XL: source space, proxies, CPU and GPU twins | Same |
| `raster.effect` | Develop › Plugin stage at the **scene** point (after local adjustments, before tone map: bloom, halation, scene looks) | `lib.rs:10-12` | L1 | L: scene-linear, process order | Same |
| `raster.effect` | Develop › Plugin stage at the **display** point (after display encode: film emulation, grain-like looks) | `lib.rs:14-15` | L1 | M | Same |
| `raster.effect` | Masking › New mask › Plugin: a component whose only output is `coverage` (D11, D46) | `MaskShape` `settings.rs:1177`; `panels/masking.rs:96,1477` | L1 | L: mask cache, refine, invert | Same |
| `raster.effect` | Export › Post-processing stage, an export-only slot (after resize, before encode: border, caption, device crop, keying, output sharpening) | `export/prepare.rs:306`; `export/encoding.rs:127` | L1 | M: not saved in the catalogue | Same |
| `color.transform` | Profile browser (creative profiles) and the input, scene and display points | `Profile` `settings.rs:190`; `cmd/lut_profiles.rs:127` | L1 | M | Same |
| `io.importer` | Import dialog sources for formats the app cannot decode | `cmd/library/import.rs:28,115` | L2 | M | Same |
| `io.exporter` | Export format list and local publish targets | `export/options.rs:5,56`; `cmd/export.rs:13,50` | L2 | L: metadata, size limits, multi-file publication | Same |
| `io.codec` | Decode and encode registry shared by import, previews and export; a RAW decoder is a codec (D80) | `crates/codecs` | L2 | M | Same |
| `io.preview` | Thumbnails for formats without a renderer (`FilePreview`, D104) | `crates/preview` | L2 | S | Same |
| `doc.checker` | Library filter "Problems" and the pre-export check | `export/prepare.rs:163`; `panels/library_problem.rs` | L2 | S | Same |
| `asset.source` | Import dialog sources and a Sources section of the left panel: local folders and packs; a fetched item is imported into the catalogue (D95, X-056) | `cmd/library/import.rs:28`; `panels/left.rs` | L2 | M | Same |
| `ui.decorations` | Grid, loupe filmstrip and list badges per photo (D33, X-104) | `panels/grid.rs:1414`; `thumb.rs:438`; `panels/strip.rs:73` | L2 | S | Same |
| `command` | Menus, grid and filter-bar context menus, keyboard search, user buttons | `menus.rs:100`, `menus/ui_commands.rs:31,61`, `panels/grid.rs:1414`, `panels/filterbar.rs:146` | L2 | M | Same |
| `job` | Activity lane with progress, pause, Resume and cancel | `crates/engine/src/activity.rs:31,87`; `panels/activity.rs` | L2 | M | Same |
| `hook.event` | After import, after export, selection changed, catalogue changed, files arrived in a saved location the user started watching this session (D64) | `import.rs:115`; `prepare.rs:493` | L2 | M | Same |
| `hook.check` | Before export, before delete, before catalogue close | `prepare.rs:163`; `photo.delete` | L2 | S | Same |
| `hook.timer` | Timers with `background` | `library.autoImportScan` | L2 | S | Same |
| `ui.panel` | Library or Develop dock panel | `docking.rs:21,68,672,777` | L2 | M: closed serialized `Panel` enum and `DOCKING_VERSION` | Same |
| `ui.inspector` | Right panel section for the selected photos | `panels/right.rs:38`; `panels/edit/sliders.rs:333` | L2 | M | Same |
| `ui.param` | Custom editor for a stage's parameters | `panels/edit/sliders.rs:333` | L2 | M | Same |
| `ui.page` | `dialog` slot (stage designers bound to a placement, D78), import and export dialog pages, Settings page | `dialogs.rs:1970`; `dialogs/settings.rs:76,129` | L2 | M: bound page and host preview | Same |
| `ui.status` | Bottom bar item | `panels/bottombar.rs:41` | L2 | S | Same |
| `ui.overlay` | Passive marks on the loupe: guides, grids, readouts | `panels/detail.rs:171`; `panels/crop_overlay.rs`; `panels/layout_overlay.rs` | L2 | M | Same |
| `tool.pointer` | Loupe tool (crop helpers, sampling, mask and point tools) | `state/view.rs:106`; `panels/masking.rs:1477` | L2 | L: original, oriented and crop spaces | Same |
| `element.field` | Plugin-owned per-photo values shown in Metadata, searchable, with a text fallback (X-057) | `Photo` `model.rs:337`; `query.rs:21` | L3 | M | Same |
| `asset.preset` | Develop, export, metadata and keyword-set presets: one payload with optional stages, `PresetMode::{Merge, Replace}`, amount `preset.amount` (0 to 2) (X-074) | `cmd/preset_files.rs:15`; `cmd/export.rs:13`; `metadata.savePreset` | L0 | S | Same |
| `asset.lut` | Profile browser as a LUT profile | `cmd/lut_profiles.rs:127` | L0 | S | Same |
| `asset.model` | One verified graph and weights per asset, qualified independently for each consumer under D123. Native denoise and face models need separate qualification | `denoise.models.install` | L0 | S | Not offered |
| `asset.template` | Print and slideshow templates | `print.template.import`, `slideshow.templates.import` | L0 | S | Same |
| `asset.dictionary` | Keyword vocabularies with the vocabulary profile and merge rules of D73 (X-057) | `keyword.import`; `panels/keyword_list.rs` | L0 | S | Same |
| `asset.keymap`, `asset.theme`, `asset.workspace`, `asset.locale` | Shortcuts, theme, layout, language | `shortcuts.rs:30,92`; `theme.rs:38` | L0 | S | Same |
| `asset.shader` | Becomes a stage `raster.effect` (X-058) | as above | L1 | S once L1 exists | Same |

**Not hosted, confirmed against kinds.md.** `raster.generator`: no generated photos; contact sheets are jobs.
`raster.transition`: slideshow transitions stay host-owned. `raster.blend`, `vector.*`, `mesh.effect`,
`material.node`, `asset.mesh`: no layers, vectors or meshes. `paint.brush`: mask brushing is a host stroke.
`motion.modifier`, `expr.function`, `table.function`, `audio.*`, `note.effect`, `asset.bank`: no such content.
`text.checker`, `text.completion`: captions are short; translation is a command with a local model. `geometry.snap`,
`cite.source`, `data.connector`: tracklogs and vocabularies arrive through the file picker. `ui.lane`: the filmstrip is
a collection, not a timeline. `element.object`, `element.widget`, `element.chart`: no canvas content.
`asset.palette`, `asset.gradient`, `asset.brush`, `asset.pattern`, `asset.macro`, `asset.snippet`, `asset.font`: no
matching content (X-058).

### Extension offers

| Extension | On which kinds and slots | Level | Web |
|---|---|---|---|
| `raw@1` | `raster.effect` before the ordinary input point. `SensorCodes` and `CameraLinear` require separate process offers (D142) | L1 | Same |
| `extent@1` | `raster.effect` in the export post-processing slot only: a new output grid (D12) | L1 | Same |
| `interact@1` | `raster.effect` at the three develop points, on the loupe: control points, film-base picks, radial handles (D42, X-103) | L1 | Same |
| `gpu-compute@1` | `raster.effect` at the develop points and mask components | L1 | Not offered |
| `inference@1` | Develop effects and mask components (`inference.infer`), and `command`, `job` and `doc.checker` (`cx.services().infer`) (D66) | L1 for Processor nodes, L2 for Session entries | Not offered |
| `taps@1` | `ui.panel`, `ui.page`: the loupe view at a reduced rate under `media.read` | L2 | Same |
| `preview@1` | `command` with a bound page or question | L2 | Same |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job` | L2 | Same |
| `chain@1` | `io.exporter`: watermark, caption, metadata policy and resize filters over another exporter's staged output (D75) | L2 | Same |
| `app.lightcraft.library@1` | `command`, `job`, `ui.panel`, `ui.page`, `hook.event`: catalogue edits of §3. Commands and Jobs only for host file actions | L2 | Catalogue edits only until file backend qualification |

**Refused, against kinds.md.** `temporal@1` is not offered (X-064). LightCraft has no clip time: a photo is a still,
and a sequence of photos is a catalogue order, not the bound input at other times. Time-lapse and bracket tools read
the photos they need through a Job with `cx.pixels` and `cx.stats` over pinned versions (D79). Offering `temporal@1`
here would change its meaning across hosts.

**Added beyond kinds.md.** `ui.decorations` (kinds.md omits LC; X-104 and D33 give item badges to it).
The registry includes `interact@1` and `gpu-compute@1` on the stated stages. `app.lightcraft.library@1` is new.

## 3. Document API

### Families offered

LightCraft offers the `catalog` family of [document-api.md §7.12](../document-api.md#712-catalog) (D14, D73), with
exactly its nine operations, `tx.items_patch`, the published metadata and recipe schemas, and the vocabulary profile
of `asset.dictionary`. It is the first host. It also offers the common model in full and its app commands. Anything
only LightCraft needs is in `app.lightcraft.library@1` (D73, X-088).

### Common model outline

Ids are the catalogue's `PhotoId`, `AlbumId` and `StackId` (`crates/catalog/src/model.rs:10-18`), wrapped in
handles bound to the catalogue instance and its generation, so a switched catalogue invalidates every handle.

| Node type | Key properties |
|---|---|
| `catalog` | name, photo count, generation |
| `folder` | path label (never a path), photo count, missing state |
| `album`, `album.smart` | name, parent, order, cover, rules (typed `Filter` and `Sort`), revision |
| `stack` | members, top, collapsed |
| `photo` | file name, kind, format, size, capture time, rating, flag, label, availability (`Original`, `ProxyOnly`, `Missing`), keywords, metadata fields by schema key |
| `photo.version` | develop recipe (typed sections from `DevelopSettings`), process version, name, current flag; zero is a display position only |
| `photo.history` | steps with labels, cursor |
| `mask`, `mask.component` | name, visible, invert, shape and its parameters, local adjustments |
| `keyword`, `person` | name, parent, synonyms, export flag; regions on photos |

**Sensitive fields (D15, D97).** Location coordinates, people and face regions, and contacts in rights metadata are
readable only by an entry that names them; each named field gets its own consent line. Writing any of them needs the
sensitive scope on `document.edit`, shown at consent. Data an entry derives from pixels about people (face
signatures, embeddings) is declared by the entry, lives only in its scoped store (D65), is cleared with it and leaves
only through a reviewed action.

**Originals (D80).** `media.read` gives developed or source pixels, never the bytes of an original file. A plugin
that needs the original's bytes gets them through a file grant the user gives (a picked file, read by range, D63).
`raw@1` supplies typed samples only. A RAW decoder is an `io.codec` with a brokered stream.

### Reads in bulk

A library scan reads `query.project::<T>()` pages of plain values (`query.page.rows`, 4,096 rows or 1 MiB a page)
with no handles, so a 100,000-photo scan needs at least 25 pages and holds no handles across them (D57). Handle pages
(`query.page()`, `query.page.handles`, 512) are leased and released at the next page unless pinned. Library-scale
work runs as a Job of units (D58, D106): each unit reads its pages, writes its results into the package's
`cx.store(Scope::Library).index()` (D65) and calls `cx.checkpoint(&cursor)` with a cursor of at most `job.cursor`
(1 MiB). For a paused or interrupted scan require [durable source permission](../permissions.md#job-units-pause-and-resume) before saving a cursor. Resume with fresh handles.

The pinned `Version` in `crates/catalog/src/model.rs:320–328` has a name, creation stamp,
settings and auto flag. Assign persistent identities to the current slot and saved versions
at the format gate. A snapshot gets a new id even with identical settings. Preserve identities
through rename, reorder, undo, compaction and reopen. A different library, relink or source
revision invalidates a pending proposal. Use [saved projection links](../document-api.md#712-catalog)
to join pages. Never save an ordinal, cursor authority or a leased handle in a Job index.

### The nine operations and list edits

| Operation | Maps to | Notes |
|---|---|---|
| `items(library, filter)` | `catalog.query` over `query.rs:21,108` | `ItemFilter` predicates intersect; paged in library order |
| `versions(item)` | `Photo.versions` | Current first; `ReadState` when the original is offline |
| `collections(library)` | `Album` list | Manual and smart kinds; members are paged through `items` |
| `keywords(item)` | keyword links | Ids with hierarchy, labels, synonyms, export flags |
| `rating(item)` | `Photo.rating` | `None` reads as `Empty` |
| `add_version(item, VersionInit)` | `Op::SetVersions` with `develop_op` | `RecipeChange::{Set, Clear, Adjust, Preset}`; a preset amount is `preset.amount` (0 to 2) |
| `membership(collection, MembershipPatch)` | `Op::SetAlbumPhotos` | Manual albums only; smart membership is refused |
| `set_keywords(item, KeywordPatch)` | keyword ops | By id; adding a present keyword is a no-op |
| `set_rating(item, rating)` | `Op::SetRating` | Offered star range |
| `tx.items_patch(&[ItemPatch])` | one `Op::Batch` | Each row lowers to one of the four edits or a property write (`Op::SetMeta`, `Op::SetFlag`, `Op::SetLabel`, a recipe field of the current version through `Op::SetDevelop`), checked against its captured revision |

A transaction is one `Op::Batch`, validated in full before the first op applies, committed as one undo entry, and
acknowledged as durable only after the journal write. A Job's units each commit their own batch into the run's undo
group, so one run is one undo step (D57, D58). A list edit counts as one step against `draft.steps` (1,000) and is
charged by bytes against `draft.bytes` (8 MiB for a Command, View or Tool; 64 MiB in one Job unit).

### `app.lightcraft.library@1`

Generate these [bindings](../sdk.md#77-family-calls) only in LightCraft (D31).
Only edits join the same `Op::Batch`. File actions run outside it. A proposal grants no
additional authority. Hooks and views cannot initiate a derivative or backup.

| Operation | Maps to | Notes |
|---|---|---|
| `develop_patch(version, &[RecipeChange])` | `develop_op` then `Op::SetDevelop` (`lib.rs:1560`) | In-place change of an existing version; `add_version` makes a new one |
| `create_album(spec)` | `Op::AddAlbum` | Manual or smart, with typed `Filter` and `Sort` rules; album cycles checked |
| `stack(items)`, `unstack(stack)` | `Op::AddStack`, `RemoveStack` | |
| `add_mask(version, spec)` | develop patch on `masks` | Includes a plugin component placement |
| `create_keyword(spec)` | keyword ops | Parent, label, synonyms, export flag; a bulk vocabulary is an `asset.dictionary` |
| `add_derivative(sources, staged, relation)` | import path, then `Op::AddStack` | The staged file is published first and verified; the stack commits only after its receipt (D26, D76) |
| `merge(kind, items, params)` | `merge.hdr`, `merge.panorama`, `merge.hdrPanorama` with typed parameters | The host merge, started by a plugin, ending in `add_derivative` |
| `backup_library(location)` | New desktop snapshot action into a saved location (D64) | Started by the user in the current session; the receipt names the archive |

File side effects (sidecar writes, moves, deletes) are never in a plugin batch; they are separate host commands with
their own grants (D26).

### Delivery and derivative adoption

For LC001 use album-id lineage, item, version id and role in a [mirror](../sdk.md#78-files-clipboard-media)
run. Pin the complete selected membership and ancestry. A rename changes the destination.
Keep separate outputs for two albums sharing a photo. Review old removal and new creation
together. Withhold pruning on a partial scan, changed root or incomplete authority. One-off
exports confer no mirror rights.

LC028 uses the export-only extent slot for borders and a chain input for captions. Try
private JPEG encodes in decreasing offered quality order. Measure final bytes including
metadata and keep the first fitting result. Never assume monotonic size. Charge each trial
and stop before publication if the budget runs out or a later filter exceeds the cap.
LC003 needs verification of every metadata carrier under [output policy](../permissions.md#output).
A filter alone cannot promise this for unknown formats.

For LC029 capture ordered (item, version id, revision, original digest, process, recipe
digest) tuples. Fuse matching full-quality renders on a common grid. Pass the sealed result
to `encode_image`, then `library::add_derivative` with a reviewed create-new destination
and relation `Separate` or `StackAbove(source)`. Copy only explicitly approved metadata
from the named source. Verify digest, length, type, grid, profile and decodability on the
published file. Recheck source tuples and stack in a separate catalogue commit. Import
and stack once or neither under the [return journal](../persistence.md#6-export-and-final-output).
Report an unattached file after adoption failure. A retry cannot relaunch or delete it.
Host `merge` uses this path too.

At `97d2fe48064c`, `crates/engine/src/cmd/convert.rs:343–394` already enrols copies
before launch. For plugin-origin Edit in, split off preparation. Send a rendered TIFF or
PSD copy through the configured host action. Adopt once after confirmed return. No raw
original edit, second import or success inferred from focus. Withhold on web.

Desktop has no backup callback (`apps/lightcraft/src/session.rs:249`). The web callback at
`apps/lightcraft-web/src/web.rs:259` is separate. The proposed desktop `backup_library`
requires a user-started snapshot at a flushed revision, a verified archive index and one
reviewed publication. Exclude credentials, configuration directories and originals.
Fail a journal flush before any archive becomes visible.

### App commands

433 ids by the source scan; the adapter enumerates the live registry. Each `CommandSpec` gains an `exposure` field.

| Class | Rule | Examples |
|---|---|---|
| `edit` | Journaled catalogue or recipe change with typed params | `develop.set`, `photo.rate`, `album.addPhotos` |
| `read` | Queries | `catalog.query`, `photo.allMetadata`, `develop.get` |
| `state` | Selection and view | `library.select`, `library.filter` |
| `refused` | File moves and deletes, imports from paths, network (`denoise.models.download`, `map.setEsriKey`, `metadata.downloadPlaceNames`), catalogue switching, preferences. `photo.editExternal` is the host's "Edit in" action, reached only through `cx.edit_in` (D92) | `photo.moveToFolder`, `photo.deletePermanently` |

The 20 most valuable for plugins: `catalog.query`, `develop.get`, `develop.set`, `develop.adjust`, `preset.apply`,
`version.create`, `photo.setMeta`, `photo.rate`, `photo.flag`, `photo.label`, `keyword.create`, `album.create`,
`album.createSmart`, `album.addPhotos`, `stack.group`, `photo.virtualCopy`, `mask.add`, `mask.addComponent`,
`crop.set`, `merge.hdr`.

## 4. Compute integration

### The develop pipeline and its stage points

```text
file ─► raw decode ◄── raw@1 mosaic16 point (sensor pattern, levels, matrices)
  │  ◄── raw@1 camera-linear point (after demosaic)
  ▼
source (scene-linear Rec.2020, oriented, full or proxy)
  │  ◄── input point: raster.effect, color.transform (scene-linear, source coordinates)
  ▼
1 geometry ─► 2 scene-linear (WB, exposure, dehaze, local tone, clarity, masks ◄── plugin mask components)
  │  ◄── scene point: raster.effect, color.transform (scene-linear, output coordinates)
  ▼
3 tone map ─► 4 colour ─► 5 display (gamut map, encode, curves, vignette, grain)
  │  ◄── display point: raster.effect, color.transform (display-referred, output space)
  ▼
preview, loupe, thumbnail, export rendition ─► export point (after resize, before encode) ─► encoder ─► chain filters
```

| Path | Function | What changes |
|---|---|---|
| CPU render | `render`, `render_cached` (`pipeline/src/lib.rs:810,816`) | Run the stage list at each point, in saved order |
| CPU stage cache | `StageCache` (`lib.rs:374`) | One cache slot per plugin stage, keyed by the kit fingerprint plus the upstream stage key |
| GPU render | `render_display` (`crates/gpu/src/lib.rs:662`), `GpuStages` (`render.rs:20-35`) | Graph and shader stages run on the device between built-in stages; a kernel or native stage makes that photo render on the CPU path |
| RAW points | `crates/raw` decode and demosaic | A `raw@1` stage receives `mosaic16` before demosaic or camera linear after it |
| Masks | mask evaluation in stage 2 | A plugin component's coverage plane is cached per photo, version and geometry |
| Previews | `PreviewCache` memory and disk (`preview/src/lib.rs:46`); `variant_key` (`media/session.rs:200`) | Settings hash covers placements; the key adds each stage's package digest, so a package change regenerates thumbnails |
| Cache-only and final renders | `RenderJob` (`media/render.rs:9,65,108`) | Cache-only requests never run a missing stage; final work follows the rendition rule below |
| Export | `PreparedExport::run` (`export/prepare.rs:306`), `run_batch` (`batch.rs:22-38`) | Export point after resize; preflight of [persistence.md §6](../persistence.md#6-export-and-final-output) |
| Print, slideshow, contact sheet | `cmd/print.rs:238,477`, `slideshow_export.rs:55` | Same renders; same rule |
| Edit in | `cmd/convert.rs` `edit_external` | The host action of D92; same rendered copy |

### Missing stages at export (X-097)

A stage that cannot run (missing, off, failed, a different digest) follows
[persistence.md §4](../persistence.md#4-fallbacks-by-kind): rendition or block. Export uses the saved rendition of
that photo and version only when it matches the exact request (size, colour, process, inputs), with a warning the
user acknowledges and a receipt that names the substitution. Otherwise the export blocks for that photo. A stage the
user turned off in the recipe is an authored bypass: it is outside the dependency closure and the export proceeds,
rechecked at publication. There is no "export without missing stages" override.

### Sensor and camera inputs

At `97d2fe48064c`, `crates/raw/src/lib.rs:341–427` applies the first correction list
before normalization, shifts the colour pattern by the active area, applies the second
list, demosaics and applies the third list before default crop and aspect treatment.
The simple path returns unbalanced, unoriented camera RGB. Bind [D142](../compute.md#raw-stages)
to the pre-correction full unsigned sensor or the verified post-crop camera output.
Check balanced and masked paths separately. A proxy and a rendered TIFF cannot serve
the sensor slot. LC092 starts from rendered pixels. LC084 needs independent optics,
graph and linear DNG evidence. The stage cannot replace demosaic. Bind mask components
to photo, version, geometry, input stage and process. Reject circular reads of their own
adjusted output. Feed native combination and inversion once.

### Scene-referred data

The pipeline input is linear Rec.2020, already oriented (`pipeline/src/lib.rs:3-4`). At the input and scene points
the buffer layout is `Layout::Rgba32f`, premultiplied, tagged `scene-linear Rec.2020`, alpha 1, values unclamped
(above 1 and below 0 are legal). At the display point it is tagged with the request's output space
(`RenderRequest::space`). An entry declares which points it accepts; the host refuses a binding at the wrong point
instead of converting.

### Geometry and region of interest

Spatial parameters are fractions of the long edge (`pipeline/src/lib.rs:17-18`). The adapter converts an entry's
pixel-unit parameters per render size, so a 400 px thumbnail and a 60 MP export agree. At the input point the
coordinates are the source's; after geometry they are the output's. A plan declares its reach; the host renders the
visible region of the loupe plus reach, and whole images for thumbnails and export. Develop stages keep the requested
grid (D12). Only the export post-processing slot may change it with [Extent](../sdk.md#512-the-graph-path).
For LC028 translate the original inside a larger canvas, preserving sample spacing. For LC008
check the requested crop and exact delivered dimensions before the encoder starts.

### Per-image recipes

Stage placements live in `DevelopSettings` (new field `stages`, ordered, per point). Copy, paste, sync, presets,
versions, history and virtual copies carry them only after copy paths preserve unknown entries, remap local placement ids and retain blob references. Test each path independently. A
preset that contains a plugin stage records the package id and digest; applying it where the entry is missing adds
the stage as missing, visibly. Packaged profiles and LUTs a preset uses resolve by digest (D73).

Placement data and blobs of a stage are accounted per item in the catalogue (`placement.records`, 16,384 per item)
and carry a source stamp (D59, D61): a new original or a relink marks them stale and the stage is badged.

### Batch and catalogue jobs

- Export batches share the kit compute pool with `export_parallelism` lanes (`batch.rs:31`) and its memory gate;
  the kit's per-call budget counts against the same gate.
- Merges (HDR, panorama, focus) and stack tools are Jobs. A unit reads pinned versions by region with
  `cx.pixels(target, RenderSpec { region, scale, isolate, trim })` and reductions with `cx.stats` (D79), writes its
  result tile by tile with `cx.raster_writer(size, layout)`, and seals it for [separate publication and adoption](#delivery-and-derivative-adoption).
- Catalogue jobs (duplicate finding, indexing, culling) read projections page by page through the session and keep
  their index in the scoped store; they never hold the catalogue lane while the guest runs.

### XMP

`sidecar_packet` (`sidecar.rs:791`) writes the recipe in the `crs` namespace. Plugin stages and plugin values are
written in a separate `craft-plugin` namespace in the same packet; `parse_sidecar_with` (`:214`) reads them back. Other
readers ignore the namespace. A plugin-origin catalogue edit never triggers the automatic sidecar write; the user's
existing auto-write setting applies to it only when the batch includes a separately granted file step.

### Colour, GPU and caches

Colour conversions are host-owned and part of the cache identity. GPU stages share the device of
`crates/gpu`; the kit compute host borrows it ([compute.md](../compute.md)). The CPU path is the reference: a GPU
stage is enabled per entry only after the CPU and GPU results agree within `compute.agreement` on the parity
fixtures.

## 5. UI integration

| Slot | Site | Behaviour |
|---|---|---|
| Develop stages | right panel, `panels/right.rs:38`; sliders `panels/edit/sliders.rs:333` | A "Plugin stages" section per point, generated parameters, drag uses `develop.beginInteraction` and `endInteraction` (`lib.rs:1621,1650`) as the draft path |
| Stage designer | `dialog` slot; opened from the stage row | Placement editor seam: the stage row's Edit button opens the entry's `ui.page` with `cx.open_page(page, Bind::Placement(id))` (D78). The page shows `ui.preview(&Preview { source: PreviewSource::Placement(..), overrides, region, scale })` and the loupe shows the same pending state; OK commits once |
| Item preview | inside pages and panels | `PreviewSource::Item` renders any photo the entry may read, on screen only, with no pixels to the plugin (D78, D79) |
| Masking | `panels/masking.rs:96,1477` | Plugin components in the add-mask menu |
| Loupe handles | `panels/detail.rs:171`; `state/view.rs:106` | Declared handles and `interact@1` handles in original, oriented or cropped coordinates; editable points are never `ui.overlay` (X-103) |
| Dock panels | `docking.rs:21,672,777` | `Panel` gains `Contribution(Key)`; the four serialized names stay; layouts migrate before `DOCKING_VERSION` rises, because `drop_outdated` (`:73`) discards older ones. A panel's staged preview lives until commit, cancel or a catalogue change |
| Presets replacement | `panels/presets.rs` | L3: body replaced under a host-owned header; creation and reset stay native |
| Menus and search | `menus/menubar.rs:1114`; `menus/ui_commands.rs:31` | From the command catalogue |
| Grid and filmstrip | `panels/grid.rs:1414`; `thumb.rs:438`; `panels/strip.rs:73` | Context actions; `ui.decorations` badges, at most `ui.badges.shown` (2) per item; host badges for missing and stale stages |
| Export dialog | `dialogs.rs:1970` | `ui.page` for exporter options, post-processing stages and chain filters |
| Saved locations | Plugins window | Named folder grants per package (D64), listed and removable |
| Status | `panels/bottombar.rs:41`; `panels/activity.rs` | Jobs with Resume, and `ui.status` |

Live preview while a stage editor is open renders the draft on the loupe only; the hover preview arbiter is shared
with the native Presets hover (`docs/redesign/pair/adapters-image.md`, LightCraft). The canvas is not replaceable.

## 6. Persistence

| Place | Today | Change |
|---|---|---|
| Catalogue journal | Format 17, typed ops; unknown develop fields are dropped because `DevelopSettings` has no extra map | Format 18: persistent version identities, `DevelopSettings.stages`, `MaskShape::Plugin`, `Photo.plugin_values` (the `element.field` values), `Op::SetPluginValue`; each placement record follows [persistence.md §2](../persistence.md#2-the-placement-record) |
| Placement blobs | none | Per-item placement blobs in the library folder's managed store, counted per item (D59); shown per library with sizes and Clear |
| Snapshots and compaction | Background checkpoints rewrite the store (`journal.rs:1071,1126`) | Records ride inside the typed fields, so compaction keeps them |
| XMP sidecars and DNG | `crs` namespace | Separate `craft-plugin` namespace |
| Previews | Disk cache by content key | Key includes stage digests; never persisted as truth |
| Renditions | None | The last full-quality render of a photo version with plugin stages is kept as its rendition. Missing stages show it, or bypass with a badge, in previews; final output follows the rendition rule of section 4 |
| Plugin store | none | `Scope::Library` stores in the library folder, `Scope::User` in the app profile (D65); usage, quota and Clear in the Plugins window |

The record codec is the shared one from craft-libs ([persistence.md](../persistence.md)). An older LightCraft refuses a
format-18 journal with `Newer` (`crates/catalog/src/lib.rs:78`): a clear refusal, never silent loss. XMP written by
a new version opens in an old one with the plugin namespace ignored and preserved only if the old writer keeps
unknown namespaces, which is unverified; work package 3 in section 9 tests it. Opening a catalogue runs no plugin
code (D24).

## 7. Required changes

### 7.1 Once in craft-libs

| # | Change | Files | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| C1 | One craft-libs revision before adapter work. Check the [recovered UI](../research/delivery-review.md#recovering-the-locked-ui-files) again after unification | `Cargo.toml`, `Cargo.lock` | S | A single pinned kit and UI stack | `cargo tree` shows one rev; app tests pass |
| C2 | Shared plugin record codec (bounded, opaque, newer-reader refusal) | `L/crates/format` | M (shared) | Journal and XMP records | Property test: records with unknown fields round-trip |
| C3 | Dynamic panel keys and inert placeholders in docking | `L/crates/ui-panels`, `L/crates/behavior` | M (shared) | `ui.panel` | Relaunch without the provider keeps the place |
| C4 | `craft-develop` stage hook if the pipeline moves into craft-libs | `craft-develop` | S | Keeps one pipeline | Not needed while the pipeline stays in `crates/pipeline` |

### 7.2 In LightCraft

| # | Change | Files and modules | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| L1 | Adapter crate `lightcraft-plugin-adapter`; offers `offers/lightcraft.desktop.json` and `offers/lightcraft.web.json` | `crates/plugin-adapter` (new) | M | Everything | Conformance suite; offer snapshot per target |
| L2 | Plugins window and install from file; assets routed to preset, LUT, template, keyword and model importers; `.craftlicence` import (D68); saved locations (D64); store usage | `crates/ui-egui/src/menus`, `cmd/preset_files.rs`, `cmd/lut_profiles.rs`, print and slideshow template commands, `denoise.models.install` | M | L0 | Code-free package with presets, LUTs, a model and a template installs, appears, uninstalls; recipes keep working values |
| L3 | Atomic `Op::Batch`: validate all ops against the catalogue before applying any; apply with inverse ops; no `PartlyApplied` for plugin batches | `crates/catalog/src/lib.rs:84,863-896,1572` | M | All plugin writes | Inject a failure in op 3 of 5: revision, journal and every photo unchanged |
| L4 | Stage points in the CPU pipeline, including the two `raw@1` points: stage list per point, `StageCache` slots, long-edge parameter scaling | `crates/pipeline/src/lib.rs`, new `plugin_stage.rs`, `crates/raw` | L | `raster.effect`, `color.transform` stages | 400 px and full-size renders agree after scaling; reordering stages changes output; a `mosaic16` stage sees the sensor pattern |
| L5 | GPU twin: graph and shader stages on the device between built-in stages; kernel stages fall back to CPU for that photo | `crates/gpu/src/{lib.rs,render.rs}` | L | GPU speed | CPU and GPU agree within `compute.agreement` on parity fixtures; a kernel stage forces CPU and matches |
| L6 | Recipe fields and process rules: `DevelopSettings.stages`, `MaskShape::Plugin`, schema bump, preset and sync carry, presets as one payload with Merge and Replace and amount 0 to 2 | `crates/develop/src/settings.rs`, `crates/engine/src/presets.rs`, `cmd/develop.rs` | M | Saved recipes | Copy, paste, sync, virtual copy and preset apply carry the stage; preset with a missing entry adds a visible missing stage; amount 1.5 extrapolates numeric fields |
| L7 | Plugin mask components and their coverage cache | `crates/pipeline` mask evaluation, `crates/develop` | M | Custom masks | Invert and refine apply to plugin coverage like built-in shapes |
| L8 | Preview and render keys include stage digests; cache-only jobs never run missing stages | `crates/engine/src/media/{session.rs,render.rs}`, `crates/preview` | S | Correct thumbnails | Package update regenerates thumbnails; same-digest reinstall reuses them |
| L9 | Export point, exporter registry, chain filters and publication; rendition or block; same rule in print, slideshow, contact sheet and Edit in | `crates/engine/src/export/{prepare,batch,encoding,options}.rs`, `cmd/print.rs`, `slideshow_export.rs`, `cmd/convert.rs` | L | `io.exporter`, export stages | Cancel before commit leaves the folder unchanged. Require [guarded recovery](../permissions.md#output) after a move. A `Publish::PerItem` batch keeps each photo and its sidecars together with a receipt per file. A missing stage without a matching rendition blocks with the entry name |
| L10 | `catalog` family, `app.lightcraft.library@1`, common model over the catalogue, handles with generation, sensitive-field scope, projection reads | adapter `doc/`, `crates/catalog/src/query.rs:21,108` | L | Panels, commands, jobs | Switching catalogue invalidates every handle; a location read without the named field is refused; a 100,000-photo projection scan holds no handles across pages |
| L11 | Dynamic command descriptors and `exposure` on every `CommandSpec`; plugin commands in CLI and MCP | `crates/engine/src/cmd.rs:61,158,208` | M | `command` | Same refusal from UI, CLI and MCP |
| L12 | Panels, right-panel sections, masking menu, loupe handles and tools, decorations, bound pages, status | `docking.rs`, `panels/{right,masking,detail,grid,strip,bottombar}.rs`, `state/view.rs`, `dialogs.rs` | L | All View and Tool kinds | v1 layout with a hidden panel restores; tool lease cancels on photo change; a bound page's OK commits one undo step |
| L13 | Jobs with units, checkpoints and Resume on `Activity` lanes; hooks after import and export, before export and delete; files-arrived event for a saved location started this session | `crates/engine/src/activity.rs`, `cmd/library/import.rs`, `export/prepare.rs:493` | M | `job`, `hook.*` | A delete veto blocks every delete entry point including queued tasks; an export into a watched folder does not trigger its own import; a paused scan resumes at its cursor |
| L14 | Journal format 18, XMP plugin namespace, `Photo.plugin_values`, per-item blobs | `crates/catalog/src/{journal.rs,model.rs,lib.rs}`, `crates/engine/src/sidecar.rs` | M | Persistence, `element.field` | Round trip through journal, compaction and XMP; old reader refuses format 18 |
| L15 | Derivative import for jobs: published staged file, verification, stack with sources after the receipt | `cmd/library/import.rs`, `cmd/merge.rs` | M | Merges and external processing | A forged return type or a half-written file is refused; a failed publication leaves no stack pointing at an absent file |
| L16 | Web: kit browser runtime in the existing worker setup; web offer without `inference@1`, `gpu-compute@1` and `asset.model` | `apps/lightcraft-web/src/workers.rs` | M | Web parity | Same stage digest renders the same thumbnail on desktop and web within tolerance |

Estimate: adapter about 2,000 lines against `adapter.lines` (2,500); app edits about 5,500 lines, half in L4, L5
and L12. There is no legacy plugin system to remove; the model download commands stay host features, and
`asset.model` adds an offline route.

### 7.3 Where the revision 2 seams land

[adapter.md §3.1](../adapter.md#31-helpers) lists the seams revision 2 adds. Seams LightCraft does not need: motion
and expressions (D70, D71), render queue (D72), the `cad`, `table` and `page` families (D74, D89, D90), temporal
data and simulation (D82, D83), nesting (D84), audio (D85, D86), widgets (D87), text ranges (D88), host services
(D91).

| Seam | Level | LightCraft module or type | Work |
|---|---|---|---|
| Paged reads and list edits (D57) | L2 | adapter `doc/` over `crates/catalog/src/query.rs:21,108`; `Op::Batch` | Projection encoding of `Photo` and recipe fields; `tx.items_patch` lowered to one batch |
| Job units (D58, D106) | L2 | `crates/engine/src/activity.rs:31,87`; `panels/activity.rs` | Units commit into one undo group per run; cursor saved per run; Resume in the activity panel; checkpoints stop on catalogue switch |
| Placement data, blobs and source stamps (D59–D61) | L1 | `DevelopSettings.stages` records; library folder managed store; source identity from `crates/engine/src/import/files.rs` | Per-item accounting; stamp from original identity and size; relink marks stale |
| Picked files and saved locations (D63, D64) | L2 | import dialog `cmd/library/import.rs`; export destinations `export/options.rs`; `library.autoImportScan` | Pickers return broker handles; export presets store location names; the written-files ledger serves publishers and mirrors |
| Scoped store (D65, D97) | L2 | library folder (`library_dir_of`) for `Scope::Library`; app profile for `Scope::User` | Mount sizes, prompts and Clear; sensitivity inherited from named fields; people-derived data stays there |
| Inference (D66) | L1 nodes, L2 Session | `crates/gpu` device; model install beside `denoise.models.install` | Compute context; `asset.model` and `.craftmodel`; desktop offer only |
| Licences (D68) | L0 | Plugins window of L2 | `.craftlicence` import and display |
| `catalog` family (D73) | L2 | adapter `doc/catalog.rs` over `model.rs`, `query.rs`, keyword ops | The nine operations, published schemas, vocabulary merge into `keyword.import` |
| Plans, chains and publication (D75, D76) | L2 | `crates/engine/src/export/{prepare,batch,encoding}.rs` | Exporter filters ordered after the encoder; item receipts per photo and version visible to the publishing entry under [D153](../permissions.md#who-can-observe-a-result) |
| Large pixels (D77) | L2 | merge output path in `cmd/merge.rs`; `crates/raster` buffers | `cx.raster_writer` tiles become a staged derivative file |
| Bound pages and host preview (D78, D102) | L2 | placement editor seam: stage row Edit in `panels/right.rs` and `panels/edit`; loupe in `panels/detail.rs` | Pair page and loupe state; render `PreviewSource::{Placement, Item}` through `render_display` |
| Evaluated pixels and statistics (D79) | L2 | `RenderJob` (`media/render.rs`), `panels/histogram.rs` statistics | Resolve photo version and region at a scale; reductions over pinned versions |
| Raster inputs (D80) | L1 | `crates/raw` decode and demosaic | `raw@1` `mosaic16` and camera-linear points with pattern, levels and matrices |
| External edit (D92) | L2 | `cmd/convert.rs` `edit_external` (`photo.editExternal`) | Host action with the user's chosen editor; result imported as a new version and stacked |
| Offers (D95, D105) | L0 and up | L1 | Desktop and web offer files from the typed builder |

## 8. Coverage

### 8.1 Reference plugins

Compute: G graph, S shader, K kernel, I `inference@1` with a `craft-nn-1` model, N native. API: `catalog` family,
`app.lightcraft.library@1` (lib), app commands (cmd). Level locates the proposed binding. Use the [workflow checks](../needs/checks/lightcraft-workflows.md)
for required authority per action and unresolved gaps. An entry's grants never extend to its siblings.

An L0 LUT (LC073) grants no command access. Applying it through a recipe command
requires L2 catalogue read and edit. The stages for LC082, LC090, LC091 and LC095
operate on bound input. A separate L2 Job reading the source and creating an edit
requires `document.read`, `media.read` and `document.edit`. Returning a published file
in the three Nik cases also requires `files` and the derivative checks in §3.

| Ref | Reference | Kinds | Compute | API | Permissions | Level |
|---|---|---|---|---|---|---|
| LC073 | Apply LUT | `asset.lut` | host LUT | none | none | L0 |
| LC046 | Keyboard Tamer | `asset.keymap` | none | none | none | L0 |
| LC082 | Negative Lab Pro | `raster.effect` at ordinary input with `interact@1` film-base pick, `asset.preset` | G | none | none | L1 |
| LC090 | Nik Analog Efex | `raster.effect` at display point | G + S | none | none | L1 |
| LC095 | Nik Silver Efex | `raster.effect` at display point | G | none | none | L1 |
| LC092 | Nik Dfine | `raster.effect` on a rendered rendition only, `asset.model` if needed. No sensor read | I | none | none | L1 |
| LC094 | Nik Sharpener | export-point `raster.effect` | G | none | none | L1 |
| LC028 | LR/Mogrify 2 | `extent@1` border and `chain@1` caption and encode | G + host text | `catalog` (metadata) | `document.read` for caption fields | L2 |
| LC031 | Transparency Exporter | export-point `raster.effect` with alpha | G (key) | none | none | L1 |
| LC008 | Crop for devices | export-point `raster.effect` with `extent@1` | G | none | none | L1 |
| LC091 | Nik Color Efex | `raster.effect` stack with `interact@1` control points, `ui.page` designer bound to the placement | G + S | none | none | L2 |
| LC096 | Nik Viveza | `raster.effect` with `interact@1` control points | G | none | none | L1 |
| LC077 | The Fader | `command` with a bound `ui.page` | none | `catalog` (`RecipeChange::Preset` with amount 0 to 2) | `document.read`, `document.edit` | L2 |
| LC047 | Relative Adjustments | `command` | none | `catalog` (`RecipeChange::Adjust`), lib `develop_patch` | `document.read`, `document.edit` | L2 |
| LC062 | X-LR | `command`, `hook.event` after import | none | `catalog` | `document.read`, `document.edit` for the command, `background` for unattended events | L2 |
| LC051 | Preset Viewer | `ui.panel` with `PreviewSource::Item` | none | `catalog` | `document.read` | L2 |
| LC029 | LR/Enfuse | `job` | K (alignment and fusion) | `catalog`, lib `add_derivative` | `document.read`, `media.read`, `files`, `document.edit` | L2 |
| LC088 | Photomatix HDR batch | `job` | K | `catalog`, lib `add_derivative` | `document.read`, `media.read`, `files`, `document.edit` | L2 |
| LC093 | Nik HDR Efex | `job`, `ui.page` | K + G | `catalog`, lib `add_derivative` | `document.read`, `media.read`, `files`, `document.edit` | L2 |
| LC087 | Helicon Focus | `job` | K | `catalog`, lib `add_derivative` | `document.read`, `media.read`, `files`, `document.edit` | L2 |
| LC084 | DxO PureRAW | `io.codec` for decode only, `raster.effect` with `raw@1`, Job for return | I conditional on sensor packing and a qualified graph | `catalog` | `document.read`, `media.read`, `files`, `document.edit` | L2 |
| LC085 | Topaz Photo | `raster.effect` at the input point, `job`, `asset.model` | I | `catalog` | `document.read`, `media.read`, `files`, `document.edit` | L2 |
| LC081 | Excire Search | `job` (scoped vector column with the model and transform pinned), `ui.panel`, `asset.model` | I | `catalog` | `document.read`, `media.read`, `document.edit` for keyword edits, declare derived data (D97) | L2 |
| LC072 | Any Vision | `command`, `asset.model` | I for label proposals only. Descriptions require a separate decoder | `catalog` | `document.read`, `media.read`, `document.edit` | L2 |
| LC001 | Collection Publisher | `job`, `io.exporter`, `ui.page` | host render and codecs | `catalog` | `document.read`, saved `files` mirror | L2 |
| LC100 | Hard Drive Publish | `job`, receipts and the written-files ledger | host | `catalog` | `document.read`, saved `files` mirror | L2 |
| LC058 | Zip Exporter | `io.exporter` with `chain@1` | K (zip) | none | Bound staged files and host destination | L2 |
| LC003 | Metadata Wrangler | `io.exporter` with `chain@1` metadata policy | host | `catalog` | Bound input. Named reads only for extra fields | L2 |
| LC089 | Smart Shooter ingest | `hook.event` files arrived in a saved location, independently started `job` | none | `catalog` | `document.read`, `document.edit`, `files` on a started watch, `background` | L2 |
| LC032 | Keyword Master | `ui.panel`, `asset.dictionary` | none | `catalog`, lib `create_keyword` | `document.read`, `document.edit` | L2 |
| LC036 | LR/Transporter | `command`, `ui.panel` review | none | `catalog` | `document.read`, `document.edit`, `files` | L2 |
| LC038 | Search Replace Transfer | `ui.panel` with diff | none | `catalog` (`tx.items_patch`) | `document.read`, `document.edit` | L2 |
| LC009 | Geoencoding | `command`, review `ui.panel` | none | `catalog` (location field named) | `document.read`, `document.edit`, `files` with sensitive location scope | L2 |
| LC037 | Metadata Checker | `doc.checker` | none | `catalog` | `document.read` for report, `document.propose` only for suggested edits | L2 |
| LC043 | List View | `ui.panel` virtual table | none | `catalog` (projection pages) | `document.read`, `media.read` for thumbnails | L2 |
| LC086 | Narrative | `job`, `ui.panel` | none | `catalog` | `document.read`, `document.edit`, `files` | L2 |
| LC078 | Teekesselchen | `job`, collection proposal | none | `catalog` (projection pages, `membership`) | `document.read`, `document.edit` | L2 |
| LC083 | LRTimelapse | `job`, `ui.panel` | `cx.stats` over pinned versions | `catalog` (`tx.items_patch`) | `document.read`, `media.read`, `files`, `document.edit` | L2 |
| LC014 | PhotoSafe | `hook.check` before delete | none | `catalog` | `document.read` | L2 |
| LC063 | Big Note | `element.field`, `ui.inspector` | none | `catalog` | `document.read`, `document.edit` | L3 |
| LC097 | Edit In (layered editor) | host "Edit in" with PhotoCraft as the chosen editor; `command` calls `cx.edit_in` | host render | `catalog` | none beyond the host action | L2 |

### 8.2 The checked rows

Use the final arrow for the [pass 11 review](../needs/checks/photo-contract.md#product-decisions).
These grades cover the studied task under the stated offer. The [100 inventory checks](../needs/checks/lightcraft-workflows.md)
include other tasks. A buildable design still requires verification in the app.

The counts below cover the 28 study groups of [needs/light.md](../needs/light.md) §3 as retested in
[needs/checks/light.md](../needs/checks/light.md) §4. The earlier table that counted 94 of 100 inventory rows
buildable is withdrawn: the check found its L2 count an unproved estimate, and those rows were not retested one by
one.

| | Buildable | With a stated loss | Blocked |
|---|---:|---:|---:|
| After the check | 1 | 18 | 9 |
| After revision 2 | 12 | 11 | 5 |
| Through D143 | 5 | 18 | 5 |

| § | Product | Check → revision 2 → D143 | Route on paper | Loss that remains |
|---|---|---|---|---|
| 1 | Negative Lab Pro | L → L → L | D80 `raw@1`, D59 frozen statistics in placement data | Scanner input profiles beyond LUTs have no profile pack; a bypassed stage shows the negative |
| 2 | LR/Mogrify | L → B → B | D143 admitted caption fields, `extent@1` border and bounded final JPEG trials feeding the next publisher | — |
| 3 | MarkMyPics | L → B → L | D143 per-item captions | No export binding for persistent per-photo mark coordinates. Product facts unverified |
| 4 | Metadata Wrangler | L → B → L | D143 host checks the admitted final encodings | No guarantee across arbitrary third-party metadata carriers or field injection into another publisher |
| 5 | SmugMug | X → X → X | Excluded | Network refused in the core (D67) |
| 6 | Collection Publisher | L → B → B | D143 complete collection scan, reviewed creation, replacement and removal under one saved location | — |
| 7 | Geoencoding | L → L → L | D97 sensitive write | No reverse lookup or maps (network); a packaged gazetteer covers less |
| 8 | Topaz | X → L → L | D66, D80, D92 | Fit of the vendor's models to `craft-nn-1` is unproven; the vendor program itself is not run |
| 9 | PureRAW | X → L → L | D80 `mosaic16`, D66, D63 | Model fit unproven; optics modules are bundled, not downloaded |
| 10 | Nik | L → B → L | Loupe handles and D78 stage designer | No reversible TIFF recipe import for the modules supporting that workflow |
| 11 | Photomatix | L → B → L | D143 verified return of a rendered bracket | No typed alignment and ghost options on `merge` or complete multi-set HDR preset handoff |
| 12 | Helicon Focus | L → L → L | D58, D79, D77 | Retouch from sources is a re-render, not instant; large-stack speed unproven |
| 13 | LR/Enfuse | L → B → L | D143 re-import and stacking for an admitted fusion job | An uninterrupted large fusion cannot retain an unfinished raster writer across units. No external alignment executable |
| 14 | LRTimelapse | L → B → L | D58 Job units and pinned reductions | No complete gradient patch and sidecar exchange. Statistics cannot read a still-private correction |
| 15 | Excire | X → L → L | D65 `Scope::Library` index, D66, D58, D97 | An index past `store.index` (256 MiB) needs the user's raise; the prompt-search model fit is unproven |
| 16 | LrGeniusAI and AI Image Tagger | X → X → X | Excluded | The products are bridges to remote or local model services (D67); no packaged equivalent was identified |
| 17 | Aftershoot | L → L → L | D58, D66, D65 | No training inside host inference, so learned personal profiles are lost; throughput unproven |
| 18 | Imagen | X → X → X | Excluded | The product is an online service (D67) |
| 19 | Teekesselchen and Duplicate Finder | L → B → B | D143 project saved links, resolve groups, apply keywords in checked chunks and create a smart album by keyword | — |
| 20 | Controlled Vocabulary and Keyword Master | L → L → L | D73 vocabulary profile | Keyword Master's web lookups need network |
| 21 | Smart Shooter | L → L → L | D64 | The tether service and camera control are refused (D69); a watch runs only after the user starts it in the session. File arrival grants no Job start (D152) |
| 22 | Mastin Labs | B → B → B | Merge a pack's named partial changes without touching unrelated stages. Preserve copied values on removal | — |
| 23 | RNI | L → B → L | D73 lookup by digest | No demonstrated adjustable native profile semantics. Product internals remain unverified |
| 24 | SmartAlbums | L → L → L | D62 declared memory, D77 | No online proofing (network) |
| 25 | TPG LR Backup | X → L → L | D143 user-started desktop snapshot action | No host configuration archive or automatic startup backup |
| 26 | MIDI2LR | X → X → X | Excluded | Devices deferred (D69) |
| 27 | The Fader | L → B → B | D119 restage `RecipeChange::Preset` against the captured base at each amount, including 1.5. Cancel or commit once | — |
| 28 | darktable scripts and Capture One plugins | X → X → X | Excluded | User scripts wait for O4; plugins never launch programs (D92) |

Every verdict is on paper. No model has been run against `craft-nn-1`, and no index size has been measured.

### 8.3 Recommended inventory additions

From [needs/GAPS.md §6](../needs/GAPS.md#6-inventory-additions).

| Product | Why |
|---|---|
| Aftershoot | Culling with a local model, Job scale |
| Imagen | Online editing service; Blocked until the network phase |
| SmugMug publish | Remote publish; Blocked until the network phase |
| Pixieset or PhotoShelter | Client galleries; Blocked until the network phase |
| Immich publisher | Self-hosted publish; a local service, Blocked until that phase |
| Control surfaces | Devices; deferred (D69) |
| Vendor tether | Devices; deferred |
| Mastin Labs | Preset packs with partial settings |
| RNI All Films 5 | Profiles and LUTs resolved by digest |
| LrGeniusAI | Model-service bridge |
| Luminar Neo round trip | "Edit in" with a chosen editor (D92) |
| SmartAlbums | Large raster layouts |
| MarkMyPics | Export marks; facts unverified |
| Controlled Vocabulary | Vocabulary profile and merge |
| Capture One plugin classes | Comparison of plugin models |
| darktable scripts | Scripts (O4) |

Flags: build Keyword Master and TPG LR Backup as separate sheets; MarkMyPics could not be verified; LC028, LC072,
LC078, LC079, LC088 and LC097–LC100 are weak or host built-ins.

## 9. First work packages

Ordered. Each closes with the proof named. EffectCraft's adapter comes first in the suite; LightCraft reuses its
`raster.effect` driver, `ParamBridge`, `Guarded` sinks and publication journal, the bound-page and `Preview`
machinery, Job units and the conformance suite, and the `lumen-glow` package as its first stage fixture.

| # | Package | Closing proof |
|---|---|---|
| 1 | C1, L1, L3 and L14 preservation before L0, then L2 local install and assets | Unify pins. Verify old-reader refusal for format 18, journal recovery, compaction and XMP. Fail op 3 of 5 with no change. Check target offers and install off |
| 2 | L4, L6, L8 with the separate `lumen-glow` port at the scene point. Withhold the slot until package 3 proves the sinks | Same bytes as in EffectCraft; 400 px and full-size agree after scaling; a package change regenerates thumbnails |
| 3 | L14 typed records and L9 delivery across all consumers | Journal, compaction and XMP round trip; an older LightCraft refuses format 18; a missing stage exports only with a matching rendition |
| 4 | L10, L12: `catalog` family, panels, search and replace in captions (LC038) | For 10,000 small caption changes within the byte cap, resolve saved links under one revision. Commit one `tx.items_patch` durably before acknowledgment. Refuse an oversized atomic list |
| 5 | L13, L2 store: a duplicate finder Job (LC078) | A 100,000-photo projection scan pauses, resumes at its cursor with fresh handles and keeps its index in `Scope::Library` |
| 6 | L9 chains and L15: Collection Publisher (LC001) with a `chain@1` watermark | Group each photo and sidecar. Check receipts per file. Replace only unchanged ledger members. Reconcile uncertain switches after cancellation |
| 7 | L4 and L5 negative inversion (LC082) at the ordinary input | Match the film-base pick across proxy and full renders. Check the recipe after XMP round trip. A rendered scan needs no sensor offer |
| 8 | L4 `raw@1` sensor and unbalanced camera paths | Compare odd crops across tile boundaries. Reject a proxy, absent calibration or a second white balance. Qualify fused and full paths separately |
| 9 | L15 verified derivative (LC029) | Interrupt after publication. Reorder two versions, retry the same receipt and require one correct stack. Replace a source and require a visible unattached file |

## 10. Risks and open questions

1. **Atomic batches.** Today a batch can stay partly applied. Measure the cost of validate-then-apply on a 100,000
   photo catalogue with a 10,000-row list. If the command budget is exceeded, use one admitted
   Job unit for an atomic request or refuse. Separate units require an explicit partial delivery policy.
2. **GPU stage parity.** The GPU pipeline mirrors a process-versioned CPU pipeline. Measure the fraction of first-wave
   stage entries whose GPU and CPU outputs agree; disable GPU per entry where they do not.
3. **Preview churn.** A package update regenerates every thumbnail that uses it. Measure regeneration time for 10,000
   photos and decide whether to regenerate lazily on view.
4. **Format 18 refusal.** Recommend preserving format 17 on open, install and unrelated
   edits. Before the first operation needing format 18, explain old-reader refusal,
   retain the backup and checkpoint the upgraded snapshot under the catalogue lock.
   Refusal leaves the old catalogue unchanged. Never downgrade on undo or removal.
5. **XMP interop.** Test that Lightroom-compatible readers ignore the `craft-plugin` namespace and that LightCraft's
   own older writer preserves it; if not, write plugin records only to the catalogue.
6. **Input-point stages on proxies.** Smart previews are reduced sources. Measure output difference between proxy and
   full renders for denoise and deconvolution stages; mark entries "full source only" where it is visible.
7. **Four craft-libs revisions.** Settle C1 before the adapter. Check for unrelated UI changes and mismatched document types.
8. **Index sizes.** The study estimates 200 to 400 MB of signatures for 100,000 photos and the vendor about 800 MB;
   neither is measured here. Above `store.index` (256 MiB) the user is prompted to raise it.
