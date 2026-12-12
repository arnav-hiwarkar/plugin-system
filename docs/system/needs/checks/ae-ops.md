# Motion session operation check

12 December 2026

**Historical self-check.** For the [independent recount](motion-recount.md), the reviewer required an author
to construct the input and recover the same logical target. That leaves 193 document routes, of which 176
also pass an SDK consistency check. Use the recount when deciding what to build.

This checks all 234 rows in the [operation census](../ae-ops.md#1-operation-census) against the whole
[document API chapter](../../document-api.md). The before column uses the chapter at `fe36910`. The after
column uses the edited chapter. This is a check of the paper contract.

| Stage | Covered | Partly | Missing | Total |
|---|---:|---:|---:|---:|
| Before | 35 | 130 | 69 | 234 |
| After | 229 | 0 | 5 | 234 |

Covered requires a callable route with the needed types, units, identity and ordering. Partly means the chapter
has a relevant part but leaves a required step or field open. Missing means the operation has no useful route.
Per-app offers must still advertise the named operations. The after verdict credits the proposed host bindings
where their inputs and typed results are defined. The class count is the number of capital letters in the
census row. It counts required uses in the twelve scenarios, including cases where only the read side is needed.

The check counts brokered file reads and writes, explicit host-confirmed actions, and named, versioned command ids.
Source paths are broker-approved relative paths. The source product's raw paths and command numbers carry no
requirement here. External encoder dispatch is a reviewed host action on a target from the app's offer. The core
refuses system calls, raw sockets, devices, script execution and global shortcut registration. Only sockets,
script execution and scheduling, shell commands and global shortcuts have dedicated rows in this census.

## Rows with a gap before the edit

| Row | Class count | Before | What was missing | After | Fix or boundary |
|---|---:|---|---|---|---|
| L01 | 11 | Partly | layers returns ids, but stack order and typed kind lookup are unspecified. | Covered | §7.1: top-to-bottom layers, role and stable ids. |
| V01 | 10 | Partly | Tree traversal exists; no fixed group kinds, field order or layer schema. | Covered | §7.1: Node::children/parent/ty plus ordered KindSpec::props. |
| K01 | 10 | Partly | Keys carry ids, time and values; page enumeration order is unspecified. | Covered | §7.1: keys by increasing time in the requested local-clock span. |
| V02 | 9 | Partly | Schema keys differ from names; motion field and effect kind identities are undefined. | Covered | §§2, 7.1: kind and field key separate from common.name and node id. |
| V07 | 9 | Partly | PropSpec has useful metadata; no concrete motion fields or per-field interpolation offer. | Covered | §§2, 7.1: typed PropSpec, dimensions, clock, bounds and key eligibility. |
| V08 | 9 | Partly | Node::source and set exist; named typed static and keyable motion fields are missing. | Covered | §§2, 7.1: source on the named Prop<T>, then tx.set only for static base. |
| L14 | 8 | Partly | Layer transform is named; no anchor, position, scale, orientation, rotation or opacity field types. | Covered | §7.1: typed motion.transform child and its fields. |
| L20 | 8 | Partly | Timeline says expose spans; no typed motion trim field or clock. | Covered | §7.1: set half-open motion.layer.span in composition ticks. |
| V03 | 8 | Partly | ChildSpec declares static kinds and counts; no per-parent eligibility call. | Covered | §2: Node::child_slot checks the captured slot. |
| V04 | 8 | Partly | Create returns Made; group slots and supported child types are unspecified. | Covered | §§5, 7.1: create with explicit group slot and carry Made in the draft. |
| V10 | 8 | Partly | Host order and selected_properties exist; no reproducible stack, group and field ordering. | Covered | §9: captured selection_in and explicit order independent of clicks. |
| V17 | 8 | Partly | Doc::node resolves a retained id; no public saved-link round trip when the lease retires. | Covered | §§2, 7.1: doc.node within a lease, then save_link and resolve_link across calls. |
| P01 | 7 | Partly | Root, active and selection exist; no distinct project item selection. | Covered | §§7.1, 9: root, active and selection_in(Project). |
| P02 | 7 | Partly | Tree and durable keys exist; project item kinds and folders are unspecified. | Covered | §§2, 7.1: items slots, three item kinds, parent, saved links. |
| L11 | 7 | Partly | Names are supported; no layer comment or colour label. | Covered | §7.1: common.name, common.note and common.label. |
| L12 | 7 | Partly | Compensated parent edit exists; no typed nullable parent read. | Covered | §7.1: parent read and parent edit with compensate true. |
| L21 | 7 | Partly | Start is described independently; no typed field or effect on the source map. | Covered | §7.1: motion.layer.start shifts source placement without changing trims. |
| V16 | 7 | Partly | keys_set accepts DraftRef; no way to resolve a fixed child materialized by a switch. | Covered | §§5, 7.1: tx.child followed by made.property and keys_set. |
| C19 | 6 | Partly | Invocation time and panel seek intent exist; no bound seek call or clock check. | Covered | §§8, 9: captured time and viewer.seek. |
| L15 | 6 | Partly | Generic transform exists; no way to acquire a layer instance's spaces. | Covered | §7.1: space plus doc.transform and Map::point. |
| X01 | 6 | Partly | Validation rejects incompatible expression bindings; no read for eligibility. | Covered | §§2, 7.1: PropSpec::expression. |
| O04 | 6 | Partly | Questions and picked file references exist; no file, save or folder picker calls or cancellation contract. | Covered | §10: scoped pick_open, pick_save and pick_folder, None on cancel. |
| O05 | 6 | Partly | Original file range reads and staged publication exist; no named writer acquisition. | Covered | §10: FileRef::read and scoped files().create before §5 publication. |
| L02 | 5 | Partly | Layer source is named; no typed source field or target kinds. | Covered | §7.1: motion.layer.source and doc.node. |
| V09 | 5 | Partly | Effect/group activation is implied; no typed enable field. | Covered | §7.1: common.active and common.enabled on eligible groups. |
| S02 | 5 | Partly | Ordered contents are described, but no shape/group kind keys or concrete child sets. | Covered | §7.1: motion.shape_group and ordered contents kinds. |
| S06 | 5 | Partly | Fills are listed; colour, opacity and rule fields are unnamed. | Covered | §7.1: motion.fill colour, opacity and rule. |
| S07 | 5 | Partly | Strokes are listed; width, caps, joins and dashes are not typed. | Covered | §7.1: motion.stroke fields and local-pixel lengths. |
| T02 | 5 | Partly | Styled fragments and hold keys exist; no source field or explicit structured value. | Covered | §§7.1, 7.5: motion.text.source and text::Fragment. |
| F04 | 5 | Partly | Generated parameter metadata is suggested; no concrete projection of effect fields and references. | Covered | §7.1: registered type, parameter groups, per-field PropSpec and typed edit. |
| P09 | 4 | Partly | Single-file add_asset exists; no ordered sequence or options. | Covered | §10: add_asset with MediaInput and import options. |
| C02 | 4 | Partly | Composition facts are listed; no field keys, types or write rules. | Covered | §7.1: size, aspect, duration and rate under motion.comp. |
| C09 | 4 | Partly | Layer creation and nested instances exist; no typed nested content initializer. | Covered | §7.1: layer with LayerContent::Nested and stack position. |
| C14 | 4 | Partly | Marker reader exists; comment and clocked marker schema are missing. | Covered | §7.1: markers yields ordered motion.marker rows with note and duration. |
| L10 | 4 | Partly | Place supports sibling positions; the layer slot and stack direction are unnamed. | Covered | §7.1: move_to using the layers slot and named neighbors. |
| L17 | 4 | Partly | A layer bounds call exists; no bounds space or shape extent policy. | Covered | §7.1: bounds with instance, time and include_paint. |
| V05 | 4 | Partly | Generic edits exist; editable motion child groups and types are not listed. | Covered | §§5, 7.1: duplicate, move_to or delete in the declared slots. |
| V11 | 4 | Partly | Object replacement exists; no property target or selection delta. | Covered | §9: select by domain with explicit object/property target and add/remove. |
| V12 | 4 | Missing | No separation switch, axis children or join rules. | Covered | §7.1: split_position and fixed axis slots with checked curve mapping. |
| K17 | 4 | Partly | Path keys and contour layout exist; no named keyable shape property. | Covered | §7.1: keys_set on motion.path.geometry with ContourValue. |
| S01 | 4 | Partly | Generic layer creation exists; shape initializer and contents type are absent. | Covered | §7.1: LayerContent::Shape. |
| S03 | 4 | Partly | Group transform is named without a typed transform child or field definitions. | Covered | §7.1: create shape group and set its plane transform fields. |
| S05 | 4 | Partly | Cubic path buffers exist; no concrete motion property or relative-handle convention. | Covered | §7.1: motion.path.geometry and ContourValue. |
| T01 | 4 | Missing | No point, boxed or vertical text initializer. | Covered | §7.1: LayerContent::Text with TextLayout. |
| T03 | 4 | Partly | Range style edits exist; no named colour, stroke or kerning attributes for mixed runs. | Covered | §7.5: run read and sparse style patch. |
| T04 | 4 | Partly | Generic runs and font matching exist; required typography fields lack types and units. | Covered | §7.5: typed FontId, points, em spacing, leading and paragraph alignment. |
| T06 | 4 | Partly | cx.fonts resolves matches; no stable face matches or missing/substituted status. | Covered | §7.5: installed face ids and exact, missing or substituted result. |
| F02 | 4 | Partly | Generic creation and effect metadata exist; no layer effect slot or exact offered type check. | Covered | §7.1: child_slot on effects and create by its admitted type. |
| U02 | 4 | Partly | Widget ids appear in events; no UI construction and replies route. | Covered | §9: View::ui and host control replies. |
| P07 | 3 | Partly | Availability and digest exist; no source name or scoped location field. | Covered | §10: availability, source_name and broker-approved relative_source. |
| P08 | 3 | Partly | Asset metadata mentions dimensions, clocks and streams; no typed aspect or rate. | Covered | §10: size, aspect, native_rate, duration and streams. |
| P25 | 3 | Missing | Core save is barred and no brokered project-copy route is defined. | Covered | §8: project.save-copy with explicit revision and destination. |
| C01 | 3 | Partly | Common create exists; no composition kind, slot or typed creation fields. | Covered | §7.1: create motion.comp in items and initialize size, rate and duration. |
| C03 | 3 | Partly | Exact clocks and drop labels exist; no display-origin field or frame mapping. | Covered | §7.1: display_origin, drop_labels and explicit clock conversion. |
| L03 | 3 | Missing | Relink changes a source item across uses; no replacement of one layer with a repair policy. | Covered | §8: layer.replaceSource with explicit repair policy. |
| L04 | 3 | Partly | Layer initializer exists; no footage source or insertion position in its contract. | Covered | §7.1: LayerContent::Media and explicit position. |
| L08 | 3 | Partly | Generic duplicate exists; no typed layer placement or cross-composition copy policy. | Covered | §7.1: local-copy duplicate to an explicit destination stack. |
| L24 | 3 | Partly | Matte is named but lacks a typed provider link, mode and detach rule. | Covered | §7.1: nullable MatteLink and reverse scan by provider id. |
| V06 | 3 | Partly | Generic common.name exists; no motion group naming contract. | Covered | §7.1: use common.name on eligible groups without changing TypeId. |
| V13 | 3 | Partly | Generic nullable references exist; no layer- or mask-valued effect parameter contract. | Covered | §7.1: declared reference target kinds, Node::get, doc.node and tx.link. |
| K18 | 3 | Partly | Held styled text keys are named; no source field key or explicit typed fragment schema. | Covered | §§7.1, 7.5: keys_set on motion.text.source with text::Fragment. |
| S04 | 3 | Partly | Parametric shapes are named; dimensions and typed shape fields are absent. | Covered | §7.1: rectangle, ellipse and star types and local-pixel fields. |
| S08 | 3 | Partly | Trim is listed; no start, end, offset or grouping types. | Covered | §7.1: motion.trim with normalized lengths and phase angle. |
| S09 | 3 | Partly | Repeater is listed; no count, offset or repeated transform contract. | Covered | §7.1: motion.repeat copies, offset and transform. |
| S10 | 3 | Partly | Merge is listed; no declared combination rule or scope binding. | Covered | §7.1: motion.merge rule and InputScope. |
| S11 | 3 | Partly | Common reordering applies; no way to preserve a specific operator input set. | Covered | §7.1: move using explicit affected siblings in the same draft. |
| M01 | 3 | Partly | Generic mask and child operations exist; no motion mask slot and kind. | Covered | §7.1: motion.mask in layer masks slot with common list edits. |
| M02 | 3 | Partly | Keyed masks are named; no typed field or handles convention. | Covered | §7.1: motion.mask.geometry with timed ContourValue. |
| M03 | 3 | Missing | No motion mask combination, inversion, lock or automatic-curve fields. | Covered | §7.1: mode, invert, locked and auto_curve. |
| F07 | 3 | Partly | No-render entry recipe exists; no way to attach it as a typed effect child. | Covered | §7.1: create that registered controls type in the effects slot. |
| P26 | 2 | Missing | Core open/save is barred and no reviewed open or close is defined. | Covered | §8: project.open or project.close with dirty-state policy. |
| P27 | 2 | Missing | No project working-colour, bit-depth or blending fields. | Covered | §7.1: working_colour, sample_format and linear_blend. |
| L07 | 2 | Missing | No adjustment or guide layer switches. | Covered | §7.1: adjustment and guide. |
| L09 | 2 | Partly | Generic delete exists; no deletion policy for a referenced layer. | Covered | §§5, 7.1: delete layer if no surviving required parent or matte link. |
| L16 | 2 | Partly | Generic transform exists; no world/camera frame or direction rules. | Covered | §7.1: SpaceMap binding and map_direction versus map_point. |
| L18 | 2 | Missing | Switches are mentioned without named flags or write types. | Covered | §7.1: visible, solo, locked and hide_in_stack. |
| L22 | 2 | Partly | Timeline maps can reverse; no typed playback stretch on motion layers. | Covered | §7.1: signed rational playback with a source-to-composition mapping. |
| L23 | 2 | Partly | Time maps are described; no switch, eligibility or draft reference for the source-time curve. | Covered | §7.1: remap flag, source_time slot and tx.child. |
| L25 | 2 | Missing | No named blend or preserve-alpha fields on motion layers. | Covered | §7.1: blend and preserve_alpha. |
| X11 | 2 | Partly | Authored plans give grammar versions; no project grammar read/write. | Covered | §7.1: motion.project.grammar using offered profiles. |
| X12 | 2 | Partly | Offset value bindings exist; velocity and nearest-key results are absent. | Covered | §7.1: CurveSample with signed offset, velocity or nearest key. |
| S14 | 2 | Partly | Gradients are named; no endpoint or geometry schema. | Covered | §7.1: gradient shape kinds and local-pixel endpoints. |
| T05 | 2 | Partly | Text bounds and layout concepts exist; no paged composed line or baseline read. | Covered | §7.5: layout returns lines, baselines and overflow. |
| Q06 | 2 | Partly | PresetId exists; no discovery of separate render and output classes. | Covered | §8: queue.presets by class. |
| Q07 | 2 | Partly | Enqueue accepts a single preset or exporter; no separate production and encoding presets. | Covered | §8: queue.patch with render preset and per-output preset. |
| Q11 | 2 | Partly | Destination label and enqueue target exist; no read/write of an existing output target. | Covered | §§7.1, 8: scoped output name and queue.patch with a brokered destination. |
| Q13 | 2 | Partly | Host confirms the start after enqueue; no explicit request for chosen existing rows. | Covered | §8: queue.start with row ids, versions and confirmation. |
| Q16 | 2 | Partly | Generic status and progress are readable; elapsed time and named states are absent. | Covered | §7.1: typed state and cumulative running time. |
| Q19 | 2 | Partly | Pinned revisions and row ids exist; data row and individual output correlation are absent. | Covered | §7.1: RenderStamp, batch_row and OutputId on receipts. |
| U03 | 2 | Missing | No session canvas path and hit-region surface is referenced. | Covered | §9: ui.canvas and its paths and hit regions. |
| P03 | 1 | Partly | Create exists; no project folder kind or child slot. | Covered | §7.1: create motion.folder in items. |
| P04 | 1 | Partly | Move exists; no folder destination in the schema. | Covered | §7.1: move_to the destination items slot. |
| P05 | 1 | Partly | Common name is defined; item comment and label types are absent. | Covered | §7.1: common.name, common.note and common.label. |
| P10 | 1 | Missing | No import of native project items and dependencies. | Covered | §8: project.import-items from a brokered project file. |
| P12 | 1 | Partly | Proxy renditions are mentioned; no assign or clear route. | Covered | §10: import the proxy and set or clear its media link. |
| P13 | 1 | Missing | No proxy-use switch. | Covered | §10: motion.media.use_proxy. |
| P15 | 1 | Partly | Relink accepts one file; no ordered replacement sequence. | Covered | §§8, 10: media.replace-sequence with ordered MediaInput. |
| P16 | 1 | Partly | Asset interpretation is named; no alpha mode, inversion or matte colour fields. | Covered | §10: alpha, invert_alpha and matte_colour. |
| P17 | 1 | Partly | Clock metadata is readable; no writable rate distinct from the native rate. | Covered | §10: native_rate and conformed_rate. |
| P18 | 1 | Partly | Timeline reads cover woven fields; no interpretation fields for cadence or loops. | Covered | §10: fields, pulldown and loops. |
| P19 | 1 | Partly | Layer source is described; no typed source link to compare across compositions. | Covered | §§7.1, 10: project layer source links and deduplicate their owners. |
| P20 | 1 | Partly | Drop owned nodes generically; item ownership and dependent-use policy are unspecified. | Covered | §§5, 7.1, 10: delete item or folder and validate surviving references. |
| P21 | 1 | Missing | No unused-media cleanup route. | Covered | §8: project.clean-media unused-removal mode. |
| P22 | 1 | Missing | No equivalence test or consolidation route. | Covered | §8: project.clean-media consolidation, including interpretation and proxies. |
| P23 | 1 | Missing | No way to produce a reduced native project copy from chosen roots. | Covered | §8: project.deliver-copy with both include flags off. |
| P24 | 1 | Missing | No collection of project and dependency files to an approved root. | Covered | §8: project.deliver-copy with media and proxy flags, then receipts. |
| C04 | 1 | Partly | A work area is mentioned without a typed read/write span. | Covered | §7.1: motion.comp.work in composition ticks. |
| C08 | 1 | Missing | No nested-rate or resolution preservation settings. | Covered | §7.1: keep_nested_rate and keep_nested_resolution. |
| C10 | 1 | Partly | Precompose is mentioned; no callable operation, placement policy or returned identities. | Covered | §8: layer.precompose takes explicit layers and returns composition, outer layer and map. |
| C13 | 1 | Partly | One copy per source is required; no policy to keep original expression bindings. | Covered | §7.1: CopyMode chooses follow map or retain original expression links. |
| C15 | 1 | Partly | Marker create and update are named; cue metadata types and field keys are absent. | Covered | §7.1: create or set motion.marker fields by id. |
| C16 | 1 | Partly | Marker move/delete are named; time type and tie policy are unspecified. | Covered | §7.1: set marker time or delete; retain id and allow ties. |
| L05 | 1 | Partly | New-null examples exist; no explicit no-pixels role or initializer semantics. | Covered | §7.1: LayerContent::Control or LayerInit::null. |
| L26 | 1 | Missing | No motion style group or typed shadow values. | Covered | §7.1: styles slot and motion.shadow with colour and opacity. |
| L30 | 1 | Missing | No motion- or camera-alignment policy field. | Covered | §7.1: motion.layer.orientation. |
| K02 | 1 | Partly | Key pages can be scanned; no order or nearest tie rule. | Covered | §7.1: ordered pages, earlier-on-tie and adjacent admitted rows. |
| K04 | 1 | Missing | Selection edits accept only object targets. | Covered | §9: select Keys with KeyId and add/remove. |
| X10 | 1 | Partly | Original keys can be kept; no bake ownership or named restore operation. | Covered | §8: animation.restore uses the exact original record and created key ids. |
| X14 | 1 | Missing | No expression path access or checked path result vocabulary. | Covered | §7.1: profile path operations and ContourValue. |
| T08 | 1 | Partly | Text animators and keyable children are named; no channel kinds, types or units. | Covered | §7.1: motion.text_animator channels. |
| T09 | 1 | Partly | Text selectors are named without kinds or controls. | Covered | §7.1: motion.text_range, motion.text_variation and motion.text_expression. |
| M07 | 1 | Partly | Mask keys exist conceptually; no tracked result location or clocked field. | Covered | §§7.1, 8: mask.track result and motion.mask.geometry keys in the requested span. |
| M08 | 1 | Missing | No typed track-point read or source-space contract. | Covered | §7.1: motion.track_point position and confidence curves. |
| M09 | 1 | Partly | Native pins and attachment are described; no typed position and rotation channels or slots. | Covered | §7.1: pin_group, pins, position and turn under mesh checks. |
| F01 | 1 | Partly | Effects have a catalogue class; no type/category/display fields. | Covered | §7.1: effect catalogue type ids, category ids and titles. |
| F03 | 1 | Partly | Generic structural edits exist; no effects slot, order or enabled field. | Covered | §7.1: effects slots, common.enabled and common edits. |
| F05 | 1 | Missing | Value and PropType have no opaque category. | Covered | §7.1: opaque descriptor distinct from numeric and colour values. |
| G01 | 1 | Partly | Exposed parameter descriptions exist; no named template or ordered control nodes. | Covered | §7.1: motion.template and motion.template_control with common.name. |
| G02 | 1 | Partly | expose is defined; no eligibility read. | Covered | §7.1: can_expose plus expose. |
| G03 | 1 | Partly | Media slots are named; no eligibility or publication call. | Covered | §§7.1, 8: can_expose and template.publish-media. |
| G04 | 1 | Missing | No override-to-master source link. | Covered | §7.1: the override's origin and control links. |
| G05 | 1 | Missing | No per-instance value override on a nested layer. | Covered | §7.1: set the typed value on motion.override. |
| G06 | 1 | Missing | No per-instance media substitution and compatibility check. | Covered | §7.1: can_override then set media link on that override only. |
| G09 | 1 | Partly | Templates are described as stored fragments; no export call with an output receipt. | Covered | §8: template.export Job to a brokered target. |
| Z01 | 1 | Missing | No plane-to-space switch or addressable axes. | Covered | §7.1: depth and space transform/axis fields. |
| A01 | 1 | Partly | Media stream list exists; no layer sound switch or timed audibility query. | Covered | §7.1: has_sound, sound and audible. |
| Q03 | 1 | Partly | Existing range is readable; no versioned patch or skip count. | Covered | §§7.1, 8: range, skip and queue.patch. |
| Q04 | 1 | Missing | No row enabled flag or action. | Covered | §§7.1, 8: enabled and queue.patch. |
| Q05 | 1 | Missing | No queue copy or remove. | Covered | §8: queue.copy and queue.remove. |
| Q08 | 1 | Partly | Exporter inputs include checked settings; no existing settings read or writable-key patch. | Covered | §§7.1, 8: schema fields and queue.patch. |
| Q10 | 1 | Missing | One output per request; no output identities, ordering or edits. | Covered | §§7.1, 8: ordered stable outputs and queue.patch add/remove. |
| Q14 | 1 | Missing | No run pause or resume. | Covered | §8: queue.pause and queue.resume by render stamp. |
| Q15 | 1 | Missing | No render stop. | Covered | §8: queue.stop by render stamp. |
| O07 | 1 | Partly | Publishing a staged folder is described; no admitted directory staging or file streaming route. | Covered | §§5, 10: stage_folder and create stage relative targets; stream from an admitted input. |
| U01 | 1 | Partly | A panel invocation is described; no docking or registration route in the chapter. | Covered | §9: register a docked ui.panel through the UI contract. |
| U04 | 1 | Partly | Pointer data exists for tools; custom control drag and modifiers are unspecified. | Covered | §9: CanvasEvent drags with local coordinates and captured modifiers. |
| U08 | 1 | Partly | User button ids and validated args exist; no profile persistence or saved target format. | Covered | §9: host profile stores versioned arguments and saved selectors. |
| U09 | 1 | Partly | Item preview and assets exist; no session scrub, audition or library clock contract. | Covered | §10: browse granted items and use PreviewSource::Item with scrub and audition. |
| P06 | 0 | Partly | Object selection edits exist; project selection is not separately addressed. | Covered | §9: select(Project, Add or Remove, targets). |
| P11 | 0 | Missing | No placeholder kind or creation data. | Covered | §10: create motion.media with placeholder and initial metadata. |
| C05 | 0 | Missing | No renderer or preview-resolution fields. | Covered | §7.1: renderer and resolution. |
| C06 | 0 | Missing | No composition background field. | Covered | §7.1: background Colour. |
| C07 | 0 | Missing | No motion blur, shutter, sampling or frame blend fields. | Covered | §7.1: blur, shutter, shutter_phase, sample counts and frame_blend. |
| C11 | 0 | Partly | Generic duplicate has a CopyMode; local composition ownership and source policy are unnamed. | Covered | §7.1: local-copy duplicate owns fresh children and retains source links. |
| C17 | 0 | Partly | Protected ranges are named; no explicit writable marker flag or span rule. | Covered | §7.1: protected marker flag over its half-open duration. |
| C18 | 0 | Missing | No guide kind, axis, offset or child slot. | Covered | §§7.1, 10: motion.guide in guides, axis plus px offset. |
| C20 | 0 | Missing | No typed host action to open a composition viewer. | Covered | §8: viewer.open with an explicit composition. |
| L06 | 0 | Missing | No solid initializer with size and colour. | Covered | §7.1: LayerContent::Solid with px size and Colour. |
| L19 | 0 | Missing | No motion blur, blend, quality or continuous switches in the motion layer schema. | Covered | §7.1: blur, blend_frames, quality and continuous. |
| L27 | 0 | Missing | No style creation route or stable style target. | Covered | §§5, 8: style.insert returns the made node; delete by id. |
| L29 | 0 | Partly | A fragment names capture contents, but the chapter gives no selection-to-preset call. | Covered | §8: animation.capture with explicit properties, span and reusable fragment. |
| K16 | 0 | Partly | Key.label exists, but Label is not defined as a colour value. | Covered | §7.1: Key.label is Option<Colour>. |
| X13 | 0 | Missing | No expression binding for sampled layer colour and alpha. | Covered | §7.1: ColourSample from an admitted local-pixel region. |
| S12 | 0 | Partly | A path can be replaced; no native vertex selection or first-anchor remap rule. | Covered | §§7.1, 8: path replacement rotates anchors; shape.vertices/select-vertices read and change the selection. |
| S13 | 0 | Missing | No typed conversion command or editable output mapping. | Covered | §8: shape.convert-vector returns draft layer, contour map and losses. |
| T07 | 0 | Missing | No project-wide font replacement command. | Covered | §8: text.replace-face with explicit ids and keyed-fragment policy. |
| T10 | 0 | Missing | No mask-path text binding or alignment field. | Covered | §7.1: motion.text.text_path. |
| T11 | 0 | Missing | No per-character 3D switch or field dimensionality rule. | Covered | §7.1: character_depth in space mode and typed animator position. |
| M04 | 0 | Partly | Image mask feather is mentioned; no motion fields or edge units. | Covered | §7.1: falloff, opacity, expansion and feather. |
| M05 | 0 | Missing | No per-segment feather points or topology agreement. | Covered | §7.1: edge_feather and FeatherPoint. |
| M06 | 0 | Missing | No native tracker command or inspectable result. | Covered | §8: mask.track ticket and committed geometry keys. |
| F06 | 0 | Missing | No typed opaque preservation or checked replacement mechanism. | Covered | §7.1: opaque sealed value adoption by matching codec, preservation for unknown codecs. |
| F08 | 0 | Missing | No editable options projection or option-key handling. | Covered | §7.1: menu_items with stable option keys and list order. |
| F09 | 0 | Missing | No effect-to-mask binding. | Covered | §7.1: ordered masks field on the effect with same-layer validation. |
| G07 | 0 | Missing | No restore or promote operation on overrides. | Covered | §8: template.restore or template.promote with both revisions. |
| G08 | 0 | Partly | Control groups are mentioned; no group objects, instructions or font choices. | Covered | §7.1: template group structural edits, instructions and font_choices. |
| Z02 | 0 | Missing | Scene reads can identify a camera; no creation with a centre. | Covered | §7.1: LayerContent::Camera with world centre. |
| Z03 | 0 | Partly | Scene can read by camera id; no active camera lookup. | Covered | §7.1: active_camera with instance and time. |
| Z04 | 0 | Partly | Scene lens edit exists; no motion optics group with aim, zoom, aperture, focus and DoF. | Covered | §7.1: motion.optics with typed lens controls. |
| Z05 | 0 | Missing | Scene light reads do not create or choose a light kind. | Covered | §7.1: LayerContent::Light with offered kind. |
| Z06 | 0 | Partly | Scene light read names colour, intensity and cone; no typed editable fields or shadow data. | Covered | §7.1: motion.light fields and units. |
| Z07 | 0 | Missing | No layer material shadow or light response fields. | Covered | §7.1: motion.material. |
| Z08 | 0 | Missing | No compositor bevel or extrusion projection. | Covered | §7.1: motion.extrusion with typed geometry fields. |
| A02 | 0 | Missing | Audio lane automation exists; no keyable layer channel gain. | Covered | §7.1: motion.layer.level with source channel order. |
| A03 | 0 | Partly | Session sample call exists; no specified clock and channel result on motion inputs. | Covered | §10: bounded planar samples with actual sample clock, span and channels. |
| A04 | 0 | Missing | No typed session command for sound-to-keys. | Covered | §8: audio.to-keys returns ticket and committed field and span. |
| Q09 | 0 | Missing | No way to save current settings as a named template. | Covered | §8: queue.save-preset with typed settings and class. |
| Q12 | 0 | Missing | No post-render action setting. | Covered | §8: queue.patch post action with explicit import folder. |
| Q18 | 0 | Missing | No separate encoder hand-off. | Covered | §8: queue.send-to-encoder names an offered target, uses host-only hand-off and returns stamped tickets. |
| O02 | 0 | Missing | Core denies preferences, and no typed subset is offered. | Covered | §8: read and change allowlisted renderer/preview defaults under host review. |
| O03 | 0 | Partly | Exact generated dispatch exists; no browsable admitted command descriptor. | Covered | §8: command catalogue ids plus generated declared bindings. |
| O08 | 0 | Missing | Shell is a Core action and guest exposure is barred. | Missing | Missing. System commands and process output are outside document authority. |
| O09 | 0 | Missing | Network and local-service brokers are refused. | Missing | Missing. D67 defers sockets and local services. |
| O10 | 0 | Missing | Script execution is a Core action and guest exposure is barred. | Missing | Missing. D94 and O4 defer script execution. |
| O11 | 0 | Missing | No script task scheduler is exposed. | Missing | Missing. D94 and O4 defer script tasks, including scheduling and cancellation. |
| O12 | 0 | Missing | A swatch catalogue exists but no file decoding or colour-model retention is defined. | Covered | §8: media.read-swatches with admitted file and typed source-colour values. |
| U05 | 0 | Partly | Bound-page acceptance and cancellation exist, without a named modal dialog slot. | Covered | §§5, 9: ui.page in the dialog slot; host OK and Cancel. |
| U06 | 0 | Partly | Shortcut first-refusal is stated; no scoped control/command shortcut route. | Covered | §9: ui.shortcut(command) under the host keymap and focus. |
| U07 | 0 | Missing | No registration of global shortcuts or external script bindings. | Missing | Missing. Host keymaps are scoped to the app; global registration and script execution are excluded. |

## Rows covered before the edit

Every row here is also Covered after the edit.

| Row | Before route | After route |
|---|---|---|
| P14 | §7.1 and §10: tx.relink with AssetId, FileRef and expected digest. | §10: same relink, with explicit interpretation and proxy policy. |
| P28 | §§2, 5: Doc::revision and tx.require for a prior scan's base. | §§2, 5: same snapshot revision guard. |
| P29 | §3: query.project::<T>() and Page::more page plain values. | §3: same projection and continuation. |
| C12 | §7.1 Fragments and copies: tx.duplicate_tree returns an IdMap of draft results. | §7.1: same graph copy and map. |
| L13 | §7.1 Contents: parent(child, parent, compensate) allows compensation off. | §7.1: compensate false preserves local values explicitly. |
| L28 | §7.1 Fragments and copies: apply_fragment takes explicit typed remaps, span and collision policy. | §7.1: same explicit remap. |
| V14 | §5 Lists, history and Jobs: tx.set_many applies one checked list step on a typed field. | §5: same atomic typed list. |
| V15 | §7.1 Expressions: PropertyRef::Created with DraftRef is allowed as target and input. | §7.1: same reference with fixed child locators where needed. |
| K03 | §7.1 Keys and time: selected_keys returns KeyTarget by curve and time. | §§7.1, 9: captured key selection with explicit property order. |
| K05 | §7.1 Keys and time: keys_set with Insert, Upsert or ReplaceSpan resolves typed keys and clocks. | §7.1: same modes and exact conversion. |
| K06 | §7.1 Keys and time: Upsert resolves by id and explicitly resubmits other fields for value-only changes. | §7.1: same full-record Upsert and validation. |
| K07 | §7.1 Keys and time: keys_shift stages the listed ids and checks final collisions. | §7.1: same list shift. |
| K08 | §7.1 Keys and time: keys_scale uses a pivot and positive rational and adjusts speed. | §7.1: same list scale. |
| K09 | §7.1 Keys and time: keys_remove removes exactly the listed ids. | §7.1: same list removal. |
| K10 | §7.1 Keys and time: Interpolation exposes independent Hold, Linear and Cubic sides, edited with keys_set. | §7.1: same two sides and per-field allowed modes. |
| K11 | §7.1 Keys and time: Key ease per side, normalized influence and units/s, with ease or full key edits. | §7.1: same side-specific ease. |
| K12 | §7.1 Keys and time: Interpolation has separate temporal continuous and auto flags; edit with keys_set. | §7.1: same flags. |
| K13 | §7.1 Keys and time: SpatialTangents exposes incoming and outgoing Delta in the field's space. | §7.1: same typed vectors and keys_set. |
| K14 | §7.1 Keys and time: SpatialTangents has separate continuous and auto flags; edit with keys_set. | §7.1: same flags. |
| K15 | §7.1 Keys and time: Key.roving and the interior spatial rule. | §7.1: same eligibility and draft validation. |
| K19 | §7.1 Keys and time: shift/scale preserve ids, convert once and check the final set against unmoved keys. | §7.1: same conversion and final-set check. |
| X02 | §7.1 Expressions: expr.authored returns plan source and the static or curve base separately. | §7.1: same authored read. |
| X03 | §7.1 Expressions: set_expression takes ExpressionPlan with checked bindings. | §7.1: same plan with admitted probes. |
| X04 | §7.1 Expressions: clear_expression removes only the plan. | §7.1: same clear edit. |
| X05 | §7.1 Expressions: authored reads the enabled bit and enable_expression changes it alone. | §7.1: same read and edit. |
| X06 | §7.1 Expressions: authored and evaluation carry status and diagnostics. | §7.1: same diagnostics. |
| X07 | §7.1 Keys and time: evaluate samples the authored curve before expression evaluation. | §7.1: same authored sample route. |
| X08 | §7.1 Expressions: expr.evaluated(time) and expr.sample(times) give revision-pinned samples. | §7.1: same calls, order and per-sample diagnostics. |
| X09 | §7.1 Expressions: sample, reject fallbacks, write keys and disable the expression together. | §§7.1, 8: same composition with animation.bake provenance. |
| X15 | §7.1 Expressions and Fragments: typed persistent links and full copy remap avoid name and order lookup. | §7.1: same links with explicit copy policy. |
| Q01 | §7.1 Render queue: doc.motion()?.queue pages immutable queue rows with ids and snapshots. | §7.1: same snapshot read with explicit row and output fields. |
| Q02 | §7.1 Render queue: tx.enqueue(RenderRequest) takes composition, span, output preset and granted destination. | §7.1: same enqueue, with correlation data. |
| Q17 | §7.1 Render queue: RenderEvent gives start, progress, finish receipt and failure. | §7.1: same variants with stamp correlation. |
| O01 | §5 Edit once: one native undo step per action, one group for checkpointed units. | §5: same group boundaries. |
| O06 | §10: FolderRef::list(page) browses a picked folder under folder.page. | §10: same directory listing, with grant filters and recursion. |

## Twenty hard operations

The row groups follow [census Part 3](../ae-ops.md#3-twenty-hard-operations). Quotes are from the chapter at the
stage named in the column. A quote on a partial row shows the part the original chapter handled.

| No. | Contract | Before | Before quote | Before gap | After | After quote |
|---:|---|---|---|---|---|---|
| 1 | Traverse fixed and extensible groups | Partly | §2 “A document has one root and an ordered ownership tree.” | No explicit motion slots or fixed child projection. | Yes | §7.1 “Fixed groups and extensible groups both appear in this traversal. Within a live lease, reacquire a pre-existing child with `doc.node(id)` after a sibling edit.” |
| 2 | Distinguish kind, label and instance | Partly | §2 “Duplicate, paste and import allocate fresh keys and rewrite internal edges with a complete old-to-new map.” | No concrete property-kind and layer-role schema. | Yes | §7.1 “Group kinds, property keys and instance identities are independent of title, language and order.” |
| 3 | Freeze and order selection | Partly | §3 “`selection` includes direction, primary part and a host ordering.” | No common motion ordering across layers, properties and keys. | Yes | §9 “Layers are in stack order. Properties are in layer order, then group preorder, then schema field order. Keys are in that property order and increasing local time.” |
| 4 | Resolve children created by a switch | Partly | §7.1 “Allow draft references as targets and as inputs.” | No switch materialization, seeded endpoint or fixed child lookup. | Yes | §7.1 “The host seeds the map at both span boundaries on first enable.” §5 “`tx.child` records a checked locator step for a fixed child present at that step.” |
| 5 | Convert clocks once before checking collisions | Partly | §7.1 “Check the final set for collisions, including unmoved keys.” | Keys check final collisions, but display origin and layer trim clocks are unspecified. | Yes | §7.1 “All `motion.layer` start and span endpoints are in composition ticks. Convert to each local clock once, with exact rounding unless a conversion was explicitly requested.” |
| 6 | Choose a parenting policy and coordinate space | Partly | §7.1 “Parent compensation preserves the world transform at the captured time.” | No camera-space model or point versus direction read. | Yes | §7.1 “`Map::point` includes translation. `Map::direction` applies the linear part, and refuses perspective; project two supplied points for a screen direction. World space is before the camera.” |
| 7 | Resolve a matte by its link | Partly | §7.1 “A layer has kind, source, start, in and out, time map, transform, parent, matte, switches and ordered children.” | No typed link or deletion refusal for a live provider. | Yes | §7.1 “Find consumers by reading `matte` on pages of admitted layer handles and comparing provider ids, independent of stack order. Reject a provider deletion while any live binding remains in the resulting draft.” |
| 8 | Transfer each side in the right units | Yes | §7.1 “Ease is per independent component, or one speed along a spatial path. Component speed is signed property units per second. Influence is a fraction of the adjacent segment's duration.” | — | Yes | §7.1 “Scale speeds inversely with duration when scaling a whole segment.” |
| 9 | Keep path direction separate from timing | Yes | §7.1 “Only interior spatial keys may rove. An `ease` edit changes just the specified side.” | — | Yes | §7.1 “`interpolation` records incoming and outgoing hold, linear or cubic modes, temporal continuity and auto flags, plus spatial tangents in the property's space, spatial continuity and auto flags where supported.” |
| 10 | Preserve both interpolation sides and hold | Yes | §7.1 “Require hold for incompatible topology, discrete styles and text, including an explicit empty cue.” | — | Yes | §7.1 “A text key holds the entire fragment, including an explicit empty cue. For a value-only change resubmit the other fields unchanged.” |
| 11 | Keep authored, disabled, failed and evaluated expressions distinct | Partly | §7.1 “Enabling an absent plan fails.” | Read statuses exist, but eligibility and the project's grammar choice are unnamed. | Yes | §7.1 “Read the project grammar and each saved plan's grammar version separately. A plan with inactive text, a failed evaluation and a current sample have distinct states.” |
| 12 | Bake and restore a live dependency | Partly | §7.1 “Keep the original keys in the stored fragment for a reversible bake.” | No ownership of bake keys or checked restoration. | Yes | §8 “Restore the original keys and enabled bit and remove only the bake's new keys. Reject any conflicting edit to the record's evidence.” |
| 13 | Preserve ordered operator scope | Partly | §7.1 “Refuse a split that would silently change an operator's input set.” | No operator-specific input rules or preserving move. | Yes | §7.1 “Merge consumes geometry. Repeat takes prior geometry and paint. To preserve its inputs, capture their ids before moving and write that exact list.” |
| 14 | Match vertices and preserve tangent conventions | Partly | §7.1 “Morph only across compatible topology and shape kinds.” | No relative handles, first-anchor mapping or feather indices. | Yes | §7.1 “A contour has an ordered list of anchors, each with its kind and two handles as offsets from that anchor, and an explicit closed flag. Remap segment references and feather samples in the same draft.” |
| 15 | Preserve mixed styles and resolve fonts | Partly | §7.5 “Patch only specified fields.” | No typed mixed attributes or distinction between missing and substituted faces. | Yes | §7.5 “Return mixed attributes as separate runs. `cx.fonts()` pages installed faces and resolves a saved `FontId` as exact, missing or substituted with the actual face id.” |
| 16 | Distinguish tracked paths, points and pins | Partly | §7.1 “The host owns deformation.” | Native pins are named, but distinct tracked results and rotation are unspecified. | Yes | §7.1 “Mask tracking yields mask keys. Point tracking yields source-space point curves. A pin needs an admitted attachment on the native deformation mesh.” |
| 17 | Copy shared children and scope overrides | Partly | §7.1 “Allocate destinations once per distinct source, then rebuild in dependency order.” | Copy sharing is defined; per-instance override and promotion are absent. | Yes | §7.1 “Set `value` on the override alone. Promotion changes the master and revalidates all dependent instances.” |
| 18 | Retain interpretation through relink and collection | Partly | §10 “Recheck the old identity, replacement stamp, interpretation, stream mapping, duration, layout and all affected uses.” | No explicit interpretation retention, proxy binding policy or collection graph resolution. | Yes | §10 “Keep interpretation and proxy settings.” §8 “Compare source digest, interpretation and proxy bindings. Report unresolved external dependencies before review.” |
| 19 | Identify data without a general round trip | Missing | — | No opaque type boundary or expression path result. | Yes | §7.1 “Unknown codecs preserve the saved bytes on round trip and give entries no decoder or setter.” |
| 20 | Keep row, run, version and outputs distinct | Partly | §7.1 “A later edit cannot change the queued output.” | No editable row version, output ids or batch correlation. | Yes | §7.1 “The command creates a new row version and never changes a running snapshot. Match files by output id plus the receipt's file entry.” |

## Source spot checks

The checks below use public reference prose and user guides. A product page can establish a visible workflow.
It takes a reference for the relevant call to establish direct scripting access.

| Census area | What the source establishes | Source |
|---|---|---|
| P01, P02, P27, P28 | Project root, active item, working space, linear blending and revision are distinct facts. The source revision is not evidence of the proposed conflict semantics. | [Project reference](https://ae-scripting.docsforadobe.dev/general/project/) |
| P02, P04–P06 | Folder, name, comment, label and selection are item facts. Persistent item identifiers change when imported into another project. Labels are preference-backed indices in the source environment. | [Item reference](https://ae-scripting.docsforadobe.dev/item/item/) |
| C14, L08–L14, L20–L21 | Layer identities persist on save and reopen. Parents, reorder, copy and timing fields have separate controls. Start and trim times use the composition clock. | [Layer reference](https://ae-scripting.docsforadobe.dev/layer/layer/) |
| C03, C07, V10 | Time-display origin, shutter settings and selection arrays are exposed. The selection reference does not guarantee click order. | [Composition reference](https://ae-scripting.docsforadobe.dev/item/compitem/) |
| L03, L23–L25, Z01 | Source replacement offers optional expression repair. Matte association names a layer, separately from its stack index. Remapping and 3D have separate switches. | [Media layer reference](https://ae-scripting.docsforadobe.dev/layer/avlayer/) |
| P14–P15 | Replacing media supports sequence ordering and generally preserves interpretation, with an alpha inference caveat. | [Footage reference](https://ae-scripting.docsforadobe.dev/item/footageitem/) |
| P09 | The import options distinguish a sequence and an ordering option. Extra options have format and mode constraints. | [Import options](https://ae-scripting.docsforadobe.dev/other/importoptions/) |
| P16–P18 | Source interpretation distinguishes alpha mode, inversion, premultiplication, conformed rate and field settings. | [Footage source reference](https://ae-scripting.docsforadobe.dev/sources/footagesource/) |
| P24 | Collection can write a project copy, source files and proxies. This is an editor command in the cited help. | [Collection guide](https://helpx.adobe.com/after-effects/desktop/render-and-export/basics-of-rendering-and-exporting/basics-rendering-exporting.html) |
| V01, V03–V04, V17 | Indexed child count can omit named groups. An insertion can recreate the collection and invalidate child references. | [Property group reference](https://ae-scripting.docsforadobe.dev/property/propertygroup/) |
| V02, V05–V06, V09 | Stable kind, editable name, parent, depth, position and enable eligibility are separate. Reordering and duplication are conditional. | [Property base reference](https://ae-scripting.docsforadobe.dev/property/propertybase/) |
| V07–V08, V12–V13, K01–K19, F05–F06 | Shape, text, references and custom data are separate categories. Components and key sides have distinct accessors. The custom category says nothing about a universal codec. | [Property reference](https://ae-scripting.docsforadobe.dev/property/property/) |
| K11, hard edge 8 | The source uses a bounded percentage for influence. Speed follows the field, with a vector example using one ease per component. Our ratio is a different representation of duration share. | [Ease reference](https://ae-scripting.docsforadobe.dev/other/keyframeease/) |
| L16, hard edge 6 | The expression reference distinguishes points from direction vectors and camera-relative 3D composition space from world space. | [Space transforms](https://ae-expressions.docsforadobe.dev/layer/layer-space-transforms/) |
| L23, hard edge 4 | Switching on remapping inserts keys for the beginning and end. This establishes a host behavior. | [Time remapping](https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/time-stretching-and-time-remapping/time-stretching-time-remapping.html) |
| T02, T04–T05 | Some whole-document text-style fields reflect only the first character. Composed lines and baselines are distinct reads. | [Text document reference](https://ae-scripting.docsforadobe.dev/text/textdocument/) |
| T03 | A character range can contain mixed attributes. Some flat attribute reads report the mixed state as undefined. | [Character range reference](https://ae-scripting.docsforadobe.dev/text/characterrange/) |
| T06 | The font environment can hold substitutes and several matching faces. Display names alone cannot identify a result. | [Fonts reference](https://ae-scripting.docsforadobe.dev/text/fontsobject/) |
| M06–M07 | The editor generates path keys when it analyzes masks forward or backward. The guide describes whole direction runs and frame steps. | [Mask tracking guide](https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/track-mask/rigid-mask-tracking.html) |
| F09 | An effect can reference a mask and respond to changes in its edge and opacity. This is an editor workflow. | [Mask reference](https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/track-mask/mask-reference.html) |
| G05–G08 | Instance editing and pushing back to the master are distinct. The template panel supports groups and controls for font attributes. | [Instance overrides](https://helpx.adobe.com/after-effects/desktop/motion-graphics/essential-properties/essential-properties.html), [Template guide](https://helpx.adobe.com/after-effects/desktop/motion-graphics/work-with-motion-graphics-templates/creating-motion-graphics-templates.html) |
| Q03–Q04, Q16 | Frame skip leaves total render duration unchanged. The row guide lists elapsed time and status values. | [Queue row reference](https://ae-scripting.docsforadobe.dev/renderqueue/renderqueueitem/) |
| Q07–Q08, Q11–Q12 | Output settings and post-render actions have separate fields. The guide warns settings edits can retire an output reference. | [Output reference](https://ae-scripting.docsforadobe.dev/renderqueue/outputmodule/) |
| Q18 | The source exposes a specific external encoder hand-off with an immediate-start option. The external encoder can have its own settings. | [Queue reference](https://ae-scripting.docsforadobe.dev/renderqueue/renderqueue/) |
| Q06–Q07, Q19 | The batch workflow uses two template selectors and a data range. It can apply an identifying filename prefix. The instructions do not promise a revision-bound receipt. | [Batch render guide](https://support.dataclay.com/templater/content/how_to/output/rendering_versioned_video_in_a_batch_process.htm) |
| A03–A04, X09 | The user can display an audio waveform and convert audio amplitude or an expression to keys. These are separate editor features. | [Audio waveform](https://helpx.adobe.com/after-effects/desktop/apply-effects-and-animation-presets/list-of-effects/generate-effects.html), [Keyframe conversion](https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/animation-keyframes/setting-selecting-deleting-keyframes.html) |
| O03, O12 | The source application exposes menu command lookup and a decoder for a particular swatch format and set of models. Neither establishes arbitrary commands or formats. | [Application reference](https://ae-scripting.docsforadobe.dev/general/application/) |

### Corrections and unsupported inferences

- **X10.** The cited unbake workflow deletes all path keys before returning to the live expression. It does
  not promise to identify and remove only keys created during the bake. Selective restore belongs to the proposed
  design. [Rubberhose manual](https://battleaxe.co/rubberhose/docs/power)
- **V17.** The group guide shows reacquisition after an insertion using a current index. It does not establish a
  durable child identity that follows arbitrary reorders, deletes, undo and reopen. The census marks this as a need.
  [Property group reference](https://ae-scripting.docsforadobe.dev/property/propertygroup/)
- **S12–S14, L27.** Editor controls show first-vertex selection, vector conversion and style creation. The sources
  do not establish direct script calls for those editor operations or general gradient-stop editing.
  [Path editing][path-editing],
  [Shape workflow](https://aescripts.com/explode-shape-layers/),
  [Layer styles][layer-styles]
- **M06, M08.** Manual tracking and resulting mask keys establish M06's workflow. They leave a direct script call
  for a requested span unverified. The cited M08 product page could not be retrieved. There is no verified
  field-level contract here for extracting native track-point motion.
  [Mask tracking guide][mask-tracking],
  [Tracker2Mask listing](https://aescripts.com/tracker2mask/)
- **F06, F09.** A custom value category gives no generic serialization or mutation guarantee. The effect mask
  help establishes its editor binding, with no direct script assignment contract.
  [Property reference](https://ae-scripting.docsforadobe.dev/property/property/),
  [Mask reference][mask-reference]
- **G07–G08.** Push and pull, grouping and font attributes are described in the editor. The cited help does
  not establish script calls for those controls or a per-template allowlist of installed faces.
  [Instance overrides][instance-overrides],
  [Template guide][template-guide]
- **A03, A04.** An audio display and a key conversion command do not establish readable raw samples in a session
  or a direct script analysis call. The proposed sample and key outputs are design requirements.
  [Audio waveform][audio-waveform],
  [Keyframe conversion][keyframe-conversion]
- **Q17, Q19.** Queue status and a versioned batch UI do not establish event delivery with stable output ids
  or per-file receipts bound to the original input. The census marks these as needs.
  [Queue row reference](https://ae-scripting.docsforadobe.dev/renderqueue/renderqueueitem/),
  [Batch render guide][batch-render]
- **U07.** The scripts guide describes host UI and launching scripts. It does not establish arbitrary global
  registration by a panel. [Scripting guide][scripting-guide]

## Changes owed by the SDK and EffectCraft plan

- **SDK §§5.10, 5.14 and 7.5.** Generate query, draft edit, Job and host action bindings. Add the typed
  `JobTicket<T>` result read for host Jobs beside the existing plugin Job APIs. Use the captured view and time
  for the existing panel seek method. Keep exact operation ids and versioned args on saved user buttons.
- **SDK §§7.2–7.3.** Add `Node::child_slot`, `tx.child`, `SavedNode`, `doc.save_link`, `doc.resolve_link`,
  and `NodeField` for nullable references. Use `selection_in` and `SelectionEdit` on the same selection
  model. Plain projections must not carry `NodeId`; use handle pages and pins for edit targets.
- **SDK §§7.7–7.10.** Generate the motion fields and child slots from §7.1, including `LayerContent` and
  `ContourValue`. Match the expression probe bindings, `TextLayoutRead`, broker folder staging and media
  input and sample types. Use render row and output ids, `QueueVersion` and `RenderStamp`. Enqueue returns
  a draft row id. Expression text and sample batches use the relevant draft, call and wire budgets.
- **EffectCraft §§3.1–3.3.** Map the shared schema to native objects and slots. Specify the durable locator
  and selection order guarantees. Expose space frames, shape/text/mask and pin fields, media interpretation
  and template overrides with their typed link and copy rules. Add the proposed generated operations and
  result readers from §8, including checked restore of bake keys and scoped preference changes.
- **EffectCraft §§3.4–3.5.** Keep queue read views immutable. Add versioned changes to eligible rows, per-output
  identities, separately offered settings and output presets, and host lifecycle actions on frozen runs.
  Bind receipts to composition, batch row and output. Advertise external encoder integration only if the host
  can deliver the reviewed hand-off and status contract. Recount the app's offer against this check.

The chapter introduces no numeric budget. It uses the existing query, draft, list, file, UI and Job limits.

[path-editing]: https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/animate-shape-paths-and-masks/animating-shape-paths-masks.html
[layer-styles]: https://helpx.adobe.com/after-effects/desktop/work-with-layers/work-with-layer-blending-modes/blending-modes-layer-styles.html
[mask-tracking]: https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/track-mask/rigid-mask-tracking.html
[mask-reference]: https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/track-mask/mask-reference.html
[instance-overrides]: https://helpx.adobe.com/after-effects/desktop/motion-graphics/essential-properties/essential-properties.html
[template-guide]: https://helpx.adobe.com/after-effects/desktop/motion-graphics/work-with-motion-graphics-templates/creating-motion-graphics-templates.html
[audio-waveform]: https://helpx.adobe.com/after-effects/desktop/apply-effects-and-animation-presets/list-of-effects/generate-effects.html
[keyframe-conversion]: https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/animation-keyframes/setting-selecting-deleting-keyframes.html
[batch-render]: https://support.dataclay.com/templater/content/how_to/output/rendering_versioned_video_in_a_batch_process.htm
[scripting-guide]: https://helpx.adobe.com/after-effects/desktop/automate-in-after-effects/automate-animation/scripts.html
