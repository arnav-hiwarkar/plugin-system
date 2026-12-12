# DesignCraft (DC): plugin research for the new Craft plugin engine

Lane: DesignCraft, a page-layout app in the same product class as Adobe InDesign. Inventory: [designcraft.tsv](designcraft.tsv), 100 rows, DC001 to DC100.
Scope: what layout users extend today, what DesignCraft already does natively, and what the host, the DesignCraft adapter and the shared kit must add. The new engine loads local `.craftplugin` files, runs Wasmtime first, has an isolated native option, gives plugins no network, defers the marketplace, and shares UI including the plugin window.
Nothing here is implemented. No row claims compatibility with any third-party plugin. Third-party names identify the jobs users bring; they never appear in the product (RULES 15).

## 1. Sources and how the rows were chosen

**Method.** This was a clean-room pass. I read only public vendor product pages, vendor help or release pages, Adobe Exchange listings, Adobe user-guide pages and trade-press product reviews, all found by web search. I did not read any SDK, plugin source, GPL code or installer. Calendar Wizard (DC081) is GPLv2: only its public product page was read.

**Selection.** Rows are real, named, independently sold or published InDesign extensions, chosen to cover the six areas the brief names:

| Area | Rows |
|---|---|
| Data merge and database publishing | DC001-DC015, DC081, DC083, DC100 |
| Imposition | DC016-DC020 |
| Publishing and output automation | DC021-DC026, DC031-DC034, DC041, DC042, DC049-DC052, DC062, DC087, DC089-DC093 |
| Missing and linked resources (links, fonts, packaging) | DC002, DC004, DC011, DC040-DC043, DC047-DC054, DC058, DC099 |
| Preflight and accessibility checks | DC040, DC041, DC044-DC046, DC055-DC057, DC061 |
| Text reflow, copyfit and typography | DC027, DC029, DC035, DC059-DC072, DC078, DC080, DC095 |

Tables, grids, charts, translation and review make up the rest of the inventory. I did not pad the list, and I made no popularity ranking.

**Counts.**

| Kind | Count | Meaning |
|---|---|---|
| plugin | 53 | Native or panel extension installed into the app |
| script | 14 | Script-panel tool |
| integration | 15 | Plugin that is the front end of an outside service or server |
| module | 5 | Add-on module of a parent plugin |
| suite | 2 | Bundle sold as one |
| builtin | 8 | The host's own feature, kept as a parity reference |
| adjacent | 3 | Stress case outside the layout app (PDF-stage imposition and preflight) |

That gives 89 real third-party extensions, 8 built-in references and 3 adjacent tools.

Thirteen rows depend on a network service, which RULES 16 forbids: DC005, DC010, DC014, DC033, DC034, DC090 and DC094-DC100. They stay in as labelled stress cases. Each says what still works offline, and the manifest validator must refuse the network part with a clear reason.

**Source quality.**

- **Strong: vendor product, help or release pages.** emsoftware.com, 65bit.com, zevrix.com, typefi.com, indiscripts.com, rorohiko.com, dtptools.com, the Kahrel pages on creativepro.com, kasyan.ho.ua and quite.com. Adobe user guides (helpx.adobe.com) back the built-in rows.
- **Medium: Adobe Exchange listings.** These are vendor-written and verified only by Adobe's listing process, and their compatibility fields vary.
- **Weak, flagged.**
  - DC019 cites a Softpedia page whose URL slug (IDRepeater) does not match the product name.
  - DC030 cites a Softpedia page.
  - DC044 cites a Markzware archive news page, not a product page.
  - DC028 cites Typefi's products index, which only mentions the free auto-size plug-in.
  - DC012 and DC035 cite trade-press release notes.
- **Shared pages.** The DTP Tools directory lists 14 items. DC039, DC061, DC073–075 and DC078–080 use that directory. DC077 cites the historical Page Control 2.2 announcement.
- **Limits.** I did not open any page directly; facts come from search-result extracts of these pages. Prices and versions are not used anywhere. Some Exchange listings may lag current InDesign releases.

## 2. Current DesignCraft source

**What I read.** Upstream `storytold/main` at `3352c3c78dcbc194b4d59640c127bb1270b41b60`, read through `git -C plugins-designcraft show storytold/main:<path>`. The archived project branch was at `abd40399`, the SHA the older plugins-home study apps-native §5.1 used. Line numbers below are for `3352c3c7`.

DesignCraft has no plugin host today. Its extension points are closed tables and enums. It does have a large native feature set, 577 registered command ids, and the new engine must keep every one of them working.

| Area | Where (path:line, symbol) | Shape today |
|---|---|---|
| Command registry | `crates/engine/src/cmd.rs:95` `CommandSpec`; `:178` `cmd!`; `:198` `static SPECS: OnceLock<Vec<CommandSpec>>`; `:273` `find_command` | Static table of `fn` pointers: `run: fn(&mut Session,&Value)->Result<Value>`, `enabled`, `menu`, `shortcut`, `params` as a description string, `journal`, `undoable` |
| Execution and undo | `crates/engine/src/lib.rs:813` `Session::execute`; `:872-929`; `:1006` `record_undo_step`; `HistoryEntry { label, doc: Arc<Document>, selection }` at `:69` | Undo is a whole-document `Arc` snapshot. Nested commands join the outer step through `in_undo_step` (`:879-882`). A failed command still records what it did (`:886-889`). Success passes run after each edit |
| Success passes | `lib.rs:910` smart reflow; captions `cmd/captions.rs:117,123`; `autosize_changed`; `keep_guide_selection_valid` | After every undoable command: smart text reflow (when `Prefs.smart_text_reflow`, `lib.rs:350`), live captions, auto-size, guide selection. All land in the same undo step |
| Panic guard | `crates/engine/src/guard.rs` | A panic inside a command becomes `EngineError::Internal`, and the document is restored |
| Composition | `crates/compose/src/cache.rs:120` `Cache`; `:262` `Cache::get(doc, sid, page)`; `crates/compose/src/lib.rs:344` `ComposedStory { frames, overset_at, … }`; `FrameText` `:289` | A signature-keyed cache of composed stories, one per page for stories shown on parent pages. `is_overset()`. Line, deco, table, note and object placements are public |
| Smart reflow | `lib.rs:1031` `smart_reflow` | Adds and removes pages for the primary story, and remembers deliberate removals |
| Preflight | `crates/engine/src/cmd/preflight.rs:20` `Issue { severity: &'static str, kind: &'static str, message, item, page }`; `:368` `check`; `:398` `check_document(d,&Cache,path,min_ppi,&mut LinkListChecks)`; `:634` `run`; submodules `ink_limit`, `white_overprint` | A fixed check list: overset, missing fonts and glyphs, missing or modified links, low ppi, RGB in print, empty frames, white overprint, ink limit. `check_document` needs no `Session`, so it can run off-thread. There are no profiles and no extension point |
| Data merge | Model: `crates/doc/src/datamerge.rs:115` `DataSource`, `:180` `Placeholder`, `:192` `MergeOptions`. Commands: `crates/engine/src/cmd/datamerge.rs:218` `preview_cmd`, `:250` `merge_cmd`, `:315` `MAX_MERGED_PAGES`. Parsing: `datamerge/parse.rs:64` `parse_csv` | CSV, TSV and sheets parsed into a typed `DataSource` with fingerprint and status. `MergeOptions.records/per_page/arrange` are `String`s. The source is re-resolved on open and refreshed relative to the document (`:717`, `:728`) |
| Links | `cmd/links.rs` (2,445 lines): `:465` `image_status`, `:766` `list`, `:937` `relinked_asset`; `cmd/native_links.rs`; `cmd/linked.rs` (story place-and-link); `Asset` `crates/doc/src/lib.rs:746` | Linked and embedded assets with fingerprint (size, mtime) and hash; missing, modified and refused states; relink to file, files or folder; update; embed and unembed; text-story links |
| Package | `cmd/package.rs:468` `package`; `OutputRoot` `:72` | Symlink-safe output root, copies links and fonts, collision-safe names |
| Imposition | `crates/pdf/src/export/booklet.rs:45` `BookletKind { SaddleStitch, TwoUpConsecutive }`; `:54` `BookletOptions`; `:74` `export_booklet`; command `file.printBooklet` in `cmd/export/formats.rs:6` | Only saddle stitch and consecutive 2-up. No perfect bound, signatures, creep, n-up, step-and-repeat or marks per cell |
| Output automation | `cmd/export_batch.rs:31` `ExportFormat { Pdf, Png, Jpeg }`, `MAX_FILES`, `MAX_VERSIONS`; `cmd/export/registry.rs`; `cmd/book.rs` (`ChapterBatch`, `MAX_BATCH_CHAPTERS`) | Layouts × versions export with name templates and presets; book paginate, sync and export |
| Command scripts | `crates/engine/src/script.rs:26` `parse`; `cmd/scripts.rs` `script.run` | JSON steps with `$N.path` references, bounded, run as one undo step, rolled back on failure |
| Automation roots | `crates/engine/src/file_access.rs` `AutomationRoots`; `crates/mcp/src/*` | Read and write roots that confine agent and MCP file access. This is the precedent for plugin `FileGrant`s |
| Tools | `crates/tools/src/lib.rs:520` `trait Tool: Send`; `:572` `create(id) -> Box<dyn Tool>` | Tools are already trait objects behind a string factory, so plugin tools need only a fallback arm |
| Panels | `crates/ui-egui/src/dock.rs:7` `DOCK_TABS`, `:11` `ICON_PANELS`, `:55` `FLOATING_PANELS` | `const` slices; there is no dynamic slot |
| Object effects | `crates/doc/src/item/effects.rs:103` `Effects` | A closed struct (see apps-native §5.1 for the raster plugin path) |
| Document model | `crates/doc/src/lib.rs:992` `Document` | No extension map. Plugin data has no home except `Asset.data` |

### 2.1 Behaviour to keep, and to keep better

Every native feature in the table stays native. Plugins extend these features and never replace them (RULES 2):

- **One command, one undo step.** This includes the success passes (reflow, captions, autosize) running inside the same step.
- **A failed command is recorded so it can be undone**, and a failed script rolls back.
- **The panic guard restores the document.** The plugin equivalent is a trap restoring the document.
- **Data-merge preview is temporary** and is restored before any other edit (`lib.rs:872-874`). Merged-page caps stay.
- **Link checks remember fingerprints** so they don't re-read unchanged files (`LinkListChecks`). Package output stays symlink-safe.
- **Book batch limits** (`MAX_BATCH_CHAPTERS`, `MAX_BOOK_PDF_BYTES`) and export caps (`MAX_FILES`, `MAX_PIXELS`) stay.
- **Automation roots.** Plugins get the same confinement, never more.

### 2.2 Gaps the inventory exposes

1. **No dynamic command row.** `find_command` only sees `SPECS`. This affects all rows.
2. **No preflight extension, profiles or typed severity.** `severity` is a `&'static str`. Affects DC040, DC041, DC046, DC055 and DC057.
3. **No plugin data on items, ranges or the document.** Affects DC002, DC006, DC025, DC026, DC058, DC083 and DC089.
4. **Imposition is two fixed kinds** with no plan type and no post-export PDF stage. Affects DC016-DC020 and DC045.
5. **No io registry.** There is no importer or exporter registry for plugin formats; `ExportFormat` is closed. Affects DC003, DC031, DC032, DC035-DC039 and DC068.
6. **No hooks.** There is no document event or hook surface: no DocChanged, BeforeExport, AfterExport, FontMissing, LinkStatusChanged or Reflowed. Affects DC023, DC053, DC060, DC073, DC088 and DC089.
7. **No compose query for plugins.** Overset, line metrics, page-of-range and the last-line width are reachable only inside the engine. Affects DC027, DC061, DC067 and DC095.
8. **No custom inline object.** An equation that composes as text needs a composer callback. Affects DC029.
9. **No headless batch over documents for plugins.** Affects DC007, DC021, DC041 and DC049-DC052.
10. **`MergeOptions` fields are strings,** not enums. This is a typed-boundary fix to make before plugins read them.

## 3. Proposed changes

These are typed shapes for the kit, the DesignCraft host and the DesignCraft adapter. Only wiring lives in the adapter (RULES 3). The aim is about 2,000 lines; D-SUITE estimates 2-2.5k.

### 3.1 Kit (shared, every app)

```rust
pub struct PluginManifest {
    pub id: PluginId,
    pub api: u32,
    pub runtime: Runtime,
    pub capabilities: Vec<Capability>,
    pub contributes: Contributions,
}

pub enum Runtime { Wasm, IsolatedNative { helper: HelperKind } }

pub enum Capability {
    DocumentRead(ReadScope),
    DocumentEdit,
    FileRead(GrantKind),
    FileWrite(GrantKind),
    Fonts,
    BackgroundJob,
}

pub enum GrantKind { UserPickedFile, UserPickedFolder, BesideDocument, PluginData }

pub struct FileGrant { id: GrantId, kind: GrantKind, root: CanonicalPath }
```

- **No network variant.** `Capability` has no network value at all, so a manifest that asks for the network fails to parse, with the reason "network is not available to plugins". DC005, DC010, DC014 and DC090 prove this.
- **Grants.** `FileGrant` is issued only by a host file dialog or a plugin-data folder. Paths are resolved by the host against the canonical root with the same no-redirect checks as `package.rs` `OutputRoot`. The guest sees only `GrantId` plus a relative path.
- **Isolated native.** `Runtime::IsolatedNative` runs in the kit helper process with the same capability set and no network. It is for font managers (DC053, DC054), companion editors (DC030) and drivers the wasm guest cannot hold (ODBC in DC002). It is off by default; enable is per plugin.
- **Shared UI.** Panel, plugin window, status-bar slot and canvas overlay are kit UI (the plugin window is shared by every app).

### 3.2 DesignCraft host (engine and doc)

**Dynamic commands.** Keep `CommandSpec` for built-ins. Add a registry that `find_command` consults after `SPECS`:

```rust
pub enum CommandSource { Builtin(&'static CommandSpec), Plugin(PluginCommand) }

pub struct PluginCommand {
    pub id: CommandId,
    pub label: String,
    pub menu: Vec<String>,
    pub params: ParamSchema,
    pub effect: CommandEffect,
}

pub enum CommandEffect { Query, Edit, EditJournaled }
```

- **Mapping.** `CommandEffect` replaces the two bools `journal` and `undoable` for plugin commands. A plugin cannot declare "journaled but not undoable" by accident.
- **Undo and passes.** `Session::execute` routes `Plugin` to the adapter and keeps the existing `before` snapshot, success passes and `record_undo_step`. That way the reflow, captions and autosize passes and one-command-one-step hold unchanged.

**Edits.** Plugins never get `&mut Document`. They send an `EditBatch` of typed operations that the host turns into ordinary built-in command calls inside the plugin command's undo step:

```rust
pub enum EditOp {
    Command { id: &'static str, params: Value },
    StoryReplace { story: StoryId, range: Range<usize>, runs: Vec<StyledRun> },
    SetPluginData { target: DataTarget, key: DataKey, value: DataValue },
    InsertVector { page: PageRef, rect: Rect, paths: Vec<PathData>, style: ObjectStyleRef },
}

pub enum DataTarget { Document, Item(ItemId), Range { story: StoryId, anchor: RangeAnchor } }
```

`EditOp::Command` reuses the 577 validated commands, so there is one source of truth. The others exist only where no command expresses the operation.

**Plugin data.** Add `Document.ext: DataBag`, `Item.ext: DataBag` and a story-level `RangeAnchor` table that survives edits. Anchors move with text the way index markers and xref anchors already do; reuse that mechanism, not a new one.

```rust
pub struct DataBag(BTreeMap<(PluginId, DataKey), DataValue>);
```

- **Unknown plugins.** Entries of uninstalled plugins are kept byte-for-byte on save, so a missing plugin never loses data.
- **Format.** The `designcraft-format` envelope gets a version bump. Old files load with empty bags.

**Compose query.** A read-only view over `Cache`, answered on the engine thread or from a snapshot:

```rust
pub struct FrameMetrics { pub frame: ItemId, pub page: Option<usize>, pub range: Range<usize>, pub lines: u32, pub last_line_fill: f32, pub overset_at: Option<usize> }

pub enum ComposeQuery {
    Story(StoryId),
    RangePage { story: StoryId, at: usize },
    Overset,
}
```

**Preflight.** Make `Issue` typed and pluggable, keeping the JSON shape `preflight.run` returns today:

```rust
pub enum Severity { Error, Warning, Info }

pub struct Issue { pub severity: Severity, pub kind: IssueKind, pub message: String, pub item: Option<ItemId>, pub page: Option<usize> }

pub enum IssueKind { Builtin(BuiltinIssue), Plugin { plugin: PluginId, code: String } }

pub struct PreflightProfile { pub name: String, pub builtins: BuiltinChecks, pub plugin_rules: Vec<PluginRuleRef> }
```

- **Rules run off-thread.** A `PreflightRule` hook receives a `DocSnapshot` (an `Arc<Document>` plus the composed cache view) on a worker, exactly as `check_document` can today.
- **Bounds.** Each rule has a time and memory budget. A rule that traps or times out becomes one `Info` issue naming the plugin, never a crash or a hang.
- **Profiles.** Stored in `Document.ext` under the host's own key, so a profile travels with the document.

**Data merge.**

- **Typed options.** Turn `MergeOptions.records`, `per_page` and `arrange` into enums (gap 10).
- **New sources.** Add `DataSourceProvider`, which parses a granted file into the existing `DataSource` shape (`fields`, `rows`, `fingerprint`). Merge, preview, placeholder and status code stay single.
- **Per-record content.** Add `MergeFieldGenerator`. It is called per record for a placeholder of role `Generated { plugin, key }`. It returns text, or vector paths (barcodes: DC012, DC071), before the host fills the record.

**Imposition.** Generalise `BookletOptions` into a plan the PDF writer executes:

```rust
pub struct ImpositionPlan { pub sheet: SheetSize, pub sides: Vec<SheetSide>, pub marks: MarkSet, pub creep: Option<CreepRule> }

pub struct SheetSide { pub cells: Vec<Cell> }

pub struct Cell { pub source: CellSource, pub at: Affine, pub clip: Rect }

pub enum CellSource { Page(usize), MergedRecord { page: usize, record: usize }, Blank }
```

- **Built-ins become plans.** `BookletKind::SaddleStitch` and `TwoUpConsecutive` become built-in plan generators, which keeps `file.printBooklet` exact.
- **Plugin plans.** A plugin `ImpositionProvider` returns a plan for perfect bound, signatures, n-up or step-and-repeat (DC016, DC017, DC019). The host validates it: every page appears at most as many times as declared, cells lie on the sheet, and the count stays under a cap.
- **Post-export stage.** A `PdfStage` hook (bytes in, bytes out, output grant only) covers DC020 and DC045 without opening the PDF writer.

**IO registry.** Importers and exporters are commands with a declared file kind:

- **Exporters** read a `DocSnapshot` and write to a `FileGrant`.
- **Importers** return a `DocumentBuilder` script of `EditOp`s into a new document, plus a loss report shaped like `file.idmlLosses`.
- **`ExportFormat`** stays for batch versions. Plugin exporters join `file.exportBatch` as `ExportFormat::Plugin(CommandId)`.

**Events (hooks).**

```rust
pub enum DocEvent {
    Opened,
    Changed { revision: u64, items: Vec<ItemId>, stories: Vec<StoryId> },
    Reflowed { added: Vec<PageId>, removed: Vec<PageId> },
    LinkStatus { asset: AssetId, status: LinkState },
    FontMissing { faces: Vec<FaceRef> },
    BeforeSave,
    BeforeExport { format: ExportTarget },
    AfterExport { files: Vec<GrantedPath> },
    HistoryChanged { labels: Vec<String> },
}
```

- **Delivery.** Events go after the command's undo step is recorded and are coalesced per revision.
- **Hooks that edit.** A hook that wants to edit runs its own `EditBatch` as a new command, which keeps one-command-one-step honest. It is then marked `caused_by` the triggering revision, and the host refuses a chain deeper than one, so DC088 and DC089 cannot loop.
- **Gating hooks.** `BeforeSave` and `BeforeExport` may only return `Allow` or `Refuse(reason)` within a time budget. A timeout allows the action and logs it; save is never blocked by a plugin.

**Inline objects.** `AnchoredObject` gets a `Plugin { plugin, kind, data, fallback: Arc<Asset> }` variant:

- **Composition.** The composer asks the plugin for `InlineLayout { advance, ascent, descent, glyph_runs | paths }` with a per-object cache key.
- **Missing plugin.** Composition uses the stored fallback image and preflight reports "missing plugin" (DC029).

**Links and fonts.**

- **`LinkResolver` hook.** It receives missing assets and offers candidate paths inside the plugin's grants. The host verifies bytes against `link_hash` and relinks through `links.relink` (DC048, DC049, DC099).
- **`FontProvider` (isolated native only).** It answers `FontMissing` with font bytes. The host loads them into the session font scope and never writes them into the document (DC053, DC054).

**Batch.** `BatchJob` opens documents headless in a separate `Session` on a worker, runs plugin commands, saves to grants and reports progress, with cancel between documents. It reuses `ChapterBatch` staging and commit so a failed batch never leaves half-written files (DC007, DC021, DC041, DC049-DC052).

### 3.3 DesignCraft adapter (wiring only)

- **Commands.** Register plugin commands into the registry; map `CommandEffect` to `journal` and `undoable`. Plugin menus go under a Plugins menu plus declared placements.
- **Tools.** Add the `crates/tools/src/lib.rs:572` `create` fallback arm: `plugin.<id>` maps to the kit tool proxy.
- **Panels.** Chain kit `PanelSlots` after `DOCK_TABS`, `ICON_PANELS` and `FLOATING_PANELS` (`ui-egui/src/dock.rs:7,11,55`). The plugin window is the kit's.
- **Preflight.** Append plugin issues in `preflight::check` and show plugin kinds in the panel with the plugin name.
- **Data merge.** Wire the provider into `data.source.select` by file kind and the generator into `datamerge::fill`.
- **Imposition.** Wire the plan into `file.printBooklet` and `file.exportBatch`.
- **Scripts and MCP.** Expose plugin commands to `script.run` and MCP with their `ParamSchema`. A plugin cannot call `script.run` (kit `refuse_scripts`).

### 3.4 Threads, performance and failure

| Contract | Rule |
|---|---|
| Edit commands | Run on the engine thread that owns `Session`; the guest gets a snapshot to read and returns an `EditBatch`. Default budget 2 s per call, with a cancel token. An `Interaction` preview runs at most one guest call per frame |
| Long work | `BackgroundJob` capability: worker thread, progress events, cancel between steps, one `EditBatch` per commit point. Each commit is an undo step labelled with the job |
| Read-only hooks | Preflight rules, exporters and compose queries run on workers against `Arc<Document>` plus `Cache`. No lock is held on the UI thread |
| Memory | Per-instance cap from kit K9; a guest that exceeds it traps. The whole-session cap is the sum of live instances (open question NEXT-WORK §5) |
| Trap or timeout in an edit | The document is restored to `before` (same as `guard.rs`), the command returns `EngineError::Plugin { plugin, reason }`, and the failure is shown once in the plugin window log |
| Missing plugin on open | The document opens. Data bags are kept, inline objects show their fallback, plugin placeholders show their last value, and preflight reports `MissingPlugin` |
| Grant revoked or file gone | The operation fails with a typed `GrantError`; link and data status change to missing through the existing status enums |
| Network request | Impossible by type; the manifest is refused at install |
| Performance | No guest call on the compose hot path except plugin inline objects, cached by key. Copyfit loops (DC027) use trial edits on a cloned `Document` plus `Cache` reuse, not the live session |

### 3.5 Persistence and undo

- **Undo.** Plugin edits are ordinary document changes and are undone by the existing `Arc<Document>` snapshot history. No plugin-owned undo stack exists.
- **Plugin data.** `DataBag` values are versioned by the plugin (`DataKey` carries a schema version). The host never interprets them.
- **Grants.** Stored per user, not in the document. A document only records relative paths, as links do today.

## 4. Families, rows and architecture

| Family | Rows | Architecture element |
|---|---|---|
| data | DC001, DC002, DC004-DC006, DC008, DC010, DC011, DC013-DC015, DC058, DC073, DC075, DC081, DC099, DC100 | `DataSourceProvider`, `RangeLink` and `ItemDataBag`, `MergeFieldGenerator`, `FileGrant` |
| automation | DC007, DC009, DC016-DC024, DC026, DC034, DC041, DC042, DC047, DC049-DC052, DC062, DC064, DC066, DC087, DC089-DC093 | `BatchJob`, `ImpositionPlan`, `PdfStage`, `CommandBridge`, `DocEvent` |
| codec | DC003, DC025, DC031-DC033, DC036-DC039 | IO registry: `Importer` with `DocumentBuilder`, and `Exporter` with `DocSnapshot`; `PdfTagHook` |
| observer | DC040, DC044-DC046, DC048, DC053-DC055, DC057, DC061, DC074 | `PreflightRule`, `PreflightProfile`, `DocEvent`, `FontProvider` |
| text | DC027, DC029, DC035, DC059, DC060, DC067, DC068, DC072, DC078, DC080, DC094-DC096 | `ComposeQuery`, `EditOp::StoryReplace`, `RangeAnchor`, inline objects |
| panel | DC028, DC056, DC063, DC065, DC077, DC079, DC082, DC091, DC097, DC098 | Kit `PanelSlots`, plugin window, canvas overlay |
| vector | DC012, DC030, DC069-DC071, DC083 | `EditOp::InsertVector`, generator placeholders |
| tool | DC076, DC084-DC086, DC088 | Kit tool proxy through the `tools::create` fallback |
| raster | DC043 | Guest image codecs, link bytes read, relink batch |

## 5. Deep traces

**DC007 Pagination of thousands of records**
1. The user runs the plugin command, which has `BackgroundJob`.
2. The job reads its `DataSource` through the provider.
3. For each record it builds an `EditBatch`: `page.insert` when the last frame is full, then `StoryReplace` into a template instance.
4. After each batch it asks `ComposeQuery::Overset`. When the record overflows, it moves the record to the next frame or page.
- **Commits.** Every 200 records it commits one undo step, so progress survives cancel and memory stays flat.
- **Native pass.** Smart reflow (`lib.rs:910`) runs inside each commit as it does for native edits. The plugin must not fight it: the job reads `DocEvent::Reflowed` and accounts for added pages.
- **Failure.** If record 3,412 traps, steps up to 3,400 stay; the trap is logged with the record index; the plugin window offers Undo all.

**DC027 Copyfit**
1. Read `FrameMetrics` for the selected story.
2. Clone the `Document` (cheap: `Arc` spreads).
3. Try tracking, word-spacing and size deltas within limits held in `ItemDataBag`, composing with a private `Cache`.
4. Pick the smallest change that clears overset and short-last-line targets.
5. Emit one `StoryReplace` batch of attribute changes.
- **Budget.** Limited per frame; on timeout no change is made and the result is "could not fit within limits".
- **Needs.** Read access to the composer. The guest gets metrics, not glyphs.

**DC016 and DC017 Imposition with step-and-repeat**
- **Plan.** The plugin computes an `ImpositionPlan` from the sheet size, label size, gaps and die-line layer name. Cells carry `MergedRecord` for variable data.
- **Validation.** The host validates the plan and renders through the same PDF path as `export_booklet`, so fonts, overprint and separations behave as in normal export.
- **Proof.** Built-in saddle-stitch output from the plan generator is byte-identical to today's `file.printBooklet` output for the same document; the existing test in `cmd/export/formats.rs:445` is the oracle.

**DC043 Link optimisation**
1. Enumerate links with effective ppi (reuse the ppi computation in `preflight.rs:398` `check_document`).
2. For each link over target, read its bytes through the grant, decode, resample and encode in the guest, and write to `Optimised/` inside the folder grant.
3. Relink all assets in one undo step.
- **Originals are never touched.** A file that changed during the run (fingerprint mismatch) is skipped and reported.

**DC029 Equations as text**
- The object stores MathML in its data. The composer calls `InlineLayout` for size and runs, and PDF export draws the returned glyph runs with the document's fonts.
- **Uninstalled plugin.** The stored fallback raster or vector draws and preflight shows `MissingPlugin`, so the document still exports exactly what was last seen, with no reflow.

**DC053 Font activation**
- On open, the host lists missing faces (today's preflight already finds them) and emits `FontMissing`.
- **Answering.** The isolated native helper answers with font bytes from the user's font manager. The host adds them to `FontScope` and recomposes once.
- **Failure.** If the helper is not running, nothing changes and preflight reports missing fonts as now.

**DC025 Accessible tagging**
- Roles, alt text and reading order live in `ItemDataBag` under the plugin's key. The plugin panel edits them as commands.
- **Export.** The PDF writer calls `PdfTagHook` for the structure tree.
- **Uninstalled plugin.** The export is untagged and preflight warns.
- **Alternative.** A host-native tag model instead of plugin data is the better long-term home and is listed as an open item, not decided here.

## 6. Creative uses beyond the inventory

- **House-rule preflight packs.** Ship a publisher's style rules (banned words, heading order, minimum caption size) as a plugin that adds `PreflightRule`s and a profile. It runs offline and its issues appear in the existing panel.
- **Merge-time generated content.** Per-record charts, maps from local shape files and QR codes for local URLs, all through `MergeFieldGenerator` returning vectors.
- **Edition diff.** On `AfterExport`, store a digest of every page in `Document.ext`. A panel then shows which pages changed between print runs, so only those plates are remade.
- **Translation round trip without network.** Export stories keyed by `RangeAnchor` to a file, translate it elsewhere, import it back, and get a reflow report naming every frame that became overset (DC094-DC096 offline path).
- **Agent-ready plugins.** Every plugin command already appears to `script.run` and MCP through `ParamSchema`, so automation roots and plugin grants compose.

## 7. Proof scenarios

Each is a behaviour test through public surfaces, plus one in-app step (RULES 17, 21).

1. **`a_plugin_command_is_one_undo_step_with_reflow`.** A plugin edit that overflows the primary story adds pages through smart reflow. One Undo removes both the text and the pages.
2. **`a_trapping_plugin_leaves_the_document_unchanged`.** A guest that writes then traps leaves `Arc::ptr_eq` with the before document. An error names the plugin.
3. **`a_network_manifest_is_refused_at_install`.** A manifest asking for network fails with the typed reason, and nothing is installed.
4. **`a_plugin_preflight_issue_shows_in_the_panel`.** A rule's issue appears with page and item. A rule that loops past its budget yields one `Info` issue, and the panel stays responsive.
5. **`plugin_data_survives_save_without_the_plugin`.** Save, uninstall, open, save, reinstall: the `DataBag` bytes are identical.
6. **`a_missing_inline_object_plugin_draws_its_fallback`.** Export matches the pixels from before uninstall. Preflight lists `MissingPlugin`.
7. **`builtin_booklet_through_a_plan_matches_print_booklet`.** Byte-identical PDF for saddle stitch and 2-up.
8. **`a_plugin_imposition_plan_with_a_page_outside_the_document_is_refused`.** Validation error; no file is written.
9. **`a_plugin_data_source_merges_like_csv`.** A JSON provider and the CSV of the same data merge to identical documents.
10. **`a_relink_outside_the_grant_is_refused`.** `LinkResolver` proposes a path outside its grant; the host refuses and the link stays missing.
11. **`a_cancelled_batch_writes_no_partial_files`.** Cancel mid-batch; the output folder holds only completed documents (staging commit).
12. **`a_hook_cannot_retrigger_itself`.** A DocChanged hook that edits runs once, and its own edit does not fire it again.
13. **In app:** install a local `.craftplugin`, see its panel in the plugin window, run its command from the menu, undo, save, reopen without it, and export.

## 8. Limitations

- **Unverified sources.** I could not open pages; every fact comes from search extracts of the cited pages. Weak sources are flagged in §1.
- **Repo reads.** I read the upstream DesignCraft source directly. The apps-native study's line numbers are for `abd40399`, and this document uses `3352c3c7`. I did not build or run anything, and no code was changed.
- **Unmeasured budgets.** Budgets (2 s, 200 records per commit) are starting values to measure, not decisions.
- **Design choices for these cases.** Accessibility tags belong to the host document. A hot folder is eligible only as an explicit, revocable, foreground-session directory grant with bounded enumeration. Defer unattended services. Wasm ships first. Native follows platform proof.
