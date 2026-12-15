# D02b · Premiere Pro plugin targets, second pass (checked 2026-12-15)

Companion to `pr.tsv` (ranked 100) and `pr-longtail.tsv` (68 rows). Method: plugins-home `7c1762d`
`docs/system/plan/design/targets/README.md` and `QUALITY.md` "Research beyond the 100", plus the design leads'
15 December 2026 amendment (no adoption source above 40 of the 100 ranked slots). Frozen sample ids reused from
`cases.tsv` at `7c1762d`; first-pass `T-PR-001` to `T-PR-009` kept for the same products; new ids start at `T-PR-010`
(ranked) and `T-PR-101` (new long-tail requirements).

**Status: still a prioritised shortlist, not a usage ranking.** 37 of 100 slots lack evidence (T4).
Tier counts in the 100: T1 8, T2 3, T3 52, T4 37 (first pass: 2, 4, 22, 72).

## How the pages were read

Pages were opened with a page fetcher (run through helper fetch calls; no other agents did research), plus about 33 web
searches for leads. About **325 pages opened** and about **88 failed** (26 of the failures are guessed Adobe Video
Partner slugs that 404'd; the rest are 403, 404, 418, 429 and script-only pages). The fetcher refuses
`web.archive.org`, so **no archived copy could be used**. Failed sites that matter: neatvideo.com (418 on every
page), izotope.com (429), aescripts.com and old.aescripts.com (403), helpx.adobe.com third-party plug-ins page (403),
Capterra (403), maxon.net suite page (404) and Red Giant release notes (403), motionbro.com (403), Adobe Exchange
(renders only by script, so no ratings or installs), LucidLink and Runway help centres (403), Insta360 blog (403).
Rows that rely on a page that did not open say so in `uncertain`.

## Per-source slot counts (ranked 100)

| Adoption source (primary) | Slots | Tier |
|---|---|---|
| Adobe Video Partner directory (host-vendor partner listing), capped | 40 | T3 |
| Vendor product page only (each vendor its own source) | 37 | T4 |
| Adobe Community forum threads (practitioner) | 13 | 3 × T2, 10 × T3 |
| Videohive "Premiere Pro templates" sorted Best sellers | 5 | T1 |
| Trustpilot review counts | 3 | T1 |
| ProVideo Coalition reviews | 2 | T3 |

No source exceeds 40. The partner directory qualified 55 products; it is alphabetical by partner, so "internal order"
meant A–Z by partner then product. The 15 over the cap (Pixelan SpiceMaster, proDAD ×3, Projective Strawberry,
RE:Vision ×6 except Twixtor, Simon Says, Tangent, Wipster, Jumper) entered as T4 at the top of the T4 block, ahead of
vendor-only rows, because they still have more evidence than those rows. **This is the most arbitrary part of the
list**: the cap plus an alphabetical source drops technically demanding RE:Vision tools to T4.

**Slots lacking evidence: 37 (all T4).** A further 40 T3 rows rest only on a company-level partner listing, not on
any practitioner source.

## T1 figures (each opened at its URL on 2026-12-15)

- Videohive Best sellers: positions 1–60 opened, each item page read. Only 5 items ship or name a Premiere
  extension (positions 1, 3, 14, 18, 27). Sales are cumulative, not per period. Position 60 (ouss Montage pack) has
  a conflicting page and was left out; borderline items that only *work with* a separate free panel (EasyEdit Viewer,
  WizzyMotion, CandyMustache Hub, AtomX-supported packs, Motion Bro-dependent packs) were not counted as products.
- Trustpilot: AutoCut (`autocut.fr`, 403 reviews, 4.8), AutoPod (6, 2.3), PrimCut (5, 4.1). Company profiles, not
  per-product. Not comparable with Videohive sales; the T1 block is source-ordered, not one order.
- The first pass's two T1 figures: Capterra AutoCut could not be opened (403; archive refused) and is replaced;
  the "MYFX Transitions" Videohive figure was a **comment page** (`comments/27583997`) of item 34783327
  (RoyalPixels, now 1,671 sales, 65 ratings, last update 2024-01-13). `videohive.net/item/x/27583997` redirects to an
  unrelated stock photo.

## Inclusion and exclusion rules

- Eligible: a third-party product the editor installs and runs inside Premiere Pro or that drives Premiere through
  a plugin interface: effect, transition, importer, exporter, CEP or UXP panel, VST3 hosted by Premiere,
  control-surface plugin, service extension. Must have a current product or vendor page.
- **Control surfaces (first-pass doubt 1).** MX Creative Console is a real plugin: it is added as a control surface
  ("LogiPlugin") under Premiere's Control Surface preferences (Logi support article). TourBox shows only shortcut and
  macro mapping, so it moved to the long tail as a counterexample. Elgato publishes no Premiere plugin (only
  profiles; its own plugin is for Photoshop); the ranked row is now the third-party SideshowFX Stream Deck plugin,
  which drives Premiere parameters beyond shortcuts. Tangent panels support Premiere's Color Mode. Loupedeck's 5.9
  marketplace stops installs from December 2026 (vendor notice 2026-12-09); Loupedeck hardware sales ended 2025.
- **Host vendor's plug-ins page (doubt 2).** `helpx.adobe.com/.../plug-ins.html` refused reads (403) and the archive
  was refused, so whether it is current is **unverified**. It is no longer used. The Adobe Video Partner directory
  (`adobevideopartner.com/find-a-partner/`, opened, about 280 partners, no display date, copyright 2024, image paths
  dated 2026) replaces it as the host-vendor partner listing. A partner page is company-level; it gives T3 only to
  products **published** by that partner (so FxFactory's listing does not cover Yanobox or Accentize products sold
  through its store).
- Bundles and suites count once. Affiliate posts, competitor blogs (Cutback, PremiereCopilot, AutoCut, FireCut,
  Unifab, CapCut, Filmora), stock-vendor roundups and vendor user counts are recorded and never raise a tier.
  Digital Production news items that relay vendor announcements are not practitioner sources.
- T2 needs two independent practitioner sources dated 2024-12-15 or later **and** an opened product page. iZotope
  RX has two sources but its site rate-limited, so it stays T3. Neat Video is T2 although neatvideo.com refused every
  read: its Premiere 2026 support comes from a news preview. Treat that as the weakest T2.
- Order: T1 by source then figure; T2 and T3 by number of practitioner sources, recency, name; partner-only T3 in
  directory order; T4 capped-partner rows first, then vendor-only rows A–Z.

## Native-feature exclusions (with the edition that made them native)

| Feature | Native since | Effect on rows |
|---|---|---|
| Film Impact transitions and effects | Premiere 25.5 (Adobe acquisition; old licences worked until Nov 2026) | Excluded (T-PR-027 long tail). A Sept 2026 thread still reports "Film Impact" plugins vanishing in 26.5 |
| Object Mask (track and isolate) | 26.0 (Jan 2026), refined 26.2, 26.3, 26.5 | Kept FxFactory Background Remover (PR055) as overlap, not excluded |
| Media intelligence search | listed under 26.0 in release-note excerpt | Kept Jumper (offline, visual) as overlap |
| Generative Extend | present by 26.0; more sources 26.5; fills transition handles in 27.0 | No third-party row depends only on it |
| AI Assistant panel | 27.0 (Nov 2026) | Overlaps PremiereCopilot (T-PR-021) |
| Caption translation | 2025 (beta Dec 2024) | Overlaps Simon Says, Verbit |
| Speech to Text, Text-Based Editing | before 2024 | Transcriptive Rough Cutter displaced (discontinued) |
| Sync by audio, multicam | long-standing | PluralEyes displaced (limited maintenance 2023-02-01, support ended 2024-02-01); drift correction remains a long-tail requirement |
| Canon Cinema RAW Light | native; new cameras in 26.3 | No Canon plugin exists for Premiere |
| OpenEXR import | native | ProEXR displaced |
| OTIO import and export, AAF export | native (date not confirmed) | No third-party interchange plugin found |
| Loudness Meter and export normalisation | native | NUGEN LM-Correct panel kept only in long tail (vendor says it is broken on latest Premiere) |
| VFR handling | improved handling in beta Sept 2026 | No VFR conform plugin found; Shutter Encoder (standalone) is the route editors are told to use |

## Aliases mapped to one id

AutoCut Angles, AutoCut Podcast → PR017. MYFX Transitions / Essential Transitions for Premiere Pro → T-PR-001.
Supertone Clear / Goyo → PR078. Premiere Composer → PR020. Mercalli V2 Pro → Mercalli V6 for Adobe (PR044).
Voukoder → Voukoder Pro (T-PR-006). Stream Deck Premiere profiles: Elgato row (T-PR-009, long tail) vs SideshowFX
plugin (T-PR-023, ranked). Loupedeck CT/Live/+ → T-PR-025. Red Giant and Maxon partner pages → one publisher.
CINEPUNCH (T-PR-011) and Premiere Pro FX (PR023) share an author but ship different extensions; kept separate.

## Overlap with the frozen sample

All 100 frozen PR ids appear once across the two files. In the ranked 100: 78 frozen ids (PR001–004, 006, 008, 010,
011, 013, 015–017, 019–024, 026–038, 041–048, 050–052, 054–056, 059, 062–068, 070, 071, 075–077, 079, 081–087,
089–092, 095–097, 099–103). In the long tail: 22 (PR005, 007, 009, 012, 014, 018, 025,
039, 040, 049, 057, 058, 060, 061, 069, 072, 073, 074, 078, 080, 093, 098). 22 ranked rows are new ids.

## Changes from the first pass

Out of the 100: Cinema Grade (discontinued 2025), Frischluft FreshCurves, Lenscare and Flair (no current Premiere
listing), RE:Match (Premiere list ends at 2020), Samurai Sharpen (page 404), EZTitles (plug-in page not found),
TourBox and Elgato profiles (shortcut mapping), and T4 overflow with unreadable pages (Soundstripe, AEJuice Pack
Manager, Easify, Drag Zoom Pro, Runway) plus Clear (vendor does not name Premiere). In: Videohive panel best sellers
(replayer, CINEPUNCH, BASE/ATOMX), Autokroma Vizual, Cutback Premiere Assistant, Insta360 Reframe, Strawberry, Simon
Says, Tangent, Wipster, Kollaborate, PremiereCopilot, Quickture, Spotlight FX, SideshowFX.

## Searches that returned nothing useful

- aescripts Premiere best sellers: storefront tabs only, and every aescripts page refused reads.
- Reddit r/editors and r/premiere plugin threads: no Reddit results in any query.
- A survey of Premiere plugin use: none; only host-level survey data.
- Creative COW 2025 threads on Sapphire, Beauty Box, Magic Bullet, Mocha: none.
- Adobe Community threads naming Excalibur, Motion Bro, Animation Composer (other than one), AEJuice, Mocha Pro,
  Gyroflow, Influx, AfterCodecs, Voukoder, dxRevive: none.
- A third-party VFR conform plugin; Vordio, AATranslator or EDL-X as Premiere plugins; a third-party broadcast
  legaliser plugin; a render-management plugin for Premiere: none (Nexrender, Dataclay and Zaxwerks are After
  Effects only).
- Peakto for Premiere (CYME): product URL 404. GoPro FX Reframe: 404. OmniScope vendor page: 404. Canon RAW plugin:
  none (native). Leximo is a Chrome extension, not a Premiere product; excluded.
- ftrack, Ziflow, Filestage Premiere pages: 404. Mimir: DNS failure. EditShare: 429. Avid MediaCentral panel: 404.

## Ten rows I am least sure of

1. T-PR-010 replayer Seamless Transitions: the "plugin" is unnamed and may only install presets.
2. T-PR-011 CINEPUNCH vs PR023: same author; a reviewer may merge them as one suite.
3. PR041 Neat Video at T2: no vendor page opened; edition support from a paywalled preview.
4. PR015 AutoPod at T1: six 1-star billing reviews are a count, not a sign of use.
5. PR035 Magic Bullet Suite: release-note excerpt suggests Looks may not be listed for Premiere 2026.
6. T-PR-015 Insta360: manual and blog did not render; evidence is the partner page and a search excerpt.
7. PR011 BeatEdit: only the partner page opened; aescripts refused, so current edition unverified.
8. PR044 Mercalli V6 for Adobe: no product page opened, only the proDAD home page.
9. T-PR-012 BASE/ATOMX: the extension is not in Files Included and the item was last updated in 2022.
10. The 40 partner-only T3 rows as a block: company-level listing, alphabetical cut, no practitioner source.

## New requirements added by the long tail

| Requirement | Products that need it |
|---|---|
| Sub-sample alignment of several mic clips, written back | Sound Radix Auto-Align Post 2 |
| Composition import of a multi-file package (CPL, supplemental packages) | Marquise IMF Importer |
| Patch a range into an existing rendered master in place | Cinedeck cineXinsert |
| Edit growing files; build multicam from logged live switches | Softron MovieRecorder and Multicam Logger |
| Time-ranged metadata from an external logger with clock reconciliation | Lumberjack Builder, Kyno, Pomfort Silverstack |
| Cloud workflow state (logging, subtitles) synced with the project | Limecraft panel |
| Text selections to edit decisions (EDL) and captions to SRT | Trint panel |
| Per-language generated dialogue tied to picture timing | Deepdub GO |
| Generate and replace-in-place voiceover from script text | WellSaid Voiceover |
| Music rendered to the cut length with keyframed intensity | Filmstro |
| Search a local SFX library and spot a range at the playhead | Basehead |
| Live transport and timeline sync with an external audio app | Audio Design Desk |
| Projection-aware (360) sampling and 3D displacement | Mettle Mantra VR / FLUX / FreeForm Pro |
| Program frames to output hardware; deck control | AJA Desktop Software, Blackmagic Desktop Video |
| Modular control hardware whose layout changes at runtime | Monogram Creative Console |
| Frame tap to an external scope/QC process with HDR stats | Nobe OmniScope |
| Long-running human-in-the-loop service job with status | Verbit |
| GPU-texture (DXT) codec export with alpha | HAP plugin for Adobe CC (disguise) |
| Custom on-screen controls for a transition in the Program monitor | FxFactory Block Party |
| Whole-sequence loudness measure and correction to a target | NUGEN LM-Correct (currently broken in latest Premiere) |
| Clock-drift correction across long takes (now native sync lacks it) | PluralEyes (discontinued) |
| Plugin distribution channel closes while installs keep working | Loupedeck CT/Live |
| Versioned, locked project files across users | Hedge Postlab, Strawberry (ranked) |
| Counterexamples with no plugin requirement | TourBox, Elgato Stream Deck profiles, Danimotions pack |

**Hardest composition seen in one real workflow.** Softron's edit-while-ingest plus its Multicam Logger XML: the
editor builds a multicam sequence from logged live switches while every angle is still a growing file. That
combines a source whose duration changes under an open timeline with generated sequence structure that must be
rebuilt as the files grow. A close second is Sound Radix alignment on a multicam podcast that AutoPod then
re-cuts: sub-frame offsets on every mic clip must survive an automated ripple edit of the whole sequence.

## Limits

No sales or install figure covers more than one marketplace; no source measures current-period use. Adobe Exchange
renders only by script, so its ratings stayed out of reach. Archive copies could not be used at all.
