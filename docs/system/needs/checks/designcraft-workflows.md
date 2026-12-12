# DesignCraft workflow checks

12 December 2026 · Pass 10 · [DesignCraft](../../apps/designcraft.md) · [SDK](../../sdk.md) · [Document API](../../document-api.md)

The 100 [inventory](../../../redesign/apps/designcraft.tsv) tasks below are proposed checks against the
desktop offer. Keep their names and task descriptions for traceability. The middle column gives required
entries and scope. The last column identifies the host work, missing operations and distinguishing test.
These checks assess recreation requirements. They confer no permission, runtime qualification or claim
about a product's current availability. Count [D1–12](../../apps/designcraft.md#8-reference-plugins) separately.

## Evidence

- DC015. The [data fields guide](https://helpx.adobe.com/indesign/desktop/automation-and-scripting/merge-data/add-and-edit-data-fields.html)
  distinguishes an inserted field from typed lookalike text and limits its merged-document update command
  to parent placeholders. Test arbitrary linked edits separately in DC002 and DC006.
- DC018. The [booklet guide](https://helpx.adobe.com/indesign/desktop/print/print-booklets/booklet-printing-settings.html)
  limits the perfect-bound crossover bleed to half the gap and pads incomplete signatures. A 6 pt gap
  admits 3 pt of crossover, refuses 4 pt. A ten-page job with eight-page signatures needs six blanks.
- DC040. The [links guide](https://zevrix.com/user-guides/inpreflight-3/links/) shows fonts and spot inks
  inside one linked illustration. A page-level font list alone cannot satisfy the check.
- DC041 and DC046. The [book check](https://helpx.adobe.com/indesign/desktop/print/preflight/preflight-book-files.html)
  can pick a shared profile or each chapter's own. The [panel](https://helpx.adobe.com/indesign/desktop/print/preflight/configure-and-use-the-preflight-panel.html)
  also filters pages and layers. An [embedded profile](https://helpx.adobe.com/indesign/desktop/print/preflight/create-and-manage-preflight-profiles.html)
  travels with a document without forcing the next editor to use it. Compare the same chapter twice under
  different active profiles and keep the profile identity in the report.
- DC048. The [links overview](https://helpx.adobe.com/indesign/desktop/add-graphics-and-media/manage-links/links-panel-overview.html)
  establishes placed-file status as a UI requirement. It supplies no file authority.
- DC060. [Automatic reflow](https://helpx.adobe.com/indesign/desktop/add-and-manage-text/add-and-import-text/set-up-smart-text-reflow.html)
  can preserve facing pages and remove an empty page when the emptied frame is its sole object.
- DC093. [Alternate layouts](https://helpx.adobe.com/indesign/desktop/layout-and-grid-tools/apply-layout-adjustments/create-alternate-layouts.html)
  allow linked stories and independent style groups. Check each dependency after changing the original.
- D12, outside the inventory. The [Studio user guide](https://helpcenter.woodwing.com/hc/en-us/articles/360041448831-Components-that-are-added-to-InDesign-by-Studio-for-InDesign)
  describes server-backed files and its own checkout flow under Panels and File menu. A local note
  cannot enforce that reservation.

Those are the manual sections rechecked here. For all other behavior rely only on the scoped findings in the
[earlier product audit](design-deck-pdf.md#2-product-facts-checked) or treat it as an unverified inventory
requirement. The linked catalogue synchronization, barcode and translation manuals from that audit could
not be reopened in this pass. Keep its availability caveats, including DC012, DC016–017, DC019 and DC072–080.
The [inventory method](../../../redesign/apps/designcraft.md#1-sources-and-how-the-rows-were-chosen)
also flags weak references for DC028, DC030, DC035 and DC044. DC053 retains its inventory name.

## How to use the rows

R reads the admitted document, E edits it and P proposes a fix for host review. F needs picked files or
an approved location. M reads admitted media. C reads plain text from the clipboard on a user gesture.
Use the matching [permissions](../../permissions.md) for each entry. Import, export and connector mean
`io.importer`, `io.exporter` and `data.connector` over host-selected streams. Their source or sink covers
only that operation. A connector needs F. Any extra file needs separate access. Checker means `doc.checker`. Panel, page,
status and overlay use the matching UI slots. A panel action invoking a command requires the command's
own grants. Object means `element.object`, macro means `asset.macro` and chain means `chain@1`.
Host denotes a built-in comparison. Closed marks a required refusal even if a narrower task
can run. The earlier inventory's proposed hooks, scripting, helper and grant names carry no authority.

Use the [limits](../../limits.md) for every test. Page projections at 4,096 rows or 1 MiB and handle
leases at 512 rows. Bound inline draft data and steps even for list edits. A long task uses Job units with
fresh inputs at resume. Each book chapter needs its own scope and result. On each edit verify locks,
changed revisions and revocation before publication, one grouped undo for the affected document per run
and disabled reopen with native content or a measured fallback. A failed single draft leaves no edits.
A failed output must preserve the previous publication under all-or-none delivery. Keep already committed
document work and any explicitly requested per-item successes visible with separate receipts. Verify no guest
code on open, no automatic retries of unknown deliveries and no file authority from saved metadata.

Keep the thirteen original network cases DC005, DC010, DC014, DC033–034, DC090 and DC094–100 closed
for every hosted operation, including when the table names only a local substitute. For DC095–096 read
the [model review](model-contract.md#workflow-checks). Local memory lookup cannot translate unseen text.
Review author and location fields under the relevant sensitive scopes. A file import confers no reviewer role.

Use [the keyed refresh and row checks](design-contract.md#designcraft-products) for shared evidence.
The offer can move an intact document row and propose a field update. A task requiring table
construction, rich cell replacement or an additional layout property still needs that binding.

## Data and templates

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| DC001 InData (Em Software) · Build catalogue and directory pages by flowing structured records through a text template with a small rules language | connector, Job REF | Parse a picked table, bind stable field and style keys and expand bounded rules into a detached threaded story. Duplicate row keys or failure on the last page must preserve the prior catalogue. |
| DC002 InCatalog (Em Software) · Keep prices and copy in a layout linked to a spreadsheet or database and refresh them in place | connector, command REF | Use `tx.link_range` on each price and review a three-way refresh after moving its paragraph. A coincidental identical price elsewhere cannot inherit the link. Refuse database access. |
| DC003 Xtags (Em Software) · Import and export tagged text with style tags into and out of stories | import, export, command RE | Resolve tagged runs against scoped style definitions. Require a typed create-style edit for absent names. Round-trip a renamed style and reject ambiguous names before replacing the story. |
| DC004 WordsFlow (Em Software) · Keep stories live-linked to word processor source files and update them when the source changes | import, command REF | Map external paragraphs to editable ranges. Compare both edited stories after the picked file changes. Keep a conflicted paragraph and show its source revision. No implicit watch from a saved path. |
| DC005 DocsFlow (Em Software) · Live-link online shared documents into stories (stress case for network refusal) | Closed, import F | Refuse live synchronization before contacting a service. An imported snapshot from a selected file remains local after reopen. Display no shared editing status. |
| DC006 EasyCatalog (65bit Software) · Work in a spreadsheet-style data panel and drag linked fields and records onto pages with two-way updates | panel, connector, command, export REF | Transfer a selected row and field key from grid to frame with a checked drop or explicit place action. Reject a reordered stale drop. Reconcile two diverging instances before writing a separate output file. |
| DC007 EasyCatalog Pagination Module (65bit) · Paginate thousands of records into templates across new pages with flow rules | Job RE | Require private template copies, paged composition and a final adoption step. Stop after the second overset frame. No visible partial edition, duplicate pages on resume or undo per record. |
| DC008 EasyCatalog Relational Module (65bit) · Join several data sources into one hierarchy before layout | Job F | Join separately picked sources within the admitted memory budget. Reject a duplicate parent key and report an orphan child before handing the hierarchy to layout. Never infer a third grant. |
| DC009 EasyCatalog Scripting Module (65bit) · Drive the data panel from scripts | Closed, command E | Expose typed recipe parameters for approved actions. Reject nested script dispatch and a recipe acting with the panel's grants. Test the same command from Quick Apply. |
| DC010 EasyCatalog Enterprise Data Provider (65bit) · Pull product data from PIM and DAM systems (stress case) | Closed, connector F | Refuse a PIM or DAM session. Load an exported local snapshot only. A remote asset identifier cannot open an image or renew its own authorization. |
| DC011 DataLinker (Teacup Software) · Connect a document to a flat file, fill tables and image frames, refresh when data changes | connector, command REF | Map record keys to table cells and graphic frames. Require independent image access and native relink. An inaccessible image leaves the previous values and links together. |
| DC012 BarcodeMaker 2D (Teacup Software) · Generate 2D barcodes as vector art, including one per merged record | Job RE | Generate validated paths by row in a detached layout. Require a native path insertion per placement. Compare distinct inputs and printed modules. A missing record cannot repeat the previous symbol. |
| DC013 Rxindi · Generate repeated documents from spreadsheet, CSV, XML or JSON with template expressions in text | connector, Job REF | Bind typed fields and bounded expression results to duplicate pages. Require explicit destination and loss report. Reject an expression cycle before any document becomes active. |
| DC014 Salesforce Connector for InDesign · Pull CRM records into data sets for the built-in merge (stress case) | Closed, connector F | Deny account lookup and live CRM pulls. Accept only a picked export with unique IDs. A record URL remains data even during merge. |
| DC015 Data Merge (InDesign built-in) · Make form letters, labels and catalogues from CSV with image path fields | Host | Compare the native template, preview and merged copy. A typed lookalike field stays literal. An image path outside the granted inputs is missing. Keep parent update distinct from a fresh merge. |

## Imposition and export

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| DC016 ProWORX Imposition (Mark Andy) · Step-and-repeat labels and packaging on a sheet with die lines and per-cell merged data | export | Return a sheet plan over precomposed record pages. Verify each cell’s key, clipping and named die ink. A generic mark cannot stand in for a printable die layer. Require native plate support. |
| DC017 Imposer11 (Sterling Computing) · Build a printer-spread document for booklets, newsletters and label sheets | export | Impose ordered pages into printer spreads with an explicit final blank. Compare front and back after flipping. Editable output still needs a new-document builder with placed source pages. |
| DC018 Print Booklet (InDesign built-in) · Impose saddle-stitch, perfect-bound and consecutive printer spreads at print time | Host | Compare native saddle and consecutive orders with the proposed perfect-bound plan. Check the gap and signature fixtures above. Device selection and printing stay with the host. |
| DC019 IDImposer · Create a new document laid out N-up or in booklet order from the open one | export | Rotate one repeated page in an N-up plan. Verify source boxes and unchanged original. A PDF output cannot satisfy editable sheet creation without an additional native document route. |
| DC020 Quite Imposing Plus (Quite Software) · Impose exported PDFs into booklets and complex sheets inside a PDF viewer | export chain | Feed only the preceding staged PDF to a declared filter. Verify actual page rotation and crop before imposing the sheet. A separate viewer operation belongs in PdfCraft. |
| DC021 Output Factory (Zevrix) · Batch print and export many documents and books, split pages, version by layers, name files from tokens | Job, export RF | Freeze each selected chapter and layer combination. Require per-version display lists and safe evaluated names. Colliding names must fail before replacing any previous output. Physical print stays native. |
| DC022 Output Factory Server (Zevrix) · Watch a hot folder and export arriving documents unattended | Closed | A saved folder cannot start a process when the editor exits. Close it with one queued arrival and verify that no service or background delivery survives. |
| DC023 MadeToPrint (axaio) · Run standard print and export jobs in one click with job definitions and naming tokens | preset, hook.check, export RF | Revalidate a saved output recipe, naming rules and preflight against each document. An unavailable mandatory rule blocks the sink. A stored preset cannot authorize a destination. |
| DC024 MadeToPrint Auto (axaio) · Process documents dropped into hot folders with predefined jobs | Closed | Put a document into an approved folder after the initiating run finishes. Neither the job definition nor the remaining location can start a new unattended job. |
| DC025 MadeToTag (axaio) · Prepare tags and reading order and export accessible tagged PDF | checker, overlay, export RP | Review native structure order, heading roles and table associations. Reopen the output to inspect an anchored caption. A canvas label or bag alone must fail the tag check. |

## Composition and interchange

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| DC026 Typefi Designer plug-in (Typefi) · Tag frames and elements so XML or word processor content composes into templates by rules | import, command RE | Map selected XML roles onto stable frames, then compose locally. Duplicate role destinations or an unresolved inline asset block adoption. No server composition or raw XML command. |
| DC027 Typefitter (Typefi) · Copyfit overset text, short last lines, widows, orphans and unbalanced columns | Job, panel RE | Require detached trial layout including line widths, column fill and overset. Compare two style candidates on identical fonts. Reject the winning draft when a wrap obstacle changes. |
| DC028 AutoFit (Typefi) · Reach frame auto-size settings from a compact panel | panel, command RE | Expose a typed autosize patch on selected frames and preserve mixed values for untouched controls. Reflow after changing one inset. A locked frame prevents the grouped change. |
| DC029 MathTools (Movemen, sold by Typefi) · Write equations as editable native text with MathML import and export | import, object, command E | Keep editable equation input beside a measured fallback. Compare the baseline after font loss. Require extra native math and line-breaking support before promising editable text or lossless interchange. |
| DC030 MathMagic Pro for InDesign · Edit equations in a companion editor and place them as graphics | Closed, import, command EF | Deny guest launch of a companion process. Place a separately chosen graphic and update through an authorized relink. A stale external path must leave the last rendition visible. |
| DC031 in5 (Ajar Productions) · Export layouts and interactivity as HTML5 packages | export R | Project authored interactions and assets into a staged folder. Flag an unsupported action and reject an unresolved asset before delivery. Exported content never runs inside the host. |
| DC032 PressTo5 · Convert layouts to HTML and CSS keeping tracking, columns and baseline grids | export R | Require line metrics, tracking and column positions. Compare baseline drift with a substituted face and report it. Font resolution confers no font-file or embedding rights. |
| DC033 Simon connector · Send content to an online service that produces EPUB (stress case) | Closed, export R | Refuse upload. Compare reading order and link targets in a locally staged EPUB. A successful export produces no remote job or receipt. |
| DC034 Blurb Books Plugin for InDesign · Set up book templates for a print service and upload the result | template, export R | Check trim, spine and bleed against a selected template before PDF generation. Reject incompatible page counts. No account connection or upload is implied. |
| DC035 TextExporter (Rorohiko) · Export all stories in logical reading order to rich or tagged text | export R | Walk native threads in logical order, excluding unrequested parent and pasteboard items. A split word occurs once and the last overset paragraph is explicitly included or reported. |
| DC036 Q2ID (Markzware) · Open documents from another layout application | import | Require a qualified decoder and typed new-document builder. Preserve shared styles and parent links or report loss. An unsupported version cannot leave a half-open document. |
| DC037 PDF2DTP (Markzware) · Convert PDF pages into editable layout | import | Rebuild selected pages as editable frames and paths. Edit a recovered line under a rotated crop. An image-only fallback must be marked as such and require loss review. |
| DC038 PDF2ID (Recosoft) · Convert PDF, vector art and XPS files to editable documents including accessibility tags | import | Qualify each format separately and map structure to native roles. Reject an orphan table header. Reopen to distinguish an editable tagged table from a picture carrying private metadata. |
| DC039 MIF Filter (DTP Tools) · Import technical publishing documents into the layout model | import | Map style inheritance, tables and anchored frames through the builder. Resolve references after allocating targets. An unknown cross-reference must stay visible in the loss report. |

## Preflight and assets

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| DC040 InPreflight (Zevrix) · Preflight with a graphical results view, batch package and rename linked files | checker, Job RPF | Page through link facts and inspect authorized source bytes for nested fonts and inks. An unavailable file yields unknown coverage. Collect renamed copies separately and never rename the source implicitly. |
| DC041 InPreflight Pro (Zevrix) · Package and preflight many documents automatically with graphic reports | checker, Job RPF | Group selected chapters by source identity and stage a graphic report plus package. Pin effective profiles independently. Equal basenames with different content require separate destinations. A late missing grant prevents delivery. |
| DC042 Package Central (Zevrix) · Offload document packaging to a central machine | Closed | A local packaging run cannot delegate a location to a central machine. With the app closed require no active agent and no transfer of chapter or font bytes. |
| DC043 LinkOptimizer (Zevrix) · Downsample, convert colour and format of placed images and relink to the optimised copies | Job, command REFM | Check each placement's effective resolution and profile, encode to new outputs, then relink against confirmed receipts. A denied relink leaves originals usable and reports any delivered copies separately. |
| DC044 FlightCheck (Markzware) · Preflight native and exported files in a standalone application | checker, Job RPF | Project each selected input through a qualified reader. Refuse unsupported files with an explicit incomplete result. The app offer supplies neither a standalone application nor unrestricted headless access. |
| DC045 PitStop Pro (Enfocus) · Preflight and fix exported print PDFs | export chain, preset | Check the staged bytes and declared profile. Require a qualified PDF transform for each repair and revalidate the result. An unsupported spot conversion must preserve the original output. |
| DC046 Preflight panel (InDesign built-in) · Live check for missing fonts, modified links, overset text and low resolution with profiles | Host, checker RP | Combine native issues with a selected live profile. Change a font while the check runs. Expire stale highlights and keep native overset visible if the plugin times out. |
| DC047 Package (InDesign built-in) · Collect document, fonts and links into a folder with a report | Host | Collect only admitted links and embeddable fonts with a manifest. Require a report for unavailable assets. An extension cannot append unrelated files or bypass a packaging restriction. |
| DC048 Links panel (InDesign built-in) · See missing and modified links, relink, embed and update | Host | Compare an authorized relink, embed and update on two same-named sources. Check content identity and undo. A suggested replacement still needs independent file admission. |
| DC049 Batch update links (Kasyan Servetsky) · Relink all or only missing links across many documents | Job REF | Pin each selected document and image directory, then propose only unique matches. A changed second document must give a distinct conflict result while preserving earlier committed work. |
| DC050 Batch processor (Kasyan Servetsky) · Run another script over every document in folders and subfolders | Closed, Job REF | Traverse only the authorized depth and files for a typed local operation. Calling arbitrary scripts is refused. Stop on a changed input and record any prior completed destinations. |
| DC051 MATE for InDesign · Rename linked files on disk, update links and build search patterns from descriptions | command REF | Review a collision-free rename map. Require host file lifecycle support for in-place renames. Test an existing destination after review. Document undo cannot roll back an independent file publication. |
| DC052 ReplacePro for InDesign · Batch replace text, linked images, colours and fonts across many files from a table | Job REF | Resolve replacement rules against story anchors, swatch identities, fonts and picked images per document. A missing face must reject the affected document without losing the report for completed ones. |
| DC053 Suitcase Fusion auto-activation (Extensis) · Activate fonts a document needs when it opens | Closed, asset.font | Resolve a packaged face only for the session. Open with the package disabled and check that no activation callback runs. System-wide font installation is outside this offer. |
| DC054 FontAgent auto-activation plug-in (Insider Software) · Auto-activate managed fonts for open documents | Closed, asset.source F | Offer local selected faces after a user action. Reject manager-service requests. A matching family name with a different face identity must leave a substitution warning. |

## Accessibility and reflow

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| DC055 Accessibility for InDesign · Check metadata, alt text, export tags and heading order before export and write a report | checker, export RP | Compare admitted metadata, alt text and heading levels against the native structure. An inaccessible image description must produce an incomplete check in the staged report. |
| DC056 iziPDFAccessibility · Generate tag structure and review a visual tag tree and reading order | panel, overlay, command RE | Reorder native structure nodes by stable ID and compare exported reading order. Reject a cycle and ensure the visual order and native history remain unchanged. |
| DC057 TagAlly Check · Run offline accessibility checks in a diagnostic panel | checker, panel RP | Page local findings into Preflight with precise anchors. Reflow during a run must clear stale highlights without turning the previous diagnostics into a pass. |
| DC058 ALT-Text for InDesign · Fill alt text for images and math and write metadata back to linked files | command REF | Review image and equation descriptions as native alt text. Require separate authorized file output for metadata copies. A revoked destination must leave the linked originals intact. No remote generation. |
| DC059 URL Processor · Typeset long URLs with break points and link them | command RE | Keep visible discretionary breaks separate from the intended destination. Require a scoped external-link creation operation beyond the internal target wrapper. No URL may be followed by the guest. |
| DC060 Smart Text Reflow (InDesign built-in) · Add or remove pages as text grows or shrinks in primary frames | Host | Grow and shorten a primary thread across facing pages. Preserve the spread relationship and a page with another item. Observers see final page identities after commit without a second history step. |
| DC061 Text Count (DTP Tools) · Count words and characters and manage overset text | status R | Count a split word once across threaded frames and distinguish visible from overset text. Report character units explicitly. An ungranted story tail must not influence the count. |

## Search, indexing and tables

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| DC062 FindChangeByList (sample script) · Run a list of text, GREP and glyph find-change queries in one pass | command RE | Stage an ordered set of text, pattern and glyph edits against the evolving draft. Require face-aware matching for glyphs. A failed last match validation rolls back all earlier replacements. |
| DC063 FindReplaceSession · Find and replace with regular expressions in a session panel | panel, command RE | Page exact matches, reveal one through native selection and replace its expected bytes. After a concurrent insertion invalidate ambiguous matches instead of acting on a shifted offset. |
| DC064 GREP Query Manager (Peter Kahrel) · Overview, chain and run saved GREP queries and copy them to GREP styles | panel, command RE | Save bounded patterns in the private index and review execution order. A paragraph-style rule still needs its own typed edit. Reject a missing target style before applying a chain. |
| DC065 GREP Editor (Peter Kahrel) · Edit and test GREP expressions with feedback | panel, overlay R | Evaluate a bounded pattern on an admitted range. Show syntax errors without touching the document. Ensure zero-width matches advance only through valid carets and expire stale highlights. |
| DC066 Index from Topics List (Peter Kahrel) · Add index markers to all open documents from a word list with subtopics and patterns | Job REF | Scope the word list and each selected chapter separately. Require typed marker insertion and normalized topic keys. Repeating the same list must not duplicate markers. Skip unapproved documents. |
| DC067 Index Direct from Word List (Peter Kahrel) · Build author, language or citation indexes without host index markers | Job RE | Resolve hits to composed page occurrences and build a native index story. A hit in overset text has no printable folio. Refresh after reflow and exclude the generated story itself. |
| DC068 IndexMatic (Indiscripts) · Build indexes from queries over the text with page references and XML output | Job, export RE | Capture logical matches, composed folios and native destinations in one generation. Compare XML and linked text output after page reorder. Require a separate binding for cross-book links. |
| DC069 Wordalizer (Indiscripts) · Turn a document vocabulary into a word cloud layout | Job RE | Count admitted vocabulary and measure words with pinned faces. Place rotated text frames through native page edits. Reject a substituted face that changes collision bounds after preview. |
| DC070 Claquos (Indiscripts) · Draw editable pie charts from data | command RE | Create native sector paths and labels in a group. Moving a single label after reopening must remain possible. Reject a zero total before inserting any item. |
| DC071 BookBarcode (Indiscripts) · Make EAN-13 and ISBN barcodes as native vector objects | command E | Validate the check digit and generate native bars with fixed module dimensions. Compare printed widths without an installed barcode font. Refuse an invalid number before creating paths. |
| DC072 Cross-References PRO (DTP Tools) · Cross-reference across documents with PDF hyperlinks | Job RE | Resolve only admitted book targets and compare exported link destinations after repagination. Require a persistent cross-document binding. A missing chapter must never fall back to the same local page number. |
| DC073 Active Tables (DTP Tools) · Sort table rows and compute formulas in tables and text | command, table.function RE | Move whole row identities with cell stories and styles. Check a downward move before a stationary row and reject a vertical merge. General live formulas in arbitrary stories still lack a binding. |
| DC074 History (DTP Tools) · Show a history panel of past actions and save document versions | panel, Job RF | Require a filtered history projection to show past labels. Event notifications miss earlier actions. Save a separately authorized version and verify that selecting it cannot rewrite the undo stack. |
| DC075 Annotations (DTP Tools) · Import notes and comments from a reviewed PDF into the document | import, command RE | Map approved annotation rectangles through the source page crop and rotation to native notes. After repagination leave an ambiguous note unresolved. Do not invent an author identity. |

## Layout and automation

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| DC076 Blatner Tools (DTP Tools) · Productivity tool set for layout work | tool.pointer, panel, command RE | Use one alignment action from tool and panel on the same transformed frames. Cancel after capture loss. Verify one history entry on success. The inventory gives no complete tool list. |
| DC077 Page Control (DTP Tools) · Mix page sizes and spread arrangements in one document | panel, command RE | Expose typed page resize and spread membership edits. Swap unlike page sizes and check local origins and page-owned frames. Reject a locked dependent item before applying either change. |
| DC078 Power Styles (DTP Tools) · Create and tidy styles in documents built without consistent styling | command RE | Group equivalent resolved runs while preserving explicit overrides and inheritance. Reject a cyclic style parent and compare mixed formatting after a successful style cleanup. |
| DC079 Layer Comps (DTP Tools) · Save layer visibility combinations for several outputs | panel, command, export REF | Store visibility sets by layer key and stage independent version projections. Renaming a layer preserves identity. Removing it blocks that version without changing live visibility. |
| DC080 URL2hyperlink (DTP Tools) · Turn URLs in text into live hyperlinks | command RE | Detect addresses without including trailing punctuation. Require a validated external destination operation. Repeating the conversion must neither duplicate links nor open any addresses. |
| DC081 Calendar Wizard (Scott Selberg) · Generate monthly and yearly calendars with holidays and styles | connector, command REF | Require native table creation beyond row moves, holiday input and stored style choices. Generate dated cells. Check leap day, a six-week month and duplicate holiday handling before placement. |
| DC082 Visual Table Library for InDesign · Build table looks visually and keep them in a local library | panel, command RE | Require a typed document-table style patch beyond row moves. Keep a versioned table style in the private index and preview against the selected table. Refuse a partial span or missing swatch without changing other selected cells. |
| DC083 Chartas · Make native vector charts from pasted or file data | command RECF | Use either one authorized text paste or a picked file. Bind a native vector group to its local data and regenerate by key. A cancelled paste cannot reuse clipboard bytes from a prior run. |
| DC084 Layout Grid Calculator · Derive margins and gutters from leading and apply them | panel, command RE | Read the effective baseline and derive point-space margins and column gutters. Require document-scoped layout edits. Refuse an infeasible width before changing the page. |
| DC085 Better Grids 2 · Build layout and grid guides with live preview | panel, command RE | Preview checked guide placements in a private draft, then commit on acceptance. Drag a slider, resize the spread and reject the outdated preview. Escape leaves no guides. |
| DC086 Kain's InDesign Layout/Alignment Toolset · Align and size objects and set page margins with overrides per spread | command RE | Transform selected bounds into each spread's space, then align and set local margins. A parent override must stay local. Reject a rotated locked target in the affected group. |
| DC087 SizeLabels (Rorohiko) · Label every frame with its size on a separate layer | command RE | Create a label layer and frames linked to source item identities. Re-run after moving and deleting sources. Update only owned labels and leave a similarly named user layer intact. |
| DC088 MagnetoGuides (Rorohiko) · Make guides that pull objects to them | geometry.snap, tool.pointer RE | Snap to an admitted guide during a captured drag. Test a later guide move. Persistent following requires a native constraint. A post-commit hook cannot join the earlier undo step. |
| DC089 APID ToolAssistant (Rorohiko) · Attach event-driven scripts to page items and documents | Closed, hook.event R and `background` when unattended | Observe a bounded committed change set and coalesce by item key. A saved script on a frame cannot execute. Reject recursion and verify no callback on inert reopen. |
| DC090 JSXGetURL (Rorohiko) · Let scripts fetch URLs (stress case) | Closed | Refuse network access before evaluation. A macro, native helper or pasted URL cannot cause an HTTP request. |
| DC091 Script Runner for InDesign · Run a folder of scripts from a panel | Closed, panel, macro E | Enumerate declared recipes only. Validate arguments and execution scope independently. A script file in a selected folder must not become executable by discovery. |
| DC092 Sample scripts (InDesign built-in) · Run bundled scripts such as AddGuides, CropMarks, ExportAllStories and SplitStory | Host | Test each replacement separately. Cancel guide creation, verify crop mark positions, export threaded stories once and preserve both halves on story split. Retain the migration gate for any missing edit. |
| DC093 Alternate and liquid layouts (InDesign built-in) · Derive alternate layouts with liquid page rules | Host | Derive a second size, edit a linked story and change the source style. Check that text follows while independent styles remain local. Require typed liquid rules and story links beyond a plain duplicate. |

## Translation and review

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| DC094 Redokun · Round-trip document text for translation and rebuild translated versions | Job, import, export RE | Round-trip keyed local segments with style and source evidence. Reject a duplicated ID and show changed originals for review. A stale raw offset must never receive a translation. |
| DC095 Translation AIgent for InDesign · Translate text sentence by sentence and adjust text to reduce overflow | text.completion, Job RP | Use an admitted local model and review proposed replacements against detached reflow. Expire the proposal when the next frame changes. Refuse remote inference and unqualified model requirements. |
| DC096 Bauscribe plugin for Adobe InDesign · Translate whole documents with glossary and translation memory keeping layout | Job REF | Match a picked local memory and glossary against story anchors. Preserve mixed runs and surface conflicting terms. Withhold ambiguous segments and never send the remaining copy to a service. |
| DC097 PageProof for Adobe InDesign · Show reviewer comments over the open document and place comment text | import, overlay, command RE | Place file-based review pins on matching page versions. Check that moving a frame invalidates stale coordinates and that inserting comment text requires review. No live feed. |
| DC098 GoProof · Accept reviewer text edits back into the layout | import, text.checker RP | Require a host mapping from local review files to scoped paragraph suggestions. Accept a fix through tracked edits. A changed quote invalidates it. No remote reviewer authority. |
| DC099 CI HUB Connector · Place assets from DAM systems into the layout | asset.source, command REF | Place a picked cached rendition with its content identity. A newer service identifier alone cannot relink it or supply missing bytes. No online asset browser. |
| DC100 priint:suite · Generate and correct product publications from PIM data inside the layout | connector, Job REF | Compose a local product export and compare corrected prices by stable field key. A deleted record leaves a visible conflict. Refuse server reconciliation and PIM write-back. |
