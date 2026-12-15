# R15 · Keyboard-only and rapid-edit walk of D15

> **Integrator note (Fable, 15 December 2026).** Task RU1 (Opus 5.5 High, Archbox), written 07:22 UTC. Keyboard-only
> and rapid-edit walk of [D15](D15-ui-session.md): 4 citation mismatches of 57; six places the keyboard walk gets
> stuck; one decisive stroke case. Section 10 was not checked (no page access on that machine). Checked on receipt: no
> private paths, line lengths, links. D15 revision 2 is queued. **Delivered, not accepted.** Findings are tracked in
> the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task RU1 · reviewing D15 at plugins-home `946c1c9`, with D04 r2, D03-fable, D17 (EC3, PC2, PC5),
LIMITS (L-015, L-034), QUALITY, sdk.md and the R03 draft. Pins: EffectCraft `212e73e0a0af`, FilmCraft
`9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, craft-libs `51a9d4eea55d` (read with `git --no-lazy-fetch show`), kit
`7c9c70be34e1`. Independent review, not a lead position; source reading and arithmetic only.
Nothing was built or run. Tags: **[O]** observed at the pin, **[I]** inference, **[A]** arithmetic,
**[E]** estimate.

## 0. Inputs confirmed, two notes

- The three app HEADs match the brief, and their trees are clean. Commits `946c1c9`, `68bd8c3e27f5` and `51a9d4eea55d`
  resolve. The R03 draft is present.
- D15 at `946c1c9` has 672 lines. The other 9 lines are the integrator note (lines 3–11) above the 663-line chapter.
  This is not a mismatch.
- The case sample is at `docs/system/plan/design/cases.tsv`. The path in the brief (`docs/system/plan/cases.tsv`)
  does not exist at `946c1c9`. I used the design path.

## 1. Citation check: 57 checked, 4 mismatches

Paths below are relative to `crates/ui-egui/src/` unless a crate is named, as in D15. CL means craft-libs at
`51a9d4eea55d`. Each line gives the citation numbers, what D15 cites, what is there, and the result.

- 1–4 · EC `effect_controls/panel.rs:304`, `rows.rs:150`, `effects/src/lib.rs:175`, `project/src/props.rs:14`:
  `show`, `prop_row`, `ParamSpec`, `ParamUi` with no curve kind. Match.
- 5 · EC `effect_controls/editors.rs:177` "curves live in effect-specific editors": `channel_popup`. The curves
  editor is `curves_editor` at `:203`. **M1**.
- 6–7 · EC `rows.rs:723`, `effects/src/catalog.rs:17`: `FxScope::shown` calls `param_shown(effect: &str, …)` at
  `:736`. Match.
- 8–9 · EC `viewer.rs:221`, `:263`–`342`: `viewer_hook`, and the crosshair loop with its drag at `:322`–`341`. Match.
- 10 · EC `viewer.rs:317` gradient/ramp guide: the condition is at `:319`, its comment at `:318`. **M2**.
- 11–13 · EC `viewer.rs:288`–`298`, `panels/fx_editors.rs:43`, `:1074`: reshape and mesh-warp overlays matched by id.
  Match.
- 14–17 · EC `panels/puppet_tool.rs:173`, `state.rs:11`, `panels/dialogs.rs`, `panels/scriptui_view.rs:1`–`9`:
  `evaluate_off_thread`, `enum Tool`, the dialogs file, ScriptUI handlers as commands. Match.
- 18–21 · EC `engine/src/history.rs:27`–`33`, `session/edit.rs:12`, `effect_controls/common.rs:171`, `dock.rs:17`:
  `merge_key`, `edit(label, merge, f)`, `gesture_key`, `PanelKind`. Match.
- 22 · EC `Cargo.toml:14`–`144` "at least five craft-libs revs": that range holds four. The fifth, `98583a57`,
  is at `:258`. **M3**.
- 23–24 · EC `effects/src/plugin.rs` 1,024 static slots: `MAX_PLUGINS = 1024` at `:52`. Viewer without CL
  `CanvasTool`: no hit anywhere in EC's crates. Match.
- 25–28 · FC `panels/effect_controls.rs:168`, `values.rs:44`, `project/src/effect.rs:31`, `:58`: `show`,
  `NumberField` at `:80`, ten `ParamKind` variants, `&'static` `ParamDef`. Match.
- 29–33 · FC `panels/monitor.rs:208`, `:321`–`324`, `:342`–`360`, `panels/masks.rs:245`, `values.rs:107`:
  `picture_canvas`, three `canvas_controls` calls, `ToolHost::run`, `PenTool`, the only `ParamKind::Point` use. Match.
- 34–37 · FC `engine/src/lib.rs:400`–`411`, `:1499`, `value_edit.rs:16`, `dock.rs:13`: `merge_key`,
  `edit_sequence_as`, `run`, `PanelKind`. Match.
- 38–42 · PC `dialogs/filter_dialog.rs:410`, `:645`, `:1215`, `:1240`, `:1231`: `params`, `fields`,
  `open_with_spec`, `open_smart_edit`, the centre conversion. Match.
- 43 · PC `dialogs/filter_preview_worker.rs:1`–`23`, 150 ms settle: one preview at a time and supersede, as cited.
  `SETTLE_MS = 150.0` is at `:24`, one line past the cited range. Match, with that note.
- 44–45 · PC `dialogs/liquify_ui.rs:1`–`19`, `:7`–`10`: 1600 px proxy; OK replays the steps (`:8`–`10`). Match.
- 46–48 · PC `ops/src/lib.rs:52`, `engine-core/src/session/execute.rs:14`, `canvas/tools/mod.rs`: `History`,
  `execute`, `CanvasTool` (`:1`, `:28`). Match.
- 49 · PC `panels/registry.rs:76` (dock attachment point): a doc comment. `const fn panel` is at `:77`. **M4**.
- 50–51 · CL `ui-canvas/src/canvas/tool.rs:883`, synchronous `press`: `trait CanvasTool`; `press -> ToolAction`
  at `:894`. Match.
- 52–53 · CL `imaging/src/ui/curve/graph.rs:395`, `color-ui/src/ui/gradient/editor.rs:110`: `CurveGraph`,
  `GradientEditor`. Match.
- 54–57 · CL `form_dialogs/param.rs:28`, `:869`, `dialog.rs:1661`, `imaging/src/ui/liquify`: `ParamKind` with
  `Custom` (`:167`), `Param` with `visible_when` (`:882`), `HostedParamDialog`, the liquify crate. Match.

M1 to M4 are off by one to three lines, or a count over the wrong range. None changes an argument.

## 2. Keyboard-only walk

Citation form from here on: a path with a `plugins-<app>/` prefix is complete. A bare path such as `rows.rs:172` or
`panels/dialogs.rs:203` is under `plugins-<app>/crates/ui-egui/src/` of the editor that bullet names, and the bare
names `rows.rs`, `viewer.rs`, `common.rs` and `panel.rs` are in that tree's `panels/effect_controls/`. CL paths are
`plugins-craft-libs/crates/<crate>/src/…` at `51a9d4eea55d`; `form_dialogs` is `ui-patterns/src/patterns/form_dialogs`.

### 2.1 How each editor moves focus, the basis for every walk below

- **EC.** Panel keys such as `F3` → `window.panel effectControls`
  (`plugins-effectcraft/crates/engine/src/menus.rs:1033`) call `show_panel`, which sets only `app.ui.focused`
  (`plugins-effectcraft/crates/ui-egui/src/app/window.rs:72`–`77`). egui focus does not move, so the first
  `Tab` continues from wherever focus was. AGENTS rule 21 asks for real focus (`plugins-effectcraft/AGENTS.md:36`).
  `Alt+Shift+.`/`,` cycle the tabs in a frame, also by logical focus only
  (`plugins-effectcraft/crates/ui-egui/src/menus/invoke.rs:636`–`645`). Quick Apply (`app.commandPalette`,
  `engine/src/menus.rs:660`) reaches any registered command by name. EC has no `Role::Dialog`, no live-region call and
  no AccessKit node for the composition viewer (grep at the pin) [O].
- **FC.** `Shift+5` → `window.panel.EffectControls` (`plugins-filmcraft/crates/engine/src/shortcut_presets.rs:151`).
  `show_panel` sets `self.ui.focused` (`plugins-filmcraft/crates/ui-egui/src/app/window.rs:164`).
  `Ctrl+Shift+.` cycles visible panels by logical focus
  (`plugins-filmcraft/crates/ui-egui/src/panels/keyboard.rs:722`–`731`).
  Only Select Find Box moves real focus (`keyboard.rs:750`–`755`). The monitor is a named CL `Canvas` "Picture"
  (`plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:284`). Through `ToolHost` a canvas with the keyboard gets
  `ToolKey::Nudge`, `Delete`, `Submit` and `Cancel` (CL `tool.rs:96`–`121`).
- **PC.** Panel toggles are `window.toggle.*`: F7 Layers, F6 Color, F5 Brush Settings, and no key for Properties
  (`plugins-photocraft/crates/engine-core/src/shell_commands.rs:68`–`72`). `focus_panel_body` moves real focus
  (`plugins-photocraft/crates/ui-egui/src/panels/panel_docking.rs:87`–`96`): this is the pattern to require.
  Arrow keys the selected tool does not take nudge the layer as the Move tool does
  (`plugins-photocraft/crates/ui-egui/src/canvas/tools/mod.rs:368`, `:473`–`482`). Holding Cmd stands in the Move tool,
  and Alt stands in the eyedropper or a retouch source (`mod.rs:763`–`773`, `:794`–`799`).

"SR" below is what a screen reader is told: role, name, state.

### 2.2 The seven interfaces

**I1 · Parameter panel (EC, FC, PC).**
- EC: press `F3`, then `Tab` until a row is reached. Stopwatch cells (`panels/effect_controls/rows.rs:172`) and
  name cells (`rows.rs:229`) are `ui.interact` nodes with click sense, focusable in egui 0.37 [I]. rows.rs makes
  no `a11y::` call, so SR: unknown role, no name, no state. A value cell is a hot number (`widgets.rs:130`, no
  `a11y::`). `Enter` or `Space` opens its text field (egui keyboard click [I]). `Tab` goes to the next hot-text
  field (`widgets.rs:95`, `:104`), `Enter` commits and `Esc` cancels (`widgets.rs:109`). A focused hot number has no
  arrow nudge. A popup is a ComboBox with a value (`widgets.rs:446`–`447`). There is no curve row (UI-G3).
  With the panel
  logically focused, arrow keys move the effect selection, and with no effect header selected they nudge the layer
  (`panels/effect_controls/panel.rs:10`–`14`). To leave, there is no key back to the viewer except another panel key.
  **Stuck:** rows have no name, the entry key moves no focus, and arrow keys can nudge the layer by surprise.
- FC: press `Shift+5`, then `Tab`. Rows are CL `NumberField::new(label, …)`
  (`plugins-filmcraft/crates/ui-egui/src/panels/effect_controls/values.rs:80`, `:94`), named from the label [I CL
  contract]. A point is two fields (`values.rs:107`). To leave, `Ctrl+Shift+.` moves logical focus only.
  **Stuck:** entry and exit move no focus. Gradients and conditional rows are missing (UI-G2).
- PC: open from the filter menu or by command. Inside the dialog, `Tab` walks fields, `Enter` is OK, `Esc` cancels,
  and Alt turns Cancel into Reset (CL `ui-patterns/src/patterns/form_dialogs/dialog.rs:317`–`319`; focus scope
  `:815`, `:909`). A point is X and Y fields (CL `param.rs:124`). Curve and Gradient arrive as `CustomRow` closures
  (CL `param.rs:385`–`398`), whose keyboard is whatever the closure draws. **Stuck:** D15 names no keyboard contract
  for custom rows.

**I2 · On-canvas handles (EC today; FC and PC after UI-G1 and UI-G4).**
- EC: the viewer crosshair uses `Sense::drag()` (`panels/effect_controls/viewer.rs:326`), focusable [I], with no key
  handling, no role and no name. It has only an automation id (`viewer.rs:331`). The keyboard route is the X and Y
  fields in Effect Controls (`rows.rs:337`). The point-pick button (`rows.rs:55`) arms a pick that only a pointer
  click in the viewer commits; `Esc` cancels (`viewer.rs:113`–`116`). SR: nothing for the handle.
- FC: no handle exists. Fields only (`values.rs:107`). The named canvas already receives nudges (CL `tool.rs:96`).
- PC: dialog fields only (CL `param.rs:124`). No canvas handle.
- Gestures and their keyboard paths under D15 §2.2. Drag a point: arrows, Shift ×10 (promised; missing in EC
  today). Choose which handle takes the nudge (corner 1 to 4, a mesh vertex, a tangent): **missing**, with no
  handle focus order named. Add a `Points` item: **missing** (click adds). Delete one: `Delete` (host). Rotate an
  `Angle` or resize a `Radius`: unspecified. Move a mesh tangent: **missing**. Pick-to-curve: **missing**, because
  a pointer click commits.

**I3 · Interactive warp or pin tool (EC, FC, PC).**
- Selecting the tool. EC tools are a closed enum with fixed keys (`menus/commands.rs:92`–`100`).
  FC keys are at `plugins-filmcraft/crates/ui-egui/src/menus.rs:181`. D15's builder has no `.shortcut`; R03's has
  one. The route is Quick Apply or a menu, if the host registers a `tool.<entry>` command; D15 does not say.
- Options bar (size, pressure, mode): reachable only if each host's options bar is in the Tab order. Not shown
  for plugin tools. Bracket keys resize the brush (D15 §2.3).
- Stroke: no keyboard path. D15 declares this essential motion (UI-G15). The warp brush offers no alternative,
  such as "apply one dab at a keyboard-placed point". Pins: adding one is missing, Alt-rotate is missing, density is
  a field. `Esc` cancels with no history (D15 §2.6).
- PC adds a trap: D15 §2.3 removes `key()`, so an arrow key on a plugin tool reaches `Preflight::key` and moves the
  layer (`canvas/tools/mod.rs:473`–`482`), one undo step per press. Alt or Cmd may be taken by a stand-in tool
  before the plugin's `.modes` sees them (`mod.rs:763`–`773`, `:794`–`799`).
- SR: EC's viewer has no node. FC's canvas is "Picture". PC's canvas is a `Role::Canvas` node
  (`chrome_settle_trials.rs:411`). No design says what is announced when a mode changes or a stroke commits.

**I4 · Modal filter dialog (PC exists; EC and FC need a host page).**
- PC: the keys are as in I1. Preview is a check box (`Role::CheckBox`, `canvas.rs:344`). Before/after
  is "the Preview check box held down" (CL `dialog.rs` doc), and a keyboard hold is **not shown**. The preview pane
  pans by drag only: **missing** a keyboard pan.
- EC: `egui::Modal` (`panels/dialogs.rs:203`–`260`) blocks the dock [I]. There is no dialog role, so SR is not told a
  dialog opened. FC: CL contract dialogs (`panels/info_dialogs.rs:10`). Both need D15's host editor page.

**I5 · Dockable item manager (all three).**
- Reaching the panel: EC through the menu, then `Alt+Shift+.`; FC through `Ctrl+Shift+.`; PC through
  `window.toggle.<id>`. A plugin panel needs a new `PanelKind` arm in EC (`dock.rs:17`) and FC (`dock.rs:13`), and
  a registry row in PC.
- Inside, D15 uses a host list (`ListSource::doc`). Up/Down and selection are host list keys (EC `a11y.rs:1`–`3`
  shares list keys [O]). Rename is a text commit. **Reorder by keyboard: missing** (D15 names only `tx.move_rows`).
- **Stuck:** in EC and FC the panel key moves no focus. Only PC's `focus_panel_body` lands focus in the body.

**I6 · Long job with progress, cancel and candidates (PC; EC and FC refuse).**
- PC: start it from the menu. Progress shows in the status bar with Cancel, and in the blocking dialog `Esc`
  cancels (`plugins-photocraft/crates/ui-egui/src/jobs_ui.rs:8`–`10`). No completion announcement was found in
  `jobs_ui.rs`. Choices sit in Properties, which has no default key (`shell_commands.rs:70`). The keys to move
  between choices, compare one with the original, and Adopt are **unspecified** in D15 §2.5. "Three results ready"
  needs a live region (AGENTS rule 21).
- EC: Render Queue progress is a named `ProgressIndicator` with hover sense, not focusable
  (`panels/render_queue.rs:654`). FC: `jobs.rs:108` cancel. Neither announces completion.

**I7 · Tracker with correction (EC, FC; PC refuses).**
- `Tab` to the `Button` parameter "analyse" and press `Enter` or `Space`. That works where the panel is named (FC) and
  is unnamed in EC (I1). The job runs as in I6.
- Correcting frame 40: move the playhead by keyboard, then edit the animated `Point2` X and Y fields. A key at the
  playhead is zero code: EC `prop.set` and `prop.addKey`, FC `effects.setParam`.
- Moving the search or feature `Rect`: arrows per D15, missing today. Per-frame confidence lives only in marks: SR
  gets nothing unless the author writes the text summary D15 §4 asks for.

### 2.3 Where the walk gets stuck (summary)

1. Panel entry moves only logical focus in EC and FC (EC `app/window.rs:72`–`77`; FC `app/window.rs:164`,
   `keyboard.rs:722`). D15 §4's "one focus path per window" needs PC's `focus_panel_body` behaviour in all three.
2. EC Effect Controls rows and hot numbers have no role or name (`rows.rs`, `widgets.rs:130`), so every generated row
   inherits the defect. D15's "AccessKit nodes for every generated control" is a host change in EC, not a given.
3. Declared handles have no handle focus order, no keyboard add for `Points`, and no tangent keys. D15 §2.2 promises
   nudges without saying which handle receives them.
4. D15 §2.3 removes tool keys. In PC arrow keys then move the layer, and Alt or Cmd stand-ins pre-empt `.modes`.
   This is the one keyboard **trap-like** hazard: recoverable by undo, but silent.
5. Dialog role and job-completion announcements are absent at all three pins. D15 does not require them.

## 3. Rapid-edit walk

Constants [A]: 120 input events/s over a 60 Hz display gives 2 events per pass and 16.7 ms per pass. A 2.0 s gesture is
240 events and 120 passes. D15 limits: `call.elapsed` 500 ms, `call.work` 100 ms, `ui.live.rate` 30 Hz (33.3 ms),
`tool.ticks` 60 Hz. PC preview settle is 150 ms (`dialogs/filter_preview_worker.rs:24`). R03 does not say where a
reducer runs. I assume guest code in the runner, as for any session entry under D04 option (b).

**Case A · parameter drag, 2 s at 120 events/s.**
- Triggers only (sdk §4: the host draws and drags parameters): 0 guest calls for the control. The value echoes each
  pass. Each pass asks for a draft render, so up to 120 `plan` calls plus W kernel calls each [A]. Renders supersede,
  as PC's one-preview worker does (`filter_preview_worker.rs:1`–`6`), so a slow plan just leaves the last finished
  frame shown as stale. With a 50 ms render about 40 previews complete [A from E]. There is no backlog.
- D15: identical (T0/T1). P-ACC does not apply.
- R03: a recipe effect makes 0 guest calls; a node makes W per pass and no `plan` [A].
- Undo, all designs: one step. EC uses a per-drag `merge_key` (`effect_controls/common.rs:171`), FC `value_edit::run`
  (`plugins-filmcraft/crates/ui-egui/src/value_edit.rs:16`), PC none until OK.
- Guest fails mid-drag: the value keeps moving because it is host-held. The placement turns "failed" for that
  generation (D04 §1). The release still commits one value.
- Budget: echo ≤ 16.7 ms [A]; preview p95 ≤ 50 ms is UI-G9's target, unmeasured [E].

**Case B · canvas handle drag, 2 s.**
- Bound handle (`handle = point`). Triggers only: sdk §5.1.8 already has the host drag it with no plugin call, so 0
  calls during the drag and 1 `handles` call after commit. D15: the same, plus symbolic marks following the draft.
  R03: marks come only from the reducer, so up to 240 calls (120 if coalesced per frame), each copying the state in
  and out [A]. The handle drawn lags by one turn.
- Free handle with its own rule (a constraint). Triggers: `drag` per coalesced update, 120 calls, each restating
  from base. The handle sits where the guest last put it, so it lags one turn. **`CanvasTool::press` must answer in
  the pass** (CL `tool.rs:894`), so the adapter has to claim from data it already holds: a hidden declaration.
  D15: `Canvas::gesture` per update, the same 120 calls, with the raw trail echoed in the same frame. R03: 120–240
  reducer calls. Dropping events is safe only for restate-style reducers (`ev.drag()`), and R03 does not say which
  kind it means.
- Undo: one per drag (EC `merge_key` per drag at `effect_controls/viewer.rs:340`). Guest fails: triggers cancel and
  restore base (sdk §5.13). D15 cancels with zero history and a notice. R03's error path is unstated.
- Budget: echo ≤ 16.7 ms [A]. A free-handle reply within one frame needs turn + IPC ≤ 16.7 ms [E].

**Case C · text field, 10 characters at 15 keys/s (last key at 0.60 s).**
- A `String` parameter: the host holds the draft and commits on `Enter` or blur, so 0 guest calls per key in all
  three designs. The commit is 1 render (1 `plan`, or 0 for an R03 recipe) and one undo step (EC `prop.set` from
  `rows.rs:553`).
- A View field with live filtering. Triggers and D15: one turn in flight, later input queued (D15 §2.6). If each
  key queues a turn of 100 ms, the last result lands 1.00 s after the first key, 0.40 s after the last [A]. If
  queued text edits merge, the lag is one turn. Neither ui.md nor D15 states which. R03: 10 reducer calls,
  with no merge rule.
- IME composition and undo of typed text inside a View are unspecified in all three designs.

**Case D · scrub during playback, 2 s.**
- Up to 120 time changes [A]. Triggers: 120 `plan` calls, plus 120 marks calls for an overlay that watches time.
  D15: 120 `plan` calls. Marks bound symbolically to animated parameters make **0 calls**, because the host evaluates
  keys at time. Other marks make up to 60 calls at 30 Hz; late ones are stale-tagged and never hit-tested (§2.6).
  R03: 0 for recipes, and 120 reducer calls if a time change is an event (R03 has no symbolic marks).
- Undo: none (navigation). Guest fails: the frame is marked failed, and marks dim after 500 ms.
- Budget: 16.7 ms per frame for 60 fps playback, plan plus render [A]; marks ≤ 33.3 ms [A].

**The decisive slow-guest case: warp brush under `Samples::All` (D15 §2.3 P-ACC).** D15 says ordered chunks
are "never coalesced". If the host sends one chunk per pass and the guest needs 25 ms per chunk, the backlog grows by
25/16.7 − 1 = 0.5 s per second of stroke [A]. At release the commit waits behind 0.5 × T. Above T = 1.0 s that
exceeds `call.elapsed` (500 ms), and D15 cancels the stroke with zero history [A]. So **every stroke over 1 s is
lost** with a guest only 1.5× slower than the frame. If instead one chunk is in flight and the next carries all
samples since the last accepted proposal (the reading `tx.proposed()` suggests), lag is bounded by one turn. D15
must state the second rule. The deciding test: a 3 s stroke with a 25 ms guest commits exactly once.
State size [A]: the warp field on a 16:9 layer is 65 × 37 = 2,405 vertices × 8 B = 19,240 B per proposal, or 2.3 MB
per 2 s stroke at one proposal per pass. A square layer is 4,225 × 8 = 33,800 B, under R03's 64 KiB cap. Dab work is
2,405 vertices × 120 samples/s = 288,600 vertex updates/s [A].

| Design | Guest on UI path | Press answered in pass | Echo source | Merge rule stated | One undo |
|---|---|---|---|---|---|
| Triggers only | no | no (adapter guesses) | raw pointer only | Latest: yes; All: no | yes |
| D15 tiers | no | yes (T0 data) | host draft and trail | Latest: yes; All: **no** | yes |
| R03 reducer | no | not stated | reducer marks (lag) | no | yes |

## 4. The declaration tier against ten tool-like products

My ranking, by how hard each stresses the canvas tier. D = a declaration can express it. T = a trigger (guest
turn) must. X = impossible in both.

1. **AE006 King Pin Tracker.** Quad corners: D. Eight feature and search `Rect`s: D. **Feature box inside its search
   box**: T. Track path: D when keyed. Confidence readout: T.
2. **AE004 Mocha Pro.** Spline roto: D (host pen). Surface `Quad`: D. Snapping a spline to image edges: **X**
   (no preview read, D15 §5).
3. **AE007 Spot Clone Tracker.** Source and target circles: D. **Target keeps its offset when the source moves**: T.
   Live clone preview: D (T3 render of the draft).
4. **AE011 Lockdown.** Mesh vertices: D (`Mesh`). Mesh following the track: D when keyed. Per-vertex confidence: T.
5. **AE054 Rubberhose.** Two controls: D. Constant-length bend drawn during the drag: T (≤ 30 Hz). Shift for a
   straight limb: T.
6. **PR012 Drag Zoom.** **Drawing a new rectangle by dragging on empty canvas**: T. Shift aspect lock: T. The host is
   FC, which has no handle layer (UI-G1).
7. **PC036 SmartMask.** Keep/drop strokes with pressure: T (`Samples::All`). Ring: D. Mode: D. Keep/drop marks
   distinguished only by colour break AGENTS rule 21.
8. **PC068 Lazy Nezumi.** Rulers and guides: D. Snapping to plugin guides: T. **Filtering the native brush's input**:
   **X**.
9. **PC063 MagicPicker.** Panel wheel: D (View). HUD wheel at the cursor on a key chord: **X** (D15 cuts tool keys
   and hover).
10. **AE008 Lens Distortion Matcher.** Lines along straight edges: D (`Points` or `Path`). The fit is a Job.
    Undistort preview: D. Grid: D.

Cross-cutting [O CL `tool.rs:23`–`45`]: one pointer per sample, with pressure, tilt and kind (mouse, pen,
touch). Pen pressure and tilt reach a trigger as `Sample` fields (D15 §2.3). **Multi-touch** (pinch, two-finger
rotate) is X in both. Cursors: D (roles). Numeric readouts of host values (length, angle): D if the host formats them;
readouts of guest values: T. Snapping: D for host targets (grid, guides, points), T for guest-computed targets.

**The cheapest interaction that breaks the declaration tier is a constraint between two handles.** Examples: King Pin's
feature box must stay inside its search box, and Spot Clone's target keeps its offset when the source moves. Each
needs the second handle to move in the same frame as the first. That needs either a new constraint primitive per
relation (a declaration language that grows, R03 §4.4's own warning) or a guest turn, which makes the second handle
lag by one turn while the first moves at frame rate. It breaks the tier without breaking the product, because a
one-turn lag on the dependent handle is acceptable. What neither tier can do is pointer-rate feedback computed from
guest data or from viewer pixels (rank 2, rank 8, rank 9).

## 5. Automation parity for the two author sources

Each editor's rules require the automation interface to do everything a panel does
(`plugins-effectcraft/AGENTS.md:29`, same text at FC and PC `AGENTS.md:29`). In the lists, "ui.*" means synthetic
input through the control channel (`ui.click`, `ui.drag`, `ui.key`), not a command.

Tone effect (§6.1), as action: EC · FC · PC.
- Apply the effect: `effect.apply` · `effects.apply` · the command id through `execute` (`session/execute.rs:14`).
- Set any of the ten values: `prop.set` (`rows.rs:116`) · `effects.setParam` · command args at OK. Smart-filter
  re-edit: none found.
- Edit curve knots: none (no curve row) · `effects.setParam` [I] · none (custom row).
- Drag the centre handle: `prop.set` with merge (`viewer.rs:340`) · `effects.setParam` (fields) · dialog field args.
- Key a value or toggle animation: `prop.addKey` · `effects.addKeyframe`, `effects.toggleAnimation` · none (no keys).
- Apply or save a preset: `presets.applyEffect`, `presets.save` · `presets.apply`, `presets.save` · none found.
- Open or close a group: ui.* only in all three.

Warp brush (§6.2), as action: EC · FC · PC.
- Choose the tool: none (closed enum) · none · none.
- Set size, pressure or mode, including bracket-key resize: none named by D15 in any editor.
- **Paint a stroke (the gesture): none in any editor.** EC and FC have ui.drag only. PC's `paint.stroke` drives native
  brushes only.
- Alt Restore while stroking: none · none · none.
- Cancel and undo: ui.key and `edit.undo` [I] in all three.
- Read or replace the `Field`: none · none · none.

Finding: a `Canvas` gesture has no command form. The smallest fix gives each `Canvas` entry a host command,
`plugin.gesture {entry, target, mods, samples[]}`, that drives the same `gesture` calls from a recorded sample list.
It doubles as the keyboard alternative ("apply at a point"), the automation route, PC5's replay record,
UI-G8's fixture and the gesture half of LIMITS L-015 (recorded gestures with no scoped plugin replay).

## 6. The two author sources, read cold

Line numbers are D15's at `946c1c9`. The guide's first plugin (sdk §1.3) introduces six concepts: plugin, entry,
params, raster plan, graph, export.

**Tone effect (§6.1): 61 Rust lines.** D15 counts 10 concepts. I count **17**: the six plus `ParamEnum`, groups,
`show_if`/`eq`, `handle`/`Space`, `unit`/`soft`, `Colour`, `Curve` (`smooth`/`linear`), point mapping (`px_point`),
graph values versus images (`constant`), blend modes, and ramps.
- Concepts the guide never introduces. Line 342 `Colour::rgb` and lines 385–386 `Curve::smooth`/`linear` are absent
  from sdk.md. Line 375 `g.constant` is not in the §6.2 kernel library. Line 377 `cx.px_point` is a second name for
  sdk's `cx.to_pixels` (§4.3), which breaks rule R1. Line 374 `g.channels(src, Channels::Luma)` uses a form §6.2 does
  not show.
- Wrong guesses that compile. Line 353 `centre` has no `default` (sdk §4.1 gives `Point2::CENTRE`), so if
  `Point2::default()` is the origin the focus starts at the layer corner. Line 375 `g.add_scaled(luma, p.balance)` and
  line 378 `g.multiply(focus, p.strength)` mix images and scalars, and §6.2 gives no overload rule. Line 350 `show_if`
  hides `curve`, but lines 384–388 silently ignore it when Shape is not Custom, which is correct but untested.

**Warp brush (§6.2): 83 Rust lines.** D15 counts 13 concepts. I count **24**: `Data` with id and version, placement
data, two entries, `Displacement`, `ParamEnum`, tool options as `Params`, `Canvas`, `CanvasCx`, `Gesture`,
`GestureTx`, `proposed`, `set_data`, `new_samples`, `Sample`, `mods`, `OwnData`, `Error::user`, `t!`,
`placement`/`size`, a typed id (`Brush::SIZE`), `Cursor::Brush`, `Samples`, `ticks`, `modes`.
- **A units bug that compiles.** `dab` (lines 478–486) puts vertices in grid-normalised units (`cell = 1 / cols`) but
  compares them with `s.at` and divides by `radius = b.size * s.pressure` in pixels (`Unit::Px`, line 442). D15
  never states `Sample.at`'s space. If samples are in layer pixels, a vertex's distance is roughly the sample's
  distance from the layer origin, so the brush acts only within 120 px of that corner, adding pixel-sized
  displacements to a normalised field. If samples are normalised, the 120-unit radius covers the layer and every
  vertex moves. Both compile. Needed: a typed space on `Sample` (`Point2<Space>`) and a lint for mixed spaces.
- **Forgetting `.samples(Samples::All)`** (line 495) compiles. Under `Latest`, `proposed()` returns the base each
  update (§2.3), so the stroke keeps only its last dab. This is the failure PC2's fixture warns of. Needed: `check`
  should refuse `tx.proposed` on a tool without `Samples::All`.
- Builder scope: `.for_effect`, `.cursor`, `.samples`, `.ticks` and `.modes` (lines 493–497) follow `.tool(..)`. It is
  unclear whether `.effect("warp", Warp).for_effect("warp")` also compiles and attaches to the wrong entry. Needed:
  builder methods typed per entry kind.
- Line 497 `Mods::ALT` may never arrive in PC (section 2.2, I3). Needed: `offers` should print "modifier taken by host
  here".
- Field sizing hard-codes `65` with `cols: 64` (line 475), so changing one without the other compiles and indexes out
  of step. Line 461 refuses with no layer, but the message does not say which effect to add.

Diagnostics an author needs: the space of every point at compile time; a host-taken modifier in `offers`; `check`
refusing raw RGBA in marks (D15 only warns); a missing `default` on a handle parameter; a tool's undo-step count
per gesture in `craft-ext test`; and a `plugin.gesture` replay fixture.

## 7. Scaling, themes, right to left, long strings, high contrast, reduced motion

- **Scaling.** D15 specifies 100–200 %, at least 8 lp hit slop and under 1 px mapping error. Mark sizes in document
  space are left to the plugin. A plugin could break it with document-space marks that shrink to nothing when zoomed
  out, or a HUD with no minimum size.
- **Themes.** Tokens in light, dark and high contrast, with zero guest calls on a switch; the plugin uses `Ink::*`.
  It could break this with raw RGBA (only a warning) or keep/drop marks told apart by colour alone (AGENTS 21).
- **High contrast.** Tokens only. A preview whose meaning is carried only in hue still passes.
- **Right to left.** Mirrored chrome, numbers and units; the plugin supplies `locales/*.toml`. It could break this by
  building text by concatenation inside marks. Arrow semantics need a rule: CL nudges are not mirrored (`tool.rs:97`).
- **Long translated strings: not specified.** Labels, `.modes` labels and HUD text are the plugin's. Risks: options-bar
  overflow, and a visible label truncated while its AccessKit name must start with it.
- **Reduced motion: not specified.** `marks.live()` redraws and timers of 100 ms or more are allowed, so a mark
  toggled every 100 ms flashes at 5 Hz, above three flashes per second [A].
- **Contrast of marks: not stated.** Hairline marks can fall below 3:1 on bright footage, and there is no host halo
  rule.

Smallest additions to D15: a host rule for minimum on-screen mark size; truncation with a full name in AccessKit; a
reduced-motion setting that freezes `live` marks and caps blinking at 2 Hz; a two-tone halo for every host-drawn
mark; and `check` refusing raw RGBA.

## 8. Verdicts

**C3-O1 · needed in a smaller form.** The objection is right that triggers cannot answer CL `CanvasTool` in the pass.
`press` returns `ToolAction`, and `takes`, `cursor`, `regions` and `claims` are asked before or during the same pass
(CL `tool.rs:883`–`960`). But the home candidate already has most of a declaration tier: host-dragged `handle = …`
parameters and symbolic `Pt::param`/`Len::param` marks need no call (sdk §5.1.8), and `.cursor`, `.snap`,
`.samples` and `.strokes` are already data (sdk §5.13). What is truly missing is a small set of in-pass answers:
**buttons taken, a claim rule, a cursor role, hit regions from the last accepted marks, and the keys the tool
claims**. That last one is not in D15, which drops keys and so hands arrow keys to PC's Move nudge.

D15's additions (`Quad`, `Mesh`, `Points`, `.modes`, P-ACC, per-entry lanes) are useful, but the objection does not
require them. Each needs its own test. The deciding interaction is a **press on the canvas while the guest is
stalled**. The smallest test: stop the runner, then press, drag and release a plugin tool in FC's `ToolHost`. The
press must be claimed in the same pass, cursor and trail must move every frame, and `Esc` must cancel with zero
history. Then bind a point handle and drag it with the runner stopped: it must move every frame with 0 guest calls.

Per section of D15: verdict, then the smallest deciding test.
- §0 Answer · **revise** · recount concepts (17 and 24, not 10 and 13) and state the T0 subset C3-O1 needs.
- §1 What exists · **accept** · fix M1 to M4.
- §2.1 Four tiers · **accept in smaller form** · the stalled-runner press test above.
- §2.2 Handles · **revise** · by keyboard alone, nudge corner 3 of a `Quad` and add and delete a `Points` item, one undo
  each. Restore `gradient(space)` from sdk §4.1, which the enum drops.
- §2.3 `Canvas` · **revise** · in PC with a plugin tool, an arrow key leaves the layer unmoved, Alt reaches `.modes`,
  and `Sample.at` carries a typed space.
- §2.4 `View` · **accept** · a panel key lands real focus in the body (PC's `focus_panel_body`, in all three).
- §2.5 Choices · **revise** · by keyboard alone, move among three choices, compare and Adopt, with a live-region
  announcement and one undo step.
- §2.6 Late replies · **revise** · a 3 s stroke with a 25 ms guest under `Samples::All` commits exactly once.
- §2.7 Undo · **accept** · trace PC gesture folding (left open by D15).
- §3 Seven interfaces · **revise** · a keyboard route and an automation command per interface (sections 2 and 5).
- §4 Accessibility · **revise** · EC Effect Controls rows pass EC's accessibility audit; dialogs carry a dialog role;
  long strings and reduced motion are specified.
- §5 Unavailable · **accept** · add multi-touch, native-tool input filters and guest-computed snap ghosts to the list.
- §6 Ergonomics · **revise** · fix the units in `dab`; give `centre` a `default`; `check` refuses `proposed` without
  `Samples::All`.
- §7 Patch points · **accept** · add AccessKit names for EC rows and PC's `Preflight::key` exemption.
- §8 Review · **accept** · the C3-O1 verdict above.
- §9 Gaps · **revise** · add the keyboard gaps (section 2.3 here, items 1–5), the gesture command (section 5), the
  P-ACC merge rule (section 3) and reduced motion (section 7).
- §10 Sources · **not checked** · this machine has no web access.

## 9. Not checked

PC gesture folding in `ops` History; whether EC's and FC's options bars are in the Tab order for a tool's
parameters; egui 0.37's exact `Sense` focus flags (marked [I]); how CL's `Canvas` exposes AccessKit on FC and PC;
ui.md, which D15 relies on and which was not in my inputs; every public source in D15 §10.
