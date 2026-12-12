# What Photoshop's plugins need

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under [the spine](../00-spine.md)

This file tests the plugin-system design against Photoshop's plugin ecosystem, the one PhotoCraft must host. It tears
down 28 products, writes a build sheet for each on our kinds, classifies the rest of the PhotoCraft inventory
(PC001–PC100) and ranks what is missing. Nothing in the design is built: every "provides" below means "a chapter
specifies it", never "it works". Chapter references are to files in `docs/system/`; "D12" means row D12 of
[decisions.md](../decisions.md). Product facts come from public pages read on 12 December 2026 (section 9); what could
not be confirmed is in section 10.

## 1 Summary

- **Teardowns: 28 products.** 6 Buildable, 16 Buildable with a named loss, 6 Blocked.
- **The six Blocked all share two roots.** Local machine-learning models do not fit the host inference profile
  (Topaz Photo, Luminar Neo, Retouch4me), and cloud or local AI services need `network` or `local-service`, which ship
  after the core (Higgsfield, ComfyUI bridge, remove.bg).
- **Inventory: 100 rows.** 40 Buildable on the design as written, 36 Buildable with a named loss, 24 Blocked (14 by
  the inference profile, 9 by post-core permissions, 1 is OS work). The app plan counts 7 not buildable.
- **18 gaps, G-PHO-01 to G-PHO-18.** The top five: a usable local inference profile (G-PHO-01); writing host-computed
  pixels into a layer, mask or channel without moving them through the guest (G-PHO-02); a designer page bound to a
  filter placement (G-PHO-03); the selection as a Processor input (G-PHO-04); a panel-held live preview (G-PHO-05).
- **The common model, the `image` family and PhotoCraft's app commands carry the panel ecosystem** (luminosity masks,
  retouch panels, colour grading stacks), but only as app-specific code, and only if the 8 MiB draft limit does not
  apply to pixels the host computes.
- **Recommended inventory additions: 9** (section 2): Fontself, GuideGuide, Dehancer, a cloud generative panel, a
  background remover, a mock-up batcher, an action bundle, a focus stacker, and a stock-asset panel.
- **Contradictions found: 8** between chapters (section 6, end), the largest being where the `paint.brush` stroke
  stage runs and whether `raster.effect` can read CMYK, Lab or the selection at all.

## 2 Inventory check

The inventory ([redesign/apps/photocraft.tsv](../../redesign/apps/photocraft.tsv)) is broad: filters, AI tools,
retouch panels, colour panels, brushes, codecs, automation, devices and AI bridges. Checked against vendor pages, "best
of" lists and release notes read on 12 December 2026, it misses some whole classes and carries a few rows whose facts
have moved.

### Classes and products the inventory misses

| Missing | Why it matters | Evidence | Proposed row |
|---|---|---|---|
| Font tools: Fontself Maker | Turns layers into an OpenType-SVG colour font. Reads shape and pixel layers, writes a font file. No row reads shape-layer geometry or writes a font | Fontself help and product pages | PC101 Fontself Maker |
| Guide and grid layout: GuideGuide | Pixel-exact columns, rows, baselines and midpoints from document or selection bounds, with saved grids. Exercises the `guide` node type, which no row uses | GuideGuide site, Smashing Magazine tutorials | PC102 GuideGuide |
| Cloud generative panels: Higgsfield plugin | A UXP panel with camera angles, expand, background removal, relight and mock-ups. All generation runs on the vendor's cloud GPUs, uses account credits and returns new layers | Higgsfield plugin page and help centre | PC103 Higgsfield for Photoshop |
| Background removal as a service: remove.bg | The cut-out arrives as a new layer with a layer mask; processing needs account credits through the vendor API | remove.bg help pages | PC104 remove.bg for Photoshop |
| Mock-up batchers: Bulk Mockups Filler, Batch Replace Smart Objects, Freepik Mockup Baker | Replace smart-object contents from a folder of designs and export one file per design. The inventory has only Vanishing Point (PC091) | Adobe community threads; Freepik Mockup Baker pages | PC105 Batch smart-object mock-ups |
| Action bundles: MCP Actions, FilterGrade, Rockshutter sets | The best-selling "plugin" products by volume are recorded actions sold in sets of hundreds. The inventory has only the host Actions panel (PC086) | Vendor pages; Design Shack roundup | PC106 Commercial action bundle |
| Focus stacking: Helicon Focus | Aligned stacks exported as layers and merged; the inventory has HDR (PC038, PC055) but no focus stack | Helicon Soft tutorial and manual | PC107 Focus stacking |
| Film emulation with halation and bloom: Dehancer Photo | 60+ film profiles, print films, grain, halation, bloom, GPU only. Exposure (PC012) covers presets, not a measured film pipeline | Dehancer shop and system requirements | PC108 Dehancer Photo |
| Stock and asset panels: Getty Images, Pexels | Search a remote library and place results as layers. A whole class (asset source with network) that the inventory omits | Creative Bloq list | PC109 Stock asset panel |

Three host developments change the picture without adding plugin rows. Photoshop opens and saves AVIF and JPEG XL
natively since June 2025 (version 26.8) and WebP since 2022, so format plugins now matter mainly for formats and
options the host lacks. Photoshop's Generative Fill offers partner models (FLUX.1 Kontext Pro from September 2025,
later Gemini and FLUX.2) inside the host, so a third-party generative panel competes with a host feature rather than
filling a hole. Photoshop 27.7 downloads an on-device model of about 5 GB for its Remove tool, which sets user
expectations for local model size.

### Rows whose facts have moved

| Row | What changed | Source |
|---|---|---|
| PC001 | Topaz sells Photo AI as "Topaz Photo". Its Photoshop plugin has two modes: a Filter (no size change, "per Photoshop limitations") and an Automate command that can upscale and returns a new layer. 8 and 16-bit RGB only; no 32-bit, no CMYK | Topaz docs |
| PC003 | Nik Collection is at version 8, with polygon and linear-gradient selections beside control points and mask import from the host. Silver Efex is no longer sold alone | DxO pages; Digital Camera World review; PetaPixel |
| PC008 | ON1 Effects 2026 is current; plugin access to Photoshop needs the MAX edition | ON1 pages |
| PC052 | Lumenzia is at v12.0.8 (27 August 2026); v11 optimised almost every feature for 32-bit documents | Greg Benz release notes |
| PC053 | TK9 is a UXP panel; v4 is current; TK8 is discontinued | goodlight.us |
| PC064 | No UXP release of Coolorus was found. MagicPicker 10 (October 2026) is a UXP colour wheel with restricted colour areas; its real-time picking works only in its HUD mode | MagicPicker review; Coolorus listings |
| PC074 | The ParticleShop listing found is v1.2.0 from January 2016 and opens only 8-bit RGB images | Adobe Exchange listing |
| PC080 | WebPShop is obsolete for Photoshop itself (native WebP since 2022), still a valid model for a PhotoCraft codec plugin | Adobe community staff answer |
| PC082, PC104 | A competitor's listing says remove.bg closes its self-service API and plugins on 1 December 2026; not confirmed by remove.bg | LassoCut listing (unverified) |

No row is wrong in kind. The `needs` column uses an older vocabulary and is read here as hints only.

## 3 Teardowns

Each product has four parts. **Anatomy** is what the user does and what the product reads, writes and runs, from
public material. **Needs** lists the capabilities. **Build sheet** maps it onto our design: kind names from spine
Appendix A, extensions from [kinds.md §3.2](../kinds.md#32-additions-and-the-extension-list), compute paths G graph,
S shader, K Wasm kernel, N native, I host inference. **Verdict** is Buildable, Buildable with a named loss, or Blocked.

Two rules apply to every sheet. First, commercial products check a licence today; the design has no licence or
entitlement contract at all (G-PHO-06), so a commercial port is a loss everywhere even where its function is
Buildable. The verdicts below judge function only. Second, PhotoCraft's own filter dialog, smart filter stack,
adjustment layers and command registry are taken as the app chapter ([apps/photocraft.md](../apps/photocraft.md))
describes them.

### 3.1 Nik Collection 8 (DxO): filter suite with its own window

**Anatomy.** Seven tools (Color Efex, Silver Efex, Viveza, Analog Efex, HDR Efex, Sharpener, Dfine). The user
converts a layer to a smart object, picks Filter › Nik Collection › tool, and works in a full-window editor: a preset
rail, a large zoomable preview with before and after, stacked recipes of effects, and local adjustments by control
points (click a point, drag its radius; the effect follows colour and tone similarity around it), polygon and
linear-gradient selections (version 8), and masks imported from the host selection. Apply returns pixels on the
same grid; as a smart filter, double-click reopens the editor with every point. Reads: the layer pixels at full
resolution, the host selection or mask when imported. Writes: pixels; the recipe in the smart filter. Compute:
image filters with colour-similarity weighting, GPU accelerated (detail unverified). Saved state: recipe, presets,
control-point lists. Licence: DxO account activation.

**Needs.** Full-window editor with the host's real render; editor bound to one filter placement; a variable list of
control points with on-image handles; mask or selection import as input; preset rail; same-grid output; profile in
and out; 8 and 16-bit; re-editable record.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `raster.effect` ×7 (one per tool, each with a nested recipe); `ui.page` designer per tool in `workspace`; `asset.preset` ×300+ | spine App. A; kinds §2.2, §2.8 |
| Extensions | `nest@1` (recipes stack other effects), `interact@1` (point handles when edited on the main canvas) | kinds §3.2 |
| Control points | A `Custom<PointList>` parameter (CBOR ≤ 256 KiB) holding position, radius, per-point values; similarity weights by `hsl_range`, `arithmetic` and `guided` nodes, or a K kernel | ui.md §2.2; compute §4 |
| Compute | G (blur, curves, `hsl_range`, `guided`, `blend`) + S for structure and grain | compute §4, §5 |
| Permissions | None | permissions §2 |
| Document API | None for the filter; mask import needs the selection as input | G-PHO-04 |
| UI | `Preview` widget with before/after split in the workspace; canvas tools scoped to the preview for points | kinds §3.2 host widgets; ui.md §3.5, §8 |
| Saved | L placement with parameters; fallback saved raster with badge; final rendition or block | persistence §4 |

**Verdict: Buildable with a named loss.** Two parts have no contract. Nothing says how Filter › Nik or a double-click
on the smart filter opens the entry's workspace page bound to that placement's draft, nor how `Preview` renders that
draft (G-PHO-03). Mask import from the host selection has no Processor input (G-PHO-04). Without them the product is
a generated-slider filter, which is not Nik.

### 3.2 Topaz Photo (Topaz Labs) as a plugin: local AI denoise, sharpen, upscale

**Anatomy.** Two entry points. Filter › Topaz Photo sends the layer, the user picks models (denoise, sharpen, recover
faces, lighting) with a preview, and pixels return at the same size. File › Automate › Topaz Photo sends the layer,
allows scale and crop, and returns a new layer. One image at a time as a plugin. 8 and 16-bit RGB; no 32-bit, no
CMYK. Models download on demand: one user reports 9 GB in the models folder. Staff cite 6 GB of VRAM as a minimum
for a discrete GPU; the "Wonder" local model needs NVIDIA with 8 GB or more. Photoshop holds much GPU memory itself,
which leaves less for the plugin. Output limits found for related products: 32,000 px on a side or 600 % of the
original. Licence by account.

**Needs.** Large local models (GB), GPU tensor execution, tiling with large receptive fields, a model store outside
the package, same-grid filter and resizing command, new layer output, progress and cancel, 16-bit.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `raster.effect` denoise/sharpen (Filter, smart filter); `command` upscale into a new layer or resized document; `job` for the run; `asset.model` ×n; `ui.page` designer | kinds §2.2, §2.7, §2.10, §2.13; D12 |
| Extensions | `inference@1` | kinds §3.2 |
| Compute | I on the host executor; or N in the helper | compute §9; native.md §6 |
| Permissions | `document.edit` for the upscale command; `native` if N | permissions §2 |
| Document API | `image` family `insert` for the new layer; app command `image.imageSize` | document-api §7.3; apps/photocraft §3 |
| Saved | Filter: L with saved raster; upscale: B | persistence §4 |

**Verdict: Blocked.** The host profile admits one ONNX file of at most 128 MiB weights, 512 operators, eleven
operation types (no sigmoid, softmax, normalisation, GELU, transposed convolution, depth-to-space, pad, slice,
division) and 8 billion multiply-adds per invocation (compute §9). A package is at most 512 MiB (engine §3.1), so
multi-GB models cannot ship in one. The native helper gets no GPU (native §6, "Optional shared textures" off), so a
vendor runtime runs on CPU only. G-PHO-01 removes the block; G-PHO-08 covers memory; licence G-PHO-06.

### 3.3 Luminar Neo (Skylum) as a plugin: AI sky, relight and portrait tools

**Anatomy.** The user makes a smart object and launches Luminar Neo as a filter. Its window holds the full app:
layers of edits with masks, AI masking of sky, people and objects, sky replacement from bundled or user skies, relight
from an estimated depth, portrait tools. Apply returns pixels on the same grid; re-opening the smart filter restores
the edit. The vendor notes that Photoshop requires the same shape and pixel count back, so Crop AI is unavailable in
the plugin. Reads: the layer; user sky images from disk. Writes: pixels. Compute: several segmentation and depth
models on the GPU. Licence by account.

**Needs.** As Nik (designer in a full window, bound to a placement) plus segmentation and depth models, an asset
library of skies (images in the package and picked by the user), user files referenced by the saved edit.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `raster.effect` "Luminar"; `ui.page` designer in `workspace`; `asset.pattern` or package images for skies; `asset.model` ×n; `asset.preset` | kinds §2.2, §2.13 |
| Extensions | `inference@1`, `nest@1`, `outputs@1` (sky mask as coverage for reuse) | kinds §3.2 |
| User skies | `FileRef` parameter; the file is read through the broker | ui.md §2.2; permissions §2 `files` |
| Compute | I for masks and depth, G + S for the edit | compute §4, §9 |
| Saved | L, with masks as placement data | kinds §1.6; persistence §2 |

**Verdict: Blocked** by G-PHO-01 (segmentation and depth models outside the profile), with G-PHO-03 (designer
binding) and G-PHO-09 (masks painted inside the editor exceed the 16 MiB placement data at full resolution). The
non-AI edits alone would be Buildable with loss.

### 3.4 Imagenomic Portraiture: skin smoothing with an automatic skin mask

**Anatomy.** Filter › Imagenomic › Portraiture opens a dialog with preview. Three groups: smoothing (fine, medium,
large detail, threshold), skin mask (automatic from skin tones, eyedropper to pick tones, hue, saturation, luminance
and latitude sliders), enhancements (sharpness, softness, warmth, brightness). Output options: the same layer, a new
layer, or a new layer with the skin mask as its layer mask; older versions could write the mask alone. Users record
it in actions and batch runs. Reads: pixels, picked tone samples. Writes: pixels, a new layer, a layer mask.
Compute: multi-scale edge-preserving smoothing (CPU, detail unverified).

**Needs.** Same-grid filter; colour-range mask by host kernels; output to a new layer with a mask in one undo step;
eyedropper on the preview; action recording; headless batch.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `raster.effect` smoothing (Filter, smart filter); `command` "Portraiture to new layer"; `asset.preset` | kinds §2.2, §2.7 |
| Extensions | `outputs@1` (skin mask as coverage beside the image) | kinds §3.2; D11 |
| Compute | G: `hsl_range` for the mask, `bilateral`/`guided` at three radii, `blend` | compute §4 |
| Eyedropper | `Colour` parameter with host eyedropper | ui.md §2.2 |
| Permissions | None for the filter; `document.edit` for the command | permissions §2 |
| Document API | `image.insert` new layer; `image.mask` from the coverage output | document-api §7.3 |
| Saved | L for the smart filter; B for the command | persistence §4 |

**Verdict: Buildable with a named loss.** The smart-filter form is buildable. The new-layer-with-mask form needs the
command to put the effect's image and coverage outputs into a new layer and its mask: the image family takes a
`PixelPatch` the guest must hold, and a command draft is capped at 8 MiB (permissions §13), so a 24 MP mask alone does
not fit. G-PHO-02 fixes it.

### 3.5 Retouch4me Heal and Dodge & Burn: local neural retouching

**Anatomy.** Each plugin is one neural network for one job: Heal removes blemishes and keeps texture; Dodge & Burn
evens light and shadow. The user runs it from the Filter menu or the Retouch4me panel; the result arrives on a new
layer for masking (Dodge & Burn as a soft-light-style layer, by the inventory's description). A sample requirements
page lists 6 GB RAM and a GPU with 4 GB, or CPU with OpenCL 1.1. Runs offline. Reads: the layer. Writes: a new layer.

**Needs.** Local convolutional models (sizes not published), GPU, tiling, new-layer output with blend mode in one
step, a launcher panel.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `raster.effect` per network; `command` "to new layer"; `ui.panel` launcher; `asset.model` per network | kinds §2.2, §2.7, §2.8 |
| Extensions | `inference@1` | kinds §3.2 |
| Compute | I | compute §9 |
| Permissions | `document.edit` for the command and panel | permissions §2 |
| Document API | `image.insert` with blend; app command `layer.setProps` | document-api §7.3; apps/photocraft §3 |

**Verdict: Blocked** by G-PHO-01 (no published model sizes; any modern retouch network uses operations or budgets
beyond the profile) and G-PHO-02 for the new-layer output.

### 3.6 TK9 (Tony Kuyper): luminosity and pixel-value mask panel

**Anatomy.** A UXP panel. Its Multi-Mask module builds masks from pixel values: luminosity, zones, colour,
saturation, vibrance, channel, Blend If, edge and focus masks. The user picks a range on a strip, watches a live mask
preview, then applies it as a selection, a layer mask on a new adjustment layer, an alpha channel or a Blend If
setting. Colour grading in Multi-Mask needs a newer host. A static selection indicator marks the active selection.
Each button runs dozens of host steps: duplicate, calculations, curves on channels, load as selection, create
adjustment layer, reveal selection, clean up. Reads: composite or layer pixels, channels, the selection. Writes:
selections, masks, alpha channels, adjustment layers, Blend If.

**Needs.** Channel arithmetic at full resolution; masks and channels written as one undo step; a mask preview held
while sliders move; selection writes; adjustment-layer creation; Blend If on layers; 8, 16 and 32-bit.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `ui.panel`; `command` ×20 (one per mask action); `asset.macro` sets | kinds §2.7, §2.8, §2.13 |
| Extensions | `preview@1` on the commands | kinds §3.2 |
| Compute | Portable: G (`channels`, `curves`, `arithmetic`, `edges`, `blur`). App route: app commands `image.calculations`, `select.loadLuminosity`, `channel.new`, `layer.layerMask.revealSelection` | compute §4; apps/photocraft §3 |
| Permissions | `document.read` (whole document), `document.edit` | permissions §2 |
| Document API | App commands inside one transaction (one undo step); `image.mask` | document-api §5, §8 |
| UI | Panel strip as a canvas; preview drawn by the host | ui.md §4 |
| Saved | B (masks, channels, layers are native content) | persistence §4 |

**Verdict: Buildable with a named loss.** It works today only as app-specific code over PhotoCraft's app commands,
which is acceptable for a panel this tied to one app. Three things are missing: a command cannot ask the host to run
a plan of host kernels over document pixels and write the result into a channel or mask (G-PHO-02), so a portable
version would push every mask through the guest and the 8 MiB draft; the live mask preview while the panel's
sliders move has no contract (G-PHO-05; `preview@1` covers only a command's dialog); and the `image` family has no
selection, channel or adjustment-layer operations (G-PHO-10).

### 3.7 Lumenzia (Greg Benz): luminosity masks, dodge and burn, Basics panel

**Anatomy.** A UXP panel plus the free "Basics" panel. Clicking a range button creates orange temporary layers that
show the mask preview; sliders refine it and levels are optimised automatically (v11.7); orange buttons apply it as a
selection, a mask, or a new adjustment layer with the mask. Converting or stamping layers while a preview is live
turns the preview into a pixel layer. Luminosity-only dodge and burn layers; a visualisation toggle; mask isolation
and refinement with brushes in Basics. Nearly every feature works in 32-bit since v11. Requires Photoshop 26.0 or
later. Reads and writes as TK9, plus layers it creates and deletes for previews.

**Needs.** As TK9, plus a preview made of real but temporary document content, 32-bit float masks, brush preset
selection for refining.

**Build sheet.** As TK9 (§3.6), with these differences: dodge and burn layers through `image.insert` with a blend
mode and app command `layer.newAdjustmentLayer.curves`; brush choice through `state` app commands
(`brush.presets.setCurrent`); float masks through the `coverage32f` plane (compute §2).

**Verdict: Buildable with a named loss.** Same losses as TK9 (G-PHO-02, G-PHO-05, G-PHO-10). The temporary-layer
preview technique would put preview layers into history, autosave and collaboration; the design rightly forbids
previews there (document-api §5), so the product must be redesigned around a host preview, which needs G-PHO-05.

### 3.8 Exposure X7 (Exposure Software): film looks, bokeh, light leaks, overlays

**Anatomy.** A plugin and a standalone app. Over 500 presets (colour and black-and-white films, infrared); a layer
stack inside the plugin with masks and a polygon selection tool; bokeh with custom shapes and masks; light leaks,
flares, borders and textures with import of the user's own overlays, blended Multiply, Screen, Overlay or Hard Light;
film grain. Most such plugins do not support 32-bit, and a few older ones not 16-bit (vendor support note). Reads:
pixels, overlay image files. Writes: pixels.

**Needs.** Pointwise film looks; shaped-kernel blur; package and user image overlays; grain stable under tiling;
in-plugin masks; same-grid output; designer window.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `color.transform` film looks (`lut_safe`); `raster.effect` grain, bokeh, overlays; `ui.page` designer in `workspace`; `asset.preset` ×500; `asset.lut`; package overlay images | kinds §2.2, §2.13 |
| Extensions | `nest@1` (the internal stack), `interact@1` (bokeh centre) | kinds §3.2 |
| Compute | G (`lut3d`, `frequency_convolve` or `convolve` for shaped bokeh, `blend`), S grain with `random` | compute §4, §5, §9 |
| Overlays | Package images decoded by `decode_image`; user overlays by `FileRef` | compute §9; ui.md §2.2 |
| Masks | Polygon masks as parameters; painted masks as placement data | kinds §1.6 |
| Saved | L; fallback saved raster | persistence §4 |

**Verdict: Buildable with a named loss.** Painted masks at full resolution exceed the 16 MiB placement data (a 24 MP
8-bit mask is 24 MB) and a `Custom` parameter's 256 KiB (G-PHO-09); the designer needs G-PHO-03.

### 3.9 ON1 Effects 2026: a stack of 30+ filters with masks in one window

**Anatomy.** Over 30 stackable filters and hundreds of presets, each filter with its own blend mode, opacity and mask
(brush, gradient, AI subject and sky masks; generative tools added in 2025). Launched as a smart filter from a smart
object it stays re-editable; plugin access needs the MAX edition. Reads: pixels. Writes: pixels.

**Needs.** As Exposure, plus AI masks and a user-built internal stack of nested effects with per-entry masks.

**Build sheet.** As Exposure (§3.8) with `nest@1` carrying the user-built stack (depth ≤ 4, children keep their own
parameters), per-filter masks as placement data, AI masks through `inference@1` and `asset.model`.

**Verdict: Buildable with a named loss.** The filter stack is buildable. AI masks and generative tools are blocked
(G-PHO-01), painted masks are capped (G-PHO-09), the window needs G-PHO-03.

### 3.10 Infinite Color (Infinite Tools): random grades as editable adjustment layers

**Anatomy.** A panel. "Create" generates a new grade each click from the adjustment-layer types the user enables;
the result is a group of ordinary adjustment layers the user can edit; the panel controls intensity, opacity,
shuffle and per-layer toggles. Reads: the layer stack. Writes: a group of typed adjustment layers.

**Needs.** Typed creation of many adjustment types with parameters, grouping, one undo step per click, seeded
randomness, editing those layers' opacity and visibility afterwards.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `ui.panel`; `command` create, shuffle, intensity | kinds §2.7, §2.8 |
| Compute | None (values only) | — |
| Permissions | `document.read` (selection), `document.edit` | permissions §2 |
| Document API | App commands `layer.newAdjustmentLayer.*`, `layer.setAdjustment`, `layer.groupLayers`, `layer.setProps` in one transaction | apps/photocraft §3; document-api §5, §8 |
| Saved | B: native adjustment layers | persistence §4 |

**Verdict: Buildable** at L2 through app commands, if PhotoCraft exposes every adjustment type it creates (the app
plan names curves, hue/saturation, gradient map, colour lookup and levels; colour balance, selective colour and
channel mixer must be added to the exposed set). A portable version needs G-PHO-10.

### 3.11 Beauty Retouch panel (Retouching Academy): frequency separation and dodge and burn setups

**Anatomy.** A UXP panel for high-end retouching (v5.1; a v6.0 comparison page lists AI-assisted tools). Buttons
build working setups: frequency separation by Gaussian blur or by median (two layers, high pass made by apply-image
subtraction, a group, correct for 8 and 16-bit), a dodge and burn curves pair with masks and a visual-aid group,
single dodge or burn curves, luminosity masks, skin-tone and colour checks, quality-control and export scripts. It
selects custom brushes. Requires Photoshop 25.3. Reads: the stack, the active layer. Writes: layers, groups, masks,
adjustment layers, tool and brush state; files on export.

**Needs.** Duplicate, blur or median, apply-image arithmetic with depth-correct offsets, groups, curves layers with
masks, helper groups hidden from output, brush and tool state, one undo step per button.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `ui.panel`; `command` ×15; `asset.brush` set; `asset.macro` | kinds §2.7, §2.8, §2.13 |
| Compute | App route: `layer.duplicate`, the host Gaussian and median filters, `image.applyImage`; portable route: G (`blur`, `median`, `arithmetic`) | apps/photocraft §3; compute §4 |
| Permissions | `document.read`, `document.edit`; `files` for export scripts | permissions §2 |
| Document API | App commands in one transaction; `state` commands for brush and tool | apps/photocraft §3; document-api §8 |
| Saved | B | persistence §4 |

**Verdict: Buildable** at L2 through app commands, which already do the 8 and 16-bit arithmetic correctly. The
"visual aid" group must be hidden by the user before export, as in Photoshop. A portable frequency separation that
runs in EffectCraft or TextureCraft needs G-PHO-02, and the host `median` kernel stops at radius 4 (compute §4),
where retouchers use 5 to 20 px: a portable median split needs a K kernel or a wider host median.

### 3.12 Fontself Maker: colour fonts from layers

**Anatomy.** A panel. The user draws letters as shape layers (vector glyphs) or pixel layers (bitmap colour glyphs),
drags them onto the panel's glyph slots, adjusts spacing and kerning in a live preview, and exports an OpenType-SVG
`.otf`. Colour fonts cannot be recoloured or stroked by host text tools. Requires Photoshop CC 2025 or later. Reads:
layer geometry and pixels. Writes: a font file; Photoshop can then use it once installed (install path unverified).

**Needs.** Shape-layer path reads, layer pixels, a text preview with the font being built, a font file write,
optionally a session-only font registration so the user can type with it at once.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `ui.panel` with canvas preview; `command` export; `job` for large sets | kinds §2.7, §2.8, §2.10 |
| Reads | Layer bounds and names through the common model; shape outlines as `path` nodes; pixels by `media.read` | document-api §2, §10 |
| Compute | K (SVG and OpenType table writing, bitmap encode by `encode_image`) | compute §9 |
| Permissions | `document.read` (selection), `media.read`, `files` (save picker) | permissions §2 |
| Saved | N (output is a file) | — |

**Verdict: Buildable with a named loss.** PhotoCraft offers no `vector` family for shape-layer geometry, only common
`path` nodes whose outline is not specified as a property (G-PHO-18). There is no host service to register a
generated font for the session (G-PHO-17), so the user installs the file by hand.

### 3.13 Lazy Nezumi Pro: stroke stabiliser, rulers and perspective guides

**Anatomy.** A Windows program that hooks the drawing app's window and filters pen input before the app sees it:
several smoothing modes (lag-based and pulled-string), pressure curves, pressure by speed, tilt to rotation, rulers
(lines, ellipses, curves), and perspective guides with vanishing points the user places on screen. It works with any
tool, including lassos, pens and erasers, and in any app. Reads: raw pen samples. Writes: filtered samples. No pixels.

**Needs.** Samples in, samples out at pen rate with pressure and tilt; guides drawn and edited on the canvas; per-tool
enable; every stroke-based tool; latency control.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `paint.brush` stroke stage (smoothing, rulers, perspective, pressure curves); `ui.panel` settings; `tool.pointer` "place guides" | kinds §2.3 (`paint.brush`), §2.9 |
| Extensions | None required | kinds §3.2 |
| Compute | K, ordered stroke state, ≤ 1 ms per 16 samples | kinds §2.3, §1.7 |
| Guides | `ui.overlay` marks for display; handles through the tool | ui.md §5.3, §5.4 |
| Permissions | None | permissions §2 |
| Saved | B (committed strokes); guide positions in private settings or document data | kinds §2.3; document-api §5 `set_data` |

**Verdict: Buildable with a named loss.** The stroke stage is offered only in Brush, Pencil, Mixer, Eraser and
History Brush (kinds §2.3), not in lasso, pen, smudge, dodge, clone or selection tools (G-PHO-11). Guides cannot be
dragged in place while painting, because `ui.overlay` is passive and `interact@1` is not listed for `paint.brush`
slots. The chapters also disagree on where the stage runs (section 6, contradiction 1).

### 3.14 ParticleShop (Corel): particle brush engine

**Anatomy.** Launched from Filter › Painter › ParticleShop or a panel that duplicates the layer first; the plugin
opens its own canvas. Brushes emit short-lived particles from the stroke centre that flow over the canvas and keep
flowing while the pen is held still; size and opacity can follow pressure. Fur, smoke, light, hair. 8-bit RGB only
(2016 listing). Reads: pen samples, the layer (for colour pickup, unverified). Writes: painted pixels on the layer.

**Needs.** A dab emitter with particle state, time-based emission while the pen is stationary, canvas colour reads,
host compositing, bounded particle counts, replay.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `paint.brush` dab stage; `asset.brush` ×n (presets of the engine) | kinds §2.3, §2.13 |
| Extensions | `canvas-read@1` | kinds §3.2 |
| Compute | K for particles; host `splat` stamps dabs; procedural tips by `asset.shader` | compute §4; apps/photocraft §4 "Brush engines" |
| Permissions | None | permissions §2 |
| Saved | B | persistence §4 |

**Verdict: Buildable with a named loss.** The contract steps dynamics at "a fixed step (spacing in model units or a
fixed time step)" but never says the host keeps stepping when no new sample arrives while the pen is down and still,
which is the product's signature behaviour (G-PHO-11). Inside our host it becomes a native brush, not a separate
window, which is better.

### 3.15 Coolorus and MagicPicker: colour wheels with gamut masks and a HUD

**Anatomy.** Panels that replace the host colour picker for painters: a wheel or box in RGB, RYB, HSV, Lab;
saturation-value shapes; a gamut mask or "colour areas" that limit picks to regions; recolouring of shape and text
layers; MagicPicker's HUD mode pops a wheel at the cursor on a shortcut while painting, and in its UXP version
real-time picking works only there. Reads and writes the foreground and background colours; reads swatches; converts
through the document's profile (CMYK, Lab).

**Needs.** Foreground and background colour read and write; an event when they change; profile-aware conversion;
a HUD at the pointer over the canvas on a shortcut; recolour of shape and text layers.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `ui.panel` with canvas wheel; `command` "show HUD", recolour; `asset.palette` | kinds §2.7, §2.8, §2.13 |
| Colour state | App `state` commands (foreground, background); swatches read | apps/photocraft §3 (classification) |
| Conversion | Host `convert` service with the document profile | compute §9 |
| Permissions | `document.edit` only for recolouring layers | permissions §2 |

**Verdict: Buildable with a named loss.** The docked wheel is buildable. A tool's `ov.hud` is display-only (display
widgets and bound readouts, ui.md §5.6), so a wheel the user picks from at the pointer cannot be built on it, and no
watch topic names the colour state (G-PHO-14).

### 3.16 GuideGuide: grids of guides

**Anatomy.** A panel: columns, rows, gutters, margins, column or row width instead of count, baseline rows and
midpoints, computed for the whole document or the marquee selection's bounds; saved grid templates; clears guides.
Also exists for other Adobe apps and Figma. Reads: document size, selection bounds, existing guides. Writes: guides.

**Needs.** Document size and selection bounds; guide creation and deletion; saved templates; one undo step.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `ui.panel`; `command` make grid, clear; `asset.preset` grid templates | kinds §2.7, §2.8, §2.13 |
| Document API | Common model: `document` size, `selection` bounds, `guide` nodes created and deleted in one transaction | apps/photocraft §3 node types; document-api §5 |
| Permissions | `document.read` (whole document), `document.edit` | permissions §2 |
| Saved | B (guides are native) | — |

**Verdict: Buildable** at L2, and portable to any app that exposes `guide` nodes, which is the value of the common
model.

### 3.17 Mock-up batchers and perspective placement

**Anatomy.** Two halves. Placement: the user transforms a design into a smart object inside a template with distort
or perspective, or with Vanishing Point planes (PC091); Freepik's Mockup Baker renders onto 3D-derived templates.
Batch: Bulk Mockups Filler and Batch Replace Smart Objects take a template, an input folder of designs and an output
folder, replace the smart object's contents with each design (stretch or fit, alignment options) and export one file
per design. Reads: the template document, the picked folder. Writes: the smart object contents, output files.

**Needs.** Replace smart-object contents from a picked file; a folder grant; render the flattened document; encode;
publish many files with receipts; resume; perspective transforms of smart objects.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `job` batch; `ui.panel` options; `command` replace contents | kinds §2.7, §2.10 |
| Extensions | `batch@1` | kinds §3.2 |
| Document API | A "replace contents" app command, which is not in the app plan's exposed list and must take a broker handle, since commands with path parameters are refused; evaluated-output reads of the document; `encode_image` | apps/photocraft §3; document-api §10; compute §9 |
| Permissions | `document.read`, `document.edit`, `media.read`, `files` (input folder read, output folder create) | permissions §2, §6 |
| Output | Staged files published after each unit's transaction, a receipt per file | D26; document-api §5 |

**Verdict: Buildable with a named loss.** The batch is buildable. Perspective placement on planes is a host feature
(PC091 at L3, `element.object`); third-party perspective warps beyond the host's distort are possible as a
whole-footprint `raster.effect` only within the memory caps (G-PHO-08).

### 3.18 Layer and web-asset exporters (Cutterman, Layer Exporter Pro, LayerWebP)

**Anatomy.** Panels that walk layers and groups, render each alone (trimmed or on canvas) at several scales (1x, 2x,
3x for UI work), apply naming rules, encode PNG, JPEG, WebP, AVIF or PDF, and write to a chosen folder; some add
compression settings and slicing. Reads: the layer tree and each layer's rendered pixels with styles. Writes: files.

**Needs.** Layer walk; render one layer or group in isolation with effects, at a scale; trim to content bounds;
encode; folder output with receipts; progress and cancel.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `ui.panel`; `job` export; `asset.preset` naming and scale sets | kinds §2.8, §2.10 |
| Extensions | `batch@1` | kinds §3.2 |
| Reads | `image.layers`; `image.pixels(layer, request)` with evaluated output; `resample`; `encode_image` | document-api §7.3, §10; compute §9 |
| Permissions | `document.read`, `media.read`, `files` (output folder) | permissions §2 |
| Saved | N | — |

**Verdict: Buildable.** Each layer render travels in 4 MiB session chunks (document-api §10), so a 100-layer 4K
export is slow but bounded; a host "render layer to encoded file" service would be faster, and is noted in G-PHO-02.

### 3.19 Format plugins for AVIF, JPEG XL and WebP

**Anatomy.** Before native support, plugins such as WebPShop and an open-source AVIF plugin added open and save for
these formats, including WebP animation into frames. Photoshop's own support since 2025 has limits users report:
no CMYK JPEG XL, no greyscale AVIF. A format plugin must carry 8, 10, 12 and 16-bit samples, HDR transfer, alpha,
the ICC profile, EXIF and XMP, orientation and, for HDR stills, gain maps (gain map handling unverified for these
plugins). Reads: bytes. Writes: bytes.

**Needs.** Decoder and encoder over bounded buffers; colour tags and profile bytes; metadata pass-through; frames for
animation; options page; CMYK and greyscale where the format allows.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `io.codec` decoder and encoder; `ui.page` export options; `io.importer` for animated files into frames | kinds §2.6 |
| Compute | K (codec in Wasm); N for a vendor library | kinds §2.6; native.md |
| Permissions | None; the picked file is the kind input | kinds §2.6 `io.importer`, `io.exporter` |
| Saved | N | — |

**Verdict: Buildable with a named loss.** `io.codec` stream info carries "colour tags", not the profile bytes, and
says nothing about EXIF, XMP, orientation, gain maps or multi-image containers (G-PHO-12); CMYK and Lab sample
layouts have no named extension (G-PHO-13).

### 3.20 Exr-IO (3D-io): layered EXR with Cryptomatte

**Anatomy.** Opens multi-part, multi-layer EXR files into layers and groups at 32-bit, with named channels; reads
Cryptomatte so the user can click an object to make a mask; saves layers back as named EXR parts. Reads: the picked
file. Writes: a new document with many layers and masks; EXR bytes on save.

**Needs.** Build a document of many 32-bit layers from a file; named channels; ID planes kept exact; a picking tool
that turns an ID under the cursor into a mask; exporter from layers to parts.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `io.importer` (layers, groups, masks); `io.exporter` (parts from layers); `tool.pointer` matte pick; `command` ID to mask | kinds §2.6, §2.9 |
| Compute | K (decompression, channel packing); host EXR codec service where offered | compute §9 |
| Document API | Staged draft through `image.insert`; `image.mask`; new document | kinds §2.6; document-api §7.3 |
| Permissions | None for import and export (picked file); `document.edit` for the pick tool | kinds §2.6 |

**Verdict: Buildable with a named loss.** A 4K file with 20 layers of 32-bit RGBA is about 2.7 GB of pixels; the
importer builds a "staged draft through family operations" whose size no chapter separates from the 8 MiB control
draft (G-PHO-02). Import into a new document needs G-PHO-15. PhotoCraft offers `aux-channels@1`, so a raster
entry can read Cryptomatte and object-id planes, but no `image` family operation lets an importer create such a plane,
so IDs are flattened to colour layers or lost (G-PHO-10).

### 3.21 Higgsfield panel: cloud generative AI inside the editor

**Anatomy.** A UXP panel that sends a prompt and, optionally, the current selection or layer to the vendor's cloud,
where users pick among third-party image and video models; results come back as new layers. It uses the vendor's
credits and account; the listing names inpainting, upscaling, relighting and background tools (the set differs
between the vendor's pages, unverified). Reads: selection pixels, layer pixels, prompt text. Writes: new layers.
Network: the vendor's API with an account token, uploads of several megabytes, results after seconds to minutes.

**Needs.** Account sign-in; upload of pixels; a long-running remote job with progress; credits shown; results placed
as new layers aligned to the selection; cancel.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `ui.panel`; `job` generate; `command` place result | kinds §2.7, §2.8, §2.10 |
| Permissions | `network` (one origin), `media.read`, `document.read`, `document.edit` | permissions §2, §9 |
| Broker | 256 KiB request, 2 MiB reply, 15 s, 10 per minute | permissions §9 |
| Document API | `image.insert` of a new layer from the result | document-api §7.3 |

**Verdict: Blocked.** `network` is post-core. When it arrives, its caps refuse the product's normal traffic: one
2048×2048 PNG upload exceeds 256 KiB many times over, a result is larger than 2 MiB, and generation exceeds 15 s
(G-PHO-07). Sign-in also needs G-PHO-06's token storage.

### 3.22 Bridges to a local generation server (Auto-Photoshop-StableDiffusion class)

**Anatomy.** An open-source panel that talks to a generation server the user runs on the same machine (a web UI or
node-graph server for diffusion models). It sends the canvas or selection with a mask and prompt, polls progress,
shows a gallery of results and places one as a layer. The repository has been archived since 2024 (unverified
status of forks). Reads: selection, mask, layer pixels. Writes: new layers. Network: `localhost` HTTP.

**Needs.** A local-service permission for one port; large uploads; long jobs; a results gallery panel; masks out.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `ui.panel` with gallery; `job` generate; `command` place | kinds §2.7, §2.8, §2.10 |
| Permissions | `local-service`, `media.read`, `document.read`, `document.edit` | permissions §2, §9 |
| Document API | Selection as a mask image: not readable in the image family | document-api §7.3 |

**Verdict: Blocked.** `local-service` is post-core and shares the network broker's caps (G-PHO-07). Sending the
selection as a mask needs G-PHO-10.

### 3.23 Background removal (remove.bg panel, local alternatives)

**Anatomy.** The remove.bg panel uploads the active layer to the cloud and returns a cut-out or a layer mask;
it needs an API key and credits. Local alternatives (several plugins, unverified which) run a segmentation network
on the machine. Photoshop's own Remove Background competes with both. Reads: layer pixels. Writes: a mask or new
layer. Network: the vendor's API (cloud version).

**Needs.** Cloud: upload, credits, a mask back. Local: a segmentation model of 40 to 180 MB (U²-Net and BiRefNet class,
typical sizes from public model cards, unverified for any product), executed at 1024² and upsampled with an edge
refinement; mask written to the layer.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `command` "Remove background"; `raster.matte` for a re-editable version | kinds §2.2, §2.7 |
| Compute | Cloud: none local; local: `inference@1` model, then host `guided` refinement | compute §9; kinds §3.2 |
| Permissions | `network` (cloud); `document.edit` | permissions §2 |
| Document API | `image.mask` write from the command; a `raster.matte` slot for the live version | document-api §7.3 |

**Verdict: Blocked.** The cloud version is blocked by G-PHO-07. The local version needs operators outside the
inference@1 list (sigmoid, upsampling other than bilinear, batch normalisation folded or not, deformable or
attention blocks for the newer models) and is blocked by G-PHO-01. The command path itself, mask out, is buildable.

### 3.24 Action bundles and action automation (MCP Actions and similar)

**Anatomy.** Products sold as `.atn` sets: one-click looks, effects, mock-up builders and retouch steps. Many open
dialogs for the user to set a value ("modal steps"), stop with a message, run other actions, and some branch on
conditions (document mode, layer type). Action-panel products add a button panel to launch them. Reads: the whole
document. Writes: anything the host can do. No code of their own.

**Needs.** Recorded host operations with parameters; interactive steps; stops; nested actions; conditions; one undo
step per action (optional); import of `.atn` files.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `asset.macro` ×n; `ui.panel` button panel; `asset.preset` | kinds §2.8, §2.13 |
| Import | A host converter from `.atn` (named in the app plan) to `asset.macro` | apps/photocraft §5 |
| Execution | Exposed app commands replayed in one transaction | document-api §8 |
| Permissions | None for the macro; the commands' own classes | kinds §2.13; permissions §4 |

**Verdict: Buildable with a named loss.** The `asset.macro` schema has no interactive steps, stops, conditions or
nested macros (G-PHO-16). Steps naming host features we do not have fail the import, and each failure must be shown.

### 3.25 Filter Forge: a filter editor and a library of user-made filters

**Anatomy.** A standalone app and a Photoshop filter plugin. The user builds filters in a node editor (components for
noise, patterns, blends, curves, maps, loops), gets seamless tiling textures and PBR map sets, and downloads any of
some 14,000 filters from an online library. Opens a full-window editor with preview, presets per filter, a
"randomise" button. Reads: the layer (optional), the selection (masking result, unverified). Writes: the layer;
extra maps to new files.

**Needs.** A graph editor; per-filter parameters generated from the graph; preview; seamless generators; filters as
data rather than code; extra map outputs; library browsing and download.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `raster.effect` and `raster.generator` (one placement type that carries a graph); `ui.page` editor with `NodeGraph` widget; `asset.preset` per filter | kinds §2.1, §2.2, §2.8; ui.md §3 |
| Extensions | `outputs@1` for extra maps if they stay in the document (D11) | kinds §3.2 |
| Compute | G (graph assembled per placement from `Custom<T>` params); seamless tiling by plan wrap mode | compute §4 |
| Permissions | `files` for map export and library imports | permissions §2 |
| Saved | S (graph in placement params, under 256 KiB) | kinds §1.6 |

**Verdict: Buildable with a named loss.** The graph fits in a `Custom<T>` parameter and the plan admission caps
(128 nodes, 16 shader nodes) are tight for large Filter Forge graphs but workable. The online library cannot be
browsed or downloaded inside the plugin (no network); users import files. The editor as a full window needs G-PHO-03.

### 3.26 Dehancer Photo: film emulation with halation, bloom and grain

**Anatomy.** A plugin with a single full-window editor: film stock profiles built from measured film (60+ stocks),
print-film profiles, exposure and colour in "film" terms, halation, bloom, grain by size and density, film
breath, vignette, and a "CMY colour head". GPU required (Metal or OpenCL/CUDA, unverified version list). Reads: the
layer. Writes: the layer.

**Needs.** Colour transforms by measured lookups (3D LUTs or spectral models); spatial effects (bloom, halation) with
large radii; grain synthesised per output pixel; GPU; a designer UI with preview; 16-bit.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `raster.effect` film (one placement); `color.transform` stock and print (portable); `ui.page` editor; `asset.lut` | kinds §2.1, §2.2, §2.8, §2.13 |
| Compute | G: `lut3d`, `blur` large radius (halo bounded by declared footprint), shader grain keyed by seed and pixel | compute §4, §6 |
| Permissions | None | permissions §2 |
| Saved | S (parameters); stock LUTs as assets | kinds §1.6 |

**Verdict: Buildable.** The GPU path is native to our design; the 3D LUT and blur kernels exist. The full-window
editor is an ergonomic loss without G-PHO-03, but the product works as a panel or param page.

### 3.27 HDR merge, tone mapping and focus stacking (Photomatix, Helicon Focus, Raya Pro)

**Anatomy.** Photomatix's tone-mapping plugin works on an open 32-bit document; the merge product takes several
bracketed files, aligns them, removes ghosts and merges to 32-bit. Helicon Focus takes a layer stack or files,
aligns (scale, shift, rotation), computes a depth map and blends to one sharp image, returning a new document or
layer. Raya Pro is a panel that builds luminosity masks and blend stacks for manual exposure blending. Reads: several
layers or files. Writes: a new document or layer, sometimes a depth map.

**Needs.** Read several layers or files at full resolution; alignment by feature matching or optical flow; per-pixel
sharpness and weight maps; 32-bit output; a new document; long jobs with progress.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `job` merge or stack; `raster.effect` tone mapping (smart, 32-bit in); `ui.page` options | kinds §2.1, §2.10 |
| Compute | G: `transform`, `flow` (1–8 levels, radius ≤ 8), `mips` and `arithmetic` for a Laplacian blend; K for feature matching | compute §4 |
| Permissions | `document.read`, `media.read`, `document.edit`; `files` for input brackets | permissions §2 |
| Document API | Reads of several layers by `image.pixels`; result by `image.insert`; new document | document-api §7.3, §11 |

**Verdict: Buildable with a named loss.** Tone mapping on a 32-bit layer is buildable. Merging and stacking
produce a new layer or document whose pixels exceed the 8 MiB draft (G-PHO-02) and need a new document from a job
(G-PHO-15); five 45 MP brackets at rgba32f are 3.6 GB, far above the 256 MiB job cap (G-PHO-08).

### 3.28 DxO ViewPoint: perspective and lens geometry

**Anatomy.** A plugin with its own window: automatic and guided correction of converging lines (the user places
two or four lines or a rectangle on the image), volume deformation correction for wide-angle shots, horizon,
crop or fill of the empty edges, and a miniature (tilt-shift) effect. Reads: the layer and its EXIF (lens). Writes:
the layer, same size or cropped.

**Needs.** Handles placed on the image; a homography or lens warp per pixel; a preview; keep the canvas size or crop.

**Build sheet.**

| Part | Mapping | Provided by |
|---|---|---|
| Entries | `raster.effect` (same grid, empty areas transparent or filled); `command` crop | kinds §2.2, §2.7 |
| Extensions | `interact@1` for line handles | kinds §3.2 |
| Compute | G: `transform`, `lens` kernels, bounded halo by declared footprint | compute §4 |
| Permissions | None; `document.edit` for crop | permissions §2 |
| Saved | S | kinds §1.6 |

**Verdict: Buildable.** The output keeps its grid (D12); a crop is a separate command. Whole-image warps declare a
whole-footprint entry and stay under the cap only up to about 4 MP (input and output at rgba32f); the host's
`transform` kernel samples tiles and avoids the cap, which ViewPoint-class tools must use.

## 4 The rest of the inventory

Every row of PC001–PC100 is classified here, with the nine proposed rows. "B" is Buildable, "L" Buildable with a
named loss, "X" Blocked. A row covered by a teardown points to it. Builtins (PC086–PC092) are judged by what a plugin
needs to extend or replace them. Classic filters are rated on their function; each is a `raster.effect` or
`raster.generator` on the generated param page with `Preview`, and none needs a permission.

| Row | Product | Class | Verdict | Gaps and note |
|---|---|---|---|---|
| PC001 | Topaz Photo AI | Local AI | X | 3.2: G-PHO-01, G-PHO-08 |
| PC002 | Topaz Gigapixel | Local AI upscale | X | G-PHO-01; a new size also needs a resizing command (D12) and G-PHO-02 |
| PC003 | Nik Collection | Filter suite | L | 3.1: G-PHO-03, G-PHO-04 |
| PC004 | DxO FilmPack | Film emulation | B | `color.transform` and `raster.effect`, as Dehancer (3.26) |
| PC005 | DxO ViewPoint | Geometry | B | 3.28 |
| PC006 | DxO PureRAW | Raw preprocessor | X | G-PHO-01 (learned demosaic and denoise); `raw@1` (offered by PC) gives the mosaic input |
| PC007 | Luminar Neo | Local AI suite | X | 3.3: G-PHO-01, G-PHO-03, G-PHO-09 |
| PC008 | ON1 Effects | Filter stack | L | 3.9: G-PHO-01 for AI masks, G-PHO-09, G-PHO-03 |
| PC009 | ON1 Resize AI | Local AI upscale | X | G-PHO-01; tiling for print needs G-PHO-15 |
| PC010 | ON1 NoNoise AI | Local AI denoise | X | G-PHO-01 |
| PC011 | ON1 Portrait AI | Local AI faces | X | G-PHO-01 (face detection and parsing) |
| PC012 | Exposure | Film looks | L | 3.8: G-PHO-09, G-PHO-03 |
| PC013 | Blow Up | Enlargement | L | A `command` that resizes: pixels the host resamples must land in the layer without the 8 MiB draft (G-PHO-02) |
| PC014 | Eye Candy | Text and shape effects | B | Footprint from bevel width; reads alpha |
| PC015 | Portraiture | Skin smoothing | L | 3.4: G-PHO-02 |
| PC016 | Noiseware | Classic denoise | B | `bilateral`, `guided`, K wavelets |
| PC017 | Realgrain | Grain and tone | B | Seeded shader grain |
| PC018 | PortraitPro | Local AI faces | X | G-PHO-01 (landmark and shape models); a full-window editor also needs G-PHO-03 |
| PC019 | Perfectly Clear | AI auto-correct | X | G-PHO-01 (scene and face detection); batch is B through `job` |
| PC020 | Boris FX Optics | Filter suite | L | G-PHO-03 (full-window editor), G-PHO-09 (painted masks) |
| PC021 | Retouch4me Heal | Local AI | X | 3.5 |
| PC022 | Retouch4me Dodge & Burn | Local AI | X | 3.5 |
| PC023 | Retouch4me Frequency Separation | Local AI | X | 3.5 |
| PC024 | Retouch4me Panel | Launcher panel | X | The panel is B; everything it launches is blocked by G-PHO-01 |
| PC025 | Neat Image | Profiled denoise | B | Patch picked with `interact@1`; profile in placement params |
| PC026 | Focus Magic | Deconvolution | L | `frequency_convolve` needs a whole-image footprint above about 4 MP (G-PHO-08) |
| PC027 | Flood | Generator with reflection | B | Reads the area above the horizon through a declared footprint |
| PC028 | Flexify | Panorama reprojection | L | `transform` is 3×3 only; a K whole-footprint warp hits G-PHO-08 |
| PC029 | LunarCell | Generator | B | `raster.generator` |
| PC030 | India Ink | Halftone | B | Same grid, `dither` and K |
| PC031 | Filter Forge | Graph editor | L | 3.25 |
| PC032 | AKVIS Sketch | Stylise | B | Classic modes; AI style modes, if any, are X (unverified) |
| PC033 | AKVIS OilPaint | Stylise with hints | L | Direction strokes drawn in the plugin's window need G-PHO-03; stored as `Custom<T>` strokes |
| PC034 | AKVIS Coloriage | Colourise from strokes | L | G-PHO-03; large stroke sets need G-PHO-09 |
| PC035 | AKVIS Retoucher | Patch inpainting | L | The area comes from the selection (G-PHO-04); search over the whole image needs G-PHO-08 |
| PC036 | AKVIS SmartMask | Cut-out tool | L | Writes a mask (G-PHO-10 for a portable version, G-PHO-02 for size) |
| PC037 | AKVIS LightShop | Light effects | B | `add_light`, `highlights` |
| PC038 | AKVIS HDRFactory | HDR | L | Single image B; brackets as 3.27 (G-PHO-02, G-PHO-15) |
| PC039 | AKVIS Magnifier | Local AI upscale | X | G-PHO-01 |
| PC040 | AKVIS Noise Buster | Classic denoise | B | Any AI mode is X (unverified) |
| PC041 | Harry's Filters | Classic filters | B | |
| PC042 | Plugin Galaxy | Classic filters | B | Random presets are param-page code |
| PC043 | ColorWasher | Colour correction | B | `color.transform` where per-pixel |
| PC044 | FocalBlade | Sharpening with masks | B | Edge masks computed in the graph |
| PC045 | LightMachine | Tone | B | |
| PC046 | ColorStyler | Colour looks | B | |
| PC047 | Fractalius | Stylise | B | |
| PC048 | Mehdi Plugins | Classic filters | B | Pixel sorting by row is a K kernel with a row footprint |
| PC049 | Cybia Plugins | Classic filters | B | |
| PC050 | Richard Rosenman plugins | Depth-of-field blur | L | Depth map from another layer by `layers@1`; very large blurs need G-PHO-08 |
| PC051 | 3D LUT Creator | LUT authoring | B | `asset.lut` at L0; the app itself stays outside |
| PC052 | Lumenzia | Mask panel | L | 3.7 |
| PC053 | TK9 | Mask panel | L | 3.6 |
| PC054 | TK Lum Mask | Mask panel | L | As 3.6 |
| PC055 | Raya Pro | Blending panel | L | 3.27 and 3.6 |
| PC056 | Infinite Color | Grading panel | B | 3.10 |
| PC057 | Infinite Retouch | Retouch buttons | B | App commands, as 3.11 (product details unverified) |
| PC058 | Infinite Unify | Gradient-map panel | B | App commands |
| PC059 | Beauty Retouch panel | Retouch panel | B | 3.11 |
| PC060 | Profileschool panel | Retouch panel | B | As 3.11 |
| PC061 | Retouching Toolkit | Retouch panel | B | As 3.11 |
| PC062 | Web Sharp Pro | Web export | L | HDR outputs with gain maps need G-PHO-12 |
| PC063 | MagicPicker | Colour panel | L | 3.15: G-PHO-14 |
| PC064 | Coolorus | Colour panel | L | 3.15 |
| PC065 | Mixer Bars UXP | Colour panel | L | G-PHO-14 (no colour-state topic) |
| PC066 | Pantone Connect | Cloud swatches | X | G-PHO-07; offline `asset.palette` files are B |
| PC067 | Datacolor Spyder | Display calibration | X | OS and hardware work, out of scope |
| PC068 | Lazy Nezumi Pro | Stroke stabiliser | L | 3.13: G-PHO-11 |
| PC069 | Brusherator | Preset grid | B | `state` commands for tool presets |
| PC070 | Kyle T. Webster brushes | Brush pack | B | `asset.brush` at L0, through the host `.abr` converter |
| PC071 | Grutbrushes | Brush pack | B | As PC070 |
| PC072 | RetroSupply | Brushes and textures | B | As PC070, plus `asset.texture` |
| PC073 | True Grit | Brushes and textures | B | As PC072 |
| PC074 | ParticleShop | Brush engine | L | 3.14: G-PHO-11 |
| PC075 | AnimDessin2 | Frame animation | L | App commands for frames; PhotoCraft hosts no `ui.lane` |
| PC076 | Animator's Toolbar Pro | Frame animation | L | As PC075 |
| PC077 | Exr-IO | Layered codec | L | 3.20 |
| PC078 | ProEXR | Layered codec | L | As 3.20 |
| PC079 | SuperPNG | Codec | L | ICC bytes and metadata (G-PHO-12) |
| PC080 | WebPShop | Codec | L | 3.19 |
| PC081 | NVIDIA Texture Tools Exporter | Game texture export | B | `io.exporter` with K BCn compression and `mips` |
| PC082 | TinyPNG | Cloud compression | X | G-PHO-07; a local quantiser is B |
| PC083 | Layer Exporter Pro | Layer export | B | 3.18 |
| PC084 | Cutterman | Asset export | B | 3.18 |
| PC085 | Dr. Brown's scripts | Scripts | L | The script tier comes after the core (O4); most chores are B as `job` plus commands |
| PC086 | Actions panel | Builtin | L | 3.24: G-PHO-16 |
| PC087 | Batch and droplets | Builtin | B | `job` with `batch@1` |
| PC088 | Image Processor | Builtin | B | `job` with `batch@1`, `resample`, `encode_image` |
| PC089 | Variables and data sets | Builtin | L | Text-layer edits by command; one document per row needs G-PHO-15 |
| PC090 | Smart Filters | Builtin | B | `raster.effect` in the Smart Filters slot; the filter mask is the host's |
| PC091 | Vanishing Point | Builtin | L | Host feature at L3; plugin tools cannot paint in perspective (G-PHO-11) |
| PC092 | Plugins Marketplace | Builtin | L | Local `.craftplugin` install only; no store by owner decision |
| PC093 | Loupedeck | Device | X | `devices` is post-core |
| PC094 | TourBox | Device | X | As PC093 |
| PC095 | Monogram Creative Console | Device | X | As PC093 |
| PC096 | Stream Deck | Device | X | As PC093; an outside app calling in has no contract |
| PC097 | ComfyUI for Photoshop | Local AI service | X | 3.22: G-PHO-07 |
| PC098 | Auto-Photoshop-StableDiffusion | Local AI service | X | 3.22 |
| PC099 | OpenFill | Generative fill | X | G-PHO-07 for a service, G-PHO-01 for a local model |
| PC100 | RadLink PSD | Live link | B | `hook.event` on save writes a PNG to a granted folder; the 3D app watches it |
| PC101 | Fontself Maker (proposed) | Font tool | L | 3.12 |
| PC102 | GuideGuide (proposed) | Layout | B | 3.16 |
| PC103 | Higgsfield (proposed) | Cloud AI | X | 3.21 |
| PC104 | remove.bg (proposed) | Cloud AI | X | 3.23 |
| PC105 | Batch smart-object mock-ups (proposed) | Automation | L | 3.17 |
| PC106 | Commercial action bundle (proposed) | Actions | L | 3.24 |
| PC107 | Focus stacking (proposed) | Stacking | L | 3.27 |
| PC108 | Dehancer Photo (proposed) | Film emulation | B | 3.26 |
| PC109 | Stock asset panel (proposed) | Asset source | X | G-PHO-07 |

Counts for PC001–PC100: 40 B, 36 L, 24 X. Of the 24 Blocked, 14 fall to the inference profile (G-PHO-01), 9 to
post-core permissions (`network`, `local-service`, `devices`) and one is OS work. The nine proposed rows add 2 B,
4 L and 3 X.

## 5 Capability matrix

"Specified" means a chapter defines it; "Partial" means it exists with a limit that breaks named products;
"Missing" means no chapter defines it; "Post-core" means it is named and deferred.

| Capability | Products that need it | Design status | Where | Gap |
|---|---|---|---|---|
| Destructive filter from the Filter menu, same grid | Every filter | Specified | kinds §2.2; apps/photocraft §2 | — |
| Smart (re-editable) filter on a smart object | Nik, Exposure, Portraiture, Dehancer, ViewPoint | Specified | apps/photocraft §2, §4 | — |
| Adjustment layer driven by a plugin | Infinite Color class, grading looks | Partial: `color.transform` in the adjustment slot; per-pixel only | kinds §2.1; apps/photocraft §2 | — |
| Generated param page with Preview and before/after | Classic filters | Specified | ui.md §2, §3.5 | — |
| Full-window designer page bound to one filter placement | Nik, ON1, Luminar, Exposure, Optics, Dehancer, PortraitPro, AKVIS | Missing: `workspace` slot exists, binding and draft do not | kinds §2.8; ui.md §8; D35, D36 | G-PHO-03 |
| On-canvas handles for a filter | ViewPoint, Neat Image, lens flares | Specified: declared handles and `interact@1` | kinds §3.2 | — |
| Selection as Processor input | Nik mask import, AKVIS Retoucher, inpainting, background tools | Missing in kinds; promised by the app plan | kinds §2.2, §3.2; apps/photocraft §4 | G-PHO-04 |
| Another layer as input | Depth blur, displacement | Specified: `layers@1` | kinds §3.2 | — |
| Painted masks or rasters per placement | Exposure, ON1, Luminar, Optics, Coloriage | Partial: 16 MiB placement data | kinds §1.6; D32 | G-PHO-09 |
| Extra outputs (coverage, ids) | Keyers, Filter Forge maps | Specified: `outputs@1` | kinds §3.2; D11 | — |
| Output size change | Upscalers, Blow Up, crops | Specified only as commands or export slots | D12; `extent@1` | G-PHO-02 for the pixels |
| Host-computed pixels written to a layer, mask or channel | Mask panels, retouch panels, upscalers, stackers, importers | Missing: 8 MiB draft and 4 MiB read chunks only | document-api §5, §7.3, §10 | G-PHO-02 |
| Many edits as one undo step | Every panel | Specified: one transaction | document-api §5 | — |
| Live staged preview held by a panel | Lumenzia, TK9, Raya Pro | Missing: `preview@1` is for commands only | kinds §3.2; document-api §5 | G-PHO-05 |
| Selection, channel and adjustment-layer edits in the portable API | Mask panels, retouch panels, cut-out tools | Missing from the `image` family; app commands only | document-api §7.3; apps/photocraft §3 | G-PHO-10 |
| 8, 16 and 32-bit documents | All filters; Lumenzia 32-bit | Specified: f32 in, clamp on return | compute §2; apps/photocraft §4 | — |
| CMYK, Lab and multichannel buffers | Prepress filters, spot tools | Partial: layouts named in compute and the app plan; no extension declares them | kinds §2.1, §3.2; compute §2 | G-PHO-13 |
| Colour management in and out | Every product | Specified: host `convert`, working space | compute §9 | — |
| Very large documents (50–150 MP) | Upscalers, stackers, warps, stitching | Partial: tiling is specified; whole-footprint entries and jobs hit 128 MiB and 256 MiB | permissions §13; compute §3 | G-PHO-08 |
| Local ML models in the GB range on the GPU | Topaz, ON1 AI, Luminar, Retouch4me, PortraitPro, background removal | Partial: 128 MiB, eleven operators, 8 billion MACs | compute §9; kinds §3.2 `inference@1` | G-PHO-01 |
| Cloud AI services | Higgsfield, remove.bg, Pantone, TinyPNG, stock panels | Post-core; caps too small for images | permissions §9 | G-PHO-07 |
| Local generation server | ComfyUI and SD bridges | Post-core | permissions §9 | G-PHO-07 |
| Licence and activation | Every commercial product | Missing | permissions | G-PHO-06 |
| Brush dab engine at pen rate | ParticleShop, procedural brushes | Specified: dab stage, host `splat` | kinds §2.3; compute §4 | — |
| Stroke filter on every stroke tool, still-pen stepping | Lazy Nezumi, ParticleShop | Partial: five tools; no stationary stepping | kinds §2.3 | G-PHO-11 |
| Canvas reads under a brush | Mixer, smudge, particles | Specified: `canvas-read@1` | kinds §3.2 | — |
| Colour state read, write and watch | Colour wheels, mixers | Partial: app `state` commands; no watch topic | apps/photocraft §3; document-api §4 | G-PHO-14 |
| Interactive HUD at the pointer | MagicPicker, brush HUDs | Partial: tool HUD is display-only | ui.md §5.6, §6.1 | G-PHO-14 |
| Guides and grid edits | GuideGuide | Specified: common `guide` nodes | apps/photocraft §3 | — |
| Codecs with ICC bytes, metadata, gain maps, multi-image | AVIF, JXL, WebP, PNG, EXR | Partial: "colour tags" only | kinds §2.6 | G-PHO-12 |
| Layered import into a new document | Exr-IO, ProEXR, stackers, Variables | Partial: importer draft; no new document from a job | kinds §2.6; document-api §11 | G-PHO-15 |
| Batch over files with receipts | Mock-up batchers, exporters, Image Processor | Specified: `batch@1` | kinds §3.2 | — |
| Recorded actions with interaction and conditions | Action bundles, Actions panel | Partial: flat macros | kinds §2.13; document-api §8 | G-PHO-16 |
| Font registration for the session | Fontself | Missing | — | G-PHO-17 |
| Shape-layer and path geometry in PhotoCraft | Fontself, Eye Candy on shapes | Missing: no `vector` family; `geometry@1` not offered by PC | apps/photocraft §3; kinds §3.2 | G-PHO-18 |
| Hardware controllers | Loupedeck, TourBox, Stream Deck | Post-core | permissions §2 | — |
| Scopes on the viewer | Histogram panels | Specified: `taps@1` | kinds §3.2 | — |

## 6 Ranked gaps

Ranked by how many products each one unblocks inside the core, then by size. Post-core permissions and owner calls
rank below core gaps of equal reach. Sizes: S is a contract paragraph and a test, M a new section or service, L a
new subsystem.

### G-PHO-01 Local inference profile too small for photo ML

- **What breaks.** Topaz Photo and Gigapixel, ON1 NoNoise, Resize and Portrait AI, Luminar Neo, Retouch4me (four
  rows), PortraitPro, Perfectly Clear, AKVIS Magnifier, DxO PureRAW, local background removal, ON1 AI masks: 14
  inventory rows blocked, more with a loss.
- **Why.** `inference@1` admits one ONNX file of 128 MiB weights, 512 operators from a list of eleven, 8 billion
  MACs per invocation, tiles only with a proven finite halo, and runs where no GPU is promised. Modern denoise,
  upscale and segmentation networks use normalisation, sigmoid and softmax, attention, pixel shuffle and
  depth-to-space, deconvolution, and weights from 50 MB to several GB. A 256×256 tile of an RRDB-class upscaler costs
  on the order of hundreds of GMACs (our estimate, section 10). The native helper gets no GPU (native §6).
- **Change.** A versioned `inference@2` profile: a wider operator list (normalisation, activations, attention,
  resize modes, pixel shuffle, transposed convolution), GPU execution through the host, a per-invocation budget
  measured in time rather than MACs with cancel, tiling with overlap blending for declared receptive fields, and
  models outside the package archive, downloaded by the host from the package's own signed manifest or picked by the
  user, with digest pinning.
- **Owner chapter.** compute §9; kinds §3.2; engine §3.1 (archive size). **Size:** L.
- **Owner decision.** Whether the host downloads model files for a package (a network action by the host, not the
  plugin), and the largest model it will accept.

### G-PHO-02 Host-computed pixels into a document target

- **What breaks.** Every mask panel (TK9, Lumenzia, Raya Pro), Portraiture's new-layer form, portable frequency
  separation, Blow Up and every upscaler command, stack merges, Exr-IO and ProEXR imports, AKVIS SmartMask.
- **Why.** A guest reads pixels in 4 MiB session chunks (document-api §10) and writes them through a draft of at most
  8 MiB and 1,000 steps. One 24 MP 16-bit mask is 48 MB; a layer at rgba32f is 384 MB.
- **Change.** A transaction operation that names a host plan (or a staged importer buffer) as the source and a layer,
  mask, channel or selection as the target. The host evaluates it at document resolution, tiled, and only the plan
  (≤ 256 KiB) crosses the boundary. Importers stage pixel payloads in host memory, counted against a separate cap.
- **Owner chapter.** document-api §5 and §7.3; compute §3. **Size:** M.
- **Owner decision.** None beyond the staged-payload cap.

### G-PHO-03 Designer page bound to a filter placement

- **What breaks.** Nik, ON1 Effects, Luminar, Exposure, Optics, Dehancer, PortraitPro, AKVIS stroke tools,
  Filter Forge's editor: the most valuable commercial filters.
- **Why.** D35 gives a `workspace` slot and D36 a `dialog` slot for `ui.page`, but nothing opens a page from the
  Filter menu or a smart-filter double-click bound to one placement, holds that placement's draft parameters,
  renders the draft in `Preview`, scopes canvas tools to the preview, or commits on OK.
- **Change.** A filter entry may name its own `ui.page` as its editor; the host opens it in `workspace` or `dialog`
  with a draft handle, routes parameter edits to the draft, renders `Preview` from it, and commits one history state.
- **Owner chapter.** kinds §2.2 and §2.8; ui.md §8. **Size:** S–M.
- **Owner decision.** None.

### G-PHO-04 Selection as a Processor input

- **What breaks.** Nik mask import, AKVIS Retoucher, inpainting, any filter whose result depends on the selected
  area (not just blended by it).
- **Why.** apps/photocraft §4 promises a `selection` input plane; no kind in kinds §2.2 and no extension in §3.2
  provides it, and §3.2 says an extension missing from the list cannot be offered.
- **Change.** A `selection@1` extension on raster kinds: the selection (or a named mask or channel) as a coverage
  input with a declared footprint, re-keyed when it changes.
- **Owner chapter.** kinds §3.2. **Size:** S.
- **Owner decision.** None.

### G-PHO-05 Live preview held by a panel

- **What breaks.** Lumenzia's and TK9's live mask preview, Raya Pro's previews, every panel that shows "what you will
  get" before committing.
- **Why.** `preview@1` applies to `command` only: staged preview while its dialog is open. A docked panel has no
  staged preview.
- **Change.** Extend `preview@1` to `ui.panel` and `ui.page`: the panel opens a preview session, updates staged
  edits, and commits or cancels; the host shows it on the canvas without journaling it.
- **Owner chapter.** kinds §3.2; document-api §5. **Size:** S.
- **Owner decision.** None.

### G-PHO-06 Licence and entitlement

- **What breaks.** Every commercial port: Nik, Topaz, ON1, Exposure, Imagenomic, Retouch4me, Fontself, Dehancer.
- **Why.** No chapter describes how a plugin proves it was bought. Plugins have no network, so online activation is
  impossible; storing a key needs private settings with a stable install id.
- **Change.** An offline licence file the user picks (signed by the vendor, verified by the plugin), an opaque
  per-install id, and later a brokered activation call when `network` exists.
- **Owner chapter.** permissions §6 and §10. **Size:** M.
- **Owner decision.** Yes: whether the host supports paid plugins at all, and how.

### G-PHO-07 Network and local services for images

- **What breaks.** Higgsfield, remove.bg, TinyPNG, Pantone Connect, stock panels, ComfyUI and SD bridges, OpenFill.
- **Why.** `network` and `local-service` are post-core. Their broker caps (256 KiB request, 2 MiB reply, 15 s,
  10 calls a minute) refuse a single image upload or a generation that takes 30 s.
- **Change.** A media upload and download path in the broker (streamed, sized by the user's consent, with progress),
  long-running calls tied to a `job`, and a separate cap profile for image services.
- **Owner chapter.** permissions §9. **Size:** L.
- **Owner decision.** Yes: post-core timing and the caps.

### G-PHO-08 Memory caps against large documents

- **What breaks.** Whole-image warps (Flexify, ViewPoint over 4 MP), deconvolution, patch search, stack merges,
  tone mapping over brackets.
- **Why.** A Processor instance gets 128 MiB, a job 256 MiB, the engine at most 1 GiB (permissions §13). A 24 MP
  layer at rgba32f is 384 MB; apps/photocraft §4 allows whole-footprint entries "with a pixel cap" but no chapter
  says what the cap is or reconciles it with 128 MiB.
- **Change.** Declare the pixel cap (about 4 MP for an input and an output at rgba32f in 128 MiB), let
  whole-footprint entries ask for a larger instance with consent, or give them host-side tiled random access instead
  of a whole buffer.
- **Owner chapter.** permissions §13; compute §3. **Size:** M.
- **Owner decision.** The largest per-instance memory.

### G-PHO-09 Per-placement rasters beyond 16 MiB

- **What breaks.** Painted masks inside Exposure, ON1, Luminar and Optics layers; stroke sets in Coloriage.
- **Why.** Placement data is at most 16 MiB (D32). A painted 24 MP 8-bit mask is 24 MB.
- **Change.** Placement planes: host-owned rasters attached to a placement, saved with it, tiled, painted with host
  brushes, read by the Processor as inputs.
- **Owner chapter.** persistence §2; kinds §1.6. **Size:** M.
- **Owner decision.** None.

### G-PHO-10 Selection, channel and adjustment edits in the image family

- **What breaks.** Portable mask panels, retouch panels outside PhotoCraft, cut-out tools, Exr-IO ID planes.
- **Why.** document-api §7.3 gives the `image` family layers, masks, pixel reads, insert, mask, filter and paint.
  apps/photocraft §3 lists `replace_selection`, `write_mask`, `create_channel`, `create_adjustment` as typed ops,
  which the family does not define.
- **Change.** Add those four, plus `read_selection` and `read_channel`, to §7.3.
- **Owner chapter.** document-api §7.3. **Size:** M.
- **Owner decision.** None.

### G-PHO-11 `paint.brush` scope

- **What breaks.** Lazy Nezumi on lasso, pen, smudge, clone and dodge; ParticleShop's emission while the pen is still;
  rulers edited while painting.
- **Why.** kinds §2.3 attaches the stroke stage to five tools and steps dynamics only on new samples; `interact@1`
  is not offered on brush slots.
- **Change.** Offer the stroke stage on every stroke-driven tool; add fixed-time stepping while the pen is down;
  allow `interact@1` handles for a brush's guides.
- **Owner chapter.** kinds §2.3. **Size:** S.
- **Owner decision.** None.

### G-PHO-12 Still-image codec profile

- **What breaks.** AVIF, JXL, WebP, PNG, EXR plugins, web exporters with HDR.
- **Why.** `io.codec` carries "colour tags", not ICC bytes, EXIF, XMP, orientation, gain maps or multi-image.
- **Change.** Name these in the codec stream info, with sizes.
- **Owner chapter.** kinds §2.6. **Size:** S. **Owner decision.** None.

### G-PHO-13 CMYK, Lab and multichannel layouts

- **What breaks.** Every prepress filter; correct refusal in CMYK documents.
- **Why.** compute §2 and apps/photocraft §4 name `cmyka32f` and `laba32f`; kinds §2.1 says raster buffers are
  `rgba32f`, and no extension lets an entry declare the others.
- **Change.** An `ink-layouts@1` extension (or a manifest field in kinds §2.1).
- **Owner chapter.** kinds §2.1 and §3.2. **Size:** S. **Owner decision.** None.

### G-PHO-14 Colour state and HUD

- **What breaks.** MagicPicker's HUD, Coolorus, Mixer Bars.
- **Why.** No watch topic for foreground and background colour. `ov.hud` (ui.md §5.6) belongs to a tool's overlay
  and shows display widgets only; no slot opens an interactive view at the pointer.
- **Change.** A `colour.changed` topic, and an interactive HUD: a slot that opens a small `ui.panel` at the pointer
  on a shortcut and closes on pick or Escape.
- **Owner chapter.** document-api §4; ui.md §5.6 and §6.1. **Size:** S. **Owner decision.** None.

### G-PHO-15 New document from a command or job

- **What breaks.** Stackers, HDR merges, Variables, print tiling.
- **Why.** document-api §11 lets an entry open a second document but not create one.
- **Change.** `document.create(spec)` in a job or command, returning a handle in the same session.
- **Owner chapter.** document-api §11. **Size:** S. **Owner decision.** None.

### G-PHO-16 Macro schema

- **What breaks.** Action bundles, `.atn` import, Actions panel parity.
- **Why.** `asset.macro` has recorded answers (D18) but no interactive steps, stops, conditions or nested macros.
- **Change.** Add them to the macro schema.
- **Owner chapter.** kinds §2.13; document-api §8. **Size:** S. **Owner decision.** None.

### G-PHO-17 Session font registration

- **What breaks.** Fontself's "type with it now".
- **Change.** A host service to register a font file for the session, behind consent.
- **Owner chapter.** None yet. **Size:** S. **Owner decision.** Yes: fonts are system state.

### G-PHO-18 Shape-layer geometry in PhotoCraft

- **What breaks.** Fontself vector glyphs, effects on shapes that follow the outline.
- **Why.** PhotoCraft exposes no `vector` family and `geometry@1` does not list PhotoCraft as a host.
- **Change.** Offer `geometry@1` in PhotoCraft and read-only `vector` family nodes for shape layers.
- **Owner chapter.** apps/photocraft §3; kinds §3.2. **Size:** S. **Owner decision.** None.

### Contradictions in the design

1. **Where the stroke stage runs.** kinds §2.3 makes `paint.brush` a Processor (pure compute, no host calls);
   apps/photocraft §4 "Brush engines" says the stroke stage "runs in the session context".
2. **Buffer layouts.** kinds §2.1 says raster buffers are `rgba32f`; compute §2 and apps/photocraft §4 offer
   `cmyka32f` and `laba32f` to entries "that list them", with no extension or field to list them in.
3. **The selection input.** apps/photocraft §4 ("Alpha and selection") and its Selections table promise a `selection`
   input plane in `coverage8` or `coverage32f`; kinds §2.2 and the §3.2 list provide no such input.
4. **Typed image operations.** apps/photocraft §3 lists `replace_selection`, `write_mask`, `create_channel` and
   `create_adjustment`; document-api §7.3 does not define them.
5. **Passive overlays used for interaction.** apps/photocraft §8 maps ON1's mask brush (PC008), Lazy Nezumi's guides
   (PC068), Lumenzia's preview (PC052) and MagicPicker's HUD (PC063) to `ui.overlay`, which is passive and takes no
   hits (kinds §2.8; ui.md §5.3).
6. **Dialogs.** apps/photocraft "Spine change requests" item 2 and §5 treat dialogs as `ui.panel` and `ui.param` in a
   dialog slot; D36 and kinds §3.2 make a dialog a `ui.page` in the `dialog` slot.
7. **Whole-footprint entries.** apps/photocraft §4 allows whole-image entries "with a pixel cap"; permissions §13
   gives a Processor instance 128 MiB, which holds one 8 MP rgba32f buffer (4 MP with input and output), and no
   chapter states the cap.
8. **Buildable counts.** apps/photocraft §8 ("All 100 rows") counts 90 rows buildable at L0–L3 and 7 not buildable,
   and says the ML rows (PC001, PC006, PC007, PC018, PC021, PC099) are "buildable on the inference service path
   first". Under compute §9 and the `inference@1` profile they are not (G-PHO-01), and VRAM-heavy models cannot move
   to the native helper, which gets no GPU (native §6). This file counts 24 Blocked rows.


## 7 Author experience

Five of the hardest products, as their authors would meet the design today. Blunt, because the design is not built.

**Nik Collection.** The filters themselves port well: colour-similarity weights, blurs, curves and grain are host
kernels, and a recipe of effects is `nest@1`. The author then hits the wall that defines the product. There is no
way to say "Filter › Color Efex opens my workspace page, bound to this smart filter, with a preview of my draft".
Without G-PHO-03 they can ship sliders on a generated page and lose the editor, the preset rail with live thumbnails
and the point editing that users buy Nik for. Control points as a `Custom<T>` list are fine; mask import from the host
selection is impossible (G-PHO-04). Licence activation has nowhere to live (G-PHO-06). Expect a rewrite of the UI
layer in our widget model; nothing of the existing UI carries over, which is true of any port.

**Topaz Photo.** The author cannot ship. Their models are gigabytes, use operators outside the eleven allowed, and
need a GPU with 6 GB or more. The `inference@1` profile caps weights at 128 MiB and work at 8 billion MACs per call;
the package archive caps at 512 MiB; the native helper gets no GPU. Even a compliant small model would need tiles
with a proven halo, while their networks have receptive fields in the hundreds of pixels. The honest answer today
is "not on this platform" until G-PHO-01 lands, and then they still need host-downloaded model files and a licence.

**ON1 Effects.** Thirty filters as a nested stack is a good fit for `nest@1` and the graph path, and per-filter masks
and blend modes map to plan nodes. Three things break. Brushed masks at full resolution do not fit 16 MiB of
placement data (G-PHO-09). The one-window editor needs G-PHO-03. The AI masks and generative tools need G-PHO-01.
An ON1 author would ship a reduced product: the stack with parametric masks only, on a param page, which is a
different product from the one they sell.

**TK9.** The panel's logic is small; the heavy work is host channel arithmetic. On PhotoCraft the author writes
app-specific code against `image.calculations`, `select.loadLuminosity` and `channel.new`, which works only in
PhotoCraft, and accepts that the portable `image` family cannot do any of it (G-PHO-10). The live preview of a mask
before it is made has no contract outside a command dialog (G-PHO-05), and computing a mask in the guest and writing
it back is capped at 8 MiB per transaction (G-PHO-02), about a third of one 24 MP 8-bit mask. Users of 16-bit
and 32-bit files will notice first.

**Lazy Nezumi.** The best fit of the five. A stroke stage with ordered state, pressure and tilt is exactly what the
author needs, and it runs at pen rate without an OS hook, which is better than today. Two limits hurt: the stage is
offered in five tools only, so stabilised lassos, pens and smudges are gone (G-PHO-11), and guides cannot be dragged
while painting because overlays are passive and brushes have no `interact@1`. The author must also learn which
context the stage runs in, because two chapters disagree (section 6, contradiction 1).

## 8 What we should build first to prove this ecosystem

1. **A film-look suite with its own designer page** (Exposure, Dehancer and FilmPack shape). `raster.effect` plus a
   `ui.page` in `workspace` with `Preview`, used from the Filter menu and as a smart filter, at 8, 16 and 32-bit,
   refusing CMYK honestly. Proves G-PHO-03, the smart-filter round trip and the GPU path for halation and grain.
2. **A luminosity-mask panel** (TK9 and Lumenzia shape). Live mask preview from the panel, masks from host plans
   written straight into channels and layer masks, one undo step, 16 and 32-bit. Proves G-PHO-02, G-PHO-05 and
   G-PHO-10, and measures a 50 MP document.
3. **A small local denoiser, then a widened profile** (NoNoise and Topaz shape). First the best model that fits
   `inference@1`, measured on a 50 MP file; then the same model under a draft `inference@2` on the GPU. Proves or
   kills G-PHO-01 with numbers instead of argument.
4. **A stabiliser and a particle brush** (Lazy Nezumi and ParticleShop shape). Stroke and dab stages at pen rate,
   stationary emission, replay without double processing, guides edited in place. Proves G-PHO-11 and settles
   contradiction 1.
5. **A layered EXR importer and an AVIF exporter with a web-export job** (Exr-IO and Layer Exporter shape). Proves
   bulk pixel import (G-PHO-02), new documents (G-PHO-15), ICC bytes and metadata (G-PHO-12) and `batch@1`.

The app plan's five (apps/photocraft §9) are Glow, an Invert port, a luminosity-mask panel, a brush pack with a
stabiliser, and an export job. Those prove the plumbing: one package across apps, the kernel path, legacy parity.
They do not touch the three things that decide whether Photoshop's best-selling plugins can move: a designer page,
local ML and pixel-sized writes. Glow and Invert are worth keeping as gates, but they should not use two of the five
slots.

## 9 Sources

All read on 12 December 2026.

Overviews and lists:

- https://www.creativebloq.com/photoshop/best-photoshop-plugins-912722
- https://petapixel.com/best-plugins-photoshop-lightroom/
- https://borisfx.com/blog/12-best-ai-plugins-for-photoshop-in-2025/
- https://designshack.net/articles/inspiration/best-photoshop-actions/

Products:

- https://docs.topazlabs.com/topaz-photo/system-requirements
- https://docs.topazlabs.com/topaz-photo/plugins/photoshop-and-photoshop-elements
- https://docs.topazlabs.com/topaz-photo/supported-cameras
- https://docs.topazlabs.com/topaz-gigapixel/plugins/photoshop
- https://community.topazlabs.com/t/education-topaz-photo-ai-app-disk-size/86436
- https://community.topazlabs.com/t/education-what-is-the-largest-image-size-topaz-ai-can-handle/41554
- https://nikcollection.dxo.com/whats-new
- https://www.digitalcameraworld.com/tech/software/dxo-nik-collection-8-review
- https://www.dxo.com/dxo-viewpoint/
- https://support.skylum.com/about-luminar-neo/luminar-neo-with-other-software/luminar-neo-with-adobe-photoshop
- https://fixthephoto.com/use-luminar-neo-with-adobe-photoshop.html
- https://www.imaging-resource.com/articles/portraiture-3-review
- https://community.adobe.com/questions-712/does-anyone-use-portraiture-3-in-during-a-photoshop-action-1074867
- https://retouch4.me/retouchplugins
- https://raw.retouch4.me/raw/24
- https://goodlight.us/writing/tk9/tk9.html
- https://goodlight.us/writing/tk9/TK9-v4-release-notes.pdf
- https://apalmanac.com/post-production/tony-kuypers-luminosity-masking-plugin-gets-upgraded-to-tk9-181816
- https://gregbenzphotography.com/lumenzia
- https://gregbenzphotography.com/lumenzia-releasenotes
- https://gregbenzphotography.com/luminosity-masking/custom-luminosity-masks-with-lumenzia-v11-7
- https://gregbenzphotography.com/luminosity-masking/32-bit-hdr-with-lumenzia-v11/
- https://digital-photography-school.com/luminosity-masks-with-lumenzia/
- https://www.digitalcameraworld.com/reviews/exposure-x7-review
- https://support.exposure.software/hc/en-us/articles/200144145-Plug-in-grayed-out-in-Filter-menu
- https://www.on1.com/blog/introducing-the-new-on1-effects-2025-your-photos-your-style-now-available/
- https://www.on1.com/effects
- https://petapixel.com/2018/05/07/infinite-color-i-created-a-smart-color-grading-tool-for-photoshop/
- https://fstoppers.com/review/fstoppers-review-infinite-color-panel-246208
- https://retouchingacademylab.com/br-uxp/
- https://fstoppers.com/originals/how-retouching-academy-beauty-retouch-panel-improved-my-workflow-71391
- https://help.fontself.com/making-fonts/create-a-vector-font-in-photoshop-step-by-step
- https://www.fontself.com/photoshop
- https://allthings.how/?p=11515
- https://alternativeto.net/software/lazy-nezumi/about
- https://product.corel.com/help/ParticleShop/540244958/Main/EN/Documentation/ParticleShop-faq.html
- https://exchange.adobe.com/apps/cc/106323/photo-effects
- https://cgpress.org/archives/coolorus_2_0.html
- https://digitalproduction.com/2026/10/14/magicpicker-10-color-areas/
- https://guideguide.me
- https://www.smashingmagazine.com/2016/11/enhancing-grid-design-guideguide-plugin-photoshop-illustrator/
- https://www.remove.bg/photoshop/help
- https://www.remove.bg/help/a/how-to-use-remove-bg-for-adobe-photoshop
- https://www.producthunt.com/products/lassocut?launch=lassocut
- https://github.com/AbdullahAlfaraj/Auto-Photoshop-StableDiffusion-Plugin
- https://higgsfield.ai/plugins/photoshop
- https://higgsfield.ai/photoshop-plugin
- https://www.freepik.com/blog/customize-3d-based-mockups-in-photoshop-with-mockup-baker
- https://community.adobe.com/t5/photoshop-ecosystem-discussions/batch-replace-smart-object-for-mockups/m-p/14182411
- https://www.producthunt.com/posts/layerwebp
- https://www.hdrsoft.com/download/bundle.html
- https://www.heliconsoft.com/heliconsoft-tutorial/helicon-focus-photoshop-lightroom-integration
- https://mcpactions.com
- https://www.filterforge.com
- https://www.softpedia.com/progChangelog/Filter-Forge-Changelog-69119.html
- https://dehancer.com/shop/pslr
- https://blog.dehancer.com/system-requirements/adobe-photoshop-lightroom-classic-capture-one-affinity-plugin-for-windows
- https://github.com/webmproject/WebPShop

Host behaviour:

- https://helpx.adobe.com/photoshop/using/whats-new/2025-6.html
- https://gregbenzphotography.com/photoshop/photoshop-now-natively-supports-avif-for-50-smaller-files-than-jpg
- https://community.adobe.com/t5/photoshop-ecosystem-discussions/native-support-for-webp-format-needed-in-photoshop/m-p/14896024
- https://blog.adobe.com/en/publish/2025/09/25/photoshop-beta-expands-generative-fillmore-ai-models-more-possibilities
- https://bfl.ai/blog/flux1-kontext-now-in-adobe-photoshop-powering-every-pixel
- https://letsdatascience.com/news/adobe-ships-photoshop-277-with-on-device-ai-a0ebef12
- https://helpx.adobe.com/photoshop/desktop/save-and-export/export-files-to-different-formats/generate-image-assets-from-layers.html
- https://developer.adobe.com/photoshop/uxp/2022/ps-reference/media/executeasmodal (read for behaviour only: a panel
  can group many steps into one history state)
- https://community.adobe.com/t5/photoshop-ecosystem-discussions/filter-gallery-is-greyed-out-in-photoshop/td-p/9810880

Inventory rows not re-read beyond their TSV source links: Flaming Pear, AKVIS, Cutterman, Exr-IO and the remaining
filter vendors; their facts here come from those rows and general knowledge, and are listed in section 10 where they
matter.

## 10 Unverified

- Topaz: the 6 GB VRAM minimum comes from a staff forum post; the 9 GB models folder from one user's report; the
  32,000 px and 600 % limits from related Topaz products, not confirmed for Topaz Photo.
- Retouch4me system requirements were read from a sample page, not a requirements page; no model sizes are
  published.
- Portraiture 4 details: the sources found describe versions 2 and 3.
- Nik: whether control points survive in smart filters in every tool, and how much of Nik runs on the GPU.
- Exposure X7: smart-object support was read from one review and a support page about greyed-out menus.
- ON1 Effects 2026: smart-filter behaviour and which features need the MAX edition were read from 2025 pages.
- Infinite Retouch (PC057): no source found; classified from its inventory row.
- Coolorus: no UXP release found; the current state of the product is unknown.
- remove.bg: the closure of the self-service API and plugins on 1 December 2026 is a competitor's claim.
- Lazy Nezumi: smoothing algorithms are described from third-party pages, not the vendor's.
- ParticleShop: pen handling while the pen is still, colour pickup from the canvas, and whether a release newer than
  1.2.0 exists.
- Higgsfield: the tool list differs between the vendor's two plugin pages.
- Dehancer: version numbers, the full list of GPU back ends and the count of film profiles.
- Bulk Mockups Filler and similar batchers: features are from community threads, not vendor documentation.
- Photomatix and Helicon Focus: the exact form of their Photoshop integration (plugin, export script or round trip).
- Filter Forge: whether filters mask their result by the host selection themselves.
- Fontself: how Photoshop picks up a generated font without an install step.
- Auto-Photoshop-StableDiffusion: archived status and the state of its forks.
- Background-removal model sizes (40 to 180 MB) come from public model cards of common segmentation networks, not
  from any product.
- AKVIS Sketch and Noise Buster: whether current versions have AI modes, which would move them to Blocked.
- Our own arithmetic, not measured: pixel sizes (for example 384 MB for a 24 MP rgba32f layer, 2.7 GB for 20 layers
  of 4K rgba32f), the 4 MP whole-footprint ceiling, and the RRDB-class upscaler cost of hundreds of GMACs per 256²
  tile.
