# D30 · PhotoCraft document surface: stored, readable, writable

> **Integrator note (Fable, 15 December 2026).** Task PX1 (Opus 5.5 High, Archbox), written 07:29 UTC. Census of what
> PhotoCraft stores against what a plugin may write: 81 rows, 47 reachable only by a native command that nobody has
> proposed to open. Checked on receipt: no private paths, line lengths, links. Spot check by Fable: `plugins-
> photocraft/crates/engine/src/install/command_ids.txt` has 1,057 lines. Case-demand figures rest on task text only.
> No reviewer is assigned yet. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md);
> dispatch is in the [queue](QUEUE.md).

**15 December 2026 · task PX1 · PhotoCraft pin `f488dbacd4bb` (HEAD checked, tree clean) · design docs at
plugins-home `946c1c9` · draft, not reviewed; source reading only.** Nothing was built or run. One path differs
from the brief: `LIMITS.md` and `cases.tsv` live under `docs/system/plan/design/` at `946c1c9`. To pin
field-level coverage, two more files were read by commit: `docs/system/document-api.md` (§7.3, §7.4, §8,
cited as "docapi") and `docs/system/apps/photocraft.md` (§3, cited as "pcapp"). Labels: **[O]** read in source,
**[I]** inferred, **[P]** proposal. The workflows in §4 are [I] from each case's task text; no web page was
opened.

## 0. Answer

[O] **81 rows**: 74 things a PhotoCraft document stores and an artist edits, plus 7 in the session or library.
Rows group fields that move together (S04 is five properties). By how a guest can write them:
**W 13** (typed SDK op), **C 3** (common-model edits only), **H/P 8** and **H/N 47** (only a native command;
P = on pcapp's proposed list), **U 10** (unreachable). No native command is exposed to guests today: pcapp
adds an `exposure` field and exposes nothing by default (pcapp:261). A guest can read **41** rows; **26** are
readable but not writable. The largest gap is adjustment layers: the SDK types 5 of 17 kinds and cannot edit
an existing adjustment. That blocks 5 of the 20 cases walked first, and it ranks first by cases unblocked.
Four cases are fully reachable. The SDK also names four operations or semantics PhotoCraft does not host
(§2.3); the worst is `set_frame`, which assumes frame animation PhotoCraft lacks.

## 1. Classes

| Code | Meaning |
|---|---|
| W | A typed SDK operation writes it (sdk.md §7.3, §7.7; docapi §7.3) |
| C | Only common-model edits (`tx.move_to`, `translate`, `duplicate`, `delete`) reach it |
| H/P | Only a native command writes it; on pcapp's proposed top-20 (pcapp:275). Not exposed |
| H/N | Only a native command writes it; not proposed. Not exposed |
| U | No native writer, only refused-class writers (Core, Management: docapi:2381), or absent |

A §3 row reads: id, thing, class, guest read, guest write. Below it come the type citation and the native
writer, cited at its `CommandSpec` (or its generator).

## 2. What the SDK offers a guest

**Reads.**
- common (sdk.md §7.2, line 3561): `query`, `project`, `page`, `get(NAME, BOUNDS, VISIBLE)`, `selection`,
  `catalogue`; `data(owner, key)` is the plugin's own bag only (line 3649).
- image (line 4143; docapi §7.3): `layers`, `masks`, `channels`, `selection`, `plane`, `contents`, `uses`,
  `snapshot`.
- vector (line 4190): PhotoCraft offers `contours`, `segments` and `bounds` only (pcapp:162).
- media (§7.9, line 4333): `media::Pixels` (`cx.pixels`, isolate and trim) and `media::Stats`.
- app state (line 3916): `common::AppState`.
- Text and the other families are not offered by PhotoCraft (pcapp:156).
- pcapp's outline adds the node types `path`, `guide`, `comp`, `slice`, `note` and `frame`, and the layer
  properties name, visible, locks, blend, opacity, fill opacity, clipped, label, bounds, link group, blend-if
  ranges and kind (pcapp:165).

**Writes.**
- common Tx (§7.3, line 3683): `create`, `child`, `duplicate(_tree)`, `move_to`, `translate`, `delete`, `set`,
  `set_many`, `link`, `select`, `adjust_selection`, `require`, and `set_data` (own bag).
- image (line 4151): `new_layer`, `new_adjustment`, `group`, `new_channel`, `insert_smart_filter`,
  `write_region`, `write_mask`, `set_mask`, `remove_mask`, `replace_selection`, `clear_selection`,
  `set_layer_props`, `set_frame`, `resize`, `replace_contents`.
- private image (line 4174): `pick_document`, `private_image(Blank | Copy | Picked | Child)`,
  `plan_conversion` and `apply_conversion` (Crop, Flatten, Assign, RemoveProfile, Convert, Precision),
  `adopt_new`, `seal`, `commit_child`.
- `select::subject` (line 4170).
- vector `path`, `replace`, `combine`, `stroke`: defined, but not offered by PhotoCraft (G-PHO-18).
- `common::SetAppState` (line 3916), with no permission.
- app commands (§7.5, line 3776): only an exposed id of class `Mark::Normal` (docapi:2381).

`set_layer_props` sets only name, visibility, an offered blend mode, opacity, fill opacity, and the movement,
pixel and transparency locks. It cannot set clipped, label, link group, Blend If, advanced blending, or the
artboard and lock-all locks. `new_adjustment` types only Curves, Levels, Hue/Sat master, Gradient Map and
Color Lookup (docapi §7.3).

### 2.3 Named by the SDK, not hosted by PhotoCraft

- **M1 `set_frame(frame, layer_visibility)`** assumes frame animation. PhotoCraft's `Timeline` holds only a
  video playhead, fps, duration and work area, with no per-frame layer states
  (`plugins-photocraft/crates/doc/src/video.rs:63`). Its `timeline.setFrame` is "Go to Frame"
  (`plugins-photocraft/crates/engine-core/src/cmd/timeline_cmds.rs:160`). The name also collides with the
  Frame-tool container (`plugins-photocraft/crates/doc/src/frame.rs:8`).
- **M2 Curves.** The SDK's typed curves are piecewise linear. PhotoCraft draws a natural cubic spline
  (`plugins-photocraft/crates/compose/src/adjust/tone.rs:539`).
- **M3 Color Lookup** has a "strength in [0,1]" in the SDK. PhotoCraft's `ColorLookup` has no strength field
  (`plugins-photocraft/crates/doc/src/adjust.rs:335`).
- **M4 Mask transform.** The SDK says a mask "keeps … transform". PhotoCraft's `LayerMask` has no transform
  field (`plugins-photocraft/crates/doc/src/lib.rs:250`).

## 3. Census and join

### 3.1 Layers

- **S01 Pixel layer and pixels** · W · `image.layers`, `plane`, Pixels · `new_layer`, `write_region`
  `plugins-photocraft/crates/doc/src/lib.rs:726`
  `layer.new.layer` `plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:26`
- **S02 Group** · W · `image.layers` · `group` · `plugins-photocraft/crates/doc/src/lib.rs:334`
  `layer.groupLayers` `plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:59`
- **S03 Group expanded flag** · H/N · — · — · `plugins-photocraft/crates/doc/src/lib.rs:336`
  `layer.setExpanded` `plugins-photocraft/crates/engine-core/src/cmd/group_view_cmds.rs:17`
- **S04 Name, visibility, opacity, fill opacity, blend** · W · `NAME`, `VISIBLE`, `image.layers` ·
  `SetName`, `SetVisible`, `set_layer_props`
  `plugins-photocraft/crates/doc/src/lib.rs:760`
  `layer.setProps` `plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:215`
- **S05 Locks: transparency, pixels, position** · W · `image.layers` · `set_layer_props`
  `plugins-photocraft/crates/doc/src/lib.rs:98`
  `layer.lockLayers` `plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds.rs:175`
- **S06 Locks: artboard, all** · H/P · `image.layers` · — · `layer.setProps`
  `plugins-photocraft/crates/doc/src/lib.rs:98`
- **S07 Clipping (clipped)** · H/P · `image.layers` · — · `plugins-photocraft/crates/doc/src/lib.rs:769`
  `layer.createClippingMask` `plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:254`
- **S08 Label colour** · H/N · `image.layers` · — · `plugins-photocraft/crates/doc/src/lib.rs:146`
  `layer.setLabelColor` `plugins-photocraft/crates/engine-core/src/cmd/layer_label_cmds.rs:10`
- **S09 Link group** · H/N · `image.layers` · — · `plugins-photocraft/crates/doc/src/lib.rs:798`
  `layer.linkLayers` `plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds.rs:155`
- **S10 Stack order and parent** · C · `parent`, `children` · `tx.move_to`
  `plugins-photocraft/crates/doc/src/layer_tree.rs:100`
  `layer.moveTo` `plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:456`
- **S11 Position** · C · `BOUNDS` · `common::Translate`
  `layer.translate` `plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:465`
- **S12 Layer existence (duplicate, delete)** · C · — · `tx.duplicate`, `tx.delete`
  `layer.duplicate` `plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:73`
- **S13 Per-layer XMP packet** · H/N · — (`data()` reads the plugin bag, not native XMP) · —
  `plugins-photocraft/crates/doc/src/lib.rs:815`
  `layer.xmpMetadata` `plugins-photocraft/crates/engine-vector/src/cmd/layer_xmp_cmds.rs:13`

### 3.2 Blending options

- **S14 Blend If ranges** · H/N · `image.layers` (pcapp outline) · —
  `plugins-photocraft/crates/doc/src/blend_if.rs:79`
  `layer.layerStyle.blendingOptions` `plugins-photocraft/crates/engine-core/src/cmd/layer_menu_cmds.rs:1290`
- **S15 Knockout and the five advanced switches** · H/N · — · — · `layer.layerStyle.blendingOptions`
  `plugins-photocraft/crates/doc/src/advanced.rs:73`
- **S16 Channel exclusion** · H/P · — · — · `layer.setProps` key `channels`
  `plugins-photocraft/crates/doc/src/lib.rs:802`

### 3.3 Masks

- **S17 Pixel mask: plane, enabled, linked, density, feather** · W · `image.masks`, `plane` · `write_mask`,
  `set_mask`, `remove_mask` · `plugins-photocraft/crates/doc/src/lib.rs:250`
  `layer.layerMask.edit` `plugins-photocraft/crates/engine-core/src/cmd/layer_mask_props_cmds.rs:9`
- **S18 Vector mask** · H/N · `vector.contours` · — · `plugins-photocraft/crates/doc/src/vector.rs:201`
  `layer.vectorMask.add` `plugins-photocraft/crates/engine-core/src/cmd/vector_cmds.rs:297` (11 ids)
- **S19 Smart filter mask** · W · `image.masks` · `write_mask` on the stack target
  `plugins-photocraft/crates/doc/src/lib.rs:624`
  `layer.smartFilter.disableFilterMask` `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:416`

### 3.4 Adjustment and fill layers

- **S20 Curves, Levels, Hue/Sat master, Gradient Map, Color Lookup: create** · W · `image.layers` (kind
  only) · `new_adjustment` (see M2, M3) · `plugins-photocraft/crates/doc/src/adjust.rs:233`
  `layer.newAdjustmentLayer.*` `plugins-photocraft/crates/engine-core/src/cmd/table/image/adjustments.rs:92`
- **S21 The other 12 kinds, Hue/Sat ranges and colorize, per-channel curves** · H/P · — · —
  The 12 kinds: Brightness/Contrast, Exposure, Vibrance, Colour Balance, Black & White, Photo Filter,
  Channel Mixer, Invert, Posterize, Threshold, Selective Colour, plus Hue/Sat beyond the master.
  `plugins-photocraft/crates/doc/src/adjust.rs:234`
  table `ADJ` `plugins-photocraft/crates/engine-core/src/cmd/table/image/adjustments.rs:9`
- **S22 Parameters of an existing adjustment** · H/P · — · —
  `layer.setAdjustment` `plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:402`
- **S23 Adjustment kind swap** · H/N · — · — · `layer.replaceAdjustment`
  `plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu/replace_adjustment.rs:6`
- **S24 Unsupported PSD adjustment, kept raw** · U · `image.layers` (kind) · — (no writer)
  `plugins-photocraft/crates/doc/src/adjust.rs:379`
- **S25 Fill layers: solid, gradient, pattern** · H/N · `image.layers` (kind) · —
  `plugins-photocraft/crates/doc/src/lib.rs:346`
  `layer.newFillLayer.solidColor` `plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:367`

### 3.5 Layer styles

- **S26 Effects: 10 kinds, several instances each, enabled** · H/N · — · —
  `plugins-photocraft/crates/doc/src/effects.rs:308`
  `layer.layerStyle.<kind>` `plugins-photocraft/crates/engine-core/src/layer_style.rs:1275`
- **S27 Effects visibility** · H/N · — · —
  `layer.setEffectsVisible` `plugins-photocraft/crates/engine-core/src/cmd/fx_visibility_cmds.rs:10`
- **S28 Global light** · H/N · — · — · `plugins-photocraft/crates/doc/src/effects.rs:474`
  `layer.layerStyle.globalLight` `plugins-photocraft/crates/engine-core/src/cmd/layer_menu_cmds.rs:1298`

### 3.6 Smart objects and smart filters

- **S29 Smart object creation** · H/P · `image.layers` (kind) · —
  `layer.smartObjects.convertToSmartObject` `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:279`
- **S30 Smart object contents** · W · `image.contents`, `uses` · `replace_contents`, `private_image(Child)`
  `plugins-photocraft/crates/doc/src/lib.rs:624`
  `layer.smartObjects.replaceContents` `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:317`
- **S31 Placement transform, warp, perspective, sampler** · H/N · `image.contents` · only `Translate`
  `layer.smartObjects.warp` `plugins-photocraft/crates/engine-core/src/cmd/warp_cmds.rs:841`
- **S32 Linked source and relink** · U · `image.contents` (state) · — (path parameter, refused)
  `plugins-photocraft/crates/doc/src/lib.rs:695`
  `layer.smartObjects.relinkToFile` `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:332`
- **S33 Stack mode** · H/N · — · —
  `layer.smartObjects.stackMode.*` `plugins-photocraft/crates/engine-core/src/cmd/layer_menu_cmds.rs:451`
- **S34 Plugin smart filters** · W · `image.layers` · `insert_smart_filter`, `bind_mask`
  `plugins-photocraft/crates/doc/src/lib.rs:702`
- **S35 Built-in smart filters: params, blend, opacity, visible, order** · H/P · — · —
  `layer.smartFilter.setParams` `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:454`

### 3.7 Text

- **S36 Text content and transform** · H/N · `NAME` and `BOUNDS` only (no text family offered) · —
  `plugins-photocraft/crates/doc/src/lib.rs:490`
  `type.edit` `plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:1253`
- **S37 Character and paragraph formatting** · H/N · — · — · `plugins-photocraft/crates/doc/src/text.rs:85`
  `type.setStyle` `plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:1396`
- **S38 Warp, type on a path, orientation** · H/N · — · — · `plugins-photocraft/crates/doc/src/text.rs:313`
  `type.warpText` `plugins-photocraft/crates/engine-core/src/cmd/type_extra_cmds.rs:1272`
- **S39 Character and paragraph style sheets** · H/N · — · — · `plugins-photocraft/crates/doc/src/text_styles.rs:60`
  `type.characterStyle.new` `plugins-photocraft/crates/engine-vector/src/cmd/type_styles_cmds.rs:441`

### 3.8 Shapes and paths

- **S40 Shape geometry and live-shape parameters** · H/N · `vector.contours`, `bounds` · —
  `plugins-photocraft/crates/doc/src/vector.rs:363`
  `shape.edit` `plugins-photocraft/crates/engine-core/src/cmd/vector_cmds.rs:118`
- **S41 Shape fill and stroke** · H/N · — · — · `shape.edit` · `plugins-photocraft/crates/doc/src/vector.rs:247`
- **S42 Saved paths and work path** · H/N · `vector.contours` · — · `plugins-photocraft/crates/doc/src/vector.rs:171`
  `path.set` `plugins-photocraft/crates/engine-core/src/cmd/vector_cmds.rs:166`
- **S43 Clipping path** · H/N · — · — · `plugins-photocraft/crates/doc/src/vector.rs:193`
  `path.clippingPath.set` `plugins-photocraft/crates/engine-core/src/cmd/vector_cmds.rs:192`

### 3.9 Channels and selection

- **S44 Alpha and spot channels** · W · `image.channels`, `plane` · `new_channel`
  `plugins-photocraft/crates/doc/src/lib.rs:971`
  `channel.new` `plugins-photocraft/crates/engine-core/src/cmd/channel_cmds.rs:215`
- **S45 Channel options, name, order** · H/N · `image.channels` · delete only, via C
  `channel.options` `plugins-photocraft/crates/engine-core/src/cmd/channel_cmds.rs:263`
- **S46 Selection** · W · `image.selection`, `plane` · `replace_selection`, `clear_selection`, `select::subject`
  `plugins-photocraft/crates/doc/src/lib.rs:1067`
  `select.subject` `plugins-photocraft/crates/engine-core/src/cmd/smartselect_cmds.rs:1444`
- **S47 Quick Mask** · H/N · — · — · `plugins-photocraft/crates/doc/src/lib.rs:1079`
  `select.editInQuickMaskMode` `plugins-photocraft/crates/engine-core/src/cmd/channel_cmds.rs:195`

### 3.10 Guides, grid, slices, artboards, frames

- **S48 Guides** · H/N · `guide` node · — (pcapp says "mutable"; sdk.md names no guide op)
  `plugins-photocraft/crates/doc/src/lib.rs:913`
  `view.newGuide` `plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:1536`
- **S49 Ruler origin** · H/N · `document` node · — · `plugins-photocraft/crates/doc/src/lib.rs:1065`
  `view.setRulerOrigin` `plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:1565`
- **S50 Grid** · U · — · — (a preference, not document data; `prefs.set` is refused)
  `plugins-photocraft/crates/engine-core/src/prefs.rs:1224`
- **S51 Slices** · H/N · `slice` node · — · `plugins-photocraft/crates/doc/src/slices.rs:131`
  `slice.set` `plugins-photocraft/crates/engine-core/src/cmd/slice_cmds.rs:619`
- **S52 Artboards** · H/N · `image.layers` (group) · — · `plugins-photocraft/crates/doc/src/comps.rs:155`
  `layer.artboard.set` `plugins-photocraft/crates/engine-core/src/cmd/artboard_cmds.rs:1783`
- **S53 Frame-tool containers and frame stroke** · H/N · `frame` node · — (see M1)
  `plugins-photocraft/crates/doc/src/frame.rs:8`
  `layer.frame.set` `plugins-photocraft/crates/engine-core/src/cmd/frame_cmds.rs:735`

### 3.11 Mode, depth, profile, geometry

- **S54 Colour mode** · H/N · `document` · — (a private copy can only `Convert`)
  `plugins-photocraft/crates/doc/src/lib.rs:1055`
  `image.mode.rgb` `plugins-photocraft/crates/engine-core/src/cmd/image_cmds.rs:1756` (12 ids)
- **S55 Bit depth** · H/N · `document` · — (a private copy can only take `Precision`)
  `plugins-photocraft/crates/doc/src/lib.rs:1056`
  `image.mode.bits16` `plugins-photocraft/crates/engine-core/src/cmd/image_cmds.rs:1788`
- **S56 Colour profile** · H/N · `document` (digest) · — (a private copy can only `Assign`)
  `plugins-photocraft/crates/doc/src/lib.rs:1057`
  `edit.assignProfile` `plugins-photocraft/crates/engine-core/src/cmd/color_cmds.rs:2153`
- **S57 Colour table, duotone inks** · H/N · — · — · `plugins-photocraft/crates/doc/src/mode.rs:18`
  `image.mode.colorTable` `plugins-photocraft/crates/engine-core/src/cmd/mode_cmds.rs:1000`
- **S58 Pixel size** · W · `document` · `resize`, nearest or linear only
  `plugins-photocraft/crates/doc/src/lib.rs:1053`
  `image.imageSize` `plugins-photocraft/crates/engine-core/src/cmd/image_cmds.rs:1724`
- **S59 Canvas size and crop of the live document** · H/N · — · — (a private copy can only `Crop`)
  `image.canvasSize` `plugins-photocraft/crates/engine-core/src/cmd/image_cmds.rs:1732`
- **S60 Resolution in ppi** · H/N · `document` · — · `image.imageSize` without resampling
  `plugins-photocraft/crates/doc/src/lib.rs:1054`

### 3.12 Metadata

- **S61 Descriptive XMP: title, author, keywords, copyright** · H/N · — · —
  `plugins-photocraft/crates/doc/src/lib.rs:1038`
  `file.fileInfo` `plugins-photocraft/crates/engine-core/src/cmd/file_cmds.rs:379`
- **S62 Capture metadata (EXIF)** · U · — · — (native too: `"camera":json? (read-only…)`)
  `plugins-photocraft/crates/doc/src/lib.rs:1039`
  read-only `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/info.rs:361`
- **S63 Edit history and import report** · U · — · — (read-only natively)
  `plugins-photocraft/crates/doc/src/lib.rs:1034`
- **S64 Raw PSD resources, blocks, text chunks** · U · — · — (kept for a lossless round trip)
  `plugins-photocraft/crates/doc/src/lib.rs:1041`

### 3.13 Comps, notes, data, time, history

- **S65 Layer comps** · H/N · `comp` node · — · `plugins-photocraft/crates/doc/src/comps.rs:38`
  `layerComp.new` `plugins-photocraft/crates/engine-vector/src/cmd/comps_cmds.rs:604`
- **S66 Notes** · H/N · `note` node · — · `plugins-photocraft/crates/doc/src/analysis.rs:101`
  `notes.set` `plugins-photocraft/crates/engine-vector/src/cmd/notes_cmds.rs:281`
- **S67 Measurement scale, count groups, ruler** · H/N · — · — · `plugins-photocraft/crates/doc/src/analysis.rs:80`
  `count.add` `plugins-photocraft/crates/engine-core/src/cmd/analysis_cmds.rs:1838`
- **S68 Patterns stored in the document** · H/N · — · — · `plugins-photocraft/crates/doc/src/lib.rs:1089`
  `edit.definePattern` `plugins-photocraft/crates/engine-core/src/cmd/pattern_cmds.rs:537`
- **S69 Variables and data sets** · H/N · — · — · `plugins-photocraft/crates/doc/src/variables.rs:17`
  `image.variables.define` `plugins-photocraft/crates/engine-core/src/cmd/variables_cmds.rs:136`
- **S70 Video timeline: fps, duration, playhead, work area** · H/P · — · —
  `plugins-photocraft/crates/doc/src/video.rs:63`
  `timeline.setFrame` `plugins-photocraft/crates/engine-core/src/cmd/timeline_cmds.rs:160`
- **S71 Video layer frames** · H/N · — · — · `plugins-photocraft/crates/doc/src/video.rs:26`
  `layer.videoLayers.insertBlankFrame` `plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:931`
- **S72 History states and snapshots** · U · — · — (Core: history)
  `plugins-photocraft/crates/engine-core/src/cmd/history_cmds.rs:28`
- **S73 Save encoding (JPEG/WebP quality, image count)** · U · — · — (Core: raw save)
  `plugins-photocraft/crates/doc/src/lib.rs:1127`
- **S74 3D content** · U (absent) · — · — `LayerContent` has seven kinds, none 3D; scene family not offered
  `plugins-photocraft/crates/doc/src/lib.rs:725`

### 3.14 Session and library state

- **S75 Foreground and background colours** · W · `common::AppState` · `common::SetAppState`
  `plugins-photocraft/crates/engine-core/src/doc_state.rs:484`
- **S76 Swatches library** · H/N · — · — (a `Swatch` asset installs swatches but cannot edit the library)
  `plugins-photocraft/crates/engine-core/src/presets.rs:106`
  `swatches.add` `plugins-photocraft/crates/engine-core/src/cmd/swatch_cmds.rs:649`
- **S77 Brushes, brush presets, current brush** · H/N · — · — · `plugins-photocraft/crates/paint/src/brush.rs:850`
  `tools.setBrush` `plugins-photocraft/crates/engine-paint/src/cmd/brush_cmds.rs:2363`
- **S78 Gradient, style, shape, tool, curves, document and export presets** · H/N · — · —
  `plugins-photocraft/crates/engine-core/src/presets.rs:80`
  `tool.presets.new` `plugins-photocraft/crates/engine-core/src/presets/tools.rs:552`
- **S79 Pattern library** · H/N · — · — (`pattern.import` refused)
  `pattern.presets.new` `plugins-photocraft/crates/engine-core/src/presets/patterns.rs:223`
- **S80 Actions (recorded steps)** · U · — · — (record, play and load are Core: script execution)
  `plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:28`
  `actions.play` `plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:1615`
- **S81 Colour samplers, painting symmetry, clone sources** · H/N · — · —
  `plugins-photocraft/crates/engine-core/src/doc_state.rs:95`
  `view.colorSamplers.add` `plugins-photocraft/crates/engine-paint/src/cmd/sampler_cmds.rs:217`

### 3.15 Counts

| Rows | W | C | H/P | H/N | U | Total |
|---|---:|---:|---:|---:|---:|---:|
| Document, S01–S74 | 12 | 3 | 8 | 42 | 9 | 74 |
| Session and library, S75–S81 | 1 | 0 | 0 | 5 | 1 | 7 |
| All | 13 | 3 | 8 | 47 | 10 | 81 |

Readable by a guest: 41 rows. Readable but not writable (H or U): 26 rows, namely S06–S09, S14, S18, S24,
S25, S29, S31, S32, S36, S40, S42, S45, S48, S49, S51–S56, S60, S65 and S66.

## 4. Demand: twenty cases walked to the first unreachable step

R is a read, W and C are writes, **bold** is the first step a guest cannot take; gap ids are in §5.

1. **PC052 Lumenzia** (panel): R `layers`, `selection` → R Pixels → W `new_channel` (zone mask) → W
   `replace_selection` → W `new_adjustment(Curves)` + `write_mask` → its Blend If option: **S14 → G-D**.
2. **PC053 TK9** (panel and actions): R Pixels → W `new_channel` ×n → W `replace_selection` → a sharpen
   action runs a built-in filter on a stamped layer: **S35 filter as a step → G-I** (own pixels: no parity).
3. **PC055 Raya Pro** (panel): files `Open` → `private_image(Picked)` → `seal` → W `new_layer` ×3 → W
   `write_mask` → finishing grade: **Selective Colour or Vibrance layer, S21 → G-B**.
4. **PC056 Infinite Color** (layer management): W `group` → **Colour Balance layer, S21 → G-B**. Then
   re-randomising the layers needs S22 (G-A).
5. **PC057 Infinite Retouch** (retouch buttons): C `duplicate` → W `write_region` (guest blur) → W
   `set_layer_props` (Linear Light) → W `new_layer` with 50 % gray in Soft Light → curves clipped to the low
   layer: **S07 → G-C**.
6. **PC058 Infinite Unify** (panel): R Stats → W `new_adjustment(Gradient Map)` → W `set_layer_props`
   (Luminosity) → the user tunes the stops: **S22 → G-A**.
7. **PC059 Beauty Retouch** (retouch helper): C `duplicate` ×2 → W `write_region` (frequency split) → W
   `group` → W `new_adjustment(Curves)` ×2 + `write_mask` → visual aid: **Black & White layer, S21 → G-B**.
8. **PC060 Profileschool** (retouch helper): the same split, reading 8- or 16-bit depth from `document` → R
   Stats at the picked point → W Curves for white balance. **Nothing unreachable.** Risk: M2 alters the curve.
9. **PC061 Retouching Toolkit** (checks): R Pixels → **Threshold check layer, S21 → G-B**; samplers S81 (G-Y).
10. **PC062 Web Sharp Pro** (export): `private_image(Copy, Merged)` → W `resize` (no bicubic) → W `write_region`
    (sharpen) → border: **canvas grow, S59 → G-K** (no private step grows it); copyright stamp: S61 (G-R).
11. **PC066 Pantone Connect** (panel): W `SetAppState` → **add to Swatches, S76 → G-L**.
12. **PC069 Brusherator** (panel): **read the brush and tool preset library, S77–S78 → G-N**.
13. **PC075 AnimDessin2** (script): R `document` → **blank frame on a video layer, S71 → G-O** (M1).
14. **PC076 Animator's Toolbar Pro** (panel): **timeline length and playhead, S70 → G-O**.
15. **PC083 Layer Exporter Pro** (export): R `layers` → R `cx.pixels(isolate, trim)` per layer → guest encodes →
    `pick_output_folder` + `stage_folder` → `publish`. **Nothing unreachable**; by-comp export needs S65 (G-T).
16. **PC084 Cutterman** (export): R `slice` nodes and bounds → R Pixels at 1×, 2× and 3× → staged folder.
    **Nothing unreachable.**
17. **PC101 Batch-Replace Smart Objects** (automation): `Req<Batch>` → R `contents`, `uses` → per file
    `private_image(Picked)` → W `replace_contents(AllUses)` → seal, write. Layered or linked: **S32 → G-P**.
18. **PC103 GuideGuide** (layout): R selection bounds and artboards → **write guides, S48 → G-Q**.
19. **PC118 ActionBrowser 2** (automation): **list and play actions, S80 → G-G**.
20. **PC121 Renamy 2** (layer management): R names and kinds via `project` → W `set_many(NAME)`. **None.**

First blocked step by gap: G-B 4, G-O 2, G-A 1, G-C 1, G-D 1, G-I 1, G-K 1, G-L 1, G-N 1, G-P 1, G-Q 1,
G-G 1; nothing blocked in 4 cases.

## 5. Unreachable items ranked by cases unblocked

"Walked" lists the walked cases that need the item anywhere in their main workflow. "Sample" lists other
PhotoCraft cases whose task text implies it [I].

| # | Gap | Rows | Walked | Sample | Total |
|---:|---|---|---|---|---:|
| 1 | G-B 12 untyped adjustment kinds | S21 | 055 056 057 059 061 | 107 123 | 7 |
| 2 | G-A edit an existing adjustment | S22 | 056 058 | 093 095 | 4 |
| 3 | G-N preset library and tool state | S77 S78 | 069 | 093 094 115 | 4 |
| 4 | G-L swatches library | S76 | 066 | 063 064 065 | 4 |
| 5 | G-C clipped flag | S07 | 057 059 | 107 | 3 |
| 6 | G-O video frames and timeline | S70 S71 | 075 076 | 080 | 3 |
| 7 | G-P smart object from a file; relink | S29 S32 | 101 | 105 122 | 3 |
| 8 | G-I built-in filter as a step (parity) | S35 | 053 057 059 | — | 3 |
| 9 | G-D Blend If, advanced blending, channels | S14–S16 | 052 | 107 | 2 |
| 10 | G-G list and run actions | S80 | 057 118 | — | 2 |
| 11 | G-U layer styles | S26–S28 | — | 014 107 | 2 |
| 12 | G-Q guides | S48 | 103 | 106 | 2 |
| 13 | G-R descriptive metadata | S61 | 062 | 083 | 2 |
| 14 | G-K canvas size and crop | S59 | 062 | — | 1 |
| 15 | G-V shape and path writes | S40–S42 | — | 112 | 1 |

Below the cut: G-T comps (PC083), G-Y samplers (PC061), G-S labels, G-W text (S36–S39). Past rank 4 the order
is weak. The audit's Blend If gap is real in source, but only two cases here demand it.

### 5.1 The smallest addition for each

"Older host" means a PhotoCraft build without the addition. There, a required operation fails to bind with
"Not hosted here", and `Opt<…>` returns `Unavailable` (docapi §8). Every field here is already stored and
saved natively, so older file readers see nothing new. "Wrong test" is the cheapest acceptance test that
would pass a wrong implementation.

1. **G-B · typed op.** Add the 12 kinds and the Hue/Sat ranges to `AdjustmentSpec`, generated from
   `plugins-photocraft/crates/doc/src/adjust.rs:233`, with ranges from the `ADJ` docs. Prompt: "Add adjustment
   layers to this image". Undo: one step per transaction. Older host: the missing variant fails to bind.
   Wrong test: check only the new layer's kind, which passes with every value at its default. The test must
   compare the stored value and the composite with `layer.newAdjustmentLayer.<kind>` given the same params.
2. **G-A · typed op** `set_adjustment(layer, expected_revision, spec)` over `layer.setAdjustment`. Prompt:
   "Change adjustment layers in this image". Undo: one step named "Modify <kind> Layer". Wrong test: read
   the value back from the guest's staged spec, which passes even if the host ignored the edit. Read it from
   a fresh snapshot instead, and also try a stale revision.
3. **G-N · expose** `tool.presets.select` and `brush.presets.setCurrent` as Actions, and add a Query that lists
   preset names with no file paths. Prompt: "See and switch your brushes and tool presets". Undo: none,
   because this is app state outside history; the prompt must say so. Wrong test: check the preset name
   changed, which passes while `brush_rev` stays the same.
4. **G-L · expose** `swatches.add` and `swatches.list` as a Normal library edit with library scope; import and
   export stay refused. Prompt: "Add colours to your Swatches". Undo: outside history, so the host keeps one
   revert per run. Wrong test: count +1, which misses the colour space, the spot ink name and a restart.
5. **G-C · typed field** `clipped: Option<bool>` in the `set_layer_props` patch (`layer.setProps` already
   takes it). Prompt: unchanged. Undo: same step. Older host: strict decoding rejects the new key, so the
   operation version must bump. Wrong test: clip a middle layer. That misses the bottom-layer and Background
   refusals (`layer_menu.rs:254`) and a chain split by `group`.
6. **G-O · withdraw** `set_frame` from PhotoCraft's offer (M1). **Expose** `timeline.setProps` and `setFrame` as
   Actions, and `layer.videoLayers.insertBlankFrame` and `duplicateFrame` as Edits. Prompt: "Add and change
   frames on video layers". Undo: one step per edit. Wrong test: move the playhead and check its index, which
   passes with no frame content written.
7. **G-P · typed op** `place_file(file, Embedded)`: `private_image(Picked)` in, a new smart layer with
   `SmartSource::Embedded` bytes out. Relink stays out because it takes an ambient path. Prompt: "Place files
   you choose into this image". Undo: one step. Wrong test: place a PNG and check the layer exists. A layered
   PSD would flatten silently, so place a PSD and open its contents.
8. **G-I · expose** the `filter.*` commands as Edits on a captured `PixelTarget`, with their full schemas from
   `filter_cmd!` (`plugins-photocraft/crates/engine-core/src/filters.rs:605`), and `layer.smartFilter.setParams`
   for live filters. Prompt: "Apply built-in filters". Undo: one step. Wrong test: compare with the guest's
   own blur, which proves nothing. Compare with the native command run on a twin document.
9. **G-D · typed op** `set_blending(layer, Blending { blend_if, advanced, channels })` over
   `layer.layerStyle.blendingOptions`. Prompt: "Change how layers blend". Undo: one step. Wrong test: set the
   RGB gray pair and check the stored ranges. That misses split sliders, the mode-dependent channel index in
   CMYK and Lab (`layer_menu_cmds.rs:579`) and the composite.
10. **G-G · leave out.** `actions.play` replays steps under the replayer's principal (docapi §8) and loads
    `.atn` from paths. Action browsing stays a host feature; guests get reviewed commands one at a time (§6).
11. **G-U · typed op** `set_effects(layer, Effects)`, generated from `Effect`. Prompt: "Add and change layer
    styles". Undo: one step; the edit clears `psd_raw`, so PSD export rewrites the block. Wrong test: add a
    shadow and count effects. That misses canonical order, repeated kinds and the global-light link.
12. **G-Q · typed ops** to add, move and remove guides (orientation, f64 position) over `view.newGuide`, plus
    a matching row in sdk.md for pcapp's "mutable" claim. Prompt: document.edit only. Undo: one step, since
    native guides are history steps. Wrong test: round-trip integer positions. Real guides keep fractional
    positions (`lib.rs:910`).
13. **G-R · typed op** `metadata.descriptive`, read and write, over `file.fileInfo`. EXIF gets a read-only op
    with the location and rights consent line (sdk.md §7.6). Undo: one step. Wrong test: write a title and read
    it back. That misses the unmodelled XMP properties the packet must keep (`lib.rs:1035`).
14. **G-K · typed op** `set_canvas(document, rect, anchor, fill)` over `image.canvasSize` and `image.crop`.
    Prompt: the geometry scope. Undo: one step. Wrong test: check the size only. That misses the anchor, the
    Background fill, and the shift of guides, paths, slices and count points.
15. **G-V · offer** the SDK's vector edits (`path`, `replace`, `stroke`) on `path.set` and `shape.edit`.
    Prompt: "Change shapes and paths". Undo: one step. Wrong test: compare bounds after a replace. A live
    shape would silently lose its `LiveShape` parameters.

## 6. Native commands as a surface

- **Count** [O]. The registry has 1,057 engine command ids
  (`plugins-photocraft/crates/engine/src/install/command_ids.txt`) from 131 tables: 101 core
  (`plugins-photocraft/crates/engine-core/src/install.rs:18`), 15 paint and 15 vector, installed together
  (`plugins-photocraft/crates/engine/src/install.rs:14`). Another 79 shell commands (open, save, export, free
  transform) sit outside it (`plugins-photocraft/crates/engine-core/src/shell_commands.rs:9`). docapi's 708
  came from a literal scan, which misses generated ids.
- **Registration.** Commands are declared with `cmd!`, `spec!`, `style_cmd!` and `filter_cmd!`, plus loops
  that build ids with `format!` and leak them to static strings
  (`plugins-photocraft/crates/engine-core/src/cmd/table/image/adjustments.rs:92`). There are 58
  `macro_rules!` in the engine crates.
- **No effect description.** `CommandSpec` has `id`, `label`, `menu`, `shortcut`, a `params` doc string,
  `enabled`, `run` and `journal` (`plugins-photocraft/crates/engine-core/src/registry.rs:16`). Nothing says
  what a command changes. The only signals are `journal: false` (queries; 123 static uses), the menu path, and
  the params grammar (`plugins-photocraft/crates/engine-core/src/param_schema.rs:86`). That grammar falls back
  to `Kind::Free`, and `incomplete` lists skip key checks (`registry.rs:50`).
- **Existing policy.** The MCP gate is a file-centric denylist. It refuses `file.*` except 13 ids, path-taking
  smart-object commands and ambient paths (`plugins-photocraft/crates/automation/src/workspace.rs:737`).
  `Session::authorize` (`plugins-photocraft/crates/engine-core/src/lib.rs:309`) is re-run for each nested
  `actions.play` step. `independent_of_document` (`plugins-photocraft/crates/engine-core/src/jobs.rs:818`)
  lists prefixes that never edit a document.
- **Building a guest-safe allowlist** [P], in five steps:
  1. Add a required `effect` field (`Query`, `Edit(scope)`, `Action`, `Core`, `Management`) and an `exposure`
     field to `CommandSpec`, so an unclassified command does not compile.
  2. Seed `effect` from `journal`, the menu roots (`file.`, `prefs.`, `plugin.`, `actions.`, `history.`,
     `file.scripts.`) and path keys.
  3. Refuse any command whose schema has `Free` or that is on an `incomplete` list.
  4. Classify by hand every command that itself calls `Session::execute`: batch, actions, data sets, comps,
     droplets.
  5. Add a CI test that fails on any unclassified id (docapi §8).

  Reviewing about 1,057 ids takes days, not hours.
- **Five commands no guest may reach:**
  1. `plugin.install` and `plugin.remove` (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:277`).
     They install unreviewed code or remove another package.
  2. `actions.play` and `actions.load` (`plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:1615`,
     `plugins-photocraft/crates/engine-core/src/cmd/atn_cmds.rs:150`). Replay runs steps under the replayer's
     principal, which launders authority, and loading reads paths (L-015).
  3. `prefs.set` (`plugins-photocraft/crates/engine-core/src/prefs/cmds.rs:409`). Plug-in folders, scratch
     disks and ambient paths would widen every later grant.
  4. `file.scripts.scriptEventsManager` and `file.automate.createDroplet`
     (`plugins-photocraft/crates/engine-core/src/cmd/automate_cmds.rs:1204`, `:1172`). Their triggers and
     executables outlive the session.
  5. `history.clear` and `edit.purge.all`
     (`plugins-photocraft/crates/engine-core/src/cmd/history_menu_cmds.rs:89`,
     `plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds.rs:386`). They destroy the user's undo
     beyond recovery.

## 7. Register links and doubts

- **Register.** §5 is PhotoCraft's G3 list for **L-020** (automation session depth). Leaving out G-G holds
  playback until the **L-015** replay brokers exist. §6 is the allowlist that D08's PC-G7 (command-class
  grants) needs. D15 §2.7 gives one `execute` per command, the undo model assumed in §5.1.
- **Doubts.** Demand rests on task text [I]; PC052, PC053 and PC055 are the least certain. pcapp and sdk.md
  disagree on guides. Neither says whether `image.layers` returns adjustment parameters; this census assumes
  it does not.
