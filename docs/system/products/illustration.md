# Illustrator and Animate

The [product sample](README.md) keeps 70 Illustrator cases from the first inventory and
30 additions. VC124 remains a reserve. For Animate it keeps 49 earlier products, 23 of
AC101–124 and 28 further tools at AC125–152. AC113 is a separate converter, so only its
preparation extension AC112 counts here. These historical listings establish workflows.
Current installability is untested.

The second search used [Ajar's command directory](https://ajarproductions.com/pages/extensions.php)
from indexed excerpts, the [Animonger archive](https://animonger.com/flash-tools-archive/),
[Hernston's brush installers](https://blog.pinkandaint.com/new-flash-extensions-art-brush-add-vertices-distribute-symbol-along-path/)
and [distribution commands](https://blog.pinkandaint.com/frame-and-layer-distribution/).
Count one distribution where several operations ship together. The separate brush, path
and subdivision installers exercise three independent geometry contracts. The two installers for
[transform editing](https://blog.pinkandaint.com/flash-jsfl-commands-fun-with-transforms/) distinguish
restoring a reference pose from preserving appearance while changing the local coordinate basis.
The latter must fork a shared definition or refuse. Editing the sibling would silently change the movie.

## How the products were chosen

**Illustrator.** Most of the old inventory is Astute Graphics, rj-graffix, Esko and cutter vendors. The new rows add three groups that it did not cover:

- **Free scripts that ship as named tools.** These are widely recommended script collections:
  - Sergey Osokin's creold collection. The author reports more than 43,000 downloads ([gumroad](https://sergosokin.gumroad.com)).
  - Alexander Ladygin's collection ([index](https://awesome.ecosyste.ms/projects/github.com%2Falexander-ladygin%2Fillustrator-scripts)).
  - Hiroyuki Sato's archive ([archive](https://shanfan.github.io/Illustrator-Scripts-Archive)).
  - Samolevsky's scripts.
  - The NYT's ai2html ([readme](https://cdn.jsdelivr.net/npm/ai2html@0.123.4/README.md)).
- **Production plugins.** Barcode plugins are the main example ([Softmatic](https://exchange.adobe.com/creativecloud.details.106071.html), [Teacup](https://teacupsoftware.zendesk.com/hc/en-us/articles/44013686218259-Quickstart-For-Illustrator)).
- **Service-backed panels.** Pantone, Noun Project, Icons8 and Magnific need special handling, because plugins get no network access (RULES 16).

Prominence comes only from the evidence. Creative Bloq and Pixflow name Astute Graphics, Overlord, rj-graffix, Pantone Connect and VectorGlitch ([Creative Bloq](https://creativebloq.com/illustrator/best-plug-ins-5132695), [Pixflow](https://pixflow.net/blog/?p=95384)). Adobe keeps its own directory ([helpx](https://helpx.adobe.com/illustrator/plug-ins.html)). No ranking was made.

**Animate.** Adobe says Animate is in maintenance mode ([helpx](https://helpx.adobe.com/animate/using/create-sprite-sheet.html)). Its extension ecosystem is small and mostly from the Flash era. The old rows already hold the largest active suites: Flanimate, Ajar, Toonmonkey, Animonger and Keyframe Caddy. Community answers still point to Flanimate first ([thread](https://community.adobe.com/t5/animate-discussions/recommendations-for-animate-rigging-tool-extensions/td-p/14239568)).

The new rows are mainly game pipeline exporters:

- PixiAnimate ([Exchange](https://exchange.adobe.com/creativecloud.details.14345.html))
- SupercellSWF Animate ([GitHub](https://github.com/sc-workshop/SupercellSWF-Animate))
- BetterTextureAtlas, pushed in February 2026 ([GitHub](https://github.com/Dot-Stuff/BetterTextureAtlas))
- Flump ([GitHub](https://github.com/tconkling/flump))
- GAF, LWF and Super Animation

The rest are small timeline tools from Exchange and Gumroad: Boiler, updated March 2024 ([Exchange](https://exchange.adobe.com/apps/cc/101161/boiler)), and Wootie's two panels ([Gumroad](https://wootiecartoons.gumroad.com/l/WootiesTimelinePanel)).

Swift 3D Xpress and the BIT-101 panel are Flash-era products. I kept them because they are real named extensions and the old rows already include Flash-era items such as Swiffy.

## Old rows to discount

**VectorCraft (30 omitted rows)**

- **Modules of a suite already listed.** AG Offset is part of Stylism (VC022), Halftone is part of Phantasm (VC098), and MAP Web Author is part of MAPublisher (VC089).
- **Esko DeskPack modules (VC053–VC070, 18 rows).** Keep these as component tests.
- **Esko Studio modules (VC072–VC076).** No extra product credit.
- **Assets.** VC042 and VC043.
- **Built-in.** VC099, Illustrator's own SVG export.
- **Adjacent apps.** VC100. Keep VC077 because the [Origami maker](https://appsforlife.com/origami/) explicitly supplies an Illustrator plugin.

**AniCraft (50 rows):**

- **Flanimate modules (AC002–AC043, 42 rows).** They belong to the AC001 suite.
- **Assets.** AC044 and AC062.
- **Adjacent app.** AC093, Ruffle, a player.
- **Built-ins (AC096–AC100).** Actions wizard, Code Snippets, HTML5 Canvas, sprite sheets and SVG sequence.
- **Duplicate to watch.** AC090 Flash2Svg is the same author and product as the Exchange "Animated SVG Exporter" ([listing](https://exchange.adobe.com/apps/cc/7232)). I did not add the Exchange entry.

## Excluded candidates and gaps

- **Toolkit for Dart.** Its README says it does not work in Animate CC ([GitHub](https://github.com/ToolkitForDart/darttoolkit-extension)), so the host claim is unsupported.
- **Toolkit for CreateJS.** It was folded into Flash CC as HTML5 Canvas publishing ([gskinner](https://blog.gskinner.com/?p=2357)), so it is now a built-in.
- **Godot importers, Unity players and the Flash Sprite Sheet Importer.** These run inside the engine and are adjacent apps ([Godot store](https://store.godotengine.org/asset/boneboxid/attai-adobe-animate-atlas-texture-animation-importer/)).
- **Boxshot barcodes.** Boxshot deliberately ships no Illustrator plugin ([vendor](https://boxshot.com/barcode/illustrator-plugin/)).
- **Coolors.** It has been pulled from Exchange ([thread](https://community.adobe.com/questions-628/what-happened-to-coolors-685785)).
- **Products I could not confirm.** I found no evidence for a Hot Door "Harmony" product or for Rhubarb support in Animate ([README](https://github.com/wzpan/rhubarb-lip-sync)).

For AC152 the [separate script package](https://ducvu.gumroad.com/l/mimkc) documents a
layer-wide keyframe export. Treat that package separately from the author's panel upgrade at
AC150. Check held exposures, duplicate layer names and cancellation before publishing a bundle.
AC087 remains outside the sample because the combined listing obscures exporter identity.

## Available today and proposed

**Available in the app today:**

- VectorCraft has `script.run` for `.js`, `.mjs` and `.jsx` files and a legacy plugin runtime with six kinds (plugins-home `docs/system/apps/vectorcraft.md`, §1).
- AniCraft's legacy manifest has commands, frame scripts, exporters and eases.

The kit replaces both systems. Nothing in the API 4 design is built.

**Proposed, using names from the app chapters:**

1. **One `command` and `ui.panel` route for "script launcher" panels** such as ScriptBox, LAScripts and Wootie's Timeline Panel. A panel may invoke registered commands by id only. Running script files from disk stays refused, so a launcher cannot become an unsandboxed runner.
2. **`asset.source` for service-backed libraries:**
   - Plugins covered: Noun Project, Icons8, Magnific, Pantone Connect and PantoneLIVE.
   - What it offers: local packs and user-picked library files with paged thumbnails.
   - Spot inks: a Pantone import writes inks with alternates through the existing ink model (`inks.rs`).
   - Network: sign-in and online search stay refused until the owner changes RULES 16.
3. **A multi-file `io.exporter` publication** for ai2html, PixiAnimate, SpringRoll and BetterTextureAtlas. The exporter writes to a host-owned staging folder, and the host moves the files to the user's chosen folder in one step. These exporters need text frames with resolved styles (VectorCraft) and the symbol dependency closure, element matrices, blend modes and filters (AniCraft).
4. **Typed `element.object` barcodes** for Softmatic, BarcodeMaker and the Samolevsky generator. Each barcode keeps its value, symbology and fallback art, so a file opened without the plugin still prints.
5. **A per-document-type exporter route in AniCraft** for PixiAnimate and SupercellSWF. These plugins add a new document type. I recommend that `io.exporter` declare a target profile rather than a new document kind, so that native editing stays one model.
6. **Refusal reports.** An exporter with unsupported features, such as SupercellSWF without filters, sounds or cameras, returns a typed list of nodes it will drop. The publish dialog shows that list before any file is written.

## Performance

- **Scripts that pack or fill shapes** (Fillinger, Cropulka, Round Any Corner) run as a `job` with an attempt budget, progress and cancel. Each edits one undo group and is checked against the document revision at commit.
- **Exporters** walk the evaluated display list once per frame. Rasterising for atlases reuses AniCraft's tiled render service (`render_service.rs`) instead of one bitmap per element. Atlas packing happens off the UI thread.
- **Search panels** (ArtboardsFinder, icon sources) page their results and cache thumbnails by asset digest.
- **ColorBlindSimulator** is a preview colour transform on the CPU renderer's output. It never rewrites paints.

## Denial and acceptance proofs

**VectorCraft hard case: ai2html on a document with two artboards, linked fonts and a spot ink.**

- **Acceptance:**
  - Export one chosen artboard.
  - The HTML has every text frame of that artboard only, at the correct position within 0.5 pt after unit conversion.
  - The background image excludes the live text.
  - Running it twice gives byte-identical files.
- **Denial:**
  - The same plugin asks to read the second artboard, a font file or a path outside the staged output, and each request is refused with a typed error.
  - The document revision does not change.
  - Noun Project asks for a network fetch and is refused even though its manifest declares the panel.

**AniCraft hard case: BetterTextureAtlas on a symbol whose nested child has a blend mode and a blur, and a sibling instance using the same library symbol.**

- **Acceptance:**
  - The atlas and JSON reproduce the composited frame within the stated tolerance.
  - The sibling instance's keys and appearance stay unchanged.
  - Cancelling halfway leaves no partial output in the chosen folder.
- **Denial:**
  - SupercellSWF exports a document with a camera layer and a sound. The refusal report lists both nodes and no file is written until the user accepts.
  - PixiAnimate's debug server request, which is loopback, is refused.

## Limitations

- **Evidence quality.** AC101–124 and VC101–131 use search excerpts. Later entries distinguish opened and indexed evidence individually. Some sources are aggregators: ecosyste.ms mirrors of GitHub READMEs, and Creative Bloq for VectorGlitch.
- **Weak rows.** VectorGlitch and the LottieFiles Animate plugin have thin evidence. A 2023 forum post calls the Animate Lottie plugin a beta ([thread](https://community.adobe.com/t5/animate-discussions/when-will-animate-support-a-json-lottie-file-export/m-p/13357558)).
- **Current compatibility.** Several Animate tools are dormant, and I did not check whether they work in current versions.
- **Old-row counts.** These are approximate, because some cutter integrations (VC081–VC087) may be device apps rather than plugins.
