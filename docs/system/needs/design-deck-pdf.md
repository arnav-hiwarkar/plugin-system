# Layout, deck and PDF plugins

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under [the spine](../00-spine.md)

## 1 Summary

- Nothing in the design is built. Every verdict below judges the written contracts and the stated app offers.
- 29 teardowns: 12 InDesign products for DesignCraft, 9 PowerPoint add-ins for DeckCraft, 8 Acrobat plugins for
  PdfCraft.
- Verdicts: 4 Buildable, 16 Buildable with a named loss, 9 Blocked. Seven blocks are network or accounts; the
  other two are text recognition and signing.
- The three inventories hold 300 rows. 41 rows appear in teardowns. The other 259 are classified in section 4.
- 23 gaps are ranked in section 6. Five of them account for most of the lost products: live network services,
  durable tagged text ranges, PDF print facts with typed repairs, refreshing links, and unattended batch runs.
- Elements in flowing text (D20) hold up for equations, barcodes and merge fields. Editable linked text does not:
  a field is atomic, and nothing lets a plugin tag a range of native text.
- Planning exporters (D21) are the right shape for imposition, but the imposition plan has no schema anywhere.
- Restructuring fixes (D30) work for one tag-tree repair. They do not scale to preflight fixes that touch
  thousands of objects, and the PDF facts a preflight checker reads are not projected.
- Presenter and audience slots (D28) are sound. Audience devices, show-mode tools and show capture are missing.
- Ten inventory rows are recommended for adding. Eleven places in the design are wrong or contradict each other.

## 2 Inventory check

**Method.** Each inventory was compared with current public lists and vendor pages found by web search on
12 December 2026. Sources are numbered in section 9 and cited as (S12). No independent sales ranking exists for
any of the three ecosystems, so "important" means named repeatedly by independent lists or required by the task.

### InDesign (DesignCraft, DC001–DC100)

The inventory covers the classes that independent lists name: data publishing, imposition, output automation,
preflight, equations, GREP tools, indexing, tables, barcodes, translation, accessibility and DAM connectors
(S10, S11, S12, S13, S14, S15).

| Add or change | Why | Source |
|---|---|---|
| Add XMPie uCreate Print | Variable-data print is a separate class from catalogue merge: rules, visibility, per-record output for a production server | S56, S58, S59 |
| Add WoodWing Studio for InDesign | The inventory has no editorial workflow system. It replaces check-in, check-out and file open with a server | S32 |
| Add Multi-Find/Change | The best-known saved-query runner. Now free. The inventory has only smaller find tools | S68, S69 |
| Add InDesign built-in Math Expressions | InDesign 2025 added MathML equations. It changes what DC029 and DC030 must beat | S18, S19 |
| Rename DC053 | Suitcase Fusion is now sold as Connect Fonts. The auto-activation plug-in works the same way | S63, S64 |
| Flag DC072–DC080 (DTP Tools) | Current availability not confirmed. The sources found are from 2009 to 2011 | S53, S54 |
| Flag DC012 (Teacup) | A 2023 forum thread reports slow support for new InDesign versions | S44 |
| Flag DC016, DC017, DC019 | Current versions of the imposition plug-ins not confirmed. Search returned old material | S45, S46, S47 |
| Candidate: vjoon K4 | A second editorial system. Not researched here | unverified |

EasyCatalog is reported to be UXP-based in its current release (S8). That matters for the class: the large vendors
are already moving from native plug-ins to a managed runtime. The rows for the DAM connector (DC099; S60, S61, S62)
and for live Word and spreadsheet links (DC004, DC005; S65, S66, S67) match what those products do today.

### PowerPoint (DeckCraft, DK001–DK100)

The inventory is strong on toolbars, slide libraries, charts, BI connectors, polls and AI generators. Independent
2026 lists name the same products (S77, S78, S79, S80, S81).

| Add or change | Why | Source |
|---|---|---|
| Add iSpring Suite | E-learning authoring is a class the inventory misses: SCORM, xAPI and HTML5 export, 14 quiz types, narration and screen recording | S113, S114, S115 |
| Add Lucidchart for PowerPoint | Account-linked diagram embed with refresh. A diagram class distinct from DK060 | S101, S102 |
| Add draw.io for PowerPoint | Free diagram embed that stores the diagram in the picture. The offline counterpart of Lucidchart | S103, S104 |
| Split DK024 and DK041 | Templafy Agent and think-cell Assist are AI features with different needs from the base products | S89, S72 |
| Note on DK081 | Mentimeter's add-in runs only in desktop PowerPoint and needs a Microsoft 365 account | S92, S93 |
| Note on DK017 | Classic MathType equations are embedded objects shown as pictures and depend on a vendor font; the Microsoft 365 add-in edits a selected equation | S116, S117, S118, S119 |

### Acrobat (PdfCraft, PD001–PD100)

No independent "best Acrobat plug-ins" list was found. The inventory was checked against vendor and PDF Association
pages (S129, S130, S134, S139, S149, S163, S164) and Adobe's help for the built-in rows (S127, S128, S160, S161, S162).

| Add or change | Why | Source |
|---|---|---|
| Add Acrobat Measure tools | The task names measurement and takeoff. The inventory has no measuring row. No dedicated Acrobat takeoff plug-in was found; takeoff products are standalone or Excel add-ins | S143, S144, S146 |
| Add Acrobat Sign request flow and cloud signatures | PD092 and PD093 cover local certificates only. Cloud signing through a provider is the common workflow | S151, S152 |
| Add Acrobat Compare Files | Comparison is named in the task. The app plan covers it, the inventory does not | unverified source |
| Note on PD100 | Adobe is making sandboxed Protected Mode mandatory: macOS in October 2026, Windows in December 2026. Every third-party plug-in must then run in the sandbox | S165, S166 |
| Flag PD069 | The inventory itself calls it a legacy extension | inventory |
| Flag PD005 | Search returned nothing current for AutoRedact | unverified |

## 3 Teardowns

**Reading the build sheets.** Kind names follow spine Appendix A and extension names follow kinds §3.2. Chapters are
cited as K ([kinds.md](../kinds.md)), DA ([document-api.md](../document-api.md)), PS
([persistence.md](../persistence.md)), PM ([permissions.md](../permissions.md)), UI ([ui.md](../ui.md)), CP
([compute.md](../compute.md)), SP ([the spine](../00-spine.md)) and the app plans
[designcraft.md](../apps/designcraft.md), [deckcraft.md](../apps/deckcraft.md) and [pdfcraft.md](../apps/pdfcraft.md).
Compute paths are Graph, Shader, Kernel (bounded guest CPU code) and Native; "Session" is session code with no render
path. Adapter levels are L0 to L3 (SP §13). DeckCraft and PdfCraft seams are "from study, not verified" in their own
plans, so every verdict for them carries that caveat.

### D1 · EasyCatalog with its modules (DC006–DC010)

**Anatomy.** The user opens a data source: a delimited file, XML, or a database through ODBC (S1, S4). Records
show in a panel. The user drags a field into text or onto a picture frame, which links that text to one field of
one record. One field is the key (S2, S5). Linked text stays ordinary text in the story. Markers show its state, green
for in step and red for different, and whether markers show is saved with the document (S3). "Update Document"
pushes data into the layout for all panel fields, a document selection or selected fields. A field can be excluded
from update (S3). The link is two-way: edits made in the layout can update the source (S1). The Pagination module
flows records into pages as anchored boxes or text, placed by data or by a grid (S6, S7). The Relational module
adds hierarchical data and database joins (S6). "Update Panel with Page Positions" writes page numbers back to the
data. Updates can run across all documents in a book (S9). Without the plug-in the document is plain InDesign
content; the links do nothing.

**Needs.**

- Read files up to catalogue size, and databases. Write the same file back.
- Tag a range of native text with a record key and field name. The range must stay editable and keep its styles.
- Replace the content of thousands of tagged ranges in one undo step, with a per-field diff first.
- Create pages, frames and tables from a template per record. Read back the page of each record.
- Work across a book. Keep panel state and field options in the document.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `data.connector` for file sources (K §2.6); `element.field` for linked values (K §2.12); `ui.panel` with a `Table` (UI §3.4); `command` update, insert, exclude; `job` with `batch@1` for pagination; `doc.checker` with `live@1` for out-of-step fields; `workspace@1` for books (K §3.2, offered by DC) |
| Permissions | `files` for the picked source, `document.read`, `document.edit`, `document.propose` (PM §2) |
| Compute | Session and job lane. No Graph or Shader |
| Document API | Families `text`, `table`, `page` (DA §7.5, §7.6, §7.10) plus app commands for styles and libraries (DA §8). L3 |
| UI | Dock panel, context menu, status count, host findings list |
| Saved state and fallback | Query and snapshot saved with the document (K §2.6 "Saved"). Fields keep saved styled text and measured size (PS §4). Per-node options in the DataBag (PS §10) |

- **Tagged text.** A field is atomic (DA §7.5: "Fields and embedded objects are atomic") and renders "a styled text
  run" (K §2.12). The user cannot edit inside it or restyle part of it. The DataBag attaches to a node or the
  document root only (PS §10). A `TextAnchor` expires on edits inside it and when the change log runs out (DA §7.5).
  No contract gives a plugin a durable, editable, tagged range. Gap G-DDP-02.
- **Two-way.** `data.connector` has `schema` and `pull` only (K §2.6). The app plan promises "reviewed local
  write-back" for DC006 with no contract behind it. Gap G-DDP-14.
- **Databases.** ODBC needs `native` or `network`, both closed to third parties (K §5 K73, K78; PM §9).
- **Scale.** A file input is capped at 512 MiB and a folder listing at 1,000 entries (PM §6). Fine for one catalogue.

**Verdict.** Buildable with a named loss: file sources only, linked values are atomic fields instead of editable
text, and no write-back. With G-DDP-02 and G-DDP-14 closed the core product is Buildable.

### D2 · XMPie uCreate Print (not in the inventory)

**Anatomy.** A designer links a data source and a plan to an InDesign document (S56). The plan defines content
objects of typed kinds: text, graphic, link, table, visibility and text-file (S58). The designer tags text, frames,
layers and spreads with these objects. Visibility objects show or hide a layer or spread per recipient. A rule
editor computes values from data. Dynamic barcodes are built in (S56). The designer proofs a range of records, then
sends the package to a production server that composes each record and writes print streams (S59). A scripting
plug-in automates tagging (S57). Without the plug-in the document opens as a static layout.

**Needs.**

- All of D1's tagged-range needs, plus tags on frames, layers and spreads.
- An expression language evaluated per record.
- Per-record composition at output: each record lays out again, then all records go into one print stream.
- A package for a server, and a server run with no window.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `data.connector`; `element.field` text objects; `command` tag and untag; `job` with `batch@1` proof set; `io.exporter` for the print stream; `ui.panel`; `ui.page` in `dialog` for the rule editor (UI §8, D36) |
| Permissions | `files`, `document.read`, `document.edit` |
| Compute | Session and job lane; rules run in guest code (Kernel) |
| Document API | `text`, `page`, app commands for layer visibility. L3 |
| UI | Dock panel, dialog, export page (UI §6.1 X) |
| Saved state and fallback | Tags on nodes in the DataBag (PS §10); fields keep saved text (PS §4) |

- **Per-record output.** `io.exporter` receives one resolved page display list for the document as it stands
  (K §2.6). Nothing lets a job ask the host to lay out record after record and hand each result to an exporter.
  Committing one merge transaction per record to the open document is not a substitute. Gap G-DDP-13.
- **Server run.** `batch@1` has a headless runner (K §3.2; DA §12), but a stored grant for an unattended run has no
  contract. Gap G-DDP-05.

**Verdict.** Buildable with a named loss: local proofs and a merged document only. Optimised per-record print
streams and server production are lost until G-DDP-13 and G-DDP-05 close.

### D3 · IDImposer and Imposer Pro class (DC019; also DC016–DC018)

**Anatomy.** The user picks a sheet scheme, binding type, pages per sheet, gutters, creep and marks. Imposer Pro
offered six sheet types, four bindings and 2-up to 8-up, saved as named styles, and reordered pages in the print
stream (S45). IDImposer builds a new InDesign document with the pages placed in imposed order, including step and
repeat (S46, S47). The built-in Print Booklet does 2-up saddle and perfect binding and 2, 3 or 4-up consecutive
(S48). Output is a printed job, a PDF, or a new document. Nothing is saved in the source except presets. Current
versions of the two plug-ins were not confirmed.

**Needs.**

- Read page count, page sizes, bleeds and spreads.
- Describe sheets: which source page goes where, rotated and offset, with creep, blanks, repeats and marks.
- Preview the sheets. Send the result to the PDF writer or printer, or build a new document.
- Saved presets.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `io.exporter` returning a `page` family plan (K §2.6, D21); `ui.page` in the export page slot; `asset.preset` sheet layouts (K §4 product 35) |
| Permissions | None. The destination is the user's pick in the export dialog (K §2.6) |
| Compute | Session, arithmetic only |
| Document API | `page` family read (DA §7.10). L2 |
| UI | Export page (UI §6.1 X) with `Preview` (UI §3.5) |
| Saved state and fallback | None in the document. Missing exporter blocks that export and keeps its settings (PS §4) |

- **The plan has no schema.** K §2.6 names `FamilyPlan<'_, page::Imposition>`. DA §7.10 defines no such type. The
  only field list is prose in the DesignCraft plan §4 (sheet sides, cells, page references, transforms, clips,
  blank pages, repeat counts, creep, marks). An author cannot write the entry from that. Gap G-DDP-06.
- **Preview.** `Preview` shows "a placement, an entry output or the stack" (UI §3.5). Whether it can draw a plan
  that the host has not executed is not stated. No widget shows document pages. Gap G-DDP-17.
- **New imposed document.** K §5 K96 offers "`job` making a new document". A command has one write destination
  (DA §11) and no operation creates a document from a plan. Unverified whether an app command does.

**Verdict.** Buildable with a named loss: no editable imposed document, and marks limited to whatever the plan
vocabulary allows. Not buildable at all until G-DDP-06 gives the plan a type.

### D4 · MathTools (DC029), beside InDesign's built-in math

**Anatomy.** The author types or imports an equation and it sits in the text flow as an editable math zone, not a
picture (S16, S17). The tool imports and exports MathML and imports MathType EPS. It runs on InDesign Server for
automated publishing (S16). InDesign 2025 added built-in MathML expressions (S18, S19), which narrows the
plug-in's ground to editing depth and automation. Licence moves between machines carry a fee, which users
complain about (S20).

**Needs.**

- An inline object with its own baseline, ascent and descent that reflows with the paragraph.
- Math fonts with size variants and glyph assembly. Match the surrounding font and size.
- Equation numbers and references to them. MathML in and out. Batch conversion with no window.
- The document must print and reflow without the plug-in.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `element.field` inline and `element.object` display equations with `baseline@1` (K §2.12, §3.2; DC offers it); `ui.page` editor in `dialog`; `command` insert and convert; `io.importer` and `io.exporter` for MathML; `job` with `batch@1` |
| Permissions | `document.edit` for insert. None for render (K §2.12) |
| Compute | Kernel layout in `render`; glyph outlines through `shape` and `raster` (CP §9) |
| Document API | `text` family `field` (DA §7.5). L3 |
| UI | Dialog editor, inspector rows from `Data` |
| Saved state and fallback | Saved display list plus the measured fallback: size, ascent, descent, baseline and accessible text (K §2.12 `Measured`; PS §4). Reflow without the plug-in uses it |

- **This is the case D20 was written for and it holds.** K §4 product 23 and the conformance line "reflow without
  the plugin keeps the saved advance and baseline" cover the core.
- **Fonts.** Fonts in packages are refused (K "Open" 1; K §5 K39, K66), so glyphs ship as outlines. `shape` pins
  fonts and returns clusters and advances (CP §9). It returns no math constants, size variants or assembly parts.
  Gap G-DDP-15.
- **Line breaks.** An inline element is one box. A long inline equation cannot break across lines.
- **Numbering.** A reference to an equation number needs the host cross-reference feature to accept an element as
  a target. Not stated.

**Verdict.** Buildable with a named loss: outline glyphs with no font matching, no breakable inline math, and
equation references only if the host exposes them.

### D5 · IndexMatic 3 (DC068)

**Anatomy.** The user gives a word list or a set of queries. The script scans every story, finds matches and the
page each falls on, and builds an index without adding InDesign index markers (S25, S27). Output is plain text,
XML, a snippet, or a new document with hyperlinked page numbers. Lists and settings are saved and reused (S25,
S26). It costs 129 euro (S25). Nothing in the document depends on it afterwards.

**Needs.**

- Read all text of a document or book with the page of every match.
- Pattern matching, language-aware sorting, page-range merging.
- Write a file, or insert styled text with links.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `job` scan; `command` build and insert; `ui.page` in `dialog`; `asset.preset` query lists; `workspace@1` for a book (K §3.2) |
| Permissions | `document.read`, `document.edit` for the inserted index, `files` for file output |
| Compute | Kernel: matching and sorting in guest code |
| Document API | `text` read (`stories`, `windows`, `runs`) and `page` read (`frames`, `visible_text`) give the page of a range (DA §7.5, §7.10); `text` edit to insert; app command for hyperlinks. L2 |
| UI | Dialog, job progress (UI §8) |
| Saved state and fallback | Presets only. Inserted text is native and stays (PS §4 `command` row) |

- The page of a match comes from joining `visible_text(frame)` ranges with `frames(page)`. It is indirect but
  complete.

**Verdict.** Buildable.

### D6 · Peter Kahrel's script collection (DC064–DC067 and the footnote scripts)

**Anatomy.** A free library of several dozen scripts, hosted by CreativePro (S34, S37). They cover footnotes to
endnotes and back, margin notes, several indexes in one document, index statistics, GREP query chaining and a GREP
editor, language-aware sorting, table sorting, book-wide find and change, exporting a book to separate PDFs and
batch conversion (S34, S35, S36, S38, S39, S40). The user drops a script file in a folder and runs it from the
Scripts panel. Each script uses the full scripting model of the host: any object, any property.

**Needs.**

- Read and restructure notes, index entries, tables and styles. Run saved GREP queries in order.
- Act on every document of a book. Export through the host exporter with saved settings.
- A way for a user to add one small script without packaging or signing anything.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `command` per script (some with `preview@1`); `ui.panel` query manager; `asset.preset` saved queries; `asset.macro` chains; `job` with `batch@1` and `workspace@1` for books |
| Permissions | `document.read`, `document.edit`, `files` for exports |
| Compute | Kernel regex in guest code |
| Document API | `text` and `table` families; app commands such as `find.change`, `index.generate` and `file.exportPdf`, which the DesignCraft plan lists as candidates (plan §3). L2 |
| UI | Dock panel, dialogs, command palette |
| Saved state and fallback | None. Edits are native |

- **Reach.** A script here can touch anything. A plugin command can touch the three families and the app commands
  the offer publishes. Styles have no shared family (K §5 K35). Footnote, endnote and index structures are reached
  only through app commands whose existence is unverified.
- **Distribution.** `scripts@1` is offered by GC, CA, CC, SC and LP, not DesignCraft (K §3.2). The DesignCraft plan
  says "arbitrary scripts unavailable" (DC089). Every script becomes a packaged entry. Gap G-DDP-22.
- **Table sort** needs row moves the `table` family lacks (DA §7.6). Gap G-DDP-20.

**Verdict.** Buildable with a named loss: no user-run scripts, and note and index tools depend on app commands
that are not confirmed.

### D7 · BarcodeMaker with DataLinker (DC012, DC011)

**Anatomy.** The user types or pastes a value, picks a symbology and gets a vector barcode in a frame. The first
release had 19 linear types such as EAN-13, UPC-A, ISBN, ITF-14, Code 39 and Code 128 (S41). A 2D add-on brought
Data Matrix, QR, MaxiCode, Aztec, PDF417 and GS1 DataBar (S42). The vendor now states over 50 types with live
editing (S43). Settings cover bar width reduction, magnification, quiet zones and the human-readable line.
DataLinker feeds values from a data source, including ODBC, to make barcodes in bulk. The tool is scriptable (S43).
A 2023 thread reports that support for new InDesign versions arrives late (S44). Without the plug-in the barcode
stays as vector art but cannot be edited.

**Needs.**

- Exact vector geometry: bar widths are fractions of a point and must survive export unchanged.
- Print paint: one ink, usually black only, never a four-colour mix. Overprint control.
- A text line in a specific font under the bars. Check digits and symbology rules.
- Values from a data row. Hundreds of barcodes regenerated in one step.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `vector.generator` for the symbol (K §2.3; the DesignCraft plan uses it for DC012 and DC071); or `element.object` with `baseline@1` for an inline code; `command` insert; `doc.checker` for size and quiet-zone rules; `data.connector` plus `job` for bulk |
| Permissions | None for the generator. `document.edit` for insert, `files` for a data file |
| Compute | Kernel: encode and emit paths |
| Document API | `vector` family output takes native paint, so a black swatch stays black. L1 for the generator, L3 for an element |
| UI | Generated inspector from parameters (UI §2) |
| Saved state and fallback | Generator: host-native vector shape (plan row DC071). Element: saved screen and plot lists (PS §4) |

- **Paint on the element route.** The only display-list paint in the design is `Ink`: theme token, sRGB or linear
  RGBA, gradients (UI §4.2). The plot list is described as "device-precision vectors, line weights and plot
  styles" (K §2.12) with no CMYK, spot ink or overprint. A barcode drawn as an element cannot ask for black-only.
  The `vector.generator` route avoids this because its output takes native paint. Gap G-DDP-12.
- **Human-readable line.** Text in a display list is shaped by the host with fallback fonts (UI §4.2). A required
  font such as OCR-B must be outlines.
- **Bulk from data.** A generator parameter bound to a data column has no stated binding. Only `element.chart`
  declares a dataset binding (K §2.12). A merge `job` that inserts one placement per row works.

**Verdict.** Buildable, through `vector.generator`. The element route carries the loss in G-DDP-12.

### D8 · InPreflight Pro (DC041, DC040)

**Anatomy.** The tool lists every font, colour and link of a document with its problems. It checks image
compression, embedded fonts and link locations, and reads inside linked Illustrator files to report their fonts
and spot colours (S49, S50). Presets are built from allowed fonts, colours and link rules. Reports can be printed
or saved as PDF. It packages many documents at once and can put shared links in one folder (S49, S51). It is a
Mac application working with InDesign. The version and price found are dated (S52).

**Needs.**

- Read fonts in use, swatches and inks, links with paths, effective resolution, colour space and compression.
- Read the bytes of linked files and parse them.
- Write a report. Copy links and fonts into a package folder. Run over many documents.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `doc.checker` with `live@1`, `workspace@1`, `batch@1` (K §2.6, §3.2); `hook.check` before export (K §2.11); `asset.preset` profiles; `ui.panel` report; `job` report and package |
| Permissions | `document.read`, `document.propose`, `media.read` for linked content, `files` for the report and package folder |
| Compute | Kernel: rule evaluation; parsing linked files in guest code |
| Document API | `page`, `image`, `text` families; `Doc::assets` gives name, media type, status and dimensions "only for approved fields" (DA §10). L2 |
| UI | Host findings list shared with native checks (K §2.6), dock panel |
| Saved state and fallback | Report file. Missing checker: native preflight stays (PS §4) |

- **Facts.** Effective resolution, compression, ink lists and font embedding state are not named in any family
  (DA §7.3, §7.10). They would have to be app-specific projections. Gap G-DDP-03.
- **Linked file bytes.** "A path in a document ... grants nothing" (DA §10). `files` gates original bytes through
  a picker. Reading inside every linked file needs a folder grant, capped at 1,000 entries per listing (PM §6).
- **Fonts.** Copying font files is a host action. Font activation and font files stay with the host (K §7).
- **Packaging.** Output is capped at 100 files per batch (PM §6). A document with more links exceeds it. Gap
  G-DDP-18.

**Verdict.** Buildable with a named loss: checks limited to facts the host projects, and packaging stays a host
command.

### D9 · Active Tables, and table tools of its class (DC073)

**Anatomy.** InDesign tables have no formulas (S55). Active Tables added sorting, 35 spreadsheet functions and
live formulas in cells that recalculate when inputs change and can be frozen to plain text (S53, S54). WoodWing
Smart Styles adds sorting and formulas in the same way (S33). Free scripts sort tables in place (S40). Whether
Active Tables is still sold was not confirmed.

**Needs.**

- A formula stored on a cell, recalculated when other cells change, shown with number formatting.
- Sort rows by one or more columns while keeping each cell's formatted content and merges.
- Freeze: replace formulas by their values.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `table.function` for functions (K §2.4; DesignCraft offers the slot at L1); `command` sort, freeze, sum; `ui.panel` formula bar; `element.field` for a result shown outside the table |
| Permissions | `document.read`, `document.edit` |
| Compute | Kernel, pure functions (DA §7.6) |
| Document API | `table` family: `cells`, `dependencies`, `write`, `fill`, `format`, `insert_rows`, `recalculate` (DA §7.6). L2 to L3 |
| UI | Dock panel, context menu on `Cell` |
| Saved state and fallback | Formula binding kept with an unavailable result when the function is missing (DA §7.6; PS §4) |

- **Who owns the formula engine.** A `table.function` is a pure function the host calls from its own formula
  engine. DA §7.6 says the host "records dependencies, recalculates dirty cells". That describes GridCraft, a study
  target. Whether DesignCraft tables hold formulas at all is not stated. If not, there is nothing to plug into.
- **Sort.** The `table` family has no move, delete, merge or sort operation, and `write` takes typed values, not
  a cell's formatted story (DA §7.6). Sorting by rewriting values loses formatting. Gap G-DDP-20.

**Verdict.** Buildable with a named loss: functions only where the host has a formula engine, and no
formatting-safe sort until G-DDP-20 closes.

### D10 · Redokun (DC094)

**Anatomy.** The user uploads an IDML file to a web service. The service splits the text into segments and offers
a browser editor with translation memory, glossaries and machine drafts (S28, S29). The user downloads a
translated IDML per language. When the source changes, a new upload finds the changed segments and keeps the rest
(S28). Segments can also travel as XLIFF or Excel to other tools (S30). An optional InDesign extension shows page
previews (S31). The product is the service; almost nothing runs in InDesign.

**Needs.**

- An account, uploads of whole documents, and a browser.
- Segment identity that survives edits to the source document, so memory matches still land.
- Import of translated text that keeps styles, anchors and inline formatting. Copyfit after import.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | Local round trip only: `io.exporter` XLIFF from the document projection; `command` import translation; `doc.checker` overset after import; `text.completion` for per-selection drafts once a service exists |
| Permissions | `document.read`, `document.edit`, `files`. The service needs `network`, unavailable (PM §9) |
| Compute | Kernel: segmentation and XLIFF parsing |
| Document API | `text` family windows, runs and `replace` (DA §7.5). L2 |
| UI | Export page, dialog, findings list |
| Saved state and fallback | Translated text is native |

- **Service.** `network` is outside every core offer (PM §9). When the broker ships, each request needs a reviewed
  one-use action and 256 KiB per request. A whole-document upload and a live web editor do not fit. Gap G-DDP-01.
  Local machine translation is closed too: G-DDP-11.
- **Segment identity.** Mapping a returned segment to its place needs a durable id on a text range. Same gap as
  D1: G-DDP-02. Paragraph node ids may serve at paragraph grain if the host keeps them stable; DA §2 asks apps to
  persist ids, but run-level identity is not offered.

**Verdict.** Blocked as a product (network, account, service). A local XLIFF round trip is Buildable with a named
loss once G-DDP-02 closes.

### D11 · MadeToTag (DC025)

**Anatomy.** A panel walks the user through seven steps to an accessible PDF: map paragraph styles to export
tags, set reading order with articles, add alternative text, mark artifacts, set table headers, set language and
metadata, then export PDF/UA (S21). A tagging preview colours the page by tag and shows reading order. Later
versions handle layout tables, captions, block quotes and index entries, and export PDF/UA-1 and PDF/UA-2 (S21,
S22). MadeToTag Automate runs the export on InDesign Server (S23, S24).

**Needs.**

- Read and set per-style tag mapping, per-object alternative text, reading order, table header marks, language.
- Control what the PDF writer puts in the structure tree, and check the written file.
- An overlay that colours frames by role. A server run.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `doc.checker` with `live@1` and staged fixes (K §2.6, D30); `command` set tag, alt text, header rows; `ui.panel` step list; `ui.overlay` tagging preview (K §2.8); `hook.check` before export; `asset.preset` mappings |
| Permissions | `document.read`, `document.propose`, `document.edit` |
| Compute | Kernel rule checks |
| Document API | `text`, `page`, `table`; `NodeFix::Set` on proposable properties and app steps (DA §6); app commands for style tag mapping and articles. L2 |
| UI | Dock panel, viewport overlay band (UI §5.2), findings list |
| Saved state and fallback | Tags and alt text are native document properties and stay |

- **The writer is the host's.** The plugin sets native properties and the host's exporter writes the tags. D21
  plan types are imposition, CAM post and planar placement; there is no structure plan (K §2.6). If the host
  writer lacks a PDF/UA-2 feature, the plugin cannot add it.
- **Checking the output.** An exporter or checker cannot read the staged PDF. K "Spine change requests" 6 records
  the request as open. Gap G-DDP-10.
- **Server.** Same as D2: G-DDP-05.

**Verdict.** Buildable with a named loss: quality is bounded by the host's tagged-PDF writer, and the written
file cannot be verified by the plugin.

### D12 · WoodWing Studio for InDesign (not in the inventory)

**Anatomy.** The plug-in connects InDesign to an editorial server. The user logs in, finds layouts and articles in
a Studio panel, and checks them out. It replaces InDesign's own check-in and check-out. A checked-out article
shows a pencil icon. Editors work on articles while the designer holds the layout. The plug-in warns when a placed
server file has a newer version, and adds panels for elements and editions and a tool for story jumps (S32).
Without the plug-in the layout opens but the workflow state is gone.

**Needs.**

- A standing server connection with login, search, locks, status changes and notifications.
- To take over open, save, close and place for server-managed files. Local working copies.
- Per-story locks inside one layout: some stories read-only, some editable.
- Deployment and configuration by an administrator for a whole newsroom.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `ui.panel` browser; `asset.source` for placing server files; `hook.event` on save and open; `ui.decorations` lock badges (K §2.6); `command` check in and out |
| Permissions | `network` (unavailable), `background`, `files`, `document.read`, `document.edit` |
| Compute | Session |
| Document API | App commands for save and place. L2 |
| UI | Dock panels, item badges (UI §6.1 B), status |
| Saved state and fallback | Server ids in the root DataBag (PS §10) |

- **Network.** Unavailable (PM §9). The broker design has no long-lived connection, no unattended send and ten
  requests per minute. A check-out system needs all three. Gap G-DDP-01.
- **Saving.** "Saving, autosave, undo history" is not a kind (K §7). A plugin cannot intercept or replace save.
  A hook before an irreversible host action gets no transaction and no confirmation route (D19; PM §2 `background`).
- **Story locks.** Run protection exists as host data (DA §7.5 "protection"). No operation lets a plugin set a
  lock that the host then enforces against the user.
- **Deployment.** No managed install or policy exists. Gap G-DDP-21.

**Verdict.** Blocked: network, replacement of save, and managed deployment.

### K1 · think-cell (DK041, DK042)

**Anatomy.** The user inserts a chart from the PowerPoint ribbon and types numbers in a datasheet, or links it to
an Excel range. Chart types include waterfall, Gantt and Mekko (S72, S73, S74). Labels place themselves and move
when data changes. The user adds difference arrows, growth arrows and breaks by clicking chart parts (S75). Excel
links cover charts, tables and text. A link survives moving, renaming and mailing the files, and can update per
object, slide or deck (S71). A JSON and Excel interface fills templates without a window (S72). An AI assistant
was added recently (S72). Without think-cell the elements show as ordinary shapes and chart objects and lose
their behaviour. Edits made without it are flagged as inconsistent; the user may discard them or keep them
(S70, S76).

**Needs.**

- A chart element with editable data, automatic label placement and click-to-edit parts.
- Decorations tied to data points that survive data changes.
- A link to a range in another file, found again after rename or mail, refreshed on demand or automatically.
- Elements that lay out other slide objects. Template automation. Licence keys managed for whole firms.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `element.chart` ×12 with `show@1` (K §2.12, §4 product 25); `ui.inspector`; `ui.page` in `dialog` with an editable `Table` for the datasheet (UI §3.4); `command` insert; `data.connector` for file sources; `job` with `batch@1` for template fill |
| Permissions | `document.edit` for insert; `files` for a linked workbook |
| Compute | Kernel layout in `render`, ≤ 16 ms for 10,000 points (K §2.12) |
| Document API | `table` and `vector` families (DeckCraft plan §3). L3 |
| UI | Inspector, in-place grips and hit regions (K §2.12 `Rendition`) |
| Saved state and fallback | Saved drawing with last-good data, stable series roles and mark identities (PS §4). Editable export needs "valid typed data and mark mappings or a native Bake" (PS §4) |

- **The chart contract fits.** Stable series roles, overrides keyed by series id and point key, and last-good
  data (D20) are exactly what label edits and arrows need.
- **Links.** K §2.12 says the host refreshes "across apps through a `transfer` link". DA §11 defines transfer as
  one immutable value, confirmed by the user in both apps and consumed once. No link object exists. The DeckCraft
  plan adds that "a source slot requires fresh consent after reopen or transfer". Gap G-DDP-04.
- **Smart layout.** think-cell also arranges plain text boxes against each other. That needs an entry that edits
  other nodes inside the user's transaction. `reactor@1` does this but is offered by CC, SO and VC, not DK
  (K §3.2).
- **Editing without the plugin.** The fallback is select, move, delete and copy (K §2.12). The product's
  "edit anyway, reconcile later" path has no counterpart.
- **Licensing.** Licence keys never enter a guest (K §7) and no host licence flow is defined. Gap G-DDP-21.

**Verdict.** Buildable with a named loss: no self-refreshing link to a workbook, and no automatic layout of
native shapes.

### K2 · PPT Productivity and BrightSlide (DK002, DK001)

**Anatomy.** Both add a ribbon tab of small commands. PPT Productivity states over 200 features, custom shortcuts
for about 800 commands, a slide library and table tools, from 59 US dollars a year (S82, S83). BrightSlide is free,
runs on Windows and Mac with a smaller Mac set, and has over 50 features: align to a reference object or to
guides, match size, an animation library, lock objects, split and merge text (S84, S85, S86). Each command reads
the selection and edits shapes. Nothing is stored in the deck except what the commands made.

**Needs.**

- Many commands on a toolbar with user-set shortcuts. The selection in order, with one key object.
- Read and set geometry, text, animation and lock state. One undo step per command.
- A personal library of slides and animations.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `command` ×200 (K §2.7); `tool.pointer` for a few; `asset.keymap`; `asset.template` and `asset.snippet` libraries; `asset.source` shelf; `asset.macro` |
| Permissions | `document.read`, `document.edit` |
| Compute | Session |
| Document API | `vector`, `text`, `motion`, `page` families plus app commands (DeckCraft plan §3). L2 |
| UI | Ribbon, context menu, command palette (DeckCraft plan slot table); `preview@1` dialogs |
| Saved state and fallback | None. Edits are native |

- **Slots.** UI §6.2 gives planned apps D, I, M, C, Q, P and V at adoption and no toolbar. The DeckCraft plan binds
  `command` to the ribbon. The plan owns the final row, so this is a mismatch in the documents, not a gap.
- **Shortcuts.** `asset.keymap` is data. The product's own shortcut editor becomes the host's.

**Verdict.** Buildable.

### K3 · Templafy (DK024)

**Anatomy.** A task pane in PowerPoint connects to the company's Templafy tenant. It offers approved templates,
slides, images and text from connected asset and customer systems (S87). Building a document asks the user
questions and fills company and personal data. A checker flags content that breaks brand rules and offers fixes
(S90). An AI agent drafts documents (S89). Administrators deploy the add-in to everyone through the Microsoft 365
admin centre; there is a web add-in for Mac and web and a desktop add-in for Windows (S88, S91).

**Needs.**

- Sign-in, a tenant, and a library that changes centrally every day.
- Read user profile data from the company directory.
- Brand checks with fixes. Forced install and forced updates for every seat.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `asset.source` library; `asset.template`, `asset.theme`, `asset.palette` packs; `doc.checker` with `live@1` brand rules; `command` build from answers; `ui.panel` |
| Permissions | `network` (unavailable); `files` for a picked library folder; `document.read`, `document.propose`, `document.edit` |
| Compute | Kernel rules |
| Document API | `page`, `text`, `vector`; fixes through `NodeFix` (DA §6). L2 |
| UI | Task pane (dock panel), findings list |
| Saved state and fallback | Inserted content is native |

- **Central library.** Unavailable without `network` (PM §9). A library on a shared folder works as a local pack.
- **Deployment.** The design has no managed install, no policy and no forced update. The catalogue and manager are
  parked. Gap G-DDP-21.
- **Directory data and AI.** Both need accounts and services. Gaps G-DDP-01 and G-DDP-11.

**Verdict.** Blocked: network, accounts and managed deployment. A local brand kit (asset packs plus a brand
checker) is Buildable and is a different, smaller product.

### K4 · Mentimeter and Slido (DK081, DK082)

**Anatomy.** Mentimeter's add-in embeds one live Menti slide in a PowerPoint slide. It works only in desktop
PowerPoint, needs a Microsoft 365 account and a recent build, and needs internet while presenting. Editing a
question opens the browser (S92, S93, S94). Slido's add-in has a sidebar to create polls, quizzes and questions:
multiple choice, word cloud, rating, open text, ranking and survey. The presenter logs in, and the add-in must be
installed on the presenting machine (S95, S96, S97). In both, the audience joins on phones with a code and results
draw live on the slide.

**Needs.**

- Audience devices reach a service. Votes reach the presenting machine while the question is open.
- A live region on the projected slide. A private presenter view of the same poll.
- Open and close a question from the presenter controls. Results saved after the session.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `element.widget` with `show@1` and `shared@1` (K §2.12, §3.2; DK hosts it); `ui.overlay` presenter controls in the private show slot; `ui.inspector` question editor; `hook.event` on show start |
| Permissions | `network` or `local-service` for audience input (K §5 K119); none for the local widget |
| Compute | Session; pure `update(state, event)` |
| Document API | `page` family; presenter events through `show@1`. L3 |
| UI | Two mounts, one per audience, sharing data only through the document (UI §6.3, D28) |
| Saved state and fallback | Saved tree as a picture, interactions absent (PS §4). Offline demo shows a preloaded tally (DeckCraft plan §4) |

- **Audience and presenter split.** The D28 rule and the two-mount rule are right for this product. The DeckCraft
  plan still asks the spine to define the show-scoped slot, visit identity and reveal. Gap G-DDP-16.
- **Audience input.** No path exists. `network` and `local-service` are unavailable. Once the broker ships, every
  request needs a reviewed one-use action with no unattended send (PM §9). A vote stream cannot be reviewed
  request by request. Gap G-DDP-01.

**Verdict.** Blocked: audience devices need network. A presenter-driven local poll is Buildable today as designed.

### K5 · Noun Project for PowerPoint (DK036)

**Anatomy.** A task pane searches an online icon library and inserts an icon as SVG or PNG. It remembers the last
colour and size. About 100 icons are free without an account; a paid plan opens roughly seven million (S98, S99,
S100).

**Needs.**

- Search as the user types, against a service. Thumbnails for a results grid.
- Insert as editable vector. Recolour before insert. Account and licence state.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `asset.source` (K §2.6); `command` recolour |
| Permissions | None for bundled icons; `network` for the service, unavailable |
| Compute | Session |
| Document API | Host import of a typed drop (K §2.6). L2 |
| UI | Host browser panel with virtual grid, search and drag (K §2.6) |
| Saved state and fallback | Dropped icons are native |

- **Bundled packs fit well.** The contract pages a 100,000-item library and drops typed vector content.
- **Online search.** Each lookup would need a reviewed one-use action (PM §9 "Every request, including a lookup").
  Type-ahead search cannot work that way. Gap G-DDP-01.

**Verdict.** Blocked as the online library. A bundled icon pack is Buildable.

### K6 · draw.io and Lucidchart diagram add-ins (not in the inventory)

**Anatomy.** Lucidchart's add-in lists the user's diagrams from their account and embeds one. A refresh button
pulls the latest version. It needs internet, and after the add-in is removed the diagrams stop displaying (S101,
S102). The draw.io add-in inserts a diagram as an image that carries the diagram inside it. To change it the user
edits the diagram in draw.io and inserts it again (S103, S104).

**Needs.**

- A diagram object with shapes and connectors that reroute. An editor larger than a task pane.
- Import of a diagram file. For Lucidchart: account, document list and refresh.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `element.object` diagram (its stated purpose, K §2.12) with `show@1`; `ui.page` in the `workspace` slot for the editor (UI §8, D35); `io.importer` for diagram files; `asset.snippet` shape libraries; `command` insert |
| Permissions | `document.edit` for insert; `files` for import; `network` for an account |
| Compute | Kernel routing in `render`, ≤ 2 ms per object (K §2.12) |
| Document API | `vector` family; anchored geometry follows other nodes (K §2.12 `anchored`). L3 |
| UI | Workspace page, grips, inspector |
| Saved state and fallback | Saved display list and bounds; select, move, delete, copy without the plugin (PS §4) |

- **Editor.** The workspace slot says its previews are host widgets, "never a plugin-drawn copy of the render"
  (UI §8). A diagram editor draws its own canvas (UI §4). That is allowed for editing but the rule should say so.
- **Account-linked refresh** is blocked like every network case. Gap G-DDP-01.

**Verdict.** Buildable with a named loss: a local diagram element with file import. Account-linked diagrams and
refresh are lost.

### K7 · UpSlide Excel-to-PowerPoint link (DK064)

**Anatomy.** The user selects a chart, table or cell in Excel and exports it to a slide as linked text, a picture
that updates, or an editable table. A link manager lists every link in the deck, filters them and updates one or
all. Both files must be open to update (S105, S106).

**Needs.**

- A stored reference from a slide object to a named range or chart in a workbook.
- Refresh on demand that keeps the slide object's own formatting. A list of links with status. Relink.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `data.connector` workbook source; `element.chart` and `element.field` bound to it; `command` refresh all, relink; `ui.panel` link manager; `doc.checker` stale links |
| Permissions | `files` for the workbook; `document.read`, `document.edit` |
| Compute | Kernel: workbook parsing in guest code, or the host's own reader |
| Document API | `table`, `text` families; second document through `CommandContext::document` when the workbook is open in a Craft app (DA §11). L3 |
| UI | Dock panel with a `Table` (UI §3.4) |
| Saved state and fallback | Query plus snapshot; offline rows marked (K §2.6). Chart keeps last-good data (PS §4) |

- **Refresh.** A picker grant has an expiry and a refresh "captures again" (PM §6). Whether a refresh next week
  can re-read the same file without a new pick is not stated. The transfer path is single-use (DA §11). Gap
  G-DDP-04.
- **Linked native table.** A link that keeps a native, user-formatted table in step is the tagged-range problem
  again, on table cells. Gap G-DDP-02.

**Verdict.** Buildable with a named loss: refresh needs the user to pick the workbook again, and linked text is
an atomic field.

### K8 · Plus AI for PowerPoint (DK070)

**Anatomy.** The user gives a prompt or a document and gets a deck of native slides. The add-in can rewrite,
reformat and add slides, and has an agent mode. Team tiers add custom templates. It needs an account and starts at
about 10 US dollars a month (S107, S108, S109). All generation runs on the vendor's service.

**Needs.**

- Send prompt and document text to a service and receive structured slide content.
- Create slides from layouts, fill placeholders, insert images. Account, billing, team templates.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `command` generate and rewrite with `preview@1`; `text.completion` rewrite (K §2.6; DK hosts it); `ui.panel`; `asset.template` |
| Permissions | `network` (unavailable); `document.read`, `document.propose`, `document.edit` |
| Compute | The service. Local `inference@1` cannot run a language model (CP §9) |
| Document API | `page`, `text` families and layout app commands. L2 |
| UI | Task pane, diff cards for rewrites (K §2.6) |
| Saved state and fallback | Slides are native |

- **Service.** Unavailable. With the broker, one reviewed request per generation is acceptable; 256 KiB out and
  2 MiB back is enough for text, not for images (PM §9).
- **Local model.** `inference@1` accepts static f32 tensors to rank 4 and eleven operations (CP §9). No attention,
  no normalisation, no gather, no integer inputs. The DeckCraft plan claims "local model offline" for DK069 and
  "graph local inference" for DK020. Neither can run. Gap G-DDP-11.

**Verdict.** Blocked: network and account. A local outline-to-slides command is Buildable and is not this product.

### K9 · ClassPoint (DK085)

**Anatomy.** A teacher adds question buttons to slides: multiple choice, word cloud, short answer, slide drawing,
image upload, fill in the blanks and audio. Students join from a browser with a class code and answer on their
devices. During the show the teacher annotates slides, opens a whiteboard, drags objects around, picks names at
random and awards stars that feed a leaderboard. Quizzes can be generated by AI (S110, S111, S112).

**Needs.**

- Student devices and a class service. Everything in K4.
- Ink over the running show, saved to the slide. A whiteboard page added during the show.
- Objects the presenter can drag in show mode. Timers and pickers on the projected surface.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `element.widget` with `show@1` for timer, picker, quiz; `element.object` with `show@1` for draggable objects; `ui.overlay` presenter toolbar in the private slot; `hook.timer` presenter clock (DeckCraft plan slot table) |
| Permissions | `network` for students (unavailable); `document.edit` to keep ink |
| Compute | Session |
| Document API | `page`, `vector`; presenter events (K §3.2 `show@1`). L3 |
| UI | Private and public show slots (UI §6.3) |
| Saved state and fallback | Saved picture of each widget (PS §4) |

- **Ink in a show.** `tool.pointer` binds to the editor's tool palette (UI §6.1 R). No slot offers a tool while a
  show runs, and `show@1` applies to three element kinds only (K §3.2). Gap G-DDP-16.
- **Student devices.** Gap G-DDP-01. Image upload and audio answers also exceed the 256 KiB request cap.

**Verdict.** Blocked for student response, which is the product. Timers, pickers and draggable objects are
Buildable; show-time ink waits on G-DDP-16.

### P1 · Enfocus PitStop Pro (PD055)

**Anatomy.** PitStop adds panels to Acrobat Pro. The Inspector shows and edits any selected object: colour, text,
paths, images, layers (S120, S122). A Preflight Profile checks the file and can fix what it finds. An Action List
is a saved sequence of selections, checks and changes; it starts by selecting objects and then changes them
(S123). Global Changes are ready-made edits with settings that apply to an object, a page or the whole document,
and can be saved as Action Lists (S122). Quick Runs chain several of these under one button (S124). Recent
releases added a colour gamut comparison, resource sync with PitStop Server, cloud sync of profiles and action
lists, better detection of thin objects, a layer properties panel and an AI chatbot that needs a subscription
(S120, S121, S125, S126). Release 26.07 adds support for Adobe's Protected Mode (S121), which Adobe is making
mandatory (S165). PitStop Server and Switch run the same profiles on watched folders.

**Needs.**

- Read every object of a page with its print facts: colour space and values, overprint, transparency, font and
  embedding, image resolution and compression, stroke width, page boxes, layers, output intent, metadata.
- Edit any of those in place. Apply one change to every matching object in a 1,000-page file as one step.
- Saved profiles and action lists shared with a server. A report as an annotated PDF.
- Run on a folder with nobody present.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `doc.checker` with staged fixes, `hook.check` before export, `asset.preset` profiles ×20, `command` batch fixes, `job` report (K §4 product 26); `ui.panel` inspector; `tool.pointer` object select (PdfCraft hosts it); `batch@1` |
| Permissions | `document.read`, `document.propose`, `document.edit` for the batch-fix command, `files` for reports |
| Compute | Kernel rule engine. PdfCraft has no Processor slot (PdfCraft plan §2) |
| Document API | Families `page`, `text`, limited `vector`; otherwise app commands (PdfCraft plan row PD055: "App command"). L2 |
| UI | Host findings list, overlays on anchors (K §2.6), dock panels |
| Saved state and fallback | Profiles are assets. Missing checker: native checks stay; Block only when a delivery policy needs the result (PS §4) |

- **Facts.** No family carries print facts. `page` has boxes, bleed, rotation, transform and linked story or asset
  (DA §7.10). The PdfCraft plan promises "PitStop-class checks and documented typed corrections" through app
  commands that are not listed. A checker may anchor only to "the admitted projection" (K §2.6), and that
  projection is undefined for PDF. Gap G-DDP-03.
- **Fix size.** A fix holds at most 32 edits, with 128 findings per page (DA §6). "Convert every RGB image" is one
  user decision over thousands of objects. Gap G-DDP-08.
- **Object editing.** The plan marks raw object editing as unavailable (row PD066). The Inspector's free editing of
  any object property is lost; only typed corrections remain.
- **Live checks.** `live@1` is offered by DC, FG, WC and GC, not PD (K §3.2).
- **Server.** Watched folders are gaps E07 and S05 in the requirements study, and G-DDP-05 here.

**Verdict.** Buildable with a named loss: checks and fixes only over facts and repairs the host chooses to type,
no free object editing, no unattended server. The loss is most of what makes the product PitStop.

### P2 · CommonLook PDF (PD063)

**Anatomy.** An Acrobat Pro plugin for fixing tagged PDF. It shows the tag tree beside the page and highlights
the content of the selected tag. The user retags, reorders, sets attributes and alternative text, and repairs
tables in a table editor that can also linearise layout tables. It has a simple and an advanced editor. It
checks against WCAG 2.0, 2.1 and 2.2, Section 508, PDF/UA and HHS rules, and each failed check leads to the tag to
fix (S131, S133). A free validator runs the same checks without repair (S132, S134). Changes to page content and
first-pass tagging are done in Acrobat itself (S131).

**Needs.**

- Read the structure tree with attributes, the content each tag owns, reading order, and role mapping.
- Hundreds of small edits in a session: move a tag, change its type, set scope, headers, ids, alternative text,
  language. Each must be immediate and undoable.
- Checks tied to tags. A report. Contrast checks need page pixels.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `doc.checker` with `NodeFix::RepairTagTree` fixes (K §2.6, DA §6, D30); `ui.panel` with a `Tree` (UI §3.4); `tool.pointer` reading-order tool; `ui.overlay`; `command` set attribute; `job` report |
| Permissions | `document.read`, `document.propose`; `document.edit` for direct edits; `media.read` for contrast |
| Compute | Kernel |
| Document API | App command per the PdfCraft plan row PD063. The checker example names `common::Structure` (K §2.6) but DA §7 defines no structure operations. L2 |
| UI | Dock panel, overlay band, findings list |
| Saved state and fallback | Repairs are native tags. On a signed file they must not change the signed bytes (PdfCraft plan §6; PS §2 sidecar; D25) |

- **Repair as a fix works for one finding.** D30 and the conformance line "a structural fix applies as one undo
  step and undoes whole" (K §2.6) are right.
- **An editor is not a list of findings.** The product is a direct tag editor. Under `document.propose` every
  move is a reviewed proposal. Under `document.edit` there is no typed structure operation to call. A
  `TagTreeRepair` "names allowed reparenting, ordering or tag changes" (DA §6); attributes such as table scope,
  header ids, actual text and bounding boxes are not named. Gap G-DDP-09.
- **Signed files.** A tag repair changes the file. D25 keeps signed bytes and puts plugin records in a sidecar. A
  repair is not a record, so on a signed PDF it either breaks the signature or cannot be saved. The design should
  say which.

**Verdict.** Buildable with a named loss: checks and single repairs yes, a fluent tag editor no, until G-DDP-09
defines structure operations.

### P3 · Appligent Redax (PD032)

**Anatomy.** The user draws boxes over text or images, tags whole pages, or runs a search that marks every match
of a word list or a pattern such as a social security number, ZIP code or phone number. Each mark can carry an
exemption code. Applying the redaction writes a new file where the marked content is removed from the data, not
covered, and the marks themselves are gone (S135, S136, S138). The current plugin is version 5.8.9 for Acrobat DC
and does not run in Reader. A standalone edition and a server edition exist (S137, S139).

**Needs.**

- Find text by list and pattern with page positions. Mark regions on pages, including image areas.
- Remove content for real: text, image pixels, metadata, hidden data. Verify the output.
- Codes, a log of what was removed and why.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `doc.checker` proposing marks from patterns; `tool.pointer` to draw marks; `asset.preset` and `asset.dictionary` code and pattern lists; `job` log; `ui.panel` review list |
| Permissions | `document.read`, `document.propose`; `files` for the derivative and the log |
| Compute | Kernel pattern matching |
| Document API | `text` family windows with page quads (PdfCraft plan §4 lists "UTF-8 and page quads"); `page` family; native redaction through the host. L2 |
| UI | Host overlays for proposed marks (PdfCraft plan §5), findings list |
| Saved state and fallback | Marks are native. The released file contains no plugin record |

- **The removal is the host's.** K §5 K71 and the PdfCraft plan §4 agree: the plugin proposes targets, the host
  does the full rewrite, verifies it and re-opens the staged output. "No plugin can declare redaction verified."
  That is the correct split and it costs the product nothing users care about.
- **What the plugin adds** is pattern libraries, codes, review and logging. All are ordinary entries.
- **Caveat.** The plan lists mark redaction as "Preview only until native release workflow" and rates PD032
  Partial. The verdict below assumes the native release exists.

**Verdict.** Buildable, on the host's redaction release.

### P4 · Text recognition: Acrobat Recognize Text and ABBYY FineReader PDF (PD099, PD084)

**Anatomy.** The user runs recognition on scanned pages and picks a language. Acrobat Pro offers three output
modes: a searchable image, a searchable image that keeps the original pixels exactly, and editable text and
images, which rebuilds the page as live text (S140, S142). Acrobat Standard lacks the editable mode (S141).
Accuracy falls with poor scans, odd fonts and handwriting (S140). ABBYY's product does the same with its own
engine and adds layout analysis and table recognition; it was not researched in detail here.

**Needs.**

- Page images at scan resolution. A recognition engine for many scripts with a language model.
- Write an invisible text layer aligned to the image, or rebuild the page with fonts.
- Batch over long documents. Mark low-confidence words for review.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `job` with `batch@1` (K §5 K75); `asset.model`; `command` apply; `doc.checker` for low-confidence spans; `ui.panel` review |
| Permissions | `media.read` for page rasters; `document.propose` for the text layer; `document.edit` for explicit edits (PdfCraft plan row PD099) |
| Compute | `inference@1` through `infer(model, tensors)` (CP §9). No recognition service in the list |
| Document API | The plan describes "a proposed aligned text layer using page hashes, recognized spans" (PdfCraft plan §4). L2 |
| UI | Job progress, review panel |
| Saved state and fallback | The text layer is native |

- **The engine.** K §5 marks K75 "Covered" by `job` + `inference@1` + `asset.model`. CP §9 accepts static f32
  tensors to rank 4 and eleven operations: no recurrent or attention layers, no softmax, no gather. Current text
  recognisers need those. A small convolution-only recogniser may be possible; no source confirms usable accuracy.
- **The host already has one.** PdfCraft has an `ocr` crate and a separate worker (PdfCraft plan §1). It is not
  offered as a host service in CP §9. Gap G-DDP-07.
- **`inference@1` is not offered by PD.** K §3.2 lists EC, FC, PC, LC and WC.

**Verdict.** Blocked as a third-party recognition engine. With a host `recognize` service the remaining plugin
work (profiles, review, batch) is Buildable.

### P5 · Measurement and takeoff (Acrobat Measure tools; not in the inventory)

**Anatomy.** Acrobat's Measure tool has distance, perimeter and area modes. The user first sets a scale ratio and
precision, then clicks points that snap to page content. Each measurement stays on the page as a markup, and the
set can be exported to a spreadsheet (S143, S144). One report says the export gives wrong values when the PDF
carries its own scale (S145). No dedicated takeoff plug-in for Acrobat was found. Takeoff products are standalone
or Excel add-ins; one calibrates scale per sheet and writes each quantity straight into a cell (S146).

**Needs.**

- A pointer tool that snaps to ends, midpoints and intersections of the drawing on the page.
- A scale per page or per viewport, including scales stored in the file.
- Live measurement objects with handles, labels and totals. Counts by symbol.
- Export of quantities. Markups other PDF tools can read.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `tool.pointer` measure and count (K §2.9; PdfCraft hosts it); `element.object` measurement with grips, snap points and anchored geometry (K §2.12; PD hosts it for stamps); `ui.panel` quantity table; `command` set scale; `io.exporter` or `job` for CSV |
| Permissions | `document.read`, `document.edit`, `files` for the export |
| Compute | Session; Kernel for area |
| Document API | `page` and limited `vector` (PdfCraft plan §3). L3 |
| UI | Tool options bar, HUD readout, host-snapped points (UI §5.6) |
| Saved state and fallback | Saved display list with accessible text; scale in the page node's DataBag (PS §10) |

- **Snapping.** `geometry.snap` "remains native" in PdfCraft (plan §2). A tool gets host-snapped points (UI §5.6),
  so snapping works only as far as the host snaps to page content. Not stated. Gap G-DDP-23.
- **File scale.** No page property exposes a scale stored in the PDF.
- **Interchange.** An element is a placement record. In a plain PDF the record needs a native carrier. The plan
  compiles Bates numbers into native stamps (plan §4) but says nothing for other elements. Other readers would not
  see the measurements as measurements.

**Verdict.** Buildable with a named loss: no snap to drawing content unless the host supplies it, and
measurements are not standard markups for other tools.

### P6 · AutoBatch with Action Wizard (PD003, PD097)

**Anatomy.** Action Wizard lets a user record a sequence of Acrobat commands and run it on files or folders, but a
person must start it (S150). AutoBatch adds a menu item that writes a BAT file for a chosen action. Running the
BAT file starts Acrobat, runs the action on the inputs, shows progress and exits. An output path is optional. It
needs Acrobat Pro on Windows (S147, S148). The point is to start PDF processing from a scheduler or another
program.

**Needs.**

- A saved recipe of commands with settings. Folder input and folder output chosen once, used many times.
- Start from a command line or a schedule with no window and no prompt.
- A log per file. Thousands of files in one run.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `job` and `command` with `batch@1` (K §3.2: "no prompts, grants given ahead, headless runner"); `asset.macro` recipes; `ui.page` recipe editor |
| Permissions | `files` folder grants; `document.read`, `document.edit` |
| Compute | Session and job lane |
| Document API | Headless operation and batch receipts (DA §12). App commands. L2 |
| UI | Dialog, job list |
| Saved state and fallback | Recipes as assets. Per-item receipts; resume from checkpoint (K §3.2) |

- **Grants.** Headless jobs "cannot open an unattended picker or turn a command-line string into a grant"
  (PM §6). `batch@1` says "grants given ahead" without saying how a grant is stored, for how long, or how a later
  run names it. `background` triggers stop when the document closes (PM §2). Gap G-DDP-05.
- **Size.** 1,000 entries per folder listing and 100 output files per batch (PM §6). Gap G-DDP-18.

**Verdict.** Buildable with a named loss: batches started by a person, within the file ceilings. The scheduled,
unattended run that the product exists for is lost.

### P7 · Signature workflows: Acrobat certificates, Acrobat Sign, signature pads (PD093, PD092, PD065)

**Anatomy.** In Acrobat a user signs with a digital ID: a file, a smart card or a self-signed certificate
(S153, S154). In Acrobat Sign the sender uploads a document, places fields and requests signatures by mail. A
signer either signs with a cloud signature from a provider or downloads the document and signs in Acrobat with a
local certificate. The download path allows one digital signature field per signer; the cloud path allows up to
ten. Phones can only use cloud signatures (S151, S152). A signature pad plug-in (PD065) captures a handwritten
signature from a device; it was not researched here.

**Needs.**

- Private keys or a link to a signing service. A device for pads and cards.
- Send the document to other people and track status.
- Never change signed bytes afterwards. Show validation state.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `command` prepare fields and start the host flow; `element.field` signature field appearance (PD hosts it); `ui.panel` status; `doc.checker` unsigned required fields |
| Permissions | `document.read`, `document.edit`; `network` and `devices` (unavailable, PM §9) |
| Compute | Session |
| Document API | App commands. L2 |
| UI | Dock panel |
| Saved state and fallback | Placement records for a signed PDF live in a sidecar; the PDF bytes and signature stay unchanged (PS §2, PS §16 acceptance line, D25) |

- **By decision.** Signing is not a kind: "Keys never enter a guest" (K §7). K §5 K76 says "Not covered as plugin
  code, by decision".
- **The edge has no contract.** K §7 says a `command` "may start the host flow and read its result state". No
  operation in DA §8 or the PdfCraft plan defines the request or the state. Gap G-DDP-19.
- **Providers.** A cloud signing provider or a pad vendor has no way in. `devices` is drafted for MIDI and control
  surfaces only (PM §9).
- **Sidecar.** D25 answers the sealed-file case for plugin records and the acceptance relation is concrete.
  PS §14 has no format row for PdfCraft, so where records live in an unsigned PDF is not written down.

**Verdict.** Blocked: by decision for keys, and by network and devices for services and pads.

### P8 · Quite Imposing Plus (PD035)

**Anatomy.** An Acrobat plug-in that imposes the open PDF into a new PDF. Functions are booklets, n-up, step and
repeat, shuffling pages into a custom order, manual imposition, trim and shift, bleed definition and saved
automation sequences (S155, S156). Earlier versions also add page numbers, cover areas with "masking tape" and
place a page from another PDF over a page at any scale (S157). Version 6 came out in October 2025 and is updated
through 2026 (S155, S158, S159). A server edition watches folders.

**Needs.**

- Use existing PDF pages as placed objects on new sheets, with exact boxes.
- Reorder, insert blanks, scale, rotate. Numbering and marks.
- Saved sequences. Preview. A new document as the result.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `io.exporter` with a `page` imposition plan; `command` shuffle, trim and shift, define bleed; `job`; `asset.preset` and `asset.macro` sequences; `ui.page` (PdfCraft plan row PD035: `command`, `job`, `io.exporter`) |
| Permissions | `document.read` for pages; `files` for output (plan row) |
| Compute | Session |
| Document API | `page` family (DA §7.10); app commands for page order and boxes. L2 |
| UI | Export page, dialog |
| Saved state and fallback | Presets. Output is native PDF |

- **Same plan gap as D3.** G-DDP-06. Two apps would use the plan, which is the argument for specifying it once in
  DA §7.10.
- **Result as a document.** The product leaves a new open PDF the user can keep editing. An exporter writes to a
  destination. Opening the result is a host action.

**Verdict.** Buildable with a named loss: export-time imposition only, once the plan has a schema.

## 4 The rest of the inventory

Every row not used in a teardown is classified here. A class verdict is the common case; "Blocked" means the
product as sold. Rows in teardowns: DC006–DC012, DC019, DC025, DC029, DC040, DC041, DC064–DC068, DC073, DC094;
DK001, DK002, DK024, DK036, DK041, DK042, DK064, DK070, DK081, DK082, DK085; PD003, PD032, PD035, PD055, PD063,
PD065, PD084, PD092, PD093, PD097, PD099.

### DesignCraft (81 rows)

| Class | Rows | Kinds and extensions | Verdict | Gaps |
|---|---|---|---|---|
| Data publishing and linked text | DC001, DC002, DC004, DC005, DC013, DC015 | `data.connector`, `element.field`, `job`, `command`; `batch@1` | With loss | G-DDP-02, 04, 13, 14 |
| Networked data, DAM, proofing, print services, online translation | DC014, DC033, DC034, DC090, DC095–DC100 | `asset.source`, `data.connector`, `ui.panel`, `text.completion` | Blocked | G-DDP-01, 11 |
| Imposition | DC016, DC017, DC018, DC020 | `io.exporter` with a `page` plan, `asset.preset` | With loss | G-DDP-06, 17 |
| Output automation and packaging | DC021, DC023, DC042, DC047, DC049, DC050 | `job`, `command`, `asset.preset`; `batch@1`, `workspace@1` | With loss | G-DDP-10, 18 |
| Servers and hot folders | DC022, DC024, DC026 | `job`; `batch@1` | Blocked | G-DDP-05 |
| Copyfit and text utilities | DC027, DC028, DC035, DC059, DC060, DC061, DC080 | `command`, `hook.event`, `ui.status`, `io.exporter` | Buildable | — |
| Equations | DC030 | `element.object`, `element.field`; `baseline@1` | With loss | G-DDP-15 |
| Converters and export formats | DC003, DC031, DC032, DC036–DC039 | `io.importer`, `io.exporter` | With loss (fidelity; scanned PDF needs G-DDP-07) | G-DDP-07 |
| Preflight, links and inspection | DC043–DC046, DC048 | `doc.checker`, `ui.panel`, `job`; `live@1` | With loss | G-DDP-03, 08, 10 |
| Find, change and style tools | DC051, DC052, DC062, DC063, DC078 | `command`, `asset.preset`, `asset.macro`, `ui.panel` | Buildable on app commands | — |
| Font managers | DC053, DC054 | `asset.source` lists only; activation is the host's (K §7) | Blocked as plugins, by decision | — |
| Accessibility | DC055–DC058 | `doc.checker`, `command`, `ui.overlay`; `live@1` | With loss (DC058 needs a model) | G-DDP-10, 11 |
| Cross-references, notes, history, page tools | DC072, DC074, DC075, DC077, DC079 | `element.field`, `command`, `ui.panel`, `hook.event` | With loss | G-DDP-02 |
| Vector and chart generators | DC069, DC070, DC071, DC081, DC083 | `vector.generator`, `element.chart`, `command` | Buildable | G-DDP-12 for elements |
| Table libraries | DC082 | `asset.snippet`, `ui.panel`, `command` | With loss | G-DDP-20 |
| Layout and alignment tools | DC076, DC084–DC088, DC093 | `command`, `tool.pointer`, `geometry.snap`, `ui.panel` | Buildable | — |
| Script runners and event scripting | DC089, DC091, DC092 | `command`, `hook.event`; `scripts@1` not offered | With loss | G-DDP-22 |

### DeckCraft (89 rows)

| Class | Rows | Kinds and extensions | Verdict | Gaps |
|---|---|---|---|---|
| Productivity toolbars and shape tools | DK003, DK004, DK006–DK009, DK011, DK014–DK016, DK021, DK022, DK035, DK065 | `command`, `tool.pointer`, `asset.keymap`, `asset.snippet`; `preview@1` | Buildable (DK065 links: With loss) | G-DDP-04 |
| Inspection and accessibility | DK005, DK012, DK013, DK078 | `doc.checker`, `ui.panel`, `command` | Buildable | — |
| Language and equations | DK010, DK017, DK018, DK019, DK020 | `command`, `element.object`, `text.checker`, `text.completion`; `baseline@1` | DK010 Buildable; DK017 With loss; DK018–DK020 Blocked | G-DDP-01, 11, 15 |
| Brand, template and slide libraries | DK023, DK025–DK034, DK066 | `asset.source`, `asset.template`, `doc.checker`, `ui.panel` | Blocked as central libraries; local packs Buildable | G-DDP-01, 21 |
| Stock media and graphics libraries | DK037–DK040 | `asset.source`, `command` | DK037–DK039 Blocked; DK040 Buildable | G-DDP-01 |
| Chart and diagram types | DK043–DK046, DK054, DK056, DK057, DK060 | `element.chart`, `element.object`, `ui.inspector`; `show@1` | With loss | G-DDP-04 |
| BI and planning connectors | DK048–DK053, DK055, DK058, DK059, DK075, DK076 | `data.connector`, `element.chart`, `ui.panel` | Blocked | G-DDP-01 |
| Local data links and merge | DK047, DK061, DK062, DK063, DK077 | `data.connector`, `element.field`, `element.chart`, `job`; `batch@1` | With loss | G-DDP-02, 04, 13 |
| AI and automated deck building | DK067, DK068, DK069, DK071, DK072 | `command`, `text.completion`, `doc.checker`, `job` | Blocked where a service is needed; DK072 agenda sync Buildable | G-DDP-01, 11 |
| Publishing and workflow connectors | DK073, DK074, DK079, DK080 | `data.connector`, `io.exporter`, `ui.panel` | DK080 local PDF export Buildable; others Blocked | G-DDP-01 |
| Audience response | DK083, DK084, DK086–DK091 | `element.widget`; `show@1`, `shared@1` | Blocked | G-DDP-01, 16 |
| Presenter and show tools | DK092–DK096, DK099, DK100 | `element.widget`, `element.object`, `ui.overlay`, `hook.timer`; `show@1` | DK099, DK100 Buildable; DK094, DK096 With loss; DK092, DK093, DK095 Blocked (display routing is the host's) | G-DDP-16 |
| Recording and video | DK097, DK098 | none; device capture stays private and host-owned (UI §6.3) | Blocked | G-DDP-16 |

### PdfCraft (89 rows)

| Class | Rows | Kinds and extensions | Verdict | Gaps |
|---|---|---|---|---|
| Bookmarks, links, document properties | PD001, PD013, PD014, PD016, PD026, PD027, PD030, PD070 | `command`, `job`; `batch@1` | Buildable | G-DDP-18 for large batches |
| Split, merge and page geometry | PD002, PD004, PD019, PD020, PD021, PD029, PD071, PD096 | `command`, `job`, `io.exporter`; `batch@1` | Buildable | G-DDP-18 |
| Redaction and sanitising | PD005, PD033, PD088, PD089 | `doc.checker`, `tool.pointer`, `job`; removal by the host | Buildable on the host release | — |
| Visual masking | PD015 | — | Blocked by design (a cover is not redaction) | — |
| Forms, data extraction and merge | PD006, PD008, PD010, PD011, PD012, PD022, PD072 | `data.connector`, `job`, `command`, `element.field`; `batch@1` | With loss (sending mail is the host's, K §7) | G-DDP-13, 18 |
| Encryption, security settings, host trust | PD007, PD025, PD075, PD100 | not a kind (K §7) | Blocked by decision | G-DDP-19 |
| Stamps, headers, Bates, ink | PD009, PD017, PD018, PD024, PD034, PD098 | `command`, `element.object`, `job`, `tool.pointer`; `batch@1` | With loss | G-DDP-18 |
| Prepress inspection and editing | PD023, PD028, PD036, PD037, PD039–PD043, PD045, PD047–PD049, PD051–PD054, PD058, PD094, PD095 | `doc.checker`, `command`, `ui.panel`, `tool.pointer`, `hook.check` | With loss; trap editors partial | G-DDP-03, 08 |
| Screening and RIP settings | PD046, PD050 | `asset.preset` only | Blocked (device output is the host's, K §7) | — |
| Imposition | PD038, PD044, PD069, PD085, PD086 | `io.exporter` with a `page` plan | With loss; PD038 Blocked as a server | G-DDP-05, 06 |
| Servers and workflow engines | PD056, PD057, PD061, PD062, PD074 | `job`; `batch@1` | Blocked | G-DDP-05 |
| Standards conversion and validation | PD059, PD060, PD073, PD076, PD083, PD087 | `doc.checker`, `io.exporter`, `job` | With loss | G-DDP-03, 10 |
| Accessibility checking and repair | PD031, PD064, PD077–PD082, PD090, PD091 | `doc.checker`, `ui.panel`, `tool.pointer`, `ui.overlay` | Checkers Buildable; repair tools With loss | G-DDP-09 |
| Object inspection and script user interface kits | PD066, PD067, PD068 | `ui.panel`; scripts stay inert (PdfCraft plan §8) | PD066 With loss; PD067, PD068 Blocked | G-DDP-03 |

## 5 Capability matrix

"Provided" means a contract exists in the cited section. It does not mean built.

| Need | Products | Design |
|---|---|---|
| Inline plugin object on a text baseline that reflows without the plugin | D4, D7, DK017 | Provided: K §2.12 `Measured`, K §3.2 `baseline@1`, PS §4 |
| Recomputing field with saved styled text | D1, D2, K7 | Provided: K §2.12 `element.field`, PS §4. The field is atomic (DA §7.5) |
| Editable native text tagged with a durable key | D1, D2, D10, K7, DC004, DC005, DC072 | G-DDP-02 |
| Refreshable table from a picked file | D1, D2, K1, K7 | Provided: K §2.6 `data.connector` |
| Database, web and tenant data sources | D1, D2, K3, DK048–DK059 | Closed: `native`, `network` (PM §9; K §5 K73, K78). G-DDP-01 |
| Write changed values back to the source | D1 | G-DDP-14 |
| Link to another file or document that refreshes later | K1, K7, DC004, DK061 | G-DDP-04 |
| Chart with editable data, stable series, label overrides, last-good data | K1, DK043–DK046 | Provided: K §2.12 `element.chart`, PS §4, D20 |
| Grips, hit regions and snap points on an element | K1, K6, P5 | Provided: K §2.12 `Rendition` |
| Element geometry tied to other nodes, re-evaluated after layout | K6, P5 | Provided: K §2.12 `anchored` |
| Print inks and overprint in an element's plot list | D7, DC083, marks | G-DDP-12 |
| An entry that re-lays out other native nodes inside the user's edit | K1 | `reactor@1` exists (K §3.2) but DK and DC do not offer it |
| Exporter hands a typed plan to the host's writer | D3, P8, DC016–DC018 | Named: K §2.6, D21. Plan type missing: G-DDP-06 |
| Exporter reads the resolved page display list | D3, DC031 | Provided: K §2.6 |
| Per-record composition at export | D2, DC015, PD022 | G-DDP-13 |
| Check or repair the file that was written | D11, DC021, DC023, DC045 | G-DDP-10 |
| Findings with staged fixes the app applies | D8, D11, P1, P2, K3 | Provided: K §2.6, DA §6, D30 |
| Structural fix as one undo step | P2, D11 | Provided for reparent, order and tag change (DA §6). Attributes: G-DDP-09 |
| One fix over thousands of objects | P1, DC044, PD058 | G-DDP-08 |
| Print facts of page objects | P1, D8, PD036–PD054 | G-DDP-03 |
| Live incremental checks | D8, D11, K3, P1 | `live@1` offered by DC, not by DK or PD (K §3.2) |
| Check before export or delivery | D8, D11, P1 | Provided: K §2.11 `hook.check`, PS §4. Advisory only before irreversible actions (D19) |
| Real removal of content | P3, PD005 | Host operation: K §5 K71, PdfCraft plan §4 |
| Text recognition | P4, DC038 | G-DDP-07 |
| Language model for translation or generation | K8, D10, K3, DC095, DK020 | G-DDP-11 |
| Signed file left untouched, plugin records beside it | P7, P2 | Provided for records: PS §2 sidecar, PS §16, D25. Repairs on signed files unstated |
| Start a signing flow and read its result | P7 | G-DDP-19 |
| Private presenter surface and public audience surface | K4, K9 | Provided: UI §6.3, D28, K §3.2 `show@1`. Show slot detail: G-DDP-16 |
| Input from audience devices | K4, K9, DK083–DK091 | G-DDP-01 |
| Pointer tool during a show, ink kept | K9, DK096 | G-DDP-16 |
| Record or capture a show | DK097, DK098, iSpring | Closed: device capture is private and host-owned (UI §6.3). G-DDP-16 |
| Online catalogue search and download | K5, K3, DC099, DK037, DK038 | G-DDP-01 |
| Bundled asset shelf with paging and typed drops | K5, K2, K3 | Provided: K §2.6 `asset.source` |
| Full-window plugin editor | K6, D4 | Provided: UI §8 `workspace`, D35 |
| Page or sheet preview inside a plugin page | D3, P8, P4, compare tools | G-DDP-17 |
| Batch over files with per-item receipts | P6, D6, PD001, PD002 | Provided: K §3.2 `batch@1`, DA §12. Ceilings: G-DDP-18 |
| Unattended, scheduled or watched-folder run | P6, P1, D2, D11, servers | G-DDP-05 |
| Several documents as one scope | D1, D5, D6 | Provided for DC: K §3.2 `workspace@1`. Not offered by DK or PD |
| Table functions | D9 | K §2.4 `table.function`; a formula engine in DesignCraft tables is unstated |
| Row move, delete, sort; formatted cell content | D9, D6, DC082 | G-DDP-20 |
| Scripts a user adds without packaging | D6, DC091, DC092 | G-DDP-22 |
| Math fonts and math metrics | D4, DK017, DC030 | G-DDP-15 |
| Snap to drawing content on a PDF page | P5 | G-DDP-23 |
| Licences, seats and managed install | K1, K3, D12, P1 | G-DDP-21 |
| Replace or intercept save and open | D12 | Not a kind, by decision (K §7) |
| Font activation and font files | DC053, DC054, D8 | Host only, by decision (K §7) |
| Custom shortcuts for many commands | K2 | Provided: `asset.keymap`, `command` (K §2.13, §2.7) |
| Input from pads, cards and tablets | P7, PD009 | `devices` unavailable and scoped to MIDI first (PM §9). G-DDP-19 |

## 6 Ranked gaps

Ranked by products lost, then by how central the loss is. "Owner" is yes when the change alters what users or
authors see, opens network access, or opens native code to third parties.

| Id | Missing capability | What breaks | Smallest change | Chapter | Size | Owner |
|---|---|---|---|---|---|---|
| G-DDP-01 | A network grant that lasts for a session: read-only catalogue queries, and a show stream with a visible indicator and Stop. Today every request needs a reviewed one-use action and nothing may send unattended (PM §9), and `network` is closed in every core offer | D10, D12, K3, K4, K5, K8, K9, K6 refresh, P7; about 60 inventory rows (all audience response, BI, DAM, brand library, stock and proofing rows) | Add two connector operation classes to the broker draft: `query` (read-only, typed, rate-limited, approved per session) and `show-session` (bounded stream for one show visit). Keep per-action review for writes | PM §9 | Large | Yes |
| G-DDP-02 | A durable tagged range in native text: owner entry, key and small value on a range that stays editable, keeps styles and survives edits, splits and copies. The DataBag is node-only (PS §10), anchors expire (DA §7.5), fields are atomic | D1, D2, D10, K7; DC001, DC002, DC004, DC005, DC013, DC072, DC075, DK061, DK063 | Add `text::Edit::tag(range, key, value)` and `text::Read::tags(range)` with host rules for split, join, copy and delete; store with the story | DA §7.5, PS §10 | Medium | Yes (visible markers) |
| G-DDP-03 | Typed print facts for page objects and a closed list of native repairs: ink and colour space, overprint, transparency, font embedding, image resolution and compression, stroke width, layers, output intent, metadata | P1, D8; DC043–DC046, PD023, PD028, PD036–PD054, PD058–PD060, PD083, PD087 | A `print` operation group in the `page` family: paged `objects(page, filter)` returning facts, and `ProposableFamilyStep` variants for convert colour, embed font, set box, flatten, remove | DA §7.10, §6 | Large | No |
| G-DDP-04 | A stored link to a range in another document or file that the host can re-read later. K §2.12 says "through a `transfer` link"; DA §11 transfer is single-use | K1, K7; DC004, DC005, DK043–DK047, DK061, DK063, DK065, DK077 | A host-owned linked-source record: source identity, range name, last digest; the host re-reads on Refresh under a grant the user gave once per document, and the entry sees only the snapshot | DA §11, K §2.6, PM §6 | Medium | Yes |
| G-DDP-05 | A stored, reviewable grant for unattended runs: recipe, entry digest, input and output folders, expiry. PM §6 forbids command-line strings as grants; `background` stops at document close | P6, P1 server, D2, D11; DC022, DC024, DC026, PD038, PD056, PD057, PD061, PD062, PD074 | A host "batch recipe" approved once in trusted UI; the headless runner accepts a recipe id only and logs receipts | PM §6, DA §12, K §3.2 | Medium | Yes |
| G-DDP-06 | The imposition plan type. Named in K §2.6 and D21, absent from DA §7.10 | D3, P8; DC016–DC018, DC020, PD038, PD044, PD069, PD085, PD086 | Define `page::Imposition`: sheets, sides, cells with page reference, transform, clip, blanks, repeats, creep and a closed mark list | DA §7.10 | Medium | No |
| G-DDP-07 | Text recognition as a host service. PdfCraft has the engine (plan §1); CP §9 does not offer it; `inference@1` cannot run one | P4; DC037, DC038, PD005 on scans, accessibility on scans | `recognize(image, languages)` in CP §9 returning spans with quads and confidence, served by the app's own worker | CP §9 | Medium | No |
| G-DDP-08 | A fix that applies one typed step to every object matching a rule. Limit is 32 edits per fix (DA §6) | P1; DC044, DC046, PD036, PD039–PD045, PD058 | A selector form of `ProposableFamilyStep`: rule id, revision and step; the host expands it and reviews count and samples | DA §6 | Small | No |
| G-DDP-09 | Structure-tree operations and attributes: read the tree, edit tags directly under `document.edit`, set scope, headers, ids, actual text, bounding box, role map | P2, D11; PD031, PD077–PD082, PD091, DC055–DC057 | Add a `structure` operation group to DA §7 and attribute changes to `TagTreeRepair` | DA §6, §7 | Medium | No |
| G-DDP-10 | Reading the staged output for checks. Open as K "Spine change requests" 6 | D11; DC021, DC023, DC045, PD059 | Pass the staged file as a read-only byte source to `hook.check` at the delivery moment | K §2.6, §2.11 | Small | No |
| G-DDP-11 | Local language models. CP §9 allows eleven operations on static f32 tensors | K8, D10, K3; DC058, DC095, DK019, DK020, DK067–DK071 | Either a host text-generation service, or state plainly that these products are out of scope | CP §9 | Large | Yes |
| G-DDP-12 | Print paint in plot lists: tagged CMYK, spot ink and overprint. UI §4.2 `Ink` is RGB only | D7 element route; DC069, DC070, DC083, charts and marks in DesignCraft | Let a plot-list `Ink` carry the tagged colour value of K §2.1 and an overprint flag | UI §4.2, K §2.12 | Small | No |
| G-DDP-13 | Per-record composition at export | D2; DC001, DC013, DC015, DK062, PD006, PD022 | A host merge driver that lays out each record in a private draft and calls the exporter once per record with a record key | K §2.6, DA §12 | Medium | No |
| G-DDP-14 | Connector write-back | D1; DC002 | Optional `push(source, changes)` that stages bytes for a reviewed file publication | K §2.6 | Small | No |
| G-DDP-15 | Math metrics and fonts. Fonts in packages refused (K "Open" 1); `shape` returns no math data | D4; DC030, DK017 | A `math_metrics(font)` service, and fonts as package resources usable only by the entry's own `shape` calls | CP §9, K §2.13 | Medium | Yes |
| G-DDP-16 | Show mode: the show-scoped slot and visit identity (asked by the DeckCraft plan), a pointer tool during a show, and any capture path | K4, K9; DK092–DK098 | Define the show slot pair in UI §6; offer `tool.pointer` in the private show slot | UI §6.3, K §2.9 | Medium | Yes |
| G-DDP-17 | A host widget that shows document pages or an unexecuted plan | D3, P8, P4; compare and tagging previews | `PageViewer` host widget with an overlay band; `Preview` accepts a plan | UI §3.5 | Medium | No |
| G-DDP-18 | Batch ceilings: 100 output files, 1,000 listed entries (PM §6) | P6, D8; PD002, PD018, PD098, DC042, DC047 | Per-recipe ceilings shown in the review, with chunked receipts | PM §6 | Small | Yes (data caps) |
| G-DDP-19 | A typed request to start signing and read the result; no provider path | P7; PD065, PD075 | An app command `sign.request(field)` returning a status value. Providers stay closed | K §7, DA §8 | Small | Yes for providers |
| G-DDP-20 | Table edits: move, delete, sort rows; cell content with formatting | D9, D6; DC082, DK046 | Add `move_rows`, `delete_rows` and `sort` to DA §7.6 | DA §7.6 | Small | No |
| G-DDP-21 | Licences and managed deployment | K1, K3, D12, P1 | A host licence check over a signed licence file, and an administrator install manifest | PM §10 | Medium | Yes |
| G-DDP-22 | User scripts in DesignCraft | D6; DC089, DC091, DC092 | DesignCraft offers `scripts@1` on `command` | K §3.2, DesignCraft plan §2 | Small | Yes |
| G-DDP-23 | Snap to page content and file scale in PdfCraft | P5 | PdfCraft's host snapping covers page vector content; expose a page scale property | PdfCraft plan §2 | Small | No |

### Wrong or contradictory in the design

1. `needs/README.md`, the brief: it points to "requirements.md Part 5 (the 40 hardest plugins)". The hardest
   plugins are Part 4. Part 5 is "Capabilities beyond the reference apps".
2. `kinds.md` §5 K75 marks OCR "Covered" through `inference@1`. `compute.md` §9 cannot run a recogniser and offers
   no recognition service. `kinds.md` §3.2 does not list PdfCraft as a host of `inference@1`.
3. `apps/designcraft.md` §8 row DC095 and `apps/deckcraft.md` §8 rows DK020 and DK069 rely on a local model for
   translation or generation. `compute.md` §9 excludes such models.
4. `kinds.md` §2.12 `element.chart` refreshes "across apps through a `transfer` link". `document-api.md` §11 defines
   transfer as one immutable value consumed once. `apps/deckcraft.md` §6 requires fresh consent after reopen.
5. `kinds.md` §2.6 uses `FamilyPlan<'_, page::Imposition>`. `document-api.md` §7.10 has no such type.
6. `kinds.md` §4 product 35 previews imposition with `Preview`. `ui.md` §3.5 defines `Preview` as the render of a
   placement, an entry output or the stack.
7. `apps/designcraft.md` §8 row DC006 promises "reviewed local write-back" and "keyed editable placeholders".
   `kinds.md` §2.6 `data.connector` has no write operation, and `document-api.md` §7.5 makes fields atomic.
8. `kinds.md` §7 says a `command` may start the signing flow and read its result. No chapter defines the operation.
9. `kinds.md` §2.6 `doc.checker` uses `common::Structure` in its example. `document-api.md` §7 lists twelve
   families and no structure operations.
10. `ui.md` §6.2 gives planned apps the slots D, I, M, C, Q, P and V. `apps/deckcraft.md` §2 binds commands to a
    ribbon and a status item, and `apps/pdfcraft.md` §2 hosts `tool.pointer` and `io.exporter`, which need the
    toolbar, tool palette, status and export page slots.
11. `persistence.md` §14 has no format row for DeckCraft or PdfCraft, although D25 and `persistence.md` §2 rest
    the signed-PDF case on a sidecar. Where records live in an unsigned PDF is not written down.

## 7 Author experience

**EasyCatalog (65bit).** Easy: the panel, file sources, the update diff, pagination as a job. The paging table and
the connector contract cover what the panel needs. Awkward: every linked value becomes an atomic
field, so the vendor must explain to catalogue designers why they can no longer click into a price and restyle
half of it. They would refuse to ship without tagged ranges (G-DDP-02), database sources and write-back. Their
customers run ODBC and PIM feeds; a file-only build is a demo.

**think-cell.** Easy: the chart contract. Stable series, label overrides and last-good data are things they
built by hand, and getting them from the host is a real gain. The saved drawing is at least as good as
their plain-shapes fallback. Awkward: 16 ms render with label placement solved inside it, no reactor in DeckCraft
for their text-box layout, a datasheet they must build from the host table widget. They would refuse to ship
without a workbook link that refreshes by itself (G-DDP-04) and without licence management for large firms
(G-DDP-21). The link is half the product.

**Enfocus PitStop Pro.** Easy: profiles as assets, the shared findings list, the pre-export check, reports. Awkward
to the point of pointless: they own a PDF object model and an editor for it, and here they receive a projection
somebody else chose and a closed list of repairs somebody else wrote. Every new check waits for a host release.
They would refuse without a complete facts projection (G-DDP-03), bulk fixes (G-DDP-08) and a server story
(G-DDP-05). Realistically they would ask for native code and be told no. This vendor is the hardest to win.

**WoodWing Studio.** Easy: panels, badges, placing assets. Everything else is closed: no connection, no control
over save, no story locks, no administrator install. There is nothing to port. A vendor of this class would wait
for a host-owned workflow integration and build against that.

**MathTools (movemen).** Easy: the inline element with a measured fallback is exactly their object model, and the
document surviving without the plug-in removes their biggest support burden. Import and export are ordinary
entries. Awkward: outline glyphs, no math table from `shape`, no breakable inline math, and no font matching with
body text. They would ship with those losses for a first version and push hard on G-DDP-15. With built-in math in
InDesign 2025, their test is whether an element can match host-native quality; without math metrics it cannot.

## 8 What we should build first to prove this ecosystem

1. **Catalogue merge in DesignCraft** (EasyCatalog class, file source). `data.connector`, `element.field`, an
   update command, a pagination job. It proves fields in flowing text with measured fallback, refresh with a diff,
   and it forces G-DDP-02 to be designed against a real case.
2. **Linked waterfall chart in DeckCraft** (think-cell class). `element.chart` bound to a table with label edits,
   a broken source, and a deck opened without the plugin. It proves D20 for charts and exposes G-DDP-04.
3. **Booklet imposition exporter** for DesignCraft and PdfCraft. One entry, two hosts, one plan type. It proves
   D21 and cannot start until G-DDP-06 is written, which is the point.
4. **PDF accessibility checker with tag-tree repair in PdfCraft** (CommonLook class), run on a plain file and on
   a signed one carried with a sidecar. It proves D30 and D25 together and shows where G-DDP-09 bites.
5. **Presenter-run poll in DeckCraft** (the local part of Mentimeter). `element.widget` with `show@1` and two
   mounts. It proves D28 with a private-note canary and needs no network.

## 9 Sources

All sources were read on 12 December 2026, through search-result summaries of the pages. No page was fetched in
full. Each line lists one product's sources as id and URL.

- **EasyCatalog.** S1 https://www.65bit.com/docs/easycatalog-documentation/easycatalog/ · S2 https://www.65bit.com/docs/easycatalog-documentation/easycatalog-faqs/ · S3 https://cunka.com/easycatalog/Fields.html · S4 http://www.naolis.com/easycatalog/ODBC-User-Guide.pdf · S5 https://mmpb4.wordpress.com/wp-content/uploads/2009/11/easycatalog-manual.pdf · S6 https://www.creativefolks.com.au/easycatalog · S7 https://creativepro.com/65bit-software-releases-new-easycatalog-module/ · S8 https://community.inriver.com/hc/en-us/articles/4417460658834 · S9 https://easycatalog.impressed.de/wp-content/uploads/2018/10/Release-Notes-14.0.0.pdf
- **InDesign plug-in lists.** S10 https://speckyboy.com/?p=112828 · S11 https://redokun.com/blog/indesign-plugins · S12 https://designshack.net/articles/software/indesign-plugins · S13 https://www.creativebloq.com/indesign/plugins-5132567 · S14 https://creativepro.com/indesign-mvps-most-valuable-plug-ins/ · S15 https://www.progressiverobot.com/?p=62660
- **MathTools and InDesign math.** S16 https://help.typefi.com/hc/en-us/articles/360001905295-MathML-equations-and-Typefi · S17 https://creativepro.com/inreview-mathml-kit/ · S18 https://helpx.adobe.com/mena_en/indesign/using/math-expressions.html · S19 https://creativepro.com/a-formula-for-success-indesign-mathml/ · S20 https://groups.google.com/g/indesign-talk/c/6VUEugVDoSA
- **MadeToTag.** S21 https://pdfa.org/product/axaio-madetotag/ · S22 https://pdfa.org/axaios-madetotag-for-adobe-indesign-with-revised-table-feature/ · S23 https://pdfa.org/axaio-launches-madetotag-automate-pdfua-export-automated-scalable/ · S24 https://pdfa.org/product/axaio-madetotag-automate-for-indesign-server/
- **IndexMatic.** S25 https://creativepro.com/?p=14389497 · S26 https://community.adobe.com/questions-671/ann-indexmatic3-for-indesign-2023-and-cs6-cs5-cs4-880555 · S27 https://creativepro.com/alternatives-indesign-indexing.php
- **Redokun.** S28 https://help.redokun.com/article/8-how-to-translate-indesign-file · S29 https://redokun.com/how-to-translate-indesign-file · S30 https://redokun.com/help/indesign-translation-with-xliff · S31 https://redokun.com/indesign-translation-plugin
- **WoodWing.** S32 https://helpcenter.woodwing.com/hc/articles/360041448831 · S33 https://helpcenter.woodwing.com/hc/en-us/articles/360035844491
- **Kahrel scripts.** S34 https://creativepro.com/files/kahrel/indesignscripts.html · S35 https://creativepro.com/?p=14432543 · S36 https://creativepro.com/?p=14432567 · S37 https://creativepro.com/peter-kahrels-script-repository-comes-to-creativepro/ · S38 https://bookmachine.org/2020/02/24/a-typesetting-goldmine-peter-kahrels-online-repository-of-free-scripts/ · S39 https://www.typefi.com/typesetting-treasure-trove/ · S40 https://creativepro.com/files/kahrel/indesign/tablesort.html
- **BarcodeMaker.** S41 https://creativepro.com/teacup-software-announces-the-release-of-barcodemaker/ · S42 https://creativepro.com/pr-teacup-releases-barcodemaker-2d-for-indesign/ · S43 https://creativepro.com/barcodes-in-adobe-indesign/ · S44 https://community.adobe.com/t5/indesign-discussions/which-barcode-plugin-to-choose/m-p/14526648
- **InDesign imposition.** S45 https://creativepro.com/alap-releases-imposer-pro-1-1-3-update-for-adobe-indesign/ · S46 https://mac.softpedia.com/get/DTP-Prepress/IDRepeater.shtml · S47 https://community.adobe.com/questions-671/indesign-with-imposition-plugin-836057 · S48 https://creativepro.com/?p=613
- **InPreflight Pro.** S49 https://creativepro.com/inreview-inpreflight-pro-3 · S50 https://creativepro.com/new-preflight-tools-adobe-indesign/ · S51 https://creativepro.com/zevrix-updates-inpreflight-pro-indesign · S52 https://www.iclarified.com/14786/zevrix-updates-inpreflight-pro
- **Table tools.** S53 https://creativepro.com/create-spreadsheets-inside-indesign-cs4-cs5/ · S54 https://creativepro.com/new-indesign-plug-promises-more-dynamic-tables/ · S55 https://community.adobe.com/questions-671/formulas-needed-for-indesign-tables-888365
- **XMPie uCreate Print.** S56 https://www.xmpie.com/products/creative-tools/ucreate-print/ · S57 https://help.xmpie.com/KBA/0049/0049_XMPie_Scripting_Plugin.htm · S58 https://help.xmpie.com/uPlan/Latest/Help/en/Work_with_ADORs/Working_with_ADOR_Objects.htm · S59 https://help.xmpie.com/KBA/0005/0005_Best_Practices_for_Variable_Data_Print_Design.htm
- **CI HUB Connector.** S60 https://ci-hub.com/applications/adobe-indesign · S61 https://creativepro.com/inreview-ci-hub-connector/ · S62 https://docs.acquia.com/acquia-dam/how-do-i-use-ci-hub-connector-adobe-and-office-365
- **Connect Fonts.** S63 https://help.extensis.com/hc/en-us/articles/12133795454619 · S64 https://help.extensis.com/hc/en-us/articles/12133832754203
- **WordsFlow and DocsFlow.** S65 https://blog.adobe.com/en/publish/2020/12/08/indesign-editorial-production-magic-with-wordsflow · S66 https://creativepro.com/inreview-wordsflow-3/ · S67 https://creativepro.com/inreview-docsflow-3/
- **Multi-Find/Change.** S68 https://creativepro.com/new-plug-brings-speed-sophistication-indesigns-findchange-functionality/ · S69 https://creativepro.com/multi-find-change-is-now-free/
- **think-cell.** S70 https://www.think-cell.com/en/resources/manual/compatibility · S71 https://www.think-cell.com/en/lp/excel-linking · S72 https://www.think-cell.com/en/product/think-cell-charts · S73 https://www.think-cell.com/en/charts/waterfall-chart · S74 https://www.think-cell.com/en/lp/gantt · S75 https://think-cell.com/en/resources/manual/basicconcepts · S76 https://www.think-cell.com/en/resources/kb/0224
- **PowerPoint add-in lists.** S77 https://www.slidesai.io/blog/best-add-ins-for-powerpoint · S78 https://www.ispringsolutions.com/blog/?p=3723 · S79 https://www.auxi.ai/blog/best-powerpoint-add-ins-to-use-in-2026 · S80 https://deckary.com/blog/best-powerpoint-add-in-strategy-teams · S81 https://plusai.com/blog/best-powerpoint-add-ins/index.md
- **PPT Productivity and BrightSlide.** S82 https://pptproductivity.com/powerpoint-addin/refine-easier/configure-ppt-addin · S83 https://www.capterra.com/p/212683/PPT-Productivity/ · S84 https://www.brightcarbon.com/brightslide · S85 https://creativepro.com/brightslide-the-essential-add-in-for-powerpoint/ · S86 https://www.brightcarbon.com/brightslide/brightslide-features-on-windows-and-mac/
- **Templafy.** S87 https://www.templafy.com/home/platform/powerpoint-productivity-tool/ · S88 https://support.templafy.com/hc/en-us/articles/360012575138 · S89 https://support.templafy.com/hc/en-us/articles/38274401602077-About-Templafy-Agent · S90 https://www.templafy.com/slideproof/ · S91 https://www.med.upenn.edu/pmacs/templafy-powerpoint-addon/
- **Mentimeter and Slido.** S92 https://help.mentimeter.com/en/articles/1720503-how-to-use-the-powerpoint-add-in · S93 https://marketplace.microsoft.com/en-us/product/WA104379261 · S94 https://elearning.bmh.manchester.ac.uk/training/mentimeter/using-mentimeter-with-powerpoint/ · S95 https://slido.com/powerpoint · S96 https://community.slido.com/powerpoint-244/how-to-use-slido-for-powerpoint-546 · S97 https://community.slido.com/powerpoint-244/limitations-in-slido-for-powerpoint-563
- **Noun Project.** S98 https://marketplace.microsoft.com/en-us/product/WA104381063 · S99 https://www.thenounproject.com/for-office · S100 https://thepowerpointblog.com/?p=15666
- **Lucidchart and draw.io.** S101 https://www.lucidchart.com/pages/landing/microsoft-office/powerpoint · S102 https://help.lucid.co/hc/en-us/articles/13386651856660 · S103 https://www.drawio.com/docs/integrations/microsoft/powerpoint-diagrams/ · S104 https://www.drawio.com/blog/office-diagrams
- **UpSlide.** S105 https://support.upslide.net/hc/en-us/articles/360015592579-Linking-tables-charts-and-text-from-Excel-to-PowerPoint-Word · S106 https://upslide.net/features/link-excel-powerpoint
- **Plus AI.** S107 https://plusai.com/blog/announcing-plus-ai-for-powerpoint · S108 https://marketplace.microsoft.com/en-us/product/office/WA200007130 · S109 https://plusai.com/plus-ai-for-powerpoint
- **ClassPoint.** S110 https://appsource.microsoft.com/en-us/product/office/WA200009065 · S111 https://www.techlearning.com/learning/classroom-tools/what-is-classpoint-and-how-can-i-use-it-to-teach · S112 https://www.capterra.com/p/209840/ClassPoint/
- **iSpring Suite.** S113 https://ispringsolutions.com/ispring-suite/features · S114 https://en.wikipedia.org/wiki/ISpring_Suite · S115 https://www.ispringsolutions.com/ispring-suite-with-powerpoint
- **MathType.** S116 https://docs.wiris.com/en_US/mathtype-for-microsoft-365/mathtype-add-in-for-microsoft-365 · S117 https://docs.wiris.com/mathtype-for-microsoft-365/get-started-with-mathtype-in-microsoft-powerpoint · S118 https://docs.wiris.com/conversion-and-compatibility/equations-pasted-in-powerpoint-are-recognized-as-images-instead-of-ole-objects · S119 https://en.wikipedia.org/wiki/MathType
- **PitStop Pro.** S120 https://www.enfocus.com/en/pitstop-pro/whats-new · S121 https://www.enfocus.com/en/support/release-notes/pitstop-pro-release-notes · S122 https://cdn.enfocus.com/manuals/ReferenceGuide/PP/24/enUS/pdf/PitStopReference.pdf · S123 https://cdn.enfocus.com/manuals/Extra/Actions/25/pdf/Actions.pdf · S124 https://cdn.enfocus.com/manuals/QuickStartGuide/PP/24.03/enUS/pdf/pitstopqs.pdf · S125 https://printing.org/content/2025/03/27/enfocus-rolls-out-pitstop-25.03-update-featuring-new-color-gamut-comparison-feature--resource-syncing-improvements--and-more · S126 https://www.printing.org/content/2025/08/21/pitstop-25.07-brings-significant-productivity-boosts
- **Acrobat accessibility, redaction lists, Mapsoft.** S127 https://helpx.adobe.com/acrobat/current/create-verify-pdf-accessibility.html · S128 https://helpx.adobe.com/acrobat/current/touch-reading-order-tool-pdfs.html · S129 https://sourceforge.net/software/pdf-redaction/integrates-with-adobe-acrobat/ · S130 https://www.mapsoft.com/pdfsplitter.htm
- **CommonLook PDF.** S131 https://webaim.org/resources/commonlook/ · S132 https://allyant.com/commonlook-accessibility-suite/cl-pdf-validator/ · S133 https://support.allyant.com/support/solutions/articles/156000020009-versions-and-release-notes-commonlook-pdf-desktop-version- · S134 https://pdfa.org/product/commonlook-pdf-validator
- **Redax.** S135 https://appligent.com/redax · S136 https://appligent.com/docs-redax · S137 https://appligent.com/redax-pro · S138 https://creativepro.com/redax-4-5-secure-reliable-redaction-for-pdf · S139 https://pdfa.org/product/redax-enterprise-server/
- **Acrobat text recognition.** S140 https://helpx.adobe.com/acrobat/desktop/create-documents/scan-documents-to-pdfs/recognize-text.html · S141 https://helpx.adobe.com/acrobat/kb/is-ocr-or-text-recognition-available-in-acrobat-std-dc.html · S142 https://guides.lib.ku.edu/ocr/acrobat
- **Measurement and takeoff.** S143 https://www.contractorcounter.com/how-to/measure-in-adobe-acrobat · S144 https://nexley.ai/blog/how-to-measure-pdf-drawings-uk/ · S145 https://acrobat.uservoice.com/forums/590923-acrobat-for-windows-and-mac/suggestions/36626389-export-measurement-markup-to-excel-incorrectly · S146 https://www.vertigraph.com/products/bidscreen-xl
- **AutoBatch and Action Wizard.** S147 https://evermap.com/autobatch.asp · S148 https://www.softpedia.com/get/Office-tools/PDF/AutoBatch-Plug-in-for-Adobe-Acrobat.shtml · S149 https://evermap.com/Autobookmark.asp · S150 https://www.adobe.com/es/products/acrobatpro/pdf-task-automation-action-wizard.html
- **Signatures.** S151 https://helpx.adobe.com/sign/using/digital-signatures.html · S152 https://helpx.adobe.com/sign/web/settings-configuration/digital-signatures/download-sign-with-acrobat.html · S153 https://helpx.adobe.com/acrobat/current/certificate-based-signatures.html · S154 https://helpx.adobe.com/acrobat/current/digital-ids.html
- **Quite Imposing Plus.** S155 https://www.printing.org/content/2025/10/14/quite-software-announces-release-of-quite-imposing-plus-6-and-quite-hot-imposing-6 · S156 https://www.quite.com/docs/qi6/en/qi6_getting_started.pdf · S157 https://www.quite.com/imposing/features.htm · S158 https://www.quite.com/imposing/download.htm · S159 https://www.quite.com/support.htm
- **Bates numbering.** S160 https://helpx.adobe.com/acrobat/desktop/edit-documents/apply-bates-numbering/add-bates.html · S161 https://community.adobe.com/questions-9/bates-numbering-multiple-documents-1625163 · S162 https://helpx.adobe.com/acrobat/desktop/edit-documents/apply-bates-numbering/bates-to-filenames.html
- **callas pdfToolbox.** S163 https://pdfa.org/product/callas-pdftoolbox-desktop · S164 https://pdfa.org/callas-software-releases-pdftoolbox-16/
- **Acrobat Protected Mode.** S165 https://community.adobe.com/announcements-8/sandbox-protected-mode-becoming-mandatory-macos-oct-2026-windows-dec-2026-1642190 · S166 https://helpx.adobe.com/ca/acrobat/kb/protected-mode-troubleshooting.html

## 10 Unverified

- Every product fact comes from a search-result summary. Feature counts, barcode type counts, library sizes and
  prices are vendor claims as summarised and may be out of date.
- Current availability of the DTP Tools products, Imposer Pro, IDImposer, ProWORX Imposition and Imposer11; whether
  InPreflight Pro is still Mac-only; that EasyCatalog is now UXP-based (one third-party source, S8).
- ABBYY FineReader PDF, the Topaz signature pad plug-in, vjoon K4, Macabacus, Evermap AutoRedact and Acrobat
  Compare Files were not researched: searches returned nothing usable or were not run. Statements about them rest
  on the inventory rows and general knowledge.
- No dedicated measurement or takeoff plug-in for Acrobat was found. One may exist.
- Adobe's final signing rules for third-party plug-ins under mandatory Protected Mode. Only a community
  announcement and forum answers were found (S165).
- The searchable-image mode that keeps the original pixels is described by a library guide (S142), not by Adobe.
- That a convolution-only recogniser inside `inference@1` could reach usable accuracy. No source either way.
- Whether DesignCraft tables have a formula engine, whether DesignCraft has app commands for footnotes, endnotes,
  index entries, hyperlinks and style export tags, and whether any app command creates a new document from a job.
  The DesignCraft plan lists 20 candidate commands; the full list of 577 was not read.
- Whether PdfCraft's host snapping reaches page vector content, and whether its native redaction release exists.
  The PdfCraft and DeckCraft plans say their seams are "from study, not verified".
- Whether an element's display list is the canvas display list of UI §4.2. K §2.12 uses the name `DisplayList`
  and defines no separate item table, so this report assumes it is.
- "About 60 inventory rows" for G-DDP-01 is a tally of the section 4 classes marked Blocked for network.
- `sdk.md` was being written during this research. Its §5 ended at the audio kinds when read, so its element and
  provider sections could not be checked against K §2.6 and §2.12.
