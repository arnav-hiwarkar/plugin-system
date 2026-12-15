# D02 · After Effects ranked plugin targets: notes

Task P1, queue row D02. Product scout. Written 15 December 2026 against plugins-home f9e15667ebd7. Companion file: `ae.tsv` (100 rows, 18 columns, header as briefed).

**Label: ranked list with one source family.** All 100 rows are T1, but every T1 figure comes from one store (aescripts.com). Only ranks 1–36 have directly comparable positions. Ranks 37–100 have real, dated positions inside sorted sub-lists. Their order across sub-lists is my inference. No slot is filled with T4 evidence. Read "0 slots lacking evidence" together with "64 slots whose cross-list order is inferred".

## 1. Method actually used

### Inclusion rules
1. The product is third-party and runs inside After Effects as an effect plugin, ExtendScript script, CEP/UXP panel or app/service integration. The aescripts listing card must show the After Effects host icon.
2. It is obtainable: listed for sale or free download in the archived aescripts catalogue on 26 Apr 2026. Where the 25 Nov 2026 sale list or 8 Jun 2026 trending list also shows it, I note that in `rationale` as later evidence that it is still current.
3. One row per product. Bundles, asset packs (animated typefaces, backgrounds), subscription or edition variants (Lite/Pro/Free of the same product) and suites containing a product already counted are excluded.
4. Host-native features are excluded. So are discontinued or superseded products and products I could not identify.
5. The tier follows `targets/README.md`. Order within the list: tier, then comparable figure, then number of sources, then recency, then name.

### The T1 source and what it shows (observation)
- **Primary:** the aescripts.com After Effects category sorted by **Bestseller** (`product_list_order=aes_bestseller_weight`, limit 36). Wayback capture `20260426004335`: https://web.archive.org/web/20260426004335/https://aescripts.com/after-effects/?product_list_order=aes_bestseller_weight&product_list_limit=36 . It holds 36 products in order. The sort options on the page are Product Name, Date, Latest Release Date, Trending and Bestseller.
- **Sub-lists:** the same sort filtered by tag, from 37 tag pages archived in the same crawl on 26 Apr 2026 (timestamps 20260426004218–004346). 25 are topic tags (effect, animation, text-animation, machine-learning, distortion, time, …). 12 are author tags.
- **Consistency check (observation):** in all 37 sub-lists, every product that also appears in the unfiltered top 36 keeps the unfiltered order (0 violations). The sub-lists are therefore filtered views of one global ordering.
- **Recency corroboration:** the aescripts sale page sorted by Bestseller, captured 25 Nov 2026 (https://web.archive.org/web/20261125082924/https://aescripts.com/sale?product_list_order=aes_bestseller_weight). It lists Deep Glow 2, Flow, Motion Tools Pro, Tracery 2, AE Glass, Cosmic, RXXR, Universal Audio 2, BlaceFX, SubMachine, Grid Builder and Pixel Sorter 4. Also aescripts Trending, captured 8 Jun 2026 (https://web.archive.org/web/20260608075346/https://aescripts.com/trending). It lists Deep Glow 2, FXAA, Flow, RXXR, CenterLine, CorridorKey, MB Liquid Glass, GEOlayers 3, GPUDog, Grid Builder, Quick Chromatic Aberration 3 and MoTi.

### Ranks 37–100 (inference, clearly marked)
A product outside the unfiltered top 36 has only sub-list positions, and those positions are not comparable across tags. An earlier attempt at a lower-bound merge was distorted by tiny author lists: being first in a 4-item author list does not mean global rank 37. I discarded it. I used this rule instead:
- Use **topic tags only**.
- For each topic list, number the products that are not in the top 36 and not excluded (1st, 2nd, …).
- A product's level is its best such number across topics.
- Rank by level, then by the number of topic lists containing it, then by name.

In effect this is a round-robin of each topic's best-selling non-top-36 product. It is transparent and it spreads the list across families. It is **not** a figure the source shows. Small topic lists add noise: `youtube-360` has 1 item and promotes Mantra V2, and `dynamic-link` has 2 items and promotes Drive. Ranks 95–100 are level-4 ties broken by name.

### Caveats on the T1 figure
- aescripts does not publish its bestseller weighting or window. Free and name-your-price products appear high (EaseCopy at $15 is #1, and 15 of the top 36 list a $0 price). This suggests free checkouts are counted. A position measures checkouts in an undisclosed window, not active use.
- **Store coverage bias:** Maxon/Red Giant, Boris FX, Video Copilot, RE:Vision, Neat Video, Digital Anarchy, FilmConvert, Battle Axe and Mt. Mograph products do not appear in any captured aescripts list. Under the tier rule a T1 store position outranks T2/T3 practitioner evidence. As a result, every major-vendor product is displaced from the 100. See §3. This follows the brief's method literally. The lead may prefer a per-source quota. Most displaced vendor products remain in the frozen 300-case sample (AE001–AE100), so they are not lost.
- I could not open aescripts.com live on 15 Dec 2026. It returned HTTP 403 (Cloudflare bot check), also through a reader proxy. So the cited behaviour URLs are the canonical product pages, and the behaviour text comes from the archived listing cards (author, host icons, price and short description), as read on 15 Dec 2026.

## 2. Column notes
- `basic` holds **the one-line artist action**, which is also the basic workflow. `advanced` and `edge` start with an existing case ID where one fits (for example `AE038 ·`), else `new ·`.
- `type`: plugin / script / panel / integration. Where packaging is inferred from the listing text, `uncertain` says so.
- `host_edition` records the listing's host icons. I did not verify minimum AE versions; reading them needs the live product pages.
- `coverage_priority` = high when the product needs multi-input composition, temporal frames, 3D scene data, custom UI/tools, tracking/analysis, GPU simulation, file import/export or document scripting. Medium = GPU or on-canvas controls on one input, or reads own-layer metadata. Low = stateless single-input filter or generator. The result is 87 high, 9 medium and 4 low, because most top sellers are scripts that edit the document.
- **Discrepancy with `targets/README.md`:** that file also lists `route` and `phase` columns. The brief's exact header omits them, so I left them out. They are for the design lead to fill.

## 3. Exclusions and displaced candidates

### Excluded (not counted at all)
| Candidate | Reason | Source |
|---|---|---|
| Fractal Noise Browser + Colorama Browser Bundle; Color Shift + Presets Bundle; Depth Mosh Bundle; Glitch Bundle; Monkey Suite Bundle; Pencil Park Bundle; RealFX Bundle Kit; YaroFlasher Super Bundle; Ebberts + Zucker Variety Pack; ft-UVPass Bundle; Mettle Super Suite | Bundle or suite duplicating products counted on their own (ft-UVPass Bundle is the only way ft-UVPass is sold, so if it is wanted later count it as one product. It fell below the cut.) | aescripts sub-lists, 26 Apr 2026 |
| Meshed, Colloid, Wandeln, Radnika, Enigma, Vicente, Radiate, Explodots (Animated Typeface); Backgrounds 2 | Asset or preset packs, not a plugin, script, panel or integration | aescripts design list |
| AEVIEWER 2 Pro, AI Relight Pro, Squash & Stretch Pro V2, Depth Scanner Lite, Font Previewer Lite, Graph Master 3, Templater Pro/Bot subscription variants, Templater Rig | Edition of a product counted once | aescripts sub-lists |
| Mocha AE | Ships with After Effects (host-bundled); Mocha Pro is the third-party product | Boris FX / Adobe |
| Cinema 4D Lite / Cineware | Ships with After Effects | RedShark, 18 Jul 2024 |
| MC122 Substance 3D materials in After Effects (additions.tsv) | Host-native Adobe feature, not a third-party plugin | additions.tsv source (helpx) |
| Red Giant Keying Suite, Red Giant Effects Suite | Discontinued, replaced by VFX Suite | search excerpt of CineD / PVC review of VFX Suite |
| Motion 4 (Mt. Mograph) | Superseded by Motion Studio (AE076) | SoM, 6 Feb 2026 lists Motion Studio |
| Camera Crew | Named once (Adobe community, 6 Jan 2026), but I could not verify the publisher or product page | thread below |
| Red Giant VFX components King Pin Tracker, Spot Clone Tracker, Lens Distortion Matcher, Primatte, Supercomp, Optical Glow (AE006–AE010, AE030) | Duplicates inside one suite. Count Red Giant VFX Suite once | CineD/PVC excerpts |
| Trapcode Form, 3D Stroke (AE017, AE018) | Inside Trapcode Suite. Count once | SoM 2026 names Trapcode Suite |
| Magic Bullet Colorista (AE033) | Inside Magic Bullet Suite with Looks (AE032). Count once | — |

### Displaced (eligible, but below the 100 T1 rows under the tier rule)
Practitioner sources found inside the 24-month window (on or after 15 Dec 2024) are listed in §4.

| Product (case ID) | Best tier found | Evidence | Coverage priority |
|---|---|---|---|
| Video Copilot Saber (AE028) | **T2** | SoM 6 Feb 2026; Adobe community 6 Jan 2026 (two posters) | high: multi-input (mask/text paths) |
| Duik Angela/Bassel (AE053) | **T2** | SoM 2026 ("DUIK Bassel"); Adobe community 6 Jan 2026 | high: rigging, document scripting |
| Video Copilot FX Console (AE079) | **T2 (weak)** | Adobe community 6 Jan 2026; r/AfterEffects 21 Dec 2024 thread (search-engine excerpt only, page not readable) | high: custom UI |
| Trapcode Suite (AE016 Particular as representative) | T3 | SoM 2026; RedShark 18 Jul 2024 (outside window); Adobe community 2019 (outside window) | high: 3D scene, GPU sim |
| Element 3D (AE019) | T3 | SoM 2026; RedShark 2024 (outside window) | high: 3D import, scene data |
| Optical Flares (AE026) | T3 | SoM 2026; RedShark 2024 (outside window) | high: comp lights |
| Overlord (AE088) | T3 | SoM 2026; RedShark 2024 (outside window) | high: cross-app link |
| Rubberhose (AE054) | T3 | SoM 2026; RedShark 2024 (outside window) | high: document scripting |
| Motion Studio (AE076), Animation Composer (AE084), Motion Bro (AE085), AEJuice Pack Manager (AE086), MoBar (AE078) | T3 | SoM 2026 only | high: custom UI; network content for 84–86 |
| Video Copilot Orb (AE024) | T3 | Adobe community 6 Jan 2026 | high: 3D scene |
| Neat Video (AE037) | T3 | PVC, Chris Zwar, 7 Apr 2025 ("my own preference") | high: temporal |
| Boris FX Sapphire (AE001) | T3 | Adobe community threads 3 Jul 2025 and 6 Jan 2026. Both are askers wanting it, which shows demand, not use | high: multi-input transitions |
| RE:Vision Twixtor (AE038) | T3 | Adobe community 3 Jul 2025 (asker) | high: temporal |
| Plexus 3 (AE020), Stardust (AE021), Newton 4 (AE025), AutoFill (AE050), loopFlow (AE051), Templater (AE097), TextDelay (AE072), Digit Fiddler (AE073), Mask Prompter 3, ScaleUp (AE045), Goodbye Greenscreen 2 (AE013), FreeForm Pro (AE022), Nebulosity (AE023), Bendio (AE052), Subtitle Pro (AE075), Pins & Boxes (AE069), Font Manager (AE071), Workflower (AE068), Automation Blocks (AE083), KBar3 (AE080), Lockdown (AE011, listed as "Lockdown 3" on aescripts) | T1 sub-list, level ≥4 (below the cut). Plexus, Stardust and Newton are also named in SoM 2026 | aescripts tag lists, 26 Apr 2026 | mostly high |
| Mocha Pro (AE004), Continuum (AE002), Universe (AE003), Silhouette (AE005), Red Giant VFX Suite, Real Lens Flares (AE027), Magic Bullet Suite (AE032), FilmConvert Nitrate (AE034), Beauty Box (AE035), Flicker Free (AE036), RSMB (AE039), RE:Flex/DE:Noise/FieldsKit/SmoothKit/REZup (AE040–AE044), Lenscare (AE031), Twitch (AE047), Heat Distortion (AE048), Influx (AE092), AfterCodecs (AE095), BG Renderer MAX (AE098), Wander (AE089), Boombox (AE090), Maxon Studio (AE087) | T4 or no in-window independent source found | Vendor pages or affiliate roundups only (Maxon "best AE plugins 2026", Spotlight FX, Plainly, Vagon, Creative Bloq 2023) | Mocha, Silhouette, RSMB, Twixtor, RE:Flex, Influx, AfterCodecs and BG Renderer are high |

**Most demanding displaced products to keep in design scope:** Mocha Pro (planar tracking job plus remove-from-distant-frames), Twixtor/RSMB (optical-flow over many frames), Element 3D (3D model import, materials, comp camera), Trapcode Particular (GPU particles in comp camera space with layer emitters), Sapphire (two-input transitions and keyed composites).

## 4. Sources and independence
| ID | Source | Date | Kind | Independence judgement |
|---|---|---|---|---|
| S1 | aescripts AE Bestseller sort, unfiltered (Wayback) | 26 Apr 2026 | T1 marketplace list | Reseller and also publisher of some items (aescripts batchframe). It is a single source |
| S1t | 37 aescripts tag-filtered Bestseller lists (Wayback) | 26 Apr 2026 | T1 sub-lists | Same source as S1, not independent of it |
| S2 | aescripts sale Bestseller list (Wayback) | 25 Nov 2026 | T1 subset (sale items only) | Same source. Used only for recency |
| S3 | aescripts Trending (Wayback) | 8 Jun 2026 | sorted list, popularity weight | Same source. Used only for recency |
| P1 | School of Motion, "The Best After Effects Plugins and Effect Packs You NEED in 2026", R. Cassis. https://www.schoolofmotion.com/blog/best-after-effects-plugins-and-effect-packs-you-need-in-2026 | published 6 Feb 2026, modified 8 Jul 2026 | training-provider article | Counted as independent practitioner source: outbound links had no affiliate parameters (checked in HTML). SoM sells courses, not these plugins. Residual doubt: undisclosed partnerships are possible |
| P2 | Adobe Community, "Free plugins for Adobe After effects". https://community.adobe.com/t5/after-effects-discussions/free-plugins-for-adobe-after-effects/m-p/15654250 | 6 Jan 2026 | community thread | Two independent posters, counted as one source |
| P3 | ProVideo Coalition, Chris Zwar, "After Effects: Simple noise workflow for VFX". https://www.provideocoalition.com/after-effects-simple-noise-workflow-for-vfx/ | 7 Apr 2025 | practitioner article | Independent. Names Neat Video as his preference |
| P4 | Adobe Community, "After Effect Plug-ins" (Twixtor and Sapphire question). https://community.adobe.com/questions-529/after-effect-plug-ins-60224 | 3 Jul 2025 | community thread | Independent, but an asker, not a user: demand evidence |
| P5 | r/AfterEffects "What plugins do you wish you'd installed from day 1" (post id 1hjfoas) | 21 Dec 2024 | community thread | **Not read.** Reddit and old.reddit served a login/verification gate and mirrors failed. Only a search-engine summary was seen (FX Console as top answer). Low confidence |
| O1 | RedShark News, "Using plugins to supercharge your After Effects workflow" | 18 Jul 2024 | editorial | Outside the 24-month window. Recorded but not counted |
| V | Maxon "best after effects plugins 2026", Spotlight FX blog, Plainly blog, Vagon blog, Creative Bloq (modified 2023), Toolfarm "Top 5 under $99" | various | vendor or affiliate | T4 only. Never raised a tier |

## 5. Unanswered queries and access failures
Queries that returned nothing usable (exact text):
- `aescripts best selling After Effects plugins 2026` → roundups only, no ranking (led me to find the archived sort key)
- `toolfarm best sellers After Effects plug-ins` → no live list. toolfarm.com returned 403. No archived bestseller page in the Wayback CDX
- `Adobe Exchange After Effects most popular plugins installs` → no public install counts found
- `reddit r/AfterEffects must have plugins 2025` → threads exist, but none was readable
- `"What plugins do you wish you'd installed from day 1" AfterEffects` → not indexed directly
- `community.adobe.com after-effects-discussions plugins recommend Twixtor Neat Video Mocha 2025` → only the 3 Jul 2025 asker thread
- `provideocoalition After Effects plug-ins 2025 2026 review roundup Sapphire Continuum Mocha Trapcode` → only 2012–2021 articles
- `Corridor Crew After Effects plugins they use Deep Glow Twixtor Mocha CorridorKey 2026` → nothing on their toolchain
- `"Mocha Pro" OR "Sapphire" After Effects VFX artist workflow 2025 blog independent` → vendor pages only
- `aescripts best sellers 2025 year in review most popular products` → nothing
- `After Effects 2025 thread Twixtor slow motion edit plugin users recommend RSMB Sapphire S_Shake` → only threads from 2011–2019
- `"After Effects" Neat Video Twixtor "ReelSmart Motion Blur" workflow 2025 tutorial` → vendor tutorials only

Reader failures (not removed pages): aescripts.com live (403, also via a proxy reader), toolfarm.com (403), helpx.adobe.com plug-ins page (403), g2.com discussion (403), reddit and old.reddit (verification gate), two reddit mirrors (410 / no connection). Wayback CDX was intermittently 504 or offline. Retries succeeded.

## 6. Workflow families
**Covered by the 100:** keyframe easing and timing (EaseCopy, Flow, Ease and Wizz, Real Ease, Rift); text animation and kinetic type (TextEvo, MonkeyWords, TypeMonkey, DecomposeText, TextBox, TextBorder, Boxer); captions and transcription (Captioneer, AutoCaption); layout and alignment (Flex, Grid Composer, Align3D, RepositionAnchorPoint); comp/project restructuring (True Comp Duplicator, Un-PreCompose, Smart Precomposer, Comp Setter, pt_CropPrecomps, Auto Crop); character rigging and lip-sync (Joysticks 'n Sliders, Animography Controller, SF Caddy, Auto Lip-Sync, Squash & Stretch); glow and light (Deep Glow, Shadow Studio, Normal Mapper, AI Relight); lens and colour artefacts (chromatic aberration ×2, FXAA, UnMult); distortion and glitch (Displacer Pro, Pixel Sorter, Signal, Zaebects Fryer); temporal effects (Slitscan, Datamosh 2, Motion Mosh, Dropletee); particles (Furikake, Dust Transition); pseudo-3D rendering (Aurum, Bevelizer, Fractal Volume, pt_Multiplane, Camera 3D Toolkit); procedural generators and preset browsers (freeGradient, YY_Ramp+, FX Gradient, noise/gradient browsers, Repeater, mCloner); learned keying and analysis (CorridorKey, Depth Scanner 2, AI Relight); tracking data (Tracery, MochaImport+, TrackerViz, MaskTracker+); maps (GEOlayers); data graphics (Graph Master, FX MagiCoin, Cyclops); web/app export (Bodymovin, LottieFiles, GifGun); asset and project hygiene (AEVIEWER, Root, Smart PSD to PNG, renamer, spell checker, ExpressionUniversalizer); AI assistants and agents (Klutz GPT, AE GPT, Linkup Pro, QuickScript); cross-app links (Paint Link, PathLink); 360/AR (Mantra); UI-demo cursors (CursorKit, Hover); custom tool panels (Motion Tools Pro, Coco Color Wheel).

**Families the frozen 100-row AE sample (AE001–AE100) missed** (the sample has no case for these):
1. **LLM chat and agent tools that write and run scripts against the open project** (Klutz GPT, AE GPT, Linkup Pro, plus QuickScript as a snippet runner). These need network access and arbitrary document scripting. The sample has visual automation (AE082, AE083) but no generated-code execution.
2. **Speech analysis: transcription to captions and audio-driven lip-sync** (Captioneer, AutoCaption, Auto Lip-Sync). The sample only imports or edits existing subtitles (AE074, AE075).
3. **Motion-vector datamosh and frame-feedback accumulation** (Datamosh 2, Motion Mosh, Dropletee, Slitscan). The sample's glitch cases (AE047, AE049) are per-frame.
4. **Frame-by-frame painting through a live link to a raster editor** (Paint Link). The sample's AE088 pushes vector layers only.
5. **Project packaging and portability** (Root gathering media, ExpressionUniversalizer rewriting expressions for other locales, Smart PSD to PNG with reversible relinks).
6. Smaller additions: 360/AR stylization (Mantra V2), behind-the-scenes overlay renders (Cyclops), learned relighting (AI Relight), Gaussian-splat import (just below the cut).

## 7. Slots lacking evidence
- T4 slots: **0**. T3: 0. T2: 0. T1: 100 (36 directly comparable plus 64 with inferred cross-list order).
- The weak points are the single-source dependency, the undisclosed sort weighting, possible counting of free checkouts, and the April 2026 capture date. Availability after that date was re-confirmed only for the products in the 25 Nov 2026 sale list or the 8 Jun 2026 trending list.

## 8. Residual doubts
- A newer bestseller capture after April 2026 was not found. Order may have shifted by December 2026.
- Packaging (script vs panel vs native plugin) is inferred for about 10 rows, which are marked.
- Captioneer, AutoCaption and AE Spell Checker may call online services. I did not verify this.
- Style Bandit's listing text is only a price line, so its behaviour is inferred.
