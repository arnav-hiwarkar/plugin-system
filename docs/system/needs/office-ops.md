# Excel and Word add-ins, operation by operation

12 December 2026

This is the recovered research baseline. Use the [independent Office review](checks/office-contract.md)
for current grades, primary manual checks and changes under D144–146.
The original counts and gaps below predate native trials and keyed recipient slots.
The lowercase `a` in W091 is an out-of-family tag. Ignore it in the class mapping.

The design covers much of the routine path from a selected range to a reviewed edit. It leaves holes where a tool
needs to change native workbook rules or preserve a Word document's structure during a rewrite. A private spreadsheet
fork supplies data for trial computations. It gives the guest no way to ask the native formula engine to run a trial.

## 1. Operation census

I used the [earlier Office study](office-notes.md) and [its check](checks/office-notes.md) to find leads. I read the
public sources linked in the census on 12 December 2026. Microsoft Learn reference pages describe the documented
surface for the named Office JavaScript, VBA or native-extension route. Microsoft Support and vendor guides describe
what a user can do. Several reference pages combine requirement sets, including preview. Platform and version parity,
private calls and measured throughput remain unverified.

- **Classes** use the letters below. Capitals mark required operations for the class scenarios in §2. Lowercase
  marks other uses. One class may need only one side of a read/write row. These mappings are my analysis.
- **Per action** is logical work, before batching. Book means workbook. A block can contain many cells. A tick is one
  delivered update. A keystroke means an eligible committed edit or its coalesced notification.
- **Access** describes what the caller does. Write includes requesting a host action or submitting a computed result.
  Read includes receiving an event or reading supplied arguments. Both includes a workflow with separate steps.
- **Stable ID** means the workflow needs to recognise a target again after undo and reload. Yes may need a native
  key, a remapped saved reference or a validated identity in the data. No means a fresh snapshot or value suffices.
  The column is a requirement, independent of how Office handles or stores the target.
- **Host** workflows give evidence of an outcome. Direct guest access is unverified where the source establishes
  only that workflow. **Derived** combines specified operations. **Need** marks an inferred contract or test.
- **Decision** checks the paper contract, including app-specific planned operations. Covered requires a named
  operation, kind, projection or composed path. Part states the missing part. Miss means no matching contract.
  Out means an explicit refusal or deferral. A native feature, family name or generic write earns no coverage by itself.

| F | D | S | A | C | I | M | R | G | T | V | L |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Functions | Cleaning | Statistics/Solver | Audit | Charts | Import | Mail merge | References | Grammar | Templates | Review/Redaction | Translation |

| Part | Operations | Covered | Part | Miss | Out |
|---|---:|---:|---:|---:|---:|
| Spreadsheet | 131 | 62 | 47 | 16 | 6 |
| Word processor | 112 | 66 | 28 | 13 | 5 |

### Spreadsheet

| ID | Capability and evidence | Classes | Per action | Access | Stable ID | [Decision][dec] |
|---|---|---|---|---|---|---|
| E001 | **Workbooks and sheets** · Read the active workbook and its admitted identity. [workbook][workbook] | F D S A C I | Once | Read | Yes | Covered · [GridCraft §3][grid-api] workbook projection. [Document API §9][select-design] invocation |
| E002 | Use a second chosen workbook as a read source. [workbook][workbook] | D A I | Per book | Read | Yes | Covered · [Document API §11][doc-second] approved second document |
| E003 | Enumerate worksheets in workbook order. [workbook][workbook] [worksheet][worksheet] | D A C I | Per sheet | Read | Yes | Covered · [GridCraft §3][grid-api] workbook and sheet projections |
| E004 | Create a named worksheet at a chosen position. [worksheetcollection][worksheetcollection] | D S I | Per sheet | Write | Yes | Covered · [Table §7.6][table-design] create_sheet |
| E005 | Rename a sheet and preserve its references. [worksheet][worksheet] | D A I | Per sheet | Write | Yes | Covered · [Table §7.6][table-design] rename_sheet |
| E006 | Reorder sheets without changing their identities. [worksheet][worksheet] | D I | Per sheet | Write | Yes | Covered · [Table §7.6][table-design] reorder_sheet |
| E007 | Copy a full worksheet within or between workbooks. [worksheet][worksheet] [copy sheets][copysheets] | D A C I | Per sheet | Write | Yes | Part · [Document API §11][doc-second] typed fragment copy. No sheet clone, dependency closure or name collision policy |
| E008 | Delete a sheet and report what referenced it. [worksheet][worksheet] | d a i | Per sheet | Write | Yes | Part · [GridCraft §3][grid-api] sheet identity, [Table §7.6][table-design] structural edits. No sheet delete contract or impact report |
| E009 | Read whether a sheet is visible, hidden or hidden from the normal Unhide list. [worksheet][worksheet] [visible][visible] | A I d | Per sheet | Read | Yes | Part · [GridCraft §3][grid-api] visibility. No defined visibility states |
| E010 | Set worksheet visibility. [worksheet][worksheet] [visible][visible] | D A I | Per sheet | Write | Yes | Miss |
| E011 | Read worksheet protection and permitted edits. [worksheetprotection][worksheetprotection] | D S A I | Per sheet | Read | Yes | Part · [GridCraft §3][grid-api] protected state. No readable action matrix |
| E012 | Protect or unprotect a worksheet under native policy. [worksheetprotection][worksheetprotection] | a i | Per sheet | Write | Yes | Miss |
| E013 | Read or change protection on workbook structure. [workbookprotection][workbookprotection] | a i | Per book | Both | Yes | Miss |
| E014 | Activate a named worksheet. [worksheet][worksheet] | A c d | Per sheet | Write | No | Part · [GridCraft §3][grid-api] Go To intended. No active-sheet operation |
| E015 | **Ranges and bulk data** · Resolve an explicit sheet and rectangular address. [worksheet][worksheet] [range][range] [range guide][xrange] | F D S A C I | Per range | Read | Yes | Covered · [Table §7.6][table-design] CellRange and cells. [GridCraft §3][grid-api] scoped address |
| E016 | Resolve a workbook or sheet name to its current range. [nameditem][nameditem] [workbook][workbook] | F S A C I d | Per range | Read | Yes | Part · [Table §7.6][table-design] define names. No typed resolution, precedence or failure cases |
| E017 | Resolve a table and a named column or region to cells. [table][table] [tablecolumn][tablecolumn] | D A C I | Per column | Read | Yes | Part · [GridCraft §3][grid-api] headers and bounds. No lookup or region selector semantics |
| E018 | Get used bounds with or without formatted-only cells. [worksheet][worksheet] [range][range] | D A I c | Per sheet | Read | No | Part · [GridCraft §3][grid-api] used-region summary. No occupancy or formatting policy |
| E019 | Read disjoint selection parts and merge or spill origins. [workbook][workbook] [rangeareas][rangeareas] | F D S A C I | Once | Read | No | Covered · [Table §7.6][table-design] selection and captured origins |
| E020 | Read the active cell separately from the selection. [workbook][workbook] | D A c | Once | Read | No | Covered · [Table §7.6][table-design] active cell capture |
| E021 | Select a range or move focus to a named cell. [range][range] | A C d i | Once | Write | No | Part · [GridCraft §3][grid-api] Go To workflow. [Document API §9][select-design] selection write types have no cell targets |
| E022 | Read a million cells as typed value pages. [large ranges][excel-add-ins-ranges-large] [range][range] | D S A C I F | Per block | Read | No | Covered · [Table §7.6][table-design] cells and [Document API §3][doc-read] projection paging. Scale unmeasured |
| E023 | Read displayed strings and native errors without turning them into literals. [range][range] [value and formula guide][xvalues] | D A C I f | Per block | Read | No | Covered · [Table §7.6][table-design] CellBlock and value categories |
| E024 | Read formulas separately from cached values across a large rectangle. [range][range] [value and formula guide][xvalues] | D S A I f | Per block | Read | No | Covered · [Table §7.6][table-design] cells and formula descriptor |
| E025 | Read a matrix of number formats, including mixed formats. [range][range] [rangeformat][rangeformat] | D S A C I | Per block | Read | No | Covered · [Table §7.6][table-design] CellBlock format. [GridCraft §3][grid-api] number format distinct |
| E026 | Read effective fonts, fills and alignment across a large range. [range][range] [rangeformat][rangeformat] | D A C I | Per block | Read | No | Part · [Table §7.6][table-design] CellFormat and [GridCraft §3][grid-api] effective formatting. Missing typed field list and conditional precedence |
| E027 | Write a million literal cells from blocks. [large ranges][excel-add-ins-ranges-large] [value and formula guide][xvalues] | D S A I | Per block | Write | No | Part · [Table §7.6][table-design] rows_write and fork. One write must fit draft.bytes, no staged typed range source |
| E028 | Write authored formulas across a million-cell rectangle. [large ranges][excel-add-ins-ranges-large] [value and formula guide][xvalues] | F D S A I | Per block | Write | No | Part · [Table §7.6][table-design] rows_write and bound formulas. No by-reference bulk adoption beyond draft.bytes |
| E029 | Set number formats independently of values, including per-block edits. [range][range] [value and formula guide][xvalues] | D S A C I | Per block | Write | No | Covered · [Table §7.6][table-design] format. [GridCraft §3][grid-api] Format cells |
| E030 | Apply font, fill and alignment fields without overwriting unspecified fields. [rangeformat][rangeformat] | D S A C I | Per block | Write | No | Part · [Table §7.6][table-design] CellFormat patch. Specific style fields and mask semantics unspecified |
| E031 | Clear selected content or formatting classes. [range][range] | D A I | Per block | Write | No | Covered · [Table §7.6][table-design] rows_write property classes |
| E032 | Fill relative formulas while keeping absolute references fixed. [range][range] | F D A I | Per block | Write | No | Covered · [Table §7.6][table-design] fill and formula reference rules |
| E033 | Copy formula, values or formatting only between rectangles. [range][range] | D A I | Per block | Write | Yes | Part · [Table §7.6][table-design] cells and rows_write. No format-only copy with rich features and reference translation |
| E034 | Insert and delete rows or columns while remapping references. [range][range] | D A I | Per sheet | Write | Yes | Covered · [Table §7.6][table-design] Structure |
| E035 | Move rows with their styles, validation, notes and heights. [rangesort][rangesort] | D A I | Per block | Write | Yes | Covered · [Table §7.6][table-design] move_rows |
| E036 | Read and edit merged-cell regions. [range][range] | D C I a | Per range | Both | Yes | Part · [Table §7.6][table-design] merges and origins read. No explicit merge or split operation for sheets |
| E037 | Need · Follow a saved range after inserting or deleting rows. [range][range] [workbook links][xlinks] | D S A C I | Per range | Read | Yes | Part · [Table §7.6][table-design] structure revisions and formula remap. No retargetable saved range with boundary rules |
| E038 | **Formulas and recalculation** · Register a stable worksheet function and argument help. [function metadata][custom-functions-json] [PyXLL functions][pyx] | F S A | Per function | Write | Yes | Covered · [Kinds §2.4][kinds-function] table.function. [GridCraft §4][grid-eval] package binding and help |
| E039 | Pass evaluated scalar arguments and return a scalar result. [PyXLL functions][pyx] | F S A | Per cell | Read | No | Covered · [Kinds §2.4][kinds-function] table.function scalar |
| E040 | Pass a rectangular range with omissions, blanks and individual errors. [PyXLL functions][pyx] [xllstates][xllstates] | F S A | Per range | Read | No | Part · [Kinds §2.4][kinds-function] typed arguments and [GridCraft §4][grid-eval] dimensions/errors. SDK §5.8 does not specify omitted-argument decoding or the full table value types |
| E041 | Return an array and claim its spill footprint. [spill][custom-functions-dynamic-arrays] | F S A | Per formula | Write | Yes | Part · [Table §7.6][table-design] atomic spill and [Kinds §2.4][kinds-function] array result. SDK §5.8 Vec<f64> return does not establish the rectangular typed result |
| E042 | Read the spill owner and current rectangle or its obstruction error. [range][range] [spill][custom-functions-dynamic-arrays] | F A D | Per formula | Read | Yes | Covered · [Table §7.6][table-design] spill and CellBlock error |
| E043 | Declare volatility so a function runs when the host recalculates. [custom functions volatile][custom-functions-volatile] [calculation][calcperf] | F A | Per recalc | Write | No | Covered · [Kinds §2.4][kinds-function] volatile and [GridCraft §4][grid-eval] host instant/seed |
| E044 | Return one pending result and complete later with the active generation. [async and streams][custom-functions-web-reqs] [async native functions][winuf] | F s | Per formula | Write | No | Part · [Kinds §2.4][kinds-function] async@1 and [GridCraft §4][grid-eval] retire late results. SDK §5.8 has no extension binding or result contract for pending work |
| E045 | Subscribe to a continuous live feed through a formula and replace results until cancellation. [PyXLL streams][pyrtd] [async and streams][custom-functions-web-reqs] | F a c | Per tick | Write | Yes | Out · [D67][dec] and [O1][dec] defer live subscriptions. [GridCraft §4][grid-eval] Async and streaming |
| E046 | Need · Batch independent scalar calls and separate their results. [custom functions batching][custom-functions-batching] [calculation][calcperf] | F S A | Per batch | Both | No | Covered · [Kinds §2.4][kinds-function] batches and [GridCraft §4][grid-eval] independent call criteria |
| E047 | Need · Reuse results for canonical arguments with correct invalidation. [calculation][calcperf] | F S A | Per formula | Read | No | Covered · [GridCraft §4][grid-eval] Cache. [Kinds §2.4][kinds-function] pure hits |
| E048 | Schedule ready dependencies before dependent formulas. [recalculation][pubcalc] [calculation][calcperf] | F S A C I | Per recalc | Write | No | Covered · [Table §7.6][table-design] dirty order and [GridCraft §4][grid-eval] calc owner |
| E049 | Read calculation mode and dirty state. [application][application] [calculation][calcperf] | F S A I | Once | Read | No | Covered · [GridCraft §3][grid-api] workbook mode and summary. [Table §7.6][table-design] stale state |
| E050 | Change calculation mode temporarily and restore it reliably. [application][application] [calculation][calcperf] | D S A I | Once | Write | No | Miss |
| E051 | Request recalculation of a bounded range. [range][range] [calculation][calcperf] | D S A I | Per range | Write | No | Covered · [Table §7.6][table-design] recalculate |
| E052 | Force full calculation or rebuild the dependency chain. [application][application] [calculation][calcperf] | S A I f | Once | Write | No | Part · [Table §7.6][table-design] recalculate range. No workbook-wide rebuild or mode selector |
| E053 | Read precedents and dependents inside the grant. [range][range] [inquire][inquire] [formulaspy][formulaspy] | F S A | Per formula | Read | Yes | Covered · [Table §7.6][table-design] dependencies and [GridCraft §4][grid-eval] Audit |
| E054 | Read a range through a custom function that received only an address or name. [workbook calls][call-excel-apis-from-custom-function] | F a | Per cell | Read | Yes | Out · [Table §7.6][table-design] pure supplied data and [GridCraft §4][grid-eval] reject undeclared workbook reads. Pass a range value explicitly |
| E055 | Attempt a live edit outside the formula's own result while calculating. Microsoft advises against it. [workbook calls][call-excel-apis-from-custom-function] [xllstates][xllstates] | f a | Per cell | Write | No | Out · [Table §7.6][table-design] and [Kinds §2.4][kinds-function] prohibit formula side effects. Office supported write semantics unverified |
| E056 | **Tables, pivots and charts** · Create a table with bounds, headers and style. [table][table] | D C I S | Per table | Write | Yes | Covered · [Table §7.6][table-design] Tables |
| E057 | Read headers, columns, totals and table bounds. [table][table] [tablecolumn][tablecolumn] | D S A C I | Per table | Read | Yes | Covered · [GridCraft §3][grid-api] Table/range projection |
| E058 | Add, delete or rename a table column and keep references coherent. [tablecolumn][tablecolumn] [table][table] | D A C I | Per column | Write | Yes | Miss |
| E059 | Resize a table to an explicit rectangle. [table][table] | D C I | Per table | Write | Yes | Part · [GridCraft §4][grid-eval] connector destination validates resize. No general table resize call |
| E060 | Toggle a totals row and set each column's aggregation. [table][table] [totals][totals] | D S C I | Per table | Write | Yes | Miss |
| E061 | Resolve a structured reference and keep it bound when a header changes. [structured][structured] [tablecolumn][tablecolumn] | F D S A C I | Per formula | Both | Yes | Part · [Table §7.6][table-design] bound formula and [GridCraft §3][grid-api] headers. No table/column reference types or rename semantics |
| E062 | Sort a table by ordered typed keys. [table][table] [rangesort][rangesort] | D C I | Per table | Write | Yes | Covered · [Table §7.6][table-design] Tables sort |
| E063 | Apply or clear table filters using typed criteria. [table][table] [autofilter][autofilter] | D C I | Per table | Write | Yes | Part · [Table §7.6][table-design] typed predicates. No explicit clear/reset contract |
| E064 | Read and reapply an existing filter state. [autofilter][autofilter] [table][table] | D A C I | Per table | Both | Yes | Part · [GridCraft §3][grid-api] metadata and [Table §7.6][table-design] predicates. No state round-trip or reapply |
| E065 | List pivots with source, dimensions, aggregates and cache state. [pivottable][pivottable] | D S A C I | Per pivot | Read | Yes | Covered · [GridCraft §3][grid-api] Pivot projection |
| E066 | Read pivot result bounds and visible labels or totals. [pivotlayout][pivotlayout] | S A C I | Per pivot | Read | Yes | Part · [GridCraft §3][grid-api] pivot summary and [Table §7.6][table-design] cells. No typed pivot result or mapping to labels and totals |
| E067 | Create a pivot from a chosen range or table. [pivot guide][excel-add-ins-pivottables] | D S C I | Per pivot | Write | Yes | Miss |
| E068 | Reassign pivot rows, columns, values and filters. [pivot guide][excel-add-ins-pivottables] [pivotfield][pivotfield] | S C I d | Per field | Write | Yes | Miss |
| E069 | Change pivot aggregation, sorting or filters. [pivot guide][excel-add-ins-pivottables] [pivotfield][pivotfield] | S C I | Per field | Write | Yes | Miss |
| E070 | List pivot caches and inspect sources and refresh metadata. [pivotcache][pivotcache] | A I c | Per cache | Read | Yes | Part · [GridCraft §3][grid-api] Pivot cache state. No cache identity, sharing or refresh metadata |
| E071 | Refresh a pivot against its admitted source. [pivottable][pivottable] [pivotcache][pivotcache] | D S A C I | Per pivot | Write | Yes | Part · [Table §7.6][table-design] invalidates pivots. [GridCraft §3][grid-api] names native refresh, no bound refresh operation or receipt |
| E072 | Create a chart from selected data and chosen visual type. [chart][chart] [zebra][zebra] | C S I | Per chart | Write | Yes | Covered · [Kinds §2.12][kinds] element.chart. [GridCraft §4][grid-eval] Create a chart placement |
| E073 | Read chart anchors and series binding metadata. [chart][chart] [chartseries][chartseries] | A C I | Per chart | Read | Yes | Covered · [GridCraft §3][grid-api] chart projection and [GridCraft §4][grid-eval] captured series |
| E074 | Add, remove or replace series without changing unrelated series. [chartseries][chartseries] [chart][chart] | C S I | Per series | Write | Yes | Part · [Table §7.6][table-design] replace checked series. No add/remove, per-series key or ordering contract |
| E075 | Edit native chart type, titles, axes, scales, legend or labels. [chart][chart] [zebch][zebch] | C S I | Per chart | Write | Yes | Part · [Kinds §2.12][kinds] custom chart output and [GridCraft §4][grid-eval] cache inputs. No named writable fields for an existing native chart |
| E076 | Move a chart anchor and keep the chart bound to its data. [chart][chart] | C I | Per chart | Write | Yes | Covered · [Table §7.6][table-design] Objects move anchor |
| E077 | Render a chart or export its image with current data and visual settings. [chart][chart] | C S I | Per chart | Both | No | Covered · [GridCraft §4][grid-eval] Charts and all output paths, chart PNG/report |
| E078 | **Rules, notes and objects** · Enumerate conditional format rules on a target. [conditionalformat][conditionalformat] [xformat][xformat] | D A C I | Per range | Read | Yes | Miss |
| E079 | Add, edit, reorder or remove conditional formats. [conditionalformat][conditionalformat] [xformat][xformat] | D S A C I | Per rule | Write | Yes | Miss |
| E080 | Read validation on cells and distinguish rejected from allowed values. [datavalidation][datavalidation] [xvalid][xvalid] | D A I | Per block | Read | No | Part · [Table §7.6][table-design] CellBlock validation. Rule evaluation and invalid-cell projection unspecified |
| E081 | Set a typed validation rule with an explicit source. [datavalidation][datavalidation] [xvalid][xvalid] | D A I | Per range | Write | Yes | Covered · [Table §7.6][table-design] Tables validation. [GridCraft §3][grid-api] Data validation |
| E082 | Set validation prompt or error message and remove a rule. [datavalidation][datavalidation] | d a i | Per range | Write | Yes | Part · [Table §7.6][table-design] set validation. No prompt fields or remove operation |
| E083 | Enumerate scoped named items with a reference or formula. [nameditem][nameditem] [workbook][workbook] | F S A C I d | Per name | Read | Yes | Covered · [GridCraft §3][grid-api] Named definition projection |
| E084 | Define a workbook-level or sheet-local name. [nameditem][nameditem] [worksheet][worksheet] | F S A C I | Per name | Write | Yes | Covered · [Table §7.6][table-design] Tables names and [GridCraft §3][grid-api] Define Name |
| E085 | Rename, retarget or delete a name while diagnosing affected formulas. [nameditem][nameditem] | A C I f | Per name | Write | Yes | Miss |
| E086 | Read a cell discussion and its replies. [comment][comment] [commentreply][commentreply] | A D i | Per thread | Read | Yes | Miss |
| E087 | Attach a discussion to a cell or checked region. [comment][comment] | D A i | Per thread | Write | Yes | Covered · [Table §7.6][table-design] Tables attach comments |
| E088 | Reply to, resolve or reopen a discussion. [comment][comment] [commentreply][commentreply] | a d | Per reply | Write | Yes | Miss |
| E089 | Read and edit legacy notes separately from threaded comments. [legacy note][note] | D A I | Per cell | Both | Yes | Part · [Table §7.6][table-design] move_rows carries notes and [GridCraft §3][grid-api] chosen notes for text. No note-type attachment and direct CRUD |
| E090 | Add a picture or shape and place it relative to cells. [shape][shape] [worksheet][worksheet] | C I d | Per object | Write | Yes | Part · [GridCraft §3][grid-api] object projection. No sheet shape or image insertion contract |
| E091 | Move, resize or delete an existing sheet shape. [shape][shape] | C I d | Per object | Write | Yes | Part · [GridCraft §3][grid-api] object projection and chart anchor. Generic shape edits have no typed geometry or ownership offer |
| E092 | Enumerate embedded worksheet controls or change their value. [embedded controls][ole] | a i | Per control | Both | Yes | Miss |
| E093 | **Sources, utility and application** · Read current connections and their destinations. [workbook connections][xconnect] [refresh guide][pqrefresh] | A I c | Per source | Read | Yes | Part · [GridCraft §3][grid-api] connector placements cover admitted sources. No workbook-wide connection inventory for native or foreign connections |
| E094 | Read or replace a stored query's authored steps. [query][query] [Power Query][pq] | A I | Per source | Both | Yes | Part · [GridCraft §4][grid-eval] bounded transform and step preview. No stored query enumerate/read/edit round trip |
| E095 | Pick a delimited input and select delimiter, encoding and typed schema. [querytables add][querytables.add] [Power Query][pq] | D S I | Per file | Both | No | Part · [GridCraft §4][grid-eval] CSV/TSV and schema. No named delimiter/encoding input |
| E096 | Pull a local dataset into a table and refresh with revision checks. [Power Query][pq] [refresh guide][pqrefresh] | D S C I | Per source | Write | Yes | Covered · [Kinds §2.6][kinds] data.connector and [GridCraft §4][grid-eval] staged refresh |
| E097 | Join, filter, project and group picked sources in a local query. [Power Query][pq] | D I | Per query | Write | Yes | Covered · [GridCraft §4][grid-eval] bounded transform plan |
| E098 | Refresh a live database, authenticated service or market data source. [refresh guide][pqrefresh] [async and streams][custom-functions-web-reqs] [Office sign-in][broker] | I F a c | Per source | Both | Yes | Out · [D67][dec] network and local-service |
| E099 | Inspect, redirect or sever formula links to other workbook files. [workbook links][xlinks] | A I f | Per link | Both | Yes | Part · [GridCraft §4][grid-eval] DataLink for chart/table snapshots. No external formula-link graph, redirect or break |
| E100 | Find values or formulas with case, whole-cell or wildcard controls. [Excel find][xlfind] | D A I | Per range | Read | No | Part · [Document API §3][doc-read] exact typed predicates, [Table §7.6][table-design] bulk read. No native spreadsheet search options |
| E101 | Replace matches by content and optional formatting within a range. [range replace][range.replace] | D A I | Per range | Write | No | Part · [Table §7.6][table-design] typed edits. No guarded search/replace match and format policy |
| E102 | Sort arbitrary rectangular ranges at scale, with header and key options. [rangesort][rangesort] | D A I s | Per range | Write | Yes | Part · [Table §7.6][table-design] table sort and full-row movement. No arbitrary rectangle permutation or header option |
| E103 | Filter a range outside a formal table and restore its visible rows. [autofilter][autofilter] | D A I c | Per range | Both | Yes | Part · [Table §7.6][table-design] table filter only. Non-table ranges and visibility state missing |
| E104 | Remove duplicates by selected keys and keep rows aligned. [range removeduplicates][range.removeduplicates] [duplicate guide][dedup] | D I | Per block | Write | Yes | Covered · Derived [Table §7.6][table-design] cells, Structure, move_rows. [Document API §5][edit-design] list transaction |
| E105 | Merge many worksheet files, matching columns and preserving requested source context. [copy sheets][copysheets] [Power Query][pq] | D I a | Per book | Write | Yes | Part · [GridCraft §4][grid-eval] joins and [Kinds §2.6][kinds] io.importer. No many-source sheet clone/reference adoption |
| E106 | Choose solver objective, variable cells and bounds from a captured workbook. [solver][solver] | S A | Once | Read | Yes | Covered · [GridCraft §3][grid-api] Solver and [GridCraft §4][grid-eval] table.fork pinned declared ranges |
| E107 | Run private solver trials with the native formula engine on the fork. [solver][solver] | S A | Per trial | Both | No | Miss |
| E108 | Publish selected solver values as a checked block with undo. [solver][solver] | S A | Per solve | Write | Yes | Covered · [GridCraft §4][grid-eval] Solver and [Table §7.6][table-design] rows_write |
| E109 | Compute regression, analysis of variance or descriptive statistics and place a report. [analysis tools][regress] | S A | Per run | Write | Yes | Covered · Derived [Kinds §2.10][kinds] job and [Table §7.6][table-design] fork/rows_write |
| E110 | Observe committed cell changes in a watched scope. [Excel events][excel-add-ins-events] | F D A C I | Per edit | Read | No | Covered · [Document API §4][doc-watch] Property/Document topics and scoped `ChangeSet` |
| E111 | Observe selection changes. [Excel events][excel-add-ins-events] | D A C I | Per selection | Read | No | Covered · [Document API §4][doc-watch] Selection topic |
| E112 | Observe sheet additions and resolve new admitted identities. [Excel events][excel-add-ins-events] | D A I | Per sheet | Read | Yes | Covered · [Document API §4][doc-watch] Structure and [GridCraft §3][grid-api] sheet keys |
| E113 | Observe settled recalculation with generation and no partial results. [Excel events][excel-add-ins-events] | F S A C I | Per recalc | Read | No | Covered · [Document API §4][doc-watch] Recalculated and [GridCraft §4][grid-eval] settled generation |
| E114 | Check the exact revision before save and present a stop or fix. [workbook beforesave][workbook.beforesave] | A I | Per save | Read | No | Covered · [Kinds §2.11][kinds] hook.check and [GridCraft §4][grid-eval] required settled check |
| E115 | Need · Undo the accepted batch as one user action. [Excel undo][xundo] [application onundo][application.onundo] | D S A C I | Once | Write | No | Covered · [D57][dec] and [Document API §5][edit-design] grouped history. Row size limitations remain separate |
| E116 | Read or set cell locking flags independently of whether the sheet is currently protected. [range locked][range.locked] | D A I s | Per range | Both | Yes | Part · [Table §7.6][table-design] enforces locks. No readable or writable lock attribute |
| E117 | Read or set print area, repeated titles, scaling and page setup. [sheet page setup][pagesetup] | A C I | Per sheet | Both | Yes | Part · [GridCraft §3][grid-api] print settings and [GridCraft §4][grid-eval] print ranges. No typed writes or enumerated setup fields |
| E118 | Preview or print the selected sheets. [printx][printx] [sheet page setup][pagesetup] | C I a | Once | Write | No | Part · [GridCraft §4][grid-eval] native preview and print paths. No offered print intent with ranges and confirmation |
| E119 | Export a settled sheet or selection as CSV or TSV. [workbook saveas][workbook.saveas] | D S A I | Per file | Write | No | Covered · [GridCraft §4][grid-eval] output table CSV/TSV and [SDK §7][sdk] files |
| E120 | Save a workbook to a chosen interchange format with a formula loss report. [workbook saveas][workbook.saveas] | D A C I | Per file | Write | No | Covered · [GridCraft §4][grid-eval] output table XLSX/XLSM and legacy interchange |
| E121 | Add a command to a ribbon group or context menu. [add in commands][add-in-commands] | D S A C I | Once | Write | No | Covered · [Kinds §2.7][kinds] command, [UI §3][ui] menus, [GridCraft §2][grid] ribbon and context slots |
| E122 | Create an independent ribbon tab or dropdown structure. [add in commands][add-in-commands] [ribbonxml][ribbonxml] | d c a i | Once | Write | No | Part · [UI §6][ui] app-owned slots and [UI §3][ui] menus. No extension-owned tab declaration for GridCraft |
| E123 | Bind a command to a supported shortcut. [keyboard shortcuts][keyboard-shortcuts] [fnkeys][fnkeys] | D A c i | Once | Write | No | Covered · [Kinds §2.7][kinds] shortcuts and [Document API §9][select-design] host keymap |
| E124 | Open a task pane and keep its selection context current. [task pane add ins][task-pane-add-ins] | D S A C I | Per mount | Both | No | Covered · [Kinds §2.8][kinds] ui.panel, [Document API §4][doc-watch] Selection and [GridCraft §5][grid] right task slot |
| E125 | Store a package setting in the workbook so it travels with the file. [file settings][persisting-add-in-state-and-settings] | F D S A C I | Per book | Both | Yes | Covered · [Document API §2][doc-identity] document bag and [GridCraft §6][grid] plugin record persistence |
| E126 | Gate local features on the add-in's licence state. Need · Verify an offline licence. [licence guide][ablelicense] | f d s a c i | Per run | Read | No | Covered · [D68][dec] and [SDK §8][sdk] entitlement. Office vendor file format unverified |
| E127 | Activate a licence online or sign into a vendor account. [licence guide][ablelicense] [async and streams][custom-functions-web-reqs] | f d s a c i | Per activation | Both | No | Out · [D67][dec]/[D68][dec] online activation |
| E128 | Run an imported executable macro program in the workbook. [macro][macro] [xllstates][xllstates] | d a i | Per run | Write | Yes | Out · [D94][dec]/[O4][dec] program tier held. [GridCraft §6][grid] retains VBA as inert data |
| E129 | Read the declared workbook date system before interpreting numerical dates. [workbook][workbook] | F D S A C I | Per book | Read | No | Covered · [GridCraft §3][grid-api] date system and [Table §7.6][table-design] typed dates |
| E130 | Inspect whether a query is refreshing and cancel a long refresh. [refresh guide][pqrefresh] | I D c | Per source | Both | Yes | Covered · [Kinds §2.6][kinds] data.connector cancellation and [GridCraft §4][grid-eval] status |
| E131 | Need · Resume a large cleanup or merge after interruption without repeating accepted work. [copy sheets][copysheets] [Excel undo][xundo] | D I | Per run | Write | No | Covered · [Document API §5][edit-design] cursor, undo group and resume. [Kinds §2.10][kinds] job |

### Word processor

| ID | Capability and evidence | Classes | Per action | Access | Stable ID | [Decision][dec] |
|---|---|---|---|---|---|---|
| W001 | **Stories and text** · Capture the chosen document and its admitted root properties. [document][document] | M R G T V L | Once | Read | Yes | Covered · [WordCraft §3][word-api] document root and [Document API §9][select-design] invocation |
| W002 | Walk ordered body blocks, including paragraphs and nested tables. [Word model][word-add-ins-core-concepts] [body][body] [paragraph][paragraph] [table][table] | M R G T V L | Per paragraph | Read | Yes | Covered · [Text §7.5][text-design] stories/windows and [WordCraft §3][word-api] body block ownership |
| W003 | Read run text, effective style, language and direction with mixed runs intact. [range][range] [paragraph][paragraph] | M R G T V L | Per run | Read | No | Covered · [Text §7.5][text-design] runs, TextWindow and [WordCraft §3][word-api] resolved run flags |
| W004 | Read paragraph styles, outline levels and list roles. [paragraph][paragraph] [style][style] | M R G T V L | Per paragraph | Read | Yes | Covered · [WordCraft §3][word-api] Paragraph projection |
| W005 | Read an exact range with explicit start and end positions. [range][range] | M R G T V L | Per range | Read | No | Covered · [Text §7.5][text-design] TextRange/windows |
| W006 | Map a watched range over unrelated typing and refuse a stale fix. [range][range] [Word model][word-add-ins-core-concepts] | R G T V L m | Per edit | Both | Yes | Covered · [Text §7.5][text-design] anchor/resolve and evidence checks. Anchors can expire, saved links use stable keys |
| W007 | Insert, split or join paragraphs at legal locations. [body][body] [paragraph][paragraph] [Word range][wordruns] | M G T V L | Per paragraph | Write | Yes | Covered · [WordCraft §3][word-api] typed insert/split and [Text §7.5][text-design] replace across typed paragraph boundaries |
| W008 | Replace a range with plain text that inherits insertion formatting. [range][range] | M G T V L r | Per range | Write | Yes | Covered · [Text §7.5][text-design] replace and insertion affinity |
| W009 | Splice a rich fragment with paragraph runs and validated style references. [range][range] [body][body] | M G T V L R | Per range | Write | Yes | Covered · [Text §7.5][text-design] Fragment and [WordCraft §3][word-api] splice/remap |
| W010 | Set selected character formatting fields and preserve mixed untouched attributes. [range][range] | G T V L M r | Per run | Write | No | Covered · [Text §7.5][text-design] style and patch-only mixed runs |
| W011 | Set document or span language for proofing and translation. [document][document] [range][range] | M G T L | Per range | Write | Yes | Part · [WordCraft §3][word-api] Set language typed span edit. No writable document default language operation |
| W012 | Search scope without moving the user's caret. [range][range] [search option guidance][search-option-guidance] [Word find][find] | M R G T V L | Per range | Read | No | Covered · [WordCraft §3][word-api] edit.find and [Text §7.5][text-design] window anchors |
| W013 | Search a wildcard pattern with word and case controls. [search option guidance][search-option-guidance] [Word find][find] | M G T V L | Per range | Read | No | Part · [WordCraft §3][word-api] edit.find. No specified pattern dialect, options or unsupported-match policy |
| W014 | Search by formatting or style without flattening runs. [Word find][find] | M G T V L | Per range | Read | No | Part · [Document API §3][doc-read] query predicates and [Text §7.5][text-design] runs. No range-aware format criteria and mixed-run matching policy |
| W015 | Replace all reviewed matches as one edit. [Word find][find] | M G T V L | Once | Write | No | Covered · [WordCraft §3][word-api] edit.replaceAll and [D57][dec] group |
| W016 | Change formatting on matches, including mixed-run replacements. [Word find][find] | M G T V L | Per match | Write | No | Part · [Text §7.5][text-design] style/replace and [WordCraft §3][word-api] replaceAll. No captured style predicate or replacement-format plan |
| W017 | **Sections, styles, lists and tables** · Enumerate logical sections and break kinds in order. [section][section] | M R G T V L | Per section | Read | Yes | Covered · [WordCraft §3][word-api] Section projection |
| W018 | Insert or split a section while keeping story linkage and numbering. [section][section] [range][range] | M T V L | Per section | Write | Yes | Covered · [WordCraft §3][word-api] typed operations insert/split section |
| W019 | Read header and footer stories by section. [section][section] [body][body] | M R G T V L | Per section | Read | Yes | Covered · [Text §7.5][text-design] stories and [WordCraft §3][word-api] linked part references |
| W020 | Set first-page, even-page or linked-to-previous header/footer variants. [section][section] [sheet page setup][pagesetup] | M T V L | Per section | Write | Yes | Miss |
| W021 | Read section page dimensions, margins and columns. [sheet page setup][pagesetup] [section][section] | M T V L r | Per section | Read | Yes | Covered · [WordCraft §3][word-api] Section projection |
| W022 | Write margins, size, orientation or columns for a section. [sheet page setup][pagesetup] [section][section] | M T V L | Per section | Write | Yes | Miss |
| W023 | Enumerate built-in and custom styles and their resolved properties. [style][style] [document][document] | M G T V L | Per style | Read | Yes | Covered · [WordCraft §3][word-api] Style and list definition projection |
| W024 | Read style inheritance and distinguish inherited from overridden values. [style][style] | M G T V L | Per style | Read | Yes | Part · [WordCraft §3][word-api] resolved properties and [Text §7.5][text-design] run overrides. No style-definition base/override graph |
| W025 | Create a named style or update its base and definition. [style][style] | M G T V L | Per style | Write | Yes | Miss |
| W026 | Apply a named paragraph or character style. [paragraph][paragraph] [style][style] | M G T V L | Per range | Write | Yes | Covered · [WordCraft §3][word-api] Apply character or paragraph style. [Text §7.5][text-design] style |
| W027 | Read list identity, level and rendered labels. [list][list] [listitem][listitem] | M G T V L | Per paragraph | Read | Yes | Covered · [WordCraft §3][word-api] List definition and [Text §7.5][text-design] computed labels |
| W028 | Create or extend a list and assign paragraphs to a level. [list][list] [paragraph][paragraph] | M T V L | Per list | Write | Yes | Miss |
| W029 | Restart or continue numbering and edit the numbering scheme. [list][list] [listitem][listitem] | M T V L | Per list | Write | Yes | Part · [Text §7.5][text-design] computed labels say change through native edit. No numbering edit or continuation contract |
| W030 | Insert a table with rows and columns. [table][table] [body][body] | M T V L | Per table | Write | Yes | Covered · [WordCraft §3][word-api] insert.table and typed create table |
| W031 | Read logical cells, spans and nested paragraphs in a table. [table][table] [tablecell][tablecell] | M G T V L | Per cell | Read | Yes | Covered · [WordCraft §3][word-api] table projection and [Text §7.5][text-design] windows |
| W032 | Update rows or insert and delete columns with validated spans. [table][table] | M T V L | Per row | Write | Yes | Part · [WordCraft §3][word-api] update row and merge. Missing column operations and range remaps for nested stories |
| W033 | Merge logical cells, preserving their allowed content. [table][table] [tablecell][tablecell] | M T V L | Per range | Write | Yes | Covered · [WordCraft §3][word-api] merge cells and span validation |
| W034 | Set a repeating table header or an accessible label. [table][table] | M T V L | Per table | Write | Yes | Covered · [WordCraft §3][word-api] table.repeatHeader and table.altText |
| W035 | **Fields, links and references** · Read a field's kind, source, result, lock and freshness. [field][field] [fieldcollection][fieldcollection] | M R T V L | Per field | Read | Yes | Covered · [Text §7.5][text-design] fields and [WordCraft §3][word-api] field projection |
| W036 | Insert a typed cross-reference to a stable target. [cross-reference][xref] [field][field] | M R T V L | Per field | Write | Yes | Covered · [WordCraft §3][word-api] insert.crossReference |
| W037 | Insert a page number or page count with a native numbering source. [field][field] [Word field update][wupdate] | M T V L | Per field | Write | Yes | Part · [Text §7.5][text-design] field and [WordCraft §4][word-eval] native pagination. No typed insertion arguments for page fields |
| W038 | Refresh a field against its source and recomposed pagination. [field update][word.field.update] [Word field update][wupdate] | M R T V L | Per field | Write | Yes | Covered · [WordCraft §3][word-api] update field and sources, [WordCraft §4][word-eval] explicit Refresh and native layout |
| W039 | Create and update a contents list from headings, including page numbers. [tableofcontents][word.tableofcontents] | M R T V L | Per field | Write | Yes | Covered · [WordCraft §3][word-api] references.toc and [WordCraft §4][word-eval] native field refresh |
| W040 | Mark index entries and generate or update an index. [index][word.index] | r t v | Per entry | Write | Yes | Miss |
| W041 | Bind a variable to a named document value or pinned row. [field][field] | M T V | Per field | Write | Yes | Covered · [WordCraft §4][word-eval] Variables and typed placement sources |
| W042 | Lock a field against updates or unlink it to its formatted result. [field][field] | R T V | Per field | Write | Yes | Part · [WordCraft §3][word-api] reads lock. [Text §7.5][text-design] unlink is named but no lock edit or typed unlink result |
| W043 | Create and read bookmarks by name and range. [bookmark][bookmark] [cross-reference][xref] | M R T V L | Per bookmark | Both | Yes | Part · [WordCraft §3][word-api] insert.bookmark and [Text §7.5][text-design] exposes internal destinations. No named lookup or enumeration |
| W044 | Retarget or remove a bookmark and check incoming references. [bookmark][bookmark] [cross-reference][xref] | M R T V L | Per bookmark | Write | Yes | Miss |
| W045 | Insert a content control by kind with an editable placeholder. [contentcontrol][contentcontrol] [temp][temp] | M T V | Per control | Write | Yes | Part · [Text §7.5][text-design] stable placeholder and [WordCraft §3][word-api] control projection. No typed control creation or kind options |
| W046 | Find controls by persistent title or tag and replace their contents. [contentcontrol][contentcontrol] [tempc][tempc] | M T V L | Per control | Both | Yes | Part · [Text §7.5][text-design] placeholder and replace. No control selector or tag schema |
| W047 | Bind a placeholder range to a typed table/file source and refresh it. [binding][map] [mailmerge][word.mailmerge] | M T L | Per control | Both | Yes | Covered · [Text §7.5][text-design] link_range/DataLink and [WordCraft §4][word-eval] mail merge mapping |
| W048 | Bind controls to a named data node in an embedded custom part and keep both in step. [binding][map] [contentcontrol][contentcontrol] | M T V | Per control | Both | Yes | Miss |
| W049 | Read, update and remove document custom data parts. [customxmlpart][customxmlpart] [binding][map] | M R T V L | Per part | Both | Yes | Miss |
| W050 | Add a footnote and its own story at an exact anchor. [foot][foot] | R T V L m | Per note | Write | Yes | Covered · [WordCraft §3][word-api] references.footnote and [Text §7.5][text-design] note stories |
| W051 | Add an endnote and control note numbering policy. [endnote][endnote] | R T V L | Per note | Write | Yes | Part · [WordCraft §3][word-api] generic note insert and [Text §7.5][text-design] role. No distinct endnote type or numbering mutation |
| W052 | Traverse note references to and from their text. [foot][foot] [endnote][endnote] | R G V L | Per note | Read | Yes | Part · [Text §7.5][text-design] note stories and [WordCraft §3][word-api] owner references. No main-story mark-to-note navigation contract |
| W053 | Search a picked local reference catalogue and choose a source record. [zot][zot] | R | Per search | Read | Yes | Covered · [Kinds §2.6][kinds] cite.source and [WordCraft §4][word-eval] picked source records |
| W054 | Insert or edit a citation cluster with locators, prefixes and suffixes. [zot][zot] | R | Per citation | Write | Yes | Covered · [WordCraft §3][word-api] references.citation/update field and [WordCraft §4][word-eval] cluster settings |
| W055 | Build and refresh a bibliography in step with its in-text citations. [zot][zot] | R M T | Per document | Write | Yes | Covered · [WordCraft §3][word-api] references.bibliography and [WordCraft §4][word-eval] reviewed cluster/bibliography refresh |
| W056 | Retain a citation's source identity through ordinary edits and detect alterations to its displayed text. [zot][zot] [zotedit][zotedit] | R T V | Per citation | Both | Yes | Part · [Text §7.5][text-design] atomic field and [WordCraft §4][word-eval] native identity. No explicit manual result edit/reconciliation policy |
| W057 | Convert a recognized foreign citation or equation field with an undoable preservation report. [zot][zot] [zotedit][zotedit] | R T V | Per field | Write | Yes | Covered · [Text §7.5][text-design] foreign conversion and [WordCraft §4][word-eval] retention |
| W058 | Read directly from an authenticated desktop reference manager or hosted library. [zot][zot] [web requests][addressing-same-origin-policy-limitations] | R | Per lookup | Read | Yes | Out · [D67][dec] guest local-service and network deferred. [WordCraft §4][word-eval] host bridge is independent |
| W059 | **Tracking, comments and comparison** · Read tracked changes and their authorized kind, range and author. [tracked change][trackedchange] [range][range] | M G T V L | Per change | Read | Yes | Covered · [Text §7.5][text-design] changes and [WordCraft §3][word-api] authorized revision projection |
| W060 | Read current tracking policy before applying a change. [document][document] [tracked change][trackedchange] | M G T V L | Once | Read | No | Covered · [WordCraft §4][word-eval] acceptance captures and rechecks tracking mode |
| W061 | Create a tracked replacement with native author and revision rules. [tracked change][trackedchange] [range][range] | M G T V L | Per range | Write | Yes | Covered · [Text §7.5][text-design] replace and [WordCraft §4][word-eval] native tracked insertion/deletion |
| W062 | Accept selected tracked changes by identity. [tracked change][trackedchange] | G T V L m | Per change | Write | Yes | Covered · [Text §7.5][text-design] review and [WordCraft §4][word-eval] native Review |
| W063 | Reject selected tracked changes by identity. [tracked change][trackedchange] | G T V L m | Per change | Write | Yes | Covered · [Text §7.5][text-design] review and [WordCraft §4][word-eval] native Review |
| W064 | Label otherwise unattributed revisions when generating a comparison. [compare][word.application.comparedocuments] [combine][combine] | v t | Per change | Write | Yes | Part · [Text §7.5][text-design] reviewer identity is enforced for live edits. No compare result attribution contract |
| W065 | Read a comment discussion including replies and authors. [comment][comment] [commentreply][commentreply] | M R G T V L | Per thread | Read | Yes | Part · [Text §7.5][text-design] comments and [WordCraft §3][word-api] thread projection. No reply traversal and reply identity contract |
| W066 | Attach a comment to a selected range. [range][range] [comment][comment] | M G T V L | Per thread | Write | Yes | Covered · [Text §7.5][text-design] comment and [WordCraft §3][word-api] review.newComment |
| W067 | Resolve, reply to or reopen a thread. [comment][comment] [commentreply][commentreply] | G T V L m | Per reply | Write | Yes | Part · [Text §7.5][text-design] resolve_comment. No reply or reopen |
| W068 | Compare two pinned versions into a separate review document. [compare][word.application.comparedocuments] [lit][lit] | M T V L | Once | Write | Yes | Miss |
| W069 | Merge two revised versions and preserve attributed changes or conflicts. [merge][word.document.merge] [lit][lit] | M T V L | Once | Write | Yes | Miss |
| W070 | Remove sensitive text and hidden source data in a releasable copy. [inspector][inspector] [redactpro][redactpro] | T V L m | Once | Write | Yes | Part · [WordCraft §3][word-api] file.inspect and [Page §7.10][page-design] native PDF redaction. No Word story or document-store release contract |
| W071 | Read updated paragraph context for live proofing. Need · Skip protected or deleted text. [Grammarly guide][gramuse] [Word events][word-add-ins-events] | G L v | Per keystroke | Read | No | Covered · [Kinds §2.6][kinds] text.checker, [Text §7.5][text-design] TextWindow and [WordCraft §4][word-eval] exclusion/IME policy |
| W072 | Display live checker marks and actions. Need · Keep overlapping findings independently actionable. [Grammarly guide][gramuse] | G V L | Per paragraph | Write | Yes | Covered · [Kinds §2.6][kinds] text.checker and [WordCraft §4][word-eval] overlapping affordances and freshness |
| W073 | Offer a small replacement or deletion, with surrounding evidence. [Grammarly guide][gramuse] [DeepL guide][deep] | G L V | Per finding | Write | Yes | Covered · [Kinds §2.6][kinds] text.checker and [Document API §6][doc-fix] fixes |
| W074 | Accept a single displayed fix without joining the typing undo group. [Grammarly guide][gramuse] | G V L | Per finding | Write | No | Covered · [Text §7.5][text-design] End typing group and [WordCraft §4][word-eval] accepted finding |
| W075 | Need · Apply a reviewed nonconflicting batch of suggestions. [Grammarly guide][gramuse] [application undorecord][word.application.undorecord] | G V L | Once | Write | No | Covered · [D57][dec] and [Document API §6][doc-fix] Apply All |
| W076 | Choose target language and preview a translation of selected text. [DeepL guide][deep] | L | Per selection | Both | No | Covered · Derived [UI §8][ui] page/draft, [Kinds §2.7][kinds] command and [Text §7.5][text-design] windows. Offline translation can supply data |
| W077 | Translate via a hosted service using selected text and return a result. [DeepL guide][deep] [web requests][addressing-same-origin-policy-limitations] | L G | Per selection | Both | No | Out · [D67][dec] for the actual hosted request |
| W078 | Insert a translation separately or replace matching source while retaining rich structure. [DeepL guide][deep] [range][range] | L G T | Per range | Write | Yes | Part · [Text §7.5][text-design] plain/rich replace and [WordCraft §4][word-eval] evidence. No source-to-target style, link or inline-object alignment |
| W079 | **Objects, templates and delivery** · Insert native math and preserve an accessible fallback. [omaths][word.omaths] | T V L r | Per equation | Write | Yes | Covered · [WordCraft §3][word-api] insert.equation and [WordCraft §4][word-eval] equation layout and fallback |
| W080 | Read or edit semantic equation structure after insertion. [omaths][word.omaths] | T V L r | Per equation | Both | Yes | Part · [WordCraft §4][word-eval] semantic editor and [Kinds §2.12][kinds] element.field. No offered editing of existing native equation tree |
| W081 | Insert an inline picture from a chosen input. [inlinepicture][inlinepicture] | M T V L | Per image | Write | Yes | Covered · [WordCraft §3][word-api] insert.picture through broker |
| W082 | Insert a floating shape or text box attached to a paragraph. [shape][shape] [anchors][anchors] | M T V L | Per object | Write | Yes | Miss |
| W083 | Read or update floating image anchors, placement and text wrapping. [anchors][anchors] [shape wrapformat][word.shape.wrapformat] | M G T V L | Per object | Both | Yes | Miss |
| W084 | Create a new document from an approved template with protected slots. [templates][templates] [temp][temp] | M T V | Per document | Write | Yes | Covered · [Kinds §2.13][kinds] asset.template and [Document API §11][doc-second] new-document destination |
| W085 | Catalog and insert reusable styled building blocks with their dependencies. [buildingblocks][word.buildingblocks] [temp][temp] | M T V L | Per block | Both | Yes | Part · [Kinds §2.13][kinds] asset.template fragment and [Text §7.5][text-design] rich fragment. No native reusable block catalogue or reconciliation |
| W086 | Pick recipient data and preview columns, mapping and errors. [mailmerge][word.mailmerge] [mail merge guide][wmerge] | M T | Per file | Both | Yes | Covered · [WordCraft §4][word-eval] connector recipient path and schema preview |
| W087 | Filter, sort and select merge recipients without changing the source. [mailmerge][word.mailmerge] [mail merge guide][wmerge] | M T | Per dataset | Write | Yes | Covered · [WordCraft §4][word-eval] native Mailings filters and sort |
| W088 | Bind a merge field to its named column and render one sample. [mailmerge][word.mailmerge] [temp][temp] | M T | Per field | Write | Yes | Covered · [WordCraft §3][word-api] mailings.insertField and [WordCraft §4][word-eval] private preview |
| W089 | Generate reviewed local letters, labels or print plans from the chosen rows. [mailmerge][word.mailmerge] [mail merge guide][wmerge] | M T | Per row | Write | No | Covered · [WordCraft §4][word-eval] mailings.finish and documents manifest/print plan |
| W090 | Read document restriction state and whether a region is editable. [document protect][word.document.protect] [editors][word.editors] | M G T V L | Per range | Read | Yes | Part · [WordCraft §3][word-api] root protection and [Text §7.5][text-design] run protection. Regional exceptions and per-action rights lack a projection |
| W091 | Define per-range editor exceptions or toggle restricted-editing mode. [document protect][word.document.protect] [editors][word.editors] | M T V a | Per range | Write | Yes | Out · [WordCraft §3][word-api] passwords/trust closed and [WordCraft §5][word] Restrict Editing stays host-owned |
| W092 | Read built-in properties such as title, language or author. [documentproperties][documentproperties] | M R G T V L | Per document | Read | Yes | Part · [WordCraft §3][word-api] title and language. No named author read contract |
| W093 | Write built-in and arbitrary custom document properties. [documentproperties][documentproperties] [custom][custom] | M R T V L | Per property | Write | Yes | Miss |
| W094 | Persist package data with the document and keep it undoable. [file settings][persisting-add-in-state-and-settings] | M R G T V L | Per document | Both | Yes | Covered · [Document API §2][doc-identity] bag and [WordCraft §6][word] package persistence |
| W095 | Import an alternative document format and report preservation or omissions. [documents open][word.documents.open] | M R T V L | Per file | Write | No | Part · [Kinds §2.6][kinds] io.importer/NewDocument and [WordCraft §4][word-eval] opaque retention. App output matrix gives no importer options or round-trip loss contract |
| W096 | Export selected content or a whole document to PDF, HTML, rich or plain text. [document exportasfixedformat][word.document.exportasfixedformat] [Word save formats][wexport] | M R T V L | Per file | Write | No | Covered · [WordCraft §4][word-eval] output matrix and [SDK §7][sdk] files |
| W097 | **Selection, events and application** · Read cursor position and directed or disjoint selection. [document][document] [range][range] | M R G T V L | Per selection | Read | No | Covered · [Text §7.5][text-design] selection and [WordCraft §3][word-api] direction and parts |
| W098 | Select a result range or move the cursor to a diagnostic. [range][range] | R G T V L m | Per result | Write | No | Part · [WordCraft §3][word-api] requires an admitted selection action. [Document API §9][select-design] lacks text selection edit targets |
| W099 | Listen to active selection changes and refresh the task pane. [application windowselectionchange][word.application.windowselectionchange] [Word events][word-add-ins-events] | M R G T V L | Per selection | Read | No | Covered · [Document API §4][doc-watch] Selection and [Kinds §2.8][kinds] ui.panel |
| W100 | Observe committed document or paragraph edits. [Word events][word-add-ins-events] | M R G T V L | Per edit | Read | No | Covered · [Document API §4][doc-watch] Document/Text and [WordCraft §4][word-eval] dirty paragraph handling |
| W101 | Observe before-save rules for the captured document. [application documentbeforesave][word.application.documentbeforesave] | M G T V | Per save | Read | No | Covered · [Kinds §2.11][kinds] hook.check and [WordCraft §4][word-eval] delivery checks |
| W102 | Group one accepted assembly or text edit under one undo label. [application undorecord][word.application.undorecord] | M R G T V L | Once | Write | No | Covered · [D57][dec] and [Document API §5][edit-design] grouped history |
| W103 | Expose a command in a ribbon group, context menu or quick action. [add in commands][add-in-commands] | M R G T V L | Once | Write | No | Covered · [Kinds §2.7][kinds] command, [UI §3][ui] menus and [WordCraft §5][word] ribbon/quick actions |
| W104 | Open a task pane with document context and native action routing. [task pane add ins][task-pane-add-ins] | M R G T V L | Per mount | Both | No | Covered · [Kinds §2.8][kinds] ui.panel, [UI §6][ui] slots and [WordCraft §5][word] panes |
| W105 | Gate local features on the add-in's licence state. Need · Verify an offline licence. [licence guide][ablelicense] | m r g t v l | Per run | Read | No | Covered · [D68][dec] and [SDK §8][sdk] entitlement. Cited activation guide is the spreadsheet example |
| W106 | Sign in to a vendor, check cloud entitlement and exchange content. [DeepL guide][deep] [Grammarly guide][gramuse] [Office sign-in][broker] | G T L r | Per run | Both | No | Out · [D67][dec]/[D68][dec] hosted identity and content exchanges |
| W107 | Replay a recorded sequence of application edits against explicit targets. Need · Rebind each target. [Word macros][wordmacro] | M T V | Once | Write | No | Covered · [D94][dec] typed macro stops/conditions and [WordCraft §4][word-eval] guarded replay |
| W108 | Evaluate template conditions and repeat sections from a selected dataset. [template dynamics][tempdyn] | M T | Per section | Write | Yes | Part · [Kinds §2.13][kinds] typed slots and [WordCraft §4][word-eval] Mailings. No bounded condition/repeat schema |
| W109 | Refresh selected template content against a newer source. Need · Guard local edits. [tempc][tempc] | M T | Per document | Write | Yes | Part · [Text §7.5][text-design] DataLink handles linked ranges. No block-level source identity, update diff or conflict receipt |
| W110 | Stage a revised copy to a new file while retaining the original. [lit][lit] [documents open][word.documents.open] | M R T V L | Per file | Write | No | Covered · [Document API §11][doc-second] private new-document destination and [SDK §7][sdk] picked save |
| W111 | Inspect hidden personal metadata and tracked content before release. [inspector][inspector] | M T V | Per document | Read | No | Covered · [WordCraft §3][word-api] file.inspect authorized categories |
| W112 | Send generated mail-merge messages with personalized attachments to an external mail service. [mapilab][mapilab] | m t | Per recipient | Write | No | Out · [D67][dec] remote guest delivery deferred. [WordCraft §4][word-eval] Mailings ends at local documents or files |

## 2. Twelve add-in classes

A row describes a representative run with variants near the same task. The required IDs are all uppercase class
uses in §1, including shared setup and delivery. An example demonstrates its documented part of the workflow.
A class may need an extra operation to match another tool in the same class. The examples establish usage patterns.
Installation counts, platform parity and each product's complete feature set remain unverified.

| Class | Documented examples | Test used to count blockers | Required census rows |
|---|---|---|---|
| **F** · Custom function libraries | [PyXLL functions][pyx] and [PyXLL real-time data][pyrtd] | Register a pricing or engineering function. Evaluate it over scalar cells and range arguments, show a spill and complete pending results. Exercise a live result variant; test a named workbook input as a separate adapter case. | E001, E015, E016, E019, E022, E028, E032, E038–E049, E053, E054, E061, E083, E084, E098, E110, E113, E125, E129 |
| **D** · Data cleaning and consolidation | [Ablebits Duplicate Remover][dedup] and [Copy Worksheets][copysheets] | Select several files, combine sheets by key, find and remove duplicate rows, preserve table rules and styles, and check the consolidated result before one undoable edit. | E001–E007, E010, E011, E015, E017–E020, E022–E037, E042, E050, E051, E056–E065, E067, E071, E078–E081, E086, E087, E089, E095–E097, E100–E105, E110–E112, E115, E116, E119–E121, E123–E125, E129–E131 |
| **S** · Statistics and solver packs | [Solver][solver] and [Analysis ToolPak][regress] | Bind variables, objective and constraints, run private trials, and adopt a chosen solution. A reporting run reads typed ranges and publishes a regression table, chart and pivot summary. | E001, E004, E011, E015, E016, E019, E022, E024, E025, E027–E030, E037–E041, E046–E053, E056, E057, E060, E061, E065–E069, E071, E072, E074, E075, E077, E079, E083, E084, E095, E096, E106–E109, E113, E115, E119, E121, E124, E125, E129 |
| **A** · Financial models and audit | [Spreadsheet Inquire][inquire] and [FormulaSpy][formulaspy] | Scan sheet and formula relationships, check stale and hidden data, trace a formula, review a repair without breaking links, and validate the exact revision at save. | E001–E003, E005, E007, E009–E011, E014–E035, E037–E043, E046–E053, E057, E058, E061, E064–E066, E070, E071, E073, E078–E081, E083–E087, E089, E093, E094, E099–E103, E106–E117, E119–E121, E123–E125, E129 |
| **C** · Charts and report visuals | [Zebra BI Charts][zebch] and [Zebra BI setup][zebra] | Choose a table, bind categories and series, format and move a chart, refresh from filtered data, and export the result with matching print appearance. | E001, E003, E007, E015–E017, E019, E021–E023, E025, E026, E029, E030, E036, E037, E048, E056–E069, E071–E079, E083–E085, E090, E091, E096, E110, E111, E113, E115, E117, E118, E120, E121, E124, E125, E129 |
| **I** · Importers and connectors | [Power Query][pq] and [connection refresh][pqrefresh] | Pick a file or a live source. Preview types and steps, join sources, load a table and refresh the workbook's downstream pivot and chart. Deliver a checked export. | E001–E007, E009–E011, E015–E019, E022–E037, E048–E052, E056–E081, E083–E085, E089–E091, E093–E105, E110–E121, E124, E125, E129–E131 |
| **M** · Mail merge and assembly | [Mail Merge Toolkit][mapilab] and [Word Mail Merge][wmerge] | Pick recipients, map columns, preview one row, then generate letters or labels using a shared template. Keep the fields, layouts and source labels intact across revisions. | W001–W005, W007–W039, W041, W043–W049, W055, W059–W061, W065, W066, W068, W069, W081–W097, W099–W104, W107–W111 |
| **R** · Reference managers | [Zotero Word Plugin][zot] | Pick a source, edit a citation and a locator, then refresh related citations and the bibliography. Reopen a version edited by hand and reconcile citations before delivery. | W001–W006, W009, W012, W017, W019, W035, W036, W038, W039, W042–W044, W049–W058, W065, W092–W100, W102–W104, W110 |
| **G** · Grammar and style checkers | [Grammarly for Windows and Mac][gramuse] | Follow edited paragraphs, show scoped findings on the page and in a pane, then apply a selected fix under tracking. The class test also checks document-wide style repair and live hosted proofing. | W001–W017, W019, W023–W027, W031, W052, W059–W063, W065–W067, W071–W075, W077, W078, W083, W090, W092, W094, W097–W104, W106 |
| **T** · Contract and template tools | [Templafy creation][temp] and [Content Updater][tempc] | Generate an agreement from approved reusable sections. Update a clause, recalculate fields and compare or merge a reviewed version while preserving layout and restrictions. | W001–W039, W041–W051, W055–W057, W059–W063, W065–W070, W078–W104, W106–W111 |
| **V** · Redaction and comparison | [Litera Compare for Word][lit] and [RedactPro][redactpro] | Generate a review copy, reconcile two versions, mark text for removal and inspect the clean copy before release. Check comments, tracked changes and document data too. | W001–W010, W012–W039, W041–W046, W048–W052, W056, W057, W059–W063, W065–W070, W072–W075, W079–W085, W090–W104, W107, W110, W111 |
| **L** · Translation | [DeepL for Word][deep] | Read the selected passages or a new version, select a target language, review each translation, and insert or replace the source while preserving relationships and formatting in the delivery copy. | W001–W039, W043, W044, W046, W047, W049–W052, W059–W063, W065–W083, W085, W090, W092–W100, W102–W104, W106, W110 |

## 3. Twenty hard operations

The public links establish the behavior at risk. The load, races and expected results below are proposed tests.

| # | Rows | Operation | Failure if the contract differs |
|---|---|---|---|
| 1 | E038–E049 | Calculate 200,000 calls in one generation | This stress load is hypothetical. Batch independent calls and preserve result slots, error ownership and dependency order. Editing an input mid-run must never publish a retired result. [calculation][calcperf] |
| 2 | E016, E048, E054 | Read another range when passed only its address | Excel's shared runtime guide demonstrates a read. A cache keyed only by the address can serve yesterday's value. Pass the resolved dependency as typed input and deny an undeclared edge in the function. [shared runtime][call-excel-apis-from-custom-function] |
| 3 | E055, E112–E114 | Protect recalculation from writes | A function editing another cell can dirty its own input. Confirm the Processor cannot edit, open a draft or call commands. The host alone writes its formula result. [function guidance][call-excel-apis-from-custom-function] |
| 4 | E027–E030, E115, E131 | Write a million cells atomically with one undo | Test variable-width formulas and formats over the draft cap. Cancel at the last block and observe document/history. A grouped undo over visible checkpoints leaves different cancellation and observer behavior. [large ranges][excel-add-ins-ranges-large] [undo][xundo] |
| 5 | E015–E017, E034–E037 | Track a range after inserting rows | Test insertion inside and on both edges, deletion of an endpoint and undo after reopen. A stale coordinate can overwrite the wrong customer row. [range edits][range] |
| 6 | E041–E045 | Arbitrate spill and pending results | Test a protected obstruction, then resize a previously larger spill. Change the formula before the older pending rectangle arrives. Children and dependencies must switch together. [dynamic arrays][custom-functions-dynamic-arrays] |
| 7 | E046–E052 | Separate cache, volatile data and calculation mode | Repeat identical pure calls, then repeat with a new time/seed. Dirty manual sheets must retain stale status and recalc only at the admitted point. Compare one missing function to a legitimate error. [calculation performance][calcperf] |
| 8 | E056–E064 | Preserve structured references through column changes | Two headers with similar labels have different keys. Rename and insert between them, then undo. Check that totals, formulas, filters and chart series still refer to the intended key. [structured references][structured] |
| 9 | E065–E071 | Refresh a shared pivot cache without mixing generations | Two reports can use the same backing source. Test a pending query with added or removed columns and a renamed field. Check both layouts' refresh outcomes and the last valid values. [pivot cache][pivotcache] |
| 10 | E106–E108 | Run one solver trial against private formula state | Give the model branches, named references and constraints. Cancel the last trial and verify the live workbook has emitted no trial effects. Compare objective values to the native solver. [Solver][solver] |
| 11 | E026, E030, W003, W010, W014–W016 | Preserve mixed formatting on a read–modify–write | Use mixed runs and differently formatted cells. Set one field across the selection and verify unrelated font, locale and numeric styles survive. [cell formatting][rangeformat] [Word find][find] |
| 12 | W006, W059–W063, W074 | Edit through existing tracking and protection | Partly overlap a protected field and a tracked insertion. A replacement must use current scope, native author and the current tracking mode. Undo it without joining typing. [tracked changes][trackedchange] |
| 13 | W035–W044 | Refresh fields after numbering changes | Insert a section and move a heading. Recompute targets and pagination before publishing the contents list. Check the bookmark after reflow and undo. [field updates][wupdate] [cross-references][xref] |
| 14 | W053–W058 | Keep a manually edited citation bound | Change the displayed locator by hand. Refresh alongside a source-title change. Require an explicit result decision when manual text differs and keep the bibliography consistent with the chosen citation. [Zotero][zot] |
| 15 | W071–W075 | Keep overlapping marks useful while the user types | Use spelling, grammar and tracking on the same word while an IME is active. Test a delayed response and two alternatives applied together. A dismissed occurrence cannot reappear because an older call replies. [Grammarly][gramuse] |
| 16 | W068–W069 | Compare and merge two edited versions | Use one base with overlapping edits, tables, notes, tracked changes and moves. Keep attribution and show conflicts against two pinned versions. Publish a separate result or cancel. [Word combine][combine] |
| 17 | W045–W049, W108–W109 | Refresh a structured region without erasing local edits | Edit a nested clause manually, remove a source data node and repeat a section. Update by bound identity, preview divergence and reject schema shifts without losing the last local edits. [data mapping][map] [content update][tempc] |
| 18 | W082–W083 | Keep a floating object's anchor through reflow | Move the paragraph to another section. Verify wrap, layering and print placement, then undo/reopen. Page coordinates alone cannot keep the anchor attached. [Word anchors][anchors] [wrapping][word.shape.wrapformat] |
| 19 | W070, W111 | Prove redaction in the delivered document | Test a marked passage also present in revisions, comments, metadata and a custom part. Reopen the staged delivery and scan for retained copies. A cover mark proves only the screen appearance. [Document Inspector][inspector] [RedactPro][redactpro] |
| 20 | E098–E099, E126–E127, W058, W077, W106 | Distinguish permission, licence and current content | Revoke a source or entitlement during refresh or translation. Verify a late result cannot update newer content. Offline activation alone cannot give the entry a library or account connection. [activation][ablelicense] [DeepL][deep] |

## 4. Decision check and ranked misses

The Decision column in §1 is the operation-by-operation check. These boundaries affect more than one family.

| Decision | Credit given | Limit in the wording |
|---|---|---|
| [D56–D58, D89 and D106][dec] | Scoped paging, checked list edits, private table snapshots and one undo group per run. | One block still has an inline byte limit. Grouped checkpoints can publish midway. A fork has no native trial evaluator. |
| [D63–D65 and D99][dec] | Brokered file ranges, saved locations, scoped store and a paged connector with revision and cancellation. | A stored reference gives no file authority. Connector reads do not create guest editing rights over arbitrary native queries. |
| [D67, D68, O1 and O4][dec] | Offline licence state and typed recorded macro actions under D94. | Online activation, brokered streams, guest desktop-service access and executable macro compatibility remain outside the core. |
| [D88, D90 and D98][dec] | Editable linked ranges, computed labels, native PDF redaction and typed templates with protected ranges. | A label gives no numbering edit. PDF marks give no Word sanitization contract. Template slots give no condition or repetition language. |
| [D95 and D105][dec] | Target-specific offers govern admission. App-level named operations or projections get credit where their planned behavior is specified. | A native workflow listed for discovery is no proof of an offered binding. Coverage is a statement about the design. |

### Full misses by class count

Each capital class counts once per missing operation. Ties use census order. Zero means the row is optional in these
twelve scenarios. Partial and deliberately excluded operations stay outside this ranking.

| Classes blocked | Misses | Census rows |
|---:|---:|---|
| 5 | 6 | E079, W025, W044, W049, W083, W093 |
| 4 | 11 | E050, E058, E060, E067, E078, W020, W022, W028, W068, W069, W082 |
| 3 | 5 | E010, E068, E069, E085, W048 |
| 2 | 2 | E086, E107 |
| 0 | 5 | E012, E013, E088, E092, W040 |

### Smallest changes for the first twenty misses

| Rank | Row | Classes blocked | Proposed change and owning chapter |
|---:|---|---|---|
| 1 | E079 | D, S, A, C, I | Document API §7.6 · Add a rule edit list with explicit order, typed predicates, format patches and checked targets. |
| 2 | W025 | M, G, T, V, L | WordCraft §3 · Bind a style-definition edit with base key and override mask. Reject inheritance cycles and report affected runs. |
| 3 | W044 | M, R, T, V, L | WordCraft §3 · Bind bookmark retarget and remove to stable keys, with a preview of incoming references. |
| 4 | W049 | M, R, T, V, L | WordCraft §3 · Add scoped, inert document parts with schema, stable keys, bounded reads and checked replacement or removal. |
| 5 | W083 | M, G, T, V, L | WordCraft §3 · Offer a floating-object descriptor and patch for anchor, offset, wrap and stacking relative to its story. |
| 6 | W093 | M, R, T, V, L | WordCraft §3 · Add a typed semantic property patch with a named writable set, custom names and reader grants. |
| 7 | E050 | D, S, A, I | GridCraft §4 · Add a scoped calculation policy for a private draft or fork, plus an explicit persistent mode edit if offered. |
| 8 | E058 | D, A, C, I | Document API §7.6 · Bind table columns by stable key. Add insert, delete and rename with checked formula remapping. |
| 9 | E060 | D, S, C, I | Document API §7.6 · Add totals visibility and per-column aggregation, with explicit handling of filtered rows. |
| 10 | E067 | D, S, C, I | GridCraft §3 · Offer a pivot creation command with selected source, destination and owned cache identity. |
| 11 | E078 | D, A, C, I | Document API §7.6 · Page conditional rule identities, target, typed predicate, priority and format in scope. |
| 12 | W020 | M, T, V, L | WordCraft §3 · Define a section header/footer link edit with explicit primary, first-page and even-page variants. |
| 13 | W022 | M, T, V, L | WordCraft §3 · Offer a section setup patch for margins, orientation, size and columns with native reflow preview. |
| 14 | W028 | M, T, V, L | WordCraft §3 · Add list assignment to an explicit list key and level, with policies for joining, splitting and continuation. |
| 15 | W068 | M, T, V, L | WordCraft §3 · Expose a comparison Job over two admitted pinned inputs, with comparison options and a fresh review document. |
| 16 | W069 | M, T, V, L | WordCraft §3 · Expose a merge Job over a common base and two pinned revisions, with conflict spans and original authors. |
| 17 | W082 | M, T, V, L | WordCraft §3 · Add typed insertion of a floating object with a story anchor, wrap mode and managed content. |
| 18 | E010 | D, A, I | GridCraft §3 · Bind a visibility setter to stable sheet keys. Check protection and enforce a remaining visible sheet. |
| 19 | E068 | S, C, I | GridCraft §3 · Add pivot-axis replacement by field key, with explicit ordered row, column, value and filter assignments. |
| 20 | E069 | S, C, I | GridCraft §3 · Offer a pivot field patch for typed aggregation, sort and filters. Tie the refresh result to its generation. |

### What the count can hide

- **Private trials.** E107 ranks below several structure edits. It blocks a real workbook-based solve for S and A.
  Add a batched native trial service in Document API §7.6 and GridCraft §4 over admitted variables and objective
  outputs. Pin source, calc state and trial order. Keep cancellation and errors in the fork until reviewed adoption.
- **Atomic bulk edits.** E027–E028 give four to five classes an incomplete path. Add a host-staged typed table
  block in Document API §§5 and 7.6. Check dimensions, touched classes, source/destination generations, locks and
  storage before publication. Keep private chunks out of live history until the single validated adoption.
- **Persistent references.** E037 and E061 need saved bindings with boundary and deletion rules. A formula remap
  preserves a native formula's meaning. A session cannot use that as a general saved-range codec.
- **Comments and stored metadata.** W065 and W092 each affect six classes in some form. Typed fields for reply
  authors, reply traversal and property scope would finish the read contracts. W067 and W093 need separate edits.
- **Cloud workflows.** D67 and O1 account for several branded workflows. Local text checking, file refresh and
  citation snapshots have designed edit paths. Account operations remain an explicit loss.

### Contradictions and gaps in the written design

- [SDK §5.8][sdk-function] says deterministic functions can recalculate in any order. [Document API §7.6][table-design]
  and [GridCraft §4][grid-eval] require dependencies to be ready first. Limit the ordering freedom to independent ready
  calls. SDK §5.8 also needs the rectangular return, omitted argument, volatile and pending forms promised by
  [Kinds §2.4][kinds-function] and GridCraft §4.
- [Document API §9][select-design] enumerates motion selection writes only. [GridCraft §3][grid-api] sketches Go To,
  and [WordCraft §3][word-api] requires admission for selection changes. Add a scoped navigation action over captured
  cell and text targets, or specify that those actions remain host-only.
- [Document API §7.5][text-design] maps through unambiguous splits and joins. [WordCraft §4][word-eval] expires a
  proofing occurrence when a split or join touches its window and starts with exact-revision edits. State which
  evidence guarantees the first offer can meet. Distinguish the durable placeholder from an expiring finding.
- [Document API §5][edit-design] and [Limits §8][limits] cap inline draft bytes. [Document API §7.6][table-design]
  writes a finished fork as one block. [D57/D89][dec] specify grouped undo and one-block adoption. Keep them distinct
  in the author guidance. A larger result currently gets a refusal, even when every input page was admitted.

### Unverified boundaries

Excel's large-range guide documents batching, plus request and read limits for specific clients. It does not
establish that every million-cell matrix fits one Office write or one undo step. The undo guide describes support
for eligible operations. I did not verify a single undo group across arbitrary add-in batches or VBA calls.
The 200,000-call case is a proposed stress load. [Large ranges][excel-add-ins-ranges-large] [Excel undo][xundo]

Microsoft's custom-function guidance shows the address-read case and advises against environment edits. I found no
supported contract for writing unrelated cells during recalculation. Source examples use different execution
routes. A supported operation on one route may be unavailable on another.
[Workbook calls][call-excel-apis-from-custom-function]

The public checker and translation guides describe marks, suggestions and text replacement. They do not verify
anchor encoding, overlapping-results policy, rich replacement fidelity or undo/reopen behavior. The redaction listing
describes a clean-copy workflow. I did not inspect the generated bytes. Citation behavior depends on field encoding
and the edit. [Grammarly][gramuse] [DeepL][deep] [RedactPro][redactpro] [Zotero][zot]

Frequencies, stable identity needs, class blockers and proposed tests are design analysis. Runtime behavior
remains untested.

[dec]: ../decisions.md
[doc-fix]: ../document-api.md#6-propose-a-fix
[doc-identity]: ../document-api.md#2-the-common-node-model
[doc-read]: ../document-api.md#3-read-a-snapshot
[doc-second]: ../document-api.md#11-a-second-document-and-another-app
[doc-watch]: ../document-api.md#4-watch-committed-changes
[edit-design]: ../document-api.md#5-edit-once
[grid]: ../apps/gridcraft.md
[grid-api]: ../apps/gridcraft.md#3-document-api
[grid-eval]: ../apps/gridcraft.md#4-evaluation-integration
[kinds]: ../kinds.md
[kinds-function]: ../kinds.md#24-value-processors
[limits]: ../limits.md#8-document-reads-and-edits
[page-design]: ../document-api.md#710-page
[sdk]: ../sdk.md
[sdk-function]: ../sdk.md#58-exprfunction-and-tablefunction
[select-design]: ../document-api.md#9-selection-focus-and-invocation
[table-design]: ../document-api.md#76-table
[text-design]: ../document-api.md#75-text
[ui]: ../ui.md
[word]: ../apps/wordcraft.md
[word-api]: ../apps/wordcraft.md#3-document-api
[word-eval]: ../apps/wordcraft.md#4-evaluation-integration

[ablelicense]: https://www.ablebits.com/docs/excel-ultimate-suite-activation/
[add-in-commands]: https://learn.microsoft.com/en-us/office/dev/add-ins/design/add-in-commands
[addressing-same-origin-policy-limitations]: https://learn.microsoft.com/en-us/office/dev/add-ins/develop/addressing-same-origin-policy-limitations
[anchors]: https://learn.microsoft.com/en-us/office/vba/api/word.shape.anchor
[application]: https://learn.microsoft.com/en-us/javascript/api/word/word.application?view=word-js-preview
[application.onundo]: https://learn.microsoft.com/en-us/office/vba/api/excel.application.onundo
[autofilter]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.autofilter?view=excel-js-preview
[body]: https://learn.microsoft.com/en-us/javascript/api/word/word.body?view=word-js-preview
[bookmark]: https://learn.microsoft.com/en-us/javascript/api/word/word.bookmark?view=word-js-preview
[broker]: https://learn.microsoft.com/en-us/office/dev/add-ins/develop/overview-authn-authz
[calcperf]: https://learn.microsoft.com/en-us/office/vba/excel/concepts/excel-performance/excel-improving-calculation-performance
[call-excel-apis-from-custom-function]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/call-excel-apis-from-custom-function
[chart]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.chart?view=excel-js-preview
[chartseries]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.chartseries?view=excel-js-preview
[combine]: https://support.microsoft.com/en-us/word/combine-document-revisions
[comment]: https://learn.microsoft.com/en-us/javascript/api/word/word.comment?view=word-js-preview
[commentreply]: https://learn.microsoft.com/en-us/javascript/api/word/word.commentreply?view=word-js-preview
[conditionalformat]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.conditionalformat?view=excel-js-preview
[contentcontrol]: https://learn.microsoft.com/en-us/javascript/api/word/word.contentcontrol?view=word-js-preview
[copysheets]: https://www.ablebits.com/excel-suite/copy-worksheets.php
[custom]: https://learn.microsoft.com/en-us/office/vba/api/word.document.customdocumentproperties
[custom-functions-batching]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-batching
[custom-functions-dynamic-arrays]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-dynamic-arrays
[custom-functions-json]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-json
[custom-functions-volatile]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-volatile
[custom-functions-web-reqs]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-web-reqs
[customxmlpart]: https://learn.microsoft.com/en-us/javascript/api/word/word.customxmlpart?view=word-js-preview
[datavalidation]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.datavalidation?view=excel-js-preview
[dedup]: https://www.ablebits.com/docs/excel-remove-duplicates/
[deep]: https://support.deepl.com/hc/en-us/articles/9851524013468-Get-started-DeepL-for-Microsoft-Word
[document]: https://learn.microsoft.com/en-us/javascript/api/word/word.document?view=word-js-preview
[documentproperties]: https://learn.microsoft.com/en-us/javascript/api/word/word.documentproperties?view=word-js-preview
[endnote]: https://learn.microsoft.com/en-us/office/vba/api/word.endnotes
[excel-add-ins-events]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/excel-add-ins-events
[excel-add-ins-pivottables]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/excel-add-ins-pivottables
[excel-add-ins-ranges-large]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/excel-add-ins-ranges-large
[field]: https://learn.microsoft.com/en-us/javascript/api/word/word.field?view=word-js-preview
[fieldcollection]: https://learn.microsoft.com/en-us/javascript/api/word/word.fieldcollection?view=word-js-preview
[find]: https://learn.microsoft.com/en-us/office/vba/api/word.find
[fnkeys]: https://learn.microsoft.com/en-us/office/vba/api/excel.application.onkey
[foot]: https://learn.microsoft.com/en-us/office/vba/api/word.footnotes
[formulaspy]: https://www.formuladesk.com/formulaspy/
[gramuse]: https://support.grammarly.com/hc/en-us/articles/4412816078349-Grammarly-for-Windows-and-Grammarly-for-Mac-user-guide
[inlinepicture]: https://learn.microsoft.com/en-us/javascript/api/word/word.inlinepicture?view=word-js-preview
[inquire]: https://support.microsoft.com/en-us/excel/analyze-a-workbook-with-spreadsheet-inquire
[inspector]: https://support.microsoft.com/en-us/office/remove-hidden-data-and-personal-information-by-inspecting-documents-presentations-or-workbooks-356b7b5d-77af-44fe-a07f-9aa4d085966f
[keyboard-shortcuts]: https://learn.microsoft.com/en-us/office/dev/add-ins/design/keyboard-shortcuts
[list]: https://learn.microsoft.com/en-us/javascript/api/word/word.list?view=word-js-preview
[listitem]: https://learn.microsoft.com/en-us/javascript/api/word/word.listitem?view=word-js-preview
[lit]: https://support.litera.com/article/Reviewing-comparisons-in-Litera-Compare-for-Word-676506
[macro]: https://support.microsoft.com/en-us/excel/automate-tasks-with-the-macro-recorder
[map]: https://learn.microsoft.com/en-us/office/vba/api/word.xmlmapping
[mapilab]: https://www.mapilab.com/outlook/mail_merge/
[nameditem]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.nameditem?view=excel-js-preview
[note]: https://learn.microsoft.com/en-us/office/vba/api/excel.range.notetext
[ole]: https://learn.microsoft.com/en-us/office/vba/api/excel.oleobjects
[pagesetup]: https://learn.microsoft.com/en-us/office/vba/api/excel.pagesetup
[paragraph]: https://learn.microsoft.com/en-us/javascript/api/word/word.paragraph?view=word-js-preview
[persisting-add-in-state-and-settings]: https://learn.microsoft.com/en-us/office/dev/add-ins/develop/persisting-add-in-state-and-settings
[pivotcache]: https://learn.microsoft.com/en-us/office/vba/api/excel.pivotcache
[pivotfield]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.pivotfield?view=excel-js-preview
[pivotlayout]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.pivotlayout?view=excel-js-preview
[pivottable]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.pivottable?view=excel-js-preview
[pq]: https://support.microsoft.com/en-us/excel/create-load-or-edit-a-query-in-excel-power-query
[pqrefresh]: https://support.microsoft.com/en-us/excel/refresh-an-external-data-connection-in-excel
[printx]: https://learn.microsoft.com/en-us/office/vba/api/excel.worksheet.printout
[pubcalc]: https://learn.microsoft.com/en-us/office/client-developer/excel/excel-recalculation
[pyrtd]: https://www.pyxll.com/docs/userguide/rtd.html
[pyx]: https://www.pyxll.com/docs/userguide/udfs.html
[query]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.query?view=excel-js-preview
[querytables.add]: https://learn.microsoft.com/en-us/office/vba/api/excel.querytables.add
[range]: https://learn.microsoft.com/en-us/javascript/api/word/word.range?view=word-js-preview
[range.locked]: https://learn.microsoft.com/en-us/office/vba/api/excel.range.locked
[range.removeduplicates]: https://learn.microsoft.com/en-us/office/vba/api/excel.range.removeduplicates
[range.replace]: https://learn.microsoft.com/en-us/office/vba/api/excel.range.replace
[rangeareas]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.rangeareas?view=excel-js-preview
[rangeformat]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.rangeformat?view=excel-js-preview
[rangesort]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.rangesort?view=excel-js-preview
[redactpro]: https://lillytechsystems.com/products/redactpro/
[regress]: https://support.microsoft.com/en-us/excel/use-the-analysis-toolpak-to-perform-complex-data-analysis
[ribbonxml]: https://learn.microsoft.com/en-us/office/open-xml/spreadsheet/how-to-add-custom-ui-to-a-spreadsheet-document
[search-option-guidance]: https://learn.microsoft.com/en-us/office/dev/add-ins/word/search-option-guidance
[section]: https://learn.microsoft.com/en-us/javascript/api/word/word.section?view=word-js-preview
[shape]: https://learn.microsoft.com/en-us/javascript/api/word/word.shape?view=word-js-preview
[solver]: https://support.microsoft.com/en-us/excel/define-and-solve-a-problem-by-using-solver
[structured]: https://support.microsoft.com/en-us/excel/using-structured-references-with-excel-tables
[style]: https://learn.microsoft.com/en-us/javascript/api/word/word.style?view=word-js-preview
[table]: https://learn.microsoft.com/en-us/javascript/api/word/word.table?view=word-js-preview
[tablecell]: https://learn.microsoft.com/en-us/javascript/api/word/word.tablecell?view=word-js-preview
[tablecolumn]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.tablecolumn?view=excel-js-preview
[task-pane-add-ins]: https://learn.microsoft.com/en-us/office/dev/add-ins/design/task-pane-add-ins
[temp]: https://support.templafy.com/hc/en-us/articles/360017020818-Document-creation-flow
[tempc]: https://support.templafy.com/hc/en-us/articles/5120369792285-What-is-the-document-content-updater
[tempdyn]: https://support.templafy.com/hc/en-us/articles/5138895989277-Dynamics-capabilities-for-Word
[templates]: https://learn.microsoft.com/en-us/office/vba/api/word.documents.add
[totals]: https://learn.microsoft.com/en-us/office/vba/api/excel.listcolumn.totalscalculation
[trackedchange]: https://learn.microsoft.com/en-us/javascript/api/word/word.trackedchange?view=word-js-preview
[visible]: https://learn.microsoft.com/en-us/office/vba/api/excel.worksheet.visible
[wexport]: https://learn.microsoft.com/en-us/office/vba/api/word.saveas2
[winuf]: https://learn.microsoft.com/en-us/office/client-developer/excel/asynchronous-user-defined-functions
[wmerge]: https://support.microsoft.com/en-us/word/use-mail-merge-for-bulk-email-letters-labels-and-envelopes
[word-add-ins-core-concepts]: https://learn.microsoft.com/en-us/office/dev/add-ins/word/word-add-ins-core-concepts
[word-add-ins-events]: https://learn.microsoft.com/en-us/office/dev/add-ins/word/word-add-ins-events
[word.application.comparedocuments]: https://learn.microsoft.com/en-us/office/vba/api/word.application.comparedocuments
[word.application.documentbeforesave]: https://learn.microsoft.com/en-us/office/vba/api/word.application.documentbeforesave
[word.application.undorecord]: https://learn.microsoft.com/en-us/office/vba/api/word.application.undorecord
[word.application.windowselectionchange]: https://learn.microsoft.com/en-us/office/vba/api/word.application.windowselectionchange
[word.buildingblocks]: https://learn.microsoft.com/en-us/office/vba/api/word.buildingblocks
[word.document.exportasfixedformat]: https://learn.microsoft.com/en-us/office/vba/api/word.document.exportasfixedformat
[word.document.merge]: https://learn.microsoft.com/en-us/office/vba/api/word.document.merge
[word.document.protect]: https://learn.microsoft.com/en-us/office/vba/api/word.document.protect
[word.documents.open]: https://learn.microsoft.com/en-us/office/vba/api/word.documents.open
[word.editors]: https://learn.microsoft.com/en-us/office/vba/api/word.editors
[word.field.update]: https://learn.microsoft.com/en-us/office/vba/api/word.field.update
[word.index]: https://learn.microsoft.com/en-us/office/vba/api/word.index
[word.mailmerge]: https://learn.microsoft.com/en-us/office/vba/api/word.mailmerge
[word.omaths]: https://learn.microsoft.com/en-us/office/vba/api/word.omaths
[word.shape.wrapformat]: https://learn.microsoft.com/en-us/office/vba/api/word.shape.wrapformat
[word.tableofcontents]: https://learn.microsoft.com/en-us/office/vba/api/word.tableofcontents
[wordmacro]: https://support.microsoft.com/en-us/word/create-or-run-a-macro
[wordruns]: https://learn.microsoft.com/en-us/office/vba/api/word.range
[workbook]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.workbook?view=excel-js-preview
[workbook.beforesave]: https://learn.microsoft.com/en-us/office/vba/api/excel.workbook.beforesave
[workbook.saveas]: https://learn.microsoft.com/en-us/office/vba/api/excel.workbook.saveas
[workbookprotection]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.workbookprotection?view=excel-js-preview
[worksheet]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.worksheet?view=excel-js-preview
[worksheetcollection]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.worksheetcollection?view=excel-js-preview
[worksheetprotection]: https://learn.microsoft.com/en-us/javascript/api/excel/excel.worksheetprotection?view=excel-js-preview
[wupdate]: https://support.microsoft.com/en-us/word/update-fields
[xconnect]: https://learn.microsoft.com/en-us/office/vba/api/excel.workbookconnection
[xformat]: https://support.microsoft.com/en-us/excel/use-conditional-formatting-to-highlight-information-in-excel
[xlfind]: https://learn.microsoft.com/en-us/office/vba/api/excel.range.find
[xlinks]: https://support.microsoft.com/en-us/excel/manage-workbook-links
[xllstates]: https://learn.microsoft.com/en-us/office/client-developer/excel/excel-commands-functions-and-states
[xrange]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/excel-add-ins-ranges-get
[xref]: https://support.microsoft.com/en-us/word/create-a-cross-reference
[xundo]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/excel-add-ins-undo-capabilities
[xvalid]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/excel-add-ins-data-validation
[xvalues]: https://learn.microsoft.com/en-us/office/dev/add-ins/excel/excel-add-ins-ranges-set-get-values
[zebch]: https://help.zebrabi.com/kb/excel/zebra-bi-charts-visual-overview/
[zebra]: https://help.zebrabi.com/kb/excel/initial-setup-guide-excel/
[zot]: https://www.zotero.org/support/word_processor_plugin_usage
[zotedit]: https://www.zotero.org/support/kb/existing_citations_not_detected
