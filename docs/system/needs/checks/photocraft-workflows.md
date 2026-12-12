# PhotoCraft workflow checks

12 December 2026 · Pass 11 · [PhotoCraft](../../apps/photocraft.md) · [Image operations](../../document-api.md#73-image) · [SDK](../../sdk.md)

The left column preserves the names and tasks from the [inventory](../../../redesign/apps/photocraft.tsv).
Treat them as recreation targets. The [product fact check](photo.md#2-product-facts-checked) scopes the evidence.
In particular, F03 separates same-size filtering from enlargement. F10 leaves the native skin mask unverified.
F21 treats stationary emission as a stress case. F24–25 distinguish import-time mask generation from an ID
picker. F34–35 separate a manual frequency split from a launcher. PC082 concerns image compression.
Keep other product details unverified unless the [operation study](../photo-ops.md) and its review identify
a supporting manual. These proposed tests establish neither current availability nor host qualification.
Count the [28 product rows](../../apps/photocraft.md#82-the-checked-rows) separately.

## Reading a test

- **Effect** means `raster.effect` on a bound target in Filter or Smart Filters. Filter writes through the
  host once. For Smart Filters, save the placement, data, seed and exact rendition. Reopen with the entry
  disabled, keep its row inert and block final output without a matching rendition or the required warning.
  For a filter, its page uses the bound designer. Cancel discards the draft. A panel stages on its own mount. The host
  rechecks the initiating entry and every separately invoked command.
- **R**, **M**, **E** and **F** mean scoped `document.read`, `media.read`, `document.edit` and `files`.
  A session pixel read uses `cx.pixels` or `cx.stats` over the indicated projection. Resolve IDs at the captured
  revision. Use `cx.render` or a complete `RasterWriter` to produce a sealed image for each edit. Recheck
  target, locks, source, mask, selection epoch and [grants](../../permissions.md) at commit. A failed draft
  produces no history. Undo the run as a group. Reopen native pixels, layers and masks with no package.
  Tool or colour state changes require an admitted user action and have their own lifetime.
- **Model** requires the [local inference checks](model-contract.md#workflow-checks) on the exact consumer,
  pinned graphs, preprocessing, intermediates, output grid and device. No default CPU or helper substitution.
  Declare any derived people data and enforce D97. Keep temporary face regions private. No graph here is
  qualified. Compare tiles against a whole-image reference including fractional alpha and highlights.
- **Import**, **export** and **codec** mean the corresponding `io.*` entries. The chosen source, import
  draft and staged output grant only the operation's own access. F applies to extra picked inputs,
  folder access or a saved location. A host export picker gives the guest no path or file grant.
  Use [limits](../../limits.md) on every route, including 4 MiB file reads, 64 MiB session tile reads,
  4,096 projected rows or 1 MiB per page, 512 handle rows and 1,000 steps per draft. Limit inline data to
  8 MiB per interactive draft or 64 MiB per Job unit. Bound each Job unit and revalidate
  on resume. Preserve old output on failed all-or-none publication. For per-item delivery, retain the
  receipts for completed files. Undo of a document never retracts delivery. Reconcile unknown outcomes
  before retry. **Closed** marks an excluded route even when a narrower local task remains.

## Operations behind the tests

Follow [SDK family calls](../../sdk.md#77-family-calls) and the [typed image targets](../../document-api.md#image-targets-and-planes).
For example, PC015 and PC021 issue `new_layer` with a source. PC015 attaches coverage with `write_mask`
to that draft result. PC052–054 distinguish `plane` and a media read, `new_channel`,
`replace_selection`, and `new_adjustment` followed by `write_mask`. PC089 uses `contents` and
`uses` before `replace_contents`. PC062, PC087 and PC088 need [private work](../../document-api.md#private-image-work)
on approved inputs. For PC068 and PC074 compare [brush stages](../../sdk.md#56-paintbrush) with the
[pointer tool](../../sdk.md#513-toolpointer). Only the latter captures a gesture target. For PC086–087
check the [macro step list](../../tooling.md#macros) against each destination offer.

## Filters, models and retouching

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| PC001 Topaz Photo AI (Topaz Labs) · One-pass denoise, sharpen and upscale of a photo layer from the Filter menu | Effect, Job RME, model | Compare denoise then sharpen on the bound grid with a separately invoked enlargement. Stage one enlarged layer and mapped mask in the working profile. Cancel after upscaling and require unchanged canvas and history. |
| PC002 Topaz Gigapixel (Topaz Labs) · Enlarge an image 2-6x before print | Job RME, model | Render at 2× and 6× from the same source. Check each dimension, print resolution, scratch and undo space before resize. A new grid cannot resample the enlarged pixels again. |
| PC003 Nik Collection (DxO) · Control-point local adjustments, B&W conversion and film looks applied as smart filters | Effect M for saved alpha, page, command RME | Save each point, radius, local mask and recipe under its placement. Reorder two similar looks, reopen monochrome and adjust one point. Compare selection import with changing the active selection later. |
| PC004 DxO FilmPack · Apply analog film emulation and grain to a photo | Effect, asset.lut | Apply the stock lookup before seeded grain. Reopen the same placement with different tile boundaries and require the same grain at the same coordinate. |
| PC005 DxO ViewPoint · Correct keystone and volume deformation in architecture and wide-angle shots | Effect, page, command RME | Map line handles through the placement for keystone and volume correction. Reject a singular quadrilateral. Crop on a private derivative. A live placement cannot change grid. |
| PC006 DxO PureRAW · Denoise and demosaic raw files before they are opened in the editor | Codec, RAW effect, model | Decode an approved source to a named mosaic. Bind levels and phase before denoise. Check linear RGB and profile after host demosaic. Replacing that demosaic remains open. Reject a preview-only input. No inference call from the decoder. |
| PC007 Luminar Neo (Skylum) · AI sky replacement, relight and portrait tools on a layer | Effect, page, Job RME, model | Bind a packaged sky, relighting depth and portrait matte separately. Change the sky during preview and require a fresh result. Refuse a missing graph before adding the masked layer. |
| PC008 ON1 Effects · Stack filters with per-filter masks and blend modes in one dialog | Effect, page, pointer tool RME for native masks | Bind repeated child filters by instance and compare two different blends. Require separately addressable painted masks for each child. A shared stack mask or a blob cannot supply native per-child brush edits. |
| PC009 ON1 Resize AI · Upscale and tile for large-format print | Job RME, model | Enlarge a print spanning multiple sheets. Compare the duplicate overlap strips and the final partial sheet against one continuous output. Refuse insufficient space before adopting any resize. |
| PC010 ON1 NoNoise AI · Remove luminance and colour noise with live before/after | Effect, page, model | Compare luminance and colour denoise on a split preview at identical zoom, origin and quality. Changing a model invalidates both the processed half and its final cache. |
| PC011 ON1 Portrait AI · Face-aware skin smoothing and eye/teeth retouch | Job RME, page, model | Show two faces with different eye and skin settings. Bind each region to its detection snapshot. A reordered detection list must never transfer a teeth correction to the other face. |
| PC012 Exposure (Exposure Software) · Film stock looks with bokeh, light leaks and grain | Effect, page, asset.preset | Save a stock, focus plane, leak orientation and grain seed. Reload with the same source and test a bright edge at the bokeh boundary. Report a missing overlay instead of dropping it. |
| PC013 Blow Up (Exposure Software) · Sharp enlargement for print | Command RME | Stage a print resize with an author resampler. Compare a diagonal edge at final resolution. One undo must restore both samples and original image dimensions. |
| PC014 Eye Candy (Exposure Software) · Bevel, chrome, fire and glass effects on text or shapes | Effect, command RME | Derive bevel and glass from glyph alpha. Emit fire or chrome to a separate layer. Test a hole in a letter through a half selection and keep the source text editable. |
| PC015 Portraiture (Imagenomic) · Skin smoothing with auto skin-tone mask | Effect, command RME | Derive coverage from tone and detail scales. Compare a masked new layer with the smart result. Refuse mask attachment and check that no unmasked layer survives. The separate 3.4 preview pick remains unbound. |
| PC016 Noiseware (Imagenomic) · Noise reduction with profiles | Effect, asset.preset | Resolve a noise profile against camera and input layout. Switch profiles with equal display names. Require distinct denoise results and refuse incompatible profile channels. |
| PC017 Realgrain (Imagenomic) · Film grain and tonal emulation | Effect | Key tone response and grain by seed and absolute pixel. Compare offset crops with the matching full-image rectangle under a different worker order. |
| PC018 PortraitPro (Anthropics) · Slider-driven face reshaping and makeup | Effect, page, model | Edit one detected landmark under zoom and warp the makeup mask with the face. Reject a folded mesh or a stale face result after the layer changes. |
| PC019 Perfectly Clear (EyeQ) · Automatic exposure, colour and skin correction for batches | Effect, macro, batch | Measure exposure per item and replay colour and skin correction headlessly. Process dark and bright inputs in both orders. No statistics or unsupplied prompts may carry between files. |
| PC020 Optics (Boris FX) · Cinematic lens flares, light rays and film looks | Effect, page, command RME | Place flare origin, rays and colour look on a bright source. Return an isolated Screen layer. Compare to a reference composite and cancel on device loss without a partly written layer. |
| PC021 Retouch4me Heal · Auto-remove blemishes while keeping skin texture | Job RME, model | Predict a repair on the selected layer and adopt it above that layer. Compare untouched skin texture outside the repair. Refuse insertion if the layer was replaced. |
| PC022 Retouch4me Dodge & Burn · Even skin light and shadow automatically | Job RME, model | Write the correction into a Soft Light layer. Check that neutral grey leaves the base unchanged in the selected blend space. Reject an unavailable blend before insertion. |
| PC023 Retouch4me Frequency Separation · Split skin into texture and tone layers | Panel, command RME | Split tone and detail manually, with a separate three-band case. Group editable results in order. Recombine to the source within the promised precision and undo once. No model required. |
| PC024 Retouch4me Panel · Launch the vendor's AI filters from one docked panel | Panel R | List only available local commands on layer change. Require each command's own access. Deny one and verify no launcher pixel read or cloud fallback. Keep PC023 separate. |
| PC025 Neat Image · Profile-based noise reduction from a picked flat patch | Effect, page, Job RM | Pin a chosen flat patch and retain its measured profile with the source stamp. Reject an empty or textured patch and remeasure after the upstream pixels change. |

## Sampling and generated effects

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| PC026 Focus Magic · Recover detail from out-of-focus or motion-blurred photos | Effect | Declare the full deconvolution support for defocus and directional blur. Test a kernel reaching past 256 px across a tile join. Refuse an over-budget footprint before visible output. |
| PC027 Flood (Flaming Pear) · Add a water surface with waves and reflection | Effect, page | Move a horizon across a tile boundary. Sample the reflected source beyond the destination tile with declared reach. A cropped preview must keep the same waterline and wave phase. |
| PC028 Flexify (Flaming Pear) · Reproject equirectangular panoramas into other projections | Effect, Job RME | Test a panorama seam and both poles with whole-source sampling. Exhaust the span budget and require a bounded remap or refusal. Use a separate Job for a different output grid. |
| PC029 LunarCell (Flaming Pear) · Generate planets and textures from noise | Generator, command E | Bind a seeded raster.generator as a fill, or generate a new pixel layer. Deny source reads and compare planet and texture outputs across tile splits. |
| PC030 India Ink (Flaming Pear) · Convert photo into halftone or dither patterns | Effect | Test screen angle and dither phase on grayscale and indexed inputs. Require a supported layout or reviewed conversion. Never treat a palette index as luminance. |
| PC031 Filter Forge · Build and apply node-graph filters and seamless textures | Effect, generator, page | Save a bounded graph with stable child controls and local presets. Compare wrap edges. Reject cycles before preview. Remote library access and arbitrary live material map outputs remain unavailable. |
| PC032 AKVIS Sketch · Turn a photo into pencil or charcoal drawing | Effect, page | Compare pencil and charcoal at final scale with long strokes crossing tiles. Cancel during the last band. Keep the previous layer and preset intact. |
| PC033 AKVIS OilPaint · Oil-painting effect with stroke direction hints | Effect, page | Bind direction hints to image coordinates and interpolate the stroke field across tiles. Change preview scale and require the same turn at each hinted point. |
| PC034 AKVIS Coloriage · Colourise B&W photos from rough colour strokes | Effect, page, pointer tool | Store coloured strokes as bounded placement data. Reopen and remove one colour hint without losing the others. Reject an oversized stroke list before committing. |
| PC035 AKVIS Retoucher · Restore scratches and fill defects | Effect | Use selection coverage as the defect map. Test an absent selection, an active zero plane and a feathered scratch. A half edge receives the host blend once. |
| PC036 AKVIS SmartMask · Cut out objects with keep/drop strokes | Page, pointer tool, command RME | Resolve keep and drop strokes against the same source. Offer separate selection and mask destinations. Deny the mask write and verify that no selection is substituted. |
| PC037 AKVIS LightShop · Add light, glow and star effects | Effect, command RME | Place stars in image space and stage glow on its own transparent layer. Test the outer halo across the image edge and verify an unchanged source on undo. |
| PC038 AKVIS HDRFactory · Single-image and bracket HDR tone mapping | Effect, Job RME | Tone-map one float layer separately from aligning several approved exposures. Retain values above white in the merged layer. Reject a missing bracket before committing. |
| PC039 AKVIS Magnifier · AI upscale and resize | Job RME, model | Run a model with a fixed enlargement factor, then meet the requested final size explicitly. Test odd input dimensions and the final cropped model tile for a one-pixel shift. |
| PC040 AKVIS Noise Buster · Denoise with separate luma/chroma | Effect | Process lightness and chroma separately under the declared Lab layout. Hold lightness fixed for the chroma test. Refuse an unknown white point or implicit RGB conversion. |
| PC041 Harry's Filters (The Plugin Site) · Free collection of fun distortion and colour effects | Effect | Register distinct distortion and colour entries. Disable only the distortion and verify that its saved placement stays missing and the other filter remains editable. |
| PC042 Plugin Galaxy (The Plugin Site) · Many effects with random preset exploration | Effect, page | Randomise two presets with a recorded seed. Cancel the second preview and reopen the first. Confirm that unrelated entries retain their own parameters. |
| PC043 ColorWasher (The Plugin Site) · Colour correction and white balance in one dialog | Effect, page, command RM | Sample a chosen neutral patch in the document profile. Change proofing while picking and require unchanged white balance. Refuse ungranted composite sampling. |
| PC044 FocalBlade (The Plugin Site) · Edge-aware sharpening with masks | Effect, page | Preview edge coverage independently of sharpened colour. Compare a fine diagonal through overlapping tiles and verify the mask has no second attenuation on apply. |
| PC045 LightMachine (The Plugin Site) · Fix lighting, shadows and highlights | Effect | Lift shadow detail and protect highlight texture. Compare the same bright object in adjoining tiles. A local statistic must not become a per-tile global exposure. |
| PC046 ColorStyler (The Plugin Site) · Colour-grading looks and photo filters | Effect, asset.preset | Apply two looks with different settings and reset just one. Test preset type mismatch before any change to the placement. |
| PC047 Fractalius (Redfield Plugins) · Fractal glow artwork from photos | Effect | Bound the fractal iteration count and support radius. Cancel a costly CPU pass after preview. Never publish a low-iteration draft as the final render. |
| PC048 Mehdi Plugins · Free classic filters (kaleidoscope, wavy, sorting) | Effect | Compare kaleidoscope seams, wave displacement bounds and a sorted row crossing several tiles. Require whole-row support or refuse sorting. A finite halo alone cannot order the row. |
| PC049 Cybia Plugins · Free mosaic, bubble and noise filters | Effect | Anchor mosaic cells, bubbles and seeded noise to a common canvas origin. Test a nonzero region whose first pixel splits a cell. Cropping cannot restart the pattern. |
| PC050 Richard Rosenman plugins · Advanced depth-of-field blur using a depth map | Effect M | Bind an explicit depth layer or auxiliary channel by identity and scale. Change only the depth source and expect a new blur. Refuse a missing plane instead of choosing alpha. |

## Panels, colour and brushes

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| PC051 3D LUT Creator · Build colour-grade LUTs and apply them in the editor | Command REF, asset.lut | Parse the picked cube with domain and dimension checks. Create a typed Colour Lookup adjustment and compare ramp endpoints. A 1D shaper needs an explicit binding or conversion before claiming 3D lookup equivalence. |
| PC052 Lumenzia (Greg Benz) · Build luminosity, zone and colour masks with live preview | Panel, command RME | Compute zone, colour and luminosity ranges over admitted channels. Repeated slider edits replace one private preview. Test a float mask on a fresh adjustment and refuse a stale brush target. A live preview cannot be stamped as committed pixels. |
| PC053 TK9 (Tony Kuyper) · Generate luminosity, hue, saturation and edge masks plus actions | Panel, command RME, macro | Save hue, saturation, edge and luminosity masks as named alpha planes. Reload with polarity intact, replay one mask step, and require a separate tonal-range setter. A baked mask loses split thresholds. |
| PC054 TK Lum Mask (Tony Kuyper) · Beginner luminosity-mask panel | Panel, command RME | Select a luminance interval, then apply a layer mask. Switch layers between actions and require a new target check. An all-black mask cannot be interpreted as absent. |
| PC055 Raya Pro (Jimmy McIntyre) · Luminosity masks, exposure blending and finishing | Panel, Job RME | Align bracket layers by identity, attach individual exposure masks and replay finishing on the intended group. Reorder two equally named inputs and reject an obsolete recipe. |
| PC056 Infinite Color (Infinite Tools) · Randomised colour-grade stacks of adjustment layers | Panel, command RE | Save the grade seed and build ordered, editable adjustment layers in a group. Verify curves and hue settings after reopen. Require concrete schemas for balance, selective colour and mixer before accepting those steps. |
| PC057 Infinite Retouch (Infinite Tools) · Configurable retouch workflow buttons | Panel, macro, command RE | Bind each button to a typed step and user-selected brush preset. Remove the preset and fail before creating the retouch layer. Panel access cannot authorize the step. |
| PC058 Infinite Unify (Infinite Tools) · Gradient-map based tone and colour equalising | Panel, command RE | Create a gradient map from ordered tone stops and apply a supported blend. Test coincident stops and preserve the prior native adjustment on invalid interpolation. |
| PC059 Beauty Retouch panel (Retouching Academy) · Frequency separation, dodge & burn setups and visual aids | Panel, command RME | Group a frequency split and masked dodge and burn pair. Switch brush on a user action. Keep aids in a private preview or require an explicit export exclusion. Visible helper layers can contaminate delivery. |
| PC060 Profileschool Retouching Panel · One-click 8/16-bit frequency split, D&B and white balance | Panel, command RME | Compute detail with depth-specific subtraction and neutral offsets, then apply a white balance correction. Recombine near-black and near-white 8- and 16-bit samples. Check unclipped intermediate precision. |
| PC061 Retouching Toolkit · Retouch helpers for skin, colour and checks | Panel, command RE | Invoke an admitted skin or colour setup and toggle a check layer by captured ID. Decline an unavailable action without running a similarly named command or editing another group. |
| PC062 Web Sharp Pro (Greg Benz) · Resize, sharpen, frame and export for web and HDR formats in batch | Job RMEF, export, codec | On a private flattened derivative resize, sharpen and frame before encoding. Compare HDR highlights and profile across offered encoders. An unsupported output must leave the source untouched and report its own result. |
| PC063 MagicPicker (Anastasiy) · Colour wheel and HUD picker for painting | Panel, state | Watch and change foreground or background on a user pick. Change the active colour in another view and check refresh. A passive overlay cannot supply an interactive wheel at the cursor. |
| PC064 Coolorus · Painter-style colour wheel with gamut mask | Panel, state R | Clip picks to a gamut mask and convert under the active profile. Change profiles with the wheel open and require recomputation. Check an out-of-gamut Lab pick before setting foreground. |
| PC065 Mixer Bars UXP · Blend two colours into bars to pick intermediate tones | Panel, state R | Read the named swatch catalogue and interpolate bars in the chosen colour space. Pick both endpoints and a midpoint. Refuse a stale swatch ID after catalogue replacement. |
| PC066 Pantone Connect · Find and add brand spot colours to swatches | Panel, command REF, asset.palette | Parse a selected local book and create a named spot channel with ink and solidity. Test two identical names with different inks. Package palettes cannot edit the user's library. Online lookup is closed. |
| PC067 Datacolor Spyder · Calibrate the display and install an ICC monitor profile | Host, closed | Leave device measurement, OS profile installation and display selection to the host or OS. Switch monitors and confirm display correction cannot be baked into exported working pixels. |
| PC068 Lazy Nezumi Pro · Stabilise and shape brush strokes (smoothing, rulers, perspective) | Brush, pointer tool, overlay | Smooth pressure and positions in the stroke stage. Compare split and unsplit batches through a perspective guide. A stationary rope can emit no samples. Guide edits require a separate tool and no global interception. |
| PC069 Brusherator · One-click brush and tool preset grid | Panel, state, macro | Resolve brush and tool presets separately and check the offered tool command before replay. Remove a preset and require a visible unavailable cell. Active brush access grants no tool switch or general action playback. |
| PC070 Kyle T. Webster brushes · Install painting brush packs | Host, asset.brush | Convert a chosen pack through the supported reader and preview each sampled tip and pressure curve. A truncated member must never install a partial brush under an existing identity. |
| PC071 Grutbrushes · Install textured painting brushes | Host, asset.brush | Verify texture scale and sample a two-tip stroke. Require an explicit dual-brush mapping or report the lost second tip during import. Keep the previous preset if declined. |
| PC072 RetroSupply brushes and textures · Vintage texture brushes and overlays | Host, asset.brush, asset.pattern, command E | Install tip and pattern independently, then add a chosen texture overlay to a new layer. Disable the package and verify the already adopted pixels remain. |
| PC073 True Grit Texture Supply · Halftone and grain texture brushes | Host, asset.brush, asset.pattern | Check that the halftone pitch and grain phase survive a stroke split. Reject a missing pattern dependency before committing the preset. |
| PC074 ParticleShop (Corel) · Particle brushes (fur, smoke, light) painted in a plugin canvas | Brush, page, command RME | Feed pressure and fixed time steps to particle dabs. Test four dabs per 60 Hz rest interval at 240 dabs/s independently of pointer batching. Require a private workspace target and separate paint-only layer on Done. Cancel discards every stroke there. |

## Frames and formats

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| PC075 AnimDessin2 · Frame-by-frame drawing: add, duplicate and step frames with onion skin | Panel, command RE | Start with frame visibility and compare inserting, duplicating and stepping cels under onion skin. Require frame creation, neighbour preview and navigation bindings. Changing one visibility flag cannot create a frame. |
| PC076 Animator's Toolbar Pro (PD Creative Tools) · Panel for 2D animation steps, cels and exposure | Panel, command RE | Attach a new cel to a keyed frame and extend its exposure over three positions. Require a frame duration edit and stable retiming. Reorder the cels and reject stale duration targets. |
| PC077 Exr-IO (3D-io) · Open and save multilayer EXR with Cryptomatte | Import, codec, export RM | Preserve shifted windows, named float passes and exact ID bits separately from generated masks. Check two adjacent IDs and an emitter above white through reopen. Refuse a lossy plane layout before import. |
| PC078 ProEXR (fnord) · Layered EXR import/export for compositing pipelines | Import, codec, export RM | Group linear channels by part and name. Round-trip repeated channel names in different parts. Report unsupported multipart or sampling semantics before flattening anything. |
| PC079 SuperPNG (fnord) · Save 16-bit PNG with alpha and compression choices | Export, codec | Stage 16-bit PNG with explicit alpha and compression. Decode two compression levels and compare samples including low alpha and the highest code. Reject an unapproved depth reduction. |
| PC080 WebPShop (WebM Project) · Open and save WebP including animation | Import, codec, export | Decode a still separately from a partial-frame animation. Compare delays, compositing, disposal and loop count after save. Frame layers alone lose playback semantics. |
| PC081 NVIDIA Texture Tools Exporter · Export DDS/KTX with mipmaps and BCn compression for games | Export, codec | Generate a complete mip chain down to one texel and renormalize normals. Test odd dimensions, block padding and the last level. Require an admitted compression path. Codec execution grants no device access. |
| PC082 TinyPNG for Photoshop · Compress PNG/JPEG on export | Codec, export, closed service | Reject remote PNG or JPEG processing. An independent local encoder must declare its loss policy. Cancel just before flush and preserve the previous file. |
| PC083 Layer Exporter Pro · Batch-export layers and groups to PNG, JPEG, WebP, AVIF, PDF | Job, export RMF | Render a clipped, styled group and a single layer independently at requested scales. Validate PNG, JPEG, WebP, AVIF and PDF offers separately. Revoke a clipping dependency and require refusal before publication. |
| PC084 Cutterman · Slice and export UI assets at multiple scales | Job, export RMF | Map each slice to an explicit rectangle, preserve the trimmed origin at multiple scales and detect name collisions before writing. Native slice attachment and live geometry updates need dedicated bindings. |

## Automation and integrations

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| PC085 Dr. Brown's scripts (Russell Brown) · Scripted helpers for stacking, export and layer chores | Command, Job RMEF | Rebuild selected stack and export helpers with typed operations over picked inputs. Reject unsupported script steps before opening a batch. Core provides no general script interpreter or arbitrary command access. |
| PC086 Actions panel · Record and replay command steps | Host, macro | Record the full entry ID, typed arguments and replies. Disable the target before replay and verify the action stops there. Nested action calls and editing a recorded answer need explicit support. |
| PC087 Batch and droplets · Run an action over a folder of files | Host, macro, batch RMEF | Replay admitted commands on private copies in a picked folder. Encounter a missing answer or revoked input in the middle. Report that item without a prompt, implicit destination reuse or execution by an external droplet. |
| PC088 Image Processor · Convert and resize a folder of images to several formats | Host, batch RMEF, export, codec | Resize one private source for multiple output formats. Change the file after probing and reject the changed input. Record each delivered variant separately and keep its siblings distinguishable. |
| PC089 Variables and data sets · Generate many versions of a template from CSV data | Host, command, Job RMEF | Bind CSV keys to text, visibility and smart-content occurrences on a private template. Refuse duplicate keys, stale artwork or missing mixed-style text edits before export. Host Variables alone supplies no plugin text writer. |
| PC090 Smart Filters · Re-editable filters with a shared filter mask on smart objects | Effect, page | Apply two live stages with distinct opacity and blend, then a shared mask once. Reorder and reopen with the first missing. Keep the row and prevent an unmatched final export. |
| PC091 Vanishing Point · Paint and clone in perspective on defined planes | Pointer tool, brush RME | Map samples and clone sources through a validated plane transform. Reject a degenerate plane before capture. A private guide cannot stand in for editable native plane storage or an arbitrary clone-source read. |
| PC092 Plugins Marketplace and UXP panels · Install and run docked panel plugins | Host, panel | Inspect a local file without running it. Enable one docked entry and revoke it during a pending edit. Preserve a recoverable dock position and restore host controls. Marketplace discovery stays closed. |
| PC093 Loupedeck · Hardware dials mapped to the active tool and adjustment | Closed, host shortcuts | Reject hardware IPC and context streaming. Invoke a local adjustment shortcut after switching layers and require fresh eligibility. No controller receives layer type or parameter values. |
| PC094 TourBox · Controller knobs for brush size, zoom and history | Closed, host controls | Refuse the knob bridge and external undo. Change brush size locally and verify zoom and undo history remain untouched. Brush access cannot control the viewport. |
| PC095 Monogram Creative Console · Modular sliders mapped to editor parameters | Closed, host inspector | Reject external slider bindings. Exercise a local parameter control after two placements swap order. It must stay attached to the original placement or be invalidated. |
| PC096 Stream Deck (Elgato) · Keys that run actions and scripts | Closed, macro | Refuse device callbacks and script launch. Bind a local shortcut to a typed action. Remove one command and verify replay reports the disabled step without invoking a program. |
| PC097 ComfyUI for Adobe Photoshop · Generative fill of a selection through a local ComfyUI backend | Closed, Job RME, model | Deny the service connection before any image release. For a separate offline fill bind prompt, seed, model set, source and selected mask. Change the mask mid-run and refuse the new layer. |
| PC098 Auto-Photoshop-StableDiffusion-Plugin · Prompted inpaint and outpaint driven by selections | Closed, page, Job RME, model | Reject server-based inpainting and outpainting. For local expansion bind the original canvas offset and destination extent. Cancel after generating the new border and require unchanged dimensions and pixels. |
| PC099 OpenFill for PhotoCraft · Fill, remove, expand and text-to-image into a new layer as one history step | Closed, panel, Job RME, model | Refuse loopback for every mode. Check local fill and removal against selection coverage, expansion against geometry, and prompt-only generation without a source read. Commit each accepted result as one undoable edit. |
| PC100 RadLink PSD (Blender live texture link) · Save in the editor and see the texture update live in a 3D scene | Saved hook, mirror Job RMF, export | Pin a flattened saved revision and one authorized destination. Pause or replace the target before publication and invalidate the stale write. Unattended refresh needs background access and a reviewed mirror started in this session. A receipt proves no external scene refresh. |

## Additional leads

The [proposed additions](../../apps/photocraft.md#83-recommended-inventory-additions) sit outside this
hundred. PC101–108 refer respectively to product rows 3.12, 3.16, 3.21, 3.23, 3.17, 3.24, 3.27 and
3.26. For PC109, a local stock panel needs F for a chosen folder, a bounded thumbnail, then a
fresh identity check and an independently authorized command with E to place decoded pixels.
Replace the file after preview. Refuse the stale choice and leave the layer tree unchanged.
No content-library source slot or remote search follows from folder access.
