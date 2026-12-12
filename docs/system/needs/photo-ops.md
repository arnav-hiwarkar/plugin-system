# Photoshop extensions, operation by operation

12 December 2026

This is the recovered study. Keep its 361 tasks, grades and rankings as a baseline. The
[pass 11 review](checks/photo-contract.md) supersedes its design ratings, checks a sample
of public user manuals and records the remaining limitations. Earlier developer references
are historical leads only. See [the spine](../00-spine.md).

An exporter can ask for rendered tiles. A mock-up script also needs the size of the artwork before placement.
A mask panel can compute coverage. Getting that coverage onto a curve made in the same click is less clear.
The largest gaps in these examples concern working copies, document conversions and editable layer content.

## 1. Operation census

I used [the product study](photo.md) and [its check](checks/photo.md) for leads. All public links were read on
12 December 2026. This date applies to every row. Evidence includes public guides, indexed manual passages,
marketplace descriptions, tutorials, forum reports and public project instructions. I used no implementation code.
Nothing here was built, measured or run.

- **Classes** use the letters below. Capitals mark requirements for the scenarios in §2. Lowercase marks other uses.
  One class may need only one side of a read and write pair. Assignments and failure cases are my analysis.
- **Rate** is logical work per user action. Item includes a file or output. Layer includes a mask, group or channel.
  Tile includes a bounded patch. Dab refers to brush work, which can be batched independently of pointer delivery.
- **Access** describes the caller. Write includes requesting a host action. Read includes receiving an event.
- **ID** means the target must be recognisable across undo and reload for a revisit, saved link or reconciliation.
  No means fresh input or a value suffices. Yes makes no claim about the source product's identity guarantees.
- **Host** marks an editor workflow. **Derived** combines documented steps. **Need** marks an inferred requirement.
  Direct extension access is unverified where evidence shows only a host or product outcome, including unmarked
  editor features. Public developer guides establish specific calls. Product descriptions cannot establish internals.
- **Decision** checks the paper design for desktop core through all proposed levels. Covered requires a named route.
  Part identifies missing semantics or an absent host binding. Miss finds no contract. Out cites an explicit refusal.
  Registry counts, possible future commands and generic property setters do not confer write access.

Section keys are [Doc](../document-api.md), [Photo](../apps/photocraft.md), [SDK](../sdk.md),
[Compute](../compute.md), [UI](../ui.md) and [Kinds](../kinds.md). D numbers name [decisions][dec].
A work package cited after a Photo section identifies the particular proposed change.

| R | L | N | U | P | G | B | M | E | A | T | F |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Retouch | Luminosity | Noise | Upscale | Portrait | Grade | Cut-out | Mock-up | Export | Batch | Type | Format |

Of 361 operations, 144 are Covered, 125 Part, 78 Miss and 14 Out.
See [the ranking](#full-misses-by-class-count).

| ID | Capability and evidence | Classes | Per action | Access | Stable ID | [Decision][dec] |
|---|---|---|---|---|---|---|
| D01 | **Document** · Find the focused document and its active layer. [app][app] [document][doc] | R L N U P G B M E T a | Once | Read | No | Covered Photo §3 active layer, Doc §1 invocation document |
| D02 | List all open documents without asking the user to choose. [app][app] [documents](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/documents) | a m | Once | Read | No | Out Doc §11 excludes tab enumeration |
| D03 | Choose a second open document as a copy source. [document][doc] | m t | Once | Read | No | Covered Doc §11 approved second document |
| D04 | Switch the focused document by identity. [app][app] | m t a | Once | Write | No | Miss |
| D05 | Read canvas width and height in pixels. [document][doc] | U M A T F | Per item | Read | No | Covered Photo §3 document size |
| D06 | Read resolution separately from dimensions. [document][doc] | a m t | Per item | Read | No | Covered Photo §3 resolution |
| D07 | Read non-square pixel aspect. [document][doc] | f e | Per item | Read | No | Miss |
| D08 | Check colour mode before choosing a processing route. [document][doc] | R L N U P G B M A F | Per item | Read | No | Covered Photo §3 mode |
| D09 | Inspect component depth. [document][doc] [depth][depth] | R L N U P G B M A F | Per item | Read | No | Covered Photo §3 depth |
| D10 | Identify the document colour profile. [document][doc] | R N U P G M E A F | Per item | Read | No | Covered Photo §3 profile |
| D11 | List installed RGB and grey output profiles. [app][app] [pixels][pix] | F g a | Once | Read | No | Miss |
| D12 | Make an image with specified size and colour mode. [new image](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/objects/createoptions/documentcreateoptions) | F m a | Per item | Write | No | Covered Doc §11 new-document destination, Photo §3 file.new |
| D13 | Choose initial precision, resolution and named profile. [new image](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/objects/createoptions/documentcreateoptions) | F m a | Per item | Write | No | Part · Doc §11 initial fields beyond size, units and mode |
| D14 | Create from a saved document preset. [documents](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/documents) | f m | Per item | Write | No | Part · Photo §2 asset.preset, no invocation by preset |
| D15 | Duplicate a working document and choose whether to merge its layers. [document][doc] | R M A | Per item | Write | No | Miss |
| D16 | Change the working document's mode, including conversion to RGB. [document][doc] [conversion](https://helpx.adobe.com/photoshop/desktop/adjust-color/color-modes/convert-an-image-to-another-color-mode.html) | M A | Per item | Write | No | Miss |
| D17 | Convert a working copy to eight bits per component. [depth][depth] [document][doc] | M A | Per item | Write | No | Miss |
| D18 | Assign a profile without converting samples. [profiles](https://helpx.adobe.com/photoshop/desktop/adjust-color/color-profiles/change-a-documents-color-profile.html) [EXR-IO][exr] | F g m | Per item | Write | No | Miss |
| D19 | Remove the profile without changing values. [profiles](https://helpx.adobe.com/photoshop/desktop/adjust-color/color-profiles/change-a-documents-color-profile.html) | a f | Per item | Write | No | Miss |
| D20 | Convert the working image to a destination profile with rendering intent. [document][doc] [profiles](https://helpx.adobe.com/photoshop/desktop/adjust-color/color-profiles/change-a-documents-color-profile.html) [processor][batchset] | M A | Per item | Write | No | Miss |
| D21 | Resample the document to a new pixel size. [document][doc] [Topaz][top] | U A m | Per item | Write | No | Covered Doc §7.3 resize, Photo §3 image.imageSize |
| D22 | Change canvas size around a chosen anchor without resampling. [document][doc] | a m | Per item | Write | No | Part · Photo §3 resize lacks anchor and exposed-area rule |
| D23 | Crop the document to explicit bounds. [document][doc] [Topaz][top] | U a m | Per item | Write | No | Miss |
| D24 | Detect unsaved changes before replacing a file. [document][doc] | A e | Per item | Read | No | Miss |
| D25 | Read the document name for naming derivatives. [document][doc] | m e | Per item | Read | No | Part · Doc §1 common.name on layers, document name unspecified |
| D26 | Derived • Obtain document zoom from the view mapping. [document][doc] | p g n | Once | Read | No | Covered Doc §2 view transform with zoom |
| L01 | **Layer tree** · Follow nested groups in order, retaining layer identity and kind. [document][doc] [layer][layer] | R L G M E A T F b p | Per layer | Read | Yes | Covered Doc §2 children, ty and SavedNode, Photo §3 layer kinds |
| L02 | Read names, including duplicate names under different parents. [layer][layer] | R L P G B M E T F n | Per layer | Read | Yes | Covered Doc §1 common.name, Doc §2 parent |
| L03 | Rename a layer or group while retaining links. [layer][layer] | R L P G E F m t | Per layer | Both | Yes | Covered Photo §3 layer.setProps, Doc §2 resolve_link |
| L04 | Select several layers and choose the active one. [document][doc] [layer][layer] | a t e l | Per layer | Both | Yes | Part · Doc §5 select, Doc §9 lacks image stack domain and primary write |
| L05 | Capture the set of selected layers. [document][doc] | R N U P B T l g | Once | Read | No | Covered Doc §3 selection.nodes, Photo §3 common model |
| L06 | Read visibility. [layer][layer] | R E T F m g | Per layer | Read | No | Covered Photo §3 visible |
| L07 | Toggle visibility for comparison. [layer][layer] | R P G e m | Per layer | Write | No | Covered Photo §3 layer.setProps |
| L08 | Check layer locks before staging edits. [layer][layer] | R L P B T | Per layer | Read | No | Covered Photo §3 locks |
| L09 | Set movement, pixel and transparency locks independently. [layer][layer] | r a m | Per layer | Write | No | Part · Photo §3 locks lacks writable flags |
| L10 | Distinguish the special background from a regular pixel layer. [layer][layer] | R P m | Per layer | Read | No | Miss |
| L11 | Measure a layer's bounds. [layer][layer] | U B M E T f p | Per layer | Read | No | Covered Photo §3 bounds |
| L12 | Measure bounds excluding effects as well as including them. [layer][layer] | e t | Per layer | Read | No | Part · Photo §3 lacks bounds policy |
| L13 | Duplicate a layer within its document. [document][doc] [layer][layer] | R P g | Per layer | Write | Yes | Covered Doc §5 duplicate, Photo §3 layer.duplicate |
| L14 | Copy selected layers into another document with references remapped. [document][doc] | m e | Per layer | Write | Yes | Part · Doc §11 no layered image fragment |
| L15 | Move a layer above a sibling or into a group. [layers][laymore] | R P G m e | Per layer | Write | Yes | Covered Doc §5 move_to and Place, Photo §3 common model |
| L16 | Translate a layer by a pixel offset. [layers][laymore] | m t | Per layer | Write | Yes | Covered Doc §5 translate, Photo §5 layer pixels |
| L17 | Scale layer content about an anchor. [layers][laymore] [transform](https://helpx.adobe.com/photoshop/desktop/crop-resize-transform/transform-manipulate-reshape/transformation-options-in-adobe-photoshop.html) | M t | Per layer | Write | Yes | Miss |
| L18 | Rotate a layer by a chosen angle. [layers][laymore] [transform](https://helpx.adobe.com/photoshop/desktop/crop-resize-transform/transform-manipulate-reshape/transformation-options-in-adobe-photoshop.html) | M t | Per layer | Write | Yes | Miss |
| L19 | Skew or flip artwork in place. [layers][laymore] | m | Per layer | Write | Yes | Miss |
| L20 | Group specified layers while keeping their order. [document][doc] | R P G F | Per layer | Write | Yes | Covered Photo §3 group, Doc §7.3 |
| L21 | Create an empty group ready for later layers. [document][doc] | r m | Per layer | Write | Yes | Part · Doc §5 create, Photo §3 no empty group slot rules |
| L22 | Link layers for joint movement, then unlink. [document][doc] [layers][laymore] | r m | Per layer | Both | Yes | Part · Photo §3 link group lacks membership edit |
| L23 | Rasterise a chosen layer's editable content. [layers][laymore] | r m g | Per layer | Write | Yes | Miss |
| L24 | Merge selected layers and determine the surviving target. [layers][laymore] [merge](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/get-started-layers/merge-and-stamp-layers.html) | r m p | Per layer | Write | Yes | Miss |
| L25 | Merge all visible layers while preserving background semantics. [document][doc] [merge](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/get-started-layers/merge-and-stamp-layers.html) | r u | Per layer | Write | Yes | Miss |
| L26 | Derived • Stamp the visible composite into a new pixel layer, keeping sources. [retouch][beauty] [merge](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/get-started-layers/merge-and-stamp-layers.html) [pixels][pix] | R U b p | Per layer | Write | No | Covered Doc §10 pixels, Doc §7.3 create_layer |
| L27 | Flatten a disposable working document to a background. [retouch][beauty] [document][doc] [mock-ups][mockgen] | R M A | Per item | Write | No | Miss |
| L28 | Find artboards separately from ordinary groups. [document][doc] [artboards][artout] | E m | Per layer | Read | Yes | Miss |
| L29 | Host • Create and resize an artboard. [artboards](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/get-started-layers/use-artboards-to-lay-out-designs.html) | e m | Per layer | Write | Yes | Miss |
| L30 | Host • Duplicate layers into a chosen artboard. [board](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/layout-design-tools/artboard-properties.html) | e m | Per layer | Write | Yes | Miss |
| L31 | Set layer blend mode. [layer][layer] | R L P G F | Per layer | Both | Yes | Covered Photo §3 layer.setProps |
| L32 | Set overall opacity. [layer][layer] | R L P G F | Per layer | Both | Yes | Covered Photo §3 layer.setProps |
| L33 | Change fill opacity independently of styles. [layer][layer] | r g | Per layer | Both | Yes | Part · Photo §3 fill opacity lacks setter |
| L34 | Clip a layer to the base below, or release the clipped stack. [layer][layer] [clipping](https://helpx.adobe.com/photoshop/desktop/create-masks/layer-masks/create-and-manage-clipping-masks.html) | r g m | Per layer | Both | Yes | Part · Photo §3 clipped lacks group mutation rules |
| L35 | Host • Gate a blend by tonal ranges of this layer and the underlying image. [colors](https://helpx.adobe.com/ro/photoshop/using/layer-opacity-blending.html) [outputs][tkout] | L G | Per layer | Both | Yes | Part · Photo §3 blend-if ranges lack channel, sides and setter |
| L36 | Host • Split a tonal endpoint to soften its transition. [split][split] | l g | Per layer | Write | No | Part · Photo §3 no split-pair encoding |
| L37 | Host • Exclude individual component channels from blending. [blend](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/apply-layer-effects/use-advanced-blending-options.html) | g | Per layer | Write | No | Miss |
| L38 | Host • Change whether clipped layers blend as a group. [blend](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/apply-layer-effects/use-advanced-blending-options.html) | g m | Per layer | Write | No | Miss |
| L39 | Host • Dissolve a group and preserve its child order. [ungroup](https://helpx.adobe.com/uk/photoshop/desktop/create-manage-layers/transform-manipulate-layers/group-and-ungroup-layers.html) | r m | Per layer | Write | Yes | Part · Doc §5 move_to and delete lack ungroup semantics |
| L40 | Host • Warp a layer with an editable grid. [transform](https://helpx.adobe.com/photoshop/desktop/crop-resize-transform/transform-manipulate-reshape/transformation-options-in-adobe-photoshop.html) | m | Per layer | Write | Yes | Miss |
| J01 | **Pixels and adjustments** · Add pixel content above a target with blend and opacity. [document][doc] [pixels][pix] | R U P B F g l | Per layer | Write | Yes | Covered Doc §7.3 create_layer and LayerSpec |
| J02 | Derived • Fill a mask with solid black or white. [masks][maskmake] [retouch][beauty] | r l p | Per layer | Write | No | Part · SDK §7.9 writer lacks coverage layout for Doc §7.3 write_mask |
| J03 | Create an editable Curves adjustment. [adjustments][adjustmake] [retouch][beauty] | R L G | Per layer | Write | Yes | Covered Photo §3 create_adjustment, Doc §7.3 AdjustmentSpec |
| J04 | Specify the curve's channel and ordered control points. [curves](https://helpx.adobe.com/photoshop/desktop/adjust-color/color-corrections/adjust-color-and-tone-with-curves.html) [retouch][beauty] | R L G | Per layer | Both | Yes | Part · Doc §7.3 no coordinates, endpoints or interpolation rule |
| J05 | Add Levels with channel ranges. [adjustments][adjustmake] [retouch][beauty] | L g | Per layer | Write | Yes | Covered Doc §7.3 create_adjustment |
| J06 | Add a Hue/Saturation adjustment. [adjustments][adjustmake] | g | Per layer | Write | Yes | Covered Doc §7.3 create_adjustment |
| J07 | Change the hue shift and saturation amounts. [adjustments][adjustmake] | g | Per layer | Write | No | Part · Photo §3 layer.setAdjustment lacks units and limits |
| J08 | Create a gradient map adjustment. [adjustments][adjustmake] | g | Per layer | Write | Yes | Covered Doc §7.3 create_adjustment |
| J09 | Create an editable colour lookup adjustment. [adjustments][adjustmake] | G | Per layer | Write | Yes | Covered Photo §3 create_adjustment |
| J10 | Add a colour balance adjustment to a grading stack. [grade](https://gregbenzphotography.com/photography-tips/how-to-get-beautiful-color-with-the-infinite-color-panel/) [adjustments][adjustmake] | G | Per layer | Write | Yes | Part · Photo §3 layer.newAdjustmentLayer.* lacks parameters |
| J11 | Add selective colour correction by colour range. [adjustments][adjustmake] [retouch][beauty] | G | Per layer | Write | Yes | Part · Photo §3 no per-range amounts |
| J12 | Create a channel mixer with output coefficients. [adjustments][adjustmake] | l g | Per layer | Write | Yes | Part · Photo §3 no coefficient matrix |
| J13 | Read back and revise settings of existing adjustments. [adjustments][adjustmake] [Infinite Color][grade] | L G | Per layer | Both | Yes | Part · Photo §3 kind-specific content and layer.setAdjustment lack schemas |
| J14 | Create an editable solid-colour fill. [fill](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/color-adjustment-fill-layers/create-fill-layers.html) [fills](https://goodlight.us/writing/tk9/Instructions-Manual-TK9-v4.pdf#page=87) | L g m | Per layer | Write | Yes | Miss |
| J15 | Create a gradient fill and set its geometry. [fill](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/color-adjustment-fill-layers/create-fill-layers.html) [grad](https://helpx.adobe.com/photoshop/desktop/adjust-color/color-effects-techniques/apply-gradient-fill.html) | g m | Per layer | Write | Yes | Miss |
| J16 | Set the tile, angle and scale of a pattern fill. [pattern](https://helpx.adobe.com/in_hi/photoshop/desktop/apply-painting-techniques/create-fill-with-patterns/manage-patterns-in-the-patterns-panel.html) | g m | Per layer | Write | Yes | Miss |
| J17 | Need • Supply a procedural fill re-evaluated on resize. Native pattern behaviour only. [pattern](https://helpx.adobe.com/in_hi/photoshop/desktop/apply-painting-techniques/create-fill-with-patterns/manage-patterns-in-the-patterns-panel.html) | m g | Per layer | Write | No | Covered Photo §2 raster.generator, Photo §7.2 P8 |
| J18 | Insert a live processing layer over the stack below. [adjustments][adjustmake] | r l g | Per layer | Write | Yes | Covered Photo §2 raster.effect adjustment slot |
| J19 | Blend a source channel into the current pixel target. [layer][layer] [math](https://helpx.adobe.com/ae_en/photoshop/using/channel-calculations.html) | R L | Per layer | Write | No | Part · Photo §3 image.applyImage lacks source, blend and offset schema |
| J20 | Combine two chosen channels into a selection or new channel. [document][doc] [math](https://helpx.adobe.com/ae_en/photoshop/using/channel-calculations.html) | L r | Per layer | Write | No | Part · Photo §3 image.calculations lacks operand and result types |
| O01 | **Smart content** · Distinguish embedded content from a linked file. [sources](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/smart-objects-overview-and-benefits.html) [place](https://helpx.adobe.com/photoshop/desktop/create-open-import-images/import-files/place-a-file-in-photoshop.html) | N M e g a | Per layer | Read | Yes | Part · Doc §7.3 smart identity lacks source discriminator |
| O02 | Find other instances sharing the same source. [copies][copy] [edit](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/edit-the-contents-of-a-smart-object.html) | M n e | Per layer | Read | Yes | Part · Doc §7.3 validates uses but provides no reverse query |
| O03 | Read internal canvas dimensions separately from transformed layer bounds. [mock-ups][mockgen] | M n | Per layer | Read | No | Miss |
| O04 | Convert selected content to an embedded smart object. [embed](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/create-embedded-smart-objects.html) | N p g | Per layer | Write | Yes | Covered Photo §3 layer.smartObjects.convertToSmartObject |
| O05 | Host • Place a picked file as an embedded, editable source. [place](https://helpx.adobe.com/photoshop/desktop/create-open-import-images/import-files/place-a-file-in-photoshop.html) | m a | Per layer | Write | Yes | Part · Photo §2 Place slot lacks embedded source construction |
| O06 | Host • Place a linked file and retain its external dependency. [place](https://helpx.adobe.com/photoshop/desktop/create-open-import-images/import-files/place-a-file-in-photoshop.html) | m a | Per layer | Write | Yes | Part · Doc §10 add_asset lacks image placement link |
| O07 | Detect a stale or missing linked source. [links][smartlink] | m e | Per layer | Read | Yes | Part · Doc §10 MediaAvailability lacks smart content mapping |
| O08 | Relink a missing source to a chosen file. [links][smartlink] | m e | Per layer | Write | Yes | Part · Doc §10 relink takes an asset, no smart binding |
| O09 | Host • Refresh modified linked contents across instances. [links][smartlink] | m e | Per layer | Write | Yes | Miss |
| O10 | Host • Make a duplicate that shares its source. [copies][copy] | m | Per layer | Write | Yes | Part · Doc §5 duplicate lacks image sharing policy |
| O11 | Host • Detach one copy before changing its source. [copies][copy] | M | Per layer | Write | Yes | Part · Doc §7.3 requires a local copy without a way to make it |
| O12 | Swap in fitted pixels while retaining outer transforms, masks and filters. [replace](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/replace-the-contents-of-a-smart-object.html) [mock-ups][mockgen] | M | Per layer | Write | Yes | Covered Doc §7.3 replace_contents, Photo §3 RasterSource |
| O13 | Host • Replace from a layered file while retaining editable internals. [replace](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/replace-the-contents-of-a-smart-object.html) | m | Per layer | Write | Yes | Part · Doc §7.3 replace_contents takes pixels only |
| O14 | Host • Enter an embedded source as an editable child document. [mock-up][mockhost] [mock-ups][mockgen] | M | Per layer | Read | Yes | Miss |
| O15 | Host • Save child edits back to the right parent and refresh its instances. [mock-up][mockhost] [edit](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/edit-the-contents-of-a-smart-object.html) | M | Per layer | Write | Yes | Miss |
| O16 | Host • Send content to a configured external editor and import the saved version. [edit](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/edit-the-contents-of-a-smart-object.html) [external edit](https://helpx.adobe.com/sg/lightroom/desktop/using/edit-in-lightroom-and-photoshop.html) | m | Per layer | Write | Yes | Covered Photo §7.3 edit_in, decision D92 |
| O17 | Host • Place a re-editable filter on smart content. [filters][smfil] [Neat Image][neat] | N p g | Per layer | Write | Yes | Covered Doc §7.3 insert_smart_filter, Photo §2 raster.effect |
| O18 | Walk the filter stack and read individual parameters. [filters][smfil] | N p g | Per layer | Read | Yes | Covered Photo §3 smart.filter, Doc §2 children |
| O19 | Reopen a filter and change parameters in its own dialog. [filters][smfil] | N p g | Per layer | Both | Yes | Covered Photo §5 Bind::Placement and Properties |
| O20 | Host • Reorder filters interactively. [filters][smfil] | n | Per layer | Write | Yes | Covered Photo §2 reorderable Smart Filters |
| O21 | Toggle one filter's visibility from a script. [filters][smfil] | n | Per layer | Write | Yes | Part · Photo §3 visible lacks setter |
| O22 | Change individual filter blend and opacity programmatically. [filters][smfil] | n | Per layer | Write | Yes | Part · Photo §2 controls, Photo §3 no writable flags |
| O23 | Host • Remove a particular filter without rasterising its source. [filters][smfil] | n | Per layer | Write | Yes | Part · Doc §5 delete lacks filter slot admission |
| O24 | Host • Initialise the shared filter mask from the current selection. [apply](https://helpx.adobe.com/ro/photoshop/using/applying-smart-filters.html) | N p g | Per layer | Write | Yes | Part · Doc §7.3 write_mask lacks stack owner and selection bridge |
| O25 | Host • Limit the cumulative effect of the stack once by its mask. [stack mask][smartmask] | N p g | Per tile | Both | No | Covered Photo §4 filter mask after stack |
| O26 | Set filter mask density and feather independently of layer mask values. [layer][layer] [stack mask][smartmask] | n | Per layer | Write | No | Part · Photo §3 mask.filter properties lack setters |
| M01 | **Masks and channels** · Identify mask kind and read its bounds, density and feather. [masks][maskmake] [layer][layer] | R L P G B n | Per layer | Read | Yes | Covered Photo §3 mask nodes, Doc §7.3 masks |
| M02 | Read a stored layer mask before density or feather, by rectangle. Exact stage unverified. [pixels][pix] | L P B | Per tile | Read | No | Part · Doc §10 evaluated pixels lack raw mask plane request |
| M03 | Attach or replace a native pixel mask from computed tiles on an existing layer. [masks][maskmake] [pixels][pix] | R L P G B | Per layer | Write | Yes | Part · Doc §7.3 write_mask accepts coverage, SDK §7.9 lacks coverage layout |
| M04 | Need • Attach the computed mask to an adjustment created earlier in this edit. [TK9][lum] [retouch][beauty] | R L G | Per layer | Write | Yes | Part · Doc §5 Made exists, Doc §7.3 MaskTarget lacks draft variant |
| M05 | Reveal the current selection on a layer. [masks][maskmake] | L r b | Per layer | Write | Yes | Covered Photo §3 layer.layerMask.revealSelection |
| M06 | Copy another layer's mask, including its settings. [masks][maskmake] | r p b | Per layer | Write | Yes | Part · Doc §7.3 write_mask retains destination settings |
| M07 | Enable or disable a pixel mask. [disable](https://helpx.adobe.com/ca/photoshop/desktop/create-masks/layer-masks/disable-or-enable-layer-masks.html) | r p l b | Per layer | Write | No | Part · Photo §3 enabled lacks setter |
| M08 | Change pixel mask density. [layer][layer] | r p l b | Per layer | Write | No | Part · Photo §3 density lacks setter |
| M09 | Change pixel mask feather radius. [layer][layer] | r p l b | Per layer | Write | No | Part · Photo §3 feather lacks setter and units |
| M10 | Unlink the mask so its layer can move alone. [chain](https://helpx.adobe.com/sg/photoshop/desktop/create-masks/layer-masks/unlink-layers-and-masks.html) | m p | Per layer | Write | No | Part · Photo §3 linked lacks setter |
| M11 | Host • Bake a mask into transparency and remove it. [apply](https://helpx.adobe.com/uk/photoshop/desktop/create-masks/layer-masks/apply-or-delete-layer-masks.html) | b m r | Per layer | Write | Yes | Miss |
| M12 | Host • Discard only the mask. [apply](https://helpx.adobe.com/uk/photoshop/desktop/create-masks/layer-masks/apply-or-delete-layer-masks.html) | l b p | Per layer | Write | Yes | Part · Doc §5 delete lacks mask semantics |
| M13 | Host • Make or reshape a vector mask from path geometry. [vector mask][ve] [points](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/pathpoint) | m | Per layer | Write | Yes | Part · Photo §3 read-only vector, no attachment |
| M14 | Adjust vector mask density or feather. [layer][layer] [vector mask][ve] | m | Per layer | Write | No | Part · Photo §3 mask.vector lacks setters |
| M15 | Host • Rasterise a vector mask to a pixel mask. [vector mask][ve] | m | Per layer | Write | Yes | Miss |
| M16 | List alpha and spot channels by name and role. [document][doc] [channel][chan] | L f | Per layer | Read | Yes | Covered Doc §7.3 channels, Photo §3 channel nodes |
| M17 | Identify component channels separately from saved masks. [document][doc] | l g | Per item | Read | No | Part · Photo §3 lists only alpha and spot nodes |
| M18 | Choose active channel targets independently of visibility. [document][doc] [channel][chan] | L g | Per layer | Write | No | Miss |
| M19 | Show a channel overlay alongside colour. [channel][chan] [channels](https://helpx.adobe.com/photoshop/desktop/adjust-color/hdr-and-channel-manipulation/manage-channels-in-the-channels-panel.html) | L g | Per layer | Write | No | Miss |
| M20 | Duplicate, rename or delete a saved channel. [channel][chan] | l | Per layer | Write | Yes | Part · Photo §3 channel names, no edit admission |
| M21 | Create a named alpha channel from an existing coverage plane. [alpha](https://helpx.adobe.com/photoshop/desktop/create-masks/layer-masks/save-and-load-selections.html) | L f | Per layer | Write | Yes | Covered Doc §7.3 create_channel and ChannelSpec |
| M22 | Create a spot channel with ink, solidity and coverage. [spot][spot] | g f | Per layer | Write | Yes | Covered Doc §7.3 ChannelSpec |
| M23 | Change spot ink and solidity without rewriting coverage. [spot][spot] | g f | Per layer | Write | No | Part · Photo §3 ink colour and solidity lack setters |
| M24 | Merge a spot channel into process colour. [spot][spot] [channel][chan] | f | Per layer | Write | Yes | Miss |
| M25 | Consume a named alpha plane respecting saved polarity. [alpha](https://helpx.adobe.com/photoshop/desktop/create-masks/layer-masks/save-and-load-selections.html) [channels](https://helpx.adobe.com/photoshop/desktop/adjust-color/hdr-and-channel-manipulation/manage-channels-in-the-channels-panel.html) | L g | Per tile | Read | No | Covered Photo §2 aux-channels@1, Photo §4 selection_strength |
| M26 | Need • Replace part of a channel from tiles. Direct channel write unverified. [channel][chan] [pixels][pix] | l g | Per tile | Write | No | Part · Photo §3 write_region, SDK §5.13 StrokeTarget has no channel identity |
| S01 | **Selection** · Distinguish no selection from a soft, bounded selection. [selection][sel] [pixels][pix] | L N B p r | Once | Read | No | Covered Doc §7.3 selection and SelectionCoverage |
| S02 | Read mask strength across a region of the selection. [pixels][pix] | L b p | Per tile | Read | No | Part · Doc §7.3 SelectionCoverage lacks rectangle reader or RasterSource conversion |
| S03 | Feed soft selection weights to an effect as data. [selection][sel] | L N p | Per tile | Read | No | Covered SDK §5.1 Coverage::Selection, Photo §4 epoch |
| S04 | Replace the active selection with computed coverage tiles. [pixels][pix] | L B r | Per tile | Write | No | Part · Doc §7.3 replace_selection accepts coverage, SDK §7.9 lacks coverage layout |
| S05 | Add, subtract or intersect with existing coverage. [alpha](https://helpx.adobe.com/photoshop/desktop/create-masks/layer-masks/save-and-load-selections.html) [selection][sel] | L r | Once | Write | No | Covered Photo §3 replace_selection modes |
| S06 | Derived • Build a rectangular selection in image pixels. [selection][sel] | l m | Once | Write | No | Part · SDK §7.9 writer lacks coverage layout for Doc §7.3 replace_selection |
| S07 | Make an anti-aliased ellipse or polygon with native edge rules. [selection][sel] | l m | Once | Write | No | Part · Doc §7.3 no shape rasterisation policy |
| S08 | Derived • Set coverage to one across the canvas. [selection][sel] | l r | Once | Write | No | Part · Doc §7.3 replace_selection lacks constant-plane or select-all input |
| S09 | Clear the active selection entirely. [selection][sel] | L r b | Once | Write | No | Part · Doc §7.3 no clear operation distinct from all-zero |
| S10 | Derived • Invert fractional selection strength. [selection][sel] | L b | Once | Write | No | Part · Compute §4 arithmetic, Doc §7.3 no selection-to-graph bridge or empty result rule |
| S11 | Load a saved alpha channel as a selection. [selection][sel] [alpha](https://helpx.adobe.com/photoshop/desktop/create-masks/layer-masks/save-and-load-selections.html) | L r | Once | Write | No | Part · Doc §7.3 no channel-to-selection route for session code |
| S12 | Load layer transparency before styles as a selection. [selection][sel] | b e | Once | Write | No | Part · Doc §10 evaluated render includes masks and effects |
| S13 | Request a luminosity selection. [TK9][tkpanel] [retouch][beauty] | L g | Once | Write | No | Covered Photo §3 select.loadLuminosity |
| S14 | Select a colour sample with adjustable tolerance and locality. [range](https://helpx.adobe.com/photoshop/desktop/make-selections/freehand-selections/select-a-color-range-in-photoshop.html) | l g | Once | Write | No | Part · Photo §3 select.colorRange lacks fuzziness and locality fields |
| S15 | Feather a selection by a radius with edge handling. [selection][sel] | L r b | Once | Write | No | Part · Photo §3 select.modify.feather lacks edge policy |
| S16 | Derived • Grow or shrink coverage with a rectangular neighbourhood. [selection][sel] | l b | Per tile | Write | No | Part · Compute §4 dilate and erode, Doc §7.3 no selection-to-graph bridge |
| S17 | Form a border or smooth a jagged selection with native edge treatment. [selection][sel] | l b | Once | Write | No | Miss |
| S18 | Grow to adjoining pixels by colour tolerance. [selection][sel] | l b | Once | Write | No | Miss |
| S19 | Derived • Translate, scale or rotate a selection without moving image content. [selection][sel] | l m | Once | Write | No | Part · Compute §4 transform, Doc §7.3 no selection-to-graph bridge or edge rule |
| S20 | Host • Refine fine hair using the surrounding image. [hair](https://helpx.adobe.com/in/photoshop/desktop/make-selections/automatic-color-based-selections/make-improved-hair-selections.html) [edges][maskhair] | B | Once | Write | No | Miss |
| S21 | Host • Remove colour fringes on newly exposed edges. [edges][maskhair] | B | Per layer | Write | No | Miss |
| S22 | Fit an editable work path to the selection at chosen tolerance. [path](https://helpx.adobe.com/photoshop/desktop/make-selections/refine-modify-selections/convert-paths-and-selections.html) [selection][sel] | l m | Once | Write | No | Miss |
| S23 | Load a path as a feathered, anti-aliased selection. [path][path] [path](https://helpx.adobe.com/photoshop/desktop/make-selections/refine-modify-selections/convert-paths-and-selections.html) | l m | Once | Write | No | Part · Photo §3 contours read, no selection rasteriser |
| S24 | Enter Quick Mask and restore the painted channel as a selection on exit. [quick](https://helpx.adobe.com/photoshop/desktop/create-masks/layer-masks/create-a-temporary-quick-mask.html) [document][doc] | r l | Once | Write | No | Part · Photo §4 Quick Mask target lacks enter and exit operations |
| V01 | **Paths and shapes** · Enumerate named paths and their subpaths. [path][path] | m e | Per layer | Read | Yes | Covered Photo §3 path, Doc §7.4 contours |
| V02 | Read anchors, corner kinds and incoming and outgoing handles. [points](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/pathpoint) | m e | Per layer | Read | No | Covered Doc §7.4 segments and cubic layout, Photo §3 |
| V03 | Need • Measure a path's extent independently of the layer. [path][path] [points](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/pathpoint) | m e | Per layer | Read | No | Covered Photo §3 vector bounds |
| V04 | Construct a native path from subpaths. [path][path] | m | Per layer | Write | Yes | Miss |
| V05 | Select or deselect a path in the editor. [path][path] | m | Per layer | Write | No | Miss |
| V06 | Mark a clipping path with a flatness setting. [path][path] | e m | Per layer | Write | No | Miss |
| V07 | Stroke a path with a chosen tool and simulated pressure. [path][path] | r m | Per layer | Write | No | Miss |
| V08 | Fill an outlined region with blending and feathering. [path][path] | g m | Per layer | Write | No | Miss |
| V09 | Host • Create an editable filled shape layer. [shape](https://helpx.adobe.com/photoshop/using/draw-and-edit-shapes-web.html) | m | Per layer | Write | Yes | Part · Photo §3 layer.shape, no shape constructor |
| V10 | Host • Edit stroke alignment, caps and joins. [shape](https://helpx.adobe.com/photoshop/desktop/draw-shapes-paths/create-shapes/set-and-manage-shape-stroke-options.html) | m | Per layer | Write | No | Miss |
| T01 | **Type** · Read the actual text of each type layer. [text][text] [data](https://helpx.adobe.com/photoshop/desktop/automate-tasks/data-driven-graphics/create-data-driven-graphics.html) | M T | Per layer | Read | Yes | Part · Photo §3 layer.text lacks text projection |
| T02 | Replace a text layer's contents without rasterising it. [edit][changetype] [batch text][mart] | M T | Per layer | Write | Yes | Part · Doc §7.5 replace lacks PhotoCraft binding |
| T03 | Create point type or paragraph type at a position. [document][doc] [text][text] [TyperTools][typer] | T | Per layer | Write | Yes | Miss |
| T04 | Convert a point layer to a paragraph box or back. [text][text] | T | Per layer | Write | No | Miss |
| T05 | Change writing orientation. [text][text] | t | Per layer | Write | No | Miss |
| T06 | Need • Enumerate mixed style runs with their character boundaries. [characters][types] [style][char] [edit][changetype] | T m | Per layer | Read | Yes | Part · Doc §7.5 runs lacks image story mapping |
| T07 | Host • Change the face on just the selected characters. [characters][types] [style][char] | T | Per layer | Write | Yes | Part · Doc §7.5 style lacks image range target |
| T08 | Set type size while keeping the text block centred. [TyperTools][typer] [style][char] | T | Per layer | Write | Yes | Part · Photo §3 bounds, no layout or text edit |
| T09 | Change tracking, leading and automatic kerning. [style][char] | t | Per layer | Write | No | Part · Doc §7.5 Fragment lacks image binding |
| T10 | Change colour and underline on type. [style][char] | t | Per layer | Write | No | Part · Doc §7.5 no image binding or underline field |
| T11 | Set paragraph alignment and indents. [paragraph](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/paragraphstyle) | t | Per layer | Write | No | Part · Doc §7.5 no image binding or indent fields |
| T12 | Browse installed font faces by family and style. [font](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/textfont) | T m | Once | Read | No | Covered Doc §7.5 cx.fonts().installed, D91 |
| T13 | Host • Identify missing or substituted fonts used by a layer. [missing fonts][fonts] | M T | Per layer | Read | No | Part · Doc §7.5 resolve needs requested FontId from image text |
| T14 | Host • Replace one face across selected text layers. [replace](https://helpx.adobe.com/photoshop/desktop/text-typography/select-manage-fonts/change-the-font-on-multiple-layers.html) | T m | Per layer | Write | No | Part · Doc §7.5 lacks image targets |
| T15 | Convert type outlines into a shape layer or work path. [text][text] | t | Per layer | Write | Yes | Miss |
| T16 | Edit warp settings on a type layer. [text][text] | t | Per layer | Write | No | Miss |
| Y01 | **Layer styles** · Host • Set shadow offset, size and opacity. [styles](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/apply-layer-effects/layer-style-effects-and-options-overview.html) | t m | Per layer | Write | No | Miss |
| Y02 | Host • Adjust bevel and emboss for relief. [styles](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/apply-layer-effects/layer-style-effects-and-options-overview.html) | m | Per layer | Write | No | Miss |
| Y03 | Host • Transfer the complete style between layers. [copy](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/apply-layer-effects/copy-and-paste-layer-styles.html) | t m | Per layer | Write | Yes | Miss |
| Y04 | Host • Scale effects proportionally after resizing content. [scale](https://helpx.adobe.com/uk/photoshop/desktop/create-manage-layers/apply-layer-effects/scale-layer-effects.html) | t m | Per layer | Write | No | Miss |
| Y05 | Host • Synchronise lighting angle across layer effects. [light](https://helpx.adobe.com/uk/photoshop/desktop/create-manage-layers/apply-layer-effects/set-a-global-lighting-angle-for-all-layers.html) | m | Once | Write | No | Miss |
| Y06 | Host • Save custom effect defaults and restore them. [defaults](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/apply-layer-effects/work-with-layer-styles.html) | t m | Once | Write | No | Miss |
| H01 | **History and automation** · Read history entries and distinguish snapshots. [history](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/historystate) [document][doc] | r l g | Once | Read | No | Miss |
| H02 | Host • Capture a named history snapshot. [snapshot](https://helpx.adobe.com/photoshop/desktop/get-started/set-up-toolbars-panels/create-work-snapshots.html) | r l g | Once | Write | No | Miss |
| H03 | Move to a previous history state or step forward. [history](https://helpx.adobe.com/photoshop/desktop/get-started/set-up-toolbars-panels/manage-image-states.html) [document][doc] | r l g | Once | Write | No | Out Doc §5 direct history edits refused |
| H04 | Choose the history brush source. [document][doc] | r p | Once | Write | No | Miss |
| H05 | Coalesce one multi-edit operation into one labelled undo step. [history][core] | R L N U P G B M T F a | Once | Write | No | Covered Doc §5 Tx, Photo §3 edit_with |
| H06 | Discard all staged changes when a step fails or the user cancels. [history][core] | R L G p a | Once | Write | No | Covered Doc §5 draft failure and cancellation |
| H07 | Need • Group checkpointed changes to one destination into one undo. [history][core] [processor][batchset] | m a | Once | Write | No | Covered Doc §5 Job undo group, D58 |
| H08 | List named action sets and their actions for a picker. [app][app] [action](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/action) | A | Once | Read | No | Miss |
| H09 | Play the chosen existing action from another extension. [action](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/action) [processor][batchset] | A | Once | Write | No | Part · Kinds §2.13 host replay lacks caller and action handle |
| H10 | Host • Start and finish recording a named action. [record](https://helpx.adobe.com/ca/photoshop/desktop/automate-tasks/create-record-actions/record-an-action.html) | A | Once | Write | No | Part · Photo §2 Actions and Photo §7.2 recording lack set lifecycle |
| H11 | Record a plugin step with replayable settings. [plugin step](https://developer.adobe.com/photoshop/uxp/2022/ps_reference/media/action-recording/) [Neat Image][neat] | N A | Once | Write | No | Covered Photo §7.2 P10, Kinds §2.7 command arguments |
| H12 | Host • Record accepted brush input for playback. [tools][tools] | r a | Once | Write | No | Covered Photo §4 brush samples and seed |
| H13 | Host • Insert a command at a specified position. [commands](https://helpx.adobe.com/uk/photoshop/desktop/automate-tasks/create-record-actions/add-commands-to-an-action.html) | a | Once | Write | No | Miss |
| H14 | Duplicate or delete a saved action. [action](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/action) | a | Once | Write | No | Miss |
| H15 | Host • Run a single recorded command in isolation. [step](https://helpx.adobe.com/photoshop/desktop/automate-tasks/automation-settings-and-presets/play-actions-in-the-actions-panel.html) | a | Once | Write | No | Miss |
| H16 | Host • Pause playback to revise a step's settings for this run. [dialog][replay] | A | Once | Write | No | Part · Kinds §2.13 stops lack transient override policy |
| H17 | Host • Re-record one step and preserve old values on cancel. [re-record][rerecord] | A | Once | Write | No | Miss |
| H18 | Host • Branch on document mode or orientation into another action. [conditions](https://helpx.adobe.com/photoshop/desktop/automate-tasks/automation-settings-and-presets/add-conditional-actions.html) | A | Once | Write | No | Part · D94 lacks predicates and branch targets |
| H19 | Host • Pause for manual work with a message and continue option. [stop](https://helpx.adobe.com/ie/photoshop/desktop/automate-tasks/create-record-actions/insert-a-stop.html) | a | Once | Write | No | Part · Kinds §2.13 no manual resume contract |
| H20 | Host • Load a saved action set. [manage](https://helpx.adobe.com/photoshop/desktop/automate-tasks/automation-settings-and-presets/manage-actions-and-action-sets.html) | a | Once | Write | No | Part · Photo §2 .atn converter lacks supported step table |
| H21 | Host • Export an action set for reuse. [manage](https://helpx.adobe.com/photoshop/desktop/automate-tasks/automation-settings-and-presets/manage-actions-and-action-sets.html) | a | Once | Write | No | Miss |
| H22 | Run an approved batch over a folder including subfolders. [batch][folder] | M A | Per item | Write | No | Covered Doc §10 FolderRef.list, Doc §12 batch@1 |
| H23 | Derived • Compose output names with filename and a serial counter. [names](https://helpx.adobe.com/in/photoshop/desktop/automate-tasks/process-a-batch-of-files/batch-and-droplet-processing-options.html) | M A | Per item | Write | No | Covered Doc §10 stage_folder and create, Kinds §3.2 batch@1 |
| H24 | Host • Override recorded open and save destinations per input. [batch options][batchopt] | A | Per item | Write | No | Part · Kinds §3.2 batch grants lack step rebinding |
| H25 | Host • Create a desktop drop target for a recorded recipe. [droplet](https://helpx.adobe.com/in/photoshop/desktop/automate-tasks/process-a-batch-of-files/create-a-droplet-from-an-action.html) | a | Once | Write | No | Part · Photo §2 mentions droplets without launch or grant rules |
| H26 | Host • Submit dropped files and folders to the associated action. [droplet](https://helpx.adobe.com/in/photoshop/desktop/automate-tasks/process-a-batch-of-files/create-a-droplet-from-an-action.html) | a | Per item | Write | No | Part · Photo §2 batch@1 lacks OS drop intake |
| X01 | **Pixels** · Read an evaluated rectangular crop at requested scale. [pixels][pix] | R L U P G B M E A F | Per tile | Read | No | Covered Doc §10 cx.pixels, SDK §7.9 RenderSpec |
| X02 | Read the visible document composite. [pixels][pix] | R L U G M A | Per tile | Read | No | Covered Photo §3 cx.pixels, Doc §10 composited target |
| X03 | Read an individual layer or group over transparency. [pixels][pix] [Generator][assets] | B E F p u | Per tile | Read | No | Covered Doc §10 isolate, Photo §3 |
| X04 | Trim transparent borders and keep the actual crop origin. [pixels][pix] | E | Per tile | Read | No | Covered Doc §10 trim |
| X05 | Need • Read unmasked pixels to regenerate an existing mask. Exact source stage unverified. [Rebg][rebg] [pixels][pix] | B f e | Per tile | Read | No | Part · Photo §4 PreEffect is a Processor input, no raw session stage |
| X06 | Replace pixels at a destination rectangle. [pixels][pix] | R F b p | Per tile | Write | No | Part · Doc §7.3 write_region lacks layer identity in SDK §5.13 StrokeTarget |
| X07 | Composite supplied pixels over the old target instead of replacing. [pixels][pix] | r b | Per tile | Write | No | Part · Compute §4 blend, no raw session target read |
| X08 | Need • Visit separate rectangles without allocating a whole image in plugin memory. [pixels][pix] [large files][big] | R L N U P G B M E A F | Per tile | Read | No | Covered SDK §7.9 RasterSource.read, Compute §2 grids, Kinds §2.1 |
| X09 | Need • Stream non-overlapping tiles to assemble one image. [pixels][pix] [EXR-IO][exr] | R U P B F | Per tile | Write | No | Covered SDK §7.9 RasterWriter.write_tile and finish |
| X10 | Need • Filter images at and beyond 30,000 pixels a side in bounded memory. [large files][big] [EXR-IO][exr] | n u f a e | Per tile | Both | No | Part · Photo §4 tiles, no maximum dimensions or large-coordinate proof |
| X11 | Process 8-bit RGB through a float filter and return to integer storage. [pixels][pix] [depth][depth] | R N U P G B M E A | Per tile | Both | No | Covered Photo §4 U8 and Rgba32f |
| X12 | Process 16-bit RGB through a float filter and return to integer storage. [pixels][pix] [depth][depth] | R L N U P G a | Per tile | Both | No | Covered Photo §4 U16 and Rgba32f |
| X13 | Preserve integer codes under reduced versus full 16-bit range exchange. [pixels][pix] | r f | Per tile | Both | No | Part · Photo §4 clamp lacks code range and rounding |
| X14 | Read and write finite 32-bit float RGB beyond display white. [pixels][pix] [depth][depth] | F g l | Per tile | Both | No | Covered Photo §4 F32, Compute §2 rgba32f |
| X15 | Filter CMYK plates without a silent RGB round trip. [CMYK][ink] | f g | Per tile | Both | No | Covered Compute §2 Cmyka32f, Photo §4 declared layouts |
| X16 | Filter Lab components with a specified white point. [CMYK][ink] [pixels][pix] | f g | Per tile | Both | No | Covered Compute §2 Lab32f, Photo §4 |
| X17 | Process a profiled greyscale plane with separate coverage. [pixels][pix] [modes][plates] | l f | Per tile | Both | No | Covered Compute §2 Gray32f, Photo §4 |
| X18 | Need • Preserve spot ink order and polarity through tile processing. [spot][spot] | f | Per tile | Both | No | Covered Compute §2 Spot, Photo §2 aux-channels@1 |
| X19 | Request planar or interleaved component delivery. [pixels][pix] | e f | Per tile | Read | No | Part · Compute §2 layout tags lack caller packing choice |
| X20 | Derived • Matte transparent samples onto white before analysis. [pixels][pix] | p f | Per tile | Read | No | Covered Compute §4 blend, Compute §2 association |
| X21 | Convert rendered pixels between profiles on output. [pixels][pix] [profiles](https://helpx.adobe.com/photoshop/desktop/adjust-color/color-profiles/change-a-documents-color-profile.html) | E A F | Per tile | Both | No | Covered Compute §9 convert, Compute §2 intent |
| X22 | Compute a histogram for a chosen channel. [document][doc] [channel][chan] | l g | Once | Read | No | Covered Doc §10 cx.stats histogram |
| X23 | Derived • Sample mean colour within a chosen region. [sampling](https://helpx.adobe.com/photoshop/using/tool-techniques/eyedropper-tool.html) | p g | Once | Read | No | Covered Doc §10 StatSpec mean |
| X24 | Apply a destructive filter through fractional selection coverage. [selection][sel] | R G n p | Per tile | Both | No | Covered Photo §2 Filter menu, Photo §4 selection blend |
| X25 | Host • Filter the active channel or Quick Mask. [filter example](https://www1.udel.edu/cookbook/class/Tricks/EdgeEffe.pdf#page=3) [channel][chan] | l n | Per tile | Both | No | Covered Photo §2 raster.effect |
| X26 | Show a preview at screen scale with proposed settings. [gallery](https://helpx.adobe.com/photoshop/desktop/effects-filters/get-started-with-filters/apply-filters-from-the-filter-gallery.html) [sharpening][sharpen] [upscale][ups] | N U P G | Once | Read | No | Covered UI §3.9 Preview, Photo §5 private preview |
| X27 | Need • Render at full scale and match a full-quality preview at that same scale. [gallery](https://helpx.adobe.com/photoshop/desktop/effects-filters/get-started-with-filters/apply-filters-from-the-filter-gallery.html) [sharpening][sharpen] | N U P G | Per tile | Both | No | Covered Compute §12 final agreement |
| X28 | Host • Repeat the last filter with previous settings on another layer. [repeat](https://photopixpro.com/shortcuts) | r n | Once | Write | No | Covered Photo §4 Last Filter, Photo §7.2 P10 |
| X29 | Blur a low-frequency copy with a Gaussian or median filter. [retouch][beauty] [layer][layer] | R | Per tile | Both | No | Covered Compute §4 blur and median |
| X30 | Derived • Subtract low frequencies and offset detail into a blendable layer. [retouch][beauty] [math](https://helpx.adobe.com/ae_en/photoshop/using/channel-calculations.html) | R | Per tile | Both | No | Covered Compute §4 arithmetic, channels, Doc §7.3 create_layer |
| X31 | Derived • Measure local noise and retain a profile for later passes. [noise](https://www.neatimage.com/files/ug/NIUG.EN.v6.0.pdf#page=12) [Neat Image][neat] | N | Per tile | Read | No | Covered Compute §3 probes, SDK §5.14 placement data and own frames |
| X32 | Filter noise and sharpen selected frequency ranges. [sharpening][sharpen] [noise](https://www.neatimage.com/files/ug/NIUG.EN.v6.0.pdf#page=12) | N | Per tile | Both | No | Covered Compute §4 bilateral and convolve, SDK §6.4 kernel |
| X33 | Store noise reduction and sharpening settings together as a preset. [sharpening][sharpen] | N | Once | Both | No | Covered Photo §2 asset.preset, SDK §4.6 |
| X34 | Weight smoothing by skin colour and detail scale. [mask][skinmask] [smoothing](https://imagenomic.com/StaticFiles/Portraiture2PluginUsersGuide.pdf#page=22) | P | Per tile | Both | No | Covered Compute §4 hsl_range and guided, SDK §6.4 |
| X35 | Derived • Apply a film and print colour response. [film][filmlook] | G | Per tile | Both | No | Covered Kinds §2.2 color.transform, Compute §4 lut3d |
| X36 | Derived • Add bloom, halation and spatial grain. [film][filmlook] | G | Per tile | Both | No | Covered Compute §4 blur, noise and blend, SDK §6.4 |
| X37 | Host • Export the document's colour adjustments as a lookup table. [lut](https://helpx.adobe.com/photoshop/desktop/save-and-export/export-files-to-different-formats/export-color-lookup-tables.html) | g | Once | Write | No | Part · Kinds §2.2 LUT bake lacks document stack capture |
| B01 | **Brushes and colour** · Take pressure and tilt into the stroke calculation. [pressure](https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/fill-objects-selections-layers/brush-dynamics-settings.html) | r p | Per dab | Read | No | Covered Photo §4 StrokePoint, SDK §5.6 paint.brush |
| B02 | Emit dabs with changing size, angle, tip and flow. [spacing](https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/brushes-presets/display-brush-panel-brush-options.html) [pressure](https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/fill-objects-selections-layers/brush-dynamics-settings.html) | r p | Per dab | Write | No | Covered Photo §4 Dab, Kinds §2.3 paint.brush |
| B03 | Pick up paint already under a mixer stroke. [mixer](https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/create-fill-with-patterns/paint-with-mixer-brush.html) | r p | Per dab | Read | No | Covered Photo §2 canvas-read@1 |
| B04 | Publish a sampled brush tip and dynamics in the picker. [tip](https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/brushes-presets/create-a-new-preset-brush.html) | r p | Once | Write | No | Covered Photo §2 asset.brush |
| B05 | Activate a brush preset. [tips](https://helpx.adobe.com/ca/photoshop/desktop/apply-painting-techniques/brushes-presets/get-started-with-brush-presets.html) [retouch][beauty] | R P | Once | Write | No | Covered Photo §3 brush.presets.setCurrent |
| B06 | Save current tool options to a new user preset. [tool presets](https://helpx.adobe.com/photoshop/desktop/get-started/set-up-toolbars-panels/create-tool-preset.html) | r p | Once | Write | No | Part · Photo §2 asset.preset lacks capture |
| B07 | Choose a saved tool preset. [tool presets](https://helpx.adobe.com/photoshop/desktop/get-started/set-up-toolbars-panels/create-tool-preset.html) | r p | Once | Write | No | Covered Photo §3 tool.presets.select |
| B08 | Browse named swatches. [swatches](https://helpx.adobe.com/photoshop/desktop/adjust-color/choose-colors/manage-color-swatches-and-swatch-libraries.html) | g l | Once | Read | No | Covered Doc §2 catalogue and CatalogueKind::Swatch |
| B09 | Publish a palette of named colours. [swatches](https://helpx.adobe.com/photoshop/desktop/adjust-color/choose-colors/manage-color-swatches-and-swatch-libraries.html) | g l | Once | Write | No | Covered Photo §2 asset.palette |
| B10 | Append, replace or delete entries in the user's swatch library. [swatches](https://helpx.adobe.com/photoshop/desktop/adjust-color/choose-colors/manage-color-swatches-and-swatch-libraries.html) | g l | Once | Write | No | Part · Photo §2 asset.palette lacks library mutation |
| B11 | Provide a reusable gradient with positioned stops. [gradient](https://helpx.adobe.com/photoshop/desktop/adjust-color/color-effects-techniques/edit-a-gradient.html) [library](https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/brushes-presets/manage-presets-with-the-preset-manager.html) | g l | Once | Write | No | Covered Kinds §2.13 asset.gradient, Photo §2 |
| B12 | Edit colour stops in a control. [gradient](https://helpx.adobe.com/photoshop/desktop/adjust-color/color-effects-techniques/edit-a-gradient.html) | g l | Once | Write | No | Covered UI §3.5 GradientEditor |
| B13 | Provide a repeating pattern in the picker. [pattern](https://helpx.adobe.com/in_hi/photoshop/desktop/apply-painting-techniques/create-fill-with-patterns/manage-patterns-in-the-patterns-panel.html) [library](https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/brushes-presets/manage-presets-with-the-preset-manager.html) | m | Once | Write | No | Covered Photo §2 asset.pattern |
| B14 | Export selected native presets as a reusable library. [library](https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/brushes-presets/manage-presets-with-the-preset-manager.html) | g m | Once | Write | No | Miss |
| B15 | Read and set foreground and background colours independently. [app][app] [colours](https://helpx.adobe.com/au/photoshop/desktop/adjust-color/choose-colors/set-foreground-and-background-colors.html) | R P g l | Once | Both | No | Covered SDK §5.13 app_state and set_app_state, Photo §3 |
| B16 | Sample a pixel from the current layer or the composite. [sampling](https://helpx.adobe.com/photoshop/using/tool-techniques/eyedropper-tool.html) | r l g | Once | Read | No | Covered Doc §10 pixels and isolate |
| B17 | Create, move, read and remove document colour sample points. [sampler](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/colorsampler) | g | Per layer | Both | Yes | Miss |
| B18 | Convert a colour between models under the active colour settings. [colour](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/solidcolor) | g | Once | Read | No | Covered Compute §9 convert, SDK §8.6 Colour |
| B19 | Host • Continue emitting paint when a pressed pen stops moving. [airbrush][air] | r p | Per dab | Write | No | Covered Photo §4 brush rest ticks, SDK §5.13 PointerEvent::Tick |
| W01 | **Layout and time** · Measure the selection to lay out guides. [GuideGuide](https://guideguide.me/photoshop) [selection][sel] | m t e | Once | Read | No | Covered Photo §3 selection bounds |
| W02 | Read and create native guides by axis and position. [GuideGuide](https://guideguide.me/photoshop) [guides](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/guides) | m t e | Once | Both | No | Covered Photo §3 mutable guide, Doc §5 create |
| W03 | Show or hide the host grid and guides. [grid](https://helpx.adobe.com/photoshop/desktop/use-grids-measurement-guides/alignment-grids-guides/show-or-hide-guides-grids-and-smart-guides.html) | m t e | Once | Write | No | Part · Photo §3 view state lacks toggles |
| W04 | Read and move the ruler origin. [rulers](https://helpx.adobe.com/photoshop/desktop/use-grids-measurement-guides/measure-scale/use-rulers-in-photoshop.html) | m t | Once | Both | No | Part · Photo §3 ruler origin lacks setter |
| W05 | Host • Slice a region manually or from guides. [slice](https://helpx.adobe.com/photoshop/desktop/save-and-export/save-files/create-slices-in-photoshop.html) | e m | Per layer | Write | Yes | Part · Photo §3 slice lacks geometry and creation |
| W06 | Host • Keep a slice bound to a layer's changing dimensions. [slice](https://helpx.adobe.com/photoshop/desktop/save-and-export/save-files/create-slices-in-photoshop.html) | e m | Per layer | Write | Yes | Miss |
| W07 | Host • Set a slice name, link and output type. [slice](https://helpx.adobe.com/photoshop/desktop/save-and-export/save-files/view-and-edit-slice-properties.html) | e | Per layer | Write | No | Part · Photo §3 slice has no field list |
| W08 | Enumerate named layer comps and their capture flags. [comp](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/layercomp) [options](https://helpx.adobe.com/in/photoshop/using/layer-comps.html) | M E | Per layer | Read | Yes | Part · Photo §3 comp lacks capture fields |
| W09 | Host • Save visibility, position, appearance and child comp choice together. [comps](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/create-layer-compositions/create-and-manage-layer-comps.html) | M | Per layer | Write | Yes | Miss |
| W10 | Apply a saved layer comp for a variant. [comp](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/layercomp) | M E | Per layer | Write | Yes | Miss |
| W11 | Recapture the current arrangement into a comp. [comp](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/layercomp) | m | Per layer | Write | Yes | Miss |
| W12 | Export one file per comp. [comps](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/create-layer-compositions/create-and-manage-layer-comps.html) | M E | Per item | Write | No | Part · Photo §2 io.exporter lacks comp render target |
| W13 | Set layer visibility for an animation frame. [frame](https://helpx.adobe.com/photoshop/desktop/add-video-and-animation/create-animation-frames/manage-layer-visibility-in-animation-frames.html) | e | Per item | Write | No | Covered Photo §3 set_frame |
| W14 | Host • Import video or an image sequence into an editable video layer. [video](https://helpx.adobe.com/photoshop/desktop/add-video-and-animation/organize-and-manage-video-groups/import-video-files-and-image-sequences.html) | e | Per item | Write | No | Part · Doc §10 sequence input lacks PhotoCraft video destination |
| W15 | Host • Trim or split a video layer. [timing](https://helpx.adobe.com/photoshop/desktop/add-video-and-animation/create-animation-frames/edit-video-layer-timing-and-duration.html) | e | Per item | Write | No | Miss |
| W16 | Host • Paint or clone from another time onto one video frame. [video](https://helpx.adobe.com/photoshop/desktop/add-video-and-animation/create-animation-frames/paint-and-clone-frames-in-video-layers.html) | r | Per frame | Write | No | Miss |
| W17 | Host • Rasterise the current frame of a video layer. [video](https://helpx.adobe.com/photoshop/desktop/add-video-and-animation/create-animation-frames/create-and-manage-video-layers.html) | e | Per frame | Write | No | Miss |
| W18 | Historical • Round-trip a 3D render as editable smart content. Viewer integration discontinued. [Viewer][old] [retirement][retired] | m | Per layer | Both | No | Part · Photo §7.3 external edit lacks 3D payload |
| I01 | **Files** · Read camera capture information separately from colour data. [camera](https://helpx.adobe.com/uk/bridge/desktop/organize-and-find-files/tag-and-find-files/add-metadata.html) [sensor](https://helpx.adobe.com/camera-raw/desktop/get-started/overview-and-setup/introduction-camera-raw.html) | F a | Per item | Read | No | Part · Doc §10 admitted metadata lacks a camera field projection |
| I02 | Set copyright text on derivatives. [processor][batchset] [metadata](https://helpx.adobe.com/sg/photoshop/using/metadata-notes.html) | A e f | Per item | Write | No | Part · Doc §10 metadata preservation lacks a rights writer |
| I03 | Read and update a custom namespaced metadata field. [XMP](https://developer.adobe.com/photoshop/uxp/2022/uxp-api/reference-js/modules/uxp/xmp/xmp-classes/xmp-meta) | a f | Per item | Both | No | Part · Doc §10 no custom metadata accessor |
| I04 | Choose source files and destination folders. [batch][folder] [mock-ups][mockgen] | M A e f | Once | Read | No | Covered Doc §10 pick_open and pick_folder |
| I05 | Open a picked existing document as the working document for automation. [app][app] [batch][folder] | M A | Per item | Write | No | Part · Photo §2 Open importer, no session open action |
| I06 | Close a working copy with a prompt or explicit discard policy. [document][doc] | M A | Per item | Write | No | Miss |
| I07 | Request native Save for the current document. [save](https://developer.adobe.com/photoshop/uxp/ps_reference/classes/document/) | m a | Per item | Write | No | Part · Photo §2 save paths lack a session save action |
| I08 | Request a layered PSD copy retaining masks and effects. [formats](https://helpx.adobe.com/photoshop/desktop/save-and-export/export-files-to-different-formats/photoshop-file-formats-overview.html) [document][doc] | m a e f | Per item | Write | No | Part · Photo §2 Save a Copy, Photo §6 PSD, no callable layered options |
| I09 | Save a large layered PSB with profile. [large files][big] [document][doc] | f | Per item | Write | No | Part · Kinds §2.6 staged output lacks large layered format offer |
| I10 | Choose TIFF compression, transparency and layer preservation. [TIFF](https://helpx.adobe.com/photoshop/desktop/save-and-export/save-files/save-in-tiff-format.html) | R a f | Per item | Write | No | Part · Photo §2 no native TIFF option schema |
| I11 | Encode JPEG at a chosen quality. [JPEG](https://helpx.adobe.com/photoshop/desktop/save-and-export/save-files/save-in-jpeg-format.html) [save](https://developer.adobe.com/photoshop/uxp/ps_reference/classes/document/) | M E A | Per item | Write | No | Part · Compute §9 encode_image lacks published JPEG settings |
| I12 | Encode transparent PNG assets. [PNG](https://helpx.adobe.com/photoshop/desktop/save-and-export/save-files/save-in-png-and-gif-formats.html) | E m | Per item | Write | No | Part · Compute §9 encode_image lacks named PNG offer |
| I13 | Include an ICC profile on export. [ICC](https://helpx.adobe.com/ca/photoshop/desktop/adjust-color/color-profiles/embed-color-profiles.html) | R E A F | Per item | Write | No | Covered Doc §10 still profile preservation, Compute §9 codecs |
| I14 | Derived • Interpret layer, group and smart object names as output specifications. [Generator][assets] [assets][assetgen] | E | Per layer | Read | No | Covered Photo §3 name and kind, Kinds §2.7 command |
| I15 | Derived • Produce several output sizes from one layer name. [assets][assetgen] | E | Per item | Write | No | Covered Compute §4 resample, Kinds §2.6 io.exporter |
| I16 | Derived • Stage a nested directory from a validated relative name. [assets][assetgen] | E | Per item | Write | No | Covered Doc §10 stage_folder |
| I17 | Watch named layers for changes during an enabled session. [Generator][assets] | E | Per layer | Read | No | Covered Doc §2 SavedNode, Doc §4 Watch, Photo §3 layer.changed |
| I18 | Replace previously generated assets after an edit within a started session. [Generator][assets] | E | Per item | Write | No | Part · D64 mirror ledger, no event-to-publication authority for continuous updates |
| I19 | Need • Publish staged files and reconcile individual outcomes. [batch][folder] [Generator][assets] | M E A F | Per item | Write | No | Covered Kinds §2.6 Publication and Receipt, D76 |
| I20 | Need • Read large files incrementally with source change checks. [large files][big] [EXR-IO][exr] | F | Per item | Read | No | Covered Doc §10 FileRef.read, D63 |
| I21 | Stream encoded bytes to the chosen destination. [EXR-IO][exr] [WebPShop][webp] | F | Per item | Write | No | Covered Kinds §2.6 io.exporter, D63 |
| I22 | Recognise a supported format on open. [WebPShop][webp] | F | Per item | Read | No | Covered Photo §2 io.importer manifest magic |
| I23 | Display decode options before reading full image data. [EXR-IO][exr] [SuperPNG][super] | F | Per item | Both | No | Part · Kinds §2.6 importer options, Photo §2 omits import page |
| I24 | Decode named passes to layers and nested groups in a new document. [EXR-IO][exr] | F | Per item | Write | No | Part · Kinds §2.6 staged import, Doc §7.3 create_layer has no insertion into an empty image |
| I25 | Derived • Crop or pad imported pixels to the display window. [EXR-IO][exr] | F | Per item | Write | No | Covered SDK §7.9 RasterWriter, Doc §11 |
| I26 | Decode object coverage to ordinary mask layers in an existing stack. [EXR-IO][exr] | F | Per item | Write | No | Covered Kinds §2.6 io.importer, Doc §7.3 create_layer |
| I27 | Keep original integer ID planes alongside derived masks. [EXR-IO][exr] | F | Per tile | Both | No | Part · Compute §2 r32uint, SDK §7.9 writer lacks integer layout |
| I28 | Choose between layer transparency and a separate alpha channel. [SuperPNG][super] | f | Per item | Write | No | Covered Doc §7.3 create_layer and create_channel |
| I29 | Show encoder options for precision, compression and tiling. [EXR-IO][exr] [WebPShop][webp] | F | Per item | Both | No | Covered Kinds §2.6 io.codec options, Photo §5 export page |
| I30 | Preview an encoded result before writing. [WebPShop][webp] | f | Per item | Read | No | Part · Kinds §2.6 io.preview supports staged proof, Photo §2 only file thumbnails |
| I31 | Need • Provide a bounded thumbnail for a file browser. [preview](https://helpx.adobe.com/bridge/desktop/organize-and-find-files/organize-files-and-folders/preview-images-and-edit-capture-time.html) [Camera Raw][rawopen] | f | Per item | Write | No | Covered Photo §2 io.preview, SDK §5.11 FilePreview |
| I32 | Host • Embed a file thumbnail at save time. [thumbnail](https://helpx.adobe.com/ie/photoshop/desktop/save-and-export/save-files/macos-image-preview-options.html) | f | Per item | Write | No | Part · Doc §10 auxiliary items lack thumbnail policy |
| I33 | Decode sensor samples and calibration before colour development. [sensor](https://helpx.adobe.com/camera-raw/desktop/get-started/overview-and-setup/introduction-camera-raw.html) | F | Per item | Write | No | Covered Kinds §2.6 io.codec, Compute §2 mosaic16 |
| I34 | Process raw mosaic or camera-linear data at a develop stage. [sensor](https://helpx.adobe.com/camera-raw/desktop/get-started/overview-and-setup/introduction-camera-raw.html) [workflow](https://helpx.adobe.com/ph_fil/camera-raw/desktop/get-started/overview-and-setup/camera-raw-settings.html) | F | Per tile | Both | No | Covered Photo §4 raw@1 sensor point |
| I35 | Choose output profile, depth, size and sharpening for raw development. [workflow](https://helpx.adobe.com/ph_fil/camera-raw/desktop/get-started/overview-and-setup/camera-raw-settings.html) | F | Per item | Write | No | Part · Photo §2 raw@1 lacks workflow output settings |
| I36 | Host • Request scans from a connected scanner. [scanner](https://helpx.adobe.com/photoshop/desktop/create-open-import-images/import-files/scan-images-into-photoshop.html) | f | Once | Read | No | Out D69 devices |
| I37 | Host • Acquire images directly from a connected camera. [camera](https://helpx.adobe.com/photoshop/desktop/create-open-import-images/import-files/import-images-from-a-digital-camera.html) | f | Once | Read | No | Out D69 devices |
| I38 | Open a transferred camera file through the file picker. [camera](https://helpx.adobe.com/photoshop/desktop/create-open-import-images/import-files/import-images-from-a-digital-camera.html) | f | Per item | Write | No | Covered Doc §10 pick_open, Photo §2 io.importer |
| I39 | Derived • Encode animation timing from raster layer names. [WebPShop][webp] | f | Per item | Write | No | Covered Photo §3 name, Doc §10 pixels, Kinds §2.6 io.exporter |
| U01 | **App and services** · Mount a persistent dock panel. [panels](https://developer.adobe.com/uxp/guides/explanation/concepts/entrypoints/) | R L P G B E T | Once | Write | No | Covered Photo §2 ui.panel, UI §6.1 |
| U02 | Present buttons and settings and respond to changes. [panels](https://developer.adobe.com/uxp/guides/explanation/concepts/entrypoints/) [retouch][beauty] | R L N U P G B E A T F | Once | Both | No | Covered UI §3.3 controls and events, Photo §5 |
| U03 | Register a named menu command. [panels](https://developer.adobe.com/uxp/guides/explanation/concepts/entrypoints/) | r u | Once | Write | No | Covered Photo §5 command palette, Kinds §2.7 |
| U04 | Host • Let the user bind a shortcut to a command. [shortcuts](https://helpx.adobe.com/photoshop/using/customizing-keyboard-shortcuts.html) | r a | Once | Write | No | Covered UI §3.3 shortcut, Photo §2 command |
| U05 | Read or change the host's own file or grid preferences. [preferences](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/preferences) | g a | Once | Both | No | Out Photo §3 App commands explicitly refuse preferences |
| U06 | Remember private choices for a later session. [sharpening][sharpen] [retouch][beauty] | n r g | Once | Both | No | Covered SDK §8.5 settings |
| U07 | Run an action immediately on opening a document. [scripts](https://helpx.adobe.com/photoshop/desktop/automate-tasks/automation-settings-and-presets/automate-photoshop-with-scripts.html) | a | Once | Read | No | Out D24, D99 defer Opened |
| U08 | Need • Learn which document opened at the first admitted use. [scripts](https://helpx.adobe.com/photoshop/desktop/automate-tasks/automation-settings-and-presets/automate-photoshop-with-scripts.html) | a | Once | Read | No | Covered Photo §3 document.opened |
| U09 | Observe a layer selection change and re-read the target. [listener](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/media/photoshopaction) [events](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/media/eventcodes) [layer](https://helpx.adobe.com/uk/photoshop/desktop/create-manage-layers/transform-manipulate-layers/select-layers.html) | L B T r | Once | Read | No | Covered Photo §3 selection.changed, Doc §4 |
| U10 | Observe a tool change. Forum evidence for one tool, general delivery unverified. [forum](https://forums.creativeclouddeveloper.com/t/photoshop-eyedropper-isnt-detected-with-a-listener/6370) | r | Once | Read | No | Covered Photo §3 tool.changed |
| U11 | React to a successful save. [scripts](https://helpx.adobe.com/photoshop/desktop/automate-tasks/automation-settings-and-presets/automate-photoshop-with-scripts.html) | E | Once | Read | No | Covered Photo §3 document.saved |
| U12 | React after export. [scripts](https://helpx.adobe.com/photoshop/desktop/automate-tasks/automation-settings-and-presets/automate-photoshop-with-scripts.html) | a | Once | Read | No | Covered Photo §2 hook.event exported |
| U13 | Need • Refresh a colour picker when either active colour changes. [colours](https://helpx.adobe.com/au/photoshop/desktop/adjust-color/choose-colors/set-foreground-and-background-colors.html) | g | Once | Read | No | Part · Photo §3 AppState topics, SDK §5.13 and Doc §4 disagree about the topic type |
| U14 | Host • Send a photo to a configured editor and receive a new version. [external edit](https://helpx.adobe.com/sg/lightroom/desktop/using/edit-in-lightroom-and-photoshop.html) | f | Per item | Both | No | Covered Kinds §2.7 edit_in, UI §8.4, decision D92 |
| U15 | Need • Hand off a large picture to a sibling app as a host-managed file. [external edit](https://helpx.adobe.com/sg/lightroom/desktop/using/edit-in-lightroom-and-photoshop.html) | f | Per item | Both | No | Covered Doc §11 file hand-off, decision D92 |
| U16 | Request a subject selection from the host. [subject][subject] [subject](https://helpx.adobe.com/photoshop/desktop/quick-actions/select-subject-in-images.html) | b | Once | Write | No | Covered Photo §3 select.subject, Photo §1 segmentation |
| U17 | Send subject selection to a cloud processor. [subject][subject] | b | Once | Write | No | Out D67 network |
| U18 | Run an admitted enlargement model locally, with overlap for large inputs. [upscale][ups] | U | Per tile | Both | No | Covered for an admitted local model on desktop under [D123](../decisions.md). Refuse a missing pack or unproved tile overlap. Adopt the enlarged grid separately |
| U19 | Request remote enlargement for a cloud model. [upscale][ups] | u | Per item | Both | No | Out D67 network |
| U20 | Send a layer to a local mask service and receive a matte. [Rebg][rebg] | B | Per layer | Both | No | Out D67 local-service |
| U21 | Historical • Send a cut-out request to a remote service. Current availability unverified. [remove.bg][cuts] | b | Per layer | Both | No | Out D67 network |
| U22 | Host • Send a prompt and selected context for online generative fill. [generate](https://helpx.adobe.com/photoshop/desktop/create-open-import-images/create-images/edit-images-with-generative-fill.html) [connection](https://helpx.adobe.com/photoshop/kb/troubleshoot-generative-ai-features.html) | b | Once | Both | No | Out D67 network |
| U23 | Connect a generation panel to a local image server. [Stable.art](https://github.com/isekaidev/stable.art) | b | Once | Both | No | Out D67 local-service |
| U24 | Check offline entitlement before processing. Vendor activation mechanism differs. [offline](https://www.dehancer.com/learn/article/offline-license-activation) | g | Once | Read | No | Covered SDK §8.7 entitlement, D68 |
| U25 | Activate a subscription over the internet. [activation](https://www.dehancer.com/learn/article/online-license-activation) | g | Once | Both | No | Out D67 network, D68 offline only |
| U26 | Fetch a missing face from an online font library. [missing fonts][fonts] | t | Once | Both | No | Out D67 network |
| U27 | Read the active tool identity. [app][app] | r p | Once | Read | No | Part · Photo §3 tool.changed lacks current tool getter |
| U28 | Need • Watch the active brush. Direct notification unverified. [tips](https://helpx.adobe.com/ca/photoshop/desktop/apply-painting-techniques/brushes-presets/get-started-with-brush-presets.html) | g a | Once | Read | No | Part · SDK §5.13 active brush, Doc §4 topic type differs |

## 2. Twelve extension classes

Each row describes one test assembled from documented tasks. A product need not implement the whole test.
The last column matches the capitals above. Ranges include both ends. Smaller workflows can survive more omissions.

| Class | Documented examples | Test used to count blockers | Required census rows |
|---|---|---|---|
| **R** · Retouch setup | [Beauty Retouch][beauty] | Check background and locks. Stamp visible, separate detail, group the layers and make masked dodge and burn curves. Set up the brush. Duplicate and flatten a TIFF delivery copy. | D01, D08–D10, D15, L01–L03, L05–L08, L10, L13, L15, L20, L26, L27, L31, L32, J01, J03, J04, J19, M01, M03, M04, H05, H06, X01, X02, X06, X08, X09, X11, X12, X24, X29, X30, B05, B15, I10, I13, U01, U02 |
| **L** · Luminosity masks | [TK9][tkpanel], [output choices][tkout] | Build a range from channel math. Preview it over colour, save and reload it, then use it for Levels, Curves, a solid fill and tonal blending. | D01, D08, D09, L01–L03, L08, L31, L32, L35, J03–J05, J13, J14, J19, J20, M01–M05, M16, M18, M19, M21, M25, S01–S05, S09–S11, S13, S15, H05, H06, X01, X02, X08, X12, U01, U02, U09 |
| **N** · Denoise and sharpen | [Neat Image Pro+][neat], [presets][sharpen] | Profile a selected region, tune sharpening in preview and save the preset. Record a smart filter, restrict the stack with that selection, reopen and adjust it. | D01, D08–D10, L05, O01, O04, O17–O19, O24, O25, S01, S03, H05, H11, X08, X11, X12, X26, X27, X31–X33, U02 |
| **U** · Enlargement | [Topaz Photo][top], [local processing][ups] | Start with a merged copy of the visible pixels. Crop, preview a local enlargement, resize the canvas with the image and add the result as a new layer. | D01, D05, D08–D10, D21, D23, L05, L11, L26, J01, H05, X01, X02, X08, X09, X11, X12, X26, X27, U02, U18 |
| **P** · Skin smoothing | [Portraiture 2][skinmask] and [AUREL][skinpanel] | Check for a locked background. Duplicate the layer, adjust smoothing by detail scale and skin tones, then put the result in an editable masked group for brush touch-up. | D01, D08–D10, L02, L03, L05, L07, L08, L10, L13, L15, L20, L31, L32, J01, M01–M03, H05, X01, X08, X09, X11, X12, X26, X27, X34, B05, B15, U01, U02 |
| **G** · Film and colour | [Dehancer][filmlook] and [Infinite Color][grade] | Preview film response and grain. Bake a pass, then build a masked group with curves, lookup, balance and selective colour. Vary one adjustment and restrict blending by tone. | D01, D08–D10, L01–L03, L07, L15, L20, L31, L32, L35, J03, J04, J09–J11, J13, M01, M03, M04, H05, H06, X01, X02, X08, X11, X12, X24, X26, X27, X35, X36, U01, U02 |
| **B** · Cut-outs | [Rebg][rebg] and [host refinement][maskhair] | Take the chosen layer, request a local-service matte, replace the mask, then refine hair as a selection and remove colour fringes on a new layer. | D01, D08, D09, L02, L05, L08, L11, J01, M01–M03, S01, S04, S20, S21, H05, X01, X03, X05, X08, X09, X11, U01, U02, U09, U20 |
| **M** · Mock-ups | [Mockup Generator][mockgen] and [editable artwork][mockhost] | Open and copy a template. Fit a replacement to one detached source. Edit a nested logo, scale and rotate it, update the caption and save a comp. Render each comp to a flattened RGB, eight-bit, converted JPEG. Close the scratch copy. | D01, D05, D08–D10, D15–D17, D20, L01, L02, L11, L17, L18, L27, O01–O03, O11, O12, O14, O15, T01, T02, T13, H05, H22, H23, X01, X02, X08, X11, W08–W10, W12, I04–I06, I11, I19 |
| **E** · Asset export | [Generator Assets][assets] and [host exports][artout] | Watch named groups and artboards. On save, render each comp, trim, scale and refresh transparent PNG and profiled JPEG variants in subfolders. Track each result. | D01, D10, L01–L03, L06, L11, L28, X01, X03, X04, X08, X11, X21, W08, W10, W12, I11–I19, U01, U02, U11 |
| **A** · Batch processing | [Image Processor][batchset] and [Batch][folder] | Pick a set, record a conditional plugin step, try a changed setting and re-record it. Check dirty state, run on copies, flatten and convert to eight-bit RGB. Add rights, number JPEGs and close the copies. | D05, D08–D10, D15–D17, D20, D21, D24, L01, L27, H08–H11, H16–H18, H22–H24, X01, X02, X08, X11, X21, I02, I04–I06, I11, I13, I19, U02 |
| **T** · Type panels | [TyperTools][typer] and [batch text replacement][mart] | Place captions, convert to boxes, replace wording and check missing faces. Change one run, replace a face across selected layers and resize while keeping the centre. | D01, D05, L01, L02, L05, L06, L08, L11, T01–T04, T06–T08, T12–T14, H05, U01, U02, U09 |
| **F** · Formats and raw | [EXR-IO][exr] and [Camera Raw][rawopen] | Open a layered EXR with ID passes. Choose profile handling and assign the matching profile. Keep raw IDs beside generated masks. Edit a pass and export tiled planes. For a raw file, choose an installed output profile and develop sensor data. | D05, D08–D13, D18, L01–L03, L06, L20, L31, L32, J01, H05, X01, X03, X06, X08, X09, X14, X21, I01, I13, I19–I27, I29, I33–I35, U02 |

## 3. Twenty hard operations

The links establish the behaviour at risk. The failures are proposed tests. The 2 GB layer, 500 edits and
240 dabs per second are stress cases from the brief. They are neither measured limits nor vendor promises.

| # | Rows | Operation | Failure if the contract differs |
|---|---|---|---|
| 1 | O03, O11–O15 | Edit a nested smart source | Open one of two shared instances, detach it, edit and save. Only its parent should change. Reject a return to a replaced parent. [copies][copy] [return][mockhost] |
| 2 | O01, O07–O09 | Repair a missing link | Move the file, put another at its old name and relink. Check the chosen identity and every dependent instance. A cached thumbnail can outlive its source. [links][smartlink] |
| 3 | L13, L24, L27 | Duplicate, merge, undo, reopen | Duplicate two same-named siblings. Merge one away. Rebind saved links after undo and reload. Never redirect a retired target by row number. [layers][layer] [merge][laymore] |
| 4 | L34–L36 | Split a blend threshold on a clipped stack | Feather the underlying dark limit, then release a clipped member. A single threshold loses the ramp. Releasing a clip may change layers above it. [split][split] [clip][layer] |
| 5 | J03–J05, M04 | Mask a newly created adjustment | Target the curve made earlier in this draft. A current-layer lookup may mask the original. Reject the whole draft if the new mask is invalid. [output][lum] |
| 6 | S01–S05, X24 | Respect fractional coverage | Paint a half-strength edge. A second blend squares the weight. Test an all-zero active plane separately from no selection. [selection][sel] [pixels][pix] |
| 7 | O24–O26, M08–M14 | Locate a mask in the stack | Use a sharp vector boundary, a soft layer mask and two filters with one mask. Moving the stack mask inside both passes changes the result. [filter mask][smartmask] [vector][ve] |
| 8 | X01, X08–X10, X26–X27 | Filter a 2 GB layer in tiles | Blur across every join, include the read halo and write each centre once. Compare a final-scale preview against final. A screen preview may use a lower pyramid level. [pixels][pix] [limits][big] |
| 9 | X10–X13 | Cross 30,000 pixels without changing code values | Use a thin image beyond the boundary, then a large square. Check offsets, last partial tile and both 16-bit conventions. The imaging guide distinguishes maxima of 32,768 and 65,535. [range][pix] [large files][big] |
| 10 | X15–X18, M22 | Preserve black ink, Lab white and spot plates | Round-trip a neutral built from black ink alone. An RGB detour can redistribute inks. Test Lab under the wrong white and reject exchanged spot order. [filter][ink] [inks][spot] |
| 11 | X14, X20, I27 | Keep float light separate from identifiers | Include a bright emitter, zero alpha and two adjacent integer IDs. Check highlights, alpha and exact IDs separately. Generated masks cannot restore discarded IDs. [EXR][exr] |
| 12 | H05–H07, I19 | Undo a 500-step edit | Fail the last step of a draft. Separately cancel after a Job checkpoint and undo accepted units together. Published files need a separate receipt. A step count alone says nothing about byte or call limits. [history][core] [batch][folder] |
| 13 | H11, H16–H18, H24 | Replay with altered settings | Change a parameter once, then re-record it and cancel. Compare the next run. Never replay the original destination over every file. [modal][replay] [record][rerecord] [batch][batchopt] |
| 14 | T02, T06–T08 | Preserve mixed type | Replace a word crossing two runs. Check grapheme boundaries, emphasis and unrelated spacing. A whole-layer face setter can erase one run. [type][types] [editing][changetype] |
| 15 | T12–T14 | Handle a missing font | Open offline. Preserve the requested face apart from any displayed substitute. Recheck line breaks before accepting a replacement. [fonts][fonts] |
| 16 | B01–B03, B19, H12 | Drive a brush at 240 dabs per second | Hold the pen still, then move quickly. A 60 Hz rest tick can require four dabs. Test spacing, order, seed and replay without smoothing twice. Tick rate is separate from dab rate. [airbrush][air] [recording][tools] |
| 17 | X03–X04, I14–I19 | Publish a renamed, clipped group | Move the clipping base, change the name during a render and collide two outputs. Verify dependency scope, trim origin and publication ownership before replacing files. [watch][assets] [names][assetgen] |
| 18 | D21, D23, U18 | Change grid during enlargement | Cancel after the model produces tiles. Preserve old canvas and layers. On success adopt the enlarged result once, without resampling it a second time. [modes][top] [local][ups] |
| 19 | I20–I27, I31 | Separate preview, decode and adoption | Try a truncated file, a shifted display window and a changed file after thumbnail generation. Require a new read or refusal. No partially populated document should appear. [windows][exr] [options][super] |
| 20 | M02–M03, U16–U23 | Distinguish three meanings of local | Compare a host command, an installed model and a separate server on the same computer. Deny the last route in core. Change the target mask while work runs and reject the stale result. [device][subject] [server][rebg] |

## 4. Decision check and ranked misses

The Decision column in §1 is the operation check. These boundaries affect the results.

| Decision | Credit given | Limit in the wording |
|---|---|---|
| [D57–D58][dec] and Doc §5 | One validated draft or one Job undo group per destination. | Checkpoints commit. Undo cannot take back published files. |
| [D77–D80][dec] and Photo §§3–4 | Tiled rasters, evaluated reads, selection inputs and semantic image edits. | A filter input does not give a panel raw samples. A mask edit needs usable coverage and a concrete target. |
| [D91–D93][dec] and Photo §3 | Local font matching, external edit and colour layouts. | No image story binding, native child session or whole-document conversion follows from those services. |
| [D94][dec] and Kinds §2.13 | Typed macro data and host playback. | No condition language, authoring interface or transient override rule. |
| [D67–D69][dec] and [spine §8](../00-spine.md) | Offline entitlement and local computation. | Network, loopback and device routes stay refused in core. A local server still needs a grant the gate refuses. |

### Full misses by class count

Count each uppercase class once per Miss. Ties follow census order. Zero means optional in all twelve tests.
Part and Out remain outside this ranking. Counts describe these workflows only. They do not measure popularity.

| Classes blocked | Misses | Census rows |
|---:|---:|---|
| 3 | 2 | D15, L27 |
| 2 | 6 | D16, D17, D20, L10, W10, I06 |
| 1 | 20 | D11, D18, D23, D24, L17, L18, L28, J14, O03, O14, O15, M18, M19, S20, S21, T03, T04, H08, H17, W09 |
| 0 | 50 | D04, D07, D19, L19, L23, L24, L25, L29, L30, L37, L38, L40, J15, J16, O09, M11, M15, M24, S17, S18, S22, V04, V05, V06, V07, V08, V10, T05, T15, T16, Y01, Y02, Y03, Y04, Y05, Y06, H01, H02, H04, H13, H14, H15, H21, B14, B17, W06, W11, W15, W16, W17 |

### Smallest changes for the first twenty misses

| # | Row | Classes stopped | Owner | Proposed change |
|---:|---|---|---|---|
| 1 | D15 | R M A | Doc §11 | Add a copy destination with source revision, layered or merged mode and a returned document link. |
| 2 | L27 | R M A | Doc §7.3 | Add a flatten edit with a background colour, hidden-layer policy and resulting layer identity. |
| 3 | D16 | M A | Doc §7.3 | Add a mode conversion edit that reports unsupported layers and requires a loss choice. |
| 4 | D17 | M A | Doc §7.3 | Add a precision edit with quantisation, dithering and an explicit HDR mapping choice. |
| 5 | D20 | M A | Doc §7.3 | Convert the whole document to a profile with intent and black-point policy. Validate every affected plane. |
| 6 | L10 | R P | Photo §3 | Expose a read-only background role separately from locks and stack position. |
| 7 | W10 | M E | Photo §3 | Apply a comp by id and revision. Report missing layers and the resulting state. |
| 8 | I06 | M A | Doc §11 | Let the host close a run-owned copy by id, checking revision and prompting on unexpected edits. |
| 9 | D11 | F | Compute §9 | Page installed profile descriptors by colour model with opaque ids. |
| 10 | D18 | F | Doc §7.3 | Assign a compatible profile by id with unchanged sample values. |
| 11 | D23 | U | Doc §7.3 | Add crop by canvas rectangle with an explicit policy for pixels outside it. |
| 12 | D24 | A | Photo §3 | Expose the document's modified flag relative to its last successful save. |
| 13 | L17 | M | Doc §7.3 | Scale the identified layer around a point in a named space with a sampling rule. |
| 14 | L18 | M | Doc §7.3 | Rotate the identified layer by an angle around that same typed pivot. |
| 15 | L28 | E | Photo §3 | Add an artboard group role, canvas bounds and child ownership. |
| 16 | J14 | L | Doc §7.3 | Add a solid fill initialiser with tagged colour, owner and insertion point. |
| 17 | O03 | M | Doc §7.3 | Expose intrinsic pixel extent and origin on the smart source, before placement. |
| 18 | O14 | M | Doc §11 | Issue a scoped child editing session bound to source generation, parent and sharing choice. |
| 19 | O15 | M | Doc §11 | Return a child revision through that session, rechecking parent and shared uses before one parent edit. |
| 20 | M18 | L | Photo §3 | Add an ordered active-channel selection with explicit component and saved-channel targets. |

### What the count can hide

- **Mask construction.** [Doc §7.3](../document-api.md#73-image) consumes coverage. Compute §2 defines
  `coverage32f`. SDK §§5.1 and 7.9 omit it from the writer layouts. A profiled grey plane has different semantics.
  SDK §5.13 names only a target kind. Doc §7.3 needs an actual target for a rectangular write.
- **Draft references.** Doc §5 supports made targets. Doc §7.3 takes an existing layer above which to insert,
  even in a new document. It leaves the mask target on a newly made adjustment unspecified. Photo §8.2 rates
  TK9 buildable, but its [output choices][tkout] include tonal blending. Photo §3 never defines that edit.
- **Names disagree.** SDK §7.7 calls the constructors `new_layer(spec)` and `new_channel(spec)`.
  Doc §7.3 and Photo §3 use `create_layer(spec, above)` and `create_channel(spec)`. Pick one signature per edit.
  SDK §§5.13 and 7.4 use `Topic::App` for colour state. Doc §4 gives that variant a topic id and defines a
  separate `AppState` variant. Kinds §2.6 still says `impl Preview` for file previews despite SDK §5.11 and D104.
- **Isolation.** Doc §10 isolates the selected subtree over transparent black. Photo §3 includes clipping and
  adjustment dependencies. Specify which siblings enter an isolated export and what happens when one is hidden.
- **Slots.** Kinds §2.6 gives importers an options page. Photo §2 lists export and preferences pages but omits
  import. UI §8.2 describes staged panel preview. Photo §5 promises it while Photo §2 lists preview only on commands.
  Photo §8.1 places a preview in a custom parameter editor at L1 even though Photo §2 puts that editor at L2.

### Unverified boundaries

[Adobe imaging][pix] lists RGB, grey and Lab. It does not establish direct CMYK reads by a script.
[SF ColorMixer][ink] documents CMYK and Lab filtering at eight and sixteen bits. The [mode list][plates] alone
does not prove every depth and mode combination. X10 is a requirement. [Adobe][big] warns of plugin limits.
I could not establish a universal tile callback, matching private preview pipelines or a particular model's fit.
The [Topaz guide][top] expressly excludes smart objects and smart filters from its supported workflows.
The [Neat Image guide][neat] describes an older edition. The [Portraiture manual][skinmask] documents internal
mask controls. A separate editable mask comes from the [panel example][skinpanel], with no claim about Portraiture.
The [Viewer route][old] is [retired][retired]. The [remote cut-out guide][cuts] is historical evidence only.
No test here establishes product availability, demand, speed, undo fidelity or persistence in a running app.

[dec]: ../decisions.md
[adjustmake]: https://helpx.adobe.com/uk/photoshop/desktop/create-manage-layers/color-adjustment-fill-layers/work-with-adjustment-and-fill-layers.html
[air]: https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/brushes-presets/paint-with-brush-or-pencil-tool.html
[app]: https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/photoshop
[artout]: https://helpx.adobe.com/photoshop/desktop/save-and-export/export-files-to-different-formats/fine-tune-your-export-settings-using-the-export-as-option.html
[assetgen]: https://helpx.adobe.com/photoshop/desktop/save-and-export/export-files-to-different-formats/generate-image-assets-from-layers.html
[assets]: https://github.com/adobe-photoshop/generator-assets
[batchopt]: https://helpx.adobe.com/photoshop/desktop/automate-tasks/process-a-batch-of-files/batch-and-droplet-processing-options.html
[batchset]: https://helpx.adobe.com/hk_en/photoshop/desktop/automate-tasks/process-a-batch-of-files/convert-files-with-the-image-processor.html
[beauty]: https://retouchingacademylab.com/beauty-retouch-overview/
[big]: https://helpx.adobe.com/photoshop/desktop/save-and-export/save-files/save-large-documents.html
[chan]: https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/channel
[changetype]: https://helpx.adobe.com/photoshop/desktop/text-typography/get-started-with-text/edit-text-on-a-type-layer.html
[char]: https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/characterstyle
[copy]: https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/duplicate-an-embedded-smart-object.html
[core]: https://developer.adobe.com/photoshop/uxp/2022/ps-reference/media/executeasmodal
[cuts]: https://www.remove.bg/fr/help/a/how-to-use-remove-bg-for-adobe-photoshop
[depth]: https://helpx.adobe.com/photoshop/desktop/adjust-color/color-modes/bit-depth-in-photoshop.html
[doc]: https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/document
[exr]: https://www.exr-io.com/features/
[filmlook]: https://www.dehancer.com/shop/pslr/film
[folder]: https://helpx.adobe.com/photoshop/desktop/automate-tasks/process-a-batch-of-files/batch-process-files.html
[fonts]: https://helpx.adobe.com/photoshop/desktop/text-typography/select-manage-fonts/replace-missing-fonts.html
[grade]: https://infinite-tools.com/infinite-color-plugin/
[ink]: https://simpelfilter.de/en/imaging/colormixer.html
[layer]: https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/layer
[laymore]: https://developer.adobe.com/photoshop/uxp/ps_reference/classes/layer/
[lum]: https://goodlight.us/writing/tk9/Instructions-Manual-TK9-v4.pdf#page=84
[mart]: https://github.com/souvikmaity/photoshop-batch-replace-text
[maskhair]: https://helpx.adobe.com/bg/photoshop/how-to/make-precise-selections-in-select-mask.html
[maskmake]: https://helpx.adobe.com/photoshop/desktop/create-masks/layer-masks/add-layer-masks.html
[mockgen]: https://github.com/rudzitisrihards/photoshop-mockup-generator
[mockhost]: https://helpx.adobe.com/photoshop/desktop/crop-resize-transform/transform-manipulate-reshape/create-mockups.html
[neat]: https://www.neatimage.com/files/ug/NIUG.EN.v6.0.pdf#page=48
[old]: https://helpx.adobe.com/substance-3d-viewer/desktop/get-started/photoshop-plugin.html
[path]: https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/pathitem
[pix]: https://developer.adobe.com/photoshop/uxp/2022/ps-reference/media/imaging
[plates]: https://www.evenx.com/files/Manual.QRCodeGenerator.Plugin.2.3.5.pdf#page=2
[rawopen]: https://helpx.adobe.com/camera-raw/desktop/get-started/overview-and-setup/navigate-open-save-images-camera.html
[rebg]: https://github.com/yekta/rebg
[replay]: https://helpx.adobe.com/uk/photoshop/desktop/automate-tasks/create-record-actions/change-settings-when-playing-an-action.html
[rerecord]: https://helpx.adobe.com/photoshop/desktop/automate-tasks/create-record-actions/record-an-action-again.html
[retired]: https://helpx.adobe.com/substance-3d-viewer/desktop/getting-started/substance-3d-viewer-decomission.html
[sel]: https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/selection
[sharpen]: https://www.neatimage.com/files/ug/NIUG.EN.v6.0.pdf#page=18
[skinmask]: https://www.imagenomic.com/StaticFiles/Portraiture2PluginUsersGuide.pdf#page=25
[skinpanel]: https://exchange.adobe.com/apps/cc/06bd33b5/aurel-skin-studio-retouching-plugin
[smartlink]: https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/update-linked-smart-objects.html
[smartmask]: https://helpx.adobe.com/photoshop/desktop/effects-filters/smart-filters/mask-smart-filter-effects.html
[smfil]: https://helpx.adobe.com/photoshop/desktop/effects-filters/smart-filters/apply-and-manage-smart-filters.html
[split]: https://www.adobe.com/learn/photoshop/web/compositing
[spot]: https://helpx.adobe.com/photoshop/desktop/adjust-color/color-effects-techniques/work-with-spot-color-channels.html
[subject]: https://helpx.adobe.com/in/photoshop/desktop/make-selections/automatic-color-based-selections/improved-select-subject-and-remove-background-results.html
[super]: https://static.trollreda.se/2011/11/SuperPNG-Manual5.pdf#page=5
[text]: https://developer.adobe.com/photoshop/uxp/2022/ps-reference/classes/textitem
[tkout]: https://goodlight.us/writing/tk9/Instructions-Manual-TK9-v4.pdf#page=83
[tkpanel]: https://goodlight.us/writing/tk9/tk9.html
[tools]: https://helpx.adobe.com/photoshop/desktop/automate-tasks/automation-settings-and-presets/record-tools-in-actions.html
[top]: https://docs.topazlabs.com/topaz-photo/plugins/photoshop-and-photoshop-elements
[typer]: https://swirt.github.io/typertools/
[types]: https://helpx.adobe.com/photoshop/desktop/text-typography/characters-glyphs/format-characters.html
[ups]: https://docs.topazlabs.com/topaz-photo/enhancements/upscale-and-resize
[ve]: https://helpx.adobe.com/photoshop/desktop/create-masks/layer-masks/mask-layers-with-vector-masks.html
[webp]: https://github.com/webmproject/WebPShop
