# GridCraft

Revision 2 · 12 December 2026 · D24, D56–D58, D63–D65, D68, D76, D78, D88–D89, D91, D94–D95, D99, D102, D105 and D144.

Design for Excel workflows. Nothing described in this chapter is built yet.
Source claims are from the study except for [verified symbols](provenance.md)
and the [private calculation path](#private-calculation-path) checked at the study pin.
The source paths below point into the GridCraft tree named in the studies.
[Spine](../00-spine.md) · [adapter](../adapter.md) · [document API](../document-api.md) ·
[permissions](../permissions.md) ·
[UI](../ui.md) · [persistence](../persistence.md) ·
[Excel custom-function evidence](../research/prior-art.md#excel-custom-functions)

## 1. Snapshot

GridCraft is a formula spreadsheet. The earlier inspection used
`a13d6261ae6585032c7150415f3609950eda4cc7`.
The core crates are `core`, `formula`, `functions`, `model`, `calc`, `xlsx`,
`chart`, `engine`, `ui-egui` and `mcp`. `pdf` and `numfmt` remain native services.

| Boundary | From study, not verified |
|---|---|
| UI pins | Craft UI via direct dependency in `crates/ui-egui/Cargo.toml`, craft-libs `842aedc3b7fdd1500d095ba4fd62a7b60e8b04da`, egui `b9770908e0f304896f9658d239a7b29cf8af1564`. Other library pins serve nightly support. |
| Web | Study names a web target where native confinement is unavailable. Verify actual entry point, browser calc integration and print/export before publishing a web offer. |
| Registry | `crates/engine/src/cmd.rs` `CommandSpec`, `lib.rs:720` `Session::execute`. Exact unique count is absent from the study. Count runtime registrations separately from ribbon-only catalog rows. |
| Document | `Arc<Workbook>`, sheet and cell model, formulas, styles, names, charts, tables and pivots. Working native JSON and XLSX codecs carry workbook state. Existing VBA is carried as inert bytes. |
| History | Snapshot history, `Session::group_begin`, `group_end`, `group_rollback` in `crates/engine/src/lib.rs:976`. Workbook import trust and automation restrictions remain additional checks. |
| Calc | `crates/calc/src/recalc.rs:43`, `:331`, `:364`, with `recalc/graph.rs`. Synchronous dirty graph, range reverse index, dynamic references, cycles/iterations and Standing spill arbitration. |
| Built-ins | `crates/functions/src/lib.rs:250`, `:271`: static `FnSpec`, `lookup`, `call`, `Ctx`. `Evaluator::builtin` uses defined-name LAMBDA and `#NAME?` on unresolved names. |
| Add-ins and refresh | `crates/engine/src/cmd/extra.rs:322` lists zero add-ins. `cmd/pivot/layout.rs:234` refreshes pivots. Data connection and query editing need new domain work. |
| Chart and output | `crates/model/src/features.rs:501` defines 29 chart kinds. Chart render, raster and sparkline paths feed the view and print; XLSX has separate chart serialization. |

[Earlier study](../../redesign/apps/gridcraft.md) ·
[Office adapter study](../../redesign/pair/adapters-office.md#gridcraft)

## 2. Kinds hosted and slots

Generate `offers/gridcraft.desktop.json` from the desktop slots below, at version `1.0` for the listed contracts.
`offers/gridcraft.web.json` records zero plugin entries in this pass. Web qualification covers calc and session
workers, print and export.

| Kind | Slot | Built-in seam from study, not verified | Adapter level | Grade and reason |
|---|---|---|---|---|
| `asset.preset` | Chart style, analysis and print presets | `crates/chart/src/render.rs` | L0 | S · typed parameters |
| `asset.palette` | Cell fill and chart series colors | chart and grid format controls | L0 | S · materialize swatches |
| `asset.template` | New workbook, report and sheet templates | `crates/model/src/workbook.rs` | L0 | M · remap workbook IDs |
| `asset.theme` | Workbook theme: 12 colours and heading and body fonts (Page Layout › Themes) | `crates/model/src/style.rs:116`, `crates/engine/src/cmd/extra.rs:284-285` | L0 | M · document theme only. App appearance is not offered: no user theme library |
| `asset.workspace` | Right task pane layout | `crates/ui-egui/src/panes.rs` | L0 | M · typed pane state |
| `asset.keymap` | Grid shortcuts | `crates/ui-egui/src/grid/interact.rs` | L0 | S · preserve grid priority |
| `asset.macro` | Automate and Macro library | `crates/engine/src/macros/recorder.rs` | L0 | M · inert until replay |
| `asset.locale` | Function help and plugin labels | `crates/ui-egui/src/function_library.rs` | L0 | S · canonical function IDs |
| `asset.snippet` | Formula and range examples | `crates/ui-egui/src/function_library.rs` | L0 | M · validate paste extent |
| `table.function` | Insert Function › Add-ins and cell formulas | `crates/functions/src/lib.rs:250`, `crates/calc/src/eval/call.rs:302` | L1 | XL · pure calls, dirty graph and persistence |
| `text.checker` | Selected text cell or note proof action | `crates/ui-egui/src/grid/interact.rs` | L2 | M · immutable text projection |
| `text.completion` | Explicit rewrite of selected text cell | grid editor controls | L2 | M · commit literal text only |
| `doc.checker` | Formulas › Audit and Watch | `crates/ui-egui/src/panes.rs`, `formulas.watchWindow` | L2 | L · authorized graph and formula projection |
| `data.connector` | Data › Get Data and Refresh | `crates/engine/src/cmd/extra.rs`, `cmd/pivot/layout.rs:234` | L2 | XL · schema, refresh plans and atomic range update |
| `asset.source` | Local workbook/template library | New and Open surfaces | L2 | M · file and catalog handles |
| `asset.font` | Package fonts for workbook text and chart labels | UI text formatting and chart/print font resolution | L0 | M · session registration |
| `io.importer` | Open and Data Import | `data.getData`, `data.fromTextCsv` | L2 | L · preview and bounded table input |
| `io.exporter` | Save a report or range | native XLSX/CSV/PDF writers | L2 | L · distinguish formulas and values |
| `command` | Ribbon, palette, context menu and Automate | `crates/engine/src/lib.rs:720`, `crates/ui-egui/src/ribbon.rs` | L2 | L · resolve ranges and impacts |
| `ui.panel` | Analysis task pane, Watch and Format Chart | `crates/ui-egui/src/panes.rs` | L2 add, L3 extend/replace | L · typed pane and native restore |
| `ui.inspector` | Selection and Format Chart properties | `crates/ui-egui/src/panes.rs` | L2 add, L3 extend | M · bounded data |
| `ui.param` | Insert Function and chart settings | `crates/ui-egui/src/function_library.rs` | L2 | M · validate units and capture |
| `ui.page` | Import/export dialog and function settings | `crates/ui-egui/src/ribbon.rs` | L2 | M · host format workflow |
| `ui.status` | Selection statistics and recalc status | `crates/ui-egui/src/app.rs` | L2 | S · committed summaries |
| `ui.overlay` | Precedent arrows and selected-cell marks | `crates/ui-egui/src/grid/show.rs` `paint_overlays` | L2 | L · frozen panes and scroll |
| `ui.decorations` | Cell and sheet validation badges | `crates/ui-egui/src/grid/show.rs` `paint_panes` | L2 | M · native batch drawing without guest cell calls |
| `tool.pointer` | Scenario bounds and chart handles | `crates/ui-egui/src/grid/interact.rs` | L2 | L · single capture and transaction |
| `job` | Solver, comparison, batch report | `crates/engine/src/cmd/solver.rs` | L2 | L · isolated trials |
| `hook.event` | Recalculated and committed range changes | `crates/calc/src/recalc.rs:364` | L2 | M · publish settled generation |
| `hook.check` | Workbook delivery audit | native output entry points | L2 | M · require policy on exact revision |
| `element.chart` | Insert › Chart | `crates/model/src/features.rs:501`, `crates/chart/src/render.rs` | L3 | XL · layout, fallback and XLSX |
| `element.widget` | Sheet-owned input/control surface | chart placement and cell object ownership | L3 | L · typed controls and no macros |
| `element.object` | Static report or barcode object | chart insertion and drawing relationships | L3 | L · anchor plus editable data when representable |

### Extension offers

| Extension | Kind | Slot | Level |
|---|---|---|---|
| `async@1` | `table.function` | One pending result per generation | L1 |
| `live@1` | `doc.checker` | Committed workbook audit | L2 |
| `workspace@1` | `text.checker`, `text.completion`, `doc.checker`, `command`, `job` | Admitted sheets and picked workbook comparisons | L2 |
| `preview@1` | `command` | Pending edit in a host dialog or page | L2 |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job` | Reviewed local batch and headless replay | L2 |

Worksheet formulas have one callable Processor kind. `scripts@1` is deferred under D94 and O4.
Live streams stay off under O1. Other unlisted kinds and extensions have no slot in this offer.

## 3. Document API

Offer [`table`](../document-api.md#76-table) for cell/range operations and `text` for the text parts of explicitly
chosen literal cells or notes. Do not infer a text grant for an adjacent cell,
formula expression, comment or hidden sheet from visible formatted values.
Family selection supports disjoint parts, merges, rectangular range and active cell.
Virtual cells are typed addresses in a sheet with a structure generation.
Stamp sheet and range identity before recalculation, resolving spill origins and merges.
The formula and cached value remain separate, with number format distinct from both.
A graph read filters unauthorized dependents and precedents before traversal and counting.

| Node | Ownership and key properties |
|---|---|
| Workbook | Sheet list, date system, calculation mode and summary, named ranges, tables, connector placements |
| Sheet | Stable identity, name/order, visible/protected state, direction, used-region summary, print settings |
| Table/range | Bounds and structure generation, headers, column types, totals, sort/filter metadata |
| Cell address | Typed literal, formula descriptor or spill-dependent, displayed value, error/pending/stale, effective formatting and merge |
| Named definition | Scope, static reference or formula; declared dependency and protection summary |
| Chart/widget/object | Anchor, data references, accessible label, fallback, parameters |
| Pivot | Source reference, dimensions, aggregations and cache state |
| Connector | Admitted source identity, destination, snapshot generation, schema and status |

Use the table family operations in [Document API §7.6](../document-api.md#76-table). `tx.rows_write` writes
ordered typed literals or formulas, including to a sheet created earlier in the same draft. Clear names its
property classes. Fill alone translates relative references. Insert and delete rows or columns with native
reference remapping. `tx.move_rows` moves whole rows with styles, row heights, notes and validation. Reject
duplicates, split merges and partial spills before applying the list.

Create, rename and reorder sheets with native name and protection checks. Keep stable sheet keys and recheck
resolved references. Create tables, sort or filter an admitted table, add names, patch formatting or validation,
attach comments and move chart anchors or replace series. Validate spill extent, protection and indirect effects.
Projection reads page values and authorized dependencies without keeping a handle per cell. A reviewed edit
produces one snapshot undo step and one coherent recalc invalidation.

Initialize and count the active registry on every target. Use Query, Edit and Job classes
and Normal, Management, Core and Internal marks. Keep native view actions and
broker-mediated effects separate. Check typed resolved effects.
Imports, external writes, macros, trust, print and account actions keep native controls.
A priority or a domain requirement below is not a public call. Use the
[SDK](../sdk.md#77-family-calls) and [operation review](../needs/checks/office-contract.md)
to distinguish typed routes from work still needed. The study gives exact IDs for a subset. Other rows below are intended mappings to
discover from the registry, with stable IDs chosen only after inspection.

| Priority | Native command or workflow | Plugin form |
|---:|---|---|
| 1 | Read selection | Captured cell range parts |
| 2 | Go To range/name | Host navigation only. No guest selection setter for cell ranges |
| 3 | Set cell value | Typed literal edit |
| 4 | Enter formula | Parsed validated formula |
| 5 | Fill | Range transaction with relative references |
| 6 | Clear | Select property classes and range |
| 7 | Sort | Preview affected table |
| 8 | Filter | Typed values and admitted table |
| 9 | Insert rows | App validates dependent edits |
| 10 | Delete rows | Same with explicit impacts |
| 11 | Format cells | Apply typed number format |
| 12 | Data validation | Bounded rule and explicit source |
| 13 | Define Name | Workbook or sheet scope |
| 14 | Create Table | Headers, region and style |
| 15 | `formulas.watchWindow` | Authorized static projection |
| 16 | Trace Precedents | Admitted graph query |
| 17 | Solver | Private trial, reviewed selected values |
| 18 | `data.getData` | Host picker and preview |
| 19 | `data.refreshAll` | Explicit plan for selected sources |
| 20 | Insert Chart | Bound series and native or plugin chart |

## 4. Evaluation integration

### Formula binding and input

Register a package-qualified formula symbol and version using the shared entry ID.
Built-ins keep their lookup and defined-name LAMBDA behavior.
An ambiguous alias is invalid; use qualified symbols in formulas and stable localized
display labels in Insert Function. A plug-in name that resolves to an unavailable
pin has an explicit unavailable state. A truly unknown name keeps `#NAME?`.
Renaming a package display title or UI locale never changes a stored formula.
Keep an index from resolved functions to formula dependency nodes.

In manual calc mode, mark the formula dirty and retain the last native value and its
status until the user recalculates. The adapter maps inputs to scalars and arrays with dimensions,
validity and per-cell errors. Distinguish blank, empty string, number, Boolean,
date representation and error. Preserve date system and convert once at the native boundary.
Nonfinite numerics encode declared cell errors. Locale formatting stays native.
Send only normal evaluated arguments, with no live workbook handle and no implicit
formula source or address metadata. Lazy evaluation and conditional arguments remain
the formula engine's work. Account for range traversal and marshaled bytes.

One vector call over a range uses typed contiguous buffers and the applicable Processor row in limits.md.
Batch same-entry independent cells only when their plans, configuration and volatility
agree. Keep an opaque call slot per formula occurrence and generation. On completion validate
a bijection to the requested slots before touching the graph. Derive any requested seed
from the calculation seed and stable occurrence, independent of batch position. Keep
omitted argument slots distinct from blanks. Bound dimensions and total bytes before allocating. Results are one scalar
or an array with a validated rectangle. No plugin claims ownership of output cells.
Standing arbitrates spill size, existing formulas, occupancy, merge and protected cells.
Replace previous spill coverage atomically and propagate native `#SPILL!` behavior.
Use the current results for one coherent downstream evaluation.

### Recalculation and cache

1. Normalize a formula at parse/bind. Build normal dependency edges from formula
   references or explicitly modeled native dependencies. Reject undeclared extra reads. Opening restores formulas,
   cached values and stale status inertly. The next scheduled or user-requested recalculation is the first
   possible evaluation, and admits only already-enabled entries (D24). Manual mode waits for Recalculate.
2. Resolve graph predecessors first. Preserve the existing topological and dynamic
   reference paths and native strongly connected component handling.
3. Send READY input to the L1 Processor. The validated plan names input layouts
   and caps. Compute cannot call a host service or discover dependencies.
4. Validate result shape, errors and source generation. Publish the result into
   native calculation state, with deterministic row/column ordering.
5. Let dependent cells settle and issue a single filtered recalc notification.

Enable pure synchronous calls first. The UI need not wait on an unbounded computation.
Use a private calculation task when a batch is heavy. Only the calc owner publishes.
The task receives a frozen calculation
snapshot with checked dependency state. Undo, new formula, sheet mutation or removal
of a binding retires results. Kill or cancel over-budget calls and map to a clear
native timeout error, preserving last trusted native values only as stale display.

Cache by exact package, function and ABI versions, canonical arguments, explicit
parameters, data generation, semantics such as date system, and calculation context
only where declared. Pure deterministic calls replay with the same input and budget.
Use deterministic host service and numeric conformance tests across both runtimes.
Volatility is declared at binding. A volatile function receives host-supplied
recalc instant and seed as explicit inputs. No wall-clock reads and no random host calls.
Exclude volatile functions from persistent pure cache and forbid a dynamic expansion
of their dependencies. Iterate only synchronous deterministic functions in native
iterative cycles under bounded incumbent policies. A cycle through pending external
data fails with a stable native diagnostic.

### Async and streaming

Async execution means scheduling an expensive pure call off the calculation owner.
A pending result maps through the native `GettingData` or `Busy` state and propagates
as pending to dependent calculations. One generation-checked completion dirties
the reverse graph. Key a pending slot by workbook instance, formula occurrence, resolved
entry pin, argument digest and calculation generation. Retire it on input change, undo,
disable, removal or close. Take one terminal answer, then serve the settled value on the
resumed pass for this generation. Rescheduling the call here would loop. A stale or
duplicate answer cannot shrink the current spill, clear a newer pending slot or emit
a settled watch. Rate-limit invalidations and replace a job on changed inputs.
When saving, preserve authored formulas and mark last committed results and spill bounds
stale. Delivery either uses a matching admitted fallback or waits through the normal
job UI and then blocks if there is no valid result.

The core supports replay of a picked sequence and committed offline snapshots. `async@1` completes once
for its admitted generation. Live data streams, account-backed market refresh and local terminals wait for the
broker phase (D67). Subscriptions stay off under O1. Pure Processors receive captured arguments only. Include
workbook version, selected dataset and value digest in replay.

### Connectors, Solver and audit

Offline `data.connector` uses `Connector { schema, pull }`. A paged pull over picked CSV, TSV, JSON records or
another supported file captures its revision and honors cancellation. A saved `Location` supports repeated
folder pulls after the user starts the recipe or watch in the session. A changed file gives `FileError::Changed` . A
typed table carries source digests, stable header and type schema,
null, errors, locale and date system. A recorded join still needs a typed multi-source
plan for filter, project, join and group. Bind each input revision and require permission
to combine them. Keep step preview and explicit refresh in Data.
Validate destination range, overlap, resize, formulas, protection and pivots.
Prepare a private workbook with a staged table update and recalc.
Only after user approval publish the rows, connector revision and all dependent effects.
A failure leaves old values and marks data-source status without mutating cells.
For a keyed file pull, seal one `SourceSnapshot` only after validating the complete
typed schema, key uniqueness across pages and source version. Reject a mixed-generation
pull. An ordinal or renamed display header cannot identify a record. An unkeyed file
may supply static rows but cannot drive [linked updates](../document-api.md#keyed-range-refresh)
or [WordCraft recipient slots](wordcraft.md#one-letter-per-record). A separate host must
acquire its own approved source. No live workbook or file handle crosses apps.
Retain a committed row snapshot. Mark freshness distinctly.
Write-back produces a staged changeset for review and picked export in core.
A later broker write uses a declared operation under the scoped grant and required release review. Keep its
receipt independent of Workbook Undo.

### Private calculation path

Offer [D144 trials](../document-api.md#private-formula-trials) on the desktop Job slot.
An optimizer owns candidate generation, bounds, stopping and reproducible seeds. GridCraft
owns the workbook result. A guest can also calculate its own model over forked pages,
but must label those estimates separately. A projection alone cannot validate a solution.

At `a13d6261ae65`, under `crates/engine/src/cmd/`, `whatif.rs:196–223` clones a base,
selects automatic calculation privately and clones the workbook for each vector. The
mutable calculator survives between vectors. `solver/problem.rs:24–64` converts blanks
and Booleans to numbers and combines the constraint sides. Use the native evaluator
below that conversion. Reset its graph state per candidate and restrict recalculation
to the admitted closure. A clone of a live workbook can still contain unauthorized
dependencies. Do not dispatch `data.solver` with Keep disabled. `solver.rs:288–324`
can still save model names and insert report sheets. These files also match local
`d5c81bc2b802`. This is static evidence only.

Test A1 and C1 as variables with B1 a formula needed by the objective. Compare each
vector with an independent fresh calculation, including A→B→A, a dirty predecessor
in manual mode, a changed static name and a withheld false branch. Cancel at the final
row. Observe no workbook changes, events, history, reports or names until adoption.
For each batch measure graph construction, copied pages, peak scratch, evaluations
and cancellation latency. Reuse immutable topology only after order-independence proof.

### Workbook audit

Audit as `doc.checker`. Supply formula AST and dependency graph only when explicitly
granted. Compare structure and referenced values across authorized ranges, trace
occurrences with clipped geometry and emit proposed fixes. Label pending and opaque
edges. Never count withheld cells or expand the scope to all precedents.
A required check must hold the exact settled revision and calculation settings.

### Charts and all output paths

Create a chart placement using frozen series from authorized `table` ranges.
Capture typed x/y values, format information, titles and alternate descriptions.
The entry supplies bounded display data with point coordinates, drawing semantics and
optional editable series. The host computes text metrics, hit regions, layout and
native fallback from the same validated result across zoom, screen, raster and print.
Keep dataset digest, axes and type schema in the cache key. An L3 chart in a sibling app can bind the native
range with a `DataLink::Sibling` under both document policies (D88). The host refreshes that link without
plugin code. A picked file link can refresh under its own grant. A transferred value is a one-time snapshot. Use stable
anchor IDs,
including resize, moving across sheet and copying. Do not invoke a guest per grid cell.

| Output or boundary | Policy |
|---|---|
| Native workbook JSON/XLSX save, autosave and recovery | Preserve formula symbols, exact pins, offline values, shapes, unknown records and referenced fallback. No evaluation on open. |
| Excel XLSX/XLSM and legacy interchange | Preserve compatible standard formulas and native charts. Report unresolved Craft functions or flatten explicitly for portability. Preserve authorized inert VBA. |
| CSV, TSV, selection and clipboard values | Export from a settled snapshot. Apply delivery policy to scope. Include omission or refusal for blocked foreign flavors. |
| Printed sheet, print preview, PDF and page images | Build native print ranges, pages, chart visuals and render intent. Preview has draft fallback. Validate each delivery without on-paint guest calls. |
| Chart PNG/clipboard or chart report | Use the same display list and captured series or a qualified rendition. No live evaluation from the encoder. |
| Macro, solver, headless and batch outputs | Admission uses real sink and selected scope. Stage outputs before publication and retain native history on failure. |
| Plugin formats | Receive typed values/formulas and format metadata by grant. Publish only via picked output. |

Study coverage names native XLSX, raster and PDF print paths. Enumerate actual
direct and CLI writers at the implementation pin before claiming full sink coverage.
Never use a cached stale cell in a required fresh report.

## 5. UI integration

- Route `home.addIns` from the ribbon to the shared Plugins window.
  Keep a UI request distinct from the replayable command catalog.
- Use `PaneArea` with one right task slot. Keep separate pivot pane and native grid focus.
  Represent Comments, Watch, Selection, Format Chart and package panes as typed keys.
- Add an Audit entry under Formulas, Data Source details in the Data ribbon, relevant
  actions in `grid/menus.rs`, and function help from the generated registry.
  Ring the active argument and show spill outline before accepting.
- Use `crates/ui-egui/src/grid/show.rs` pane and overlay geometry. Clip cell marks
  and dependency arrows independently to frozen quadrants. Anchor cards to the
  authorized cell. Scrolling repositions geometry without recalc or guest calls.
- Extend Watch and Format Chart with named sections. Allow explicit replacement of
  the Watch body after scope parity, async pending/error display and focus restore.
  Restore native Watch on failure. Keep protected prompts, clipboard, chart native
  controls and sheet navigation in the host.
- Show recalc pending, unavailable function and stale data separately. Aggregate
  only states visible in a granted projection. Keyboard users can navigate
  the same cell-anchored findings and commit a confirmed fix.
- Preserve the native Comments state on pane close. Keep commands, shortcuts,
  shape handles and editor IME on native input routes.

## 6. Persistence

Opening and recovery show committed values and run no plugin code (D24). One `hook.event` entry binds to one
event. The host delivers Opened at the first admitted demand of the session (D99).

Store one exact entry pin per symbol definition or workbook placement as applicable.
Formula cells reference the workbook binding plus arguments. Use XLSX standard cached
cell results and spill representation where possible, plus a namespaced bounded Craft
part for placements, unknown records, local connector recipes and typed metadata.
Cell data is keyed by a sheet identity with explicit remapping rules for structural edits.
Never serialize a guest handle, auth token, source file location or statically linked account.
A connector snapshot is native workbook data. A display cache is separate.
For charts store either native geometry and typed series or a verified fallback drawing
with accessible metadata. Include output coverage and data digests.

Native JSON needs retained unknown bytes and a reader check before editable open.
The study confirms inert VBA, preserved external pivots and unread newer macro payloads.
General unknown Craft metadata survival is unverified. Probe XLSX/ZIP read, write,
copy, template, recovery, supported other workbook formats and Excel Save As.
An old native reader that would lose plugin semantics must refuse the new format
or be offered an explicitly flattened copy. Excel can use standard materialized cells,
tables and charts. An add-in function name stays a visible unresolved reference in
Excel unless a separate compatible implementation exists. Offer Convert to Values.
Never silently substitute a built-in name or change spill dimensions on save.
Recovery copies hold exact records and no temporary connection leases.
[Persistence chapter](../persistence.md)

## 7. Required changes to the app

Keep the kit-facing crate within `adapter.lines` (2,500 handwritten non-test Rust lines).

### Revision 2 host seams

Jobs use the shared unit budget `job.unit`, record progress with `cx.checkpoint(&cursor)` and load
`cx.cursor::<T>()` on explicit Resume. The host reacquires handles, validates native dependencies and can let the
user keep a checkpointed partial result. Reopen never resumes a Job.

When a session entry declares `common::OwnData` in `type Access`, the placement owner checks the package and
installation before allowing `tx.set_placement_data` or `tx.placement_blob`. Native save and undo retain sealed
blob references through the common codec.

| Level | Contract | GridCraft owner from the source study |
|---|---|---|
| L0 | Offline `.craftlicence` and session font registration | The Plugins window at the Add-ins entry in `crates/engine/src/cmd/extra.rs`; native text and chart/print font resolver |
| L1 | Guarded formula evaluation and sinks | `crates/calc/src/{eval/call,recalc}.rs` and the native workbook, chart, print and clipboard paths |
| L2 | Paged workbook reads, sheet and row edits, Job checkpoints and run history | `Arc<Workbook>`, `Session` snapshot history and the calc graph; Jobs use the Solver pane for progress and explicit Resume |
| L2 | Range file reads, snapshots, saved locations, scoped stores and publication | Data commands, native picker, workbook/profile identity and broker-bound XLSX, CSV and PDF writers. The Plugins window shows store and location controls |
| L2 | `cx.fonts()` matching, metrics and outlines | Native worksheet and chart/print text resolution, using the session's registered font resources |
| L2 | Draft-bound pages and host-rendered previews | `crates/ui-egui/src/{panes,ribbon}.rs` holds dialog chrome. The command opens the page last. Grid and chart views render the draft without giving pixels to the entry |
| L3 | Placement data, blobs and chart fallback | `crates/model/src/features.rs`, workbook identity and the XLSX Craft part. Stamp saved chart analysis with the captured range and revision. Invalidate changed sources, retain stable series and fallback |

The kit owns shared drivers, processor budgets,
snapshot pooling, staged UI and gate logic. GridCraft owns formula, range and chart semantics.

### Changes to make once in craft-libs

1. **L · Record codec and version gate.** Keep unknown bytes and fallback references.
   Test old reader refusal and lossless future-record preservation.
2. **M · Stable keys and typed metadata.** Add common key/copy helpers and command effect flags.
   Test sheet reorder, duplicate identity and generated effect coverage.
3. **L · Craft UI pane APIs and parameter bridge.** Test OneSlot right pane, replacement
   restore, unavailable placeholders and status accessibility on the chosen pin.

### Changes in GridCraft

1. **M · Add-in entry and runtime.** `crates/plugin-adapter`, app bootstrap, `cmd/extra.rs:322`,
   framework and manifest. Generate the desktop offer. Prove desktop and headless binding.
2. **XL · Function registry, graph and publication.** `functions/src/lib.rs`,
   `calc/src/{eval/call,recalc}.rs`, graph, Standing and native errors. Prove canonical
   name resolution, LAMBDA, cycle refusal and frozen-generation async result.
3. **L · Range buffer and deterministic semantics.** `core/src/value.rs`, formula,
   numfmt and calc. Prove array shape bounds, mixed errors, date conventions, spill
   conflict and cross-runtime replay from the same typed inputs.
4. **L · Scoped reads and guarded batch.** `engine/src/{lib,cmd}.rs`, table mutations,
   formula editors and macro policy. Test invalid final target keeps all cells and redo.
5. **XL · Native and XLSX persistence.** `model/src/workbook.rs`, XLSX writer and recovery.
   Test missing exact package, stale array, unknown data, external pivot and VBA preservation.
6. **XL · Typed connectors.** Data commands and native import, pivots and recalc integration.
   Test picked source, changed schema, protected resize, cancellation and explicit refresh.
7. **XL · Chart placement.** `model/src/features.rs`, chart render/raster, grid and XLSX.
   Test the same chart in zoomed grid, print/PDF and Excel output with missing package.
8. **L · Findings and trials.** `cmd/whatif.rs`, `cmd/solver.rs`, grid overlay, Watch and formula projection.
   Compare trial results to independent calculations, then revoke or change the target.
9. **L · Pane and command UX.** `framework.rs`, `panes.rs`, `grid/show.rs`, `ribbon.rs`.
   Test keyboard focus, clipping across frozen RTL panes, comments and replaced Watch recovery.
10. **M · Macro and headless parity.** `macros/{run,policy,recorder}.rs`, MCP/CLI. Replay only
    typed accepted changes. Test no ephemeral IDs and no replay of inferred approval.
11. **L · Output admission.** File, export, chart, clipboard, print and PDF sinks.
    Prove new snapshots rather than stale caches at delivery and prior bytes on refusal.
12. **L · Post-core data integration.** Attach approved broker operations only after
    core snapshot, local refresh and replay proofs. Test counted sends and denied automatic refresh.

App crate paths in this list are relative to `crates/` when no prefix is shown.
Do not count existing registries, editors and formats as part of the adapter line budget.
Domain features such as refresh and dynamic arrays have their own work estimates.

## 8. Reference plugins

These examples identify intended seams. The [100 workflow checks](../needs/checks/gridcraft-workflows.md)
give the full task and counterexample per ID. The [operation grades](../needs/checks/office-contract.md)
control any completeness claim. Chart examples require a host placement action until
a typed author insertion exists. A Partial row has a useful core path.
Live refresh cannot run at any core adapter level. See [inventory](../../redesign/apps/gridcraft.tsv).

| Reference workload | Kinds | Document API level | Permissions and scope | Core outcome |
|---|---|---|---|---|
| GC001 Analysis ToolPak (Microsoft) | `table.function`, `command`, `job` | Family | `document.read` on chosen inputs and `document.edit` on output table; pure formula calls use no grant | L2 · Statistics, regression and histograms. |
| GC002 Solver (Microsoft and Frontline) | `job`, `command`, `ui.panel` | App command | `document.read` on model range and `document.edit` on approved decisions | With loss · D144 native trials on an admitted scalar graph only. |
| GC003 Power Query (Get and Transform) | `data.connector`, `ui.panel`, `job` | Family | `files` for picked exports; `document.edit` to update a table; `network` for approved cloud or DB HTTPS requests | Partial · A picked pull can refresh. Recorded joins need a multi-source plan. No database folding or guest connection. |
| GC004 Power Pivot data model | `data.connector`, `ui.panel`, `job` | Family | `files` for source data and `document.edit` for materialization; `network` for approved OLAP lookup | Partial · Local transforms; full model needs app-owned relations and measure engine. |
| GC005 Spreadsheet Inquire | `doc.checker`, `ui.panel`, `ui.overlay` | Family | `document.read` for formula text and graph subset; `document.propose` for repairs | L2 · Explain only admitted precedents. |
| GC006 Spreadsheet Compare | `doc.checker`, `job`, `ui.panel` | Family | `files` for a second workbook; `document.read` and `document.propose` for compare | Partial · Compare picked data. A second workbook binding and inert macro comparison remain open. |
| GC007 Python in Excel | `table.function` | Family | None for pure inputs | Blocked · Arbitrary Python runtime and cloud service excluded. Publish original Rust functions. |
| GC009 Macro recorder and VBA editor | `asset.macro`, `command` | App command | `document.read` and `document.edit` for typed replay; `files` for picked recipe | L2 · Record admissible operations. VBA remains inert. |
| GC011 Linked data types (Stocks, Geography) | `data.connector`, `element.widget` | Family | `files` for a picked table, `document.edit` for imported data, `network` for named lookup | Partial · Snapshot-based offline linked values. |
| GC012 Euro Currency Tools | `table.function` | Family | None for formula arguments | L1 · Pure currency conversion using supplied fixed rates. |
| GC016 Excel Labs (advanced formula environment) | `ui.panel`, `command` | App command | `document.read` for selected formula and `document.edit` for edit | Partial · Read admitted formulas. Name mutation, folding and grammar diagnostics remain open. |
| GC019 Lumivero @RISK | `table.function`, `job`, `ui.panel` | Family | `document.read` on distribution input and `document.edit` to materialize result | With loss · Seeded trials over the admitted fork. Native evaluation excludes volatile functions and plugin distributions. |
| GC020 PrecisionTree (Lumivero) | `job`, `element.chart`, `ui.panel` | Family | `document.read` for selected scenarios and `document.edit` to insert | L3 · Editable decision tree chart fallback. |
| GC022 Evolver and RISKOptimizer (DecisionTools Suite) | `job`, `command` | App command | `document.read` for bounded model and `document.edit` to commit | L2 · Compare independent trial results. |
| GC026 Analytic Solver (Frontline) | `job`, `command`, `ui.panel` | App command | `document.read` and `document.edit`; `files` for optional selected model artifact | Partial · Bounded optimization. A report cannot join the sparse trial adoption. |
| GC027 OpenSolver | `job`, `command` | App command | `document.read` and `document.edit` | Partial · Local constraints. Large sparse and dynamic models may fail admission. |
| GC031 XLSTAT (Lumivero) | `table.function`, `job`, `ui.panel` | Family | None for bound formula input; `document.read` and `document.edit` for analysis action | Partial · Local statistics on a new sheet. No checked plot insertion into the draft. |
| GC034 NumXL | `table.function` | Family | None for typed numeric arguments | L1 · Local time-series function library. |
| GC036 QI Macros | `job`, `element.chart` | Family | `document.read` and `document.edit` for chart output | L3 · Control charts with editable data. |
| GC039 Bloomberg Excel Add-in (BDP, BDH, BDS) | `data.connector`, `table.function` | Family | D67 for account-backed pulls, O1 for streams | Blocked · An imported, licensed snapshot is a different workflow. |
| GC041 FactSet Office Add-in (FDS formulas) | `data.connector`, `table.function` | Family | `files` and `document.edit` on snapshot import; `network` for account-backed lookup | Partial · Pure computations use pinned data. |
| GC046 Oracle Smart View for Office | `data.connector`, `job` | Family | `files` for exports, `document.edit` for sheet updates, `network` for named tenant lookup or separately reviewed write | Partial · Offline changeset export precedes live write-back. |
| GC055 CData Connect Spreadsheets | `data.connector`, `ui.panel` | Family | `files` for snapshot; `network` for reviewed connector host operations | Partial · No driver or arbitrary query socket. |
| GC056 Devart Excel Add-in for PostgreSQL | `data.connector`, `ui.panel` | Family | `files` for picked exports; local-service for a qualified local endpoint or `network` for named HTTPS proxy | Partial · Import typed database snapshot. |
| GC062 QueryStorm | `command`, `job`, `data.connector` | Family | `document.read` and `document.edit`; `files` for picked inputs | L2 · Local data manipulation compiled to Rust. |
| GC069 Kutools for Excel | `command`, `ui.panel`, `asset.macro` | App command | `document.read` and `document.edit` in approved ranges; `files` for batch files | L2 · Typed suite of reorder, split and cleanup actions. |
| GC070 Ablebits Ultimate Suite | `command`, `ui.panel` | Family | `document.read` and `document.edit` | Partial · Find duplicates and repair values. No scoped duplicate-row removal preserving adjacent cells. |
| GC072 Professor Excel Tools | `command`, `ui.panel` | App command | `document.read` and `document.edit` | L2 · Patterned operations and scoped bulk edits. |
| GC076 Macabacus | `command`, `element.chart` | App command | `document.read` and `document.edit`; `transfer` for reviewed cross-app chart handoff | L3 · Build styled finance reports and native chart fallback. |
| GC078 FastExcel (Decision Models) | `doc.checker`, `ui.panel` | Family | `document.read` for chosen calculation timings and graph metadata | Gap · No per-formula timing projection. A settlement event describes completion only. |
| GC080 RefTreeAnalyser (JKP) | `doc.checker`, `ui.panel`, `ui.overlay` | Family | `document.read` for formula graph | L2 · Clipped precedent arrows and explicit unknown edges. |
| GC082 PerfectXL | `doc.checker`, `ui.panel` | Family | `document.read` and `document.propose` for spreadsheet risk checks | L2 · Flag outliers and ambiguous references locally. |
| GC086 Synkronizer | `doc.checker`, `job`, `command` | Family | `document.read` and `document.propose`; `files` for selected comparison input; `document.edit` for approved sync | Partial · Compare picked snapshots. No second native workbook binding or complete merge contract. |
| GC088 DataSnipper | `doc.checker`, `ui.panel` | Family | `files` for picked offline evidence and `document.read`/`document.propose` for matches | Gap · No persistent cell-to-evidence anchor with verified page geometry. |
| GC089 Zebra BI for Excel | `element.chart`, `ui.panel` | Family | `document.read` for series and `document.edit` for placement | L3 · Visual variance and native PDF fallback. |
| GC090 think-cell | `element.chart`, `command`, `ui.panel` | Family | `document.read` and `document.edit`; host-owned sibling link | With loss · Native editable chart and linked Craft data. Foreign refresh is outside the offer. |
| GC094 UpSlide | `element.chart`, `data.connector` | Family | `files` for data pick, `document.read` and `document.edit`; `transfer` in a supported target; `network` for hosted linked content | Partial · Static report assembly without live Office sync. |
| GC098 Autosheet (formerly GPT for Work) | `data.connector`, `text.completion`, `ui.panel` | Family | `document.read` and `document.propose` for selected values; `network` in the later phase | Blocked · The named hosted workflow waits for D67. |
| GC100 ArcGIS for Microsoft 365 (Esri) | `data.connector`, `element.chart` | Family | `files` for offline geometry; `network` for approved map or enrichment lookup | Partial · Offline map chart lacks hosted maps and enrichment. |

### Checked product coverage

**0 buildable · 9 buildable with a stated loss · 1 blocked** across 10 checked Grid product rows.
The checked baseline is 0 / 9 / 1. See the [study](../needs/office-notes.md#3-teardowns) and its
[independent check](../needs/checks/office-notes.md#4-verdicts-retested).

| Rows | Verdict | Basis after pass 12 |
|---|---|---|
| G4 XLSTAT | With loss, down from buildable | D89 supplies numeric results on a new worksheet. G4 also needs a plot bound to that draft data and an identified rerun target. See the [procedure check](../needs/checks/office-contract.md#workflow-and-product-checks). |
| G1 Kutools, G2 ASAP Utilities | With loss | D89 adds sheet and row operations. The broader toolbars still need desktop shell or window actions outside the typed offer. |
| G3 Solver, G5 @RISK | With loss | D89 defines the private snapshot and writeback. D144 evaluates closed scalar models privately. Other packages’ functions, volatility, iterative models and dynamic dependencies remain outside it. |
| G7 Power Query with SQL Server | With loss | D64 allows repeated local folder queries. SQL, source folding and remote write-back wait for D67 and a qualified service operation. |
| G8 think-cell | With loss | D88 supplies native sibling-app links. D182 supports rendering an existing binding. No guest insertion or keyed mark edits. Foreign links and chart interchange still lose refresh or fidelity. |
| G9 PerfectXL | With loss | D89 supplies workbook structure. A scoped audit still withholds unauthorized dependencies, including external ones. |
| G10 PyXLL | With loss | Pure synchronous, declared volatile and one-shot async ports fit. Python, scripts and host side effects stay outside the core, and provider-fed functions wait for D67 and O1. |
| G6 Bloomberg | Blocked | Account-backed current, historical and bulk pulls wait for D67. O1 keeps quote subscriptions off. A picked licensed snapshot is a separate input. |

### Recommended inventory additions

| Add | Change or flag |
|---|---|
| No new product row | Split GC003 into local folder and SQL/folding/privacy cases. Split GC064 into synchronous, async, volatile and provider-fed functions. Separate Bloomberg real-time, historical and bulk data. Mark GC018 as retired. |

<a id="10-risks-and-open-questions"></a>

## Risks and open questions

| Risk | Measurement or decision |
|---|---|
| Calc throughput regression | Compare dirty recalc time, copied bytes and visible stutter for 10k cells with identical native and plugin formulas. |
| Volatile output drift | Compare replay across runtime, batch order, seed and date systems. Qualify each supported math operation. |
| Alias collision and unavailable states | Exercise built-in functions, named LAMBDA, reserved symbols and changed package names in a fixture workbook. |
| Spill and stale publication | Force out-of-order jobs, protected target, missing package and sheet moves. Verify no partially updated array or receipt. |
| XLSX foreign writer loss | Save in GridCraft and Excel, expand ZIP, reopen and inspect cache, fallback chart and placement identity. |
| Full chart and output coverage | Trace all sinks in actual app and repeat image, CSV, native save and PDF output with unavailable placements. |
| Remote refresh | Decide whether reviewed single pulls suffice. Benchmark batching and exact outgoing value review before adding a service. |

<a id="9-first-five-proof-plugins"></a>

## 9. First work packages and closing proofs

EffectCraft closes the first adapter proofs for the suite. Reuse its qualified kit paths in the order below.

1. **L0 · Records and lifecycle.** Reuse EffectCraft's install/off/enable, offer and retention harness.
   Close with a workbook that retains an unknown record and cached formulas through inert reopen.
2. **L1 · Vector statistics.** Reuse the guarded driver and headless parity path with the workbook value lane.
   Close with matching results for mixed blanks and errors, conflict-free spill, rejection of occupied cells and
   retired async replies ignored after a newer recalc.
3. **L2 · Local query and workbook structure.** Wire the snapshot, staged preview and native undo. Close with a
   CSV load into a newly created report sheet, a rename and reorder that preserve references, and a row move
   that keeps formatting. Refuse a changed or protected destination with zero writes.
4. **L2 · Solver and audit.** Run a private fork of an admitted model. Pause and explicitly resume with the
   same seeds, reject a stale source and accept one sparse candidate once. Compare against independent arithmetic
   and prove withheld formula edges stay hidden.
5. **L3 · Linked waterfall.** Send typed series to a sibling Craft host. Close with host-owned refresh, identical
   saved data in screen, PDF and XLSX fallbacks, and no guest execution during reopen.
