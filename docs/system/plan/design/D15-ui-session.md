# D15 · UI, session and author ergonomics

> **Integrator note (Fable, 15 December 2026).** Task C3, Opus 5.5 High. Recorded as delivered. It runs to 663 lines
> because it carries two complete author sources. Public sources were read as search excerpts, not full pages. It
> corrects an error in Fable's own position paper: the attribute `#[param(animated)]` does not exist in sdk.md
> (parameters animate by default). It also checked that paper's first-plugin link, which is right. It confirms that the
> UI crate of the old kit exists only at the legacy commit `68bd8c3e27f5`. Its main objection, that triggers cannot
> give a canvas tool's per-frame answers so a host-evaluated declaration tier is required, is accepted by Fable as an
> objection and awaits Astra's vote and an independent keyboard-only and rapid-edit walk. Nothing was built, run or
> measured.

**15 December 2026 · task C3 · draft, not reviewed.** Domain architect for UI, accessibility and SDK ergonomics.
Inputs: plugins-home `919f5175d62d` (RULES.md; design/README, BRIEF, PARALLEL, D01, D03-fable, D03-merge, D04,
D13a; system/00-spine, sdk, tooling, ui). App pins, read only: EffectCraft `212e73e0a0af`, FilmCraft
`9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, craft-libs `51a9d4eea55d`. Old kit `7c9c70be34e1` and its archive
`68bd8c3e27f5` as evidence only. Public help pages in section 10. Nothing was built, run or measured.

Citation keys: **EC** `plugins-effectcraft@212e73e0a0af`, **FC** `plugins-filmcraft@9a5b06ca4b9f`,
**PC** `plugins-photocraft@f488dbacd4bb`, **CL** `plugins-craft-libs@51a9d4eea55d`,
**KA** `plugins-craft-extensions@68bd8c3e27f5` (archive), **home** `plugins-home@919f5175d62d`. App UI paths
start at `crates/ui-egui/src/` unless a crate is named. Tags: **[O]** observed at the pin, **[I]** inference,
**[P]** proposal.

## 0. Answer

The smallest contract that covers the seven interfaces is **one data schema, three author traits and one rule**.

1. **Declared UI, no code.** The `Params` schema with groups, predicates, units, presets and *handles*, plus a
   per-entry canvas declaration (trigger, cursor, buttons, modifier modes, sample policy). The host evaluates it
   on the UI thread every frame. The common case, a colour effect with a point, is written entirely here.
2. **`Canvas`** (tools, custom handles and passive overlays in one trait), **`View`** (panels, dialog pages,
   custom parameter cells) and **`Job`** (long work, now with sealed choices). All three run in the session.
3. **Echo by host, correction by guest.** Whatever the artist touches moves in the same frame from host-held
   state. A guest reply only replaces a pending proposal or a retained tree later. No guest call decides whether a
   press is claimed, which cursor shows or whether a frame paints.

Against the home candidate (sdk.md §5.12–5.13, ui.md) this removes four author traits (`Handles`, `Overlay`,
`ParamEditor`, `Lane`), `SessionRecord` and panel staging, and adds three handle types, an accumulation rule for
stroke gestures, `tx.set_key` and `JobEnd::Choices`. The colour effect is 61 non-blank lines with no UI code; the
warp brush is 83, with 14 lines of gesture code. The first hour breaks in FilmCraft and PhotoCraft at the
on-canvas point, not in the SDK (section 6.4).
## 1. What exists [O]

### 1.1 Per editor

**Effect controls and parameter model.**
- EC: `panels/effect_controls/panel.rs:304` `show`, rows `effect_controls/rows.rs:150` `prop_row`. A plugin entry
  becomes an ordinary effect spec (D01), so rows come free. `crates/effects/src/lib.rs:175` `ParamSpec` has
  `&'static str` ids; `crates/project/src/props.rs:14` `ParamUi` = Number, Slider, Percent, Angle, Pixels, Point,
  Point3, Color, Checkbox, Popup, Layer, Mask, Path, Text, File, Gradient, Hidden. **No curve kind**; curves live
  in effect-specific editors (`effect_controls/editors.rs:177`). Visibility: `rows.rs:723` `FxScope::shown` calls
  `crates/effects/src/catalog.rs:17` `param_shown`, a `match` on the **effect id string**.
- FC: `panels/effect_controls.rs:168` `show`; `effect_controls/values.rs:44` dispatches on `ParamKind` with
  craft-libs `NumberField`. `crates/project/src/effect.rs:31` `ParamKind` = Float, Point, Color, Bool, Choice,
  Angle, Text, Curve, Wheel, Path; `:58` `ParamDef` has `&'static str` fields and a `group`. **No gradient, no
  visibility rule.**
- PC: filters open a dialog built from a spec string (`dialogs/filter_dialog.rs:410` `params`, `:645` `fields`,
  `:1215` `open_with_spec`, `:1240` `open_smart_edit`) on CL `form_dialogs` (`param.rs:28` `ParamKind` with
  `Custom(CustomRow)`; `:869` `Param` with `visible_when`, `enabled_when`, units, sections; `dialog.rs:1661`
  `HostedParamDialog`). An off-thread worker runs one preview at a time, superseded after a 150 ms settle
  (`dialogs/filter_preview_worker.rs:1`–`23`).
- CL `imaging/src/ui/curve/graph.rs:395` `CurveGraph` and `color-ui/src/ui/gradient/editor.rs:110`
  `GradientEditor` exist; so do `form_dialogs` and `imaging/src/ui/liquify` at all three apps' craft-libs revs.

**On-canvas handles and tools.**
- EC: `effect_controls/viewer.rs:221` `viewer_hook` draws and drags a crosshair for **every point parameter** of a
  selected effect (`:263`–`342`); a start–end guide only when the effect id contains "gradient" or "ramp"
  (`:317`); mesh warp and reshape overlays keyed by effect id (`:288`–`298`, `panels/fx_editors.rs:43,1074`);
  puppet pins in `panels/puppet_tool.rs`, evaluated off thread (`:173`). Tools: closed `enum Tool` (`state.rs:11`);
  the viewer does **not** use CL `CanvasTool` (grep negative).
- FC: Program canvas `panels/monitor.rs:208` calls graphics, masks and transform handles (`:321`–`324`) and runs
  tools through CL `ToolHost::run` (`:342`–`360`); mask pen is CL `PenTool` (`panels/masks.rs:245`). **A
  `ParamKind::Point` has no monitor handle**: its only UI use is `effect_controls/values.rs:107`.
- PC: command-specific centre picks (`dialogs/filter_dialog.rs:1231`), no generic filter handle layer found;
  tools implement `CanvasTool` (`canvas/tools/mod.rs`); Liquify is a CL workspace that owns steps and undo, with a
  proxy of at most 1600 px re-rendered where a dab changed it (`dialogs/liquify_ui.rs:1`–`19`).

**Dialogs.** EC: native dialogs (`panels/dialogs.rs`) and ScriptUI windows drawn from a retained description whose
handlers run as commands (`panels/scriptui_view.rs:1`–`9`; a plugin path RULES 1 retires). FC: `panels/*_dialogs.rs`.
PC: the hosted dialog above.

**Undo.** EC: whole-project snapshots with `History.merge_key` (`crates/engine/src/history.rs:27`–`33`),
`Session::edit(label, merge, f)` (`crates/engine/src/session/edit.rs:12`), per-drag keys from
`effect_controls/common.rs:171` `gesture_key`. FC: `History.merge_key` (`crates/engine/src/lib.rs:400`–`411`),
`edit_sequence_as` (`:1499`), and `value_edit.rs:16` mapping CL `EditEvent` phases to an undo mark. PC:
`crates/ops/src/lib.rs:52` `History`; commands via `crates/engine-core/src/session/execute.rs:14`; gesture
folding not traced (open).

### 1.2 Shared parts and the old kit

- **The craft-libs tool contract is synchronous.** CL `ui-canvas/src/canvas/tool.rs:883` `CanvasTool`: `press`
  returns a `ToolAction` in the same pass; `takes`, `claims`, `regions`, `cursor` are asked every pass. The file is
  byte-identical (blob `e93508bf`) at FC's craft-libs rev `9ed0b22e4e41`, PC's `a7dccb62a088` and the pin; EC's
  craft-ui rev `842aedc3b7fd` differs, and EC's manifest mixes at least five craft-libs revs (`Cargo.toml:14`–`144`).
- **The kit pin has no UI crate.** `7c9c70be34e1` holds only `crates/ext-core` and `crates/ext-store`. The brief's
  "craft-plugin-ui" is in archive `68bd8c3e27f5` only (ui.md §13.3 agrees). It paints a widget list with egui
  (KA `crates/plugin-ui/src/panel.rs:18`), keys widgets by label (KA `crates/plugin-sdk/src/ui.rs:147`) and has a
  separate `Tool` trait (KA `crates/plugin-sdk/src/viewer.rs:261`).

### 1.3 Attaching without stalling the UI thread

Guest code runs in the session actor and, under D04's recommended option (b), in a runner process, so a reply is
at least one message away. The UI thread may consult only the manifest, the last accepted reply and the host-held
draft. Attachment points: generated controls on EC effect-spec rows, an owned FC `ParamDef` source and PC
`open_with_spec`; declared handles in EC's `viewer_hook` loop, beside FC's `canvas_controls` calls and in PC's
dialog preview and canvas; plugin tools as an EC `Tool::Plugin` arm and one kit `CanvasTool` adapter for FC and PC;
panels in EC `dock.rs:17`, FC `dock.rs:13`, PC `panels/registry.rs:76` (ui.md §13.2).


## 2. The contract [P]

### 2.1 Four tiers

| Tier | Runs | Owns | Decides |
|---|---|---|---|
| T0 declared | Host UI thread, per frame | Manifest, per digest | Layout, visibility, ranges, handles, hits, cursor |
| T1 draft | Host UI thread | Host draft: base revision, grant | What shows between replies; what commits |
| T2 session | Kit actor or runner | Guest instance state | Proposals, retained trees, marks, job output |
| T3 compute | Kit workers | Nothing durable | Pixels for committed and draft values (D04 tickets) |

D03-fable's two execution contexts are T2 and T3. T0 and T1 run no guest code. Section 8 argues T0 must be named.

### 2.2 Declared parameters and handles (T0)

Keep sdk.md §4 and ui.md §2.1–2.6 (types, predicates, units, presets, row affordances). Add:

```rust
pub enum Handle {
    Point(Space),
    Radius { centre: ParamId<Point2> },
    Angle { centre: ParamId<Point2> },
    Rect(Space),
    Quad(Space),
    Mesh(Space),
    Path(Space),
    Points(Space),
}

pub struct Quad(pub [Point2; 4]);
pub struct Mesh { pub rows: u16, pub cols: u16, pub vertices: Vec<MeshVertex> }
pub struct MeshVertex { pub at: Point2, pub tangents: [Vec2; 4] }
```

`Quad` draws four corners and an outline. `Mesh` draws a Bezier patch grid with vertex and tangent handles.
`Points` edits a `List<Point2>` (or a list of structs with a `Point2` field): click adds, Delete removes, all on
the host. `Path` uses the host pen editor. Every handle drag is a T1 draft echoed per frame, committed as one undo
step, nudgeable by keys (Shift ×10) and editable by fields; an animated parameter takes a key at the current time
where the slot offers `anim@1`. `#[param(pick)]` on `Colour`, `Point2` and `Curve` adds a host eyedropper over the
viewer; on a `Curve` the sample becomes three knots by a host rule (UI-G17).

### 2.3 `Canvas`: tools, custom handles and overlays in one trait

```rust
pub trait Canvas: Entry {
    fn marks(&mut self, _cx: &CanvasCx<'_, Self>, _marks: &mut Marks<'_>) {}
    fn gesture(&mut self, _cx: &mut CanvasCx<'_, Self>, _g: &Gesture<'_>, _tx: &mut GestureTx<'_, Self>)
        -> Result<()> {
        Err(Error::unsupported())
    }
}

impl Gesture<'_> {
    pub fn phase(&self) -> Phase;
    pub fn new_samples(&self) -> &[Sample];
    pub fn start(&self) -> Point2;
    pub fn latest(&self) -> Point2;
    pub fn mods(&self) -> Mods;
    pub fn hit(&self) -> Option<MarkId>;
}

pub struct Sample { pub from: Point2, pub at: Point2, pub pressure: f32, pub tilt: Vec2, pub tick: bool }

impl<E: Entry> GestureTx<'_, E> {
    pub fn proposed<T: Data>(&self) -> Result<Option<T>>;
    pub fn set_data<T: Data>(&mut self, value: &T) -> Result<()>;
    pub fn set_param<T: ParamValue>(&mut self, id: ParamId<T>, value: T) -> Result<()>;
    pub fn set_key<T: ParamValue>(&mut self, id: ParamId<T>, at: Time, value: T) -> Result<()>;
}
```

Registration chooses the trigger. `.tool(id, ctor)` puts the entry in the tool palette. `.effect(id, E).canvas()`
runs it while a placement is selected (today's `interact@1`). `.overlay(id, ctor)` is passive: marks only, and a
reply with a handle or a gesture result is rejected (ui.md §5.3). Builder declarations, all T0: `.for_effect(id)`
captures the selected placement of that entry; `.cursor(role)`; `Cursor::Brush(param)` draws a ring sized from
the parameter's *draft* value; `.samples(Latest | All)`; `.ticks(bool)`; `.modes(&[(Mods, label)])` shown in the
options bar and HUD while held; `.buttons(..)`; `.snap(policy)`. Bracket keys resize a declared brush parameter.

**Accumulation rule (P-ACC).** ui.md §5.5 makes a tool restate its whole change from base on every update. For
plugin-owned data under `Samples::All` that is quadratic in stroke length. Instead the host keeps the last
accepted proposal of the gesture; `tx.proposed()` returns it (or the base) and `g.new_samples()` carries only the
samples after it. Ordered chunks are never coalesced; a sequence gap or rejected reply cancels the gesture, as
ui.md §5.5 already does for host strokes. `Samples::Latest` keeps restate-from-base.

**How the host answers craft-libs `CanvasTool` (CL `tool.rs:883`) without a guest call.** EC's own viewer gets
the same answers.
- `takes(button, mods)`: from `.buttons(..)`.
- `press` → `ToolAction::Claimed`: when the trigger is live and a captured target exists; otherwise not claimed,
  with the reason in the status line.
- `regions()`: hit regions of the last accepted marks, tagged with their revision.
- `claims()`, `key()`: none in the core. Escape cancels; Delete on host handles stays with the host.
- `cursor()`: the declared role; the brush ring from the draft parameter value.
- `paint()`: accepted marks, symbolic geometry re-evaluated against the draft, the host sample trail, and the
  pending preview band.

### 2.4 `View`: panels, dialog pages and parameter cells

Keep the `View::ui` model of ui.md §1 (keyed host widget tree, diff, two SDK passes, one turn in flight). Fold
`ParamEditor` into it: a view registered with `.param_cell(param)` sees `cx.bound()` = `Bound::Param(Draft<T>)`.
A dialog is a `View` in `PageSlot::Dialog` bound to a placement or a command draft (ui.md §8.1). A list of
document items uses a host source (`ListSource::doc`, ui.md §3.4), so scrolling 100,000 rows costs no guest call.

### 2.5 `Job` with sealed choices

Add `JobEnd::Choices(Vec<Sealed<Choice>>)`. A choice is host-held output (pixels, placement data or a document
proposal) with a label and provenance. The host shows choices after the guest instance is gone, previews each,
and **Adopt** applies exactly one as one undo step (merge item M3, objection A1-O3). Discard drops all.

### 2.6 Late and missing replies

Who draws: the host, in every row. Who owns state: T1 drafts are the host's; guest state lives in T2.
- **Generated control or declared handle drag.** Echo: value, row, handle, guides, readout; a draft render is
  requested from T3. No guest reply exists.
- **`marks`.** Echo: retained marks, with symbolic geometry following the draft. Reply after a commit, selection
  or watched change. Late: previous marks stay, tagged stale, never hit-tested past their revision. None: dimmed
  after `call.elapsed` (500 ms); Retry card after `call.overruns`.
- **Tool update.** Echo: raw sample trail, cursor, ring, mode label. Reply: a proposal rendered in the pending
  band. Late: superseded proposals dropped by sequence. None: the trail stays, the preview lags, Escape cancels
  at once.
- **Tool commit.** Echo: the trail plus "Applying". The final proposal publishes once if base revision, target
  and grant are unchanged; otherwise `Conflict`, zero history and a notice. No reply within `call.elapsed`:
  cancel, zero history, notice. A gesture is never applied later than that.
- **View action.** Echo: press feedback and text drafts. One turn in flight; later input queues (`ui.queue`).
  None: Busy, then the Suspended card (ui.md §1.2).
- **Dialog OK.** The host holds the draft, so no reply is needed to commit or cancel.
- **Job.** Host progress row. Cancel at the next unit; committed units offer Keep or Undo.

### 2.7 Undo unit per interaction

| Interaction | Unit | EC | FC | PC |
|---|---|---|---|---|
| Control or handle drag | One per drag | `merge_key` per drag | `value_edit::run` | Dialog: none until OK |
| Tool gesture | One, Begin to Commit | `edit(label, Some(key), f)` | `edit_sequence_as` | One `execute` |
| Dialog or page | OK one; Cancel none | One `edit` | One `edit_sequence` | One command |
| View edit | One per `doc().edit` | `edit` | `edit_sequence` | `execute` |
| Job | One group; adoption one | Grouped | Grouped | `apply_job` (M5) |

## 3. The seven interfaces

Each item: artist interface and public reference, what the author writes, the route per editor, standing.

1. **Parameter panel with groups, conditional rows, curve and gradient editors, presets.** Reference: Premiere
   curves, where an eyedropper on the monitor places three points. Author: `Params` only. EC: rows free;
   predicates must be data, not the id match (UI-G3); add a `Curve` row from `CurveGraph`. FC: owned definitions,
   predicates, `Gradient` (UI-G2). PC: schema to `form_dialogs::Param`; curve and gradient as `Custom` rows.
   Presets are host owned (ui.md §2.6). Standing: route with host changes in all three; pick-to-curve partial
   (UI-G17); PC smart filters have no keys [I from ui.md §2.10], so the offer must say "constant here" (UI-G18).
2. **On-canvas handles: point, path, corner pin, mesh warp.** Reference: After Effects Corner Pin and Mesh Warp,
   dragged in the composition view. Author: `handle = …`. EC: a plugin `Point` already gets a crosshair with one
   undo step and zero plugin code, because `viewer_hook` walks all point parameters; the corner-pin outline does
   not, since guides follow effect ids (`viewer.rs:317`); quad and mesh generalise `mesh_warp_overlay` (UI-G5).
   FC: no point handle at all (UI-G1). PC: no generic layer (UI-G4). Standing: works today only for the EC point.
3. **Interactive warp or pin tool with capture, modifiers, live preview.** Reference: Photoshop Liquify (freeze
   and thaw masks) and Puppet Warp (pins, Alt-rotate, density). Author: `Canvas` + placement data + a processor
   that replays it, PC's native split (the workspace records steps and `filter.liquify` replays them,
   `dialogs/liquify_ui.rs:7`–`10`). Puppet: pins are a `Points` parameter, Alt-rotate a `.modes` entry, density a
   parameter, triangulation in `plan`; the deformed mesh redraws through `marks` at up to `ui.live.rate` (30 Hz)
   while the pin itself moves every frame. A freeze mask is a second mode writing a mask field. EC: tool arm and
   viewer branch (UI-G6). FC, PC: the kit `CanvasTool` adapter. Standing: route; P-ACC needed (UI-G8); preview
   rate unmeasured (UI-G9).
4. **Modal filter dialog, large preview, before and after.** Author: nothing beyond `Params`, or a `View` page
   with `ui.preview` for non-parameter UI. PC already gives a parameter-only filter its form, canvas preview,
   superseding worker and smart-filter re-edit. EC and FC need a host editor page that renders the schema with a
   `Preview` and a compare split. Standing: route; zero code in PC first.
5. **Dockable manager listing and editing document items.** Author: `View` + family reads + `ListSource::doc`;
   rename is a text commit (one call), reorder a host list move (one call, `tx.move_rows`). Docks per section 1.3.
   Standing: expressible on paper only; the family reads do not exist (UI-G13).
6. **Long job with progress, cancel and candidate review.** Reference: Photoshop Generative Fill, whose variations
   appear in the Properties panel and land on a new layer. Author: a command (prompt, selection) + `Job` returning
   `Choices`. PC: properties slot and `apply_job` (M5). EC, FC: no candidate workflow in the sample; refuse with
   the reason. Standing: gap, `Choices` (UI-G11) and a local model (D13c).
7. **Tracker with per-frame analysis that the artist corrects.** Reference: After Effects tracker, with feature
   and search regions, analyse forward or back, stop and fix drift. Author: a `Job` writing keys on its own
   placement, `Rect` and `Point2` handles for regions and attach point, `Button` parameters with `action =
   "analyse"`. Correcting frame 40 is then a declared handle drag on an animated parameter, zero code. Frames come
   through D13a `Need { sample: SourceOrdinal(..) }`. sdk.md writes keys only through the `motion` family (§4.4,
   §7.7), which FC and PC lack, so `tx.set_key` under `common::OwnData` is the smallest addition (UI-G12). PC:
   refuse (no keys in smart filters). Standing: partial.

## 4. Keyboard, focus, screen readers, scaling, themes, localisation

- **Keyboard.** Host: Tab order, arrows in composites, Escape unwinding, nudges and fields for every declared
  handle, bracket keys for a declared brush (ui.md §11 A3–A4). Author: a keyboard route for every `View` action; a
  `Button` or command for each tool mode. Impossible: a freehand stroke has no keyboard equivalent. Declare it
  essential motion (WCAG 2.2 dragging-movements exception) in the offer (UI-G15).
- **Focus.** Host: one focus path per window, kept across relabels. Author: stable keys for repeated rows. The
  guest cannot take focus without a user action.
- **Screen readers.** Host: AccessKit nodes for every generated control and declared handle, named from the label
  and unit. Author: locale messages for names and help; a name for every `View` control and canvas hit region
  (`craft-ext check` refuses a missing one, ui.md A2); a text summary for any canvas. Impossible: the meaning of a
  display-list drawing (a scope trace, a mesh). Only the author's summary reaches the reader.
- **Scaling.** Host: logical points at 100–200 %, handle hit slop of at least 8 lp, mapping error under one
  physical pixel (A8–A9). Author: nothing.
- **Themes.** Host: tokens in light, dark and high contrast, zero guest calls on a switch (A15). Author: use
  `Ink::*`. Impossible: a raw RGBA in marks does not adapt; `check` warns.
- **Localisation and right to left.** Host: plurals, numbers, units, dates, mirrored chrome (A11–A12). Author:
  `locales/<lang>.toml`. Impossible: text inside an image the guest supplies.

## 5. Deliberately unavailable, and what the artist loses

- **Native windows, OS handles, custom chrome** (no guest code on the UI thread; trusted surfaces stay unobscured,
  spine §7). Loss: plugin-styled floating windows; a second display only as a host float.
- **Guest GPU surfaces in UI** (ui.md §4.5 shader canvas, cut: guest code on the paint path, no workflow of the
  seven needs it). Loss: display-rate GPU visualisations such as a rotating LUT cube. Reopen with a named workflow.
- **Guest hit-testing, claiming, cursor, hover or tool keys** (`CanvasTool` asks synchronously). Loss: plugin-
  computed hover previews such as custom snap ghosts; tool shortcuts become tool options.
- **Modal waits inside a call; timers under 100 ms.** Loss: a filter that asks mid-render; guest-driven animation.
- **Reading screen or preview pixels** (ui.md §3.9). Loss: analysing the viewer without a declared tap.
- **Bitmap cursors, own fonts in chrome** (ui.md §5.6). Loss: branded cursors and typography.
- **Modeless preview-before-apply in a dock** (deferred, section 6.5). Loss: TK9-style mask panels need a dialog.
- **Network and devices** (RULES 16). Loss: cloud generation; PC097 and PC098 stay blocked.

## 6. Ergonomics

### 6.1 A ten-parameter colour effect with one on-canvas point (complete)

```rust
use craft_plugin::prelude::*;

#[derive(ParamEnum, Clone, Copy, PartialEq)]
enum Shape {
    Soft,
    Hard,
    Custom,
}

#[derive(Params)]
struct ToneParams {
    #[param(range = 0.0..=1.0, default = 0.6)]
    strength: f32,
    #[param(range = -1.0..=1.0, default = 0.0)]
    balance: f32,
    #[param(group = "tint", default = Colour::rgb(0.10, 0.25, 0.45))]
    shadows: Colour,
    #[param(group = "tint", default = Colour::rgb(0.95, 0.70, 0.40))]
    highlights: Colour,
    #[param(group = "tint", default = true)]
    keep_luma: bool,
    #[param(group = "response", default = Shape::Soft)]
    shape: Shape,
    #[param(group = "response", show_if = eq(shape, Shape::Custom))]
    curve: Curve,
    #[param(group = "focus", handle = point(Space::BoundLayer))]
    centre: Point2,
    #[param(group = "focus", unit = Unit::Px, range = 0.0..=8000.0, soft = 0.0..=2000.0, default = 600.0)]
    radius: f32,
    #[param(group = "focus", range = 0.0..=1.0, default = 0.5)]
    feather: f32,
}

struct Tone;

impl Entry for Tone {
    type Params = ToneParams;
    type Access = ();
    type Ext = ();
}

impl Raster for Tone {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let src = g.read(inputs.source);
        let luma = g.curves(g.channels(src, Channels::Luma), p.response());
        let tint = g.mix(g.constant(p.shadows), g.constant(p.highlights), g.add_scaled(luma, p.balance));
        let toned = if p.keep_luma { g.blend(src, tint, Blend::Overlay) } else { g.multiply(src, tint) };
        let focus = g.ramp(Ramp::radial(cx.px_point(p.centre), cx.px(p.radius), p.feather));
        g.output(g.mix(src, toned, g.multiply(focus, p.strength)))
    }
}

impl ToneParams {
    fn response(&self) -> Curve {
        match self.shape {
            Shape::Soft => Curve::smooth(),
            Shape::Hard => Curve::linear(),
            Shape::Custom => self.curve.clone(),
        }
    }
}

fn plugin() -> Plugin {
    Plugin::new().effect("tone-split", Tone)
}

craft_plugin::export!(plugin);
```

Plus `Craft.toml` and `locales/en.toml` (ten names, three group titles): about 25 lines of data.

### 6.2 The interactive warp brush (complete)

```rust
use craft_plugin::prelude::*;

#[derive(Data, Clone, Default)]
#[data(id = "field", version = 1)]
struct Field {
    cols: u32,
    rows: u32,
    shift: Vec<Vec2>,
}

struct Warp;

impl Entry for Warp {
    type Params = ();
    type Access = ();
    type Ext = ();
}

impl Raster for Warp {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let src = g.read(inputs.source);
        match cx.data::<Field>() {
            Some(f) if !f.shift.is_empty() => g.output(g.warp(src, Displacement::grid(f.cols, f.rows, &f.shift))),
            _ => g.passthrough(),
        }
    }
}

#[derive(ParamEnum, Clone, Copy, PartialEq)]
enum Mode {
    Push,
    Restore,
}

#[derive(Params)]
struct Brush {
    #[param(unit = Unit::Px, range = 1.0..=1500.0, default = 120.0)]
    size: f32,
    #[param(range = 0.01..=1.0, default = 0.15)]
    pressure: f32,
    #[param(default = Mode::Push)]
    mode: Mode,
}

#[derive(Default)]
struct WarpBrush;

impl Entry for WarpBrush {
    type Params = Brush;
    type Access = (common::OwnData,);
    type Ext = ();
}

impl Canvas for WarpBrush {
    fn gesture(&mut self, cx: &mut CanvasCx<'_, Self>, g: &Gesture<'_>, tx: &mut GestureTx<'_, Self>) -> Result<()> {
        let Some(layer) = cx.placement() else { return Err(Error::user(t!("warp.pick-layer"))) };
        let b = cx.params();
        let restore = b.mode == Mode::Restore || g.mods().alt;
        let mut field = tx.proposed::<Field>()?.unwrap_or_else(|| Field::sized(layer.size()));
        for s in g.new_samples() {
            field.dab(s.from, s.at, b.size * s.pressure, b.pressure, restore);
        }
        tx.set_data(&field)
    }
}

impl Field {
    fn sized(size: Size2) -> Self {
        let rows = (64.0 * size.h / size.w).ceil().max(1.0) as u32;
        Field { cols: 64, rows, shift: vec![Vec2::ZERO; (65 * (rows + 1)) as usize] }
    }

    fn dab(&mut self, from: Point2, to: Point2, radius: f32, amount: f32, restore: bool) {
        let cell = 1.0 / self.cols as f32;
        for (i, s) in self.shift.iter_mut().enumerate() {
            let (x, y) = (i as u32 % (self.cols + 1), i as u32 / (self.cols + 1));
            let at = Point2::new(x as f32 * cell, y as f32 * cell);
            let w = amount * (1.0 - (at.distance(to) / radius).min(1.0)).powi(2);
            *s = if restore { *s * (1.0 - w) } else { *s + (to - from) * w };
        }
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .effect("warp", Warp)
        .tool("warp-brush", WarpBrush::default)
        .for_effect("warp")
        .cursor(Cursor::Brush(Brush::SIZE))
        .samples(Samples::All)
        .ticks(true)
        .modes(&[(Mods::ALT, t!("warp.restore"))])
}

craft_plugin::export!(plugin);
```

The host draws the ring, trail, options bar (size, pressure, mode), the Alt label and the pending preview; Escape,
capture and the undo step are host. The first sample of a gesture has `from == at`; a tick repeats the last point,
so Restore keeps building while the button is held.

### 6.3 Counts and assumptions

| Source | Rust lines | UI lines | Concepts |
|---|---:|---:|---:|
| sdk.md §1.3 glow (home lines 82–115) | 25 | 0 | 6 |
| This colour effect | 61 | 0 (10 attribute lines) | 10 |
| ui.md §14.4 spot tool (home lines 2116–2165), effect excluded | 45 | 45 | 12+ |
| This warp brush, effect included | 83 | 14 in `gesture`, 8 in the builder | 13 |

Lines are non-blank Rust lines. Glow's six concepts: plugin, entry, parameters, raster plan, graph, export. The
colour effect adds `ParamEnum`, groups, `show_if` and `handle`. The warp brush adds `Data`, placement data,
`Canvas`, `Gesture`, `GestureTx`, `OwnData` and tool declarations. The spot tool also needs `Phase`, `instance`,
`Marks`, symbolic points, a HUD and `Bind`.

Proposed or assumed names to settle: `Handle::{Quad, Mesh, Points}`, `Canvas`, `CanvasCx`, `cx.placement()`,
`tx.proposed`, `g.new_samples`, `Sample::from`, `.for_effect`, `.modes`, `.ticks`, `Cursor::Brush`,
`PlanCx::data`, `Displacement::grid`, `Ramp::radial`, `cx.px_point`, `Channels::Luma`. The kernels `curves`,
`channels`, `mix`, `blend`, `ramp`, `warp` and `Blend::Overlay` are in sdk.md §6.2; argument forms are assumed.

### 6.4 Where D03-fable's first hour breaks

Steps 1–3 (`new`, edit, `test`) hold on paper; no code exists at the kit pin, and tooling.md §1 shows a 97.4 s
first wasm build inside the hour (an example, home `tooling.md:24`–`45`). The hour breaks at:
- **Step 4, `craft-ext dev --app effectcraft`: blocked** until each editor has a dev channel, a loader and the
  runner decision (D04 §4, an owner decision).
- **Step 5, "add `#[param(animated)]`": the attribute does not exist.** sdk.md animates by default and opts out
  with `static` (home `sdk.md:516,618`). In PC smart filters nothing animates.
- **The on-canvas point works in EC only.** FC draws no handle for a point parameter; PC has no generic filter
  handle layer. Step 6 `offers` must print "constant here" and "point editable by fields only" per editor.

D03-fable's link `sdk.md#13-a-complete-first-plugin` resolves to §1.3; sdk.md §13 is "Qualification still needed".

### 6.5 What to cut

- `Handles` (`interact@1`) → `Canvas` while selected. Workflows 2 and 7 kept. No loss.
- `Overlay` → passive `Canvas`. No loss.
- `ParamEditor` → `View` with `Bound::Param`. Workflow 1 kept. No loss.
- `Tool::hover`, `Tool::key` → host hover on hit regions, host keys. Loss: guest hover previews, tool shortcuts.
- `Lane` → reserved name. None of the seven uses it. Loss: plugin timeline lanes until a named workflow.
- `SessionRecord` → placement data or the store; workflow 7 shares through placement data. Loss: a live, unsaved
  tool-to-panel exchange.
- Panel staging (`cx.stage`, `commit_pending`, `cancel_pending`) → a command with a `Bind::Draft` page; workflow
  4 kept. Loss: modeless preview-before-apply in a dock.
- Symbolic ops beyond `Pt::param` and `Len::param` → `marks.live()`. Loss: some drags redraw at 30 Hz, not per
  frame.
- Shader canvas, `View3d` and taps leave the core (section 5).

Net session traits for these shapes: `Command`, `View`, `Canvas`, `Job`; four instead of eight
(sdk.md §5.10–5.14).

## 7. Per-editor patch points

N = native change (the editor's own effects gain it too); G = adapter glue. Each check is user visible.

**EffectCraft.**
- N `crates/effects/src/plugin.rs`: a session-owned registry that can unload, replacing 1,024 static slots (D01).
  Check: disable a plugin; rows and handles vanish without restart; re-enable restores values.
- N `crates/effects/src/catalog.rs:17`: `param_shown` also reads per-spec predicates. Check: the curve row shows
  only when `shape` is Custom, and its keys survive hiding.
- N `crates/project/src/props.rs:14`, `effect_controls/rows.rs`: a `Curve` row from `CurveGraph`. Check: one
  curve drag is one undo step; scrubbing shows the curve at time.
- N `effect_controls/viewer.rs:263`–`342`, `panels/fx_editors.rs:1074`: declared guides, `Quad` and `Mesh` in
  place of id matches. Check: a plugin quad shows its outline; one tangent drag is one undo step.
- N `state.rs:11` and viewer dispatch: `Tool::Plugin(key)` with T0 answers. Check: stall the guest 2 s
  mid-stroke; cursor, ring and trail keep moving; Escape cancels with no history.
- G schema to `ParamSpec`, marks to the viewer painter. Check: the tone effect shows the same rows as in FC.

**FilmCraft.**
- N `crates/project/src/effect.rs:31,58`: owned `ParamDef`, predicates, `Gradient`. Check: a plugin gradient edits
  with `GradientEditor`; hidden rows keep values across save and reopen.
- N `panels/monitor.rs:321`: declared-handle layer for the selected clip's effects. Check: drag the tone centre on
  the Program monitor; one undo step; a key at the playhead if animated.
- G kit `CanvasTool` adapter in `ToolHost::run`. Check: one undo step per warp stroke; a proxy toggle keeps the
  field.
- N host editor page from `Params` with `Preview` and a compare split. Check: before and after at the playhead.

**PhotoCraft.**
- G+N `dialogs/filter_dialog.rs:410,1215,1240`: schema to `Param`, `Curve` and `Gradient` as `CustomRow`s, open as
  filter and as smart edit. Check: live canvas preview; OK is one history state; smart edit reopens the values.
- N filter dialog preview canvas: declared handles there and over a selected smart filter. Check: drag the centre
  in the dialog; the preview follows; Cancel leaves no history.
- G `canvas/tools/mod.rs`: the FC adapter. Check: identical ring and trail to FC.
- N properties panel and `apply_job`: choices and one adoption. Check: adopt the second of three; undo removes
  exactly one layer; reopening without the model keeps the pixels.

**Kit.** A new UI crate built against all three craft-libs locks. Check: three builds, no fork (UI-G16).

## 8. Review: "two execution contexts plus triggers are enough" (D03-fable)

**No workflow of the seven needs a third execution context.** Handles, previews and dialogs run in the host;
strokes, marks, panels and jobs in the session; pixels in compute. **Triggers are not enough, twice over.**

1. **Frame-synchronous answers have no trigger.** CL `CanvasTool::press` must return `Claimed` in the pass that
   delivers the press; `cursor`, `regions` and `takes` are asked every pass (CL `tool.rs:883`–`960`). A trigger
   implies a guest turn, at least one message and, under D04 option (b), one process away. An adapter that maps
   the pointer stream to a session trigger either loses the press or makes the UI wait. The contract needs the
   non-executing tier T0 (section 2.1). It is not an execution context, but leaving it out sends authors and
   adapter writers to the trigger table for answers a trigger cannot give.
2. **One serial package actor blocks gestures behind other entries.** Ordinary calls serialise through the
   package actor (spine §4; sdk.md §5.10). A tracker package has a track list panel and a correction tool. A panel
   turn using its full `call.work` (100 ms) delays a queued tool update by about six frames at 60 Hz: the handle
   moves (host echo), but marks and the pending preview lag. Remedy: one lane per entry instance inside the
   package actor, gesture turns first. Instances are already isolated per entry (D117), so only the queue changes.

Verdict: accept two execution contexts; reject "plus triggers" as sufficient. Add T0 and per-entry lanes.

## 9. Gap register

Order: claim · first failing step · cause class · remedy · phase (BRIEF increments) · deciding test · loss.

- **UI-G1** FC point handle · no handle drawn for the selected clip · host change · handle layer at
  `panels/monitor.rs:321` · first portable preview · section 7 FC check 2 · until then fields only in FC.
- **UI-G2** FC full generated panel · `ParamDef` is `&'static`, no predicate, no gradient · host change · owned
  definitions, predicates, `Gradient` · first portable preview · gradient and hidden-row round trip · none after.
- **UI-G3** EC conditional rows and curve · id-string `param_shown`, no curve `ParamUi` · host change · predicate
  data, `Curve` row · first portable preview · section 7 EC checks 2–3 · none.
- **UI-G4** PC filter handles · only command-specific centre picks · host change · handle layer in dialog and on
  selected smart filter · image preview · section 7 PC check 2 · none.
- **UI-G5** Corner pin, mesh from data · no `Quad`, `Mesh`; EC mesh overlay keyed by id · SDK operation + host
  change · section 2.2 · first supported SDK subset · 31 × 31 mesh tangent drag at display rate, one undo · none.
- **UI-G6** Plugin tool in EC · closed `enum Tool`, viewer bypasses `CanvasTool` · host change · `Tool::Plugin`
  arm · editor extensions · section 7 EC check 5 · none.
- **UI-G7** Guest stall never freezes input · `CanvasTool` is synchronous · SDK operation (T0) · section 2.3
  answers · editor extensions · 2 s stall mid-stroke · none.
- **UI-G8** Long strokes stay interactive · restate-from-base grows with stroke length · SDK operation · P-ACC ·
  editor extensions · 2,000-sample stroke on a 65 × 65 field, guest time per update flat within ±20 % · none.
- **UI-G9** Liquify-rate preview of a plugin warp · draft render at brush rate through D04 tickets unmeasured ·
  missing information, hardware · pending band at proxy scale (PC uses 1600 px) · advanced media · 4K layer, 60 Hz
  stroke, runner on, p95 sample-to-preview ≤ 50 ms on the reference Mac · unknown; may force proxy-only preview.
- **UI-G10** Gestures never wait on other entries · package actor serialisation · kit change · per-entry lanes,
  gesture priority · editor extensions · forced 100 ms panel turn, tool update p95 ≤ 2 frames · none.
- **UI-G11** Candidate review · `JobEnd` has no sealed result · SDK operation + external dependency (model) ·
  `JobEnd::Choices`, D13c · specialised workloads · three unequal results after teardown, one adopted, reopen
  without the model · EC and FC have no candidate workflow.
- **UI-G12** Tracker correction without code · key writes need the `motion` family · SDK operation ·
  `tx.set_key` on own placement under `OwnData` · editor extensions · analyse 100 frames, fix frame 40,
  re-analyse from 40, frames 0–39 unchanged · PC refuses (no keys in smart filters).
- **UI-G13** Item manager panel · family reads and `ListSource::doc` are paper · SDK operation + host change ·
  build `image`, `motion`, `timeline` reads · editor extensions · 10,000 layers scroll with zero guest calls,
  rename one undo step · the workflow until built.
- **UI-G14** A UI crate to build on · kit pin lacks it · missing code · new crate, archive as reference ·
  foundation · exists and compiles · none.
- **UI-G15** Keyboard parity for freehand tools · no keyboard equivalent exists · policy · declare essential
  motion, parameter routes for the rest · all · audit flags only the stroke · keyboard-only artists cannot stroke.
- **UI-G16** One renderer for three editors · three craft-libs revisions, EC mixes five · external dependency ·
  build against each lock · foundation · three builds, no fork · until pins align.
- **UI-G17** Curve eyedropper places three knots · pick-in-view covers points and ids only · host change · host
  curve-pick rule · first supported SDK subset · same skin tone, identical knots in all three · none.
- **UI-G18** Uniform animation · PC smart filters have no keys · host policy · `offers` prints "constant here" ·
  first portable preview · `offers` output per editor · animated filters in PC.

## 10. Public sources

Accessed 15 December 2026 as search excerpts, pages not opened in full. Two URL lines exceed the width.

- Premiere Pro, Hue and Saturation curves:
  https://helpx.adobe.com/premiere/desktop/correct-color/add-color-effects/correct-color-using-hue-and-saturation-curves.html
- After Effects, Distort effects (Corner Pin, Mesh Warp):
  https://helpx.adobe.com/en/after-effects/using/distort-effects.html
- After Effects, Tracking:
  https://helpx.adobe.com/after-effects/using/tracking-stabilizing-motion-cs5.html
- Photoshop, Puppet Warp:
  https://helpx.adobe.com/photoshop/desktop/effects-filters/artistic-stylize-filters/distort-specific-image-areas-with-puppet-warp.html
- Photoshop, Liquify freeze and thaw:
  https://helpx.adobe.com/sg/photoshop/desktop/effects-filters/artistic-stylize-filters/freeze-or-thaw-areas.html
- Photoshop, Generative Fill: https://helpx.adobe.com/photoshop/using/generative-fill.html
