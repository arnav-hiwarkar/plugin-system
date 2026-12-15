# D27 · Where parameter values live: native lanes or the placement record

> **Integrator note (Fable, 15 December 2026).** Task D27 (fresh Fable 5.2 High, Mac), written 07:21 UTC. The storage
> choice both leads call irreversible: verdict "lanes plus stub" in all three editors. The first-increment parameter
> set is the author's inference; no chapter lists it. Checked on receipt: no private paths, line lengths, links.
> Independent check R27 (Opus High) is running. Neither lead has voted on this draft: Astra votes in A8, Fable in D04
> r3. The overturning experiment needs an installed EffectCraft and has not run. **Delivered, not accepted.** Findings
> are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D27 · pins: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft
`f488dbacd4bb` (all three checkouts clean), design chapters at plugins-home `e837f7e` (D19, D04 r2, D06, D07,
D08, D15, LIMITS, `sdk.md` section 4), private drafts R03, R19 and D22. This is an independent architecture
decision draft, not reviewed; source reading and arithmetic only. Nothing was built, run or measured.
Labels: **O** read at source or in a chapter, **I** inference, **P** proposal. Every number is marked
(arithmetic) or (estimate). "Holds" below describes what a **native** lane stores today. It is not plugin
capability: no plugin parameter has been stored in any of these lanes by the proposed kit.

EC, FC, PC = EffectCraft, FilmCraft, PhotoCraft. Design P = D19 as written. Design N = R03 verdict 6 and
ranked change 1 as written. Design L = the hybrid this chapter recommends (section 6).

## 0. Decision in brief

1. **R03's deciding check comes out in favour of native lanes.** Every parameter type a first raster effect
   needs has an EC native lane. Three need a small named change (choice ids, 64-bit seed, colour tag). None
   needs a new `Value` variant.
2. **Design N as written is not enough.** It leaves references in the record, has no home for types without
   a lane, and no rule tying private state to lane edits. Five events fail outright and six more in part.
3. **Verdict: Design L, "lanes plus stub", in all three editors.** Values, keys, expressions and links live
   in native lanes. A small framed stub holds the pin, the private state and a static value map for types
   with no lane. References live in host-readable native fields, never inside encoded bytes.
4. The record keeps no key model. D19's `StoredKey` is EC's `Keyframe` with an id added; FC cannot evaluate
   it and PC has no keys, so its portability was nominal.
5. The choice is asymmetric: L can later be converted to P by the host alone, without loss. P cannot be
   converted down to FC's or PC's lanes without loss. That is the main reason to start with L.

## 1. Parameter type census

### 1.1 The native lanes (O)

**EffectCraft.** One lane type: `Property { uid, match_id, name, value, keys, expr, ui, … }` at
`plugins-effectcraft/crates/project/src/props.rs:60`. It is self-describing: name and control are saved.

Value kinds are variants of `Value` in `plugins-effectcraft/crates/keyframe/src/value.rs` (V below).
Controls are variants of `ParamUi` in `plugins-effectcraft/crates/project/src/props.rs` (U below).

| Code | Value kind | Line | Control |
|---|---|---|---|
| E-S | `Scalar(f64)` | V:304 | Number U:17, Slider U:18, Percent U:25, Angle U:27, Pixels U:28 |
| E-V2 | `Vec2` | V:305 | Point U:29 (spatial) |
| E-V3 | `Vec3` | V:306 | Point3 U:30 |
| E-C | `Color([f64; 4])` | V:308 | Color U:31 |
| E-B | `Bool` | V:309 | Checkbox U:32 |
| E-E | `Enum(u32)` index | V:311 | Popup with saved labels U:33 |
| E-P | `Path(ShapePath)` | V:312 | Path U:40, Mask index U:39 |
| E-L | `Layer(Option<u64>)` | V:315 | Layer U:36 |
| E-G | `Gradient` | V:316 | Gradient U:47 |
| E-T | `Str(String)` | V:317 | Text U:41, File U:44, Hidden U:49 |
| E-Grp | `PropGroup`, nested | U:258 | Twirl group; `Indexed` list U:176 |

Behaviour of every EC lane, with the line that provides it:

- Animates and interpolates: scalars, vectors, colour, path, gradient interpolate; the rest hold
  (`plugins-effectcraft/crates/keyframe/src/value.rs:356`, `plugins-effectcraft/crates/project/src/props.rs:96`).
- Keys carry two-sided interpolation, ease vectors, spatial tangents, roving, label and mute, but **no key
  id** (`plugins-effectcraft/crates/keyframe/src/lib.rs:67`).
- Expressions: `Property.expr` (`plugins-effectcraft/crates/project/src/props.rs:71`); another property
  reaches an effect parameter through `effect(…)(…)` (`plugins-effectcraft/crates/expr/src/host.rs:257`).
- Links: essential-property overrides name child uids (`plugins-effectcraft/crates/project/src/props.rs:201`).
- Copy and paste: effect clipboard, keys retimed, uids reassigned
  (`plugins-effectcraft/crates/engine/src/cmd/effect.rs:1027`, `:1105`, `:1158`).
- Undo: every edit is one `Session::edit` (`plugins-effectcraft/crates/engine/src/session/edit.rs:12`).
- Save, XML, autosave, background render: typed serde of the tree
  (`plugins-effectcraft/crates/project/src/item.rs:372`); XML maps the JSON generically
  (`plugins-effectcraft/crates/engine/src/interchange/xml_project.rs:93`); autosave and the offload worker
  serialise the whole project (`plugins-effectcraft/crates/engine/src/settings/session_settings.rs:386`,
  `plugins-effectcraft/crates/engine/src/background/offload.rs:755`).
- Duplicate: `reassign_uids` (`plugins-effectcraft/crates/project/src/props.rs:589`). Duplicate Composition
  remaps every `Value::Layer`, in values and in keys
  (`plugins-effectcraft/crates/engine/src/cmd/project_items.rs:253`).
- Reference upkeep: deleting a layer clears references to it
  (`plugins-effectcraft/crates/engine/src/cmd/layer/timing.rs:505`); copied layer sets are remapped (`:541`);
  the effect clipboard clears references that left with a document
  (`plugins-effectcraft/crates/engine/src/doc_state.rs:202`).
- Renumbering on load: none. `fix_next_id` only raises the counter
  (`plugins-effectcraft/crates/project/src/item.rs:330`).
- Unknown effect id: the group and its properties stay in the file; render skips the effect without a
  notice (`plugins-effectcraft/crates/render/src/pipeline.rs:914`); Find Missing Effects lists it
  (`plugins-effectcraft/crates/engine/src/cmd/file_more.rs:394`).
- Precedent for private state in a lane: Camera Tracker keeps tracks, solve and deleted points in hidden
  string properties (`plugins-effectcraft/crates/effects/src/camera_tracker.rs:71`).

**FilmCraft.** One lane type: `Param { value, keyframes }` in an open map
`EffectInstance.params: BTreeMap<String, Param>` (`plugins-filmcraft/crates/project/src/keyframe.rs:187`,
`plugins-filmcraft/crates/project/src/effect.rs:133`). The control comes from a static `EffectDef`.
Value kinds are variants of `ParamValue` in `plugins-filmcraft/crates/project/src/keyframe.rs` (K below).
Controls are variants of `ParamKind` in `plugins-filmcraft/crates/project/src/effect.rs` (D below).

| Code | Value kind | Line | Control |
|---|---|---|---|
| F-F | `Float(f64)` | K:13 | Float with unit D:33, Angle D:45 |
| F-V2 | `Vec2` | K:18 | Point D:41, Wheel D:52 |
| F-C | `Color([f32; 4])` | K:19 | Color D:42 |
| F-B | `Bool` | K:20 | Bool D:43 |
| F-Ch | `Choice(u32)` index | K:21 | Choice with static labels D:44 |
| F-T | `Text(String)` | K:22 | Text D:46 |
| F-Cv | `Curve(Vec<[f32; 2]>)` | K:24 | Curve D:48, declared not animatable D:333 |
| F-P | `Path(MaskPath)` | K:26 | Path D:54 |

- Interpolates: float, point, colour, path; the rest hold
  (`plugins-filmcraft/crates/project/src/keyframe.rs:97`, `:286`).
- Keys: time, value, one outgoing interpolation and two influences. No speed, no mute, no key id
  (`plugins-filmcraft/crates/project/src/keyframe.rs:162`).
- Expressions and links: none. No file under `plugins-filmcraft/crates/project/src` mentions an expression
  (search, 15 December). Neither design can supply them without a new evaluator.
- Clock: effects evaluate at `effect_time_at` (`plugins-filmcraft/crates/project/src/track.rs:202`).
- Split clones the item with its effects (`plugins-filmcraft/crates/edit/src/lib.rs:114`). Paste allocates
  fresh clip ids (`plugins-filmcraft/crates/engine/src/commands.rs:5001`). Undo is a history step
  (`plugins-filmcraft/crates/engine/src/lib.rs:1542`).
- Renumbering: `Sequence::reassign_ids` remaps clips and tracks and leaves unknown ids as they are; it does
  not visit effect parameters (`plugins-filmcraft/crates/project/src/sequence.rs:300`).
- No id-valued lane: built-in effects name another track by position, "Video 1" to "Video 8"
  (`plugins-filmcraft/crates/project/src/effect/vfx.rs:24`, `:249`).
- Unknown effect id: the instance stays, hidden from panels and from the effect chain
  (`plugins-filmcraft/crates/render/src/remix.rs:206`). The same test shows native private state kept in a
  hidden instance.
- Controls are generated from `EffectDef`, whose fields are `&'static`
  (`plugins-filmcraft/crates/project/src/effect.rs:58`). A package loaded at run time needs an owned or
  interned definition. That is one adapter change for all types, not counted per cell.
- Checkpoint re-appends each changed item whole
  (`plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:222`); the folder overlay replaces
  an array whose elements lack a numeric id
  (`plugins-filmcraft/crates/format/src/project_folder/overlay.rs:20`).

**PhotoCraft.** One lane: `SmartFilter.params: serde_json::Value`
(`plugins-photocraft/crates/doc/src/lib.rs:705`), code **P-J**. It is an untyped bag.

- Saved and loaded verbatim (`plugins-photocraft/crates/format/src/manifest.rs:350`,
  `plugins-photocraft/crates/format/src/convert.rs:600`) and hashed whole into the stage key
  (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:51`).
- Edited by one command (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:181`).
- No keys, expressions or links on a smart filter. The document timeline holds frame counts only
  (`plugins-photocraft/crates/doc/src/video.rs:63`). Under `sdk.md` section 4.4 every parameter is constant
  in a slot without `anim@1`, so this is the SDK's own rule, not a loss.
- Duplicate Layer clones filters and refreshes only layer ids (`plugins-photocraft/crates/doc/src/lib.rs:893`,
  `:898`). Copy to another document uses the same call
  (`plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:452`).
- Renumbering on load replaces every layer id when the stored maximum is far above the process counter
  (`plugins-photocraft/crates/format/src/convert.rs:670`, counter at
  `plugins-photocraft/crates/doc/src/lib.rs:57`). Slices and variables follow through an explicit list
  (`plugins-photocraft/crates/format/src/convert.rs:743`, `:754`). Filter parameters are not on that list.

### 1.2 Every SDK parameter type (`sdk.md` section 4.2), per editor

**H** holds as is. **C** holds the value, with a named native change; size S (under about 50 lines),
M (50 to 300), L (more), all estimates. **X** cannot hold with the behaviour the SDK promises. For PC, H
means "stored verbatim and constant". Rows 9 and 12 of the SDK table are split by dimension.

| # | SDK type | EC | FC | PC |
|---|---|---|---|---|
| 1 | `f32`, `f64` | H E-S | H F-F | H P-J |
| 2 | `i32`, `i64`, `u32` | H E-S; `i64` exact to 2^53 | H F-F; same bound | H P-J |
| 3 | `bool` | H E-B, hold keys | H F-B | H P-J |
| 4 | `Percent` | H E-S Percent | H F-F unit | H P-J |
| 5 | `Angle` | H E-S Angle, turns kept | H F-F Angle | H P-J |
| 6 | `Length` | C E-S Pixels; unit tag (S) | C F-F; unit tag (S) | H P-J |
| 7 | `TimeValue` | C E-S; time field (S) | C F-F; time field (S) | H P-J |
| 8 | `TempoSync` | X no lane, audio kinds | X no lane | H P-J, no audio slot |
| 9a | `Point2` | H E-V2 spatial | H F-V2 | H P-J |
| 9b | `Point3` | H E-V3 | X no three-component kind | H P-J |
| 10 | `Size2` | H E-V2 | H F-V2 | H P-J |
| 11 | `Rect` | H two E-V2 lanes in a group | H two F-V2 entries | H P-J |
| 12a | `Transform2` | H group of native lanes | H F-V2 and F-F entries | H P-J |
| 12b | `Transform3` | H group with E-V3 | X needs 9b | H P-J |
| 13 | `Matrix3`, `Matrix4` | C 9 or 16 E-S; grid (S) | C 9 or 16 F-F; grid (S) | H P-J |
| 14 | `Colour` | C E-C; space tag, ink (S) | C F-C; space tag, ink (S) | H P-J |
| 15 | `ColourWheels` | C four E-C; wheel control (M) | C four F-C; control (M) | H P-J |
| 16 | `Gradient` | C E-G; stop ids (M) | X no gradient kind | H P-J |
| 17 | `Curve` | X no curve kind | C F-Cv; knot ids, keys (M) | H P-J |
| 18 | `Envelope` | C E-T; control (M) | C F-T; control (M) | H P-J |
| 19 | `Steps` | C E-T; control (M) | C F-T; control (M) | H P-J |
| 20 | `impl ParamEnum` | C E-E; stable choice ids (S) | C F-Ch; stable ids (S) | H P-J, id string |
| 21 | `Flags<E>` | H one E-B per choice | H one F-B per choice | H P-J |
| 22 | `Choice` (dynamic) | C E-T; dynamic menu (M) | C F-T; dynamic menu (M) | H P-J |
| 23 | `String` | H E-T Text | H F-T | H P-J |
| 24 | `Font` | C E-T; font menu (S) | C F-T; font menu (S) | H P-J |
| 25 | `Date` | C E-T; date field (S) | C F-T; date field (S) | H P-J |
| 26 | `NodeRef<K>` | H E-L for layers; mask by index C (S) | X no id-valued kind | C P-J; remap pass (S) |
| 27 | `ParamRef<T>` | X uid not a value kind | X params have no id | X no parameter identity |
| 28 | `AssetRef<K>` | C E-T id; picker (S) | C F-T id; picker (S) | H P-J |
| 29 | `IdMatte` | X not traced, no lane found | X no lane | X no id planes found |
| 30 | `FileRef` | C E-T File; broker policy (S) | C F-T; broker policy (M) | C P-J; broker policy (S) |
| 31 | `Location` | C E-T; menu (S) | C F-T; menu (S) | H P-J |
| 32 | `PathValue` | C E-P; anchor ids (M) | C F-P; anchor ids (M) | H P-J |
| 33 | `Button` | C no value; control (S) | C no value; control (S) | H P-J |
| 34 | `Seed` (`u64`) | C E-T decimal; control (S) | C F-T decimal; control (S) | H P-J, exact |
| 35 | `Group<T>` | H E-Grp nested | H one level | H P-J object |
| 36 | `List<T>` | C E-Grp Indexed; list UI (M) | C flat keys; list UI (M) | H P-J array |
| 37 | `Custom<T>` | H E-T Hidden | H F-T | H P-J |

Notes. Row 2 and 34: a binary64 carries 53 bits of integer (arithmetic), so a `u64` seed needs the string
lane. Row 16: EC interpolates gradients only when stop counts match
(`plugins-effectcraft/crates/keyframe/src/value.rs:362`). Row 35: FC groups are one label deep
(`plugins-filmcraft/crates/project/src/effect.rs:66`). Row 26: EC's old adapter already maps a layer
parameter to E-L (`plugins-effectcraft/crates/effects/src/plugin.rs:494`). Row 37: at most 256 KiB encoded,
349,528 bytes in base64 (arithmetic). D15 adds `Quad` (four E-V2 or F-V2 lanes, H) and `Mesh` (no lane in
EC or FC, X; H in P-J); they are outside the totals.

### 1.3 Totals and the deciding check

| Editor | Holds as is | Holds with a named change | Cannot hold | Rows |
|---|---|---|---|---|
| EffectCraft | 16 | 19 | 4 | 39 |
| FilmCraft | 13 | 19 | 7 | 39 |
| PhotoCraft | 35 | 2 | 2 | 39 |

(arithmetic on the table above). Of the 19 EC changes, 12 are size S and 7 are size M. Rows 16, 20, 32
and 34 change what is stored (element ids, choice ids, a decimal string). The rest are controls or tags.

**First-increment set (I).** No chapter lists it. I take it from the first plugin (`sdk.md` section 1.3),
the parameter example (section 4.1), D15 section 6.1 and merge item X1: numbers, integers, `bool`,
`Percent`, `Angle`, `Point2`, `Colour`, `ParamEnum`, `Seed`, `String`, `NodeRef<kind::Layer>`, `Group`.
In EC nine hold as is and three need change S: choice ids, seed as a decimal string, colour tag. So
**R03's check passes for EC**. In FC the same set has one X: the layer or clip reference. In PC it has one
C: the reference remap. The reference is the only first-increment value that is not a plain lane.

## 2. What Design N must add for each "cannot hold" cell

- **FC and PC `NodeRef`, every `ParamRef`.** N must add a host-owned reference table beside the stub, in
  native JSON, walked by the native remap passes. The payload does not come back: this is a typed map of
  ids, not a value payload.
- **EC `Curve`; FC `Gradient`, `Point3`, `Transform3`; `TempoSync`; `Mesh`.** N must add either a new
  native value kind or a static typed value in the stub (`held`). **The payload comes back in part**: a
  typed value map returns. Keys, eases and clocks do not.
- **`IdMatte`.** Not decided here. It needs a trace of the native id-matte storage.
- **Animation of structured types by element id (rows 16, 17, 32).** N must add element ids inside the
  native value kind, per editor. No payload returns, but this is native work that P does not need.

**I** The honest answer is "a third of it". Design L keeps D19's tagged `ParamValue` for the overflow map
and deletes `SavedParam.animation`, `Animation`, `StoredKey`, `Ease`, `Interpolation`, `SpatialTangents`
and `Mode`. Overflow values are constant. An author sees them through the offer as "constant in this
editor", the same rule `sdk.md` section 4.4 already states for a slot without `anim@1`. None of the
first-increment types is in the overflow map in EC or PC.

## 3. Twelve events, first failing step

"Fails" means a first failing step was found on paper. Nothing ran. P is D19 at `e837f7e` without R19's
fixes. N is R03 as written, with references left in the record.

1. **First save.** P: native keys have no id in EC or FC, yet `StoredKey.id` is required; the first key
   made by a native key command has no id to persist. Fails. N: a value of a type with an X cell has no
   home. Fails for those types only; passes for the first-increment set in EC. L: passes on paper.
2. **Autosave by an older build.** Both designs: an older EC or FC rotates newer autosaves away by file name
   without decoding them (R19 D1). Fails in P, N and L alike. The fix is where new builds write, and it is
   independent of this decision.
3. **Open by an older reader.** P: refused at the carrier; passes. N: R03 does not say whether the carrier
   is bumped. Without a bump an older build opens the file, keeps lanes and stub, and renders or exports
   without the effect and without a notice (the two unknown-effect lines cited in section 1.1). Fails.
   L keeps D19's carrier bump and passes.
4. **Duplicate layer or clip.** P: EC `reassign_uids` changes the group uid but not the `frame.id` or the
   `LaneLink` uids inside the frame; FC split and PC Duplicate Layer clone the frame id (R19 D5). Fails in
   all three. N: passes in EC, where the group uid is the identity and layer values are remapped natively.
   Fails in FC and PC if the stub carries its own id. L: identity is the native owner in EC; FC and PC
   allocate at the clone choke points and treat a duplicate id on load as a repair, not a block.
5. **Copy to another document.** P: references sit inside encoded bytes; EC's clipboard clearing and PC's
   `copyToDocument` do not reach them, so a copied effect points at a coincident id. Fails. N: passes for EC
   layer lanes; fails for references left in the record in FC and PC. L: references are native fields that
   the same walks visit.
6. **Cut extraction or selection export.** P: `project_subset` clones the project and prunes a fixed list
   (`plugins-filmcraft/crates/engine/src/project_tools.rs:840`); a matte item named only inside a frame is
   pruned. Fails. N: the same, for a reference inside the record. L: the closure reads the native
   reference table with no record decoding; still new work in `closure`
   (`plugins-filmcraft/crates/engine/src/project_tools.rs:764`).
7. **Undo across a parameter edit and a private-state edit together.** P: one frame, one native
   transaction; passes. N: both edits fit one `Session::edit` or `edit_sequence`; but an artist's direct
   lane edit never tells the plugin, so state derived from parameters goes stale with no rule. Fails. FC's
   stabiliser shows the hazard natively: a parameter change must clear its analysis
   (`plugins-filmcraft/crates/project/src/effect.rs:148`). L: the host stamps a hash of declared lanes
   (D22's `authored` stamp), so staleness is computed.
8. **Package replaced: a parameter added, removed or retyped.** P: passes on paper; all of it is new host
   code. N: add and rename have a native precedent in EC
   (`plugins-effectcraft/crates/effects/src/migrate.rs:265`). A removed parameter has no retired marker,
   and a retype into a type with no lane has nowhere to go. Fails. L: lane operations plus `retired` and
   `held` in the stub.
9. **Package missing.** P: frame kept verbatim; passes, but `MissingDisplay` has no parameter names, so
   lanes show ids. N: EC passes and is better than P, because a `Property` saves its name and control and
   stays editable, keyable and linkable. FC keeps the instance but hides it from panels; the artist cannot
   see or delete it. Fails in FC. L: same lanes, plus a placeholder row driven by the stub's display data.
10. **Expression or link from a native property to a plugin parameter.** EC only; FC and PC have no such
    feature for either design to use. P: the frame is the truth and properties are temporary projections,
    so the projection must exist in every context that evaluates an expression, including the offload
    worker that receives project JSON (`plugins-effectcraft/crates/engine/src/background/offload.rs:755`).
    One missed context gives "no such property". Fails as a design risk. N and L: the lane is the target;
    passes with no new code.
11. **PhotoCraft load-time renumbering.** P: `refs.matte = Node{1500}` inside the payload lands on another
    layer (R19 D4). Fails. N: fails the same way if the reference stays in the record. L: a tagged
    reference in a host-owned field joins the `id_map` pass, after the variables precedent
    (`plugins-photocraft/crates/format/src/convert.rs:754`).
12. **A derived record (D22) read by a second placement.** P: `placement_data` is own-only (D22 F1), and a
    cloned placement id (event 4) aliases the owner. Fails. N: no record table and no reader reference.
    Fails. L: adopts D22's table; the stub holds `records`, the reader side is a native reference, a clone
    shares the record until it writes.

| | Fails (first failing step found) | Passes on paper |
|---|---|---|
| P | 1, 2, 4, 5, 6, 10, 11, 12 | 3, 7, 8, 9 |
| N | 2, 3, 7, 8, 12; 1, 4, 5, 6, 9, 11 in part | 10; 1, 4, 5, 9 in EC |
| L | 2 | the other eleven, all unproven |

## 4. Cost

**Bytes on paper (arithmetic on hand-written sample encodings; field text and number widths are assumed).**

P columns give decoded bytes, then bytes in the file after base64. "Lanes" is N or L. PC has no keys.

| Item | P decoded | P in file | Lanes EC | Lanes FC | Lanes PC |
|---|---|---|---|---|---|
| One eased scalar key | 396 (R19) | 528 | 366 | 130 | none |
| One plain scalar key | 272 (R19) | 364 | 278 | 130 | none |
| One static scalar parameter | 80 | 108 | 294 | 33 | 13 |
| Fixed cost per placement | 531 | 708 + 152 slot | about 300 | about 300 | about 300 |
| 1 MiB private state | 1,398,104 | 1,864,140 | 1,398,104 | same | same |
| Sample effect (below) | | 17,712 | 12,943 | 4,786 | 797 |
| 1,000 eased keys | 396,000 | 528,000 | 367,000 | 131,000 | none |

The sample effect is three lanes with ten eased keys each, one reference and 256 B of state; PC's figure is
static. In EC, P adds about 35 B per lane for `LaneLink`. P pays base64 on everything and twice on private
state. EC's native property is larger per static value because it saves its name and control; that is
what keeps it editable with the package missing.

**FilmCraft checkpoints.** A checkpoint re-appends every changed item whole, so the sequence item that
holds the placement is rewritten on each tick in every design. The difference is the size of the inline
part. For the sample it is 17.7 KiB against 4.8 KiB per tick (arithmetic), which is small. At the limit P
allows a 64 MiB frame, 89,478,488 B in base64, rewritten per tick (R19 D11). L has no frame of that size:
keys are native, and private state above a small inline cap becomes a content-addressed object.

**What each serializer and walk must learn.**

- **EC under P.** A new group kind, the frame codec, a two-way projection between frame and properties,
  `LaneLink`, key ids, the six walks D19 H1 names, and the same projection in the offload worker and the
  queue snapshot.
- **EC under L.** A new group kind with native children, and the stub codec. Walks learn nothing for lanes
  or layer references.
- **FC under P.** `EffectUse` at two owners. Every reader and writer of native keys either works on a
  projection that is written back, or learns the frame: 193 references in 38 non-test files touch
  `.keyframes` (search count, arithmetic).
- **FC under L.** The stub and reference table on the instance; `reassign_ids`, `closure`, split and paste
  learn the table; an owned `EffectDef`.
- **PC under P.** `FilterUse` at two vectors: 128 references in 38 non-test files touch `smart_filters`
  (search count, arithmetic) and see a new enum.
- **PC under L.** The same enum, with `params` kept beside the stub; the `id_map` pass; `reassign_ids`
  allocates the stub id.

**Native files changed per editor (estimate, read from the lists above, not from a patch).** P: EC 12 to
15, FC 20 to 38, PC 10 to 15. L: EC 4 to 6, FC 6 to 9, PC 5 to 7. The carrier bump, the autosave and
recovery roots and the save protocol are the same work in both and are left out of these counts.

## 5. Author view: one small effect, both designs

Proposed SDK; compiles nowhere. Shapes follow `sdk.md` sections 1.3, 4.1, 5.1.5 and 5.14; calls outside
section 4 are abbreviated. The effect: a matte-limited glow with a calibration blob written by a command.

**Against P (D19).**

```rust
#[derive(Params)]
struct MatteGlow {
    #[param(range = 0.0..=200.0, default = 24.0, unit = Unit::Px)]
    radius: f32,
    #[param(default = Percent(0.8))]
    amount: Percent,
    #[param(default = Colour::WHITE)]
    tint: Colour,
}
#[derive(Ports)]
struct Inputs {
    source: Source,
    #[port(binding = Ref("matte"), stage = LayerStage::Masked)]   // saved as SavedRef in the payload
    matte: Peer,
}
#[derive(Data, Clone, Default)]
#[data(id = "calib", version = 1)]
struct Calib { white: [f32; 4] }
impl Entry for Glow { type Params = MatteGlow; type Access = common::OwnData; type Ext = Req<Layers>; }
impl Raster for Glow {
    type Inputs = Inputs;
    fn plan(&self, cx: &PlanCx<'_, Self>, i: &Inputs, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let calib = cx.data::<Calib>().unwrap_or_default();
        let soft = g.blur(g.highlights(g.read(i.source), 0.8), cx.px(p.radius));
        g.output(g.mix(g.read(i.source), g.tint(soft, p.tint, calib.white), g.read(i.matte), p.amount))
    }
}
// session command: tx.set_placement_data(&placement, &Calib { white })?;
```

**Against L (the same under N).**

```rust
#[derive(Params)]
struct MatteGlow {
    #[param(range = 0.0..=200.0, default = 24.0, unit = Unit::Px)]
    radius: f32,
    #[param(default = Percent(0.8))]
    amount: Percent,
    #[param(default = Colour::WHITE)]
    tint: Colour,
    matte: NodeRef<kind::Layer>,                  // a parameter like the others; the host stores it
}
#[derive(Data, Clone, Default)]
#[data(id = "calib", version = 1)]
struct Calib { white: [f32; 4] }
impl Entry for Glow { type Params = MatteGlow; type Access = common::OwnData; type Ext = Req<Layers>; }
impl Raster for Glow {
    type Inputs = Source;
    fn plan(&self, cx: &PlanCx<'_, Self>, i: &Source, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let calib = cx.data::<Calib>().unwrap_or_default();
        let src = g.read(i.source);
        let Some(matte) = cx.ext::<Layers>().layer(g, &p.matte, LayerStage::Masked) else {
            return g.output(src);
        };
        let soft = g.blur(g.highlights(src, 0.8), cx.px(p.radius));
        g.output(g.mix(src, g.tint(soft, p.tint, calib.white), matte, p.amount))
    }
}
// session command: tx.set_placement_data(&placement, &Calib { white })?;
```

| The author must know | P | L |
|---|---|---|
| `Params` derive, ranges, units, defaults | yes | yes |
| `Data` type and its version | yes | yes |
| Read parameters and data in `plan` | yes | yes |
| Write data from a session entry | yes | yes |
| Ports, and a binding grammar for a peer (`Ref`, `Lane`, `From`, `To`) | yes | no |
| A slot constraint and a semantic profile that the binding must satisfy | yes | no |
| Retired parameters and the entry state version | yes | yes |
| A peer or reference may be unbound | yes | yes |
| Per-editor lane coverage: which types animate where, which are constant | no | yes, from the offer |
| Animated placements do not paste across editors | no | yes |
| **Concepts** | **8** | **8** |

(count of "yes" rows, arithmetic). Session code that edits keys learns one more concept under P: stable
key ids in a host key model. The two sources differ only in how the matte is declared and read. Under
`sdk.md` as it stands (sections 4.2 and 5.1.5) a layer is already a `NodeRef` parameter, so the L source
is today's SDK; the P source uses the port binding of D19 section 2. **There is no author-side winner.**
The decision rests on host cost and failure modes. The loss under L is real and must be printed in the
offer: coverage differs per editor.

## 6. Verdict

**Design L, lanes plus stub, in all three editors.** The editors differ only in lane coverage:

- **EC.** Values, keys and expressions are native `Property` children of the effect group, match id equal
  to the `ParamId`. Layer references are `Value::Layer` lanes; other reference kinds go to `Slot.refs`.
  The carrier is `GroupKind::Craft { slot }` with the schema bump of D19 H1.
- **FC.** Values and keys are native `Param` entries in the instance map. References are native ids in
  `Slot.refs`, walked by `reassign_ids` and `closure`. The carrier is
  `EffectUse::Craft { slot, params, masks }` with the gates of D19 H2.
- **PC.** Values are the `params` JSON, constant. References are in `Slot.refs`, added to the `id_map`
  pass. The carrier is `FilterUse::Craft { slot, params, blend, opacity }` as D19 H3.

**Why not P.** It stores EC's key model in every editor, cannot be evaluated by FC or PC, hides references
from every native remap walk, and makes each native key operation either learn the frame or write a
projection back. Eight of twelve events have a first failing step.
**Why not N as written.** It leaves references and the missing-lane types unsolved and drops the carrier
question. It is the right core with three holes.

**What becomes irreversible at the first durable write under L.**
1. The lane profile: the table that maps each SDK parameter type to a native lane kind, its unit and its
   companion lanes, per editor. The stub records its name and version. Changing a row later needs a
   profile version and a native migration.
2. Parameter ids as native names: EC match ids and FC map keys. A reserved prefix for host companions must
   be fixed now.
3. The stub fields and the split between `opaque_state` inline and as an object.
4. Where references live (`Slot.refs`, never inside encoded bytes) and their scope (R19 D7).
5. That the record has no key model. Animated cross-editor paste is not available in version 1.

**Migration path if the choice is reversed later.** L to P is a host-only, lossless conversion: a newer
build reads native lanes through the recorded lane profile and writes `PlacementV1`, with no guest call.
Every lane is host-readable, and P's key grammar can express every native key field read in section 1.1;
the converter allocates the key ids P requires. It needs a carrier version step and a kept backup. P to L
is lossy in FC (two-sided eases, mute, roving and spatial tangents have no native field) and in PC (all
keys). So starting with L keeps both doors open; starting with P closes one.

**Smallest experiment on real builds that would overturn this.** X-L1, no plugin code and no new build:
drive the installed EC at the pin through its control channel with one effect that already has a slider,
a point, a colour, a popup, a layer parameter and a hidden string (the old example plugin, or Card Wipe plus
Camera Tracker). Key three parameters; link one from a native property by expression; then save JSON, save
XML, restore an autosave, duplicate the layer, duplicate the composition, paste the effect into a second
project, delete the referenced layer, undo and redo. After each step compare (uid, match id, value, keys,
expression) and the layer reference.
- If any first-increment lane loses a value, a key, an expression or a reference in a step where the
  document is otherwise intact, the verdict for EC becomes P with R19's fixes.
- The FC half: an instance with an unknown effect id and two extra text entries, through split, nest,
  paste to another sequence, selection export, a folder overlay edit and checkpoint recovery. If any path
  drops or rewrites the unknown entries, FC still uses L but cannot rely on the open map for old readers.
- The verdict also flips if an approved sample case needs animated paste between editors (R03's own
  condition), or if a required upgrade cannot be written as lane operations.

**Amendments to D19 (replace this with that).**

1. Section 2 grammar. Replace `PlacementV1 { pin, entry_state_version, semantic_profile, seed, params,
   retired_params, refs, opaque_state, placement_data, placement_blobs, author_records, fallback, display,
   extensions }` with:
   ```text
   StubV1 { pin: EntryPin, entry_state_version: V, semantic_profile: ProfileVersion, seed: u64,
            lanes: LaneProfile, retired: Vec<ParamId>, held: Map<ParamId, ParamValue>,
            opaque_state: StateRef, records: Map<Name, RecordId>,
            placement_blobs: Map<Name, SavedPlacementBlob>, display: MissingDisplay,
            extensions: Map<ExtensionId, RecordBytes> }
   LaneProfile { id: Name, version: V }
   StateRef = Inline(StateBytes) | Object { digest: Hash, length: u32 }   // inline at most 64 KiB
   ```
   Delete `SavedParam`, `Animation`, `StoredKey`, `Ease`, `Interpolation`, `SpatialTangents`, `Mode`,
   `author_records` and `fallback` from the record grammar. A portable key model belongs to the preset file.
2. Section 2, `Slot`. Replace `Slot { constraint, ports, craft_plugin }` with `Slot { constraint, ports,
   refs: Map<RefId, SavedRef>, craft_plugin }`, where `refs` is native JSON outside the payload. Add: "Where
   the editor has a native reference lane the reference is that lane and has no `refs` entry."
3. Section 1, H1. Replace "add `GroupKind::Craft { slot: Slot, lanes: Map<ParamId, LaneLink> }` … Project
   temporary child Properties from the frame" with "add `GroupKind::Craft { slot: Slot }`. The group's
   children are the lanes: one native `Property` per parameter, match id equal to the `ParamId`, uid from
   the native counter, expression on the property. Group uid is the placement id." Delete `LaneLink`.
4. Section 1, H2. Replace `Craft { slot: Slot, masks: Vec<Mask> }` with `Craft { slot: Slot, params:
   BTreeMap<String, Param>, masks: Vec<Mask> }`.
5. Section 1, H3. Replace `Craft { slot: Slot, blend: BlendMode, opacity: UnitF32 }` with `Craft { slot:
   Slot, params: serde_json::Value, blend: BlendMode, opacity: UnitF32 }`. Add: "`Slot.refs` joins the
   `id_map` pass; `Layer::reassign_ids` allocates a fresh stub id."
6. Section 2, "Host values". Replace the paragraph from "One authored lane feeds UI" to "Retired IDs cannot
   be reused" with: "Authored values, keys, expressions and links are stored only in the editor's native
   lanes, under the lane profile named in the stub. The record stores no key. A parameter whose type has no
   lane in this profile is stored in `held` as a constant and is reported as constant in the offer. The SDK
   receives resolved values from the editor's own evaluator. Unsupported lanes stay intact and inert. A
   retired id is listed in `retired`, its lane is kept, and the id cannot be reused."
7. Section 2, limits. Replace "64 MiB per decoded frame … 262,144 keys per track, 1,048,576 keys total per
   placement" with "256 KiB per decoded stub excluding inline state; 64 KiB inline state; key counts are
   the editor's native limits."
8. Section 2, "Identity". Replace "Never repair duplicates by position" with "A duplicate placement id
   found on load opens read-only with a reviewed repair that re-allocates the later owner in native owner
   order (R19 D5)."
9. Section 3, "Upgrade". Replace "Host maps IDs, links, units, keys and tangents" with "The kit emits lane
   operations (keep, rename, scale and offset, add default, retire, move to `held`). Each editor applies
   them to its native lanes in one native transaction."
10. Section 5, "Copy". Replace "Cross-editor paste needs a qualified bilateral projection" with
    "Cross-editor paste carries the pin, constant values and private state only. Animated lanes do not cross
    editors in record version 1."
11. Section 2 and 6. Replace `placement_data: SavedPlacementData?` with `records` as D22 section 6.2 item 1
    states, and accept its document-level record table for derived data only.

**Amendments to D04 (replace this with that).**

1. Section 1, Capture row. Replace "Parameter values are read from the snapshot at effect time" with
   "Parameter values are read from the snapshot's native lanes at effect time by the editor's own evaluator,
   expressions and links included. The kit evaluates no key."
2. Section 1, rules. Add: "The resolved parameter values at each requested time are an input identity of
   the sealed request and of every cache key. Stored keys are not."
3. Section 1, Publish row. Replace "occurrence still present with the same pin" with "occurrence still
   present with the same pin and the same lane profile".
4. Section 5, "Each editor must change". Add: "implement one lane adapter: enumerate lanes, read a resolved
   value at a time, apply a lane operation."

## 7. Not checked, and investigations requested

Not checked: any runtime behaviour; EC list controls for `Indexed` groups inside an effect; FC angle and
unit semantics; whether PC has any other keyed store that filters could join; native id-matte storage; the
`session/edit.rs` and autosave lines beyond the ones cited; the per-case joins in `cases.tsv`. The
first-increment set is my inference, not a chapter's list. Byte counts use sample encodings I wrote by hand.

Requested:
1. **Run X-L1** on installed builds, EC first. It is the one result that can overturn this chapter.
2. **FilmCraft unknown-instance trace.** Read every load, migrate, preset and essential-sound path for one
   that prunes or rewrites parameters of an instance whose definition is absent (two targeted removals
   exist at `plugins-filmcraft/crates/format/src/lib.rs:321` and `:356`), and size the owned `EffectDef`.
3. **Colour tagging rule.** Decide whether a first-increment `Colour` carries a space tag per value or per
   parameter. EC's colour lane is untagged binary64 and FC's is `f32`. If tags vary per key, row 14 becomes
   X in both and colour moves to a new native kind before the first durable write.
