# E1 · DeckCraft and WordCraft product evidence · 13 December 2026

Worker E1. Read-only product evidence. No source joins (W12 owns those). The data is in [E1-evidence.tsv](E1-evidence.tsv): 155 rows. Of these, 100 are DeckCraft study rows, 32 are WordCraft spot checks and 23 are missing products.

## Method

- **Pages.** Publisher, help and practitioner pages were fetched with plain HTTP from this machine on 2026-12-13. A row counts as `opened` only when the page returned 200 with readable text.
- **Microsoft Marketplace (formerly AppSource).** Listing IDs came from web search; the search snippets were not used as evidence. Each listing page was then fetched directly. The server-rendered page state gives:
  - rating count and average;
  - the host list (`WorksWith`, for example `Win32_PowerPoint`, `PowerPoint_Online`, `PowerPoint_M365_Mac`);
  - the app version and its release date;
  - the additional-purchase flag.
- **Field meanings.**
  - `signal_date` is the access date, because the counts are live totals.
  - A listing release date before 2025 is marked `stale-listing`. Some 2022-04 dates are probably store-migration dates, not real releases.
- **Access tags.**
  - `excerpt` means only a search snippet supported the claim: DK098 Camtasia and WC055 Acrobat Sign.
  - `failed` covers TLS errors, 403/bot walls, sign-in walls, client-rendered pages that serve no text, and Marketplace 404s.
- **Practitioner list.** The [practitioner table](https://powerpointaddins.com/table) was opened and used only for platform hints and its review counts, which do not name their source. Those counts appear in the TSV as `practitioner table: …`.
- **Hard counterexample rule.** A row is tagged `cloud-account` in `status` when the listing or publisher page requires a vendor account, subscription or service for the core function. Examples are Mentimeter, Seismic, Power BI, Datawrapper and DeepL. None of these can run as-is under the offline plugin contract. Only a local slice can be imported, such as a quiz definition, a cached chart or a picked asset.
- **Not done.** No downloads, no SDK internals, no GPL code and no personal data in queries.

## Verdict counts (recompute from the TSV)

```
awk -F'\t' 'NR>1 && $1~/^DK/{print $7}' E1-evidence.tsv | sort | uniq -c
awk -F'\t' 'NR>1 && $1~/^DK/ && $10~/cloud-account/' E1-evidence.tsv | wc -l
awk -F'\t' 'NR>1 && $1~/^DK/ && $9~/^Office.js/' E1-evidence.tsv | wc -l
```

| Study | Rows | confirm | correct | replace | unverifiable | opened / excerpt / failed | cloud-account | Office.js host |
|---|---|---|---|---|---|---|---|---|
| DeckCraft (all) | 100 | 80 | 18 | 0 | 2 | 98 / 1 / 1 | 53 | 55 |
| WordCraft (2 excerpt + 30 inherited) | 32 | 24 | 3 | 0 | 5 | 27 / 1 / 4 | 19 | 17 |

Every `confirm` row has `access=opened`:

```
awk -F'\t' 'NR>1 && $7=="confirm" && $5!="opened"' E1-evidence.tsv
```

This returns nothing.

**Status of the DeckCraft rows.** Taken from the first `;` field of `status`:

- 75 current, including three marked `current?` and one preview;
- 17 stale (14 `stale-listing`, 3 `stale-evidence`);
- 8 unknown.

**Status of the WordCraft spot check:**

- 19 current;
- 5 stale-listing;
- 1 legacy (WC006);
- 1 transitioning (WC005);
- 6 unknown or uncertain.

**Verdict.** The inherited DeckCraft selection is real. No row turned out fictitious and none needs replacing. However, 18 rows carry wrong names, hosts or URLs. They are listed below.

## Corrections that matter

**Renames**
- DK043 is now **Lucen Timeline** (formerly Office Timeline).
- DK061 DataPoint is now **INSYNCR**.
- DK067 Deckary is now **OCOR**.
- DK074 Clarizen Slide Publisher is now **AdaptiveWork Slide Publisher** (Planview).
- DK055 is listed as **Flourish Studio** (publisher Canva).

**Wrong host (the Marketplace listing is not a PowerPoint add-in)**
- DK024 Templafy: the listing is a Teams/Copilot app.
- DK029 SlideLizard: the listing is a Teams app from 2022. The PowerPoint product is a desktop add-in, and the cited page is now 404.
- DK082 Slido: the PowerPoint integration is a separate Windows/macOS desktop install.
- DK085 ClassPoint: a Windows desktop add-in (MSI), and its Marketplace listing returns 404.

**Wrong edition**
- DK091 Pear Deck runs on PowerPoint on the web only.
- DK054 Vizzlo is an Office.js add-in, not a Windows desktop app.
- DK098 Camtasia needs 64-bit PowerPoint on Windows only. The cited tutorial now redirects (excerpt only).

**First-party, not third-party**
- DK048 Power BI is published by Microsoft. It is a useful comparator, but it should not count as a third-party extension.
- DK049 Tableau: the PowerPoint and Word add-ins are in public preview.

**Stale evidence**
- DK010 LanguageSelector: the page was last updated in 2019.
- DK006 Shape Locker: the requirements stop at PowerPoint 2021.
- DK019 SYSTRAN, DK059 Qalyptus, DK087 Kahoot! and DK100 GeoGebra have listing dates in 2022. This may only be the store-migration artefact noted above.

**Unverifiable**
- DK014 SimpleDim: TLS name mismatch.
- DK060 Flevy Tools: still named on Indezine, but the publisher page returns 404.

**WordCraft**
- WC005: WordRake is joining BriefCatch; "BriefCatch Next builds on WordRake".
- WC006: BriefCatch 3 now sits under Legacy Products.
- WC002: ProWritingAid's Marketplace listing returns 404. The help page still describes the add-in.
- WC024 RefWorks: the help page sits behind a sign-in. The old listing returns 404, and the searched ID resolves to EndNote Fusion.
- WC029, WC055, WC087 and WC142: the pages could not be read (client-rendered, 403 or bot challenge).

**Hosting pattern.** The DeckCraft selection splits into two classes:

- Classic Windows COM/VSTO/VBA add-ins: PPTools, OfficeOne, think-cell, BrightSlide, iSpring, Macabacus, empower and others.
- Office.js add-ins that run across Windows, Mac and web: the 55 rows above.

The COM class has almost no public adoption counts and relies on publisher claims. The Office.js class carries Marketplace counts but is mostly cloud-bound (53 of the 100 rows overall).

## Most adopted (dated 2026-12-13)

**DeckCraft.**

Marketplace rating counts:

| Product | Ratings | Note |
|---|---|---|
| Lucidchart (DK102) | 9,245 | Lucidspark shows 9,074, so the counts may be pooled across Lucid listings |
| Seismic (DK027) | 1,799 | |
| Power BI (DK048) | 1,706 | first-party |
| Mentimeter (DK081) | 1,041 | |
| draw.io (DK103) | 536 | |
| AhaSlides (DK088) | 493 | |
| Pickit (DK038) | 466 | |
| MathType (DK017) | 438 | |
| Kahoot! (DK087) | 406 | |
| Claude for Microsoft 365 | 318 | missing from the study |
| Tableau (DK049) | 251 | |

Publisher-reported figures (not comparable with ratings):

| Product | Claim |
|---|---|
| empower | over 3 million people |
| SlideLizard | over 2,000,000 users |
| Efficient Elements | more than 500,000 users |
| Power-user | 100,000 users every month |
| Macabacus | 75,000 users |
| iSpring Suite (DK101) | 61,000+ teams |
| think-cell | over 35,000 companies |

**WordCraft.** Spot-check and missing rows only:

| Product | Ratings | Note |
|---|---|---|
| Lucidchart for Word (WC078) | 9,243 | |
| Mendeley Cite (WC022) | 3,735 | average 2.23 |
| Docusign for Word (WC056) | 2,923 | |
| MathType (WC092) | 438 | |
| Claude for Microsoft 365 | 318 | |
| Pexels | 197 | |
| LanguageTool (WC003) | 152 | |
| Pixabay | 134 | |
| QuillBot (WC010) | 60 | |
| Paperpal (WC009) | 45 | |

office.md already records other WordCraft rows outside this sample: Twistly 500, Emoji Keyboard 479, Decisions 438 and draw.io 536.

## Missing significant products

These are the `missing*` rows in the TSV. Each was opened on Marketplace with a dated count unless marked withdrawn.

**DeckCraft (13)**

| Product | Ratings | Note |
|---|---|---|
| Claude for Microsoft 365 | 318 | |
| Lucidspark Boards for PowerPoint | 9,074 | probably pooled with Lucidchart |
| Pexels - Free Stock Photos | 197 | |
| Pixabay Images | 134 | |
| Web Viewer 2.0 | 111 | |
| PP Timer | 105 | |
| ChatGPT (OpenAI) | 32 | |
| BioRender for PowerPoint | 22 | |
| beautiful.ai | 22 | |
| Adobe Creative Cloud for Word and PowerPoint | 17 | |
| Slidea | 1 | |
| Presentations AI | 106 | `missing-not-host`: the Marketplace app is a Teams/Office app; its PowerPoint add-in has 0 ratings |
| Canva | 108 | `missing-not-host`: the Marketplace app is a Teams/Office app, not a PowerPoint add-in |

**WordCraft (10)**

| Product | Ratings | Note |
|---|---|---|
| Claude for Microsoft 365 | 318 | |
| Pexels | 197 | |
| Pixabay | 134 | |
| Linguix for Word | 7 | beta, average 1.57 |
| Litera Compare | 2 | |
| Docusign Template Assistant | 2 | |
| Legal Agent for Word | 1 | |
| Harvey for Word | 0 | |
| Grammarly for Microsoft Word | — | **withdrawn**: listing 404; a search excerpt showed about 12,880 ratings; office.md cites Grammarly retiring the add-in |
| Wordtune | — | **withdrawn**: listing 404 |

The largest WordCraft-class product, Grammarly, is leaving the Office add-in channel.

## What the most adopted need from the host

Section names refer to [sdk.md](../../sdk.md).

| Need | DeckCraft examples | WordCraft examples | sdk.md sections |
|---|---|---|---|
| Insert an object that keeps editable source and refresh it later | Lucidchart, draw.io, Power BI, Tableau, think-cell; Excel links in Macabacus, UpSlide, INSYNCR | Lucidchart, draw.io | 5.16 Elements, 7.3 Transactions, 5.14 `job` and placement data, 5.11 Providers, 7.8 Files, clipboard, media |
| Run inside the slideshow with an audience, keeping presenter-only state (notes, answers) private | Mentimeter, AhaSlides, Kahoot!, Poll Everywhere, Wooclap, Slido, ClassPoint, Breaktime/PP Timer | — | 5.12 Views, 5.15 Hooks, 7.4 Watching, 5.10 Session entries and `command` |
| Insert from a governed content library, aware of layouts and placeholders | Seismic, SlideLizard, Templafy, empower, Pickit, stock-image add-ins | — | 5.17 Assets, 5.11 Providers, 7.2 Reading, 7.3 Transactions |
| Selection and geometry tools: align, match size, lock, recolour | think-cell, empower, Efficient Elements, BrightSlide, PPTools | — | 7.2 Reading, 7.3 Transactions, 7.5 App commands, 5.13 `tool.pointer` |
| Live proofing over text spans: stable anchors, language runs, accept/reject, ideally as tracked changes | — | LanguageTool, Antidote, Paperpal, Writefull, Grammarly (leaving) | 7.2 Reading, 7.4 Watching, 5.12 Views, 7.3 Transactions, 6.6 Host services (local model) |
| Citation fields and bibliography that survive edits and reopening | — | Mendeley, Zotero, EndNote | 5.16 Elements, 7.6 Typed access, 7.3 Transactions |
| Export, send or package | iSpring (SCORM course), Acrobat (PDF) | Docusign, Acrobat (PDF) | 5.14 `job`, 7.8 Files, clipboard, media |
| Equation objects with source round-trip | MathType | MathType | 5.16 Elements |

Two facts constrain the offline contract:

- 53 of 100 DeckCraft rows and 19 of 32 sampled WordCraft rows are `cloud-account`. That includes every audience-response product and every BI connector.
- Only a few of the most adopted ones have an offline-meaningful core: draw.io (the diagram stays in the document), MathType, iSpring, think-cell, Macabacus/INSYNCR (local data), Zotero/EndNote (local library) and Grackle (local scan).

## Proof-case note

**DK101 (interactive export) still fits.** iSpring Suite is real and current: a Windows PowerPoint add-in claiming 61,000+ teams. Its demands are build timing, quiz keys, private notes and an export job. These overlap the most adopted live-audience family (Mentimeter, AhaSlides, Kahoot!) without needing their cloud. So DK101 remains the right *demanding* first case.

The most adopted PowerPoint pattern overall, though, is "insert a linked object, refresh it later" (Lucid, draw.io, Power BI, think-cell). DK101 does not exercise that pattern. Recommendation: keep DK101 and record draw.io (DK103) as the second DeckCraft case. Its diagram XML travels in the deck, so refreshing an editable source works offline. This is a hypothesis; draw.io's storage was not inspected.

**WC003 (stale writing suggestion) still fits, and gains urgency.** LanguageTool is current:

- the help page is dated 2026-03-24;
- it runs on Windows, Mac and web;
- it has 152 ratings;
- its core service needs a paid account, so a local rule checker is the right offline stand-in.

The class is in flux:

- Grammarly's add-in is being withdrawn (listing 404);
- WordRake is folding into BriefCatch;
- BriefCatch 3 is legacy.

The capability WC003 tests (anchored suggestions that expire after edits) is the common core of all of them. Nothing found here argues for a different WordCraft first case.

Two more facts bear on the case:

- The most adopted Word rows by count are diagram (Lucid), citation (Mendeley) and e-signature (Docusign). Citation fields are the strongest candidate for a second WordCraft case.
- Mendeley Cite has 3,735 ratings but averages 2.23, with listing version 1.55.1.0 dated 2024-11-06.

## Uncertainty

- **Ratings are live totals.** Some may pool across editions or listings (Lucid, Tableau with Teams, Claude for Microsoft 365). Store-migration dates (2022-04) understate currency.
- **Practitioner review counts have no stated source.** Publisher user counts are self-reported and not comparable with ratings.
- **Marketplace 404s are ambiguous.** They could mean withdrawal, a regional block, or a client-side redirect. The rows say so, and withdrawal is a hypothesis: Grammarly, Wordtune, ProWritingAid, ClassPoint, Acrobat Sign, RefWorks.
- **Listing IDs came from web search.** Each was verified by opening the listing, except WA200007520, which was searched as RefWorks but resolves to EndNote Fusion.
- **The WordCraft check is a sample.** 30 of 65 inherited rows plus the 2 excerpt rows; the other 35 inherited rows were not rechecked.
- **Coverage is about 2.5 hours of work.** Desktop-COM adoption is under-measured because there is no public store count.

Scratch work and fetched pages are in `~/.cache/craft-plan/E1/`, outside the repository.
