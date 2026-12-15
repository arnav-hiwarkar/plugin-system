# D02 · Photoshop plugin targets, second pass: notes (checked 2026-12-15)

**Status: a prioritised shortlist, still not a full ranking.** 48 of 100 slots lack evidence (T4), down from 60. Tier counts: T1 6, T2 4, T3 42, T4 48.
Method: `plugins-home` commit 7c1762d, `docs/system/plan/design/targets/README.md`, `QUALITY.md` § Research beyond the 100, and the design leads' amendment of 15 December 2026 (no source above 40 slots). Frozen sample: `cases.tsv` at 7c1762d, not changed. Files: `ps.tsv` (ranked 100), `ps-longtail.tsv` (64 rows), this file.

## How pages were read
- Pages were opened with the session's single-page fetch helper. No research was delegated. I ran 37 web searches myself.
- **About 205 page reads succeeded and about 70 failed.** These counts come from per-batch fetch reports and may be off by about 5. The failures were:
  - Adobe Exchange: 9 URLs (product, browse and publisher pages) returned the 14-character JavaScript shell.
  - web.archive.org refused every fetch, both 2026 and 2025 captures (about 12 attempts). So **no archived copies, and no capture dates**, exist for Exchange or Gumroad.
  - HTTP 403: DPReview, Fred Miranda (3 threads), Shutterbug, cgchannel, magnific.com, skylum.com (2), Canon Europe (2), Canon USA, Adorama, B&H, helpx "What's new", the Canto help center, solutionsforscreenprinters, Bynder support, the NVIDIA developer forum (2), IceInSpace and ArtStation.
  - Other errors: 401 (Canon community), 418 (neatimage.com), 429 (thepluginsite.com), 404 (several, listed in rows), DNS failure (skinfiner.com, retouchlab.ai).
  - Empty or unreadable bodies: raya-pro.com, lazynezumi.com (3 paths), AstroBin (JavaScript), and Gumroad (3 title-only shells).
- Opened in full or near full: 35 Adobe Community threads, 25+ vendor product pages, 16 GraphicRiver and Creative Market item and list pages, 10 Fstoppers articles, and the CC Developer forum thread.
- Not opened under the rules: GitHub repositories (PC097, PC098, PC080) and the ShotGrid developer site.

## Per-source slot counts (primary adoption source of each ranked row)
| Source | Slots | Tiers |
|---|---|---|
| Vendor page only | 39 | T4 |
| Adobe Community (separate threads) | 29 | 4 T2, 25 T3 |
| Fstoppers (independent articles) | 8 | T3 |
| Fstoppers store or seller-affiliated review (not independent) | 4 | T4 |
| Adobe Exchange listing (unreadable shell) | 4 | T4 |
| GraphicRiver (item pages, sorted lists) | 3 | T1 |
| Creative Market (item pages) | 3 | T1 |
| Dwarfvision workflow post | 2 | T3 |
| Nature Photographers Network thread | 2 | T3 |
| ronmartblog, CC Developer forum, Photo Review AU, trainer FAQ, Motionographer, Product Hunt | 1 each | T3 (Product Hunt: T4) |

No source is above 40. The largest are vendor-only rows (39) and Adobe Community (29). **Slots lacking evidence: 48 (all T4).** Each source keeps its internal order. T1 rows are interleaved by raw sales, but the two marketplaces' figures are not comparable with each other.

## Inclusion and exclusion rules
1. The product must run inside a current Photoshop desktop edition. Photoshop 2026 is v27.x; posters in December 2026 also cite "Photoshop 28". Plug-in filters, Automate plug-ins, UXP or CEP panels and file-format plug-ins count, as do integrations that Photoshop drives. Where a product also exists as a standalone app, `host_edition` says so.
2. Sold or offered now. Discontinued, sunset or unsupported products move to the long tail with the reason: Loupedeck, TinyPNG, remove.bg, PixelSquid, Fixel Detailizer (CC2021 at most), SVG Layers (2024 at most), Perfectly Clear (mapped to Radiant Photo).
3. **A script, action set or preset alone does not fill a ranked slot** (QUALITY.md). This moved Astronomy Tools and two GraphicRiver JSX products (T-PS-032, T-PS-033) to the long tail. Of the Creative Market items labelled "Plug-in", five were action sets on their item pages and were excluded.
4. **Tiers:**
   - T1 needs a comparable figure that I read at the cited URL on 2026-12-15 (README check 2).
   - T2 needs two independent practitioner sources dated within the last 24 months (since 2024-12-15), plus a product page I opened.
   - T3 is one practitioner source of any date, or two sources that fail the T2 window or page test.
   - Separate Adobe Community threads with different posters count as independent sources. Fstoppers counts as independent except for Infinite Tools, which it sells. Reviews done on company-provided licences are recorded and still counted. The sponsored Fstoppers Retouch4me piece (2025-04-29) is not counted.
5. A suite counts once (Nik, UltraSeps with QuikSeps). Separately sold Retouch4me plugins stay as separate rows because the frozen sample splits them.
6. Order within a tier: comparable figure, then number of sources, then most recent date, then name. T4 is alphabetical.

## First-pass doubts, resolved
- **Can a forum-reported marketplace position count as T1?** No. PC066 Pantone Connect drops to T3. The forum thread opens, and its 2026-08-20 post reports position 1 with 5,404 ratings at 1.1 stars. Exchange itself could not be opened live or archived, so the figure fails README check 2.
- **Exchange rating counts from search excerpts** (Profileschool 96, Web Sharp Pro 92, ActionBrowser 82, the last one vendor-stated) stay unqualified. Exchange-only rows are T4, because their listings could not be confirmed.
- **Stale products:**
  - Coolorus 2.5.17 dates from 2021-10-30, and a 2026-08 user could not see it in Photoshop 2026.
  - Magic Retouch Pro was last updated 2020-11-05.
  - The StarXTerminator Photoshop build is 2.0.6 (2022-11-25), while its PixInsight build dates from 2026.
  - GradientXTerminator is 1.6.0 (2023-05-07).
  - Exr-IO was last updated in 2022.
  - The Photomatix plugin's Mac build lists Monterey at most.
  - Profileschool was last updated in 2019.
  These are flagged in `uncertain`, not removed, because users still install them.
- **Standalone-only check:**
  - DxO PureRAW was excluded by the first pass, but it **does** host in Photoshop: PureRAW 6 has a Smart Filter integration, and a December 2025 thread shows it under Filter > DxO Labs. Added as T-PS-017.
  - Evoto has no Photoshop plug-in (its own page, opened).
  - Hej Stylus and Lazy Nezumi work at system level.
  - Separation Studio is now standalone.
- **PC077 Exr-IO is Windows only** (exr-io.com). It is kept for Cryptomatte.
- **Luminar Neo** has four dated threads (2025-05 to 2026-06). It is held at the top of T3 because skylum.com refused reads, so no active product page could be confirmed.

## Aliases mapped to one id
- PC001: Topaz Photo AI = Topaz Photo = the "Photo" filter inside Topaz Studio.
- PC003: Nik Collection 8 and 9.
- PC012: the Exposure plug-in = Exposure X7.
- PC019: Perfectly Clear Complete becomes Radiant Photo (discontinued product, successor from the same engine owner).
- PC059: Beauty Retouch panel = Beauty Retouch 6 UXP.
- T-PS-005: QuikSeps is folded into UltraSeps (same developer).
- T-PS-010: Ultimate Retouch 2.0 to 3.9.x.
- T-PS-017: "DXO Raw 5.5" in a thread = PureRAW 5.
- T-PS-026: Extensis Connect Fonts plug-ins (Monotype, formerly Suitcase Fusion plug-ins).
- T-PS-030: ShotGrid = Flow Production Tracking.
- PC093: Loupedeck. Its successor, the Logitech MX Creative Console, is not mapped, because no Photoshop plugin was found on the Logi Marketplace page.

## Overlap with the frozen sample
- 77 PC ids are in the ranked 100. The other 23 are in the long tail: the 16 the first pass dropped, plus 7 that moved this pass (PC078, PC080, PC082, PC093, PC105, PC108, PC112).
- All 100 PC ids appear in exactly one file.
- There are 23 new ids:
  - Ranked: T-PS-017 to 026.
  - Long tail: T-PS-027 to 064.
  - Continued from the first pass: T-PS-001 to 016.

## Native-feature exclusions and changes
- **Multichannel OpenEXR import is native as of Photoshop 27.5**, per an Adobe employee in feature-request 1548334 on 2026-04-06. ProEXR moves to the long tail, kept for layered EXR export. Exr-IO stays for Cryptomatte. The Adobe "Cryptomatte broken" thread turned out to be about After Effects.
- Generate Normal Map is a **native removal**: it was removed in Photoshop 22.5. That makes NVIDIA Texture Tools Exporter the only hosted normal-map and DDS route found.
- Remove Background and Select Subject are native. remove.bg was also sunset into Canva.
- Static WebP is native, so WebPShop matters only for animated WebP.
- Pantone books were removed in 2022, which is why Pantone Connect exists.
- Focus stacking is native (Auto-Align and Auto-Blend). A 2025-07 Adobe thread says Helicon and Zerene outperform it, but both are standalone.
- Carried from the first pass without re-verification, because helpx "What's new" returned 403:
  - Generative Fill partner models.
  - Sky Replacement and Remove are native.
  - Harmonize overlaps PiXimperfect Compositing.

## Searches that returned nothing usable
- Cloudy Nights threads on StarXTerminator: none surfaced.
- Reddit threads on Photoshop plugins in 2025: no Reddit pages came back.
- Adobe Community on Portraiture for 2025-2026: none.
- Adobe Community on GuideGuide, Layer Exporter or Cutterman: none.
- Adobe Community on Flexify, Filter Forge or Focus Magic: none.
- Adobe Community on the RC Astro plugins: none.
- B&H and Adorama best-seller sorts: 403. The Best Buy popular list had no plugins.
- Creative Market sales sort: the sort parameter is ignored.
- Channel-packing (PBR) Photoshop plugin: only the 2018 Expresso Exporter.
- A hosted 32-bit float filter other than Photomatix: only the defunct 32 Float.
- Hosted focus stacking or exposure fusion: none.
- ImagePrint Black with a Photoshop plug-in: not confirmed.
- Delicious Retouch 5: none.
- Fovea Pro's current status: last news 2019.
- Shutterstock and Pexels Photoshop plugins: nothing.
- Envato Elements: the extension was discontinued on 2025-08-21.

## Ten rows I am least sure of
1. **T-PS-018 Real Paint FX (T1).** Its 10,792 sales are cumulative over about 8 years and include the action-only version.
2. **T-PS-010 Ultimate Retouch Panel (T1).** Reviews say it fails on Photoshop 2025 and later, and it is a CEP panel.
3. **T-PS-020 Magic Retouch Pro (T1).** It was last updated in 2020.
4. **PC066 Pantone Connect (T3).** Its real install base is probably the largest of any row, but it cannot be read.
5. **PC007 Luminar Neo (T3).** The evidence is T2-strength, held down by a 403 on the product page.
6. **PC021 and PC022 Retouch4me (T3).** One source is family-level, and the Photo Review date is inferred from image paths.
7. **PC077 Exr-IO (T3).** The date of the mention inside a 3-year thread was not isolated.
8. **PC101 Batch-Replace Smart Objects (T3).** The publisher is unknown and the Exchange page is unreadable.
9. **PC064 Coolorus (T3).** The 2026 user could not load it.
10. **T-PS-005 UltraSeps (T3).** The only source is a recommendation, and the QuikSeps fold is my judgement.

## New requirements from the long tail
| Requirement | Products | Hardest composition seen |
|---|---|---|
| Linked DAM assets that auto-update or prompt, with saved edits synced back | T-PS-027 Frontify, T-PS-029 Bynder, T-PS-028 Canto | Live link plus offline edit: a remote version changes while the user edits a local copy |
| Library access gated by DAM roles, and a cache whose clearing deletes linked files | T-PS-028 Canto | Permission revoked mid-session plus a re-sync of placed layers |
| Pipeline context and versioned publish through an out-of-process runtime | T-PS-030 Flow Production Tracking | Long-session bridge instability plus publish of several derived formats |
| Pen input stabilised before the host sees it (macOS) | T-PS-031 Hej Stylus (Windows: PC068) | External stroke shaping plus host canvas rotation and zoom staying in sync |
| Plugin that depends on another installed plugin (a shared loader) | T-PS-033 Sketch FX and FX Box | Loader missing or at a different version |
| Script products that install their own brushes and styles | T-PS-032 Realistic Embroidery | Bundled assets plus long cancellable generation |
| Service-backed models with user-supplied provider accounts | T-PS-034 SD-PPP, T-PS-006 Magnific | Credits run out mid-batch plus partial results already written as layers |
| Live link from the document to a user-run local inference server | T-PS-035 Cmf2Ps (also PC097) | Server restart during a run |
| Cryptomatte ID decode to layered masks | T-PS-036 CryptomatteExtractor (hosted: PC077) | Hundreds of IDs in 32-bit float |
| Pack layer groups into RGBA channels on export | T-PS-037 Expresso Exporter (unavailable) | Groups at mixed bit depth and size |
| Calibrated measurement output | T-PS-038 Fovea Pro / Forensic ID | 12-bit data held as 16-bit with calibrated units |
| Legacy binaries kept loading for years | T-PS-039 Topaz DeNoise and Sharpen legacy | A legacy crash must not take down current plugins |
| Full 32-bit float editing | T-PS-042 32 Float (defunct) | Values above 1.0 surviving every step |
| Normal maps authored in the host | T-PS-043 NDo2 (defunct; native removed in 22.5) | n/a |
| External-app round-trip for focus stacking and panoramas | T-PS-044 to 050 | Returned result at a different size from the sent layers |
| Layered EXR write-back | PC078 ProEXR | Native read plus plugin write must agree on channel naming |
| Animated WebP, cloud PNG compression, SVG round-trip, 3D-object view placement | PC080, PC082, PC112, PC105 | n/a (displaced) |

Hardest single composition seen in one real workflow: Adobe Community 1558153 (2026-04-18). A Topaz Studio Photo smart filter created in Photoshop beta 27.7 re-opened the older installed Topaz Photo AI v4 on edit. **Re-editable smart filter plus plugin identity and versioning** cannot be separated. Adobe calls it a known issue. The runner-up is Luminar Neo in thread 1619432: the plugin fails only when the file is opened from Recent, because of an OpenVINO DLL conflict between plugins. **Document-open path plus a shared native runtime** between plugins.
