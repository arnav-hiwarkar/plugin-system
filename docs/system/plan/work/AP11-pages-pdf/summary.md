# AP11 · Second sources for DesignCraft, DeckCraft and PdfCraft

13 December 2026, 14:55 UTC · Planning evidence only. No plugin, script or add-on was downloaded, installed or run. No GPL code, vendor SDK or developer reference was read for the rows.

**Decision: reopen nothing.** No host has a family of 5 or more independent products that no chapter operation serves.

- Twenty-nine `missing:` operations appear. Six are new names: [`annotation-rich-text`](pdfcraft.tsv), [`deckcraft-image-inference-offer`](deckcraft.tsv), `measure-scale-write`, `optional-content-projection`, `pdf-image-recompress` and `system-print-driver`. Each appears in one row.
- The other 23 already exist in `joins/` or earlier work. The most repeated is `missing:named-style-apply` (2 rows here, 6 files before).
- The only family that reaches 5 products is again **remote model services** on DeckCraft: GS02, GS06, GS07, GS09, GS19 and GS20 (6 products). Their operations exist (`net::Fetch`, `inference@1`), and the core gate refuses them ([permissions](../../../permissions.md), RULES 16). So they count as blocked, not as a gap in the operation set. This is the same result AP9 found for MailCraft, GridCraft and WordCraft.
- PdfCraft's six bookmark tools (PX01, PX02, PX16, PX18–PX20) come from **one vendor**, so they are not independent products. They are also served: `tx.items_patch` and `tx.set_many` work on the outline nodes in the [PdfCraft plan §3](../../../apps/pdfcraft.md#3-document-api), seam PD-13. The existing study already has 11 bookmark products (PD001, PD013, PD014, PD149, PD150, …).

| Host | Source | Cases | paper | named loss | blocked | Decision |
|---|---|---:|---:|---:|---:|---|
| DesignCraft | [Scribus wiki scripts](designcraft.tsv) | 20 | 13 | 7 | 0 | Keep the host plan. Two style rows confirm `missing:named-style-apply`. External toolchains (SB04, SB06) stay refused. |
| DeckCraft | [Slides Marketplace add-ons](deckcraft.tsv) | 20 | 5 | 6 | 9 | Keep the host plan. Note that the `inference@1` offer is text-only (GS02). Three rows repeat vendors already in the DeckCraft study (see overlap). |
| PdfCraft | [PDF-XChange Editor V11 tools](pdfcraft.tsv) | 20 | 10 | 9 | 1 | Keep the host plan. Add layers (OCG) and scale writing as watch items. Plugin plugins are not a usable source; see below. |
| **All** | | **60** | **28** | **22** | **10** | |

## Sample

Each population was a listed page, read on 13 Dec 2026. The order came from `shuf --random-source=<(yes <seed>)` with seeds `AP11-1213-scribus`, `AP11-1213-slides` and `AP11-1213-pdfx`. I took draws in order and replaced a draw only by the rule given for its host. Population files and draw orders are in `~/.cache/AP11-1213/` (scratch, not committed).

**DesignCraft · Scribus.** wiki.scribus.net now sits behind a proof-of-work bot challenge. I did not solve it.

- I read the Internet Archive capture of `Category:Scripts` from 2025-10-17 (`20251017001154`). It lists 102 members.
- I removed 19 pages that are API references, tutorials, meta pages or a user page, which left a population of **83**.
- Draws 15 (Color Chart) and 18 (Script Resize selected objects) have no prose, only code, so they were replaced by draws 21 and 22.
- Each row cites the archived capture I read. The live URL is the same path without the `web.archive.org/web/<stamp>id_/` prefix.

**Clean room for Scribus.** These wiki pages embed GPL script source inline.

- After the first 12 draws were displayed, my extractor removed every `<pre>`, `<code>` and highlight block before display, so only prose was read.
- For draws 7 and 8, the first 700 characters that I displayed before the change included a GPL licence header and a few lines of script. None of it was used.
- Rows describe what each page's prose says the script does.

The brief also names Scribus plug-ins and the manual. `Help:Manual` has no archive capture (404) and the live wiki is challenged, so **plug-ins are not sampled**. The sample is scripts only.

**DeckCraft · Google Slides.** The population was the Marketplace category page `works-with-slides`, which served **103** unique app links in its default order.

- I read each drawn listing over HTTPS: overview, works-with list, user count and listing date. All returned HTTP 200.
- Four draws were replaced because the listing describes no Slides workflow:
  - Canva: Gmail, Drive and Calendar only.
  - Loom: smart chips in Docs.
  - Miro: Slides content into Miro, which is the reverse direction.
  - Insert icons for Sheets: Sheets only.
- Replacements were the next draws in order. The final 20 are draws 1–8, 11–13, 15–21, 23 and 24.

**PdfCraft · PDF-XChange Editor.** AP2 warned that this source has no ten independent add-ons. That holds:

- The vendor's knowledge base lists about five plugins: two OCR engines, Markdown to PDF, SharePoint and spell check. That is a search excerpt, ([KB 572](https://www.pdf-xchange.com/knowledgebase/572-What-are-the-Plugins-in-PDF-XChange-Editor)).
- The V11 Preferences › Plugins page (full read) does not list them.

So, as the brief says, the population is the editor's **tools**:

- I took entries 53–209 of the V11 manual contents (`hmcontent.html`, 318 entries).
- I removed section headers and pure navigation (Undo and Redo, comment list and display, shortcut menu), which left **144**.
- The first 20 draws were all usable, and every page was read in full.

These are **features of one product**, not independent products. That limits what this source can show (see below).

## Overlap with every product table

**Exact-name overlap: 0 of 60.** All 60 names were compared case-insensitively with the 2,400 rows of `target/research/selected-products.tsv`. Substring and vendor hits were checked by hand:

| Row | Matching study row | Verdict |
|---|---|---|
| GS14 Grackle Slides | DK013 Grackle WCAG Checker | Same vendor, same host. Identity overlap. |
| GS16 Pear Deck | DK091 Pear Deck Add-in | Same vendor, same host. Identity overlap. |
| GS18 Tableau | DK049 Tableau for Microsoft 365 | Same vendor, same host. Identity overlap. |
| GS11 Adobe Creative Cloud | WC121 Adobe Creative Cloud for Word and PowerPoint | Same vendor family on Office. Identity overlap. |
| GS10 Mail Merge | PD141 Mail Merge and Email PDF Files | Different product |
| GS07 Slides Translator | DK019 SYSTRAN Translator | Different product |
| GS03 Draw Diagrams | GC108, WC079 draw.io; DK102 Lucidchart | Different products |
| SB06 Imagemagick Imposition | DC016 ProWORX Imposition, ST121 Imposition Wizard | Different products |
| PX01, PX16, PX15, PX10 | PD014/PD149, PD150, PD158, PD010/PD142 | Same workflow, different product. Not identity. |

Identity overlap by host:

- **DeckCraft: 4 of 20**, three of them against the DeckCraft study itself. This exceeds the limit of 3 that AP9 applied.
- DesignCraft: 0 of 20.
- PdfCraft: 0 of 20.

AP2's rejection rule is on exact names (more than 3 of 10), so the Slides source stands. GS14, GS16 and GS18 still add no independent evidence. Without them, DeckCraft is 17 cases: 4 paper, 6 named loss, 7 blocked. No decision changes.

## Families

Counts come from column `family` (4) and column `feasibility` (12) of each TSV. Rerun them with `tail -n +2 <host>.tsv | cut -f4 | sort | uniq -c`, and likewise `cut -f12`.

| Host | Families (cases) |
|---|---|
| DesignCraft | object-transform 2 · styles 2 · text-cleanup 2 · batch-place, chart, data-connect, document-generate, generated-art, guides, imposition, import, import-place, layout-generate, merge, proofing-marks, text-transform, typography 1 each |
| DeckCraft | generative-ai 4 · equation 3 · merge 3 · accessibility, ai-analysis, audience-interaction, batch-place, brand-assets, diagram, fonts, live-data-embed, object-arrange, translation 1 each |
| PdfCraft | outline 6 · annotation 3 · page-organize 2 · document-metadata, export, layers, measurement, optimize, os-integration, page-geometry, portfolio, proofing 1 each |

Permission families over the 60 rows (a row can name several):

| Family | Rows |
|---:|---:|
| document.edit | 38 |
| files | 15 |
| network | 9 |
| document.read | 8 |
| native | 2 |
| document.propose | 2 |
| local-service | 1 |
| none | 1 |

## What the second sources add

Seams are `seams.tsv` IDs or `new:<app>@<rev> <path> <symbol>`. All 43 distinct seam references were checked offline with `git --no-lazy-fetch show <rev>:<path>` and a symbol match. All 43 matched:

- DesignCraft `3352c3c78dcb`.
- DeckCraft `720c81d951b5`, which is also HEAD of `work/main/deckcraft`.
- PdfCraft `80acbd07015b`, which is also HEAD of `work/main/pdfcraft`.

Eleven are new symbols:

- DesignCraft: `paste_image.rs fn place(`, `guides.rs fn create_guides(` and `file/new.rs fn new_document(`.
- PdfCraft `edit.rs`: `MovePages`, `RotatePages`, `ReplacePages`, `AddBookmark`, `RenameBookmark`, `MoveBookmark`, `SetInfo` and `SetMeasurementScale`.
- PdfCraft also: `organize/src/lib.rs replace_pages`, `organize/src/labels.rs PageLabels` and `optimize/src/images.rs downsample_bits`.

Tests and mappings are **hypotheses**.

| Observation | Cases | Operation and seam | Verdict |
|---|---|---|---|
| **Scribus scripts are mostly small story and frame edits.** Clean-up, dashes, scrambling, unflip, image alignment, guides. | SB02, SB05, SB11, SB14, SB20, SB22 | `Edit::rewrite` (DC-05), `tx.set_many` (DC-16), `create_guides` | Paper. The Scribus source confirms the InDesign study's command-heavy shape. It adds no new family. |
| **Named styles from a script.** Frame-style presets and paragraph-style application. | SB09, SB16 | `missing:named-style-apply` (DC-17) | Already a gap in 6 earlier join files. This source adds 2 more products and no new name. The DesignCraft plan already lists style create and apply as app commands (`style.paragraph.apply`). Promote them to a chapter operation when the style family is written. |
| **External toolchains.** A Pandoc writer and a shell imposition script on exported images. | SB04, SB06 | `missing:external-toolchain-run`, `missing:host-imposition-plan-consumer` | 2 products. Both have a packaged subset (Markdown importer; `FamilyPlan::Imposition` with DC-32). |
| **Font-aware text replacement.** Ligatures only where the font has the glyph. | SB19 | `cx.fonts`, `Edit::rewrite`, `missing:glyph-cluster-coverage` | 1 product. The name already exists in three earlier join files. |
| **Image generation needs an image model offer.** | GS02 | `missing:deckcraft-image-inference-offer` | DeckCraft offers `inference@1` for `text.completion` and `job` "for offline text work" ([deckcraft §2](../../../apps/deckcraft.md#extension-offers)). One product. Even a packaged image model has no slot today. |
| **Equations as editable objects.** | GS05, GS12, GS17 | `element.object`, `baseline@1` | 3 products. All paper. Each listing stresses re-editing from the stored source, which the object kind keeps. |
| **Merge into slides.** | GS08, GS10, GS15 | `data.connector`, `job`, `batch@1`, `missing:staged-personalized-deck-generation`, `missing:sealed-record-slot-expansion` | 3 products, all named loss on existing names. The email send in GS08 and GS10 is refused (`missing:remote-email-dispatch`). |
| **PDF layers (optional content).** | PX09 | `missing:optional-content-projection` | New name, 1 tool, and no study product covers it. PdfCraft already reads layers in its script engine (`crates/js/src/ocg.rs get_ocgs`). Watch item for the PdfCraft node table. |
| **Writing a measurement scale.** | PX12 | `page.measure_scale()` reads; `missing:measure-scale-write`; native `SetMeasurementScale` | 1 tool. The host has the native edit, so exposing it is cheap. Watch item. |
| **Rich text in comments; image recompression; portfolios.** | PX11, PX05, PX10 | `missing:annotation-rich-text`, `missing:pdf-image-recompress`, `missing:bounded-portfolio-membership-projection` | 1 each. Recompression has a native optimizer (`downsample_bits`). A plugin would stage a copy, not rewrite streams. |
| **A system print driver.** | PX08 | `missing:system-print-driver` | Out of scope for a plugin. Blocked, with no local subset. |

## Hard counterexample

**Brief:** a Slides add-on that inserts live spreadsheet data and refreshes it when the deck opens.

None of the 20 sampled add-ons does exactly this:

- GS18 Tableau refreshes images from a hosted service.
- GS08, GS10 and GS15 merge spreadsheet rows once into new output.

A targeted search found **Refresh Charts Button** ([listing](https://workspace.google.com/marketplace/app/refresh_charts_button/292315997402), full read). Its one-line description reads: "refresh all the charts in your Google Slides presentation with a single click". That is a manual refresh, not one on open.

The Apps Script triggers guide ([triggers](https://developers.google.com/apps-script/guides/triggers), full read) supports a refresh on open only in part:

- `onOpen(e)` runs when an editor opens a presentation.
- Simple triggers cannot use services that need authorization and stop after 30 seconds.
- Editor add-ons sometimes run `onOpen` "in a no-authorization mode".

So even the source platform does not plainly offer a refresh of another file on open (public, excerpt of the relevant passages).

**DeckCraft verdict: block the live remote part and keep a local subset.**

| Part | DeckCraft answer |
|---|---|
| Pull from a hosted spreadsheet | Blocked: `network` is refused (D67, RULES 16). `missing:hosted-dashboard-refresh` and `missing:persistent-native-table-link-and-joint-refresh` already name it in `joins/deckcraft.tsv`. |
| Bind local data to a chart | Paper. `data.connector` (DK slot "Chart grid source refresh") pulls keyed rows from a picked local CSV or workbook file into `element.chart` through DK-08 `chart_data`. The host keeps the snapshot as the offline value. |
| Refresh | Paper on the user's Refresh (`data.connector` contract; D88). Unattended refresh needs a saved location (D64) and a `hook.timer` that the user started in this session. |
| Refresh on open | Not offered. Opening runs nothing (D24). The Opened event arrives at the first admitted demand of the session (X-011), and the DeckCraft `hook.event` slot lists committed deck changes only. Name it `missing:deckcraft-opened-event-slot` if the owner wants on-open refresh from a saved location. |

Test for the local subset: a picked CSV with rows Q1=10 and Q2=20 bound to a chart, then the file edited so Q2=25, then Refresh. Require the chart to show 25 in one undo step with series keys unchanged. Cancelling mid-pull must leave 20. A do-nothing plugin leaves 20; a constant connector shows its own constant.

## What I could not verify

- **Scribus wiki live pages were not opened** because of the proof-of-work challenge.
  - Every Scribus row is an archived capture from 2024-04 to 2026-02. Current page text may differ.
  - Archived pages show what a script was meant to do, not whether it runs in current Scribus. Several pages say they were tested on 1.3 or 1.4.
  - Scribus plug-ins and the manual were not sampled.
- **Scribus code blocks were not read** on purpose. Where a page's prose is thin (SB03, SB11, SB16), the row rests on one or two sentences.
- **Marketplace listings** are vendor marketing text. Each row takes the workflow as the listing states it. I did not install, open the permissions tab or check behaviour. Listing dates run from 2023-03 to 2026-12, and user counts were not used.
- **PDF-XChange** rows are built-in features of one product. Counts by family there measure one vendor's menu, not market spread, so they cannot trigger the 5-product rule either way. The plugin list comes only from a search summary of the knowledge base.
- **Operation names were checked by text search**, not semantic review. All 45 distinct non-`missing:` names occur in sdk, kinds, ui, compute, document-api, permissions, persistence or engine. `Edit::*` and `Read::*` are the §7.4–§7.10 family methods (`pub fn place`, `rewrite`, `layout`).
  - Several rows use host-plan app commands (page reorder, bookmark edits) through `command`. Those are classified in the PdfCraft and DesignCraft plans but not named in a chapter.
  - The joins review protocol (two blind reviewers on 10 rows) was not run.
- **No test was run.** Every test and null outcome is a paper hypothesis. `paper` means the chapters define the operations and the host plan offers the kind. It does not mean the host offers them today.
- `xtask joins` and `xtask seams` were not run. These TSVs are not join files. Seams were checked with direct `git show`.
