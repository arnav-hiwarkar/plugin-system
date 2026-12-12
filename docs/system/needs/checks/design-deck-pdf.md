# Independent check of the layout, deck and PDF research

12 December 2026 · [Research checked](../design-deck-pdf.md) · [Lead decisions](../../decisions.md)

## 1 Verdict on the research file

- The chapter covers 29 teardown groups and accounts for all 300 inventory IDs without duplication.
- I would use the chapter to choose fixtures and identify missing contracts.
- Its Buildable labels overstate coverage for linked indexing, batch barcodes, slide tools and redaction.
- Both imposition teardowns depend on an undefined plan type.
- Catalogue text needs a persistent, editable attachment inside a story.
- The PDF and layout app plans name several print facts. Their author-facing schemas and offers remain incomplete.
- A reviewed bulk fix can already commit once. Its admitted operations, coverage and scale still need proof.
- A stored link, a saved macro and a cached snapshot each carry data. A live grant authorizes access.
- The PDF app plan already chooses a sidecar for plain as well as signed PDF records.
- The DeckCraft and PdfCraft app seams remain study-only. All verdicts concern the written design.

## 2 Product facts checked

I opened vendor pages and manuals and read the relevant passages. A vendor-authored manual served by a reseller
is identified below. “Unsupported” means the opened evidence fell short of the exact claim. I treated the
research's references to current behavior separately from its historical claims.

| # | Claim and research line | Verdict and primary evidence | Source | Read |
|---|---|---|---|---|
| F01 | D1, 92: EasyCatalog reads files and offers database and XML inputs. | Confirmed. 65bit lists ordinary file inputs and optional database and XML modules. | [V01] | 2026-12-12 |
| F02 | D1, 93–94: a linked field can live in story text or on a picture frame. | Confirmed. Tutorial 1 shows both insertion routes and the retained link. | [V02] | 2026-12-12 |
| F03 | D1, 94–95: linked story content remains editable as text. | Confirmed. The manual's panel-update workflow picks up edits to placed field content. The formatting guide shows character styling inside a field. Neither establishes automatic preservation of every local override on refresh. | [V03], [V04] | 2026-12-12 |
| F04 | D1, 95–97: red and green markers indicate drift and updates can be scoped by selection. | Confirmed. The synchronization manual documents both states and document versus panel selection in the Update Document menu. | [V03] | 2026-12-12 |
| F05 | D1, 97: document edits can flow back to the source. | Confirmed with scope. The panel is synchronized from the document first. ODBC can update the database. | [V03], [V05] | 2026-12-12 |
| F06 | D1, 105: the file-backed workflow requires overwriting the same source file. | Wrong. The manual's file route saves a new file and may drop workbook formulas and formatting. | [V05] | 2026-12-12 |
| F07 | D1, 98–99: pagination can be driven by position data or run in text flow. | Confirmed. The module lists positional and text-flow pagination, among several methods. | [V06] | 2026-12-12 |
| F08 | D1, 99–100: a catalogue can feed placement positions back to its data. | Confirmed. The manual maps placement coordinates and dimensions to selected fields in the panel. | [V05] | 2026-12-12 |
| F09 | §2, 47–48: current EasyCatalog is UXP-based. | Unsupported. The current vendor release notes document field and module behavior and do not identify UXP as the runtime. | [V07] | 2026-12-12 |
| F10 | D2, 136–140: XMPie reuses a layout with variable content, per-record proofs and production output. | Confirmed. The product page describes record previews, desktop/server work, and PPML, PDF and PDF/VT. | [V08] | 2026-12-12 |
| F11 | D2, 137–139: XMPie has text, graphic, link, table, visibility and text-file content objects. | Confirmed. uPlan also documents a Style ADOR mapped to a native character style. | [V09] | 2026-12-12 |
| F12 | D2, 145–147 and §5, 1181–1182: ordinary data merge is a distinct use from persistent catalogue tagging. | Confirmed as a distinction. Adobe documents whole-placeholder formatting and subsequent updates for merged documents using parent-page placeholders. That supports keyed refresh for that subset. It does not establish arbitrary tagged subranges. | [V10] | 2026-12-12 |
| F13 | D3, 175–176: native Print Booklet offers saddle stitch, perfect binding and consecutive schemes. | Confirmed. Adobe documents all three and their spacing, bleed and creep constraints. | [V11] | 2026-12-12 |
| F14 | D4, 212: InDesign has a built-in MathML insertion path. | Confirmed. Adobe shows MathML input, an expression preview, and placement. | [V12] | 2026-12-12 |
| F15 | D5, 249–251: IndexMatic can generate a new or inserted index with linked page numbers. | Confirmed. The vendor's manual describes generating an InDesign document or adding pages to the open publication, with internal or external page links. | [V13] | 2026-12-12 |
| F16 | D7, 316: DataLinker supplies database values to BarcodeMaker. | Confirmed. Teacup's manual lists CSV, an optional ODBC provider and its separate BarcodeMaker dependency for barcodes. | [V14] | 2026-12-12 |
| F17 | D8, 352–353: InPreflight reports fonts and spot ink inside linked Illustrator files. | Confirmed. The links chapter shows both in one linked AI file and distinguishes types of nested metadata. | [V15] | 2026-12-12 |
| F18 | D8, 353–355: InPreflight saves report PDFs and collects assets across jobs. | Confirmed. Zevrix lists graphic PDF reports, multi-job packaging and a common folder for shared assets. | [V16] | 2026-12-12 |
| F19 | D8, 355 and §10, 1381: InPreflight is a Mac application working with InDesign. | Confirmed for the shipping offer. Zevrix lists macOS requirements and documents a standalone launch path. | [V16], [V49] | 2026-12-12 |
| F20 | D10, 420–422: Redokun takes IDML into a web editor with memory and automated draft translation. | Confirmed. The vendor documents IDML, Web Editor, translation memory and plan-dependent AI translation. | [V17] | 2026-12-12 |
| F21 | D11, 456–458: MadeToTag has tagging preview and complex table tagging. | Confirmed. axaio lists tagging by row and column, anchored content and a tagging preview. | [V18] | 2026-12-12 |
| F22 | D12, 490–492: WoodWing supplies its own check-in and check-out and disables the default Check In command. | Confirmed. The WoodWing help's File menu section states the effect explicitly. | [V19] | 2026-12-12 |
| F23 | K1, 529–530: think-cell links survive move, rename and email. | Unsupported in this check. The vendor search result makes the claim, but its product page and manual did not open. Its conditions remain unchecked. | [V20] | 2026-12-12 |
| F24 | K2, 570–572: PPT Productivity starts at US$59 a year. | Confirmed. Its pricing page lists Basic Tools at US$59 per seat per year. The base-price claim applies to that tier. | [V21] | 2026-12-12 |
| F25 | K2, 572–574: BrightSlide is free on Windows and Mac with a smaller Mac set. | Confirmed. Its platform matrix also lists selection locking and My Animations, concrete parity cases. | [V22] | 2026-12-12 |
| F26 | K4, 634–636: Mentimeter's add-in runs in desktop PowerPoint and editing opens the browser. | Confirmed. Its help distinguishes desktop from PowerPoint online and Live and shows the browser handoff. | [V23] | 2026-12-12 |
| F27 | K4, 635 and 638–639: Mentimeter needs internet to collect votes from audience codes. | Confirmed. The presentation section documents a QR/join code and the connection requirement. | [V23] | 2026-12-12 |
| F28 | K5, 668–670: Noun Project inserts SVG or PNG. | Confirmed with scope. The updated vendor help limits free tier insertion to PNG and grants SVG to Pro on supported hosts. | [V24] | 2026-12-12 |
| F29 | K6, 698–699: draw.io inserts a picture and regenerates it by reinserting after editing the source. | Confirmed. The vendor gives exactly that workflow and allows a local source file. | [V25] | 2026-12-12 |
| F30 | K6, 698–699: the Office add-in's inserted image carries the editable diagram. | Unsupported for this route. The guide documents re-insertion from the source diagram. It does not guarantee extraction of editable data from the Office picture. | [V25] | 2026-12-12 |
| F31 | K6, 696–698: Lucid lists account documents in the PowerPoint add-in and inserts the selected document. | Confirmed. Lucid shows the embedded My Documents window and selection workflow. | [V26] | 2026-12-12 |
| F32 | K7, 726–728: UpSlide has linked text and updatable native PowerPoint tables. | Confirmed. The current guide describes linked text and the release notes confirm the native table mode when enabled. | [V27], [V28] | 2026-12-12 |
| F33 | K7, 733 and 749: a refreshed UpSlide native table keeps its local PowerPoint formatting. | Wrong. The vendor release notes explicitly warn that updating the linked table overwrites PowerPoint formatting or data changes. | [V28] | 2026-12-12 |
| F34 | K7, 728: UpSlide updates using an open source workbook and destination deck. | Confirmed. The current guide searches open workbooks. “Go to source” can open the previous workbook from the deck before retrying. | [V27], [V48] | 2026-12-12 |
| F35 | K7, 727–728: the link manager filters links and updates a selected subset. | Confirmed. The guide documents slide and source views, filtering and selection for updates. | [V29] | 2026-12-12 |
| F36 | K8, 757–758: Plus AI can build a PowerPoint presentation from a prompt or a document. | Confirmed. Its product page describes prompt or uploaded file input, generated editable slides and add-in editing. | [V30] | 2026-12-12 |
| F37 | K9, 789–790: ClassPoint provides whiteboards and drags existing elements during a show. | Confirmed. Its feature page documents both, plus the name picker. | [V31] | 2026-12-12 |
| F38 | P1, 818–831: PitStop can edit spot inks and remap spot names. | Confirmed. The reference guide documents creating, applying, editing and remapping spot colors. | [V32] | 2026-12-12 |
| F39 | P1, 818–831: it inspects and edits overprint. | Confirmed. The guide separates fill and stroke overprint and lets the user set OPM 0 or 1. One Boolean is an incomplete print model. | [V32] | 2026-12-12 |
| F40 | P1, 830–831: it reports font embedding and effective image resolution. | Confirmed. Its report lists embedding/subsetting and physical versus effective image resolution. The guide includes an Embed Font fix. | [V32] | 2026-12-12 |
| F41 | P1, 819–822: PitStop runs reusable edits over multiple pages and QuickRuns compose actions. | Confirmed. Global Changes select page scope and QuickRuns have an undo route. This establishes bulk behavior without a documented maximum object count. | [V32] | 2026-12-12 |
| F42 | P1, 825: PitStop Pro 26.07 added Acrobat Protected Mode support. | Confirmed. Enfocus dates that release to July 7, 2026. | [V33] | 2026-12-12 |
| F43 | §2, 75: Adobe announced mandatory sandbox compatibility on macOS in October and Windows in December 2026. | Confirmed as an announcement. It does not establish actual rollout to every build or final third-party signing requirements. | [V34] | 2026-12-12 |
| F44 | P1, 826: PitStop Server supports unattended hot-folder preflight and correction. | Confirmed. Enfocus documents monitoring submission points, rule-based processing and delivery. | [V35] | 2026-12-12 |
| F45 | P2, 864–867: CommonLook has header scope and presentation-table linearization. | Confirmed. Allyant separately documents assigning header scope and linearizing a layout table horizontally or vertically. | [V36], [V37] | 2026-12-12 |
| F46 | P2, 867: Allyant offers a free CommonLook PDF Validator. | Confirmed. The vendor lists WCAG, Section 508, PDF/UA and HHS, including manual checkpoints. The page does not promise identical repair-edition coverage. | [V38] | 2026-12-12 |
| F47 | P3, 903–906: Redax has word-list and pattern selection, including named exemption codes. | Confirmed. The manual documents list matches becoming code-bearing boxes and separate pattern groups. | [V39] | 2026-12-12 |
| F48 | P3, 905–906: the new Redax file automatically drops the redaction marks. | Wrong. The marked content is removed. The manual says the Redax boxes remain until the user runs Remove all Annotations. | [V39] | 2026-12-12 |
| F49 | P4, 937–939 and §10, 1388: Acrobat offers an original-image-plus-text output. | Confirmed. Adobe's reference manual describes Searchable Image (Exact), separate from optional deskew/downsampling and editable text with synthesized fonts. Current help confirms page/language selection and the searchable layer. | [V40], [V41] | 2026-12-12 |
| F50 | P4, 939: current Acrobat Standard lacks the editable output mode. | Unsupported. The cited edition-specific help did not open. The other Adobe pages describe the modes without establishing current edition parity. | [V41], [V42] | 2026-12-12 |
| F51 | P5, 972–975: Acrobat measures distance, perimeter and area, snaps to content and exports markup. | Confirmed. Adobe lists path, endpoint, midpoint and intersection snaps and specifies CSV as the export. | [V43] | 2026-12-12 |
| F52 | P6, 1008–1012: AutoBatch runs an existing action from a BAT file or scheduler, starting and exiting Acrobat Pro on Windows. | Confirmed. EverMap documents generation of the BAT file, start/exit, input and output parameters and Task Scheduler. It starts Acrobat. A windowless process is a separate requirement in the teardown. | [V44] | 2026-12-12 |
| F53 | P7, 1042–1045: Acrobat Sign supports local download-and-sign and cloud digital signatures. | Confirmed. Adobe specifies one digital-signature field per download-and-sign signer, up to ten for supporting cloud vendors, and cloud digital signing only on mobile. | [V45] | 2026-12-12 |
| F54 | P8, 1078–1080 and 1103: Quite Imposing Plus takes an open PDF into a new PDF document. | Confirmed as an option. The manual also allows altering the current document. Both are direct document workflows. | [V46] | 2026-12-12 |
| F55 | P8, 1078–1082: Quite has n-up, step and repeat, shuffle, creep, sequences and a watched-folder edition. | Confirmed. The manual lists the operations. The comparison assigns watched folders and CLI to Quite HOT Imposing, a separate product. | [V46], [V47] | 2026-12-12 |

Of 55 checks, 3 were wrong, 4 unsupported and 48 confirmed at the scope stated in the table.
The research's unverified exact prices, defunct-product availability and model accuracy still need separate evidence
where they affect a decision. The first-party coverage above corrects the native-table, catalogue-file and redaction
fixtures in particular.

## 3 Design citations checked

Line numbers refer to the system chapters as reviewed on 12 December 2026. A contract is a defined operation,
result or host rule. An app plan can establish a proposed seam while leaving its binding or evidence open.
D27 makes the exact offer decisive. D51 makes the SDK decisive for author-facing names.

| # | Research claim | Result and operative chapter text |
|---|---|---|
| C01 | D1, §5: file connector returns refreshable rows and keeps a source snapshot. | Confirmed. `kinds.md:1149–1156` “streams rows into a sink” and keeps a revision and row keys. The file scope still comes from `permissions.md:615–639`. |
| C02 | D1: persistent per-node options. | Confirmed. `persistence.md:885–893` “one persistent bag belongs to a node or the document root”; the namespace includes digest. |
| C03 | D1, D4: styled field and measured reflow. | Confirmed. `kinds.md:1714–1727` “styled text run” and “saved advance and baseline”; `persistence.md:550` carries saved styled text and named fallback. |
| C04 | D1: DesignCraft book scope through `workspace@1`. | Confirmed. `kinds.md:1870` “Several documents or a folder as one scope” includes DC. `document-api.md:1272–1275` provides one transaction per destination, so independent book commits can partially succeed. |
| C05 | D2: native node tags can be kept in an entry's bag. | Confirmed. `persistence.md:902–910` gates the owner and copies the bag on node duplication/split. That describes bags on admitted objects, not text interval membership. |
| C06 | D2: dialog rule editor. | Confirmed. `ui.md:891–896` “`cx.dialog(page, init)` opens one of the package's pages” after eligible activation. D36 fixes the kind. |
| C07 | D2, D3: exporter receives a resolved page display list. | Confirmed. `kinds.md:1191–1197` “pages or sheets after layout”; the offer chooses this input. D21 makes the writer host-owned for plans. |
| C08 | D3: planning exporter has a usable imposition output type. | Wrong citation. `kinds.md:1201` uses `page::Imposition`; `document-api.md:945–968` defines pages, frames, visible text, placement, threading and alignment without a plan type. |
| C09 | D3: exporter needs no separate file permission for its host-selected sink. | Confirmed. `kinds.md:1206–1207` “destination is the user's pick”; additional reads beyond the projection require `document.read`. |
| C10 | D3, P8: `Preview` accepts the imposition plan. | Weak. `ui.md:473` “a placement, an entry output or the stack” is a rendering description. It defines no mapping from the staged plan to a preview source. |
| C11 | D4: inline math uses `baseline@1`. | Confirmed. `kinds.md:1879` “ascent, descent and baseline” and offers DC on field and object. Metric serialization needs the alignment in §6 below. |
| C12 | D4: the pure Element renderer calls `shape` and `raster` for glyphs. | Wrong citation. `compute.md:990–992` “Compute never calls this object”; `sdk.md:1659–1661` “pooled, pure, no host calls.” Shape or prepare before rendering where the offer supports it. |
| C13 | D5: get a match's page by joining frame intervals with story intervals. | Weak. `document-api.md:953–955` lists `frames` and `visible_text`, but `document-api.md:805–806` expressly allows a word to span frames. The join can yield several page candidates or none for overset. `apps/designcraft.md:103,109–112` has a composed page projection, without a folio or durable hyperlink destination contract. |
| C14 | D6, K2: data-only macros can replay typed command steps. | Confirmed. `kinds.md:1793` “a typed list of command steps”; `document-api.md:1100–1105` revalidates recorded answers and gives them no permission or publication effect. |
| C15 | D7: native vector output supports painted symbols. | Confirmed. `kinds.md:556–557` “painted pieces” and `kinds.md:575–583` reuse that contract for barcodes. `apps/designcraft.md:210–222` requires spots, overprint and plate fidelity in the host. A specific one-ink policy still needs the fixture. |
| C16 | D8: the build sheet lists `media.read` for linked content and guest parsing. | Weak. The linked-byte caveat later in D8 is right. `permissions.md:160–161` “does not ... obtain an asset's original file bytes”; `document-api.md:1215–1217` requires captured file input. |
| C17 | D8: metadata, dimensions and status for admitted assets. | Confirmed. `document-api.md:1214–1217` lists those fields “only for approved fields.” Raw paths convey nothing. |
| C18 | D9: a DesignCraft table function can join host calculation. | Weak. `kinds.md:828–842` defines the function and names DC. `apps/designcraft.md:205–206` calls for dependency-order recalculation, so the plan does speak to it. The native formula grammar, edits and coverage remain unqualified. |
| C19 | D9: the shared family has rich-value input and formatting. | Confirmed. `document-api.md:837–849` gives value writes, formats and “rich value.” It does not promise a full native cell story or a safe reorder. |
| C20 | D10: local rewrites have a host review surface. | Confirmed. `kinds.md:1045–1054` promises proposals “shown as a diff or ghost text.” This is an output interface and grants no translation engine. |
| C21 | D11, P1: `hook.check` reports allow, warn or block before delivery. | Confirmed. `kinds.md:1619–1631` defines those replies and policy. D19 and `decisions.md:27` keep irreversible acts, transaction and confirmation in the host. |
| C22 | D11: use `NodeFix::Set` on properties and app steps for staged repairs. | Confirmed with scope. `document-api.md:591–599` restricts `Set` to explicitly proposable scalars and family/app steps to the closed offer. It provides no arbitrary style-tag map. |
| C23 | D11, P1, P2: one structural fix can be staged and undone in full. | Confirmed. `kinds.md:1068–1071` “the app applies it as one undo step”; `document-api.md:594–605` validates the full structural diff and the exact acceptance. |
| C24 | P1: a reviewed operation cannot target more than 32 objects atomically. | Missed. `document-api.md:591` limits edits per alternative. `document-api.md:605` says reviewed “apply all” validates a union and commits once. Limits on evidence, expansion, work and history still apply. |
| C25 | D12: a hook cannot replace Save or take over check-in. | Confirmed. `kinds.md:2172` “the app's atomic writer and history are the only source of truth”; `permissions.md:222–224` restricts typed hook replies. A helper has no wider operations. |
| C26 | K1: chart overrides and stable series survive source changes. | Confirmed. `kinds.md:1752–1757` keys overrides by series and point and saves last-good data. `persistence.md:552` qualifies editable export. |
| C27 | K1: chart can keep refreshing through `transfer`. | Wrong citation. `kinds.md:1758` says it can. `document-api.md:1239–1242` requires a separately confirmed immutable value, “Consume once”; `permissions.md:202–212` agrees. |
| C28 | K1: table editor with editable cells. | Confirmed. `ui.md:438–448` “paged rows of cells, editable cells” and revisioned paging. It supplies a grid, not a full workbook model. |
| C29 | K2: user shortcut sets for command ids. | Confirmed. `kinds.md:1315–1318` makes the default shortcut manifest data and `kinds.md:1789` defines keymaps “by command id.” |
| C30 | K2: commands can be added to the ribbon at the planned DeckCraft slot. | Confirmed as an offer plan. `apps/deckcraft.md:60` names “Ribbon, context and action palette,” and `ui.md:805` delegates the final row to the app plan. Native seam verification is pending. |
| C31 | K4, K9: private and public slots enforce separate mounts. | Confirmed. `ui.md:820–829` forbids routing private data and pixels publicly and requires “two mounts in two slots.” No shared in-memory state is granted by that relationship. |
| C32 | K4: `shared@1` can merge widget events. | Confirmed for collaborators. `kinds.md:1880` says “Per-field merge of concurrent events from collaborators.” It grants no audience transport. |
| C33 | K5: bundled shelf pages items and imports a typed vector drop. | Confirmed. `kinds.md:1130–1141` “the host imports the drop through its native import path” and includes the 100,000-item paging relation. |
| C34 | K6: a workspace and anchored geometry support a local diagram editor. | Confirmed. `ui.md:898–901` defines the frame; `kinds.md:1681` “re-evaluates it after layout and after remote edits.” `ui.md:554–566` defines a separate author-drawn canvas for the editor. |
| C35 | K7: a second open document can be read in one command. | Confirmed. `document-api.md:1233–1237` “separately approved open document” and “one write destination.” It requires a host choice and pins both revisions. |
| C36 | P1: no PDF print facts are projected in any plan. | Missed. `apps/pdfcraft.md:83–88` names effective resolution, paint and tag links, and `apps/pdfcraft.md:157–163` names spot/process, overprint, fonts, DPI and intent. The common page family and binding remain incomplete. |
| C37 | P2: `common::Structure` and `page::Contrast` are accessible family operations. | Wrong citation. `kinds.md:1073` names both in an example; `document-api.md:618–627,945–968` lists the families and page operations without defining either. PDF native tag queries and edit candidates are separately named at `apps/pdfcraft.md:73–95,119–120`. |
| C38 | P3: the host must release and verify actual redaction. | Confirmed. `apps/pdfcraft.md:138–147` requires a new full rewrite, verification and reopening staged bytes. A proposal does not grant raw writing or release. |
| C39 | P3: an asset dictionary can carry code and pattern lists in PdfCraft. | Wrong citation as an offered entry. `kinds.md:1791` includes PD, but `apps/pdfcraft.md:68–69` explicitly gives the dictionary no standalone consumer. A preset or package data can carry a scoped list. |
| C40 | P5: the tool receives snapped points and may draw a HUD. | Confirmed. `ui.md:729–737` gives raw and snapped points and a readout. `apps/pdfcraft.md:64` says `geometry.snap` remains native and does not promise path intersections. |
| C41 | P6: headless runs provide receipts and resume. | Confirmed. `kinds.md:1873` names checkpoint/resume; `document-api.md:1259–1275` keeps grant checks and says a retry reconciles receipts first. It does not issue standing unattended grants. |
| C42 | P7: a signed PDF can be paired with unchanged covered bytes and a sidecar. | Confirmed. `persistence.md:353,361–363` binds source digest and native owner and keeps original signed bytes. `apps/pdfcraft.md:225–231` covers inert association and clean derivatives. |
| C43 | P7: there is no record carrier specified for unsigned PDF. | Missed. `apps/pdfcraft.md:218–227` names an app-owned sidecar “for PDF,” a portable copy, and plain-PDF visual fallback. |
| C44 | P4: a generic inference asset and job expose OCR in PdfCraft. | Wrong citation. `compute.md:1008,1016–1027` defines bounded static tensor inference. `kinds.md:1854` leaves out PD and `kinds.md:1794` also leaves out PD for generic `asset.model`. |
| C45 | P4: the PDF app supplies an aligned OCR result path. | Weak. `apps/pdfcraft.md:149–155` names hashes, spans, confidence, script and quads, but its proposed host service or job branch lacks an offered operation and a typed application payload. |
| C46 | P7: `command` may call a defined signing operation and get the result. | Weak. `kinds.md:2174` says “may start the host flow”; `apps/pdfcraft.md:174–182` describes intent and native confirmation; `document-api.md:1034–1049` defines generic operation descriptors only. |
| C47 | D3, P8: a job can publish a new editable document and open it from a plan. | Weak. `kinds.md:2047` names “job making a new document.” `document-api.md:1233–1237,1272–1275` bounds the write destination and treats save as a separate host action. No plan-to-new-document handoff is specified. |
| C48 | D6 and G-DDP-22: arbitrary DesignCraft user scripts are excluded from the current offer. | Confirmed. `kinds.md:1874` requires a host offer for `scripts@1`; DC is absent. `decisions.md:88` says “Rhai, after the core.” A macro is a typed recipe. |
| C49 | D1: the plan has no durable editable native text range to reuse. | Missed substrate. `apps/designcraft.md:191–198` names native `Placeholder`; `crates/doc/src/datamerge.rs:170–185` stores a source/field with a serialized story interval. `crates/doc/src/edit.rs:896–925` adjusts or prunes it after edits. No offered per-record live catalogue range operation follows from that native code. |

Of 49 citation checks, 32 were confirmed, 6 were wrong, 7 were weak and 4 missed an existing provision.

## 4 Verdicts retested

I counted teardown sections, including grouped products, once each. “With loss” requires a useful version of
the same local workflow on the stated offer. A native path in an app plan counts as a planned seam. It still
requires the operations to be bound and qualified. An inventory row or a type name alone does not supply them.

| Teardown | Original → checked | Attempt to break or rescue |
|---|---|---|
| D1 EasyCatalog | With loss → With loss | Edit two characters inside a placed price, style just those characters, move the paragraph and update the keyed price. Atomic fields cannot supply that edit path. A reviewed file export can recover the local output half of write-back without a connector push. |
| D2 XMPie | With loss → With loss | A visibility ADOR hides one layer for a record, changing that record's reflow and print stream. Local staged native merge is useful. The isolated per-record writer and automation scope remain open. |
| D3 IDImposer / Imposer Pro | With loss → Blocked | Try an 8-up duplex signature with clip, blank, creep and independently rotated cells. The author return type is missing. Existing page operations can place frames, but do not take a source page as an exact imposed cell or create the alternate output document. |
| D4 MathTools | With loss → With loss | A stretchy radical needs assembly metrics and a long inline expression may wrap. Import authored outline geometry or prepare glyph data in a session, then use the measured atomic object. The proposed render-phase service calls fail. |
| D5 IndexMatic | Buildable → With loss | An index to a chapter in another book file needs a durable page destination and new/in-place native linked output. `index.generate` is an app candidate, not a contract for that behavior. Local `hyperlink.create` already takes a page or a reflowing destination anchor. Expose that through a scoped descriptor and qualify book targets. Text/XML output remains useful. |
| D6 Kahrel scripts | With loss → With loss | A table sort over merged styled cells and arbitrary book-note restructuring exceed the advertised operations. Packaged find/replace and approved native operations cover some scripts. |
| D7 BarcodeMaker / DataLinker | Buildable → With loss | An ODBC-linked source changing the native page's barcode list cannot refresh through a generator parameter. A file-backed job and one-ink native vectors cover the offline subset. |
| D8 InPreflight | With loss → With loss | A placed AI file's embedded font and spot ink require original file bytes or projected host facts. A link path grants no access. Use admitted facts, explicit picked inputs and the host package command when offered. |
| D9 Active Tables class | With loss → With loss | Sort mixed merged cells while keeping their stories and recalculating relative formulas. The portable table API cannot express that move. Typed calculation is useful where the host implements its advertised formula scope. |
| D10 Redokun | Blocked → Blocked | Export and reimport a local exchange file with fingerprints and explicit conflict review. That can keep unchanged segments and ask about ambiguous ones. It cannot supply online memory, collaborators, automatic changed-segment mapping or machine drafts. |
| D11 MadeToTag | With loss → With loss | Map an anchored caption and table headers through a PDF/UA export. Native tags and selected operations give a useful aided workflow. Exact style/tag mapping and staged artifact validation must be offered. |
| D12 WoodWing | Blocked → Blocked | An inert asset pack plus a document bag can record editorial status. It cannot obtain server locks, replace native open/save or enforce per-story checkout. The helper has the same gate. |
| K1 think-cell | With loss → With loss | A range may be delivered as an authorized snapshot and point overrides persist. Reopen the deck and change a renamed workbook. Source activation needs new consent and identity resolution. Native text-box layout also lacks a DeckCraft reactor offer. |
| K2 PPT Productivity / BrightSlide | Buildable → With loss | A saved animation chain applied to another slide needs a typed build import with remapped targets and preserved order. The app plan already names lock-mask edits and animation trigger edits (`apps/deckcraft.md:87–95,109,118`), and its native template slots cover some reuse. The build sheet gives no animation-chain round trip. |
| K3 Templafy | Blocked → Blocked | A local policy and brand kit supports reusable layouts and selected fixes. It cannot resolve the tenant directory, obtain centrally updated assets or manage forced seat rollout. |
| K4 Mentimeter / Slido | Blocked → Blocked | A preloaded result or presenter-entered tally demonstrates the two projections. Audience phones still need the service while the question is open. The collaboration extension `shared@1` supplies no audience channel. |
| K5 Noun Project | Blocked → Blocked | A bundled searchable shelf works for licensed local icons. It cannot search the changing catalogue or represent a vendor account. |
| K6 draw.io / Lucid | With loss → With loss | The drawn-image reinsertion path fits a picked local import. Live Lucid account flow remains blocked. Rerouting after a host shape moves is reliable only inside the anchored-geometry contract. |
| K7 UpSlide | With loss → With loss | Manually reauthorize a workbook and update a native table through an offered typed edit. Snapshot refresh differs from keeping the workbook available and relinking it later. A claim about preserving local table edits would exceed UpSlide's own documented behavior. |
| K8 Plus AI | Blocked → Blocked | A deterministic outline-to-slides command can fill a local template. It cannot generate or rewrite an arbitrary prompt or uploaded document with the specified static tensor service. |
| K9 ClassPoint | Blocked → Blocked | Local timer, whiteboard cues and preloaded widgets are useful demos. Orchestrating student submissions, and dragging arbitrary native shapes in show mode, exceed the offered show contract. |
| P1 PitStop | With loss → With loss | Inspect page boxes through the page family and run whatever printable facts and fixes the app actually offers. A 1,000-page RGB-image conversion needs versioned object facts, a typed repair and a qualified bulk operation. Free object editing and Server remain out. |
| P2 CommonLook PDF | With loss → With loss | A single reviewed reorder uses D30 and the planned tag projection. A layout table with spanned cells, header IDs and scope needs typed structural attributes and edits. A repair on a signed/certified file obeys native restrictions and can require a derivative. |
| P3 Redax | Buildable → With loss | Add exemption-coded boxes across many pages, keep an attributed review report and choose whether to keep annotations in the derivative. The app plan requires verified native release but does not yet define that typed mark/report contract. The product's annotation behavior is distinct from verification. |
| P4 Acrobat OCR / ABBYY | Blocked → Blocked | A package can review imported spans, and the host plan can run its own OCR. There is no callable OCR service or aligned text-layer operation with an offered schema. An embedded guest recognizer with useful coverage remains unproven. |
| P5 Acrobat Measure | With loss → With loss | An editor tool can measure on a calibrated plug-in placement. Imported viewport scales, native intersection snaps and interoperable measurement annotations require PDF-specific scope and types. |
| P6 AutoBatch | With loss → Blocked | An interactive batch can process selected PDFs and save receipts. A later scheduler process must have approved inputs and a separate output authority. A saved recipe and headless support supply neither reusable authority. |
| P7 Acrobat certificate / Sign / pads | Blocked → Blocked | A checker can locate unsigned fields and report a native status when offered. It cannot use keys, run the upload/provider flow or take pad input. The local native intent still lacks a binding. |
| P8 Quite Imposing Plus | With loss → Blocked | N-up with existing page contents and exact boxes needs the missing plan binding even for fixed export. Some page reorders and box edits are possible. Neither provides the imposed cells or the product's new/open document path. |

Four verdicts went from Buildable to With loss and three from With loss to Blocked. The other four
directions had no changes. The corrected counts are 0 Buildable, 17 With loss and 12 Blocked.
Several blocked products have useful local subfeatures.

## 5 Gaps: confirmed, corrected, rejected, added

### Required contract details

**G-DDP-02 · Ranges in a story.** A field is one atomic item at legal caret boundaries
(`document-api.md:767–799`). D20 gives the item measured fallback, saved behavior and editable properties.
`TextAnchor` is evidence with biased endpoints. An interior edit, endpoint loss or exhausted change log expires
it (`document-api.md:808–812`). That expiry is correct for a proposal. A tag must continue to identify the
user-edited content. A story's persistent key helps resolve the owner but does not locate an interval.
Node bags clone opaque bytes on splits (`persistence.md:885–893,909–915`). D32 placement data belongs to a
placement, is written by that package's session entry and has no range relocation semantics
(`decisions.md:40`, `document-api.md:536–539`, `sdk.md:1581–1591`). Storing old offsets or anchors in either
form fails after edits, copy or reopen.

DesignCraft already has a native point anchor and a native ranged placeholder. The point anchor carries a
document-unique ID and a destination name at one story mark. It can serve a hyperlink destination. Pairing two
public point markers does not define what happens to the region on replacement or copy. The merge placeholder
stores a native story interval, source and field with a stable placeholder ID, and native edit logic already
remaps it for insertions, deletions and block moves. Its normal text insertion creates a template marker, and
the record stores no per-recipient live range key or contract for updating locally edited merged values.
These are source observations at this checkout. Only the advertised operations may be used by entries.

- [Native point anchor][Native 1]
- [Native merge range][Native 2]
- [Native interval remapping][Native 3]
- [Native placeholder insertion][Native 4]

Start by exposing the native range machinery through an independently offered operation for source identity,
record key, field id and admitted native span. The host owns endpoints and relocation. Define adjacent and
interior typing, partial deletion, full replacement, undo, split/join, copy/rebind, reflow and missing-plugin
behavior.
Give copies fresh attachment identity and define whether copied content keeps a source binding. Refuse a
stale refresh when the tagged text, relevant style/protection state or source revision has changed. On
review show the exact value and style diff, including conflicting local edits and repeated records. Reads,
edits and accepted updates must stay within the declared projected range, operation and entry. The attachment
must load inertly. D24 remains intact. Native generated text stays in the story.

Create records with atomic fields when a template only needs recomputation and formatting of the whole value.
A fixed data merge or a parent-page refresh need not wait for general editable range tags. XMPie's layer and
spread tags are a different native target. Redokun's exchange round trip can recover unchanged paragraphs with
stable IDs and fingerprints. UpSlide's native-cell binding and overwrite rules belong to the table/connector
path, with its own reviewed formatting behavior.

**G-DDP-03 / 08 · PDF facts and bulk scale.** PdfCraft already lists spot and process color, overprint,
transparency, fonts, page boxes, placed DPI, separations and intent in its app plan
(`apps/pdfcraft.md:73–95,157–163`). The missing part is the exact offered projection and repair descriptors.
Start with a paged PDF operation from D31. Include object identity or occurrence and revision, fill and stroke
inks (process and named separations), profile and tint, separate overprint states and mode, font
embedding/subsetting, and effective X/Y resolution from the occurrence transform. Image pixels, original
compressed bytes and path-based link traversal are different reads. Carry missing/unsupported states for each
fact. For nested or reused resources, distinguish one occurrence from a resource edit that changes many uses.
Add the smallest typed corrections with fixtures. General object editing can remain out.

D30 already assigns draft, review and commit to the app. DA §6 limits one fix alternative to 32 submitted
edits with 128 findings per page and permits a reviewed “apply all” union
(`document-api.md:591–605`). First prove that union with thousands of objects and exact target validation.
If the cap or evidence/framing bounds prevent the case, offer one host-side bounded PDF operation that resolves
a closed selector on an admitted projection. A rule id alone cannot identify its targets or authorize them.
The host resolves the actual count and exact effect set before review, previews the complete scoped diff with
accessible paging, charges expanded work and history, and validates the same effect set and source revision
at acceptance. Any changed set, grant, native lock or certification must force review again or refuse the fix.
Cancellation, overlap and out-of-scope expansion leave no edits. Verify one undo restores the full result.
The job lane can build evidence. The app applies it once under the declared proposal or explicit edit route.

**G-DDP-04 / 05 · Source identity and grant lifetime.** Match the exact approved entry, installation,
variant, scope and generation. A saved workbook link can keep an inert identity, named range and snapshot.
`transfer` conveys a confirmed, immutable payload once and exactly as declared
(`permissions.md:202–212`, `document-api.md:1239–1252`). It must never turn into a subscription or a loan
of authority. A connector refresh can capture again within a currently live broker grant
(`permissions.md:615–639`). DeckCraft expressly requires consent after reopen or transfer
(`apps/deckcraft.md:184`). Implement a trusted Relink/Refresh choice and last-good fallback first.
Any request for a standing source grant across reopen, rename or a different app must be a separate owner
decision with verified identity, precise range and expiry. A local file choice can support refresh without a
live cross-app protocol. A brief word or ID in a document can carry no file authority.

The headless operator already has a dispatcher and can supply admitted input from a current trusted workflow.
`batch@1` adds no authority. `permissions.md:615–617,643–652` prohibits unattended picking/CLI path grants
and makes a publish decision one use. A recipe must live under host control and confer no authority merely
because its ID is known. If approved, record the exact installed entry digest, user/profile, admitted matcher
and input/root policies, output policy, expiry, maximum work and permitted initiation. Each invocation admits
only fresh, confined inputs and derives any one-use publication through the declared host rule.
Recheck generation, identity and policy on each item and before each publication. Expiry, revoke, scope
change or app suspension must stop future dispatch/publication. Use receipts and refusal for work needing a
prompt. `background` stops document triggers at close, and document opening runs nothing.

**G-DDP-06 / 07 / 19 · Three distinct host boundaries.** D21 already settles planning versus byte writing.
Publish the shared `page::Imposition` schema against the slot's frozen page/box/bleed snapshot. Use ordered sides,
finite transforms and clips, explicit blanks, repeats, creep and typed marks under checked bounds. Let the
writer resolve stable page handles, require overflow and unsupported marks to be reported, and reuse its actual
plan for preview and publication. Preview setup must never start a writer or mint a destination grant.

For OCR use the app's bounded recognition worker as an explicitly offered job service. Specify admitted
source page/hash, languages, geometry and reading order with spans, script and confidence, versioned model,
budgets, cancel, and a distinct staged aligned searchable layer. Direct host OCR in PdfCraft requires no guest
recognizer. Any additional raster read must pass its exact declared scope. A dependent job with a revoked
grant or changed page must lose the result. Preserve the original image in the searchable-image mode.
Editable reconstruction is a separate host capability. The static tensor subset does not justify a supported
general recognizer, and impossibility for every custom algorithm was not proved.

For signing separate a read-only public status query from the typed preparation or request that enters
trusted host UI. Capture the exact revision, staged-byte digest, field, certification and lock rules.
The guest receives a narrow public status or terminal receipt. Use the native verification result as
evidence of cryptographic state. Keep change classification, key selection, signing, timestamps and
validation inside the host. A portable bundle can keep signed bytes unchanged while storing inert records beside them.
Changing its sidecar cannot authorize tag or signature changes. Cloud uploads or pad input need their own
approved offers and are outside this local operation.

### Disposition of the 23 reported gaps

| ID | Disposition, chapter basis and scope |
|---|---|
| G-DDP-01 | Confirmed as a post-core decision. `permissions.md:830–853` requires one reviewed request after the standing grant, including reads. A catalogue lookup, editorial writes, whole-document uploads and multi-device streams are four scopes. Two new operation names alone do not serve them all. |
| G-DDP-02 | Confirmed for editable linked ranges. `document-api.md:799–812`, `persistence.md:883–915`, and D20/D32 define the boundaries of the existing substitutes. Map the existing native placeholder range first, then qualify keyed live output and the catalogue fixture. |
| G-DDP-03 | Corrected. Facts are named in the app plan, absent as a typed offered PDF projection. `apps/pdfcraft.md:79–95,157–163` and `document-api.md:945–968`. Start app-local under D31. Do not conflate a field's print paint with arbitrary PDF introspection. |
| G-DDP-04 | Confirmed for reuse across workflows and continuous refresh. `permissions.md:202–212,615–639` and `apps/deckcraft.md:179–184`. Keep fresh consent on reopen and transfer in the core. An explicit approved re-pick is already viable. |
| G-DDP-05 | Confirmed for recurring unattended use. `permissions.md:214–220,615–617,651–655` plus `document-api.md:1257–1275`. An input recipe and preapproved single publication are distinct from recurring broker authority. |
| G-DDP-06 | Confirmed. D21 and `kinds.md:1191–1202` require a typed plan, but `document-api.md:945–968` has none. One definition, two plan consumers. |
| G-DDP-07 | Confirmed. `apps/pdfcraft.md:149–155` plans the native alignment, `compute.md:996–1027` lacks OCR, and `kinds.md:1854` excludes PD. Start with searchable text and exact image preservation. |
| G-DDP-08 | Corrected and paired with 03. `document-api.md:591–605` already has reviewed atomic union. Prove its capacity before inventing a proposal opcode. A host operation needs evidence, exact effect checks and workload bounds. |
| G-DDP-09 | Corrected. `apps/pdfcraft.md:79–95,119–120` lists native read/move targets and `document-api.md:594–599` supplies proposal shape. Type structure reads, attribute edits and exact content references. Start app-local. Disclose where native certificate policy forbids repair. |
| G-DDP-10 | Confirmed for the author hook. `kinds.md:2255–2256` asks for read-back by the exporter of its own artifact. `apps/designcraft.md:212–214,454–455` calls for a scoped staged check. A bounded, read-only input to the host's artifact check is enough. Do not grant the exporter its destination or give the hook a transaction. |
| G-DDP-11 | Corrected. `compute.md:1016–1027` excludes missing operations and dynamic shapes, and §3.2 has no DC/DK inference offer. A small model under the exact limits has not been ruled out. Remove local LLM parity promises pending an owner decision and a concrete model qualification. |
| G-DDP-12 | Confirmed for element print output. `ui.md:559–561` lacks print ink and overprint, `kinds.md:1677` names a plot list, and D20 requires it. A single RGB paint path or Boolean overprint loses named separations and fill/stroke semantics. |
| G-DDP-13 | Corrected. `apps/designcraft.md:191–198` already allows native staged merge and page batches. Specify a resolved, per-record output stream with receipts only for the production writer that needs it. Keep layout, record bounds and output publication host-owned. |
| G-DDP-14 | Reject as a dedicated connector push for local files. `kinds.md:1149–1157` is pull-only. `permissions.md:641–659` already authorizes an explicit reviewed file export to a selected destination, matching the vendor's local behavior. ODBC updates stay with 01 and the later database broker. |
| G-DDP-15 | Confirmed with narrower first step. `compute.md:1004` provides shaping and glyph masks, not assembly and math metrics. `kinds.md:2260–2261` keeps fonts in packages an owner call. Prove metrics for authorized host fonts before adding a package resource category. |
| G-DDP-16 | Corrected. `apps/deckcraft.md:68,146–152,306–309` already proposes show ink, visit checks and reveal. `ui.md:816–829` and D28 define the two audiences. Define the show binding and edit gesture for that slot. A public guest gets no device or private capture. Host recording is a separate product decision. |
| G-DDP-17 | Confirmed for a host plan preview handle. `ui.md:473,479–481` does not type it. Reuse the native preview of a validated plan with 06 first. A general interactive page viewer needs its own host need. |
| G-DDP-18 | Reject as a present cap increase. `permissions.md:632–651` defines 1,000 matches for an enumeration and at most 100 files per batch. Separate already-admitted groups can be processed with separate receipts. Prove the intended recipe size after 05 and seek a decision only if those bounds still prevent it. |
| G-DDP-19 | Confirmed for the local app binding. `kinds.md:2174` and `apps/pdfcraft.md:174–182` describe the edge. Specify typed status and trusted exact-byte intent. Provider, pad and guest private-key access stay outside it. |
| G-DDP-20 | Confirmed for native content reorder. `document-api.md:825–854` includes rich values, but no row movement with merged formatting and dependencies. A host move/permutation op suffices for sort first. Cell storytelling and deletion should follow their own proof. |
| G-DDP-21 | Corrected. `permissions.md:933–969` verifies package identity and transfers only matching scoped policy on update. It is not a seat or administrator mechanism. Keep licence/identity state host-owned and treat managed deployment as a product decision. |
| G-DDP-22 | Reject for core. `kinds.md:1874` omits DC and `decisions.md:88` reserves the script tier for after core. Packaging commands and inert typed macros covers repeatable tools. A later scripts offer needs an owner decision and the declared interpreter/consent model. |
| G-DDP-23 | Corrected. `ui.md:729–732` exposes the result of host snapping. `apps/pdfcraft.md:64,82–85` does not guarantee vector-content snaps, stored per-viewport scale or standard measurement markup. Include all three in a measurement fixture. |

### Ranked gaps to carry forward

Sizes estimate specification and integration, with an owner decision for changed product rules, visible behavior
or broader authority. Proof cases are deliverable requirements for new offers. Closed core boundaries still apply
to every row, including the later-phase decisions.

| Rank / ID | Missing behavior and products blocked | Smallest change | Owner chapter | Size | Owner decision |
|---|---|---|---|---|---|
| 1 · G-DDP-06 | Typed imposition for D3, P8, booklets and sheet exporters. | Publish the shared D21 plan and exact page input, validate and run it in the native writer. | document-api.md §7.10 | M | No |
| 2 · G-DDP-02 | Editable linked text for D1 and the linked-text part of D2, D10 and mail/merge variants. | Offer the existing native story range machinery with a record key, stale detection and explicit copy semantics. | document-api.md §7.5, persistence.md | M | Yes |
| 3 · G-DDP-03 | Printable object facts and declared repairs for P1, D8 and print standards checks. | Expose a scoped paged print operation on the PDF offer and typed corrections with fixtures. | apps/pdfcraft.md §3 and §4 | L | No |
| 4 · G-DDP-08 | Review and atomically correct thousands of matching objects for P1 and bulk preflight variants. | Qualify existing Apply All first, then add a bounded host-expanded proposal only where needed. | document-api.md §6 | M | No |
| 5 · G-DDP-04 | Refresh named source ranges after a changed document or workbook for K1, K7 and production catalogues. | Define host source slots and checked re-pick/refresh with last-good data, preserving per-workflow and reopen consent. | permissions.md §6, apps/deckcraft.md §6 | M | Yes |
| 6 · G-DDP-05 | Recurring local headless recipe authority for P6, D2, D11 and preflight/imposition servers. | Describe host-approved recipe policy and scoped per-run inputs, separate one-use publication and receipt reconciliation. | permissions.md §6 and §8, document-api.md §12 | L | Yes |
| 7 · G-DDP-09 | Tagged-structure queries and attribute edits for P2 and D11. | Publish native tag/role/content fields and narrowly scoped edit/propose operations through the app offer. | apps/pdfcraft.md §3, document-api.md §6 | M | No |
| 8 · G-DDP-07 | Qualified searchable text on scans for P4, OCR-backed accessibility and data extraction. | Offer bounded host recognition and an aligned searchable-layer proposal pinned to the page/hash. | compute.md §9, apps/pdfcraft.md §4 | M | No |
| 9 · G-DDP-10 | Verify the written artifact for D11, D8 output automation and PDF/UA/PDF-X workflows. | Pass one read-only staged-artifact handle to the admitted host check before final publication. | kinds.md §2.11, permissions.md §6 | M | No |
| 10 · G-DDP-13 | Recompose each record into the production stream for D2 and high-volume merge outputs. | Stream resolved native pages from bounded private drafts to the host writer under the record and source revision. | apps/designcraft.md §4, kinds.md §2.6 | M | No |
| 11 · G-DDP-12 | Separation-preserving element print paint for D7 and live charts and marks. | Specify D20 print paint and overprint semantics, then test named inks with native separations. | kinds.md §2.12, sdk.md §5.16, ui.md §4 | M | No |
| 12 · G-DDP-16 | Qualified show visits, reveal and pointer capture for K4, K9 and presenter tools. | Bind private/public projections, include visit identity, and admit a declared show-specific gesture and ink target. | ui.md §6.3, apps/deckcraft.md §5 | M | Yes |
| 13 · G-DDP-17 | Same-plan preview for D3, P8 and PDF output review. | Bind a host render handle produced from the validated unexecuted plan to the existing Preview. | ui.md §3.5 | S | No |
| 14 · G-DDP-20 | Formatting-safe row reorder for D6, D9 and native table tooling. | One validated native row permutation over a pinned range and its merge/dependency invariants. | document-api.md §7.6 | M | No |
| 15 · G-DDP-26 | Native coded marks and scoped report for P3. | Bind a typed region/category proposal and native derivative/verification outcome, with an explicit annotation policy. | apps/pdfcraft.md §3 and §4 | M | No |
| 16 · G-DDP-23 | Native scale/snap/measure annotation for P5 and PDF takeoff. | Map admitted path snaps, viewport scale with provenance and native measurement annotation fields. | apps/pdfcraft.md §2 and §3 | M | No |
| 17 · G-DDP-19 | Local signed-state query and host signing intent for P7. | Register public query plus exact-revision trusted intent, with native certification and results. | apps/pdfcraft.md §3 and §4 | M | No |
| 18 · G-DDP-25 | Page folios and native hyperlink destinations for D5 and book index workflows. | Offer a revisioned match-to-folio read with ambiguity and a typed link-insertion command using host-owned destinations. | apps/designcraft.md §3 | M | No |
| 19 · G-DDP-24 | Concrete format qualification for L3 DeckCraft and PdfCraft records. | Index both app carriers in persistence, pin the version gate, and prove unknown-byte and sidecar survival on actual writers. | persistence.md §14, both app plans §6 | M | No |
| 20 · G-DDP-15 | Host math metrics and font rules for D4 and equation elements. | Qualify variants and assembly for host-approved fonts first. Resource fonts need a separate approved policy. | compute.md §9, kinds.md §2.13 | M | Yes |
| 21 · G-DDP-01 | Later transport for online libraries, editorial workflows, polls, hosted AI and remote signing. | Obtain the post-core decision, then specify read, write, upload and show-stream contracts independently under the same gate. | permissions.md §9 | L | Yes |
| 22 · G-DDP-11 | Later local language or generation service for D10, K8 and plan-only claims in DC095/DK020/DK069. | Remove parity claims now. Before choosing a new service, require a concrete model and supported profile per host. | compute.md §9 | L | Yes |
| 23 · G-DDP-21 | Later vendor seat and managed install support for K1, K3, D12 and P1. | Decide admin deployment and entitlement separately from package trust, entry enablement and the local catalogue. | permissions.md §10 | L | Yes |

## 6 Confirmed contradictions between chapters

All eleven claims at research lines 1262–1282 are accounted for below. Eight findings stand as conflicts or
missing contracts, with qualifications. Three fail as written. D27, D30, D31 and D51 settle several alignment
questions without changing the product boundary.

| Research # | Ruling | Chapter evidence and effect |
|---|---|---|
| 1 | Refuted in the reviewed revision. | `needs/README.md:42` already points to Part 4. `research/requirements.md:1070,1271` confirms the headings of Parts 4 and 5. This was a brief pointer, corrected in `fa89e1f`. |
| 2 | Confirmed coverage conflict. | K75 in `kinds.md:2026` says OCR and handwriting are Covered. `kinds.md:1854` excludes PD from `inference@1`. `compute.md:996–1027` offers static inference and no OCR service. This refutes the proposed binding, without ruling out every custom recognizer. |
| 3 | Confirmed coverage conflict. | `apps/designcraft.md:400` and `apps/deckcraft.md:237,257` claim local inference or a local model for the named assistants. Neither host is listed at `kinds.md:1854`, and `compute.md:1016–1027` has no qualified translator or generator. Local manual review still fits. |
| 4 | Confirmed authority conflict. | `kinds.md:1758` promises refresh through a transfer link. `document-api.md:1239–1252` and `permissions.md:202–212` require one-time delivery of a confirmed value. `apps/deckcraft.md:184` requires fresh consent after reopen or transfer. The binding must enforce the one-use permission as declared. |
| 5 | Confirmed missing plan schema. | `kinds.md:1201` names the return type; `document-api.md:945–968` contains no `Imposition` type. `decisions.md:29` fixes the typed host-writer model, and `apps/designcraft.md:224–228` supplies field-level prose only. |
| 6 | Confirmed missing preview binding. | `kinds.md:1942` promises imposition with `Preview`. `ui.md:473,479–481` has a render feed for placement/entry/stack and no typed plan preview source. “Entry output” could include a host-rendered plan when that edge is defined. |
| 7 | Confirmed mismatch in the proposed route. | `apps/designcraft.md:366` pairs its write-back and editable placeholders with a pull-only connector (`kinds.md:1149–1157`) and atomic field (`document-api.md:799`). File export through a separate, picked staged sink already covers the vendor's local return. Native placeholders are an existing substrate and their catalogue binding remains absent. |
| 8 | Confirmed missing signing binding. | `kinds.md:2174` permits a command to start host signing and read status. `apps/pdfcraft.md:174–182` describes the intent, confirmation and native save. `document-api.md:1034–1049` has a generic registry without that operation's approved shape. |
| 9 | Confirmed undefined projection names. | `kinds.md:1073` uses `common::Structure` and `page::Contrast`. `document-api.md:618–627,945–968` has no such declarations. DA §6's `TagTreeRepair` is a concrete fix type and does not supply either read. |
| 10 | Refuted as a binding contradiction. | `ui.md:803–806` names common adoption slots and says the app plans own the final row. `apps/deckcraft.md:57–68` and `apps/pdfcraft.md:44–54` specify their extra surfaces. Those seams remain unverified. |
| 11 | Refuted for unsigned carrier. | `persistence.md:1024–1037` omits both app rows, and `persistence.md:353,361–363` settles the signed bundle example. `apps/pdfcraft.md:218–231` chooses the PDF sidecar and plain-PDF fallback. `apps/deckcraft.md:179–184` chooses a versioned native extension section. Add both to the qualification index. |

### Additional chapter mismatches relevant to the teardowns

| Finding | Chapter evidence and resolution |
|---|---|
| A · Stale tag-repair question | `apps/pdfcraft.md:360–361` says the common fix types cannot express a tag-tree edit. `decisions.md:38` and `document-api.md:572–576,594–605` give the repair type and exact review/apply rule. Add the missing typed attributes and evidence, and remove the stale objection. |
| B · Screen and print lists | `kinds.md:1652–1656,1674–1682` has distinct screen and plot lists. `sdk.md:1677` says the list is the same on screen, in print and in a plot. D20 requires a print/plot contract and D51 gives SDK ownership of the author surface. Express the plot path there and specify typed print paint. |
| C · Saved inline metrics | `kinds.md:1663–1668,1682` promises versioned ascent and descent. The canonical `MeasuredFallback` row in `persistence.md:286` stores size, baseline and accessible text only, with no equivalence rule. `apps/designcraft.md:452–453` needs the exact metrics for offline reflow. Specify a lossless representation or a proved recovery relation. |
| D · PDF provider and model offers | `apps/pdfcraft.md:38,63–69` lists a host OCR-model seam, omits `text.completion` and closes `asset.source` and standalone dictionaries. `kinds.md:1043,1129,1791,1794` does the reverse for those PDF claims. D27 makes the actual offer decisive. List the intended host-model resource separately from a package inference model. |
| E · Show tool binding | `apps/deckcraft.md:68` offers show ink through `tool.pointer`. `kinds.md:1881` binds `show@1` to element kinds only and `ui.md:763–764,814–829` defines editor tool slots and show audiences without a show gesture binding. A private show-scoped tool admission still needs a contract. |
| F · Command question types | `document-api.md:1079–1083` and `kinds.md:1320–1324,1872` give two core and two geometric question types. D45, D52 (`decisions.md:53,60`) require choice, node, text and number in core, with point, distance and angle gated by `prompts@1`. Apply that split to form-driven export and layout commands. |
| G · Open event | `kinds.md:1560–1565,1584,1594–1596` advertises `Opened` and delivery on reload. D24 and `00-spine.md:327–329` require zero entry calls during open even for enabled entries. If an open event is retained as data, define a subsequent admitted demand and test zero calls at open/reload. |
| H · Publication unit | `kinds.md:1210` and `adapter.md:430–433` promise atomic group publication for exporters. `permissions.md:643–654` defines a one-use destination and a file as the publication unit. One atomic container can implement group publication. Independent file targets need per-file outcomes and a specified failure relation. D26 keeps a document commit separate in either case. |

`kinds.md:1870` calls out multi-document edits under `workspace@1`.
`apps/designcraft.md:414–418` limits the cases in this study to separate commits when editing across documents.
`document-api.md:1233–1237,1272–1275` allows the extended scope to coordinate reads and separate writes,
with one write destination per transaction. The host must preserve that granularity.

DesignCraft's existing editor command confirms a useful single-document seam for IndexMatic parity. Its
raw argument and selected target still need a descriptor that enforces the declared revision and scope.
[Native hyperlink command][Native 5]

## 7 Sources

Access dates and claim-specific qualifications appear in §2. V02, V03 and V05 are 65bit-authored documentation
served by resellers. V20 and V42 could not be opened and support no confirmed claim. App source reads in the review
were confined to the local DesignCraft worktree to check native seams in the design. No builds were run.

[V01]: https://www.65bit.com/software/easycatalog/ "65bit Software, EasyCatalog"
[V02]: https://www.nousmedis.com/EasyCatalog/Downloads/Quick%20Start%20Guide.pdf#page=10 "65bit Software, EasyCatalog Quick Start Guide, tutorial 1"
[V03]: https://www.sepia.de/public/downloads/easycatalog/EasyCatalogManual_en_UK.pdf#page=60 "65bit Software, EasyCatalog User Guide, synchronization"
[V04]: https://www.65bit.com/docs/change-colour-text-thats-placed-field-specifier/ "65bit Software, character style in a field specifier"
[V05]: https://www.nousmedis.com/EasyCatalog/Downloads/EasyCatalog%20Manual.pdf#page=64 "65bit Software, EasyCatalog User Guide, positions and source update"
[V06]: https://www.65bit.com/software/easycatalog/modules/pagination-module/ "65bit Software, Pagination Module"
[V07]: https://www.65bit.com/easycatalog-2026-release-notes/ "65bit Software, EasyCatalog 2026 release notes"
[V08]: https://www.xmpie.com/products/creative-tools/ucreate-print/ "XMPie, uCreate Print"
[V09]: https://help.xmpie.com/uPlan/Latest/Help/en/Work_with_ADORs/Working_with_ADOR_Objects.htm "XMPie, Working with ADORs"
[V10]: https://helpx.adobe.com/indesign/desktop/automation-and-scripting/merge-data/add-and-edit-data-fields.html "Adobe, InDesign data merge fields"
[V11]: https://helpx.adobe.com/indesign/desktop/print/print-booklets/booklet-printing-settings.html "Adobe, InDesign booklet settings"
[V12]: https://helpx.adobe.com/indesign/desktop/language-and-proofing/glyphs-characters-and-expressions/create-and-insert-math-expressions.html "Adobe, Create math expressions"
[V13]: https://indiscripts.com/blog/public/scripts/fr_IndexMatic3-Manual.pdf#page=80 "Indiscripts, IndexMatic 3 manual, InDesign output"
[V14]: https://www.teacupsoftware.com/wp-content/uploads/2015/12/DataLinker_Documentation.pdf#page=4 "Teacup Software, DataLinker manual"
[V15]: https://zevrix.com/user-guides/inpreflight-3/links/ "Zevrix, InPreflight links"
[V16]: https://zevrix.com/inpreflight/ "Zevrix, InPreflight"
[V17]: https://help.redokun.com/article/8-how-to-translate-indesign-file "Redokun, Translate an InDesign document online"
[V18]: https://www.axaio.com/doku.php/en:products:madetotag:keyfeatures "axaio, MadeToTag key features"
[V19]: https://helpcenter.woodwing.com/hc/en-us/articles/360041448831-Components-that-are-added-to-InDesign-by-Studio-for-InDesign "WoodWing, Studio for InDesign components"
[V20]: https://www.think-cell.com/en/product/dataautomation "think-cell, data automation, page unavailable for inspection"
[V21]: https://pptproductivity.com/pricing "PPT Productivity, pricing"
[V22]: https://www.brightcarbon.com/brightslide/brightslide-features-on-windows-and-mac/ "BrightCarbon, BrightSlide feature matrix"
[V23]: https://help.mentimeter.com/en/articles/1720503-add-and-present-mentimeter-slides-in-the-powerpoint-add-in "Mentimeter, add and present slides in PowerPoint"
[V24]: https://help.thenounproject.com/hc/en-us/articles/115010360407-Vector-Options-SVG-EMS-etc "Noun Project, vector options"
[V25]: https://www.drawio.com/docs/integrations/microsoft/powerpoint-diagrams/ "draw.io, PowerPoint diagrams"
[V26]: https://help.lucid.co/hc/en-us/articles/13386651856660-Install-Lucid-add-ins-for-Microsoft-Word-PowerPoint-and-Excel "Lucid, Microsoft add-ins"
[V27]: https://support.upslide.net/hc/en-us/articles/360015592579-How-to-export-charts-tables-and-text-from-Excel-to-PowerPoint "UpSlide, linked export and updates"
[V28]: https://support.upslide.net/pages/release-notes "UpSlide, release notes"
[V29]: https://support.upslide.net/hc/en-us/articles/11212972252316-How-to-use-the-Excel-Link-Manager "UpSlide, Excel Link Manager"
[V30]: https://plusai.com/ai-powerpoint-maker "Plus AI, PowerPoint add-in"
[V31]: https://www.classpoint.io/ "ClassPoint, features"
[V32]: https://cdn.enfocus.com/manuals/ReferenceGuide/PP/24/enUS/pdf/PitStopReference.pdf "Enfocus, PitStop Pro reference, report, font, global change, spot and overprint sections"
[V33]: https://www.enfocus.com/en/pitstop-pro/whats-new "Enfocus, PitStop Pro release highlights"
[V34]: https://community.adobe.com/announcements-8/sandbox-protected-mode-becoming-mandatory-macos-oct-2026-windows-dec-2026-1642190 "Adobe, Protected Mode rollout announcement"
[V35]: https://www.enfocus.com/en/pitstop-server "Enfocus, PitStop Server"
[V36]: https://support.allyant.com/support/solutions/articles/156000020210-correcting-a-generated-table-table-layout-tagging-table-components-cl-pdf- "Allyant, CommonLook table scope and editing"
[V37]: https://support.allyant.com/support/solutions/articles/156000020212 "Allyant, CommonLook presentation-table remediation"
[V38]: https://allyant.com/commonlook-accessibility-suite/cl-pdf-validator/ "Allyant, CommonLook PDF Validator"
[V39]: https://appligent.com/docs-redax "Appligent, Redax user documentation"
[V40]: https://helpx.adobe.com/content/dam/help/en/pdf/acrobat_reference.pdf#page=159 "Adobe, Acrobat DC reference, OCR output modes"
[V41]: https://helpx.adobe.com/acrobat/desktop/create-documents/scan-documents-to-pdfs/recognize-text.html "Adobe, recognize text in scanned documents"
[V42]: https://helpx.adobe.com/acrobat/kb/is-ocr-or-text-recognition-available-in-acrobat-std-dc.html "Adobe, Acrobat Standard OCR, page unavailable for inspection"
[V43]: https://helpx.adobe.com/acrobat/desktop/view-and-navigate-pdfs/change-how-pdfs-are-displayed/grids-guides-measurements-pdfs.html "Adobe, Acrobat measurement and snapping"
[V44]: https://evermap.com/autobatch.asp "EverMap, AutoBatch"
[V45]: https://helpx.adobe.com/sign/web/settings-configuration/digital-signatures/overview.html "Adobe, Acrobat Sign digital signatures"
[V46]: https://www.quite.com/docs/qi6/en/qi6_getting_started.pdf "Quite Software, Quite Imposing Plus 6 manual"
[V47]: https://www.quite.com/imposing/features.htm "Quite Software, edition feature matrix"
[V48]: https://support.upslide.net/hc/en-us/articles/201919278-How-to-resolve-warnings-when-updating-Excel-links "UpSlide, refresh source identity and warnings"
[V49]: https://zevrix.com/user-guides/inpreflight-3/ "Zevrix, InPreflight installation and requirements"

[Native 1]: /home/ash/Projects/artCraft/work/plugin-system/plugins-designcraft/crates/doc/src/xref.rs:19
[Native 2]: /home/ash/Projects/artCraft/work/plugin-system/plugins-designcraft/crates/doc/src/datamerge.rs:170
[Native 3]: /home/ash/Projects/artCraft/work/plugin-system/plugins-designcraft/crates/doc/src/edit.rs:896
[Native 4]: /home/ash/Projects/artCraft/work/plugin-system/plugins-designcraft/crates/engine/src/cmd/datamerge.rs:617
[Native 5]: /home/ash/Projects/artCraft/work/plugin-system/plugins-designcraft/crates/engine/src/cmd/interactive.rs:13
