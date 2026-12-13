# AP9 · Second sources for MailCraft, GridCraft and WordCraft

13 December 2026, 14:40 UTC · Planning evidence only. No plugin was downloaded, installed or run. No GPL code or vendor SDK was read.

**Decision: reopen nothing.** None of the three hosts has a family of 5 or more independent products that no chapter operation serves. Seventeen `missing:` operations appear, each in exactly one product. The largest clusters are below the threshold:

- 4 MailCraft products need stored-message structure beyond the admitted fields.
- 3 MailCraft products need folder-pane chrome.

The pattern that does reach 5 products is **remote or local language services**: TB16, TB17, LC19, LW10 and LW11. Those operations exist (`net::Fetch`, `local::Connect`), and the core gate refuses them ([permissions §2](../../../permissions.md#network), RULES 16). So they count as blocked, not as a gap in the operation set.

| Host | Source | Cases | paper | named loss | blocked | Decision |
|---|---|---:|---:|---:|---:|---|
| MailCraft | [Thunderbird add-ons](mailcraft.tsv) | 20 | 6 | 8 | 6 | Keep the host plan. Add four stored-message items and two folder-pane items as watch items. Keep Send, sync and account providers closed. |
| GridCraft | [Calc extensions](gridcraft.tsv) | 20 | 9 | 7 | 4 | Keep the host plan. The 6 function products all fit `table.function`. Note that GridCraft offers no `inference@1`, so LC19 has no local subset there. |
| WordCraft | [Writer extensions](wordcraft.tsv) | 20 | 10 | 6 | 4 | Keep the host plan. Its three new gaps (template link, media playback, external toolchain) each appear once. |
| **All** | | **60** | **25** | **21** | **14** | |

## Sample and overlap

**MailCraft, excerpt.** addons.thunderbird.net returned HTTP 403 to both automated readers on 13 Dec 2026. The listing page and an item page were tried. So all 20 rows are **excerpt** reads: search-index summaries of the item, version or review pages, often from mirrors on addons.mozilla.org or localized routes. Each row cites the URL the index returned.

Eight of AP2's ten candidates are kept: Quicktext, CardBook, ImportExportTools NG, Send Later, FiltaQuilla, Owl for Exchange, Manually Sort Folders, and Mail Merge as its Mail Merge P fork. Provider for Google Calendar and Nostalgy++ were replaced by add-ons with distinct workflow shapes.

**GridCraft and WordCraft, full.** I read the extensions.libreoffice.org listings for the Calc and Writer tags, sorted by downloads (three pages of 30 per tag). I then read the description section of each chosen item page over HTTPS (40 pages, all HTTP 200). LW03 LireCouleur's item page has no description, so that row uses the listing card and is marked excerpt.

Selection is purposive, not random. From the top 90 per tag I skipped:

- templates, dictionaries, palettes and guides;
- items used for the other host;
- near-duplicates.

I then chose for spread of kinds. AP2 candidates kept: GridCraft Numbertext and MultiFormatSave; WordCraft LanguageTool, Zotero, Writer2LaTeX, Template Changer and AltSearch.

**Exact-name overlap with every product table: 0 of 60.** I compared all 60 names against the 2,400 rows of `target/research/selected-products.tsv`. Every study is in that file at 100 rows each. Substring hits were checked by hand:

| Row | Matching study row | Verdict |
|---|---|---|
| TB16, LW01 | WC003 LanguageTool for Microsoft Word | Same vendor product family on another host. Counts as identity overlap. |
| LW07 | WC021 Zotero Word Plugin | Same reference-manager family, unofficial integration. Counts as identity overlap. |
| TB06 | PD141 Mail Merge and Email PDF Files | Different product |
| LC08 | MC005 Remove Duplicates, PD135 Remove Duplicate Comments | Different products |
| LC12 | NC054 Import CSV | Different product |
| LC11 | GC110 Mini Calendar and Date Picker | Different product |

Identity overlap is therefore 1 of 20 for MailCraft (TB16), 0 of 20 for GridCraft and 2 of 20 for WordCraft (LW01, LW07). All are within AP2's limit of 3. LanguageTool appears in both this MailCraft sample and this WordCraft sample. The family counts below count it once per host.

## Families

Counts come from column `family` (4) and column `feasibility` (12) of each TSV. Rerun them with `cut -f4` or `cut -f12 <host>.tsv | sort | uniq -c`.

| Host | Families (cases) |
|---|---|
| MailCraft | message-maintenance 4 · compose-content 3 · navigation-view 3 · account-provider 2 · archive-io, contacts, merge, proofing, rule-extension, scheduled-send, search, translation 1 each |
| GridCraft | functions 6 · range-transform 4 · import 3 · ai, audit, chart, devices, export, runtime, widget 1 each |
| WordCraft | export 2 · formatting 2 · object-insert 2 · proofing 2 · translation 2 · ai, citation, computed-object, find-replace, import, media-assist, object-batch, ocr, statistics, templates 1 each |

Permission families over the 60 rows:

| Family | Rows |
|---|---:|
| document.edit | 23 |
| network | 13 |
| files | 13 |
| document.read | 12 |
| none | 8 |
| local-service | 7 |
| background, clipboard, devices, media.read, native, ui.replace | 1 each |

## What the second sources add

Each trace below runs from source evidence to workflow, operation, seam and permission. Tests and mappings are **hypotheses**. Seams are `seams.tsv` IDs. All 63 seam references were checked offline (`git --no-lazy-fetch show <rev>:<path>`, then a symbol match), and all 63 matched at their pinned revisions:

- GridCraft at `607466faeaf4`, which is also the current HEAD of `work/main/gridcraft`.
- MailCraft at `fc280110faa7`. The current HEAD of `work/main/mailcraft` is `2d634e46f897`; the pin was not moved.
- WordCraft at `286aa1442625`.

| Observation | Cases | Operation and seam | Verdict |
|---|---|---|---|
| **Stored-message structure edits.** Rewrite headers or source, compare a hidden message ID, detach attachments, choose a sent-copy folder. The Outlook study has no duplicate-removal row. | TB07, TB08, TB10, TB19 | `missing:raw-message-rewrite`, `missing:header-projection`, `missing:attachment-detach`, `missing:draft-copy-folder`. Seams MA-42 `view_source`, MA-40 `matches_in`, MA-43 `remove_attachment` (native) and MA-03 `save_draft`. | 4 products, below 5. The MailCraft plan's admitted-field projection (§3) is the reason they are named losses. Watch item for the MailCraft host plan. |
| **Folder-pane chrome.** Custom folder order, folder tabs, a replacement conversation reader. | TB12, TB14, TB13 | `missing:folder-pane-order`, `missing:folder-tab-bar`. TB13 fits `ui.bind_replacement` with MA-11 `conversation`. | 2 missing, 3 products. MailCraft offers no folder-pane slot. Watch item. |
| **Rule extension.** Plugin-defined conditions and actions inside native filters. | TB04 | `missing:rule-action-provider`. Local subset `hook.event` on MA-24 `run_on`. | 1 product. The Thunderbird WebExtension reference index lists 52 namespaces and none is `filters` (full read, [index](https://webextension-api.thunderbird.net/en/latest/)). This agrees with leaving rule extension out of the first kit. |
| **Spreadsheet functions with new dependency edges.** A cell picture result, and a count by cell style that must refresh on a style change. | LC02, LC03 | `missing:cell-image-result`, `missing:style-dependency`. GC-25 `spill_is_blocked`, GC-24 `cells_changed`, GC-39 `format_cells`. | 1 each. Four other function products (LC01, LC04, LC05 and the refused LC06) fit `table.function` as specified. LC06 needs `async@1` and the network. |
| **In-cell Python.** | LC18 | `missing:python-runtime` (already in 2 GridCraft join rows), `missing:package-install`. GC-34 `fn set` is the native Python cell. | 3 products across studies, below 5. |
| **Template link, playback while typing, external toolchain.** | LW15, LW14, LW04 | `missing:template-link` (WC-15), `missing:media-playback-control` (WC-19 offers read-aloud only), `missing:external-toolchain-run` (WC-24). | 1 each. |
| **Language services.** Proofing, translation and model-based editing through remote or local model servers. | TB16, TB17, LC19, LW10, LW11 (LW12 drops its online engines) | `net::Fetch`, `local::Connect`, refused by the core gate. Local subset `inference@1` with `asset.model` is offered by MailCraft and WordCraft, not GridCraft (`missing:gridcraft-inference-offer`). | 5 products, served but refused. This does not trigger the decision rule. It is the clearest demand signal for the owner's later network and local-service decision. |

## Hard counterexample

Nine Thunderbird and LibreOffice products need a remote service for their principal operation:

| Row | Product | Service |
|---|---|---|
| TB05 | CardBook | CardDAV |
| TB16 | LanguageTool | Default cloud service |
| TB17 | Magic Translator | Translation engines and LLMs |
| TB18 | TbSync | CalDAV, CardDAV and ActiveSync |
| TB20 | Owl for Exchange | Exchange web access |
| LC06 | Stock Picker | Online quotes |
| LC13 | QueryConnector | Database server |
| LW11 | PageTranslate | Online translation engines |
| LW20 | GeoMap | Online map service |

TB03 Send Later needs transport plus the native Send authority, which the MailCraft plan closes (MA-04, MA-22).

Seven rows use `local::Connect` or `device.connect`: TB16, TB17, LC13, LC19, LC20, LW07 and LW10. All 14 blocked rows say what a refusal must leave. Ten name a local subset:

| Row | Local subset |
|---|---|
| TB03 | Next-time proposal |
| TB05 | vCard preview |
| TB16, TB17 | `inference@1` with a packaged model |
| LC06, LC20 | Picked-CSV import |
| LC13 | File-based source |
| LW07 | CSL-JSON `cite.source` |
| LW10, LW11 | Packaged model |

Four rows have no local subset: TB18, TB20, LC19 (GridCraft has no inference offer) and LW20.

## What I could not verify

- **Thunderbird add-on pages were not opened**, because of HTTP 403. Descriptions, version numbers, compatibility and user counts come from index summaries that mix locales and release dates. Several summaries show stale versions. TB10's current product name ("Attachment Extractor" or "…Continued") is uncertain.
- **LibreOffice entries:**
  - The pages state what each extension does. I did not confirm current function or compatibility with current LibreOffice.
  - Java, native-library and external-program needs (LW04, LW06, LW08, LW13, LC15) are taken from the pages. The Craft projection assumes a Wasm or packaged-model port; that is a hypothesis.
  - The selection was purposive, from the first 90 download-sorted items per tag.
- **Operation names were checked by text search**, not semantic review. All 49 distinct non-`missing:` names occur in sdk, kinds, ui, compute, document-api, permissions, persistence or engine. `Edit::*` and `Read::*` are the §7.5 Text methods. Whether each mapping is the best operation still needs the joins review protocol: two blind reviewers on 10 rows.
- **No test was run.** Every test and null outcome is a paper hypothesis. Feasibility `paper` means the chapters define the operations. It does not mean the host offers them today.
- `xtask joins` and `xtask seams` were not run. These TSVs are not join files; seams were checked with direct `git show`.
