# RT1 · Challenge of the target lists

> **Integrator note (Fable, 15 December 2026).** Task RT1, returned by 08:12 UTC. Independent challenge of the three
> target lists. After Effects ranks 84 to 98 drop to the weakest tier; 40 Premiere rows rested on a company directory.
> Third passes for Premiere and Photoshop are in [targets/pass3](targets/pass3/pr-notes.md). **Delivered, not
> accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task RT1 · Opus Medium independent challenge; public pages read on 15 December 2026; nothing run.
Inputs: the second-pass lists `ae.tsv`, `ps.tsv`, `pr.tsv`, their long tails, `ae-store.tsv`, the three notes files
and `targets/README.md`, read in the working tree. Every web claim below is marked **read** (the page itself was
opened by a single-page fetch) or **excerpt** (seen only in a search result). Pages that failed are marked
**not opened**. Behaviour descriptions are in my own words.

## 0. Findings that cut across the lists

1. **The Nanogram tier list is labelled "PR".** Read: the CGWorld article (27 Nov 2026) shows "PR" beside its date,
   says the series was pitched to the publisher, credits Toolfarm for images and links every product to a Toolfarm
   sales page. Under the README rule (affiliate or vendor marketing = T4), AE ranks 84–98 (15 rows) fall to T4, and
   ten T2 rows that count it as a source (ranks 58, 62–65, 67, 68, 74–76) lose one source. The AE notes (§12.3)
   said that if the article was judged sponsored, these rows would drop. It is labelled, so they drop.
   AE tiers become about 54 / 26 / 4 / 16 (T1/T2/T3/T4), not 54 / 29 / 17 / 0.
2. **A T1 sales figure says nothing about the current host.** README T2 needs "an active product page for the stated
   host and edition". T1 does not. So Photoshop T1 rows built on cumulative sales from 2016 to 2020 stand above
   maintained products (§2, PS ranks 3 and 4). Proposed rule: a T1 row must also pass the T2 currency test, or it
   moves to the long tail as a legacy case.
3. **The Adobe Video Partner directory lists companies, not products.** Read: entries are partner companies with a
   tagline and a partner page. Filters are by category and by Adobe app. No product names, ranking, install counts
   or dates were shown in the part read. Insta360's entry says only "Think Bold." So the 40 Premiere T3 rows that
   rest on it are company-level evidence, used for 8 FxFactory rows, 5 Knights rows, 4 Autokroma rows and so on.
   Proposed rule: one T3 slot per company. Its other products need their own source or go to T4.
4. **Whole categories are thin or empty in all three lists:** render farms and headless rendering, live video output,
   third-party audio plug-in standards, review and approval, hardware surfaces in After Effects, colour LUT
   tools, camera RAW import in After Effects, and game-pipeline exporters in Photoshop (§1).

## 1. Missing products

Checked against the ranked list and the long tail with a case-insensitive name search. Each one is on neither.
"Forces" names the capability that no listed row forces, or forces only in the long tail.

### 1a. After Effects (9)

| # | Product | Public source (kind) | Forces |
|---|---|---|---|
| 1 | AWS Deadline Cloud submitter for After Effects | docs.aws.amazon.com/deadline-cloud/latest/userguide/adobe-after-effects.html and aws-deadline.github.io/after-effects (excerpt; vendor docs, Feb 2025 service-managed fleet support) | Farm submission. A Script UI panel packages the project as a job. Workers render headless, so every plugin used must be present, licensed and runnable without UI on a remote worker. RenderGarden (long tail) is local-network only |
| 2 | NDI for After Effects (NDI Tools) | docs.ndi.video/tools/plugins/ndi-for-after-effects (excerpt; vendor docs, free in NDI Tools) | Live output of the preview to a network video stream through the host's preview-output device. This is an output-device plugin class, and it needs network |
| 3 | Voukoder Pro, After Effects connector | voukoder.org (read: lists After Effects CC, Premiere CC, Resolve, VEGAS connectors; paid 69 EUR or 6 EUR a month) | A third-party exporter in the render queue's output module, using hardware encoders. AE has only AfterCodecs, and only in the long tail |
| 4 | Autokroma BRAW Studio (After Effects build) | autokroma.com/BRAW_Studio (read: AE 16.1 to 26 plus 2027 beta) | A camera RAW importer in AE with per-clip decode settings and sidecars. The AE lists have no RAW importer. The PR row does not cover AE |
| 5 | AEUX (Figma and Sketch to AE) | github.com/google/AEUX and the Figma forum (excerpt; free, AE CC2019+) | Inbound connection from another application into an open project. The AE panel rebuilds layers sent from Figma. Overlord covers Illustrator only |
| 6 | SideshowFX After Effects FX Profiles (Stream Deck) | marketplace.elgato.com After Effects FX Profiles listing (excerpt; about 1,400 effect buttons, uses FX Console) | A hardware control surface. The AE lists have no hardware row at all, while PS and PR have several |
| 7 | Ziflow plugin for Premiere Pro and After Effects | ziflow.com blog "introducing the Ziflow plugin for Adobe Premiere Pro and After Effects" (excerpt) | A review round trip: upload a render version and bring reviewer comments back to time positions. AE has no review or delivery row |
| 8 | nexrender (open source) | github.com/inlife/nexrender (excerpt) | Data-driven headless rendering through aerender, with asset swapping. Templater and Plainly are long tail only. Plugins must behave the same with no UI |
| 9 | Look Designer 2 (Colourlab) for AE and Premiere | colourlab.ai/look-designer-5 and cined.com launch note (excerpt; macOS only) | Film-emulation and LUT authoring with exposure zones. AE has no colour or LUT tool outside Red Giant Complete |

Most important: **1 Deadline**, **2 NDI**, **3 Voukoder**. They add a farm, a live output and an exporter, and none
of these has a ranked AE row. Rejected after a check: KeenTools FaceTracker (excerpt: there is no AE version, only
GeoTracker, which is already in the long tail) and Automatic Duck Pro Import AE (excerpt: built into AE since CS6).

### 1b. Photoshop (6)

| # | Product | Public source (kind) | Forces |
|---|---|---|---|
| 1 | Logitech MX Creative Console Photoshop plugin | marketplace.logi.com/plugin/Photoshop/en and support.logi.com Adobe plugins article (excerpt; 174 actions) | A dial and keypad surface with two-way state (brush size, layer adjustments). This contradicts ps-notes, which says no Logi Photoshop plugin was found |
| 2 | Ziflow for Photoshop (also PageProof) | help.ziflow.com Adobe plugin article and exchange.adobe.com/apps/cc/103692 (excerpt; v2.0.2, Jan 2025) | Proofing: upload a version, read reviewer comments in a panel, and sign in to an account. PS has no review row |
| 3 | 3D LUT Creator | fstoppers.com review and 3dlutcreator.com (excerpt) | A round trip to a standalone grading app that returns a LUT as a masked adjustment layer. PS lists have no LUT tool |
| 4 | PhotoshopToSpine (Esoteric Software) | esotericsoftware.com forum threads and the spine-scripts repository (excerpt) | Export of a layer tree to a third-party skeleton JSON plus per-layer PNGs, driven by tags in layer names. This is a game-pipeline exporter |
| 5 | AVIF format plug-in (0xC0000054) | the avif-format repository (excerpt; 8/10/12-bit, Windows only) | A file-format reader and writer for high bit depth with HDR metadata. Note: JPEG XL export is native from 26.8 and AVIF export was in beta (excerpt), so check before adding |
| 6 | Intel Texture Works (DDS) | intel.com developer article (excerpt) | DDS with cube maps and BC7 without a CUDA GPU. NVIDIA's exporter (rank 87) needs CUDA and Windows, so one row hides a hardware lock-in |

Most important: **1 Logi**, **2 Ziflow**, **4 Spine**. Rejected after a check: FITS Liberator (excerpt: standalone
since v3, no longer a Photoshop plugin) and Eagle (excerpt: its "Open in PS" is an Eagle-side plugin, not a
Photoshop one).

### 1c. Premiere Pro (7)

| # | Product | Public source (kind) | Forces |
|---|---|---|---|
| 1 | VST3 and Audio Unit effects (FabFilter, Waves and others) | helpx.adobe.com Premiere "Third-party plug-ins and tools" and Media Encoder "Managing third-party audio plug-ins" (excerpt) | Hosting an existing audio plug-in standard, with scanning, per-track and per-clip insertion and rendering in the encoder. Only the long-tail Clear row mentions VST3. The design must host it or exclude it on purpose |
| 2 | NDI for Premiere Pro | docs.ndi.video/tools/plugins/ndi-for-premiere-pro (excerpt) | Live playback output to a network stream (the same class as AE 1a-2) |
| 3 | Canon EOS VR Plugin for Premiere Pro | canon.jp EOS VR Plugin 1.11.0 download pages and canon.com.au (excerpt) | VR180 dual-fisheye to equirectangular conversion. Clips over 2 minutes need a Canon ID subscription. DPX and ProRes export are paid |
| 4 | Colourlab Ai (Premiere extension) | help.colourlab.ai Premiere connection workflow (excerpt); Adobe Community 2025 crash report | Sends the timeline to an external grading app and brings grades back non-destructively. The panel must stay open while it works |
| 5 | Soundly panel | getsoundly.com news "built to work with Adobe Premiere" (excerpt) | An SFX library that places sounds on the timeline in sync with markers, and finds similar sounds from a cloud and local library |
| 6 | CatDV panel (Quantum) | catdv-docs.services.quantum.com Send to Premiere and the CatDV Adobe integration PDF (excerpt) | MAM search with metadata written back from the panel, and licensing tied to a desktop seat. Partly covered by iconik |
| 7 | Look Designer 2 | as AE 1a-9 | Film emulation, colour authoring |

Most important: **1 VST3/AU**, **3 Canon EOS VR**, **2 NDI**.

## 2. Tier challenges (12 rows)

| Band | Row | Pages | Current for stated host? | Evidence vs tier | Result |
|---|---|---|---|---|---|
| top 20 | AE 2 CorridorKey (T1) | aescripts page 403 (**not opened**); archive refused; site search found no aescripts page (excerpt) | Unknown. Excerpts tie the product to Corridor Digital (a paid one-time licence), with MIT-licensed ports by others. The row's "Baskl.ai, free" publisher is unconfirmed | The T1 rests on an archive capture I could not open | **evidence not found** |
| top 20 | PS 3 Ultimate Retouch Panel (T1) | Creative Market (read) | No. The page lists CS6 to CC2025. Two 2025 reviews report failure on PS 2025 and later. It ships as ZXP | The figure is real (5,884 sales; 3.9 from 42), but cumulative since 2016 | **lower** (legacy CEP case, long tail) |
| top 20 | PS 4 Magic Retouch Pro (T1) | GraphicRiver (read) | No. Last update 5 Nov 2020; latest changelog item is "support for CC 2021"; English Photoshop only; a question about PS 25 has gone unanswered | 3,424 sales, cumulative | **lower** |
| top 20 | PR 1 replayer Seamless Transitions (T1) | Videohive (read) | Premiere CC 2020+; updated 17 Jun 2025 | The figure is confirmed (28,029 sales), but the "plugin" is unnamed and the page does not show it is an extension rather than a preset installer | **lower** until the plugin is identified |
| middle | AE 64 Element 3D (T2) | videocopilot product page (read: nav only, "V2.2"); CGWorld (read: tier C, PR-labelled) | Sold. No version date seen | Without Nanogram: 2 Reddit threads plus a School of Motion roundup. That only just meets T2 | **holds** (weakly; recheck the roundup) |
| middle | PS 46 Auto-Photoshop-StableDiffusion-Plugin (T3) | Repo not opened under the rules; aggregator excerpt: last commit about 1 year ago, "inactive" | Doubtful | One 2023 thread, older than 24 months | **lower** (T4 or long tail) |
| middle | PR 47 Insta360 Reframe (T3) | Insta360 manual (read: navigation only); partner directory (read: company entry "Think Bold.", no product) | Not shown | The company listing does not name the plugin | **evidence not found** |
| middle | PR 56 Magic Bullet Suite (T3) | Maxon help, Looks tool chain (read: no host list); partner directory (Maxon and Red Giant per summary only) | Not shown on the pages read | Company-level only | **holds** at T3 (product evidence owed) |
| bottom 20 | AE 100 Orb (T3) | videocopilot blog (read: 19 Sep 2018, v1.0.2); products page (read: Orb absent) | No sign of maintenance after the Catalina fix; not a current product | One 2026 forum mention | **lower** (long tail, legacy 3D case) |
| bottom 20 | PS 87 NVIDIA Texture Tools Exporter (T4) | developer.nvidia.com (read) | 2024.1, "Photoshop CC", Windows 10/11, needs a CUDA GPU | Vendor page only | **holds** |
| bottom 20 | PR 72 ReelSmart Motion Blur (T4) | revisionfx RSMB Premiere page (read) | Yes. v7.0.0, updated 25 Sep 2026, Premiere 2022–26 | The partner listing exists. "Vendor product page only" misstates the evidence; T4 is an artefact of the 40-slot cap | **raise** (find one practitioner source; the AE list ranks it T1) |
| bottom 20 | PR 98 Voukoder Pro (T4) | voukoder.org (read) | Yes (Pro 2026; Windows; macOS beta). Media Encoder is not listed as a connector | Vendor only | **holds** (and the AE connector belongs in the AE list) |

Counts: holds 4, raise 1, lower 5, evidence not found 2. The cross-list effects in §0 (15 AE rows to T4, company-level
Premiere T3) matter more than any single row.

## 3. Behaviour challenges (6 rows)

Each item compares the row's basic, advanced and edge behaviours with the vendor's description, and lists what the
row leaves out that a plugin system would have to support.

**AE 78 Mocha Pro** (borisfx.com/products/mocha-pro, read; about half the page verbatim, the rest a summary).
The row says: planar track and patch, Mask ML matte back in the comp, a stall while the matte is applied.
The vendor describes version 2026.5, a standalone app (macOS, Windows, RHEL), nine hosts, PowerMesh export to
USD/Alembic/FBX, multi-layer EXR matte export, track data to Nuke or Fusion, a 3D camera solve and 360/VR. The ML
modules need an NVIDIA GPU of compute capability 6.0+ or Apple silicon, and fall back to the CPU with slow results.
16 GB RAM minimum. A floating licence is offered (summary only).
Omitted: **a standalone app sharing the plugin's own project file** (round trip), **3D and track-data file
export**, **ML GPU capability probing with CPU fallback**, **a floating-licence client**, and a **360 mode**.

**AE 44 ReelSmart Motion Blur** (revisionfx RSMB Premiere page, read; it says the feature list matches the AE one).
The row covers per-pixel motion, supplied vectors and blur across a cut. Not covered: matte-based object separation,
tracking points as guidance, multi-GPU use only when all GPUs are identical, interactive floating licences through
the vendor's **licence server**, and **render-only licences valid only alongside a full licence**. Omitted: the
licence server and farm licensing, and GPU selection.

**PS 8 Topaz Photo** (topazlabs.com/topaz-photo, read; first part verbatim).
The row covers denoise and sharpen, masked recovery on a smart-object copy, model download and VRAM failure. The
vendor offers **local or cloud rendering** (unlimited cloud on paid plans), the same plugin in Lightroom Classic and
Affinity, a 512 MP plugin image limit, Personal and Pro subscriptions that split commercial use, and a standalone app.
Omitted: **cloud processing that uploads the user's pixels** (this conflicts with "plugins get no network" and needs
a policy), the **image-size cap**, **subscription and seat checks**, and **one model store shared across hosts**.

**PS 29 Pantone Connect** (helpx Pantone colour books page **not opened**, 403; excerpt of the same page, plus
AppleInsider excerpt).
The row covers sign-in, adding swatches, converting fills, and lapse or offline. Per the excerpts, Adobe removed the
bundled Pantone books from August 2022 to October 2023, and older files open with the removed colours **filled black**
until the plugin supplies them. Omitted: **a colour-book provider that the host asks when a document opens**, so that
spot and swatch references in existing files can be resolved. The listed "add swatch" behaviour does not force it.

**PR 12 iZotope RX** (izotope.com 429, **not opened**; excerpt of the iZotope RX Connect FAQ and support article).
The row's edge already names a round trip to the standalone editor. The vendor says Premiere uses RX as an **external
editor**: reveal the clip's file, edit it in RX, and Premiere picks up the changed file. RX Connect is not offered
for Premiere. A 2015 note (excerpt) describes RX Loudness Control **inside the export step**.
Omitted: **an external-editor hand-off that versions and relinks the clip's media**, and **audio processing at the
export stage**.

**PR 9 Autokroma BRAW Studio** (autokroma.com/BRAW_Studio, read).
The row covers import, ISO and white-balance changes with proxy regeneration, and sidecar divergence. The vendor
says the plugin runs in **Premiere, Media Encoder, After Effects and Audition**, and that the importer and Source
Settings are free while further layer settings need Premium. A 2019 forum excerpt says unlicensed use adds a red
cross to the image. Settings go to a sidecar that "applies in any NLE". It is built on the Blackmagic SDK. A licence
covers one user on two computers, not at the same time. Settings can be copied to many clips at once.
Omitted: **the same plugin loaded in an encoder process with no UI**, **a watermark when the premium part is
unlicensed**, **seat activation with transfer**, and **a vendor native SDK inside the plugin** (only native
plugins can carry this).

Material omissions overall: licence servers, seats and render licences (4 of 6); a standalone or external app round
trip (3 of 6); out-of-host or headless processes (2); cloud processing (1); a document-open content provider (1);
interchange file export (1).

## 4. Duplicates and bundles

**Possible duplicates**

| Rows | Problem |
|---|---|
| AE 37 Captioneer (Mograph Mindset) and PR 30 Captioneer (Captioneer LLC) | Same name, different publishers, different behaviour (AE: transcribe; PR: style existing captions). Either one product with an unresolved publisher, or two. Resolve before counting |
| AE 6 LottieFiles and AE 7 Bodymovin | Two rows for one capability (Lottie JSON export). LottieFiles adds library and upload. Keep both only if the network/library part is the point of row 6 |
| PR 2 CINEPUNCH and PR 3 Phantazma Premiere Pro FX | Same author. The notes keep them apart because the extensions differ. A reviewer would merge them; it is the same installer pattern twice |
| PR 1, 4, 5 (Videohive packs) | Three T1 rows that may all be preset installers. If so, they force one capability, not three |
| PS 12, 13, 47, 51 (RC Astro ×4) | One engine and one licence model in four rows |
| PS 16, 17, 26, 44 (Retouch4me ×4); PS 54–58 (AKVIS ×5); PS 77–80 (Infinite ×4); PR 38–45 (FxFactory ×8); PR 49–53 (Knights ×5) | Families spread over 4–8 slots on one source each. They push other categories out of the 100 |
| PS 8 Topaz Photo and PS 15 Gigapixel | Topaz Photo includes upscaling. Overlapping engine |

**Bundles that hide different capabilities**

| Row | Hides |
|---|---|
| AE 41 Red Giant Complete | A particle system with OBJ emitters (Trapcode), a full-screen grading editor (Looks), a keyer and planar tracker (VFX Suite), and 80+ GPU effects (Universe). One row, while PR splits Magic Bullet and Universe and AE splits Sapphire, Continuum and Mocha. Split it, or note which member each behaviour stands for |
| PS 7 Nik Collection 9 | Seven tools in one row, including control-point local adjustments (Viveza), black-and-white film emulation and a perspective tool |
| PR 12 iZotope RX (Elements to Advanced) | Editions differ by module. The external-editor workflow belongs to the editor, not the Premiere effects |
| PR 42 FxFactory Pro and PR 99–100 Yanobox (sold via FxFactory) | FxFactory is a host inside the host (its own installer, licensing and store, Mac only). That is a platform case, not an effect |

## 5. Verdicts

**After Effects: usable as the target once corrected; needs a narrow third pass.** The 40 store rows are a real
measured ranking, even though the archive could not be reopened here. Corrections: move AE 84–98 to T4 (the PR
label), and move Orb and any unmaintained rows to the long tail. Third pass, **category sweep only**: farm and
headless rendering, output devices, exporters and importers, hardware, review, and colour. Fill the freed slots from
it with evidence at T3 or better.

**Photoshop: needs a third pass of two kinds.** (a) A **currency check on every T1 and T3 row** against the stated
host. Two of the top four fail it. (b) An **evidence pass on the 48 T4 rows**, using practitioner sources (forums,
courses, studio posts), and a sweep for review, LUT, hardware (Logi) and game-pipeline exporters. Until then it is a
shortlist, as its header says.

**Premiere Pro: needs a third pass on evidence.** The partner directory is company-level (read), so 40 T3 rows
measure "the company is an Adobe partner", not "editors use this product". Re-rank with one slot per company, find
practitioner sources for the T4 block, and say what the Videohive "plugins" are. Add a ranked decision row for
VST3/AU hosting.

## 6. Ten capabilities my findings add to the design's burden

1. **Licence clients**: seat activation and transfer, floating-licence servers, render-only licences, and a watermark
   when unlicensed (Mocha, RSMB, BRAW Studio, Topaz, Voukoder).
2. **Headless and farm rendering**: plugins load and render with no UI on a remote worker, with a declared bundle of
   plugins per job (Deadline, nexrender, BRAW Studio in an encoder process).
3. **Output devices**: live frames and audio from the viewer to NDI or SDI (NDI for AE and PR; AJA and DeckLink are
   long tail only).
4. **Exporter and encoder plugins** in the render queue and the encoder (Voukoder in AE, proxies made by BRAW Studio).
5. **Format plugins with native vendor SDKs**: camera RAW with sidecars, VR180 conversion, AVIF and DDS with high
   bit depth and HDR metadata.
6. **Hosting third-party audio plug-ins** (VST3 and AU) with scanning and encoder rendering, or a written exclusion.
7. **External-app round trips and inbound IPC**: send a clip, timeline or layers out and accept results or new
   media back (RX, Colourlab, 3D LUT Creator, the Mocha standalone, AEUX from Figma).
8. **Account and cloud services**: sign-in, cloud processing of user pixels, and features gated by subscription
   (Topaz cloud, Canon ID, Pantone, Ziflow, Soundly). This needs an explicit policy against "plugins get no network".
9. **Hardware surfaces** with an action catalogue and two-way state (Logi in PS, Stream Deck profiles in AE).
10. **Document content providers and interchange export**: a colour-book provider called when a document opens
    (Pantone), MAM search with metadata write-back (CatDV, Soundly), and export to foreign formats (Spine JSON,
    USD/Alembic/FBX from Mocha).
