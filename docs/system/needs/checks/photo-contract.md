# Photo and RAW review

12 December 2026 · Pass 11 · [PhotoCraft](../../apps/photocraft.md) · [LightCraft](../../apps/lightcraft.md)

A panel can calculate a useful mask and still put it on the wrong layer. A RAW stage can
receive the right dimensions and start on the wrong colour site. An export can succeed
and still fail to enter the library. D140–143 give those operations separate checks.

## Recount

Use the [recovered census](../photo-ops.md#1-operation-census) as the immutable task list.
This review checks an author's route on desktop. It does not measure product compatibility.
The original, the independent reading at `ea29e04` and the proposal after `c86dda7` and
`672ba39` use the same order **covered / partial / missing / excluded**.

| Operation IDs | Rows | Original | D139 checked | D143 |
|---|---:|---:|---:|---:|
| D01–D26 | 26 | 10/4/11/1 | 7/7/10/2 | 21/2/1/2 |
| L01–L40 | 40 | 15/11/14/0 | 11/15/14/0 | 19/9/12/0 |
| J01–J20 | 20 | 8/9/3/0 | 2/15/3/0 | 10/7/3/0 |
| O01–O26 | 26 | 8/14/4/0 | 6/16/4/0 | 16/9/1/0 |
| M01–M26 | 26 | 6/15/5/0 | 2/19/5/0 | 15/6/5/0 |
| S01–S24 | 24 | 4/15/5/0 | 2/17/5/0 | 13/6/5/0 |
| V01–V10 | 10 | 3/1/6/0 | 3/1/6/0 | 3/1/6/0 |
| T01–T16 | 16 | 1/10/5/0 | 1/10/5/0 | 1/10/5/0 |
| Y01–Y06 | 6 | 0/0/6/0 | 0/0/6/0 | 0/0/6/0 |
| H01–H26 | 26 | 7/9/9/1 | 7/9/8/2 | 7/9/8/2 |
| X01–X37 | 37 | 30/7/0/0 | 27/10/0/0 | 33/4/0/0 |
| B01–B19 | 19 | 15/2/2/0 | 10/7/2/0 | 13/4/2/0 |
| W01–W18 | 18 | 3/8/7/0 | 2/9/7/0 | 3/8/7/0 |
| I01–I39 | 39 | 19/17/1/2 | 13/23/1/2 | 26/11/0/2 |
| U01–U28 | 28 | 15/3/0/10 | 13/5/0/10 | 16/2/0/10 |
| **All** | **361** | **144/125/78/14** | **106/163/76/16** | **196/88/61/16** |

Require a named action with admitted inputs, a constructible target and a way to observe
the result. A host duty such as reopening an installed filter can qualify without a
command to perform it. A desired action from a script needs a real call. A projection
alone gives no edit. Give partial credit for a useful operation with missing semantics,
missing for no route, excluded only for an explicit boundary. A supported subset of
formats can establish a single task such as encoding a JPEG. It cannot establish the
whole product's delivery workflow.

**Reproduce the grade for any ID.** Start with the original Decision cell for that exact
task. Apply the corrections below in order, once each. All other cells retain their grade
and stated boundary. Treat historical command names as evidence only. Use the current
[SDK](../../sdk.md#77-family-calls) and the [image contract](../../document-api.md#73-image)
for spellings. There are 361 distinct IDs and 361 distinct task strings before citations.

1. Move D04 to excluded because the [host refuses window management](../../apps/photocraft.md#app-commands).
   H01 is excluded by the [history boundary](../../permissions.md#documentread). H02 asks for a
   new host snapshot action and stays missing.
2. Move the following **38** original covered rows to partial at D139.

| IDs | What the old route could not do |
|---|---|
| D03 D12 | Pick a second authorized document or start a blank image with a usable root |
| D21 L20 L31 L32 W13 | Call the named resize, grouping, layer patch or frame write through the SDK |
| L26 J01 X30 I26 I28 | Agree on the layer constructor, place and alpha destination |
| J03 J05 J06 J08 J09 | Construct the typed adjustment and supply its payload |
| O04 M05 S13 U16 B07 | Bind a listed command to arguments and a result |
| O12 | Resolve intrinsic grid, use set and generation from an occurrence |
| M21 M22 M25 S05 | Write scalar coverage, select a named plane and combine fractional strengths |
| X03 X04 B16 | Resolve the outside clipping base disagreement or recover the signed origin |
| B02 B03 B18 | Submit a dab, borrow pre-step paint or select the active non-RGB conversion settings |
| I04 I16 | Pick a write root, finish its children and submit the folder |
| I33 I34 | Deliver calibration through stream setup and distinguish processing points |
| U15 | Request a sibling image handoff and identify its recipient and receipt |

3. Move these **90** distinct partial or missing rows to covered under D140–143. Of those,
   33 restore a corrected grade. The other 57 gain a route against the original census.

| IDs | Contract | Operation that earns the grade |
|---|---|---|
| D03 D12 D13 D15 I05 I06 | [Private work](../../document-api.md#private-image-work) | Pick the second source separately. Start `Blank`, `Picked` or `Copy` with initial precision, resolution, profile and layered or merged policy. End by explicit discard, adoption or seal. |
| D11 D16 D17 D18 D19 D20 D23 L27 | [Conversions](../../document-api.md#private-image-work) | Page compatible profiles. Plan crop, flatten, tag change, profile and mode conversion or quantization. Colour and precision conversion here use a rendered copy. Never infer consent to flatten. |
| D24 D25 L10 | [Photo fields](../../apps/photocraft.md#common-model-outline) | Read dirty state, display name and background role separately. None is authority to replace a file. |
| D21 L09 L20 L31 L32 L33 W13 | [Image edits](../../document-api.md#image-targets-and-planes) | `resize`, ordered `group`, `set_layer_props` with independent locks, blend and opacities, and `set_frame` with a checked visibility list. |
| L26 J01 X30 I26 I28 | [Family calls](../../sdk.md#77-family-calls) | Seal composite, pixels, detail difference or decoded mask. `new_layer` takes a place and raster. `new_channel` can preserve alpha separately. |
| J03 J04 J05 J06 J08 J09 | [Adjustment payloads](../../document-api.md#image-targets-and-planes) | `new_adjustment` accepts channel curves, levels, master hue/saturation, a stop list or LUT. Updating an existing adjustment remains distinct. |
| O01 O02 O03 O07 O11 O12 O14 O15 | [Native child](../../apps/photocraft.md#private-copies-and-mask-edits) | `contents`, `uses`, explicit availability, intrinsic size, `DetachHere` or `AllUses`, then `replace_contents` on a fitted raster or `commit_child` for one embedded generation. |
| J02 M02 M03 M04 M05 O24 | [Stored planes](../../document-api.md#image-targets-and-planes) | Read stored coverage or a selection via `plane` then `pixels`, or seal constants or computed tiles. `write_mask` targets an exact slot on an existing layer, a new curve or a filter stack. |
| M07 M08 M09 M10 M12 O26 | [Mask edits](../../document-api.md#image-targets-and-planes) | `set_mask` on the identified pixel or stack mask for enabled, density, feather and link. `remove_mask` discards one mask. |
| M21 M22 M25 M26 | [Channels](../../document-api.md#73-image) | `new_channel` takes alpha or spot data. Select a named alpha by id, read strength and restore polarity on `write_region` to a saved channel. |
| S02 S04 S05 S06 S08 S09 S10 S11 S12 S16 | [Selection](../../document-api.md#73-image) | Read the plane by rectangle. Use a coverage writer for bounds, ones, complement, saved alpha, pixel alpha or rectangular extrema. `replace_selection` combines strengths. `clear_selection` restores absence. |
| S19 | [Coverage plane](../../document-api.md#image-targets-and-planes) | Inverse-map destination pixel centres through the author's translation, rotation or nonzero scale. Sample the captured selection in bounded rectangles with bilinear weights and zero outside the image. Seal the full grid and `replace_selection` under the captured epoch. No layer moves. |
| X03 X04 B16 | [Rendered grid](../../sdk.md#79-pixels-in-session-code) | `pixels` with strict subtree isolation or admitted backdrop. Use `grid` and `read` for a trimmed sample. Outside clipping dependencies are refused. |
| X05 X06 X07 | [Plane targets](../../document-api.md#image-targets-and-planes) | Read a pixel layer before its mask. Copy or composite into a sealed source, then `write_region` to the captured layer. |
| B02 B03 | [Dab stage](../../sdk.md#56-paintbrush) | Iterate fixed steps, optionally `pickup` before the step and push explicit dabs. The host alone stamps. |
| I04 I16 | [Folder stages](../../sdk.md#78-files-clipboard-media) | Pick input and output separately. `stage_folder`, create and finish children, then publish the complete new folder. |
| I11 I12 I23 I24 I30 | [Provider calls](../../sdk.md#511-providers) | Typed JPEG and PNG encodes, frozen import options, `init` and nested grouping, and `FilePreview` on a sealed encoded item before delivery. |
| I33 I34 | [RAW stages](../../compute.md#raw-stages) | Decode calibrated unsigned sites and bind the exact sensor or camera point with the process version. A stage cannot silently replace demosaic. |
| U13 U28 | [App state](../../document-api.md#4-watch-committed-changes) | Watch `Topic::AppState` for each colour and the brush, then reread. A tool change has its own event. |
| U16 | [Host selection](../../apps/photocraft.md#app-commands) | `select::subject` binds the source layer, image, epoch and mode. No inference model implied. |

**Five corrections remain partial.** O04 can insert a filter with conversion but lacks
a standalone selected-set conversion. S13 can calculate luminance from pixels but cannot
request the host's specific luminosity command. B07 has brush selection without a typed
tool-preset invocation. B18 has tagged conversion without the active multi-model settings.
U15 has a host policy for large files without a general author call. A configured external
editor return (O16, U14) is narrower.

J07 still requires revision of an existing adjustment. Its constructor now supplies units.
J19 and J20 can combine two saved alpha planes with author code. They lack complete source
component and spot access for arbitrary operands. S19 specifically asks for a derived
operation. An author can set its edge policy. That does not reproduce native shape
antialiasing or a host's colour-range and feather rules in S07, S14 or S15.

For I18 the mirror ledger now handles reviewed replacement. A watch still cannot invent
a user start or turn an arbitrary event into a publication. O13 covers an embedded native
child but lacks general layered replacement from another format. M06 still lacks arbitrary
mask transform transfer. X13 still lacks exchange between two integer conventions. I27
needs persistent integer planes. I35 needs one typed developer output recipe. Neither
a mandatory adjustment nor an extra channel can be inferred from the app registry.

### Unchanged covered routes

These groups identify the operation behind the other **106** covered rows. For unchanged
partial, missing and excluded rows use the task and exact shortfall in §1 of the census.

| IDs | Public route or host duty |
|---|---|
| D01 D05 D06 D08 D09 D10 D26 L01 L02 L03 L05 L06 L07 L08 L11 L13 L15 L16 | [Common model](../../sdk.md#72-reading) root, active, selection, typed projections, transform and saved links. Use name and visibility edits, duplicate, move and translate on scoped nodes. |
| J17 J18 O17 O18 O19 O20 O25 | PhotoCraft generator and live adjustment slots. Host inserts and reorders filters, exposes public parameter values, reopens the bound page and applies the stack mask once. |
| O16 U14 | `cx.edit_in` with a rendered copy and explicit user return, never a guest launch. |
| M01 M16 S01 S03 V01 V02 V03 T12 | Image metadata, selection epoch, `Coverage::Selection`, read-only path contours, segments, bounds and installed faces. |
| H05 H06 H07 H11 H12 H22 H23 | `doc.edit`, Job undo group, recorded arguments and accepted samples. Recurse by approved folder pages and use the item name plus a serial in `out.file`. |
| X01 X02 X08 X09 X11 X12 X14 X15 X16 X17 X18 | Evaluated targets and bounded tiles. Match host numeric, colour and named ink layouts. Reject an unsupported combination before invoking the processor. |
| X20 X21 X22 X23 X24 X25 X26 X27 X28 X29 | Composite, profile conversion, statistics, native target and coverage, private preview, matching final request, repeat and blur. |
| X31 X32 X33 X34 X35 X36 | Pinned own frames and placement data, [image kernels](../../compute.md), presets, LUTs, absolute-coordinate noise and author kernels. |
| B01 B04 B05 B08 B09 B11 B12 B13 B15 B19 W01 W02 | Sample pose, brush and colour assets, swatch catalogue, gradient editor, user-driven app state, timed strokes, selection bounds and mutable guides. |
| I13 I14 I15 I17 I19 I20 I21 I22 I25 I29 I31 I38 I39 | ICC preservation, layer name parsing, resampling, saved-link watches, receipts, stamped ranges, byte sinks, format magic, padded tiles, options, thumbnails, picked import and author-encoded timing. |
| U01 U02 U03 U04 U06 U08 U09 U10 U11 U12 U18 U24 | Panel and menu registration, shortcuts, settings, admitted events, qualified desktop inference and offline entitlement. U18 grades computation with proved overlap only. |

The 12 class lists expand to the same **399** (operation, class) pairs as the uppercase
tags, counting each pair once. The enlargement and skin-smoothing lists have no remaining
uncovered required IDs. That result cannot certify a whole workflow. The enlargement list,
for example, omits the working-copy step mentioned in its scenario and never tests a model.
The luminosity workflow still needs M18–19 and J14. The cut-out test explicitly requests
U20, a refused local server.

## Manual sample

Read on 12 December 2026. These are observations of user-visible behaviour. None establishes
a foreign API. Parsing the original capability cells counted 492 link occurrences and 184
distinct literal URLs. Of 361 rows, 202 cite the Adobe help host and 168 cite its developer
host. The sets overlap. 109 cite only the latter. Those are design prompts without independent
source confirmation here. No developer target was opened. Other unsampled rows retain their
original evidence limitations.

| Tasks | Primary user evidence | Consequence for the design |
|---|---|---|
| D18–20 | [Assign, remove and convert](https://helpx.adobe.com/photoshop/desktop/adjust-color/color-profiles/change-a-documents-color-profile.html) distinguishes unchanged sample numbers from an appearance-preserving conversion. | Compare the stored samples as well as the displayed image. |
| O10–15 | [Embedded copies](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/duplicate-an-embedded-smart-object.html) can follow the original or keep independent edits. | A sharing choice is necessary. This does not establish a guest child editor or a share-on-duplicate call. |
| O17–26 M03–05 | [Filter order and controls](https://helpx.adobe.com/photoshop/desktop/effects-filters/smart-filters/apply-and-manage-smart-filters.html), [mask density, feather and selection](https://helpx.adobe.com/photoshop/desktop/effects-filters/smart-filters/mask-smart-filter-effects.html) and [layer masks](https://helpx.adobe.com/photoshop/desktop/create-masks/layer-masks/add-layer-masks.html) distinguish filter settings and painted coverage. | The single cumulative mix comes from PhotoCraft's own source, not an inferred vendor equation. |
| B01 B19 | [Pressure and stationary airbrush](https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/brushes-presets/paint-with-brush-or-pencil-tool.html) describe accumulating paint while the pointer rests. | Time steps are necessary. No particular tick rate or third-party brush behaviour follows. |
| H22–24 I14–18 | [Batch destinations and serials](https://helpx.adobe.com/photoshop/desktop/automate-tasks/process-a-batch-of-files/batch-and-droplet-processing-options.html) and [assets from layer names](https://helpx.adobe.com/photoshop/desktop/save-and-export/export-files-to-different-formats/generate-image-assets-from-layers.html) show multiple outputs and refresh after edits. | A name describes intent. The broker independently verifies ownership. |
| I33–35 | [Camera Raw save options](https://helpx.adobe.com/camera-raw/desktop/get-started/overview-and-setup/navigate-open-save-images-camera.html) distinguish a linear demosaiced copy, original data and previews. | Keep each role distinct. No claim of direct access to sensor codes follows. |
| D21 U18 PC001 | [Topaz size controls](https://docs.topazlabs.com/topaz-photo/enhancements/upscale-and-resize) distinguish fixed-size filtering from automation. | Produce the new grid in a separate job. |
| U14 LC097 | [Lightroom external editing](https://helpx.adobe.com/lightroom-classic/desktop/work-with-external-editors/open-lightroom-photos-external-applications.html) distinguishes rendered and plain copies, originals and stacking. | The two proposals admit only rendered returns. |

## Product decisions

The table records pass 11. Use the final arrow on each of the [28 PhotoCraft rows](../../apps/photocraft.md#82-the-checked-rows)
and [28 LightCraft groups](../../apps/lightcraft.md#82-the-checked-rows). Use the
[photo](photocraft-workflows.md) and [catalogue](lightcraft-workflows.md) inventories for
200 separate proposed tests. The product rows have their own boundaries and include
additional products. The counts do not measure installed plugins.

| App | Buildable on paper | Loss | Blocked | Changes from revision 2 |
|---|---:|---:|---:|---|
| PhotoCraft | 5 | 21 | 2 | 3.6, 3.7, 3.10, 3.14, 3.17, 3.18, 3.24, 3.27 and 3.28 move to loss |
| LightCraft | 5 | 18 | 5 | 3, 4, 10, 11, 13, 14 and 23 move to loss |

Pass 20 moves PhotoCraft 3.4 to loss, giving **4/22/2**. The paired layer and mask in PC015
still fit. The [earlier check](photo.md) also raised D12, a missing picker source. Show two
different tones at the same coordinate before and after changing the draft. A generic colour
picker cannot promise which image is sampled. Require a host-defined source and mapping,
then reject an expired preview. Do not grant a guest readback of private pixels. The separate
361-task census has no row requiring that picker on that preview.

Two independent inventory reviews and a separate review of the census preceded the final
grades. I kept the stricter reading on PhotoCraft 3.18 and 3.27. A valid isolated subtree
does not solve an outside clipping dependency. A rendered HDR merge does not retain a
typed depth plane. For 3.12 the task ends with an exported file and a panel-rendered
preview. Installing that file is a separate user action. A packaged font cannot register
a freshly generated file. The 3.1 designer must bind imported coverage durably and
distinguish it from a live selection. A host-only overlay cannot provide the pixels.

The earlier LightCraft reading supported only 19, 22 and 27. D143 also supplies 2 and 6
for the studied local operations. Require captions and final measured bytes in the former
and a user-started, reviewed mirror in the latter. Neither grade includes unattended
deletion or a remote acknowledgement. Row 13 can return an admitted fusion but lacks a
way to resume an unfinished multi-unit image. Row 25 retains only a proposed catalogue
snapshot, excluding environment backup. See the [source checks](lightcraft-workflows.md#reading-the-tests).

## Bounded checks

These calculations ran against small independent models of the design. They are reproducible
without an app. The related host tests below are still required.

| Calculation run | Observation | Test to require on the host |
|---|---|---|
| All 289 pairs of strengths 0/16 through 16/16 | Max plus min equalled the input sum. Saturating difference plus min equalled the first input. Double inversion restored every value. | Write a selected-areas alpha where stored 0.25 means 0.75 selected. Check copy, undo, reopen and clear versus an active zero plane. |
| Start at 0.25, double, square, mix by 0.5 | Mixing once gives 0.25. Mixing after both individual passes gives 0.2578125. | Compare the native stack in `smart_cmds/rendering.rs:132–145` with cached preview, disabled filters and final output. |
| Origin −8 through 8, width 1–8, scale ¼, ½, 1, 1½ or 2 | Across 3,444 output samples, 864 mapped incorrectly when starting at the unrounded requested edge. | Round the outer edges out, use the returned grid and apply a nonzero trim offset. Try a clipped group with a hidden base outside the grant. |
| Every partition of twelve 60 Hz intervals into input batches | 2,048 partitions gave 48 timed steps at 240/s with no residual. | Repeat with a fractional final step and recorded release, then lose the pickup target during a device reset. No default dabs or retarget. |
| Pattern periods 2 and 6 on both axes, all active origins modulo period, crop offsets 0–2, tile offsets 0–3, neighbours −1 through 1 | All 51,840 index pairs agreed after one translation to sensor coordinates. Resetting to tile-local phase changed 49,248 pairs. | Compare actual cropped band and full renders. Reject the same file with missing calibration, repeated balance or a proxy source. |
| Both drain directions, 0–16 delayed outputs, ring capacity 1–5, each initial fill from empty to full | 680 cases preserved count and order after making space, including a full ring at end of input. | Truncate a named pass, replace the source after preview, seek before drain and withhold the last packet. No stale frame, partial layer group or published prefix. |
| Permute five saved versions and find each original | Of 600 lookups, ordinal lookup selected a different version 480 times. Keyed lookup preserved all 600. | Repeat after compaction and revoke one field between pages. For 100,000 rows the idealized 1 MiB page needs 25 calls at 256 bytes per row and 49 at 512 before overhead. |
| Vary publication eligibility and completion, current source, live approval, verified bytes, durable batch, duplicate delivery and undo | All 256 Boolean cases matched the rule that the first six must hold for consumption. Undo kept the consumed flag. Repeated delivery added no second item. | Crash after file movement and again after journal append. Reconcile an unknown outcome. Swap the saved root or replace a target outside the app and verify refusal. |
| Adjacent integer identifiers 16,777,216 and 16,777,217 through binary32 | Both became 16,777,216. | Preserve typed integer bits or report loss. Never recover them from generated masks. |

A 30,000-square RGBA float raster occupies 14,400,000,000 bytes before scratch. Its float
mask alone takes 3,600,000,000. Tiling limits guest residency, not total storage. Reserve
the output, mask, undo, halo, concurrent encoders and model live set separately. No such
image, model, foreign codec or editor was run.
