# R27 · Independent check of the storage choice

> **Integrator note (Fable, 15 December 2026).** Task R27 (Opus 5.5 High, Archbox), written 07:40 UTC. Independent
> check of [D27](D27-native-lanes.md): accepts "lanes plus stub" with three required changes (R1 to R3); finds the
> lossless-conversion argument untrue as written; in PhotoCraft the lane is one untyped value, so the real choice is
> about EffectCraft and FilmCraft. Checked on receipt: no private paths, line lengths, links. Written without sight of
> [D19 revision 2](D19-placement-record-r2.md), which landed at the same time. **Delivered, not accepted.** Findings
> are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R27 · pins: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`
(all three trees clean); design chapters read by commit at plugins-home `edb3285`; FilmCraft's format crate read
at its locked craft-libs `9ed0b22e4e41`. Draft under review: D27-native-lanes.md, sha256 `c360bc05f02c964c…`
(matches the brief). Related drafts read: D25 (cross-contract decisions), R19b (recovery and ids).
Independent review; source reading only. Nothing was built, run or measured. Every number is marked
(arithmetic), (search count) or (estimate).

EC, FC, PC = EffectCraft, FilmCraft, PhotoCraft. P, N, L as D27 defines them. "Stub" = D27's `StubV1`.

## 0. Summary

- **Inputs** match the brief: three HEADs, the draft checksum, and `edb3285` resolves.
- **Census.** I re-derived 15 rows before reading D27's table. 9 agree, 4 agree with an added condition and 2
  disagree (EC layer reference, EC Point3). PC's "holds" needs a second column. One D27 citation is wrong.
- **PC.** "Holds" means storage, not a lane. In PC, L is P without base64 and without a key grammar.
- **References.** "Host-readable native fields" survives load renumbering once it joins `id_map`. The first path
  that fails is PC copy to another document, silently. FC Import Project, Paste Attributes and presets are outside
  D27's plan.
- **FC unknown instances.** Nothing prunes or resets them on load, save, autosave or migration. Three command paths
  rewrite them (preset apply, `effects.setParam`, `mixer.setInsert`), and Paste Attributes leaves them out.
- **Colour.** No editor tags a colour value with a space. EC tags per project, FC per sequence, PC per value
  model plus a per-document profile. A per-value tag needs a new value variant in EC and FC, so declare the space
  per parameter instead.
- **Asymmetry.** Not true as written. Without the package, L→P loses lane order (which index-addressed expressions
  read), companion lanes and the SDK type of ambiguous lanes. P→L loses nothing for any document P would let FC or
  PC write. With R1 the claim holds, but it is not a reason to choose L.
- **Verdict.** L is the right direction. Three changes are needed before the first durable write (section 10).

## 1. Census: 15 rows from source

I chose the rows before reading D27 §1.2, covering all eight requested types:

- EC: Colour, Point3, ParamEnum, NodeRef<Layer>, Gradient.
- FC: Colour, Seed, NodeRef<Clip>, String, FileRef.
- PC: Colour, ParamEnum, Curve, NodeRef<Layer>, FileRef.

Codes: **H** holds as is, **C** holds with a named change, **X** no lane.

### 1.1 Native facts used

- **EC.** `Value` (`plugins-effectcraft/crates/keyframe/src/value.rs:303-318`): `Color([f64; 4])` straight RGBA
  (`:307-308`), `Enum(u32)` index (`:311`), `Layer(Option<u64>)` (`:315`), `Gradient` (`:316`, struct `:171-173`).
  `Property` (`plugins-effectcraft/crates/project/src/props.rs:60-95`) saves name, UI and `static_only`; `ParamUi`
  (`:13-50`) has Point3 without a space (`:30`) and File as a string path (`:44-46`). The old adapter already maps
  plugin parameters to lanes (`plugins-effectcraft/crates/effects/src/plugin.rs:476-496`).
- **FC.** `ParamValue` (`plugins-filmcraft/crates/project/src/keyframe.rs:12-26`): `Color([f32; 4])` (`:19`),
  `Choice(u32)` (`:21`), `Text` (`:22`), `Curve(Vec<[f32; 2]>)` (`:24`); no id-valued or three-component kind.
  Lane `Param { value, keyframes }` (`:187-192`); controls from `ParamKind` (`plugins-filmcraft/crates/project/src/
  effect.rs:31-56`).
- **PC.** One `serde_json::Value` per smart filter (`plugins-photocraft/crates/doc/src/lib.rs:702-709`). Plugin
  types are only `Number`, `Int`, `Bool`, `Choice` by string (`plugins-photocraft/crates/plugins/src/manifest.rs:
  65-95`); `resolve_params` clamps and drops unknown keys (`:207-249`); a run records `{"id","params"}`
  (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:145-151`).

### 1.2 The 15 rows (mine, then D27)

| # | Ed | SDK type | Native lane (file:line as in 1.1) | Mine | D27 |
|---|---|---|---|---|---|
| 1 | EC | Colour | `Color` value.rs:308, `ParamUi::Color` props.rs:31; no tag, no ink | C | C |
| 2 | EC | Point3 | `Vec3` value.rs:306, `Point3` props.rs:30; no space, not spatial | C (S) | H |
| 3 | EC | ParamEnum | `Enum(u32)` value.rs:311, `Popup{options}` props.rs:33; index plus labels | C | C |
| 4 | EC | NodeRef<Layer> | `Layer(Option<u64>)` value.rs:315, props.rs:36; plus companion | C (S) | H |
| 5 | EC | Gradient | `Gradient` value.rs:316, struct :171-173; no stop ids | C | C |
| 6 | FC | Colour | `Color([f32;4])` keyframe.rs:19, effect.rs:42; no tag | C | C |
| 7 | FC | Seed | No kind; built-ins use `Float`, hard range 0..10000 (effect/vfx.rs:53) | C | C |
| 8 | FC | NodeRef<Clip> | None; built-ins pick a track by position | X | X |
| 9 | FC | String | `Text(String)` keyframe.rs:22, `ParamKind::Text` effect.rs:46 | H | H |
| 10 | FC | FileRef | None; only `Text` could carry a handle | C | C |
| 11 | PC | Colour | JSON only; no plugin colour type | H stored, X edit | H |
| 12 | PC | ParamEnum | JSON string id, validated (manifest.rs:236-245) | H | H |
| 13 | PC | Curve | JSON only; no plugin curve type | H stored, X edit | H |
| 14 | PC | NodeRef<Layer> | JSON only; renumbered on load, not on `id_map` | C | C |
| 15 | PC | FileRef | JSON only | C | C |

### 1.3 Disagreements and conditions

1. **Row 4, EC layer reference: C (S), not H.**
   - Every native layer parameter gets a hidden `<id>Source` companion (Enum, hold), created by
     `upgrade_instance` (`plugins-effectcraft/crates/effects/src/migrate.rs:340-353`).
   - The name comes from `layer_source_id` (`plugins-effectcraft/crates/effects/src/lib.rs:945-947`).
   - "No layer" is `Some(NO_LAYER)` = `Some(0)`, which is not `None`
     (`plugins-effectcraft/crates/project/src/item.rs:33-35`).
   - A plugin parameter `matteSource` collides with the companion of `matte`. D27 §6 item 2 reserves a prefix
     only. Reserve the suffix too, or store companions in the host namespace.
2. **Row 2, EC Point3: C (S), not H.**
   - The SDK point carries a space. EC's lane has none, and EC point defaults are fractions of the layer size
     (`plugins-effectcraft/crates/effects/src/lib.rs:176`).
   - Upgrade sets `spatial` only for `ParamUi::Point` (`migrate.rs:323`), so Point3 gets no motion path.
   - Declare the space per parameter in the stub (R1).
3. **Rows 11 and 13, PC: "H" hides a missing control.**
   - PC's plugin dialog is generated from the manifest's four types and refuses to open with the package missing
     (`plugins-photocraft/crates/ui-egui/src/menus/plugin_ui.rs:81-99`). It also clamps recorded values to a
     narrower range on open (`:93-98`).
   - Colour, curve, gradient, point and text controls are new PC work under L and P alike.
   - Edits go through `layer.smartFilter.setParams`, which merges JSON without a schema
     (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:181-185`).
   - Split PC's column into "stored" and "editable". I count 4 SDK rows editable today: numbers, integers, bool
     and choice (estimate: D27 rows 1-3 and 20).
4. **Row 3, condition.**
   - EC remaps popup values **by saved label** when the option list changes (`migrate.rs:220-227`, via
     `refresh` at `:236-243`). `refresh` also rewrites `Property.name` (`:235`).
   - SDK labels are locale text (`t!`), so a project opened in another locale would remap by foreign labels.
   - Store the choice id (D27's named change) and keep localized text out of `remap_enum`.
5. **Row 7, condition.** With the definition absent, FC `effects.setParam` takes the value's type from the
   current template (`plugins-filmcraft/crates/engine/src/commands.rs:4066-4068`).
   - It skips the range check (`:4072`) and the animatable check (`:4055`).
   - So a decimal seed in a `Text` lane accepts any string. Validation needs a declaration in the stub (R1).
6. **Row 9, note.** FC's text builder sets `animatable: false` (`plugins-filmcraft/crates/project/src/effect.rs:339`),
   while the SDK's `String` animates stepped. The owned definition decides this; the lane needs no change.
7. **Citation.** D27 §7 item 2 cites "two targeted removals" at `plugins-filmcraft/crates/format/src/lib.rs:321`
   and `:356`. Both are inside `mod tests` (from `:239`), so they are fixtures, not production paths.

Rows 1, 5, 6, 8, 10, 12, 14 and 15 agree without condition. With rows 9b and 26 moved to C, D27's EC totals become
14 H, 21 C, 4 X (arithmetic on 16/19/4). FC is unchanged.

## 2. PhotoCraft: is "stored verbatim and constant" a lane?

No. A PC "lane" is one untyped JSON value per filter (`doc/src/lib.rs:705`), with no per-parameter identity, keys,
expressions or links. Neither `crates/doc/src` nor `crates/engine-core/src` mentions a keyframe (search,
15 December).

What a PC artist loses against EC for the same plugin: **keys and interpolation** (all; under `sdk.md` §4.4 this is
the SDK's own rule for a slot without `anim@1`); **expressions and links** (all; EC reaches a plugin lane with
`effect(…)(index or name)`, `plugins-effectcraft/crates/expr/src/host.rs:290-300`); **typed UI** (four control types
against EC's full `ParamUi`); **search** (EC reveals matching properties,
`plugins-effectcraft/crates/ui-egui/src/panels/timeline.rs:969`; none found in PC for filter parameters); and,
with the **package missing**, an editable named lane (PC skips the filter at render, `plugin_cmds.rs:164-171`,
keeps the JSON and refuses the dialog).

Is L in PC just P under another name? In effect, yes.

- L stores `params` as plain JSON beside a stub. P stores the same values in a canonical base64 frame.
- Both keep references outside the payload (D25 §2: "the native carrier owns every remappable edge"). Neither
  stores a key.
- What differs in PC is encoding, readability by `filters.rs:181`, and the stage hash. None of these is a
  storage-model difference.

So the decision is an EC-and-FC decision. PC should take whichever record shape keeps one kit codec. D27 §4's PC
counts (5 to 7 files for L, 10 to 15 for P, estimate) mostly measure base64 and the enum, not the lane choice.

## 3. The reference exception: every copy path

"Survives" means the reference still names its intended target, or is unbound, after the operation.

| Path | EC | FC | PC |
|---|---|---|---|
| Split or duplicate layer | yes: lane kept, `reid` keeps target (R19b 5.1) | yes: item cloned | **no**, note a |
| Paste, same document | yes: clipboard clears departed refs (doc_state.rs:202-216) | if paste learns `refs` | yes |
| Copy to another document | yes: same clearing | n/a: one project | **no**, note b |
| Paste Attributes | n/a | **no**, note c | n/a |
| Import or merge project | yes: `+ offset` (project/src/essential.rs:865-872) | **no**, note d | no path found |
| Duplicate comp or sequence | yes: mapped (engine/src/cmd/project_items.rs:250-262) | if `reassign_ids` learns | n/a |
| Selection export, cut extraction | none in EC | if `closure` learns `refs` | n/a |
| Load renumbering | none | none | yes once `refs` joins `id_map` |
| Effect presets | lane travels in the preset group | **no**, note e | n/a |

EC paths are under `plugins-effectcraft/crates/`. "If … learns" rows are in D27's plan.

Notes:

- **a. PC group duplicate.**
  - `Layer::duplicate` gives every child a fresh id and keeps no map
    (`plugins-photocraft/crates/doc/src/lib.rs:892-906`).
  - A filter on child A that references sibling B keeps the original B.
  - D27 amendment 5 only allocates a fresh stub id. It must also remap targets inside the copied subtree.
- **b. PC copy to another document. This is the first path that fails.**
  - It goes through `duplicate` (`plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:452`, `:649`).
  - Layer ids are not unique across open documents (R19b §2; `crates/format/src/convert.rs:822-824`).
  - So a copied `Slot.refs` entry resolves to whichever destination layer has the same number. The target is
    wrong and nothing reports it.
  - D27 event 5 says "the same walks visit" these fields, but PC has no such walk.
  - EC's clearing (`doc_state.rs:202`) is the needed precedent: unbind what leaves its document.
- **c. FC Paste Attributes.**
  - It pushes whole instances onto other clips, possibly in another sequence
    (`plugins-filmcraft/crates/engine/src/clip_ops/edit_menu.rs:316-320`).
  - D27's FC list ("`reassign_ids`, `closure`, split and paste") omits it.
- **d. FC Import Project.**
  - Inside effects it rewrites only Lumetri `lib:` text (`plugins-filmcraft/crates/interchange/src/lib.rs:721-735`).
  - It re-allocates clip and item ids from the destination's counter (`:713-716`, `:752-755`).
  - An unmapped reference can therefore collide with a fresh id. This path is outside D27's list.
- **e. FC presets.**
  - Capture copies instances verbatim (`plugins-filmcraft/crates/engine/src/presets.rs:685-705`).
  - Apply puts them on any clip in any project (`:744-800`).
  - A clip reference must be unbound at capture.

**Answer.** The rule holds wherever a native walk is extended to the field. The first failure is PC copy to
another document, and it is silent. FC needs Import Project, Paste Attributes and presets added to the plan. Every
reference needs a scope: the document, or the sequence in FC (R19b 5.2; D25's `Target::Node(scope, …)`).
Each path needs a golden test.

## 4. The two investigations D27 asked for

### 4a. FilmCraft: what touches an instance whose definition is absent

- **Load.** Nothing pruned.
  - `validate_loaded` touches effects only for `hard_limiter`, by id
    (`plugins-filmcraft/crates/format/src/lib.rs:172-180`).
  - Graphic layer uids are added only to graphic layers (`:146`).
- **Migration.** Nothing pruned. Steps v2→v22 are identity, and v1→v2 only wraps the envelope (craft-libs
  `9ed0b22e4e41` `crates/fcproj-format/src/lib.rs:166-290`; 21 steps, arithmetic 22 - 1).
- **Save and autosave.** Nothing pruned: plain serde of `Project` (`format/src/lib.rs:103-113`). Checkpoints
  re-append items whole (R19b §8).
- **Sequence cleanup "remove effects".** Kept: the retain test is true when there is no definition
  (`plugins-filmcraft/crates/engine/src/sequence_extras.rs:395`).
- **Reset.** No-op: returns early with no definition (`plugins-filmcraft/crates/engine/src/commands.rs:4584`).
- **Effect Controls.** Hidden: rows skip it (`plugins-filmcraft/crates/ui-egui/src/panels/effect_controls/rows.rs:63`).
- **Paste Attributes.** Left out: `is_attribute_effect` requires a definition (`clip_ops/edit_menu.rs:287-289`,
  `:316`).
- **Preset apply.** Rewritten.
  - Keys are retimed, then `dedup_by_key(time)` deletes keys that collide after scaling (`presets.rs:757-762`).
  - Point scaling is skipped because `point_ids` is empty (`:753-755`).
- **Preset save without keys.** Flattened to the playhead value (`presets.rs:695`). This is the user's choice and
  applies to every effect.
- **`effects.setParam`.** No range, animatable or `static` check; the type is taken from the stored value
  (`commands.rs:4043-4080`).
- **`mixer.setInsert`.** Retyped: any non-Bool, non-Choice value becomes `Float` when given a number
  (`plugins-filmcraft/crates/engine/src/mixer.rs:907-910`).
- **Import Project.** Untouched apart from Lumetri (`interchange/src/lib.rs:721-735`).

**Result.** No load, save, autosave or migration path prunes, resets or rewrites an unknown instance. With a
carrier bump the open map is safe against old readers. Three command paths rewrite values and one copy path
silently omits the instance. Under L these become requirements:

- Paste Attributes always copies Craft instances.
- `setParam` and `setInsert` validate against the stub's declaration (R1).
- Preset apply scales by declared kind and never dedups authored keys.

**Owned `EffectDef`.** `.def()` and `find_effect` return `&'static EffectDef`
(`plugins-filmcraft/crates/project/src/effect.rs:1004`) at 190 call sites in 63 non-test files (search count).
EC leaks one interned spec per registered plugin (`plugins-effectcraft/crates/effects/src/plugin.rs:516`). The same
in FC leaves every call site alone: S (estimate). Supporting unload within a session would be L (estimate).

### 4b. Colour: per value or per parameter

- **EC.** Per project `working_space` (`plugins-effectcraft/crates/project/src/settings.rs:209`). Values are
  untagged f64.
- **FC.** Per sequence `working_space: String` (`plugins-filmcraft/crates/project/src/sequence.rs:29`). Values are
  untagged f32.
- **PC.** Per value colour **model** (`Color { mode, c, alpha }`, `plugins-photocraft/crates/color/src/lib.rs:196-200`).
  The ICC profile is per document (`plugins-photocraft/crates/doc/src/lib.rs:1057`).

No editor stores a colour **space** per value. If the SDK needs a per-value tag:

1. EC and FC cannot tag each key. A new value variant is needed, which contradicts D27 §0 item 1. Older builds then
   fail to decode the variant, so a schema bump is required.
2. EC blends colour keys component by component (`plugins-effectcraft/crates/keyframe/src/value.rs:378-381`). Keys
   with different tags have no defined blend unless the native evaluator converts.
3. EC gradient stops are `[f32; 4]` (`value.rs:172`), with alpha split out on parse (`:297`). A per-stop tag has
   no home.
4. Expression and link results are untagged arrays.
5. Ink names have no lane in any editor.

**Rule.** Declare a space per parameter in the schema and record it in the stub's declaration (R1). The host
converts on write, and on read when the working space differs. Ink goes to `held`, which makes it constant.
Without the recorded tag, changing the project or sequence space reinterprets stored numbers. This is inference: I
found no conversion of existing values on a space change, but I did not trace one exhaustively.

## 5. The asymmetry argument

### 5.1 Documents under L that the host alone cannot convert to P without loss

1. **Index-addressed expressions: loss.** EC resolves `effect("X")(n)` as `children.get(n - 1)`
   (`plugins-effectcraft/crates/expr/src/host.rs:292`), counting retired lanes and `<id>Source` companions. D19
   keeps `params` and `retired_params` as separate byte-sorted maps, so P has no order to project, and expression
   text (the index may be computed) cannot be rewritten by the host.
2. **Ambiguous lanes: loss or refusal.** E-T holds String, Seed, Font, Date, AssetRef, Location, Envelope, Steps,
   dynamic Choice and Custom; E-S holds numbers, Percent, Angle and Length. `LaneProfile { id, version }` maps type
   to lane, not lane to type, so without the package P's typed `ParamValue` cannot be written.
3. **Companion lanes: loss.** EC `<id>Source` has no field in P.
4. **Lanes edited while the package was missing: loss.** FC can hold keys on a `static` parameter, a value out of
   range, or a retyped value (§4a). P's typed grammar must refuse or drop these.
5. **No loss:** undo history (in memory only, R19b 1.1); native animation presets on a plugin group (by match
   id); links between editors (none exist). **Scope gap:** presets outside any document must also be converted
   (EC applies `upgrade_instance` to presets, `plugins-effectcraft/crates/engine/src/cmd/animation.rs:217`, `:283`).

### 5.2 Documents under P that cannot convert to L

- **FC.** Two-sided eases, mute, roving and spatial tangents have no FC field. But D19 tells FC to "withhold that
  mode", and D25 restricts FC to representable modes, so an FC-authored P document holds none of them.
- **PC.** P admits static values only (D19 Host values, D25), so nothing is lost.
- **What remains.** Loss is left only for EC records pasted into FC or PC, which L refuses anyway (amendment 10).

### 5.3 Verdict on the claim

Not true as written. L→P becomes lossless only if the stub records per parameter the SDK type, unit or space,
`static`, range, choice ids and the full child order (retired and companions included), and lane edits are
validated against it (R1). With R1 the claim holds, but weakly, because P→L is lossless for every document P lets
FC or PC write. **The asymmetry is not a reason to choose L.** The reasons that remain are host cost, native
expressions, editing with the package missing, and references visible to native walks.

## 6. Four events where D27 has L pass: attempts to make L fail

**Event 3 · an older build opens and saves.** EC refuses a newer schema
(`plugins-effectcraft/crates/project/src/item.rs:400`; without a bump it opens and warns that unknown settings are
lost on save, `plugins-effectcraft/crates/engine/src/cmd/file.rs:88-94`). FC refuses newer schemas (craft-libs
`fcproj-format/src/lib.rs:22`, `:134-135`). Carrier v1 passes. **It fails at the first lane-profile change:** build
B1 (profile v1) opens a v2 file whose lanes are ordinary native values (say v2 stores a choice id companion where
v1 used the index), reads them as valid, edits with v1 meaning and saves a stub that still says v2. D27 §6 item 1
names neither fix. **Revise:** every profile change is a native schema bump, or an unknown profile opens read-only.

**Event 9 · plugin missing, then the user edits a lane.** EC passes: the lane saves control, `static_only` and
name. **FC fails:** Effect Controls skips the instance (`rows.rs:63`); D27's placeholder row needs kinds and
ranges, which `MissingDisplay { name, icon }` lacks; via MCP `setParam` keys a `static` seed or stores an
out-of-range value (§4a). When the package returns, the SDK forbids silent clamping (`sdk.md` §4.1, `range`) and
no rule covers the invalid value. **Revise:** carry the declaration, validate edits, render the placeholder (R1).

**Event 8 · upgrade retypes a parameter (float to choice).** No native precedent: EC `refresh` leaves a kind
mismatch alone (`migrate.rs:250-255`, the `_ => {}` arm), so `Scalar` keys with Bezier eases would sit under a
`Popup`. The operation must map values by table, turn keys to hold, drop eases and tangents, and define what a
float expression now means; none of it is undone by rolling back (§7). "Lane operations plus `retired` and `held`"
is not enough. **Revise:** a retype retires the old id and adds a new one, or is refused.

**Cross-editor paste · event 5, amendment 10.** "Pin, constant values and private state only; animated lanes do
not cross" leaves open: an animated lane (refused, defaulted or sampled? sampling breaks "never sample animation
down to a scalar", D19 and D25); an EC layer reference (FC has no layer id space); private state whose stamp hashes
EC lanes that differ in FC (Point3 goes to `held`). **Fails on paper until named.** Proposed: refuse if any lane is
animated, unbind every reference, mark private state stale.

## 7. Upgrade as lane operations per editor

| Change | EC | FC | PC | Undone by rollback? |
|---|---|---|---|---|
| Rename `a`→`b` | `match_id`; uid and index kept | move map key | rename key | Yes (bijective) |
| Retype float→choice | `Scalar`→`Enum` by table; keys hold; eases dropped | `Float`→`Choice` | to string | **No** |
| Split `a`→`b`,`c` | add at `a`'s index; copy keys per dimension; retire `a` | add, retire | add | **No** if edited |
| Remove `a` | keep lane, `Hidden`, list in `retired` | keep, `retired` | keep, `retired` | Yes, lane kept |

- **Retype** is many-to-one. It drops eases and tangents, and the expression's meaning changes (disable or
  coerce). There is no native precedent: `refresh` leaves a kind mismatch alone (`migrate.rs:250-255`).
- **Split** cannot carry an expression on `a`. After `b` or `c` is edited, key times diverge and a merge would
  invent keys.
- **Rename** with a changed display name breaks name-addressed expressions (`host.rs:293-300`) until it is
  reverted.

**Required.** An upgrade with a retype or a split keeps the source lane retired under its old id and asks for the
same review as a loss. D19 §3 has "explicit review for loss"; D27 amendment 9 dropped it. Restore it.

## 8. The overturning experiment

X-L1 is not the right experiment:

- It drives built-in EC effects through save, XML, autosave, duplicate, paste, delete and undo. D27 and R19b
  already read those paths from source as preserving lanes.
- XML writes numbers in serde's shortest round-trip form (`plugins-effectcraft/crates/engine/src/interchange/
  xml_project.rs:58`).
- So X-L1 can only confirm. It never touches what L adds: a Craft group, a missing package, an upgrade, a locale
  change or a cross-document copy.
- Its FC half tests an `EffectInstance` with an unknown id. D27's Craft placement is a new `EffectUse` variant that
  no existing path visits.

**Cheapest result that would flip EC to P:** a native EC path that loses a first-increment lane's value, key,
expression or reference in a way the stub cannot guard. Candidates, cheapest first:

1. **Index order after upgrade and retire.**
   - A pure test of `effectcraft_effects::migrate::upgrade_instance` plus `expr::host::find_child`.
   - Spec v1 is `[a,b,c]`; v2 retires `b` and adds `d`. Assert that `effect("X")(3)` still names `c`.
   - On source it passes: upgrade keeps unknown children and appends (`migrate.rs:296-339`). A failure flips EC.
2. **Locale label remap.**
   - Run `refresh` on a popup whose saved labels are locale A and whose spec labels are locale B.
   - If the index moves, choices must be stored by id. That is a C, not a flip.
3. **Essential overrides under duplicate.** `reassign_uids` does not rewrite `Essential.overridden` (R19b 5.1,
   not traced). This would hit P's `LaneLink` equally, so it does not discriminate.

None of these needs a GUI or a plugin. Replace the FC half with source tests of `put_attributes`, preset
`instantiate` and `FragmentIds::effects` once a Craft variant exists. D27's other flip condition stands: an
approved case that needs animated paste between editors.

## 9. Verdicts

### 9.1 D27 sections

| Section | Verdict | Exact change |
|---|---|---|
| §0 Brief | Revise | Item 1: Point3 and layer refs need small changes. Item 5 → §5.3 here |
| §1.1 Lanes | Accept | Fix FC citation (§1.3 item 7). Add `<id>Source` and `NO_LAYER` |
| §1.2 Census | Revise | Rows 9b, 26 EC → C. PC gets "stored" and "editable" columns |
| §1.3 Totals | Revise | EC 14/21/4 (arithmetic). R03's check passes for EC with §4b's colour rule |
| §2 Design N | Accept | — |
| §3 Events | Revise | Events 3, 5, 8, 9 as §6. Event 5 fails in PC under L as planned |
| §4 Cost | Accept (estimate) | Not re-derived. PC cost is encoding, not storage (§2) |
| §5 Author view | Accept | — |
| §6 Design L | Accept with R1-R3 | — |
| §6 Irreversible | Revise | Add item 6: the per-parameter declaration table and child order |
| §6 Migration path | Revise | Replace with §5.3 |
| §6 X-L1 | Revise | Replace with §8 tests 1-2 and the §3 golden tests |
| §7 Not checked | Accept | Investigations 2 and 3 answered in §4 |

### 9.2 Amendments to D19

| # | Verdict | Exact change |
|---|---|---|
| 1 `StubV1` | Revise | Add `decls: Vec<(ParamId, LaneDecl)>` in child order, retired and companions included |
| 2 `Slot.refs` | Revise | Add `scope` per entry; name every walk in §3 (FC 8 paths, PC 3), unbind where noted |
| 3 H1 | Accept, change | Reserve `<id>Source` and all companion names; `Property.name` locale-independent |
| 4 H2 | Accept, change | Owned `EffectDef` built from `decls`: visible and editable with the package missing |
| 5 H3 | Revise | `reassign_ids` remaps refs to targets inside the copied subtree; cross-document copy unbinds |
| 6 Host values | Revise | "Lane edits are validated against `decls`, package or not; never sample animation" |
| 7 Limits | Accept | — |
| 8 Identity | Accept | — |
| 9 Upgrade | Revise | Retype and split keep the source lane retired; keep D19 §3 "explicit review for loss" |
| 10 Copy | Revise | "Refused when any lane is animated; references unbound; private state arrives stale" |
| 11 Records | Accept | Rests on D27's quotation of D22; D22 was outside my inputs |

`LaneDecl { sdk_type, unit_or_space, static, range, choice_ids }`. FC walks: `reassign_ids`, `visit_ids`, `max_id`,
paste, Paste Attributes, Import Project `FragmentIds::effects`, `closure`, preset capture. PC walks: `id_map`,
`reassign_ids` with a copy map, cross-document copy.

### 9.3 Amendments to D04

1. **Capture: accept.**
2. **Resolved values as identity: accept.**
3. **Publish row: accept with change.** "… same pin, same lane profile and same `decls` digest".
4. **Lane adapter: revise.** Add "validate an edit against `decls`" and "enumerate and remap references per path".

### 9.4 Conflict with D25

D25 (Host values) says "Add stable native key IDs where absent". D27 §0 item 4 adds none. Decide before the vote.
Under L, element ids (stops, knots, anchors) are needed in any case. Key ids are needed only if session code edits
keys through the `motion` family (`sdk.md` §4.4).

## 10. The three changes I require

- **R1 · A declaration table in the stub.** List each parameter in child order, retired and companion lanes
  included, with its SDK type, unit or space, `static`, range and choice ids.
  - Validate every lane edit against it, including with the package missing.
  - Build FC's owned definition and placeholder from it.
  - This closes L→P type ambiguity and index order, FC edits with the package missing, colour space and choice
    ids.
- **R2 · Complete, scoped reference walks.** Give each reference a scope. Every copy path in §3 remaps or unbinds,
  starting with PC cross-document copy and PC group duplicate. Add FC Import Project, Paste Attributes and presets.
  Give each path a golden test.
- **R3 · Explicit rules for change.**
  - An unknown lane-profile version opens read-only.
  - Retype and split keep the source lane retired, under the same review as loss.
  - Cross-editor paste is refused for animated lanes.
  - Colour space is declared per parameter, with ink in `held`.
  - X-L1 is replaced by the probes in §8.

## 11. Not checked

- D22, D24 and the persistence chapters D19 cites. The byte counts in D27 §4.
- EC `Indexed` list groups. Whether EC converts colour values on a working-space change.
- PSD round trip of a PC Craft filter: R19b Q3 says it is dropped with a warning.
- Every FC caller of `json_to_param` beyond `setParam`. Runtime behaviour of anything.
