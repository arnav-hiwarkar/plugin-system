# D02 · After Effects targets, second pass (T1b): notes

Written 15 December 2026. Method: `targets/README.md` and `QUALITY.md` "Research beyond the 100" at plugins-home `7c1762d`, plus the amendment of 15 December 2026 (no source fills more than 40 slots). Inputs: frozen sample `cases.tsv` (AE001–AE100, unchanged) and the first-pass list `targets/pass1/ae.tsv` and `ae-notes.md` (read in full, not edited).

Files in this folder:
- `ae-store.tsv` is the first-pass list (store view). Only the `uncertain` column changed (see §8).
- `ae.tsv` is the amended ranked 100.
- `ae-longtail.tsv` has 75 rows outside the 100. Each `rationale` starts with the requirement the row adds.

## Header: slots per source and evidence shortage (amended 100)

| Source (primary per row) | Slots | Ranks | Tier |
|---|---|---|---|
| aescripts.com Bestseller sort, archived 26 Apr 2026 (first pass) | **40** | 1–40 | T1 |
| Flashback Japan sale top-10 pages, 25 Nov 2024 to 3 Dec 2026 | **14** | 41–54 | T1 |
| r/AfterEffects and r/MotionDesign threads, Feb 2025 to Oct 2026 (my own tally of 14 threads) | **22** | 55–83 (T2), 99 (T3) | T2, T3 |
| CGWorld / Nanogram studio tier list, 27 Nov 2026 | **19** | T2 rows plus 84–98 | T2, T3 |
| Adobe Community threads, 2025–2026 | **3** | Twixtor, Mocha Pro, Orb | T2, T3 |
| School of Motion, 6 Feb 2026 | **2** | AEJuice Pack Manager, Rubberhose | T2 |

- **Tiers:** T1 54 (40 store + 14 Flashback), T2 29, T3 17, T4 0.
- **Slots lacking evidence (T4):** 0. The 17 T3 slots rest on a single practitioner source. Fifteen of them come from one 13-person studio, so read the bottom of the list as a weak shortlist.
- **Largest source:** aescripts at 40, which is the cap. Each T2 row is counted under its primary source (the one with the most mentions; ties go to the most recent). The Reddit threads are treated as one source family for the cap.
- **Cross-source order is a convention, not a measurement.** All store rows come first (they keep their order), then the Flashback rows, then T2 and T3. A Flashback T1 position cannot be compared with an aescripts T1 position. This is the literal reading of "keep each source's internal order; fill the remaining slots in tier order". A reviewer may prefer interleaving the two T1 sources; that would move, for example, Red Giant Complete and Overlord above store ranks 30–40.

## 1. Sources (dates, what they show, independence)

| ID | Source | Date | What it gives | Independence / limits |
|---|---|---|---|---|
| S1 | aescripts AE Bestseller sort, Wayback (first pass) | 26 Apr 2026 | 36 directly ordered positions plus tag sub-lists | Single store. Free checkouts are probably counted (inferred) |
| FBJ | Flashback Japan, "人気プラグイントップ10" pages: november-sale-2024-top-10 (posted 25 Nov 2024), april-sale-2025-top-10 (14 Apr 2025), november-sale-2025-top-10 (2 Dec 2025), april-sale-2026-top-10 (22 Apr 2026), november-sale-2026-top-10 (3 Dec 2026). Index: https://flashbackj.com/sale-plugins-top-10 | 2024-11 to 2026-12 | Ten positions per sale. Read live with curl on 15 Dec 2026 | Independent reseller (it also resells aescripts items). Popularity during sales only; the basis (units or revenue) is not stated; Japanese market. Ties at 10 occur. One non-plugin (EDIUS 11) excluded |
| RD | 14 Reddit threads read as comment trees through the public Arctic Shift archive API (`/api/comments/tree?link_id=…`) on 15 Dec 2026. IDs and first-comment dates: 1ik7f62 (7 Feb 2025), 1mouu6k (13 Aug 2025), 1n9xjcn (6 Sep 2025), 1nzy54p (6 Oct 2025), 1owe60w (13 Nov 2025), 1pikubs (9 Dec 2025), 1q04f1l (31 Dec 2025), 1qz9usy (8 Feb 2026), 1rm8jo1 (6 Mar 2026, r/MotionDesign), 1rx9u54 (18 Mar 2026), 1swepd6 (26 Apr 2026), 1tlu8ui (23 May 2026), 1us4cq5 (9 Jul 2026), 1x1f2w0 (9 Oct 2026) | Feb 2025 to Oct 2026 | Per product: threads naming it and distinct authors | Each thread is an independent community source. I recomputed the counts with my own regex. I excluded vendor self-promotion: the Kease, Shade and Mover author posted their own links, and the Keyframe Wingman posts read as promotion. A product named by one author in several threads counts once (Beatgrid; MarkerMaestro counts 2). Regex false positives were checked by hand for neat, signal, flex, rift, modulation, limber, newton, plexus, continuum and Motion Bro. Removed after the check: Neat Video in 1x1f2w0 ("is neat"), Newton in 1x1f2w0 (a price complaint), Plexus in 1qz9usy ("dates your work") |
| MZ | mouzeclick, "Best After Effects plugins: what Reddit recommends", updated 31 Oct 2026 | 2026-10 | Thread list and their own tally | Used **only to find thread IDs**. The publisher sells competing AE tools. Its counts differ from mine, for example Deep Glow 13/15 there and 9/14 here. Not cited as evidence |
| NG | CGWorld series "After Effects プラグイン攻略本" Vol.1, Nanogram (Tokyo motion studio), https://cgworld.jp/regular/202611-aetier-01.html | 27 Nov 2026 | Tier SS to C for 47 plugins and scripts, from 13 staff scoring function, versatility and cost | Studio workflow post, counted as independent practitioner. Limits: grades mix cost with use; the series was proposed to Born Digital and carries Toolfarm Japan product images and links (sponsored context) |
| SoM | School of Motion, best AE plugins 2026 (first pass P1) | 6 Feb 2026 | Names | Training provider (first-pass check found no affiliate parameters) |
| AC1 | Adobe Community "Free plugins for Adobe After effects" (first pass P2) | 6 Jan 2026 | Names | Community thread |
| AC2 | Adobe Community "Can't Apply Mocha Pro Mask ML in After Effects" | Mar 2026 | Use evidence (a bug report from a user) | Search excerpt only, not opened |
| AC3 | Adobe Community "glitchy frame" (Twixtor, Mar 2026) and "60fps time remap twixtor lag" (Feb 2025) | 2025–26 | Use evidence | Search excerpts only |
| PVC | ProVideo Coalition, Chris Zwar (first pass P3) | 7 Apr 2025 | Neat Video | Practitioner article |

## 2. Inclusion rules applied
1. All first-pass rules still hold: third-party product, runs inside AE, one row per product, suites counted once, bundles and asset packs excluded, products I could not identify excluded.
2. Amendment: at most 40 rows per source. Ranks 1–40 are store-view rows 1–40 in their order. Store-view products ranked 41–100 can enter only on evidence from another source. Ten did: Shadow Studio 3, CuttanaNir2, Dust Transition, Rift, Signal, AE Global Renamer 2, Flex, Auto Crop 3, TextBox 2 and Dropletee.
3. Order within T1 (Flashback): best position, then the number of lists the product appears in.
4. T2 requires two or more independent practitioner sources dated on or after 15 Dec 2024, plus an active product page. Order: number of sources, then the latest source date, then name.
5. T3 has one source. Order: the Nanogram grade (SS, S, A, B, C, then article order), then ungraded rows by recency (Beatgrid, Orb).
6. An asker wanting a product (demand) is not counted as use. This affects the Adobe Community threads of 3 Jul 2025 (Twixtor, Sapphire) and the Creative COW request for a flash checker.
7. Flashback rows also carry the store-view rank where one exists. Evidence from the same store never raises a tier twice.

## 3. Aliases mapped to one id

| id | Names seen |
|---|---|
| T-AE-085 Red Giant Complete | Red Giant Complete; "Red Giant suites"; Trapcode Suite (Particular AE016, Form AE017, 3D Stroke AE018); Magic Bullet Suite (Looks AE032, Colorista AE033); Universe AE003; VFX Suite (King Pin AE006, Spot Clone AE007, Lens Distortion Matcher AE008, Primatte AE009, Supercomp AE010, Optical Glow AE030); Real Lens Flares AE027; Maxon One includes it. Membership comes from retailer and press excerpts (DMW, B&H) and the frozen-sample naming; Maxon's page does not list the members |
| AE001 Sapphire | Boris FX Sapphire 2025, 2026 and 2027; "Sapphire suite" |
| AE002 Continuum | BCC; Boris Continuum 2026/2027 |
| AE004 Mocha Pro | Mocha Pro and Mask ML. **Mocha AE (bundled with AE) is a different, excluded product** |
| Boris FX Suite | Bundle of Sapphire, Continuum, Mocha Pro, Silhouette and others. Members are counted separately because each sells on its own and has its own evidence. Red Giant Complete is counted as one row because the reseller ranks the bundle itself. This asymmetry is a known weak point |
| AE088 Overlord | Overlord, Overlord 2 (Flashback), "Overload" (a typo in 1tlu8ui) |
| AE076 Motion Studio | Motion 4 (superseded), Mt. Mograph Motion Studio |
| AE053 Duik | Duik Angela (current), Duik Bassel (older) |
| AE039 RSMB | ReelSmart Motion Blur v6, v7 |
| AE035 Beauty Box Video | 5.0, 6.5 |
| AE031 Lenscare | Lenscare for AE, Lenscare for After Effects |
| AE080 KBar3 | KBar, KBar 3 |
| T-AE-049 Shadow Studio 3 | Shadow Studio |
| T-AE-087 m's Halftone | ms Halftone |
| AE065 Auto Crop 3 | Auto Crop |
| AE019 Element 3D | Element, E3D, Element 3D v2 |
| T-AE-015 Pixel Sorter 4 | Pixel Sorter (NG, version not given) |
| AE011 Lockdown | Lockdown 3 (aescripts), Lockdown 4 (sample) |
| AE014 Blace 2 | BlaceFX (aescripts sale list) |
| T-AE-090 Fast Bokeh Pro 2 | Fast Bokeh |
| AE097 Templater | Templater Pro, Bot, Rig editions |

## 4. Overlap with the frozen sample (by id)
- **In the amended 100 (42 ids):** AE001 AE002 AE004 AE019 AE020 AE021 AE024 AE025 AE026 AE028 AE029 AE031 AE035 AE037 AE038 AE039 AE048 AE050 AE051 AE053 AE054 AE056 AE057 AE058 AE059 AE060 AE062 AE063 AE064 AE065 AE072 AE076 AE077 AE078 AE079 AE080 AE084 AE085 AE086 AE088 AE093 AE094. T-AE-085 also stands for 14 sample ids through suite membership (AE003, AE006–AE010, AE016–AE018, AE027, AE030, AE032, AE033).
- **In the long tail (40 ids):** AE005 AE011 AE012 AE013 AE014 AE015 AE022 AE023 AE034 AE036 AE040–AE047 AE049 AE052 AE055 AE068–AE071 AE073–AE075 AE083 AE087 AE089–AE092 AE095–AE100.
- **In neither list (5):** AE061 Ray Dynamic Color 2, AE066 Zorro, AE067 Mask & Layer Splitter, AE081 Expressionist, AE082 Automation Toolkit Free. No evidence turned up for these in this pass, and their requirements are already covered.
- The first pass's new ids T-AE-001 to T-AE-084 are kept. New ids in this pass are T-AE-085 to T-AE-119.

## 5. Native-feature and other exclusions
| Candidate | Reason |
|---|---|
| Mocha AE | Ships with AE. Mocha Pro is the third-party product |
| Cinema 4D Lite / Cineware | Ships with AE |
| Keylight, Cycore CC effects, EXtractoR / IDentifier | Third-party code bundled with AE, so host-native for this purpose |
| Substance 3D materials, native 3D model import (Advanced 3D) | Adobe features. Element 3D is kept because its import, replication and material features go beyond them; noted in its row |
| OCIO / ACES colour management | Native in current AE (my understanding; not re-verified this session). No third-party OCIO plugin was added |
| VR Comp Editor and VR effects (formerly Mettle SkyBox) | Native since Adobe bought SkyBox. Mantra V2 and GoPro FX Reframe stay because they are separate third-party products |
| fnord ProEXR, Cryptomatte | Left out pending a check of what AE now ships for multichannel EXR and Cryptomatte. ft-UVPass and RE:Map cover the "texture lookup driven by a render pass" requirement |
| EDIUS 11 (Flashback #10, Dec 2026) | Not an AE plugin |
| Kease, Shade, Mover, Keyframe Wingman | Evidence was only their authors' own posts |
| SmartRekt, Exte, autoParallax 2, TMC Plugins Pack, Extrude | Named by the sources but I could not identify the product or publisher. Extrude exists on aescripts, but the author was not found, so it was left out |
| Camera Crew | Carried over from the first pass: publisher unverified |

## 6. Searches that returned nothing usable (exact text)
- `B&H best selling After Effects plug-ins Boris FX Sapphire Red Giant`: only product pages; the bestseller sort was not reachable (403)
- `School of Motion state of the industry survey plugins used percentage Trapcode Element 3D`: no plugin percentages in any survey excerpt
- `G2 Boris FX Sapphire reviews After Effects plugin`: no Sapphire page; Boris FX seller page only (30 reviews across products)
- `job posting motion designer "Trapcode" "Element 3D" "After Effects" required 2025`: two loose postings (Trapcode/Universe; AEUX/Lottie/Element 3D) without dated detail. Not counted
- `befores & afters 2025 Mocha Pro Sapphire used on series VFX breakdown After Effects`: nothing tying a 2025 show to AE plus these plugins
- `LinkedIn Learning course Trapcode Particular OR "Mocha Pro" OR "Element 3D" After Effects 2025`: only 2018-era courses
- `Plexus OR Stardust OR "Trapcode Particular" After Effects course syllabus 2025 motion design school`: nothing in the window
- `"Continuum" OR "Universe" Red Giant OR "Boris FX" After Effects editor forum 2025 2026 "I use"`: only 2019 AE threads and a Vegas thread
- `provideocoalition 2025 review After Effects plugin Continuum OR Sapphire OR "Mocha Pro" OR "Neat Video" OR Twixtor`: monthly news only
- `Toolfarm top 10 plug-ins votes 2025 OR 2024 After Effects`: latest found is 2020
- `ボーンデジタル OR "Toolfarm Japan" 売上ランキング After Effects プラグイン 2025 OR 2026`: no sales ranking
- `videohive After Effects add-ons best sellers scripts sales`: no reachable sorted list
- `After Effects plugin photosensitive epilepsy flash check OR Harding test extension`: **no AE plugin found**. Only standalone tools (PEAT, EA IRIS library) and non-AE filters. Accessibility flash checking remains a gap with no third-party AE product
- `After Effects plugin fluid simulation OR cloth simulation 2025 aescripts`: found Physic3D and Aquon (vendor evidence only)
- Not searched for lack of time: crowds, stereoscopic (non-360) 3D tools, a live link to Unreal Engine. These are open directions, not confirmed gaps

## 7. Sources that failed to open
- bhphotovideo.com and toolfarm.com: HTTP 403 (live). Their Wayback copies could not be fetched by the web reader ("unable to fetch from web.archive.org"), and Wayback CDX queries through curl timed out.
- exchange.adobe.com: returns an empty JavaScript shell, so no ratings or sort options.
- Arctic Shift: rate limited. Threads 1vg2p3y (r/MotionDesign, Aug 2026) and 1i1yzyh (Jan 2025) never loaded, and the post-title endpoint timed out. Thread titles come from the MZ list only.
- neatvideo.com: HTTP 418 (bot block). Video Copilot `/products/fxconsole`, `/products/saber`, `/products/orb` and old blog paths: 404. Tutorial or blog pages are cited instead.
- maxon.net/en/maxon-studio and mettle.com/product/nebulosity: 404 (Nebulosity may be discontinued). digitalanarchy beautyVideo old path: 404 (new path used). zaxwerks.com, geolayers.net and goodbyegreenscreen.com: connection failure.
- aescripts.com: 403 live, so every aescripts URL was confirmed only through the Wayback availability API (capture date noted in the row where it matters). glitch-7in1, bg-renderer-max, automation-blocks, mantra-v2 and aeux had no capture.
- A search result attributed a Physic3D note to CG Channel post p=180719. On opening, that post is about a Blender add-on (Flo-Dynamics), so the attribution was dropped. An unofficial download site describing Aquon was seen in search and deliberately not used.

## 8. Corrections to the store view (`uncertain` column only)
- Every row said the store sort "includes free checkouts". The first-pass notes only infer this, so the cell now says "probably counted (inferred …)".
- Sixteen rows now record re-confirmed availability after April 2026 (Flashback Dec 2026, Nanogram Nov 2026, or a Wayback capture in Dec 2026): Deep Glow 2, Flow, Motion Tools Pro, Furikake, EaseCopy, YY_Ramp+, TextBox 2, Signal, Dust Transition, Shadow Studio 3, Dropletee, Auto Crop 3, Pixel Sorter 4, Flex, GEOlayers 3, TypeMonkey. No other column changed (checked by diff).

## 9. The ten rows I am least sure of (amended 100)
1. **AutoSway (43)**: strong in Japan only. The publisher name comes from a translated excerpt, and no English-language source names it.
2. **m's Halftone (48)**: the same Japanese-only pattern. Publisher "AE_OFF" from an excerpt.
3. **BlenderAe2 (52)**: a single Flashback appearance (Nov 2024, the oldest list) and one Reddit mention.
4. **Void (60)**: six threads, but it is a free Battle Axe freebie. Popularity in threads may not mean daily use.
5. **MarkerMaestro (77)**: two distinct authors; the author was not read.
6. **AEJuice Pack Manager (79)**: product URL not confirmed (site home cited). One of the two sources is a roundup-like SoM article.
7. **Element 3D (64)**: named often but described as ageing ("close to abandoned" per MZ; NG tier C). Use could be declining.
8. **Glitch 7in1 (92)**: publisher (AESweets) from a Toolfarm search excerpt, URL not opened. Single studio source.
9. **Watchtower (88)**: a $25 Gumroad tool known from one studio list and a ProVideo Coalition news note.
10. **Orb (100)**: one 2026 community mention of a 2018 product; maintenance unknown.

Also fragile: the T3 rows from Nanogram rest on one studio's taste, so Fast Camera Lens Blur, HandyCam, Map Ramp and Diopter could be swapped for other single-source items without a better rule.

## 10. New requirements added by the long tail

"Hardest composition seen" is filled only where a real workflow combining two requirements was observed in a source. Otherwise it says not observed.

| Requirement | Products (long-tail rank) | Hardest composition seen in a real workflow |
|---|---|---|
| Persistent simulation state across frames (cloth, fluid, emitter pre-roll) | Physic3D (1), Aquon (2), Particle Illusion (3) | Not observed for these; in the 100, NG calls Newton a rarely drawn but powerful tool |
| Bake simulation to native keyframes (sim to document writes) | Physic3D (1) | Not observed |
| 3D object, head or camera solve against a mesh | GeoTracker (4), SynthEyes (5), Lockdown (10) | Not observed |
| Texture lookup driven by another layer's UV or ST pass | ft-UVPass (6), RE:Map (7) | Not observed |
| Learned depth over a sequence | Depth Scanner 2 (8) | Not observed |
| Normal-map derivation for relighting | Normal Mapper (9), AI Relight (54) | Not observed |
| Import external tracking data into native rigs | MochaImport+ (11) | Not observed |
| Layered file to z-spaced 3D layers | pt_Multiplane (12) | Not observed |
| Data-driven batch versions and per-row render | Templater (13), Plainly (14) | Reddit 1tlu8ui: Pseudo Effect Maker and text-size extraction used for templating (template controls plus layout measurement) |
| Network map tiles and geodata | GEOlayers 3 (15) | Not observed |
| Live text bounds driving other layers | Pins & Boxes (16); also TextBox 2 in the 100 | NG: TextBox 2 bounds plus the AE render cache produce occasional render errors (text measurement × host caching) |
| Custom glyph or type engine | Font Manager (17) | Not observed |
| Camera automation from text occurrences | TypeMonkey (18) | Not observed |
| Pose-space blending from a 2D controller | Joysticks 'n Sliders (19) | Not observed |
| Deformer generating attachment nulls | Bendio (20) | Not observed |
| Mesh displacement through the comp camera | FreeForm Pro (21), Nebulosity (69) | Not observed |
| Speech or audio to visemes, beats, bands | Auto Lip-Sync (22), BeatEdit (47), Universal Audio 2 (48) | Not observed |
| Camera-profile colour transform with exposure-dependent grain | FilmConvert Nitrate (23) | Not observed |
| Temporal window over many frames (deflicker, field reconstruction) | Flicker Free (24), FieldsKit (42), Twitch (70) | AC3 (Twixtor, in the 100): 30 fps footage retimed in a 60 fps comp glitches with GPU acceleration on (temporal sampling × GPU path) |
| Background, distributed or queued rendering and process control | BG Renderer MAX (25), RenderGarden (26), QueueMaster (27) | Not observed |
| Pre-delivery checks (spelling, solos, mutes) | PreFlight (28), AE Spell Checker (62) | Not observed. **No photosensitive-flash checker exists as an AE plugin** (failed search) |
| Packaging: collect media, convert and relink, rewrite expressions | Root (29), Smart PSD to PNG (30), ExpressionUniversalizer (31) | Not observed |
| Third-party import and export codecs | AfterCodecs (32), Influx (33), GifGun 2 (34) | Not observed |
| Visual programming that edits the project | Automation Blocks (35) | Not observed |
| Pipeline tracker integration (load, publish, version) | Flow Production Tracking toolkit (36) | Not observed |
| Pixels carried from earlier frames (datamosh, feedback) | Motion Mosh (37), Zaebects Fryer (38) | Not observed |
| Seeded randomness repeatable under parallel rendering | Data Glitch 2 (39) | Not observed |
| Correspondence-guided morph from two animated masks | RE:Flex (40) | Not observed |
| Output buffer larger than input (learned upscaling) | REZup (44), ScaleUp (55), Neural Enhancement Suite (56) | Not observed |
| Live round trip with an external editor (raster frames, vector paths) | Paint Link (45), PathLink (46) | Forum excerpt (BlenderAe2, in the 100): Blender rotation arrives as orientation keys and breaks motion blur (scene interchange × motion blur) |
| Remote content search and licensing | Boombox (49), Wander (72), Maxon Studio (73) | Not observed |
| Host plugin calling a separately installed app or model | Topaz Video AI (50) | Not observed |
| Learned segmentation (prompted, person, face) over time | Goodbye Greenscreen 2 (51), Mask Prompter 3 (52), Blace 2 (53) | AC2 (Mocha Pro, in the 100): applying a Mask ML matte in AE stops the timeline updating (learned matte × host frame cache) |
| LLM agent writing and running scripts on the open project | Klutz GPT (57), AE GPT (58), Linkup Pro (59), QuickScript (60) | Not observed |
| Speech transcription to timed captions; subtitle files and network fetch | AutoCaption (61), Subtitle Pro (63), pt_ImportSubtitles (64) | Not observed |
| 360 projection-aware effects and reframing | Mantra V2 (65), GoPro FX Reframe (66) | Adobe Community 2025: GoPro FX Reframe on Insta360 X4 in AE 25.2 shows lines and distortion unless GPU acceleration is turned off (360 projection × GPU path) |
| Nested full application inside an effect (roto/paint session) | Silhouette (67) | Not observed |
| On-canvas brush sampling tool | Composite Brush (68) | Not observed |
| Layer grouping that scopes an adjustment | Workflower (71) | Not observed |
| Overlay render of the project's own structure | Cyclops 3 (74) | Not observed |
| No new requirement (kept as displaced) | DE:Noise (41), SmoothKit (43), Digit Fiddler (75) | — |

**Hardest composition seen across both lists:** NG reports that the studio uses **Neat Video to denoise 3D renders so it can cut render sample counts**. That composes a temporal multi-frame denoise (AE037) with an upstream multichannel render pass, and the denoise window must not cross shot boundaries in a 32-bit comp. A close second, though it is reseller marketing text rather than an observed workflow, is Flashback's Dec 2026 description of Lenscare used with Trapcode and Element 3D to set depth of field. That needs a depth layer from one plugin's 3D scene feeding a defocus in another (scene data × multi-input).

## 11. Ten most technically demanding products across both lists
1. Mocha Pro (AE004): planar tracking job, learned masks, remove-from-distant-frames, an embedded app UI.
2. Silhouette (AE005, long tail): a nested node application inside an effect, with timed paint.
3. Twixtor (AE038): optical flow over many frames with fractional source times.
4. Red Giant Complete / Trapcode Particular (T-AE-085): GPU particles in comp-camera space with layer emitters and pre-roll.
5. Element 3D (AE019): model import, materials, replication under comp lights and camera.
6. Sapphire (AE001): two-input transitions and an embedded Mocha tracker.
7. Stardust (AE021): a node graph with volumetric output through the comp camera.
8. GeoTracker (T-AE-107, long tail): mesh-based 3D solve inside the host.
9. Physic3D (T-AE-104, long tail): stateful cloth solve baked to document keyframes.
10. Klutz GPT / AE GPT (long tail): network LLM plus arbitrary document scripting.

## 12. What a reviewer should try to break first
1. **Cross-source order:** ranks 41–54 placed below every store row (§ Header).
2. **The Reddit counts:** re-run the 14 comment trees, check my exclusions (self-promotion, the three false positives), and see whether the two missing threads change any T2/T3 boundary (Continuum, Flex, Limber and MarkerMaestro sit on exactly 2 sources).
3. **Nanogram as "independent":** the series was pitched to Born Digital and carries Toolfarm Japan images. If it is judged sponsored, 15 T3 rows fall to T4 and 10 T2 rows lose a source. Three of them (AutoFill, Fast Bokeh Pro and Modulation) would drop to T3.
4. **Suite asymmetry:** Red Giant Complete is one row, while Sapphire, Continuum and Mocha Pro are separate rows despite Boris FX Suite.
5. **Flashback T1 validity:** sale-period top-10s are not a full-year ranking, and their basis is not stated.
