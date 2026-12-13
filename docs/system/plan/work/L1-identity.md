# L1 identity and duplicate reduction

## Method and counts

Read `W03-duplicates.tsv` and the 2,400 rows in `selected-products.tsv`, joined on stable IDs. Kept an identity merge only when a publisher page or repository relationship established the same product. A common publisher, directory, bundle page, or overlapping workflow alone was insufficient. Publisher links in the tables are the reviewer evidence; pair IDs refer to the input records.

| W03 class | Before | After reduction | Decision |
|---|---:|---:|---|
| same-study-name | 3 | 1 actionable identity merge; 2 retained | One forked repository pair is one product; two same-label pairs remain separate implementations |
| kind-inconsistency | 15 | 7 corrected; 8 retained | Seven VectorCraft rows are publisher-identified plugins; the others are host-specific or false conflicts |
| bundle-member | 30 | 0 confirmed double counts | Retained all 30: evidence identifies separately offered tools or distinct operations, not a selected bundle counted alongside its member |
| cross-study-name | 219 | 219 portability edges → 131 connected product groups before alias additions | Expected multi-host products; keep one workflow row per study |
| same-source-different-name | 6,024 | 16 candidate pair rows in 16 confirmed single-product alias groups; 6,008 retained as non-alias candidates | 137 repeated-source groups account for 6,147 raw URL co-occurrences; after 123 exact-name cross-study overlaps, W03 marks 6,024 as different-name candidates |

The 16 alias groups include one 3-study product (17 possible identity pair relationships total); one exact-name edge was already counted among the 219 cross-study-name candidates. `L1-portability.tsv` groups the 219 expected cross-study name matches and the 16 publisher-confirmed aliases. It has 144 connected product groups after adding aliases; this group count is by connected identity, not by pair count. The `same-source-different-name` class does not imply duplicate products.

## Same-study name candidates

| IDs | Resolution | Evidence |
|---|---|---|
| AC109, AC110 | merge identity only; preserve both workflows; fork link establishes anoldasgupta repository is a fork of markknol repository | [fork relationship](https://github.com/anoldasgupta/flash-jsfl-tools) · [upstream project](https://github.com/markknol/flash-jsfl-tools) |
| MC017, MC019 | retain as separate implementations; independent GitHub repositories and owners; same generic project label is not product identity | [Matthieu Huguet repository](https://github.com/matthieuhuguet/substance-designer-mcp) · [Catalin Enache repository](https://github.com/catalin-enache/substance-designer-mcp) |
| TC119, TC120 | retain separately; exact alias not proven; elliezu GitHub project and jwang47 Glama server have distinct publisher identities and tool surfaces | [Elliezu repository](https://github.com/elliezu/SubstancePainterMCP) · [jwang47 Glama listing](https://glama.ai/mcp/servers/jwang47/substance-painter-mcp) |

## Kind conflicts

| IDs | Resolution | Publisher evidence |
|---|---|---|
| AE050, NC092 | retain; unrelated products. AutoFill 2 is an After Effects product; OneTastic Auto-fill is a spreadsheet macro | [AE050](https://aescripts.com/autofill/) · [NC092](https://getonetastic.com/macro/EEBBAC574A1C4D3BAF830E688FEB93C2) |
| DK041, GC090 | retain host-specific rows. think-cell charting/reporting in PowerPoint versus Excel data source workflow | [DK041](https://www.think-cell.com/en/resources/manual/manage-data-links) · [GC090](https://www.think-cell.com/en) |
| DK064, GC094 | retain host-specific rows. UpSlide deck reporting versus linked Excel data workflow | [DK064](https://powerpointaddins.com/table) · [GC094](https://upslide.com/features/link-excel-powerpoint/) |
| DK079, WC050 | retain host-specific rows. PageProof has Office add-in workflows in PowerPoint and Word | [DK079](https://powerpointaddins.com/table) · [WC050](https://help.pageproof.com/en/articles/11011242-creating-a-proof-directly-from-microsoft-word-excel-or-powerpoint) |
| LC108, PC007 | retain host-specific rows. Luminar has Lightroom round-trip and Photoshop plugin operations | [LC108](https://havecamerawilltravel.com/workflow/install-luminar-lightroom-plugin/) · [PC007](https://skylum.com/luminar-neo) |
| LC109, PC104 | retain host-specific rows. Dehancer Photo has Lightroom render/catalog round-trip and Photoshop layer plugin workflows | [LC109](https://www.dehancer.com/shop/dehancer-photo) · [PC104](https://www.dehancer.com/shop/dehancer-photo) |
| ST001, VC081 | change VC081 integration → plugin. Graphtec explicitly describes CM5 as Illustrator/CorelDRAW plug-in software | [ST001](https://graphtecamerica.com/software/) · [Graphtec CM5 product page](https://www.graphteccorp.com/cutting/cm5/) |
| ST002, VC082 | change VC082 integration → plugin. Roland explicitly lists the Illustrator CutStudio Plug-in | [ST002](https://support.rolanddg.com/hc/en-us/articles/6558084220697-Supported-applications-for-plug-in) · [Roland supported plug-in applications](https://support.rolanddg.com/hc/en-us/articles/6558084220697-Supported-applications-for-plug-in) |
| ST003, VC083 | change VC083 integration → plugin. Mimaki explicitly describes FineCut/Coat9 for Illustrator as plug-in software | [ST003](https://mimaki.com/product/software/cutting/fine-cut9-ai/top.html) · [Mimaki FineCut/Coat9 page](https://mimaki.com/product/software/cutting/fine-cut9-ai/top.html) |
| ST004, VC084 | change VC084 integration → plugin. Summa publishes separate Illustrator GoSign and GoProduce plug-ins | [ST004](https://www.summa.com/en-int/support/software-firmware?setl=1) · [Summa software and Illustrator plugins](https://www.summa.com/en-int/support/software-firmware?setl=1) |
| ST007, VC086 | change VC086 integration → plugin. CoCut publisher describes its Illustrator extension as plug-in software | [ST007](https://www.cocut.com/content/eng/About-us~1444227050.html) · [CoCut publisher manual](https://www.cocut.de/Handbuch/CC21_manual_eng.pdf#page=25) |
| ST009, VC121 | change VC121 integration → plugin. Silhouette Connect is an Illustrator/Photoshop plugin | [ST009](https://silhouetteamerica.freshdesk.com/support/solutions/articles/35000206201-silhouette-connect-overview) · [Silhouette Connect publisher page](https://www.silhouetteamerica.com/silhouette-connect) |
| ST016, VC077 | retain host-specific rows; classification boundary ambiguous. Origami is a standalone dieline tool with an Illustrator plugin bridge | [ST016](https://helpx.adobe.com/illustrator/plug-ins.html) · [VC077](https://appsforlife.com/origami/) |
| ST018, VC039 | retain host-specific rows; classification boundary ambiguous. CADtools is a plugin product with six tool groups; row scopes differ | [ST018](https://helpx.adobe.com/illustrator/plug-ins.html) · [VC039](https://www.hotdoor.com/tutorials/cadtools/index.php?tc=overview) |
| ST125, VC085 | change VC085 integration → plugin. Craft Edge calls the Bridge an Illustrator/CorelDRAW export plugin | [ST125](https://surecutsalot.com/software/software_scalbridge.php) · [Craft Edge plug-in download page](https://www.craftedge.com/download/download_extras.php) |

## Bundle-member candidates

All 30 pairs were checked against their selected row names, workflow descriptions, and the cited publisher sources. No pair shows a product explicitly sold only as a bundle plus a separately selected member. The examples with multiple products on one page are kept distinct. In particular, shared author listings such as Ajar, Pink&Ain, Lee Mac and Onetastic are not treated as aliases: `AC077` and `AC078` are separate scripts on Ajar’s page, and `AC137`–`AC139` are three separate Pink&Ain scripts described by one article. [Ajar](https://ajarproductions.com/blog/page/25/) · [Pink&Ain](https://blog.pinkandaint.com/new-flash-extensions-art-brush-add-vertices-distribute-symbol-along-path/).

| IDs | Decision | Evidence |
|---|---|---|
| AC120, AC119 | retain separately: `Wootie's Tweens Panel (Wootie Cartoons)` and `Wootie's Timeline Panel (Wootie Cartoons)` have separately described workflows; no bundle/member relation found | [AC120](https://wootiecartoons.gumroad.com/l/WootieCartoonsTweens) · [AC119](https://wootiecartoons.gumroad.com/l/WootiesTimelinePanel) |
| CC123, CC061 | retain separately: `Lee Mac Copy to Layouts` and `Lee Mac Copy to Drawings` have separately described workflows; no bundle/member relation found | [CC123](https://www.lee-mac.com/programs.html) · [CC061](https://lee-mac.com/copytodrawing.html) |
| CC131, CC061 | retain separately: `Lee Mac Layers to Drawings` and `Lee Mac Copy to Drawings` have separately described workflows; no bundle/member relation found | [CC131](https://www.lee-mac.com/programs.html) · [CC061](https://lee-mac.com/copytodrawing.html) |
| DC066, DC067 | retain separately: `Index from Topics List (Peter Kahrel)` and `Index Direct from Word List (Peter Kahrel)` have separately described workflows; no bundle/member relation found | [DC066](https://creativepro.com/files/kahrel/indesign/index_from_wordlist.html) · [DC067](https://creativepro.com/files/kahrel/indesign/index_independent.html) |
| DK046, DK045 | retain separately: `Zebra BI Tables for Office` and `Zebra BI Charts for Office` have separately described workflows; no bundle/member relation found | [DK046](https://help.zebrabi.com/kb/powerpoint/zebra-bi-tables-for-office-overview-in-powerpoint/) · [DK045](https://help.zebrabi.com/kb/powerpoint/zebra-bi-charts-visual-overview-in-powerpoint/) |
| GC123, GC056 | retain separately: `Databricks Add-in for Excel` and `Devart Excel Add-in for PostgreSQL` have separately described workflows; no bundle/member relation found | [GC123](https://marketplace.microsoft.com/en-us/product/WA200010255) · [GC056](https://www.devart.com/excel-addins/postgresql/) |
| GC123, GC122 | retain separately: `Databricks Add-in for Excel` and `Infor OS Add-In for Excel` have separately described workflows; no bundle/member relation found | [GC123](https://marketplace.microsoft.com/en-us/product/WA200010255) · [GC122](https://marketplace.microsoft.com/en-us/product/WA200004983) |
| LC051, LC020 | retain separately: `Preset Viewer` and `Metadata-Viewer Preset Builder` have separately described workflows; no bundle/member relation found | [LC051](https://www.photographers-toolbox.com/products/lightroomstatistics/presetviewer/) · [LC020](https://regex.info/blog/lightroom-goodies) |
| LC068, LC071 | retain separately: `Any Preset` and `Any Video Preset` have separately described workflows; no bundle/member relation found | [LC068](https://johnrellis.com/lightroom/anypreset.htm) · [LC071](https://johnrellis.com/lightroom/anyvideopreset.htm) |
| LC075, LC073 | retain separately: `Export LUT (John R. Ellis)` and `Apply LUT (John R. Ellis)` have separately described workflows; no bundle/member relation found | [LC075](https://johnrellis.com/lightroom/exportlut.htm) · [LC073](https://johnrellis.com/lightroom/applylut.htm) |
| LC086, LC089 | retain separately: `Narrative (Lightroom Classic plug-in)` and `Smart Shooter Lightroom Classic Plug-in` have separately described workflows; no bundle/member relation found | [LC086](https://help.narrative.so/en/articles/17659677-using-the-narrative-plugin-for-lightroom-classic) · [LC089](https://ssdocs.tethertools.com/lightroom_plug-in.html) |
| LP165, LP161 | retain separately: `Tokyo Dawn Labs TDR Kotelnikov` and `Tokyo Dawn Labs TDR Nova` have separately described workflows; no bundle/member relation found | [LP165](https://www.tokyodawn.net/tdr-kotelnikov/) · [LP161](https://www.tokyodawn.net/tdr-nova/) |
| MA040, MA061 | retain separately: `Outlook Add-in for Jira` and `CodeTwo Signatures Add-in for Outlook` have separately described workflows; no bundle/member relation found | [MA040](https://marketplace.atlassian.com/apps/1232229/outlook-add-in-for-jira) · [MA061](https://www.codetwo.com/userguide/email-signatures-for-office-365/signatures-add-in-for-outlook.htm) |
| MA040, MA104 | retain separately: `Outlook Add-in for Jira` and `Google Meet add-in for Outlook` have separately described workflows; no bundle/member relation found | [MA040](https://marketplace.atlassian.com/apps/1232229/outlook-add-in-for-jira) · [MA104](https://support.google.com/meet/answer/9050245?hl=en) |
| MA120, MA040 | retain separately: `Mixmax Add-in for Outlook` and `Outlook Add-in for Jira` have separately described workflows; no bundle/member relation found | [MA120](https://success.mixmax.com/en/articles/9042033-how-to-use-the-mixmax-add-in-for-outlook) · [MA040](https://marketplace.atlassian.com/apps/1232229/outlook-add-in-for-jira) |
| MA050, MA049 | retain separately: `Adobe Acrobat Sign for Outlook` and `Adobe Acrobat for Microsoft Outlook` have separately described workflows; no bundle/member relation found | [MA050](https://helpx.adobe.com/sign/web/integrations/microsoft-office/microsoft-outlook-signature-addin.html) · [MA049](https://helpx.adobe.com/ca/acrobat/web/use-acrobat-extensions/acrobat-for-microsoft-outlook/overview.html) |
| MA120, MA061 | retain separately: `Mixmax Add-in for Outlook` and `CodeTwo Signatures Add-in for Outlook` have separately described workflows; no bundle/member relation found | [MA120](https://success.mixmax.com/en/articles/9042033-how-to-use-the-mixmax-add-in-for-outlook) · [MA061](https://www.codetwo.com/userguide/email-signatures-for-office-365/signatures-add-in-for-outlook.htm) |
| MA120, MA104 | retain separately: `Mixmax Add-in for Outlook` and `Google Meet add-in for Outlook` have separately described workflows; no bundle/member relation found | [MA120](https://success.mixmax.com/en/articles/9042033-how-to-use-the-mixmax-add-in-for-outlook) · [MA104](https://support.google.com/meet/answer/9050245?hl=en) |
| MA114, MA115 | retain separately: `Shared Email Templates for Outlook` and `Ant Text Email Templates for Outlook` have separately described workflows; no bundle/member relation found | [MA114](https://www.ablebits.com/outlook-shared-email-templates/index.php) · [MA115](https://marketplace.microsoft.com/en-us/product/WA104381167?tab=Overview) |
| NC003, NC018 | retain separately: `Gem for OneNote` and `Gem Table for OneNote` have separately described workflows; no bundle/member relation found | [NC003](https://en.onenotegem.com/a/addins/gem-for-onenote.html) · [NC018](https://onenotegem.com/a/addins/gem-table-for-onenote.html) |
| NC056, NC059 | retain separately: `Search & Replace` and `Search & Replace in Hyperlinks` have separately described workflows; no bundle/member relation found | [NC056](https://getonetastic.com/macro/20F029487157446B81830EAA645A2214) · [NC059](https://getonetastic.com/macro/8932C479DC874BA5ACA8172624095C11) |
| NC056, NC062 | retain separately: `Search & Replace` and `Search & Replace in Titles` have separately described workflows; no bundle/member relation found | [NC056](https://getonetastic.com/macro/20F029487157446B81830EAA645A2214) · [NC062](https://getonetastic.com/macro/8D10F726645A4CA7B89AFEDCB926CD01) |
| NC087, NC082 | retain separately: `Create sections from list of titles` and `Create pages from list of titles` have separately described workflows; no bundle/member relation found | [NC087](https://getonetastic.com/macro/801E9E83556442358697BE02669984F8) · [NC082](https://getonetastic.com/macro/60EC82B67B224ED99D0404C9EC9D2ED1) |
| NC088, NC133 | retain separately: `Sort Pages` and `Sort Pages by Date` have separately described workflows; no bundle/member relation found | [NC088](https://getonetastic.com/macro/091883EFBE344BFCBE73A7E113FE0190) · [NC133](https://www.getonetastic.com/macro/6F95E3E7961C4F1985E802E6DE34C7CB) |
| PC012, PC013 | retain separately: `Exposure (Exposure Software)` and `Blow Up (Exposure Software)` have separately described workflows; no bundle/member relation found | [PC012](https://exposure.software/) · [PC013](https://exposure.software/blowup/) |
| PC012, PC014 | retain separately: `Exposure (Exposure Software)` and `Eye Candy (Exposure Software)` have separately described workflows; no bundle/member relation found | [PC012](https://exposure.software/) · [PC014](https://exposure.software/eye-candy/) |
| PD063, PD064 | retain separately: `CommonLook PDF` and `CommonLook PDF Validator` have separately described workflows; no bundle/member relation found | [PD063](https://support.allyant.com/support/solutions/articles/156000020003-commonlook-pdf-advanced-editor-quick-start-guide) · [PD064](https://support.allyant.com/support/solutions/articles/156000390350-getting-started-with-commonlook-pdf-validator) |
| PT135, PT131 | retain separately: `Tokyo Dawn Labs TDR Kotelnikov` and `Tokyo Dawn Labs TDR Nova` have separately described workflows; no bundle/member relation found | [PT135](https://www.tokyodawn.net/tdr-kotelnikov/) · [PT131](https://www.tokyodawn.net/tdr-nova/) |
| SO117, SO118 | retain separately: `SOLIDWORKS Simulation` and `SOLIDWORKS Flow Simulation` have separately described workflows; no bundle/member relation found | [SO117](https://www.solidworks.com/product/solidworks-simulation) · [SO118](https://www.solidworks.com/product/solidworks-flow-simulation) |
| TG110, TG108 | retain separately: `Better Triplanar (Jorge Falcón Martínez)` and `Better Blur (Jorge Falcón Martínez)` have separately described workflows; no bundle/member relation found | [TG110](https://www.artstation.com/marketplace/p/B5B5L/better-triplanar-seamless-triplanar-filter-for-substance-3d-painter) · [TG108](https://www.artstation.com/marketplace/p/pMYxo/better-blur-seamless-blur-filter-for-substance-3d-painter) |

## Single-product shared-source aliases

| IDs | Canonical identity | Publisher evidence |
|---|---|---|
| ST138;VC119 | Softmatic Barcode Extension | [https://exchange.adobe.com/creativecloud.details.106071.html](https://exchange.adobe.com/creativecloud.details.106071.html) |
| LP086;SC065 | AutoTune Pro 11 | [https://help.antarestech.com/hc/en-us/articles/41117430548628-AutoTune-Pro-11-Release-Notes](https://help.antarestech.com/hc/en-us/articles/41117430548628-AutoTune-Pro-11-Release-Notes) |
| GC106;WC101 | ChatGPT for Microsoft Office | [https://marketplace.microsoft.com/en-us/product/WA200010215](https://marketplace.microsoft.com/en-us/product/WA200010215) |
| LP079;SC056 | Arturia Pigments | [https://www.arturia.com/products/software-instruments/pigments/overview](https://www.arturia.com/products/software-instruments/pigments/overview) |
| LP081;SC087 | Blue Cat's PatchWork | [https://www.bluecataudio.com/Products/Product_PatchWork/](https://www.bluecataudio.com/Products/Product_PatchWork/) |
| LP082;SC088 | Blue Cat's Plug’n Script | [https://www.bluecataudio.com/Products/Product_PlugNScript/](https://www.bluecataudio.com/Products/Product_PlugNScript/) |
| LP087;SC064 | Melodyne | [https://www.celemony.com/en/melodyne/what-is-melodyne](https://www.celemony.com/en/melodyne/what-is-melodyne) |
| DK103;WC079 | draw.io for Microsoft Office | [https://www.drawio.com/docs/integrations/microsoft/microsoft-office-diagrams/](https://www.drawio.com/docs/integrations/microsoft/microsoft-office-diagrams/) |
| LP088;SC038 | FabFilter Pro-Q 4 | [https://www.fabfilter.com/products/pro-q-4-equalizer-plug-in](https://www.fabfilter.com/products/pro-q-4-equalizer-plug-in) |
| LP084;SC078 | EZdrummer 3 | [https://www.toontrack.com/product/ezdrummer-3/](https://www.toontrack.com/product/ezdrummer-3/) |
| LP085;SC077 | Superior Drummer 3 | [https://www.toontrack.com/product/superior-drummer-3/](https://www.toontrack.com/product/superior-drummer-3/) |
| LP061;SC080 | XO | [https://www.xlnaudio.com/products/xo](https://www.xlnaudio.com/products/xo) |
| LP057;SC062 | Cthulhu | [https://xferrecords.com/products/cthulhu](https://xferrecords.com/products/cthulhu) |
| LP073;SC060 | Serum 2 | [https://xferrecords.com/products/serum-2](https://xferrecords.com/products/serum-2) |
| LP156;SC069;PT126 | Valhalla Supermassive | [https://valhalladsp.com/shop/reverb/valhalla-supermassive/](https://valhalladsp.com/shop/reverb/valhalla-supermassive/) |
| ST125;VC085 | Sure Cuts A Lot Bridge | [https://www.craftedge.com/download/download_extras.php](https://www.craftedge.com/download/download_extras.php) |

## Host capability gaps revealed

- A shared product identity cannot imply one shared operation contract. The rows need a canonical product identity plus study-specific operations and bindings. `LC109` / `PC104` require a Lightroom rendered-image round trip and a Photoshop layer operation; `LC108` / `PC007` require Lightroom catalog handoff and Photoshop plugin invocation. [Dehancer Photo](https://www.dehancer.com/shop/dehancer-photo) and [Luminar publisher page](https://skylum.com/luminar) describe use across the host apps.
- Office add-ins need host-specific document operations: `GC106` / `WC101` target spreadsheet formulas/data versus Word text; `DK103` / `WC079` place diagrams into PowerPoint versus Word. Retain both operation rows even when the publisher lists one Office product. [Microsoft Marketplace](https://marketplace.microsoft.com/en-us/product/WA200010215) · [draw.io Office documentation](https://www.drawio.com/docs/integrations/microsoft/microsoft-office-diagrams/).
- Audio products shared across LoopCraft, Logic Pro and Pro Tools need host-specific transport, parameter automation and routing semantics. A portable identity does not prove identical host I/O or lifecycle support.

## Link liveness

Checked all 1,829 unique source URLs from the 2,400 selected rows. Each used a HEAD request followed by GET with `Range: bytes=0-0`, User-Agent `craft-link-check/1.0`, 20-second per-request timeout and at most four concurrent URLs. The saved GET status and final URL are in `L1-links.tsv`; a 403 or 429 from either request is classified as blocked.

| Class | URLs |
|---|---:|
| ok | 1324 |
| redirect-same-site | 167 |
| redirect-other-site | 9 |
| parked-or-homepage | 69 |
| 4xx | 12 |
| 5xx | 1 |
| timeout | 42 |
| blocked | 205 |

## Limitations

- The Glama URL originally used for `TC120` was inaccessible from the web reader; the current jwang47 listing is a separate server from `TC119` and has a distinct tool surface. No merge is proposed without a stable source identity.
- `W02-excerpts.tsv` was not re-audited; it is StencilCraft-only and outside this reduction.
- Shared-source classification was conservative: positive alias decisions require a publisher single-product page; multi-product catalogues, bundles, directories, manuals and author listings remain separate. A 403 or inaccessible product page is not treated as proof that a product is dead or identical.
- This pass establishes public identity and workflow distinctions only. It does not verify installability, compatibility, usage ranking or execution.
