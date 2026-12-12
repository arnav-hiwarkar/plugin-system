# LightCraft

12 December 2026 · Design, not yet built · App chapter of `docs/system/`, under [the spine](../00-spine.md)

LightCraft is the Craft photo library and RAW developer; its reference ecosystem is Lightroom Classic's. Its
"document" is a catalogue of photos, each with a develop recipe, so most of its plugins edit records in batches and
deliver files, and a smaller set adds image-processing stages to the develop pipeline. Nothing here is built.
Shared contracts are in [adapter.md](../adapter.md), [document-api.md](../document-api.md), [ui.md](../ui.md),
[persistence.md](../persistence.md), [compute.md](../compute.md), [engine.md](../engine.md),
[kinds.md](../kinds.md) and [permissions.md](../permissions.md).

Paths are relative to the LightCraft repo at upstream `97d2fe48064c` (mirror `plugins-lightcraft`, branch
`plugin-system`). Line numbers were read from source on 12 December 2026 or come from
[app-seams.md](../research/app-seams.md) at the same commit. No build, run or benchmark was done.

## 1. Snapshot

| Fact | Value | Source |
|---|---|---|
| Crates | `catalog codecs color denoise denoise-core develop engine faces fetch film geocode geom gpu inpaint lensdb mcp merge meta pipeline preview raster raw scenes segment slideshow sysmem testkit ui-egui wincolor` | `crates/` |
| Apps | `lightcraft`, `lightcraft-cli`, `lightcraft-web` | `apps/` |
| craft-libs pins | Two revs: `craft` (UI, window, keymap) at `cbb530cb7ab9`; `craft-develop`, `craft-develop-model`, `craft-cms`, `craft-pdf` at `b2d2a1e948c4` | `Cargo.toml:13-29` |
| egui, wgpu | egui 0.37.0 fork `07c20531f897`; wgpu 30.0.1 | `Cargo.toml:225`, `Cargo.lock:10582` |
| Web build | Own worker startup and font boot | `apps/lightcraft-web/src/web.rs:998`, `workers.rs:240` |
| Commands | 433 distinct literal ids by the app-seams scan; `CommandSpec` with enablement, journal and explicit-target flags | `crates/engine/src/cmd.rs:61,158,208` |
| Catalogue | `Catalog` of `Photo { id: PhotoId, source, meta: Meta, rating, flag, label, develop: Arc<DevelopSettings>, versions, history, … }`, `Album` (manual and smart, `Filter` and `Sort`), `Stack` | `crates/catalog/src/model.rs:10-18,337,361,365,734`, `query.rs:21,108` |
| Store | File-backed journal, format 17; ops are `Op` (about 38 variants, including `Batch`); a newer journal is refused (`Newer`) | `crates/catalog/src/journal.rs:127`, `lib.rs:78,95,284`, `store.rs:155` |
| Recipe | `DevelopSettings` (schema 1, `#[serde(default)]`, no unknown-field map): process version, profile, white balance, light, curves, mixer, grading, effects, detail, optics, geometry, crop, masks, spots | `crates/develop/src/settings.rs:9,180-230` |
| Process versions | 15 processes, latest V18; stage order depends on the process | `crates/develop/src/settings.rs:140,157` |
| Masks | `Mask { components: Vec<MaskComponent>, adjust: LocalAdjustments }`; shapes Brush, Linear, Radial, ColorRange, LuminanceRange, DepthRange, Subject, Sky, Background, Object, Prompt, People, Landscape | `crates/develop/src/settings.rs:1177,1268` |
| Undo | `Session::commit(label, Op)` with reversible ops; `merge_undo` and `undo_step`; an interactive adjustment is begun, ended or cancelled; `UndoEntry` records residual sidecar work | `crates/engine/src/lib.rs:177,847,1031,1197,1621-1677` |
| Atomicity | A failed `Batch` can leave part applied (`PartlyApplied { cause, remaining }`) | `crates/catalog/src/lib.rs:84,863-896` |
| CPU pipeline | Scene-linear Rec.2020 source, five stages: geometry; scene-linear (WB, exposure, dehaze, local tone, clarity, masks); tone map; colour; display. Spatial parameters are relative to the long edge | `crates/pipeline/src/lib.rs:1-23` |
| Render entry | `render`, `render_cached` with `StageCache`; `SourceInfo`, `RenderRequest` | `crates/pipeline/src/lib.rs:110,191,374,810,816` |
| GPU pipeline | `render_display` with device-resident `GpuStages` beside the CPU `StageCache` | `crates/gpu/src/lib.rs:662`, `crates/gpu/src/render.rs:20-35` |
| Previews | Memory LRU over a disk cache, keyed by 128-bit SipHash of content, settings hash, process, profile, lens and decoder | `crates/preview/src/lib.rs:46`, `crates/engine/src/media/session.rs:200` |
| Export | `prepare_batch`, `PreparedExport::run`, `run_batch` with `export_parallelism`, `AfterExport`; JPEG, PNG, TIFF, PSD, WebP, AVIF, JPEG XL, DNG, original | `crates/engine/src/export/prepare.rs:163,175,306,422,493`, `batch.rs:22-38`, `options.rs:5-20` |
| XMP | Sidecar naming and lookup, parse, merge, write the packet | `crates/engine/src/sidecar.rs:81,209,340,791` |
| Built-in AI | Denoise models, segmentation masks, faces, inpaint; model download commands reach the network | `crates/denoise`, `crates/segment`, `crates/faces`; `denoise.models.download` |
| Existing plugin system | None. Presets, LUT and DCP profile imports, mask effect files and the Lightroom catalogue importer are data paths | `cmd/preset_files.rs:15`, `cmd/lut_profiles.rs:127`, `cmd/dcp_profiles.rs:98`, `cmd/mask_effect_files.rs:462` |

Two facts shape this chapter. The catalogue already has typed, reversible ops and a journal, so a plugin batch maps
onto `Op::Batch`; but a batch can stay partly applied today, and that must change before plugins write. And the
pipeline is one CPU reference with a GPU twin and a process-versioned stage order, so plugin stages attach at named
points inside it, never as free filters around it.

## 2. Kinds hosted and slots

| Kind | Slot, in user terms | Mirrors | Level | Grade and reason |
|---|---|---|---|---|
| `raster.effect` | Develop › Plugin stage at the **input** point (before geometry: inversion, denoise, deconvolution) | `crates/pipeline/src/lib.rs:7-9,810` | L1 | XL: source space, proxies, CPU and GPU twins |
| `raster.effect` | Develop › Plugin stage at the **scene** point (after local adjustments, before tone map: bloom, halation, scene looks) | `lib.rs:10-12` | L1 | L: scene-linear, process order |
| `raster.effect` | Develop › Plugin stage at the **display** point (after display encode: film emulation, grain-like looks) | `lib.rs:14-15` | L1 | M |
| `raster.effect` | Masking › New mask › Plugin (a component with a `coverage` output) | `MaskShape` `settings.rs:1177`; `panels/masking.rs:96,1477` | L1 | L: mask cache, refine, invert |
| `raster.effect` | Export › Post-processing stage (after resize, before encode: border, caption, crop for devices, keying, output sharpening) | `export/prepare.rs:306`; `export/encoding.rs:127` | L1 | M: not saved in the catalogue |
| `color.transform` | Profile browser (creative profiles) and the input, scene and display points | `Profile` `settings.rs:190`; `cmd/lut_profiles.rs:127` | L1 | M |
| `io.importer` | Import dialog sources for formats the app cannot decode | `cmd/library/import.rs:28,115` | L2 | M |
| `io.exporter` | Export format list and local publish targets | `export/options.rs:5,56`; `cmd/export.rs:13,50` | L2 | L: metadata, size limits, multi-file |
| `io.codec` | Decode and encode registry shared by import, previews and export | `crates/codecs` | L2 | M |
| `io.preview` | Thumbnails for formats without a renderer | `crates/preview` | L2 | S |
| `doc.checker` | Library filter "Problems" and the pre-export check | `export/prepare.rs:163` | L2 | S |
| `command` | Menus, grid and filter-bar context menus, keyboard search | `menus.rs:100`, `menus/ui_commands.rs:31,61`, `panels/grid.rs:1414`, `panels/filterbar.rs:146` | L2 | M |
| `job` | Activity lane with progress and cancel | `crates/engine/src/activity.rs:31,87` | L2 | M |
| `hook.event` | After import, after export, selection changed, catalogue changed, files arrived in an enrolled folder | `import.rs:115`; `prepare.rs:493` | L2 | M |
| `hook.check` | Before export, before delete, before catalogue close | `prepare.rs:163`; `photo.delete` | L2 | S |
| `hook.timer` | Timers with `background` | `library.autoImportScan` | L2 | S |
| `ui.panel` | Library or Develop dock panel | `docking.rs:21,68,672,777` | L2 | M: closed serialized `Panel` enum and `DOCKING_VERSION` |
| `ui.inspector` | Right panel section for the selected photos | `panels/right.rs:38`; `panels/edit/sliders.rs:333` | L2 | M |
| `ui.param` | Custom editor for a stage's parameters | `panels/edit/sliders.rs:333` | L2 | M |
| `ui.page` | Export dialog page, Settings page | `dialogs.rs:1970`; `dialogs/settings.rs:76,129` | L2 | S |
| `ui.status` | Bottom bar item | `panels/bottombar.rs:41` | L2 | S |
| `ui.overlay` | Loupe overlay; grid and filmstrip badges | `panels/detail.rs:171`; `thumb.rs:438`; `panels/strip.rs:73` | L2 | M |
| `tool.pointer` | Loupe tool (crop helpers, sampling, control points) | `state/view.rs:106`; `panels/masking.rs:1477` | L2 | L: original, oriented and crop spaces |
| `element.field` | Plugin-owned per-photo values shown in Metadata, searchable, with a text fallback | `Photo` `model.rs:337`; `query.rs:21` | L3 | M |
| `asset.preset` | Develop, export, metadata and keyword-set presets | `cmd/preset_files.rs:15`; `cmd/export.rs:13`; `metadata.savePreset` | L0 | S |
| `asset.lut` | Profile browser as a LUT profile | `cmd/lut_profiles.rs:127` | L0 | S |
| `asset.model` | Models for the host's denoise, masks and faces, installed from a file instead of downloaded | `denoise.models.install` | L0 | S |
| `asset.template` | Print and slideshow templates | `print.template.import`, `slideshow.templates.import` | L0 | S |
| `asset.dictionary` | Keyword vocabularies | `keyword.import` | L0 | S |
| `asset.keymap`, `asset.theme`, `asset.workspace`, `asset.locale` | Shortcuts, theme, layout, language | `shortcuts.rs:30,92`; `theme.rs:38` | L0 | S |
| `asset.shader` | Becomes a stage `raster.effect` | as above | L1 | S once L1 exists |

**Not hosted.** `raster.generator`: no generated photos; contact sheets and sheets are jobs. `raster.transition`:
slideshow transitions stay host-owned. `raster.blend`, `vector.*`, `mesh.effect`, `material.node`: no layers,
vectors or meshes. `paint.brush`: mask brushing is a host stroke. `motion.modifier`, `expr.function`,
`table.function`, `audio.*`, `note.effect`: no such content. `text.checker`, `text.completion`: captions are short;
translation is a command with a local model. `geometry.snap`, `cite.source`, `asset.source`, `data.connector`: no
network, and local tracklogs arrive through the file picker. `ui.lane`: the filmstrip is a collection, not a
timeline. `element.object`, `element.widget`, `element.chart`: no canvas content. `asset.palette`, `asset.gradient`,
`asset.brush`, `asset.pattern`, `asset.macro`, `asset.snippet`: no matching content.

## 3. Document API

### Families offered

None of the spine's eleven families fits a photo catalogue. LightCraft offers the common model in full and its app
commands, and asks for a `catalog` family (see the last section). Develop recipes are exposed as typed properties of
`photo.version` nodes in the common model, with the schema generated from `DevelopSettings`.

### Common model outline

Ids are the catalogue's `PhotoId`, `AlbumId` and `StackId` (`crates/catalog/src/model.rs:10-18`), wrapped in
handles bound to the catalogue instance and its generation, so a switched catalogue invalidates every handle.

| Node type | Key properties |
|---|---|
| `catalog` | name, photo count, generation |
| `folder` | path label (never a path), photo count, missing state |
| `album`, `album.smart` | name, parent, order, cover, rules (typed `Filter` and `Sort`) |
| `stack` | members, top, collapsed |
| `photo` | file name, kind, format, size, capture time, rating, flag, label, source availability (original, proxy, missing), keywords, metadata fields by schema key |
| `photo.version` | develop recipe (typed sections), process version, name; the current recipe is version zero |
| `photo.history` | steps with labels, cursor |
| `mask`, `mask.component` | name, visible, invert, shape and its parameters, local adjustments |
| `keyword`, `person` | name, parent, synonyms; regions on photos |

Sensitive fields (GPS, faces and people, rights contacts) are a separate read scope, shown on the consent sheet.

### Typed edit operations plugins most need

| Operation | Maps to | Notes |
|---|---|---|
| `patch_develop(photo, version, patch)` | `develop_op` then `Op::SetDevelop` (`lib.rs:1560`) | Patch distinguishes absent, clear and set per field; absolute or relative |
| `apply_preset(photos, preset, amount)` | `Session::preset_applied` (`presets.rs:192`) | Amount 0 to 1 |
| `create_version(photo, name)` | `Op::SetVersions` | Snapshot of the current recipe |
| `patch_metadata(photos, patch)` | `Op::SetMeta` | Per-field expected values for non-overlapping merges |
| `set_rating`, `set_flag`, `set_label` | `Op::SetRating`, `SetFlag`, `SetLabel` | Batches |
| `add_keywords`, `remove_keywords` | keyword ops | By keyword handle, created on demand |
| `album_membership(album, add, remove)` | `Op::SetAlbumPhotos` | Album cycles checked |
| `create_album(spec)` | `Op::AddAlbum` | Smart albums with typed rules |
| `stack(photos)`, `unstack` | `Op::AddStack`, `RemoveStack` | |
| `add_mask(photo, version, spec)` | develop patch on `masks` | Includes a plugin component placement |
| `set_plugin_value(photo, key, value)` | new `Op::SetPluginValue` | Bounded; namespaced by entry |
| `add_derivative(source, staged_file, relation)` | import path, then `Op::AddStack` | For merges and external processing |

A transaction is one `Op::Batch`, validated in full before the first op applies, committed as one undo entry, and
acknowledged as durable only after the journal write. File side effects (sidecar writes, moves, deletes) are never
in a plugin batch; they are separate host commands with their own grants.

### App commands

433 ids by the source scan; the adapter enumerates the live registry. Each `CommandSpec` gains an `exposure` field.

| Class | Rule | Examples |
|---|---|---|
| `edit` | Journaled catalogue or recipe change with typed params | `develop.set`, `photo.rate`, `album.addPhotos` |
| `read` | Queries | `catalog.query`, `photo.allMetadata`, `develop.get` |
| `state` | Selection and view | `library.select`, `library.filter` |
| `refused` | File moves and deletes, imports from paths, external editors, network (`denoise.models.download`, `map.setEsriKey`, `metadata.downloadPlaceNames`), catalogue switching, preferences | `photo.moveToFolder`, `photo.deletePermanently`, `photo.editExternal` |

The 20 most valuable for plugins: `catalog.query`, `develop.get`, `develop.set`, `develop.adjust`, `preset.apply`,
`version.create`, `photo.setMeta`, `photo.rate`, `photo.flag`, `photo.label`, `keyword.create`, `album.create`,
`album.createSmart`, `album.addPhotos`, `stack.group`, `photo.virtualCopy`, `mask.add`, `mask.addComponent`,
`crop.set`, `merge.hdr`.

## 4. Compute integration

### The develop pipeline and its stage points

```text
source (scene-linear Rec.2020, oriented, full or proxy)
  │  ◄── input point: raster.effect, color.transform (camera-referred, source coordinates)
  ▼
1 geometry ─► 2 scene-linear (WB, exposure, dehaze, local tone, clarity, masks ◄── plugin mask components)
  │  ◄── scene point: raster.effect, color.transform (scene-linear, output coordinates)
  ▼
3 tone map ─► 4 colour ─► 5 display (gamut map, encode, curves, vignette, grain)
  │  ◄── display point: raster.effect, color.transform (display-referred, output space)
  ▼
preview, loupe, thumbnail, export rendition ─► export point (after resize, before encode) ─► encoder
```

| Path | Function | What changes |
|---|---|---|
| CPU render | `render`, `render_cached` (`pipeline/src/lib.rs:810,816`) | Run the stage list at each point, in saved order |
| CPU stage cache | `StageCache` (`lib.rs:374`) | One cache slot per plugin stage, keyed by the kit cache identity plus the upstream stage key |
| GPU render | `render_display` (`crates/gpu/src/lib.rs:662`), `GpuStages` (`render.rs:20-35`) | Graph and shader stages run on the device between built-in stages; a kernel or native stage makes that photo render on the CPU path |
| Masks | mask evaluation in stage 2 | A plugin component's coverage plane is cached per photo, version and geometry |
| Previews | `PreviewCache` memory and disk (`preview/src/lib.rs:46`); `variant_key` (`media/session.rs:200`) | Settings hash covers placements; the key adds each stage's package digest, so a package change regenerates thumbnails |
| Cache-only and final renders | `RenderJob` (`media/render.rs:9,65,108`) | Cache-only requests never run a missing stage; final work blocks on it |
| Export | `PreparedExport::run` (`export/prepare.rs:306`), `run_batch` (`batch.rs:22-38`) | Export point after resize; missing develop stages block by default |
| Print, slideshow, contact sheet | `cmd/print.rs:238,477`, `slideshow_export.rs:55` | Same renders; same block rule |
| Edit in external editor | `cmd/convert.rs` `edit_external` | Same rendered copy |

### Scene-referred data

The pipeline input is linear Rec.2020, already oriented (`pipeline/src/lib.rs:3-4`). At the input and scene points
the buffer layout is `rgba32f premultiplied`, tagged `scene-linear Rec.2020`, alpha 1, values unclamped (above 1 and
below 0 are legal). At the display point it is tagged with the request's output space (`RenderRequest::space`). An
entry declares which points it accepts; the host refuses a binding at the wrong point instead of converting.

### Geometry and region of interest

Spatial parameters are fractions of the long edge (`pipeline/src/lib.rs:17-18`). The adapter converts an entry's
pixel-unit parameters per render size, so a 400 px thumbnail and a 60 MP export agree. At the input point the
coordinates are the source's; after geometry they are the output's. A plan declares its halo; the host renders the
visible region of the loupe plus halo, and whole images for thumbnails and export.

### Per-image recipes

Stage placements live in `DevelopSettings` (new field `stages`, ordered, per point). Copy, paste, sync, presets,
versions, history and virtual copies carry them with no extra code, because they already copy the whole recipe. A
preset that contains a plugin stage records the package id and digest; applying it where the entry is missing
adds the stage as missing, visibly.

### Batch and catalogue jobs

- Export batches share the kit compute pool with `export_parallelism` lanes (`batch.rs:31`) and its memory gate;
  the kit's per-call budget counts against the same gate.
- Merges (HDR, panorama, focus) are `job`s with ordered multi-image leases (`media.read`), one derivative per
  group, added through the import path and stacked with the sources, as `merge.hdr` does.
- Catalogue jobs (duplicate finding, indexing) read projections page by page through the session; they never hold
  the catalogue lane while the guest runs.

### XMP

`sidecar_packet` (`sidecar.rs:791`) writes the recipe in the `crs` namespace. Plugin stages and plugin values are
written in a separate `craft-plugin` namespace in the same packet; `parse_sidecar_with` (`:214`) reads them back. Other
readers ignore the namespace. A plugin-origin catalogue edit never triggers the automatic sidecar write; the user's
existing auto-write setting applies to it only when the batch includes a separately granted file step.

### Colour, GPU and caches

Colour conversions are host-owned and part of the cache identity. GPU stages share the device of
`crates/gpu`; the kit compute host borrows it ([compute.md](../compute.md)). The CPU path is the reference: a GPU
stage is enabled per entry only after the CPU and GPU results agree on the parity fixtures.

## 5. UI integration

| Slot | Site | Behaviour |
|---|---|---|
| Develop stages | right panel, `panels/right.rs:38`; sliders `panels/edit/sliders.rs:333` | A "Plugin stages" section per point, generated parameters, drag uses `develop.beginInteraction` and `endInteraction` (`lib.rs:1621,1650`) as the draft path |
| Masking | `panels/masking.rs:96,1477` | Plugin components in the add-mask menu |
| Loupe overlay | `panels/detail.rs:171`; `state/view.rs:106` | Declared handles (points, rectangles) in original, oriented or cropped coordinates |
| Dock panels | `docking.rs:21,672,777` | `Panel` gains `Contribution(Key)`; the four serialized names stay; layouts migrate before `DOCKING_VERSION` rises, because `drop_outdated` (`:73`) discards older ones |
| Presets replacement | `panels/presets.rs` | L3: body replaced under a host-owned header; creation and reset stay native |
| Menus and search | `menus/menubar.rs:1114`; `menus/ui_commands.rs:31` | From the command catalogue |
| Grid and filmstrip | `panels/grid.rs:1414`; `thumb.rs:438`; `panels/strip.rs:73` | Context actions; badges for missing stages and plugin values |
| Export dialog | `dialogs.rs:1970` | `ui.page` for exporter options and post-processing stages |
| Status | `panels/bottombar.rs:41` | Jobs and `ui.status` |

Live preview while a stage editor is open renders the draft on the loupe only; the hover preview arbiter is shared
with the native Presets hover (`docs/redesign/pair/adapters-image.md`, LightCraft). The canvas is not replaceable.

## 6. Persistence

| Place | Today | Change |
|---|---|---|
| Catalogue journal | Format 17, typed ops; unknown develop fields are dropped because `DevelopSettings` has no extra map | Format 18: `DevelopSettings.stages`, `MaskShape::Plugin`, `Photo.plugin_values`, `Op::SetPluginValue`; each placement record carries package id, entry, version, digest, parameter values, state blob and fallback policy |
| Snapshots and compaction | Background checkpoints rewrite the store (`journal.rs:1071,1126`) | Records ride inside the typed fields, so compaction keeps them |
| XMP sidecars and DNG | `crs` namespace | Separate `craft-plugin` namespace |
| Previews | Disk cache by content key | Key includes stage digests; never persisted as truth |
| Fallback | None | A missing stage renders as bypassed with a badge in previews; export, print and slideshow block until the user chooses "export without missing stages" |

The record codec is the shared one from craft-libs ([persistence.md](../persistence.md)). An older LightCraft refuses a
format-18 journal with `Newer` (`crates/catalog/src/lib.rs:78`): a clear refusal, never silent loss. XMP written by
a new version opens in an old one with the plugin namespace ignored and preserved only if the old writer keeps
unknown namespaces, which is unverified; the proof in section 9 tests it.

## 7. Required changes

### Once in craft-libs

| # | Change | Files | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| C1 | One craft-libs rev for LightCraft (today two) before any adapter work | `Cargo.toml:13-29` | S | A single pinned kit and UI stack | `cargo tree` shows one rev; app tests pass |
| C2 | Shared plugin record codec (bounded, opaque, newer-reader refusal) | `L/crates/format` | M (shared) | Journal and XMP records | Property test: records with unknown fields round-trip |
| C3 | Dynamic panel keys and inert placeholders in docking | `L/crates/ui-panels`, `L/crates/behavior` | M (shared) | `ui.panel` | Relaunch without the provider keeps the place |
| C4 | `craft-develop` stage hook if the pipeline moves into craft-libs | `craft-develop` | S | Keeps one pipeline | Not needed while the pipeline stays in `crates/pipeline` |

### In LightCraft

| # | Change | Files and modules | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| L1 | Adapter crate `lightcraft-plugin-adapter`; offer `offers/lightcraft.json` | `crates/plugin-adapter` (new) | M | Everything | Conformance suite; offer snapshot |
| L2 | Plugins window and install from file; assets routed to preset, LUT, template, keyword and model importers | `crates/ui-egui/src/menus`, `cmd/preset_files.rs`, `cmd/lut_profiles.rs`, print and slideshow template commands, `denoise.models.install` | M | L0 | Code-free package with presets, LUTs, a model and a template installs, appears, uninstalls; recipes keep working values |
| L3 | Atomic `Op::Batch`: validate all ops against the catalogue before applying any; apply with inverse ops; no `PartlyApplied` for plugin batches | `crates/catalog/src/lib.rs:84,863-896,1572` | M | All plugin writes | Inject a failure in op 3 of 5: revision, journal and every photo unchanged |
| L4 | Stage points in the CPU pipeline: stage list per point, `StageCache` slots, long-edge parameter scaling | `crates/pipeline/src/lib.rs`, new `plugin_stage.rs` | L | `raster.effect`, `color.transform` stages | 400 px and full-size renders agree after scaling; reordering stages changes output; missing stage bypasses with a report |
| L5 | GPU twin: graph and shader stages on the device between built-in stages; kernel stages fall back to CPU for that photo | `crates/gpu/src/{lib.rs,render.rs}` | L | GPU speed | CPU and GPU agree within tolerance on parity fixtures; a kernel stage forces CPU and matches |
| L6 | Recipe fields and process rules: `DevelopSettings.stages`, `MaskShape::Plugin`, schema bump, preset and sync carry | `crates/develop/src/settings.rs`, `crates/engine/src/presets.rs`, `cmd/develop.rs` | M | Saved recipes | Copy, paste, sync, virtual copy and preset apply carry the stage; preset with a missing entry adds a visible missing stage |
| L7 | Plugin mask components and their coverage cache | `crates/pipeline` mask evaluation, `crates/develop` | M | AI and custom masks | Invert and refine apply to plugin coverage like built-in shapes |
| L8 | Preview and render keys include stage digests; cache-only jobs never run missing stages | `crates/engine/src/media/{session.rs,render.rs}`, `crates/preview` | S | Correct thumbnails | Package update regenerates thumbnails; same-digest reinstall reuses them |
| L9 | Export point, exporter registry and staged writes; block on missing develop stages; same rule in print, slideshow, contact sheet, edit-external | `crates/engine/src/export/{prepare,batch,encoding,options}.rs`, `cmd/print.rs`, `slideshow_export.rs`, `cmd/convert.rs` | L | `io.exporter`, export stages | Cancel mid-batch leaves committed, failed and unstarted lists; no partial file; missing stage blocks with entry name |
| L10 | Common model over the catalogue, handles with generation, sensitive-field scope, paged queries | adapter `doc/`, `crates/catalog/src/query.rs:21,108` | L | Panels, commands, jobs | Switching catalogue invalidates every handle; a GPS read without the scope is refused |
| L11 | Dynamic command descriptors and `exposure` on every `CommandSpec`; plugin commands in CLI and MCP | `crates/engine/src/cmd.rs:61,158,208` | M | `command` | Same refusal from UI, CLI and MCP |
| L12 | Panels, right-panel sections, masking menu, loupe overlays and tools, badges, pages, status | `docking.rs`, `panels/{right,masking,detail,grid,strip,bottombar}.rs`, `state/view.rs`, `dialogs.rs` | L | All View and Tool kinds | v1 layout with a hidden panel restores; tool lease cancels on photo change |
| L13 | Jobs on `Activity` lanes; hooks after import and export, before export and delete; files-arrived event for enrolled folders | `crates/engine/src/activity.rs`, `cmd/library/import.rs`, `export/prepare.rs:493` | M | `job`, `hook.*` | A delete veto blocks every delete entry point including queued tasks; an export into a watched folder does not trigger its own import |
| L14 | Journal format 18, XMP plugin namespace, `Photo.plugin_values` | `crates/catalog/src/{journal.rs,model.rs,lib.rs}`, `crates/engine/src/sidecar.rs` | M | Persistence, `element.field` | Round trip through journal, compaction and XMP; old reader refuses format 18 |
| L15 | Derivative import for jobs: staged file, verification, stack with sources, receipt | `cmd/library/import.rs`, `cmd/merge.rs` | M | Merges and external processing | A forged return type or a half-written file is refused; replay reconciles an existing output |
| L16 | Web: kit browser runtime in the existing worker setup | `apps/lightcraft-web/src/workers.rs` | M | Web parity | Same stage digest renders the same thumbnail on desktop and web within tolerance |

Estimate: adapter about 1,800 lines; app edits about 5,000 lines, half in L4, L5 and L12. There is no legacy plugin
system to remove; the model download commands stay host features, and `asset.model` adds an offline route.

## 8. Reference plugins

Compute: G graph, S shader, K kernel, N native, I host inference with a packaged model. API: common (common model),
cmd (app commands). Level is where the whole workflow becomes buildable.

| Ref | Reference | Kinds | Compute | API | Permissions | Level |
|---|---|---|---|---|---|---|
| LC073 | Apply LUT | `asset.lut` | host LUT | none | none | L0 |
| LC046 | Keyboard Tamer | `asset.keymap` | none | none | none | L0 |
| LC082 | Negative Lab Pro | `raster.effect` at input point, film-base point handle, `asset.preset` | G | none | none | L1 |
| LC090 | Nik Analog Efex | `raster.effect` at display point | G + S | none | none | L1 |
| LC095 | Nik Silver Efex | `raster.effect` at display point | G | none | none | L1 |
| LC092 | Nik Dfine | `raster.effect` at input point, `asset.model` | I | none | none | L1 |
| LC094 | Nik Sharpener | export-point `raster.effect` | G | none | none | L1 |
| LC028 | LR/Mogrify 2 | export-point `raster.effect` (border, caption) | G + host text | none | none | L1 |
| LC031 | Transparency Exporter | export-point `raster.effect` with alpha | G (key) | none | none | L1 |
| LC008 | Crop for devices | export-point `raster.effect` changing size | G | none | none | L1 |
| LC091 | Nik Color Efex | `raster.effect` stack with control points, `ui.param` editor | G + S | none | none | L2 |
| LC096 | Nik Viveza | `raster.effect`, control-point `ui.overlay` | G | none | none | L2 |
| LC077 | The Fader | `ui.panel` | none | cmd `preset.apply` | `document.edit` | L2 |
| LC047 | Relative Adjustments | `command` | none | common (`patch_develop` relative) | `document.edit` | L2 |
| LC062 | X-LR | `command`, `hook.event` after import | none | common | `document.edit` | L2 |
| LC051 | Preset Viewer | `ui.panel` | none | common | `document.read` | L2 |
| LC029 | LR/Enfuse | `job` | K (fusion) | common (`add_derivative`) | `media.read`, `document.edit` | L2 |
| LC088 | Photomatix HDR batch | `job` | K or N | common | `media.read`, `document.edit` | L2 |
| LC093 | Nik HDR Efex | `job`, `ui.panel` | K + G | common | `media.read`, `document.edit` | L2 |
| LC087 | Helicon Focus | `job` | K or N | common | `media.read`, `document.edit` | L2 |
| LC084 | DxO PureRAW | `job`, `asset.model` | I or N | common | `media.read` (originals), `document.edit` | L2 |
| LC085 | Topaz Photo | `job`, `asset.model` | I or N | common | `media.read`, `document.edit` | L2 |
| LC081 | Excire Search | `job` (index), `ui.panel`, `asset.model` | I | common | `media.read` (thumbnails), `document.edit` (keywords) | L2 |
| LC072 | Any Vision | `command`, `asset.model` | I | common | `media.read`, `document.edit` | L2 |
| LC001 | Collection Publisher | `job`, `io.exporter`, `ui.page` | host render and codecs | common | `files` (destination root) | L2 |
| LC100 | Hard Drive Publish | `job`, ledger in plugin storage | host | common | `files` | L2 |
| LC058 | Zip Exporter | `io.exporter` | K (zip) | none | `files` | L2 |
| LC003 | Metadata Wrangler | `io.exporter` wrapping host codecs with a metadata policy | host | common | `files` | L2 |
| LC089 | Smart Shooter ingest | `hook.event` files arrived, `job` | none | common | `files` (enrolled folder), `background` | L2 |
| LC032 | Keyword Master | `ui.panel` | none | common | `document.edit` | L2 |
| LC036 | LR/Transporter | `command`, `ui.panel` review | none | common | `files`, `document.edit` | L2 |
| LC038 | Search Replace Transfer | `ui.panel` with diff | none | common | `document.edit` | L2 |
| LC009 | Geoencoding | `command`, review `ui.panel` | none | common (GPS scope) | `files`, `document.edit` sensitive | L2 |
| LC037 | Metadata Checker | `doc.checker` | none | common | `document.read`, `document.propose` | L2 |
| LC043 | List View | `ui.panel` virtual table | none | common | `document.read` | L2 |
| LC086 | Narrative | `job`, `ui.panel` | none | common | `files`, `document.edit` | L2 |
| LC078 | Teekesselchen | `job`, album proposal | none | common | `document.edit` | L2 |
| LC083 | LRTimelapse | `job`, `ui.panel` | none | common | `files`, `document.edit` | L2 |
| LC014 | PhotoSafe | `hook.check` before delete | none | common | `document.read` | L2 |
| LC063 | Big Note | `element.field`, `ui.inspector` | none | common | `document.edit` | L3 |
| LC097 | Edit In (layered editor) | `command` with `transfer` to PhotoCraft | host render | common | `transfer` | L3 |

### All 100 rows

| Outcome | Count | Rows |
|---|---:|---|
| Buildable at L0 | 2 | LC046, LC073 |
| Buildable at L1 | 8 | LC008, LC028, LC031, LC082, LC090, LC092, LC094, LC095 |
| Buildable at L2 | 79 | LC001–LC004, LC006, LC007, LC009–LC012, LC014–LC020, LC022–LC026, LC029, LC030, LC032–LC040, LC042–LC044, LC047, LC049–LC062, LC064, LC066–LC072, LC074–LC081, LC083–LC089, LC091, LC093, LC096, LC099, LC100 |
| Buildable at L3 | 5 | LC013 and LC063 (`element.field`), LC021, LC048 and LC097 (`transfer` to PhotoCraft) |
| Partially buildable | 4 | LC005 (plugin processors only, no external programs), LC027 (local delivery bundle; upload needs network), LC045 (needs an exposed host backup command), LC098 (portable package, not a catalogue file) |
| Not buildable | 2 | LC041 (launching another program with the original is a host feature, `photo.editExternal`), LC065 (the catalogue has no non-photo records) |

## 9. The first five plugins to prove

1. **Glow at the scene point** (`lumen-glow`, the package proven in EffectCraft and planned for FilmCraft and
   PhotoCraft). Proves the same bytes in a develop pipeline: scene-linear input, long-edge scaling, CPU and GPU
   parity, thumbnail and disk cache keys, export block when missing.
2. **Preset and LUT pack** (LC073 shape). L0 through existing importers; proves code-free install and uninstall.
3. **Search and replace in captions** (LC038). `ui.panel`, paged queries, one atomic `Op::Batch`, one undo,
   durable acknowledgement. Proves L3 of the required changes (atomic batch) and L2 of the adapter.
4. **Negative inversion** (LC082). Input point, point handle for film base, process version, XMP round trip into an
   older LightCraft. Proves stage ordering and persistence.
5. **Collection publisher** (LC001) with an export-point watermark. `job`, `io.exporter`, `files`, ledger in
   plugin storage, idempotent replay. Proves delivery and cancellation.

## 10. Risks and open questions

1. **Atomic batches.** Today a batch can stay partly applied. Measure the cost of validate-then-apply on a 100,000
   photo catalogue with a 10,000-op batch; if over 1 s, chunk with one receipt and undo entry per chunk, shown to the
   user.
2. **GPU stage parity.** The GPU pipeline mirrors a process-versioned CPU pipeline. Measure the fraction of first-wave
   stage entries whose GPU and CPU outputs agree; disable GPU per entry where they do not.
3. **Preview churn.** A package update regenerates every thumbnail that uses it. Measure regeneration time for 10,000
   photos and decide whether to regenerate lazily on view.
4. **Format 18 refusal.** An old LightCraft refuses the whole catalogue once it is format 18. Decide with the owner
   whether format 18 is written only when the catalogue holds plugin data.
5. **XMP interop.** Test that Lightroom-compatible readers ignore the `craft-plugin` namespace and that LightCraft's
   own older writer preserves it; if not, write plugin records only to the catalogue.
6. **Input-point stages on proxies.** Smart previews are reduced sources. Measure output difference between proxy and
   full renders for denoise and deconvolution stages; mark entries "full source only" where it is visible.
7. **Two craft-libs revisions.** The kit needs one UI stack. Settle C1 before L1; it may pull unrelated UI changes.
8. **Sensitive fields.** GPS, faces and rights need a field scope on `document.read`; the spine has none yet (see
   below). Until it lands, those fields stay unreadable to plugins.

## Spine change requests

1. **A `catalog` family.** Section 6 of the spine lists eleven families; none fits a photo library (photos,
   versions, albums, stacks, keywords, recipes). Add `catalog` so DAM-style plugins port between LightCraft and any
   future media library.
2. **`develop.stage` is in the section 3 shapes table but not in Appendix A.** This chapter hosts `raster.effect`
   and `color.transform` at named develop points with a scene-linear layout, and needs no extra kind. Remove
   `develop.stage` from section 3.
3. **Field-scoped `document.read`.** GPS, faces and rights contacts need their own consent line. Add a `fields`
   scope (or a `document.read.sensitive` scope) to the permission table in section 8.
4. **Export-point stages may change size.** An export transform is not saved in the document, so it may crop or
   resize (LC008). State in [kinds.md](../kinds.md) that output size is free only in non-persistent slots.
