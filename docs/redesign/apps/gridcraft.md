# GridCraft plugin research

Research lane for GridCraft (GC), the spreadsheet app. It covers what spreadsheet users extend today, what GridCraft does now, and what the shared plugin engine would need for GridCraft to host that work. Rows are in [gridcraft.tsv](gridcraft.tsv) (GC001 to GC100).

The target engine is local `.craftplugin` files on Wasmtime, with an isolated native option, no plugin network access, the marketplace deferred, and the shared UI including the plugin window. Nothing in this document is implemented. No row claims compatibility with any other product's add-ins.

## 1. Source state

- **Repository:** `../main/gridcraft` (storytold/gridcraft), read-only at HEAD `a13d6261ae6585032c7150415f3609950eda4cc7` (2026-12-11, "Docs: correct Launcher and LoopCraft links (#5353)"). The working tree was clean.
- **Not used:** `plugins-gridcraft`. This workspace has no such mirror, so no `storytold/main` ref existed to `git show`. Every path below is relative to the gridcraft checkout.
- **Layers** (from `AGENTS.md`, checked by `cargo xtask layers`):
  - L0: `core`, `numfmt`, `pdf`, `sandbox`
  - L1: `formula`, `functions`, `math`
  - L2: `model`, `calc`, `xlsx`
  - L3: `chart`
  - L5: `engine`
  - L6: `ui-egui`, `mcp`
  - L7: `apps/*`

  The workspace forbids `unsafe`.

### What exists today

| Area | Where | What it does |
|---|---|---|
| Extension point | `crates/engine/src/cmd/extra.rs:322` `home.addIns` | Returns `{"addIns": []}` with the hint "Use gridcraft-cli mcp or Automate › scripts". There is no plugin API. `docs/gaps.md:177` (gap 21) says: "no plugin or custom function API … 25–40 h plus an owner decision". |
| Function registry | `crates/functions/src/lib.rs`: `FnSpec`, `lookup` (line 250), `call` (line 271), `Ctx` trait, `Category::AddIn` | A static `&'static FnSpec` table built once. `Ctx` gives functions only date system, now, random, computed criteria, budget and lambda calls. |
| Function dispatch | `crates/calc/src/eval/call.rs:302` `Evaluator::builtin` | An unknown name falls back to defined-name LAMBDA, otherwise `#NAME?`. |
| Web functions | `crates/functions/src/info.rs:429` | `WEBSERVICE` and `FILTERXML` exist and return `#VALUE!`. |
| Recalc | `crates/calc/src/recalc.rs`: `Calc` (line 43), `recalc_all` (331), `cells_changed` (364); `recalc/graph.rs` `Graph` | A static precedent graph with an interval reverse index, topological dirty evaluation, on-demand evaluation for dynamic references, iterative loops, and spill arbitration (`Standing`). Each formula has a work budget (`evaluate_bounded`). `docs/architecture.md:266`: "No threading in calc". |
| Error values | `crates/core/src/value.rs` `CellError` | Already has `GettingData`, `Busy`, `Timeout` and `Blocked`, which an async or sandboxed function can reuse. |
| Commands | `crates/engine/src/cmd.rs` `CommandSpec {id, label, menu, shortcut, params, enabled, run, journal, undoable}`; `Session::execute` (`lib.rs:720`) | Panels act only through `app.run(id, params)` (rule 14). |
| Undo | `Session::group_begin`, `group_end`, `group_rollback` (`lib.rs:976`) and `HistoryEntry` | Snapshot undo built on `Arc<Workbook>`. |
| Trust | `lib.rs:159` `Trust::{Local, FromFile}` | `allows_code()` is true for `Local` only. `receive()` spreads `FromFile` taint when content is pasted. |
| Macros | `crates/model/src/macros.rs` `Macro`, `Step`, limits (`MAX_MACRO_STEPS` = 10,000, depth 4)<br>`crates/engine/src/macros/`: `policy.rs::macro_policy` (Allow, Ask, NeedsPermission, Deny by command id), `run.rs` (`gate`, `footprint`, `run`, `Machine` step debugger), `recorder.rs` | Typed declarative command lists that run as one undo step. Stored in a JSON field, or in hidden `_gc_macro_*` names in xlsx. Newer-format macros are kept unread (`macros_unread`). |
| Scripts | `automate.*` in `cmd/extra.rs:236` onward | An older command-list feature. Scripts from a file need `automate.trustScripts`, and steps that reach outside the workbook are refused. |
| VBA | `crates/model/src/workbook.rs:315` `vba_project` | Carried through unchanged and never run. `docs/gaps.md` still says "dropped on open"; that line is stale. |
| Python cells | `crates/model/src/python.rs` `PyCode`; `crates/engine/src/cmd/python.rs` `python.set`, `python.output` | Code and cached results are stored. New code shows `#BLOCKED!`. Calc treats a Python cell as a node that reads nothing (`docs/architecture.md`, "Python cells"). |
| Sandbox | `crates/sandbox/src/lib.rs`: `Policy` (read and exec path lists, at most 64), `Canary`, `launch_command`, `handle_args`, `support` | Confines helper processes with Landlock and seccomp on Linux, or `sandbox-exec` on macOS. A canary check runs before exec. Exit 97 means refused. Windows and the web refuse. It is built and tested but nothing runs Python yet. |
| File confinement | `crates/engine/src/file_access.rs` `AutomationRoots::check` | Read and write roots for MCP and automation (rule 18). |
| Links | `crates/engine/src/links.rs` `LinkPolicy::Confirm`, `classify`, `open_confirmed_link` | Only `http`, `https` and `mailto` leave the app, and only after the user confirms. |
| Data import | `data.getData`, `data.fromTextCsv` | Take a path or text (CSV, TSV, JSON records). |
| Ribbon-only data commands | `data.fromWeb`, `fromDatabase`, `fromSqlServer` and others | Listed in `catalog.rs`. |
| Refresh | `data.refreshAll` → `cmd/pivot/layout.rs:234` | Refreshes pivots only. There is no query or connection model. |
| Pivots | xlsx | Pivots on a data connection or the Data Model are preserved on save. |
| Charts | `crates/model/src/features.rs:501` `ChartKind` | A closed enum of 29 kinds (column to `Combo`). Rendered by the `chart` crate (`render.rs`, `raster.rs`, `sparkline.rs`). |
| Agents | `crates/mcp` | MCP over stdio. Talks to the desktop app's loopback control channel or a headless `Session`. |
| UI | `crates/ui-egui` | `panes.rs`, `macro_editor.rs`, `macro_ui.rs`, `code_editor`, `dialogs`, `ribbon`, `function_library.rs`. Colours come from `theme::Tokens`. |

### Old behaviour to keep

1. **Macro command policy.** The deny prefixes (`file.`, `app.`, `window.`, `automate.`, `macro.`) and the `NeedsPermission` list for file readers and exporters must also govern plugin-run commands. A plugin is not a way around `macro_policy`.
2. **Trust.** A workbook opened from a file (`Trust::FromFile`) never runs active content without asking. Plugin functions are installed code, not document content, so they may calculate in an untrusted workbook. Workbook-stored plugin *data*, such as a stored query or a stored model, may not trigger refresh or file access until the user trusts the workbook.
3. **One undo step.** A plugin action is one history entry, or it is rolled back whole (`group_rollback`). Macros already promise this.
4. **Cached values are the truth offline.** The Python cell model (cached result plus stale flag) is the pattern for every connector and async function. A save never drops a cached value it cannot recompute.
5. **Unread data is never destroyed.** Like `macros_unread` and `vba_project`, plugin data whose plugin is missing or newer stays byte-for-byte through a save.
6. **Formula budget and determinism.** Every formula has a work budget. Volatility is explicit (`FnSpec::volatile`). Spill arbitration does not depend on evaluation order.
7. **Headless parity.** Rule 14: everything a plugin panel does must also be callable through commands, the CLI and MCP.
8. **The `#BLOCKED!` convention.** It means "not allowed to run here". It must not be reused for a missing plugin, which has its own state (§3.4).

### Gaps the plugin system must close

- No dynamic function registry: `lookup` returns a `&'static` entry.
- No async value in calc: `GettingData` exists but nothing produces it.
- No connection or query model, so refresh covers pivots only.
- No custom chart kinds.
- No panel contribution point in `ui-egui`.
- No calc events (recalc done, timing).
- `CellError` has no stale marker; staleness lives outside the value.
- No threading in calc, so plugin function calls run on the recalc thread.
- `docs/gaps.md` and `docs/architecture.md` disagree with the code on VBA and on unmodelled-part preservation (`model/src/preserved.rs` exists). Fix them before writing the plugin docs.

## 2. Selection and sources

The rows are real, named spreadsheet extensions, chosen to stress the six areas in this lane's brief:

- **Formula recalculation:** GC019, GC024, GC025, GC078, GC080, GC081.
- **Custom functions in a sandbox:** GC012, GC032, GC034, GC062, GC063, GC064.
- **Data connectors under the offline rule:** GC003, GC011, GC039–GC060.
- **Macros:** GC008, GC009, GC065–GC068.
- **Reporting:** GC046–GC054, GC088, GC094.
- **Charts:** GC089–GC093, GC036, GC038.

Productivity suites (GC069–GC077) cover the command and panel surface.

**Counts:**

| Kind | Rows |
|---|---|
| plugin | 44 |
| integration (vendor service front-ends) | 25 |
| builtin (first-party features delivered as add-ins or that act like them) | 15 |
| suite | 9 |
| adjacent (labelled stress cases, not plugins to host) | 7 |

That makes **78** third-party extensions (plugin, suite or integration) and **15** first-party baselines.

The adjacent rows are:
- GC018 Data Visualizer, retired by Microsoft in March 2026.
- GC030 Analytica.
- GC037 DAX Studio, a separate tool, included because GridCraft has a 41k-line `dax` crate.
- GC061 Zapier.
- GC077 Office Tab, window chrome, which plugins are denied.
- GC095 XLS Padlock and GC096 DoneEx, compiled or obfuscated workbooks that the host will refuse.

**Not in the table:**
- **SDKs and developer frameworks:** excluded under the clean-room brief. Example: the .NET add-in SDK at https://excel-dna.net/ was seen in a status check and deliberately left out.
- **Spreadsheet comparison:** xlCompare was dropped because its site did not answer. Spreadsheet Compare (GC006) and Synkronizer (GC086) cover that job.
- **Popularity:** no row claims a ranking. Vendor figures such as "150,000+ users" are not repeated as fact.

### Source quality

- All 100 source URLs are distinct and absolute.
- On 2026-12-12 a plain HTTP fetch returned 200 for 83 of them and 202 for one (Morningstar, https://www.morningstar.com/business/brands/data-analytics/products/excel-add-in).
- 16 sites block automated fetches with 403 or 406 (Cloudflare or a WAF). I confirmed each one's existence and its URL path through web search results instead:
  - Lumivero product pages: https://lumivero.com/products/atrisk/ and its sibling paths
  - https://www.xlstat.com/
  - https://numxl.com/products
  - https://real-statistics.com/real-statistics-resource-pack/
  - https://macabacus.com/features/tracing-tools
  - https://cdata.com/excel
  - https://www.datarails.com/products/fpa/
  - https://www.jedox.com/en/platform/excel/
  - https://upslide.com/features/link-excel-powerpoint/
  - https://www.spglobal.com/marketintelligence/en/solutions/cap-iq-pro-office
  - Microsoft Marketplace (OfficeConnect)
  - the Microsoft download page for Fuzzy Lookup
  - the Microsoft Garage page for Excel Labs

  These rows rest on search evidence, not a page I read in full.
- Four market-data rows cite library guides or vendor announcements, because the vendors' own pages are behind a login:
  - Bloomberg: https://guides.library.upenn.edu/bloomberg/excel
  - FactSet: https://guides.smu.edu/factset/excel
  - LSEG: https://www.lseg.com/en/data-analytics/products/workspace/updates/lseg-launches-workspace-add-in-for-excel-and-powerpoint
  - Oracle documentation: https://docs.oracle.com/en/cloud/saas/enterprise-performance-management-common/svpbc/overview.html
- Raw status logs are in the sibling folder `gc-evidence/` (`status.txt`, `status2.txt`, `final-status.txt`). It is not part of the copied deliverables.
- **Facts used from sources:**
  - Fuzzy Lookup needs .NET and VSTO on Windows.
  - Jedox's offline mode shows 0 until the next refresh (https://www.jedox.com/en/platform/excel/ and Jedox's knowledge base).
  - TBarCode redraws a barcode when its bound cell changes (https://www.tec-it.com/en/software/barcode-software/office/excel/Default.aspx).
  - Bloomberg BDP, BDH and BDS need a live terminal login (Penn guide).
  - UpSlide is Windows-only (search evidence).
  - Data Visualizer was retired in March 2026 (https://support.microsoft.com/en-us/visio/about-the-data-visualizer-add-in-for-excel).

## 3. Proposed host and adapter changes

This section proposes shapes; it is not code. The kit owns what is generic: the manifest, capabilities, Wasmtime and native hosts, the plugin window and panels. GridCraft's adapter owns spreadsheet types. Names are ours, in plain words.

### 3.1 Capabilities (manifest, checked at install, shown in the plugin window)

```rust
pub enum GridCapability {
    Functions { namespace: Namespace },
    ReadCells(Scope),
    WriteCells(Scope),
    Commands { ids: Vec<CommandId> },
    Panels,
    ChartKinds,
    Connectors { sources: Vec<SourceKind> },
    Files(FileGrant),
    WorkbookData,
    CalcEvents,
}
pub enum Scope { Selection, NamedInputs, Workbook }
pub enum SourceKind { LocalFile, LocalFolder, Clipboard, Snapshot }
pub enum FileGrant { PickedPerUse, Folder(GrantId) }
```

`SourceKind` has no network variant. RULES 16 is enforced by the type, not by a check: a remote connector (GC039–GC060) can only ship as a `Snapshot` importer for files the user exported elsewhere. A future network capability would be a new variant and an owner decision.

### 3.2 Worksheet functions (UDFs)

```rust
pub struct FunctionDecl {
    pub name: FnName,
    pub params: Vec<ParamDecl>,
    pub returns: ReturnKind,
    pub volatility: Volatility,
    pub cost: CostClass,
    pub description: I18nKey,
}
pub struct ParamDecl { pub name: I18nKey, pub kind: ParamKind, pub optional: bool, pub repeat: bool }
pub enum ParamKind { Number, Text, Bool, Any, Range, Array }
pub enum ReturnKind { Scalar, Array { max_cells: u32 } }
pub enum Volatility { Pure, Volatile, Seeded }
pub enum CostClass { Inline, Batched, Job }
```

- **`FnName`** is `NAMESPACE.NAME`, for example `RSK.NORMAL`. A plugin function can never shadow a built-in or another plugin's function, because registration refuses the clash. That keeps `lookup` total and avoids a silent `#NAME?` change.
- **Registry.** `gridcraft_functions::lookup` gains a session registry, `FnRegistry`: an immutable `Arc` swapped in when plugins are enabled or disabled. The built-in table stays static. `Evaluator::builtin` checks built-ins, then the registry, then names. Disabling a plugin bumps the registry generation, so its cells become dirty.
- **`Pure` and `Inline`** run in the Wasmtime guest on the recalc thread. They have:
  - fuel derived from the cell's existing work budget, so a runaway function hits the same `#CALC!` path as a hostile LAMBDA;
  - a memory limit per instance;
  - no host calls except reading the arguments already passed.

  Arrays reuse `scalar_args` lifting.
- **`Seeded`** functions (GC019, GC024, GC025) get a deterministic seed in `SampleCtx` from the simulation run. A normal recalc gets a fixed seed per cell, so opening a file gives the same numbers.
- **`Batched` and `Job`** functions return `CellError::GettingData` at once and queue a request. When the request finishes, the result arrives as a host-applied value change that is not undoable, like a pivot refresh, and the cell's dependents recalculate. A cell whose function is a `Job` keeps its previous cached value, shown with a stale badge, until the new one lands.
- **Missing plugin.** A new `CellError` is not needed. The cell keeps its cached value, the plugin window lists the missing function, and recomputing it gives `#NAME?` only if the user removes the cached value. This follows the Python-cell pattern.

### 3.3 Cell reads and edits

- Read: `grid.read(range) -> CellBlock`, values and formulas within `Scope`.
- Write: `grid.apply(EditPlan) -> ApplyReport`. An `EditPlan` is a list of existing command ids and params.
  - The adapter runs it inside `group_begin` and `group_end` under the plugin's name.
  - Every step passes `macro_policy`.
  - Any failure runs `group_rollback`.
  - A plugin action is therefore always one undo step and always reachable headless (`plugin.run` from the CLI and MCP).
- Preview: `EditPlan::preview` reuses the macro `footprint` code, so suites (GC069–GC072) and diff-merge tools (GC086) can show what will change before applying.

### 3.4 Workbook data and persistence

- Plugin data is stored per plugin id and version:
  - In JSON it is a `plugins` field.
  - In xlsx it is one hidden-data item per plugin, through `cmd/stash.rs`, like macros.

  This covers stored queries (GC003), assumption metadata (GC023), tree models (GC020), data-set definitions (GC021) and link maps (GC094).
- It is limited by `stash::MAX_ITEM_CHARS`. Larger state goes in plugin-owned files under the plugin data folder, never inside the workbook.
- A missing or newer plugin's data is kept unread, as `macros_unread` is.
- A cell-attached annotation (`CellTag { plugin, key, value }`) follows structural edits through the reference-rewriting code in `docs/architecture.md` "Reference rewriting". Without that, assumption cells lose their tags on row insert.

### 3.5 Connectors (offline)

```rust
pub trait Connector {
    fn describe(&self) -> SourceDescriptor;
    fn read(&self, src: &SourceHandle, req: &ReadRequest) -> Result<TableChunk, ConnectorError>;
}
pub enum RefreshOutcome { Fresh(SnapshotId), Stale { kept: SnapshotId, reason: StaleReason }, Failed(ConnectorError) }
pub enum StaleReason { Offline, SourceMissing, Untrusted, Cancelled }
```

- A `QueryTable` binds a sheet table to `{connector, source, steps, snapshot}`.
- `data.refreshAll` (today pivots only, `cmd/pivot/layout.rs:234`) is extended to refresh query tables first, then pivots, in dependency order.
- Refresh runs as a job off the UI thread. The result lands as one non-undoable structural edit, which matches today's pivot refresh, with the outcome in the status bar and the command result.
- Every refresh failure keeps the last snapshot. There is no silent zero; that is the opposite of Jedox's documented offline behaviour.
- Write-back tools (GC046, GC050, GC051, GC053, GC055, GC056) get a typed `PendingChangeset`. Edits made while offline are recorded. Because no network exists, "submit" exports the changeset to a picked file. That is labelled unsupported in the UI (rule 15), not shown as success.

### 3.6 Charts and reporting

- `ChartKind` gains `Plugin { kind: PluginChartKind }`. The plugin returns a vector `DrawList`: paths, text and fills in chart space. The `chart` crate places it in its axis and plot frame, and the existing raster, SVG and PDF paths render it.
- The model is saved with a fallback picture in xlsx, so Excel and builds without the plugin still show something.
- Builder-style plugins (GC092, GC036) need no new kind. They emit a built-in `Chart` plus helper ranges through an `EditPlan`.
- Report exports (GC038, GC089, GC094) call the existing export commands with a picked path. That is `NeedsPermission` under macro policy, so the user approves the file.

### 3.7 Events, panels and the plugin window

- **Events** (`CalcEvents`, read-only, coalesced per recalc):
  - `RecalcDone { cells, elapsed }`
  - `NodeTimings` (opt-in profiling, GC078)
  - `SelectionChanged`, `WorkbookOpened`, `BeforeSave`
  - `CellChanged { watched }` for GC097 barcode redraw, delivered only for ranges the plugin watches
- **Panels** use the kit's shared painter. They dock in `ui-egui/src/panes.rs`, take `theme::Tokens` colours, and are keyboard reachable with accessible names (rule 21).
- **Plugin window.** The shared window lists installed `.craftplugin` files, capabilities, enabled state, functions contributed and missing, workbook data held, and the last refresh outcomes.
- **`home.addIns`** returns the installed list instead of an empty array.

### 3.8 Macros and native code

- **Macro steps.** Plugin commands become macro steps. `macro_policy` treats an unknown `plugin.` id as `Ask` in a `FromFile` workbook, and refuses it when the plugin is missing.
- **Native option.** Native code (GC007 runner, GC027 solver binaries, GC028, GC062–GC064) runs only through `gridcraft-sandbox`:
  - `Policy::read` covers the plugin folder and a temporary exchange folder;
  - `Policy::exec` covers the plugin's own binaries;
  - nothing is writable except the exchange folder, which needs one new `Policy::write_one` capability (today's policy has no write);
  - the canary probe must pass.
- **Windows and the web** have no confinement (`support()`), so native plugins are refused there and their cells show `#BLOCKED!`. That is the existing meaning.

### 3.9 Threads, performance and failure

- **Threads.**
  - Calc is single-threaded, so `Inline` UDF calls block it. Instances are pooled per plugin and limited by fuel.
  - `Batched` calls are grouped per recalc pass: one guest call per function name with all argument tuples. This is the remedy for row-per-cell data functions (GC043).
  - Jobs (refresh, simulation, solver) run on a worker against an `Arc<Workbook>` snapshot. They return an `EditPlan` or a `TableChunk` that is applied on the UI thread if the workbook revision still matches, and re-queued or reported if not.
- **Performance budget.** A UDF call should cost no more than a few built-in calls. The proof (§6) uses the 100k-row benchmark the roadmap already tracks (formula entry at 420 ms, save at 488 ms).
- **Simulation (GC019).** Each iteration on a forked `Calc` reuses `cells_changed` on only the assumption cells, never `recalc_all`.
- **Failure.**

  | Failure | Result |
  |---|---|
  | Trap or out of fuel | `#CALC!` in the cell; a plugin log entry; three traps in one pass disable that function for the session, with a notice |
  | Panel crash | Panel closed with a message; workbook untouched |
  | Job error | `RefreshOutcome::Failed`; snapshot kept |
  | Native refusal | Exit 97 → `#BLOCKED!` and the reason in the log |

## 4. Families → architecture

| Family | Rows | Host seam |
|---|---|---|
| data | GC001, 003, 004, 011, 012, 014, 017, 019, 021, 023–025, 031–035, 037, 039–060 | FunctionDecl (§3.2), Connector and QueryTable (§3.5), EditPlan output (§3.3) |
| tool | GC002, 022, 026–029 | OptModel on a forked Calc, a job, native solver under the sandbox (§3.8, §3.9) |
| automation | GC007–009, 061–068, 098, 099 | Macro steps, sandboxed native runner, async functions; network rows are stress cases |
| observer | GC005, 006, 078, 080–084, 086, 087 | Read-only WorkbookGraph and CalcEvents; diff model |
| panel | GC013, 015, 073, 074, 077, 079, 085, 088 | Shared panels, commands only (rule 14) |
| action | GC069–072, 075, 076 | Command registration, EditPlan with preview |
| graph | GC018, 020, 030, 036, 038, 089–094 | `ChartKind::Plugin` DrawList, chart builders, exports |
| codec | GC095–097 | Cell-bound objects (GC097); refusal stress cases (GC095, GC096) |
| scene | GC010, 100 | Panel with offline assets; geocoding from local data only |
| text | GC016 | Defined names, formula parse and diagnostics |

## 5. Deep traces

**@RISK (GC019): simulation over recalc.**
1. The user marks assumption cells with `RSK.*` functions (`Seeded`), and output cells with a `CellTag`.
2. Run starts a job: fork `Calc` and the `Arc<Workbook>`; for i in 1..N, set the seed, run `cells_changed` on the assumption keys, and copy the tagged outputs to a column buffer.
3. The job ends with an `EditPlan` that writes a report sheet and a chart. That is one undo step.

Risks:
- Volatile built-ins (`RAND`, `NOW`) inside the model must use the job's seeded `Ctx::random`, or runs are not reproducible. `Ctx` already routes `random`, so the fork has to substitute it.
- Iterative-calc models (`PassHost::iterate_loops`) multiply the cost. The job must report its per-iteration time and stop at a time cap.

**Bloomberg BDP, BDH, BDS (GC039): a network function offline.**
- On a GridCraft machine with no plugin network, the plugin can only exist as a `Snapshot` importer of terminal exports.
- A workbook arriving with `BDH(...)` formulas and cached values keeps them. Each cell is a missing plugin function with a cached value: no `#NAME?` storm, and the save writes the formulas and values back unchanged.
- This is the test that the missing-plugin rule (§3.2) preserves work.

**Oracle Smart View (GC046) and Jedox (GC053): write-back.**
- Grid binding maps cells to cube coordinates as `CellTag`s.
- Edits made while offline accumulate in a `PendingChangeset` in plugin data.
- The UI shows a pending badge and a "Submit not available offline" state (rule 15).

Jedox documents showing 0 until refresh in offline mode. GridCraft instead keeps the last value and marks it stale. The proof covers this difference.

**FastExcel (GC078): profiling recalc.**
- Needs `NodeTimings` from `Calc`: a time per `Key`, aggregated per sheet and range, behind an opt-in flag so normal recalc pays nothing.
- The panel ranks the slowest formulas and links to them with `edit.goTo`.
- It must not run a recalc of its own. It asks for `formulas.calculateNow`, which runs through the command registry.

**Zebra BI (GC089): a custom chart kind.**
- A `ChartKind::Plugin` with a DrawList for variance bars and small multiples.
- It must survive the existing chart paths: render, raster, PDF print, and xlsx with a fallback picture.
- Selecting it outlines source ranges like built-in charts (the roadmap's #4389 behaviour), through the same range binding.

**PyXLL and xlwings (GC063, GC064) against GridCraft's Python cells (GC007).**
- One runner design serves both: the native helper under `gridcraft-sandbox`, a request-and-reply protocol over stdin and stdout, and typed values only.
- Python cells stay a built-in feature. The runner is a native plugin package, which keeps the interpreter out of the app.

## 6. Proof scenarios

1. **UDF parity and budget.** Install a Wasm plugin `STAT.TRIMMEAN2`. On the 100k-row benchmark, a column of plugin calls recalculates within the same order as the built-in; the roadmap timings are the reference.
   - A plugin loop with no end gives `#CALC!` in that cell only.
   - The rest of the sheet calculates.
   - Undo history is unchanged.
2. **Missing plugin.** Save a workbook using `RSK.NORMAL`, uninstall, reopen.
   - Values are unchanged; the plugin window lists the missing function.
   - Save, reinstall, reopen: the formulas are identical bytes in `xl/worksheets`.
3. **Offline refresh.**
   1. A `LocalFile` query table refreshes from a CSV.
   2. Delete the CSV and refresh: `Stale{SourceMissing}`, values kept, status text shown, the command result says stale.
   3. Untrusted workbook: refresh refused until the workbook is trusted.
4. **Simulation determinism.** Run 1,000 iterations twice with the same seed: equal reports. Cancel halfway: the workbook and undo are unchanged.
5. **Plugin chart round trip.** Insert a plugin chart, print to PDF, save xlsx, open without the plugin: the fallback picture shows. Reinstall: the chart is live again.
6. **Native solver refused.** On a platform where `support()` is `Unsupported`, the solver plugin's run returns a refusal through the command and MCP, and decision cells are untouched. On Linux, a solver binary that tries a TCP connection fails the canary and exits 97.
7. **Macro policy holds.** A plugin `EditPlan` containing `file.save` is refused whole. A macro that calls a plugin command in a `FromFile` workbook asks first.
8. **Headless.** Every scenario above also runs through `gridcraft-cli` and MCP with `--automation-read-root` and `--automation-write-root`.

## 7. Creative uses beyond the rows

- **Unit-aware functions.** A Wasm namespace that carries units and returns `#VALUE!` on a mismatch.
- **Assumption registry for audits.** Combine GC019's tags with GC088 evidence links, so every input cell cites its source document.
- **Local "data type" cards** (GC011) backed by a bundled offline data set, such as currencies or ISO country codes.
- **Recalc linting during editing.** GC081's spill-aware checks, run on `RecalcDone`.
- **Cross-app links.** A GridCraft range feeding a chart object in another Craft app (GC090, GC094), through the shared kit's object links instead of copy and paste.

## 8. Limitations

- Every capability, type and event in §3 is proposed. None was built or tested.
- GridCraft was read at one commit. No `plugins-gridcraft` mirror exists here, and its STATUS and plugin history were not checked.
- 16 sources are confirmed by search rather than a full page read (§2). The vendor feature claims are the vendors' own.
- Some rows are tied to vendor services (GC039–GC060, GC098–GC100). Under the no-network rule they cannot work as their vendors intend; they are listed to test the offline design, not as hosting targets.
- No non-Craft SDK documentation, GPL source or installed product was read. Rubberduck (GC067) and Daniel's XL Toolbox (GC038) are open-source; only their product pages were opened.
