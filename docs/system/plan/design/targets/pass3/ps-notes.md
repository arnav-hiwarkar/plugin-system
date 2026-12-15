# Photoshop target list · third pass

Written 15 December 2026 for task T3-PS. This pass rechecks the pass-2 list (100 ranked rows, 64 long-tail rows) against the README tier rules and the RT1 challenge. Model and access: Opus Medium; public pages read on 15 December 2026. In the `checked` column, "read:" means the page was opened, "excerpt:" means only a search excerpt was seen, and "not opened:" records what was tried.

## Method

1. T1 and T3 rows: open the vendor or listing page. Confirm it is sold or maintained for Photoshop 2025–2027 on a current OS. Record the plugin technology (UXP, CEP/ZXP, JSX, .8bf).
2. CEP risk follows Adobe's UXP migration centre (read): marketplace intake of CEP ends Q2 2027, CEP is off by default December 2027, and removal is targeted for December 2029. Adobe calls these "high-level targets".
3. T4 rows: search for one or more dated practitioner sources (review, course, forum thread, wiki). Set the tier by the README rules. Rows with no trace move to the long tail.
4. RT1 leads were checked one by one and treated as leads, not facts. The list was rebuilt with the suite-once and rule-3 (scripts do not fill a slot) checks.
5. Sort order is unchanged from the README: tier, then figure, sources and recency. Rows re-tiered in this pass follow the rows already in that tier, newest period first. T4 is alphabetical.

## Tier counts (ranked 100)

| Tier | Pass 2 | Pass 3 |
|---|---|---|
| T1 | 6 | 4 |
| T2 | 4 | 6 |
| T3 | 42 | 73 |
| T4 | 48 | 17 |

Long tail: 64 rows before, 68 after (T1 4, T3 12, T4 52). No ranked T4 row sits below a hosted, current long-tail product with better evidence. The long-tail T3 rows are scripts, standalone apps, discontinued products, or products that fail on the current host.

## Moved to the long tail (10)

- Ultimate Retouch Panel (T1): the CEP listing names CC2025 at most, and 2025-06 and 2025-11 reviews report failure. Source: Creative Market item page (read).
- Magic Retouch Pro (T1): last update 2020-11-05, stops at CC 2021, Rosetta only. Source: GraphicRiver item and comments (read).
- Coolorus 2 (T3): 2.5.17 from 2021-10-30, CEP, Rosetta only. Source: coolorus.com (read).
- Auto-Photoshop-StableDiffusion-Plugin (T3): last release v1.4.1 on 2023-12-09; replaced by SD-PPP. Source: GitHub repo (read).
- InstaMask (T3): ships inside Raya Pro, so the suite counts once. Source: shutterevolve.com help pages (read).
- AnimDessin2 (T3): CEP for CC 2014–2020+; the author says the Exchange copies are not updated. Source: GitHub repo (read).
- FocalBlade (T4): the vendor page returned 429; only 2003–2005 reviews exist. Source: search excerpts.
- Mesh Generator (T4): no trace outside an Exchange shell that would not render. Source: searches.
- Profileschool Retouching Panel (T4): Exchange listing only, last update 2019. Source: pass-1 record and search.
- Photomatix Tone Mapping Plugin 3 (T4): the Mac build lists macOS up to Monterey, below the current Photoshop floor. Source: vendor page.

## Added or promoted into the 100 (10)

- Logi Plugin for Adobe Photoshop, MX Creative Console (new, T2):
  - Logi Marketplace page read (v6.2.5.2303, 174 actions).
  - Adobe Community threads from 2025-02-03 and 2026-04-06, both read.
  - Notebookcheck review from 2024-10-17, read.
  - This fills RT1's hardware-console gap. Pass 2 had wrongly found no plugin.
- Ziflow for Adobe CC (new, T4): RT1's review-service lead. The help page returned 403 and only an Exchange excerpt was seen, so it is kept at T4. PageProof was not checked.
- ProEXR 2.6.7 (long tail to T3): a hosted, current T3 product may not sit below T4 rows. Layered EXR write-back is not shown as native. Source: pass-2 read carried over.
- SD-PPP (long tail to T4): replaces the stale Stable Diffusion row. GitHub read: 2.2k stars, plugin 2.0.1 on 2026-11-22, Photoshop 26.0+.
- Magnific for Photoshop (long tail to T4): the plugin page returned 403. A search excerpt confirms the plugin exists and draws on account credits.
- Five rows promoted at T4 for coverage, each with a vendor source only:
  - Frontify Adobe Link
  - Canto Adobe CC Connector
  - Bynder Adobe CC Connector
  - Flow Production Tracking Photoshop engine
  - Hej Stylus! V4

## Added to the long tail (2)

- PhotoshopToSpine (T3): it is an ExtendScript JSX script, so rule 3 keeps it out of the 100. This is RT1's 2D-animation export lead. Source: GitHub repo (read).
- 3D LUT Creator (T3): a standalone app that sends a LUT back as a Color Lookup layer, so it is not hosted. Source: vendor site (read, v1.52).
- I also changed the Loupedeck long-tail row, which said its successor had no Photoshop plugin. It now points to the Logi row.

## Re-tiered from T4 (31)

- To T2 (1): DxO FilmPack 8. Fstoppers 2025-09-30 and SLR Lounge 2026-03-12, both read.
- To T3 (30), one practitioner source each, mostly search excerpts:
  - AKVIS ×5: Coloriage, HDRFactory, Retoucher, Sketch, SmartMask.
  - Animator's Toolbar Pro: Intel Macs only.
  - Astro Panel: Fstoppers 2023-06-21, read.
  - Beauty Box, Color Cone, ComfyUI for Photoshop, Cutterman, DxO ViewPoint.
  - Eye Candy 7, EZ Green Screen (course), Filter Forge, Flexify 2, Focus Magic.
  - Fontself (university class), GuideGuide (LinkedIn Learning), Infinite Color, Infinite Retouch.
  - Lazy Nezumi, MagicSquire (2025 Adobe Community request), Mirage (changelog lists PS 2026).
  - Monogram, NVIDIA Texture Tools (modding wikis), ON1 Portrait AI, ON1 Resize AI.
  - Perspective Tools: docs read; last release 2020-05-18.
  - PiXimperfect Compositing, Radiant Photo (Fstoppers 2024-12-12, read), Realgrain, Renamy, SuperPNG.
- Stayed T4, with "third pass found no practitioner source" added to the row: ActionBrowser, Auto Depth Map, Bulk Mockup, Infinite Texture, Infinite Unify, Layer Exporter Pro, RetouchLab, Stream Deck plugin (Elgato pages only), Web Sharp Pro.

## T1 and T3 currency checks that held

- The four T1 rows were rechecked on the listing pages (read):
  - Real Paint FX: UXP+ZXP, updated 2025-03-12.
  - Shadowify: PS 2021+.
  - Abstract Paint FX: last update 2023-09-02.
  - Tiler: CEP ZXP; a 2025-12 review says it still works.
- T3 rows confirmed current on vendor pages (read):
  - Nik 9, Topaz Photo, Gigapixel, Flood 2, Epson Print Layout.
  - RC Astro SXT, NXT, GXT, BXT.
  - ON1 Effects, NoNoise, Retouch4me ×4, Portraiture 5, PureRAW 6, Lumenzia, PortraitPro 27.
  - TK9 v4 (UXP), Dehancer, Beauty Retouch 6 (UXP), MagicPicker 10.1 (UXP), Extensis Connect Fonts.
  - Noiseware, T-Seps 4, UltraSeps v3, Exposure X7, Optics 2026, ARCPanel 3 (UXP), Exr-IO (Windows only).

## Rows still weak

- Abstract Paint FX (T1, rank 3): small figure (1,193 sales; 11 ratings) and no update since 2023-09.
- Shadowify (T1): no visible update date.
- Tiler (T1) and Raya Pro (T3): CEP panels. Raya Pro 6 lists CC2016–CC2024 only, and both are exposed to the December 2027 CEP default-off.
- Canon Print Studio Pro (T3): manual 2.2 covers CC2017 and macOS 10.12. Canon PPL's manual dates from 2019.
- ParticleShop (T3): page dated 2023, Windows 7–10 only.
- Retouching Toolkit (T3): Mac build still in progress as of 2025-08.
- Exr-IO (T3): Windows only, build from 2022.
- Animator's Toolbar Pro (T3): Intel Macs only.
- Perspective Tools (T3): no release since 2020.
- Excerpt-only T3 rows (about 25 of the 30 re-tiered rows): the tier rests on a search excerpt, not a read page.
- T3 rows whose only source is old (2013 or earlier): Beauty Box, Eye Candy 7, Flexify 2, Realgrain, AKVIS Sketch, AKVIS HDRFactory. The README sets no age limit for T3, but a sceptical reader will doubt them.
- All 17 T4 rows, which lack evidence by definition. Among them, Magnific, Ziflow and the DAM connectors are held for coverage only.
- Families still take several slots: Retouch4me ×4, RC Astro ×4, AKVIS ×5, Infinite ×4. These are separate products, not suites, so they stay. A per-vendor cap would need a README rule.

## Pages that would not open

- skylum.com Luminar pages (403, twice): excerpt only.
- pantone.com Connect (403): excerpt only.
- magnific.com plugins page (403): excerpt only.
- ni.neatvideo.com (418): an excerpt says 9.3.2 on 2025-11-09 supports PS 2026.
- tourboxtech.com Photoshop page (404 with and without the slash): excerpt only.
- retouch4.me/clean-backdrop (404): an excerpt says v1.200 on 2024-09-12.
- shutterevolve.com/raya-pro-photoshop-panel (404 both ways). The Raya Pro product page was read instead.
- Ziflow help page (403): Exchange excerpt only.
- PetaPixel and Amateur Photographer Logi reviews (403). Creative Bloq read but truncated.
- AstroBin Astro Panel page and Adobe Exchange listings: JavaScript shells with no readable text.
- A retouchingacademylab page (404).
- FocalBlade vendor page (429).

## Capabilities the changes add to or remove from the design's burden

Added or strengthened:
- Two-way hardware state: the Logi plugin reads tool and value state and drives it from dials, with profiles per app. The TourBox and Stream Deck rows already implied this; Logi makes it T2.
- Review round trip: Ziflow uploads a proof, then returns comments and approvals onto the document.
- Metered cloud credits per account inside a plugin (Magnific).
- A bridge to local or hosted AI models that exchanges layers and selections both ways (SD-PPP; ComfyUI for PS is now T3).
- Linked DAM assets with permissions and a placed-asset refresh (Frontify, Canto, Bynder).
- Pipeline publishing and versioning with a tracker (Flow Production Tracking).
- Layered EXR write-back with multichannel import (ProEXR beside Exr-IO).
- Game-texture export with mipmaps and BC formats (NVIDIA Texture Tools, now T3).

Reduced:
- Ultimate Retouch, Magic Retouch Pro, Coolorus and AnimDessin2 left the 100. Fewer ranked rows depend on CEP or Rosetta-only compatibility.
- The Rosetta x86 bridge requirement is weaker.

Held in the long tail (not in the burden yet):
- Spine JSON export from layer tags.
- An external LUT round trip into a Color Lookup layer.

## What a fourth pass would need

- Open the pages behind the excerpt-only T3 rows, starting with the ones ranked highest, and either read them or lower the rows to T4.
- Get Adobe Exchange install counts through a real browser session. The listings are JavaScript shells to page readers, and those counts could give many rows a comparable figure.
- Check RT1's remaining leads, which this pass did not open: the AVIF format plugin, Intel Texture Works and PageProof.
- Adopt a README rule for T1 currency (for example, an update within 24 months, or a review confirming the current host). Abstract Paint FX and Shadowify fall without it.
- Decide on a per-vendor family cap and on an age limit for single T3 sources.
- Retry the Skylum, Pantone, Neat Video, TourBox and Magnific pages from another network.
