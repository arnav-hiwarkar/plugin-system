# D02 · Photoshop plugin targets: notes (checked 2026-12-15)

**Status: prioritised shortlist, not a ranking.** 60 of 100 slots lack evidence (T4). Tier counts: T1 1, T2 8, T3 31, T4 60.
Method: `plugins-home` commit 919f5175d62d `docs/system/plan/design/targets/README.md` and `PROMPTS.md` § D02. I read the inputs from that commit only.

## How evidence was gathered and its limits
- Tools: web search (about 20 queries) and 5 single-page fetches. Except for the one T1 forum page, every adoption source comes from a search-index excerpt. **I did not open those pages.** Each such row says so in `uncertain`. A reviewer has to open them before the list is accepted (README check 2).
- Adobe Exchange (`exchange.adobe.com`), Gumroad product pages and aescripts.com could not be read. Exchange and Gumroad returned JavaScript shells (HTTP 200, title only), and aescripts returned HTTP 403. So Exchange rating counts (Profileschool 96, Web Sharp Pro 92, TKActions V4 20) were seen only as search excerpts. They are recorded in `metric`, but they don't earn T1.
- Many practitioner excerpts had no visible date. An undated source never earns T2, which needs two sources inside 24 months. Rows like that stay at T3 even when two sources exist (Lumenzia, for example).

## Inclusion rules applied
1. The product runs inside Photoshop desktop: a filter or automation plug-in, a UXP or CEP panel, a script or action set, or an integration that Photoshop launches or drives. Standalone apps that only export to Photoshop are out.
2. The product must be sold or offered now. Discontinued and merged products are displaced (see below).
3. A suite counts once (Nik Collection, UltraSeps/QuikSeps). Products sold separately count separately even when a bundle exists (ON1 NoNoise/Resize/Portrait/Effects; Retouch4me plugins). Bundle membership is recorded and never raises a tier.
4. Fstoppers is treated as independent except for Infinite Tools, which it sells. Those rows stay at T4.
5. Affiliate roundups (KrishaWeb, PetaPixel "best plugins", Speckyboy, fixthephoto, Creative Bloq lists) are recorded and never raise a tier.
6. A host-vendor marketplace listing (Adobe Exchange) counts as T3 even when it was seen only by search. That holds for PC060, PC062, PC097, PC101 (which is also T2 on forum evidence), PC120, PC076 and T-PS-016.
7. Existing PC ids are reused, and new products get T-PS-001 to T-PS-016. The 16 new rows replaced 16 PC cases (see below).
8. T3 is ordered by comparable metric, then source count, then recency, then name. T4 is alphabetical, since it has no figure or source.

## Displaced candidates
- **PC cases dropped to make room** (they stay in the frozen sample):
  - PC029 LunarCell, PC030 India Ink, PC041 Harry's Filters, PC042 Plugin Galaxy and PC047 Fractalius: novelty filters, with no current-edition or practitioner evidence found.
  - PC033 AKVIS OilPaint, PC037 LightShop, PC039 Magnifier and PC040 Noise Buster: AKVIS kept to 5 of its products, keeping the ones that cover distinct families.
  - PC043 ColorWasher, PC045 LightMachine and PC046 ColorStyler: The Plugin Site kept to FocalBlade.
  - PC054 TK Lum Mask: same publisher and job as TK9.
  - PC065 Mixer Bars and PC069 Brusherator: small utilities with no evidence.
  - PC114 NBP ColourMapX: the only public page is a "why doesn't it work" support note.
- **DxO PureRAW** is the noise tool practitioners mention most often (DPReview and Fred Miranda), but it runs standalone or as a Lightroom plug-in, not inside Photoshop.
- **Discontinued or merged:** Topaz DeNoise AI and Sharpen AI (folded into Photo AI); Topaz Mask AI, Topaz Studio/Impression, Aurora HDR, PhotoKit Sharpener and Knoll Light Factory for Photoshop (all discontinued).
- **Not Photoshop-hosted:** Krea (a web canvas), Helicon Focus, Zerene Stacker and PTGui (standalone; focus stacking and panoramas have no hosted plug-in with evidence), DxO PhotoLab and Capture One.
- **Unconfirmed:** Evoto has no Photoshop plug-in found. Envato Elements and Iconscout had no Photoshop extension confirmed by search. Delicious Retouch and Magic Retouch Pro had only unreliable pages. Higgsfield Photoshop plugin and Stable.art had only vendor or GitHub pages, and lower priority than the existing PC098. Clipdrop's plug-in status is unknown after its sale. Fluid Mask 3 is not confirmed as sold. Zeplin and Avocode either dropped Photoshop or are defunct.

## Native-feature exclusions
- Generative Fill and Expand with partner models: Photoshop 2026 ships FLUX Kontext Pro and Gemini 2.5 Flash Image in Generative Fill, so standalone FLUX/Gemini panels are excluded. ComfyUI and A1111 bridges stay because they run local, user-chosen models.
- Object removal (Remove tool, Distraction Removal) and Sky Replacement are native, so generic cleanup and sky plug-ins are excluded. Luminar Neo stays for relight and other tools.
- Adobe Fonts and Match Font are native (WhatTheFont-style tools excluded). Kyle T. Webster brushes are native (brush packs excluded, and they are content, not plugins anyway).
- Static WebP open/save is native, so WebPShop is kept only for animated WebP. AVIF overlaps native support.
- Partial overlaps were kept and flagged in `uncertain`: Coloriage vs the Colorize neural filter, AKVIS Retoucher vs Content-Aware Fill, SmartMask and remove.bg vs Select Subject/Remove Background, PiXimperfect Compositing vs Harmonize, and Photomatix vs Merge to HDR Pro. Generative Upscale and Camera Raw Super Resolution/Denoise overlap the upscalers and denoisers. Whether Generative Upscale uses a Topaz partner model is unverified.

## Queries that returned nothing useful
- `reddit retouchers which Photoshop plugins do you actually use 2025`: roundups only, no Reddit threads.
- `luminosity masking panel comparison Lumenzia TK9 Raya Pro ARCPanel 2025`: mostly unrelated hardware reviews.
- `Delicious Retouch panel Ultimate Retouch Panel Magic Retouch Pro retoucher forum 2025`: spam mirrors.
- `Photoshop plugin for designers 2025 Envato Elements remove.bg Iconscout Stream Deck Photoshop plugin list`: nothing on Envato or Iconscout.
- `digital painters Photoshop Lazy Nezumi Coolorus MagicPicker reddit 2025 still use`: no practitioner threads.
- `Imagenomic Portraiture vs Retouch4me vs PortraitPro forum photographers 2025`: competitor blogs, no forums.
- The Evoto, Higgsfield and Krea parts of `Photoshop plugin 2025 Magnific upscaler OR Evoto OR Krea OR Higgsfield OR Flux …` returned nothing.

## Sources that failed to open
- `exchange.adobe.com/apps/browse/cc?…` (3 sort URLs) and `exchange.adobe.com/apps/cc/12468/luminosity-masking-panel`: JavaScript shell.
- `kritskiy.gumroad.com/l/PT2`, `stotskii.gumroad.com/l/renamy2` and `akmia51.gumroad.com/l/layerep`: JavaScript shell, title only.
- `aescripts.com/photoshop/?product_list_order=bestsellers`: HTTP 403. I did not try the site's other pages.
- Opened in full: the Creative Cloud Developer forum thread on Exchange ranking (the only T1 evidence).

## Ten rows I am least sure of
1. **PC066 Pantone Connect (T1).** The rank is reported by a forum poster, not read from Exchange, and "Most popular" may reflect forced installs.
2. **PC109 StarXTerminator (T2).** None of its three sources' dates is confirmed inside 24 months.
3. **PC101 Batch-Replace Smart Objects (T2).** The second thread's date is unconfirmed, and the publisher name is unknown.
4. **PC022 Retouch4me Dodge & Burn (T2).** The reviews cover the family, not this product.
5. **PC077 Exr-IO (T2).** Its two sources are forum threads on one topic, and it is Windows only.
6. **PC002 Topaz Gigapixel (T3).** The comparison may mean Topaz's app, not the Photoshop plugin.
7. **PC060 Profileschool (T3).** It was last updated in 2019, so it may not run on Photoshop 2026.
8. **PC027 Flood 2 (T3).** It may be a 32-bit or unmaintained build.
9. **T-PS-012 remove.bg (T4).** The plugin URL was not opened and the product overlaps a native feature.
10. **T-PS-016 RetouchLab (T3).** The Exchange listing was seen only in a search excerpt.

## Workflows that look hard for any sandboxed plugin system
1. Lazy Nezumi: hooks OS stylus and mouse input before the host sees it.
2. ComfyUI and Auto-SD bridges: they talk to a user-run local server and GPU outside the host, then write the result into a selection.
3. Canon PPL, Epson Print Layout and Mirage: they hand a 16-bit document to an external app and printer driver with ICC soft-proofing.
4. Magnific, remove.bg and TinyPNG: they upload pixels to a cloud account that spends credits, and must fail cleanly offline.
5. Exr-IO and ProEXR: they import dozens of 32-bit float channels as layers and pick Cryptomatte IDs into masks.
6. Batch-Replace, Layer Exporter and Cutterman: they walk folders, drive documents headlessly and write hundreds of files.
7. Fontself: it installs a font system-wide from drawn layers.
8. Loupedeck, Stream Deck, TourBox and Monogram: an external device drives live tool parameters at painting latency, including while a modal dialog is open.
9. AnimDessin2 and Animator's Toolbar: they restructure the host timeline and frames.
10. Nik, Luminar Neo and ON1 Effects: a modal editor in its own window takes the layer and returns a re-editable smart filter that must still render, or fail clearly, when the plugin is missing.
