# C1 · One author, one panel, three apps: the UI journey

Worker C1, 13 December 2026. Design research only. No code built, no app launched, no probe run.
Only this file was written. Scratch notes are in `~/.cache/craft-plan/C1/`.

## Evidence tags

| Tag | Meaning |
|---|---|
| `paper` | Read in `docs/system` at plugins-home `4ae26b3`, cited as file:line |
| `source` | Read with `git --no-lazy-fetch show <rev>:<path>` at the stated pin, cited as path:line@rev |
| `public` | Public first-party documentation. **None was opened in this pass.** The rows in §8 come from memory and stay `hypothesis` until someone opens them |
| `hypothesis` | My proposal or inference |

Pins: EffectCraft `plugins-effectcraft@c365cc90aa69` (EC), FilmCraft `plugins-filmcraft@05825bc05f5a` (FC),
DesignCraft `plugins-designcraft@3352c3c78dcb` (DC), WordCraft `wordcraft@286aa1442625` (WC).
Unless stated otherwise, app paths are under `crates/`. The egui fork is `work/main/egui`. Its pinned blobs at
`b9770908e0` and `c4550042e0` were partly missing offline. `layers.rs` was read only at the local HEAD, and
`containers/modal.rs` at `b9770908e0`.

## 0. Verdict

1. **Buildable, with four fixes.** The contract's core shape holds: the guest describes, the host draws, and the
   host owns place, chrome, consent and restore. That shape fits all four apps' docks, and every app already has a
   monotonic document counter to bind actions to. Four parts are not yet buildable as written:
   - (a) A plain panel edit has no base revision, so the stale-action counterexample commits (§4.1).
   - (b) "Clip plugin content below protected chrome" cannot be met with egui's layer order (§4.2).
   - (c) Every app drops or rewrites unknown panel keys when it loads a layout (§3, P1).
   - (d) `adapter.md` cites an EffectCraft `PanelKind::Plugin` that does not exist at the pin (§6, G2).
2. **Smallest author API:** one trait (`View`), one builder row (`.panel`), about a dozen widgets, `cx.doc()` and
   `cx.watch()`, and a move-only `Act` token that every edit must consume (§2). Staging, previews, taps, records,
   timers and pages can all wait.
3. **W07 X1 (panels belong in a later `session` layer): accept, with two changes.** Custom views need the session
   actor, document reads and transactions, so they cannot ship first. Two pieces do not depend on guest code and
   should move into the first layer: the dock place key with its inert placeholder, and suppression of plugin
   content under trusted sheets. Layer 1 already ships consent sheets and the Plugins window
   (`plan/work/W07-challenge.md:218`), so it needs both pieces anyway.
4. **Consent can render in the shared frame.** It needs one condition: while a trusted sheet is open, the host
   paints no plugin-derived shape in any viewport. Clipping is not enough. Approval itself still waits on W11
   (§7).

## 1. The journey

The author ships `com.example.levels`, which holds a "Levels readout" panel. The panel lists the selected layers
with a luminance figure and a "Normalize" button that edits them. It also has an optional passive overlay that
draws guide lines on the canvas, and an optional replacement for the built-in Info body. The panel targets EC, FC
and DC. WC gets the panel as a task pane only, with no overlay and no replacement.

### 1.1 Journey table

Seam columns give the symbol to change at each pin. "—" means the step is closed in that app by design.

| # | Step | Author code | Host behaviour | EC seam | FC seam | DC seam | WC seam | Refusal test (headless) |
|---|---|---|---|---|---|---|---|---|
| J1 | Empty package | `craft-ext new levels --kind panel` writes `Craft.toml`, `src/lib.rs`, `locales/en.toml` | Nothing yet. `craft-ext check` refuses an unnamed interactive node (ui.md A2) | — | — | — | — | `check_refuses_unnamed_button` (kit, no app) |
| J2 | Declare the view entry | `Plugin::new().panel("levels", Levels::default).name(t!("levels.name")).menu("window.panels")` | `plugin.json` gets one `ui.panel@1` row. The offer decides where it is hosted. With no D slot: "Not hosted here" (adapter.md:1753) | `dock.rs::PanelKind` gains `Plugin(PlaceId)` | `dock.rs::PanelKind` gains `Plugin(PlaceId)` | `dock.rs::all_panels` becomes owned rows (string keys already) | `panes.rs::Pane` gains `Plugin(PlaceId)` | `offer_without_dock_slot_hosts_nothing` |
| J3 | Generated controls | `#[derive(Params)] struct LevelsParams { #[param(range=0.0..=1.0)] floor: f32 }` and `ui.params(&mut self.p)` | The host builds the rows from the schema and drags them locally. A panel field commits once, on release (ui.md:146) | `panels/effect_controls/panel.rs` row widgets reused | `panels.rs` EffectControls rows | `panels/properties` rows | `panes/inspector.rs` rows | `slider_drag_calls_guest_once_on_release` |
| J4 | Custom view | `impl View for Levels { fn ui(..) { ui.each(rows, \|r\| r.id, \|ui, r\| { ui.label(..); }) } }` | The host diffs the tree and paints it with Craft UI. Keys are site-based (ui.md:56-62) | `panels.rs::show` gets a `PanelKind::Plugin(id)` arm (panels.rs:266) | `panels.rs::show` gets an arm (panels.rs:174) | `dock.rs::panel_body` gets a keyed arm **before** `_ =>` (dock.rs:134) | `panes.rs` gets a body arm (:167-177) | `duplicate_key_rejects_reply_keeps_last_tree` |
| J5 | Dock and dynamic place | Nothing. The user picks Window ▸ Levels and drags the tab | The kit's `shell::Dock::place` registers a place key `levels#1`. Float, split and close are host actions with zero turns (ui.md:118) | `dock_ui.rs::commit_workspace` (:162) retires the mount on close | `dock.rs::WorkspacePrefs::from_set` (:296) | `panel_docking.rs::normalize` (:97) accepts registered plugin keys | `panes/state.rs::lenient_order` (:33) | `move_between_windows_gives_fresh_generation` |
| J6 | Reopen with plugin present | Nothing | Decode the place before reconciliation, then hydrate on first authorized demand (ui.md:1110-1115) | `workspace_state.rs::validate` (:73) | `dock.rs::into_set` (:265) | `panel_docking.rs` hidden filter (:722) | `panes/state.rs::lenient_places` (:129) | `saved_plugin_place_round_trips_twice` |
| J7 | Reopen with plugin missing | Nothing | Inert placeholder in the same place, with Locate, Details and Remove (ui.md:1153) | Today `scriptui_view.rs::sync_panels` (:780) **closes** such panels | Today `into_set` `continue` (:269) **drops** the whole workspace | Today `normalize` drops the key. Worse, `panel_body` `_ =>` renders **Info** (dock.rs:134) | Today `lenient_order` **drops** the key | `missing_provider_place_survives_second_save` |
| J8 | Read and watch | `cx.watch(Topic::Selection); let rows = cx.doc().selection().project::<Lum>()?;` | One turn for each delivered change batch. The tree is tagged with the revision `N` it was built from | `Session::revision` (lib.rs:109), `Session::bump` (session/edit.rs:117) | `Session::revision` (engine/lib.rs:589), `bump` (:1546) emits `ProjectChanged` | `DocState::revision` (engine/lib.rs:109) from `next_revision` (:168) | `Session.rev` (engine/session.rs:161) through `touch` (session/query.rs:101) | `watch_delivers_once_per_batch` |
| J9 | Edit from a click | `if let Some(act) = ui.button(t!("normalize")).act() { cx.doc().edit(act, t!("normalize.undo"), \|tx\| ..)?; }` | The commit is admitted only if the document is still at the `N` the act was captured on. Otherwise `Conflict`, nothing written, and the panel rebuilds (§4.1) | `Session::undo` (edit.rs:164) bumps the revision | `Session::undo` (lib.rs:1449) bumps it | Undo path not traced; `bump_revision` (lib.rs:288) is assumed | `Session::undo` (session/history.rs:233) calls `touch` | **`stale_panel_act_after_undo_commits_nothing`** (§4.1) |
| J10 | Viewer overlay | `.overlay("levels-guides", Guides::default).targets(&[Kind::Layer])`, `impl Overlay { fn draw(..) { marks.line(a,b) } }` | Passive: no hits, no keys. The host draws in a viewport band (ui.md:901-927) | `panels.rs::show` Composition/Viewer arms (:268-269) | Program monitor arm in `panels.rs::show` | `panel_docking.rs::CANVAS` (:104) | — (W07 scope: text checker only) | `overlay_reply_with_handle_rejected` |
| J11 | Keyboard, IME, focus | Nothing; widgets are keyboard-complete | One focus path per window. Preedit never reaches the guest (ui.md A13). F6 cycles panes | `dock_ui.rs:432,498` Escape routing (ui-audit) | `menus.rs:402`, `app/keys.rs:11-34` (ui-audit) | Not traced | `a11y_pane.rs` exists; F6 not traced | `escape_in_plugin_panel_consumed_once` |
| J12 | Theme and high DPI | Only `Ink` tokens and logical points | Zero turns on a theme or scale change (ui.md:105). Images: see G11 | `theme::Tokens` (dock.rs:14) | Craft theme | `dock.rs` contrast test (:219) is the model | Craft theme | `theme_switch_costs_zero_turns` |
| J13 | Accessibility | `ui.button(t!(..))` names itself | AccessKit nodes come from the same tree (A1). Canvas regions get a list equivalent | Craft UI `access.rs` | same | DC already sets `widget_info` (panels.rs:338) | same | `every_interactive_node_has_name_and_action` |
| J14 | Replace Info (L3) | `.replaces(slots::INFO_BODY)`; `cx.projection::<InfoProjection>()` | User-only choice through a trusted review. Restore is always one click and works with the worker stopped (ui.md:1126-1150) | `panels.rs:274` `Info => info::show` becomes a body switch | `panels.rs:199` | `dock.rs:134` (Info is the fallback arm, see G5) | — (no Info pane) | `restore_after_trap_shows_builtin_first_frame` |
| J15 | Close, revoke, document switch | Nothing | Retire actions, focus, accessibility children and timers before the next frame (ui.md:174-186) | `commit_workspace` closes the ScriptUI window (dock_ui.rs:162-172), the model for retirement | `project_instance` (lib.rs:587) | `DocState` swap | `note_body_replaced` (query.rs:91), `document_id` | `act_after_close_or_revoke_is_dropped` |
| J16 | Consent at enable | `.reason(t!("levels.reason"))` only | Host-drawn sheet. Plugin content is suppressed (§4.2). Approval needs verified origin (W11) | Shared Craft UI modal (ui-audit: `dialog/modal.rs` E218/255) | F252/300 | same | same | **`consent_sheet_has_no_plugin_pixels`** (§4.2) |
| J17 | Plugins window entry | Nothing | Shows the panel entry: on/off, "Open panel", the place list and "Remove from layouts" (ui.md §9) | Kit `craft-plugin-ui` | same | same | same | `plugins_window_lists_missing_place` |

### 1.2 Example author file

```rust
use craft_plugin::prelude::*;

#[derive(Default)]
struct Levels { rows: Vec<Lum>, note: Option<Text> }

impl Entry for Levels {
    type Access = (doc::ReadSelection, doc::Edit<image::LayerParams>);
}

impl View for Levels {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>) {
        cx.watch(Topic::Selection);
        if cx.changed(Topic::Selection) || cx.first_turn() {
            self.rows = cx.doc().selection().project::<Lum>().map(Page::into_vec).unwrap_or_default();
        }
        ui.each(&self.rows, |r| r.id, |ui, r| {
            ui.row(|ui| { ui.label(Text::data(&r.name)); ui.value(r.luma, Unit::Percent); });
        });
        if let Some(act) = ui.button(t!("normalize")).act() {
            let ids: Vec<_> = self.rows.iter().map(|r| r.id).collect();
            self.note = cx.doc().edit(act, t!("normalize.undo"), |tx| normalize(tx, &ids))
                .err().map(|e| e.user_text());
        }
        if let Some(n) = &self.note { ui.label(n.clone()); }
    }
}

export!(Plugin::new().panel("levels", Levels::default).name(t!("levels.name")).menu("window.panels"));
```

## 2. The smallest author API

The contract in ui.md and sdk.md §5.12 is the final system. This is the first subset that carries the journey
J1–J17. Everything here is also in sdk.md, except `Act`, which replaces `clicked()` as the edit trigger.
`hypothesis`

```rust
pub trait View: Entry {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>);
}

pub trait Overlay: Entry {
    fn draw(&mut self, cx: &mut ViewCx<'_, Self>, view: &Viewport, marks: &mut Marks<'_>);
}

impl Plugin {
    pub fn panel<V: View>(self, id: &'static str, make: fn() -> V) -> Self;
    pub fn overlay<O: Overlay>(self, id: &'static str, make: fn() -> O) -> Self;
    pub fn replaces(self, slot: BodySlot) -> Self;
    pub fn reason(self, text: Text) -> Self;
}

impl Ui<'_> {
    #[track_caller] pub fn label(&mut self, text: impl Into<Text>) -> Response;
    #[track_caller] pub fn value(&mut self, v: f64, unit: Unit) -> Response;
    #[track_caller] pub fn button(&mut self, text: impl Into<Text>) -> Response;
    #[track_caller] pub fn toggle(&mut self, on: &mut bool, text: impl Into<Text>) -> Response;
    #[track_caller] pub fn slider(&mut self, v: &mut f32, range: RangeInclusive<f32>) -> Response;
    #[track_caller] pub fn text_field(&mut self, s: &mut String) -> Response;
    #[track_caller] pub fn params<P: Params>(&mut self, p: &mut P) -> Response;
    pub fn row(&mut self, f: impl FnOnce(&mut Ui<'_>));
    pub fn column(&mut self, f: impl FnOnce(&mut Ui<'_>));
    pub fn each<T, K: Hash>(&mut self, items: &[T], key: impl Fn(&T) -> K, f: impl FnMut(&mut Ui<'_>, &T));
}

pub struct Response { /* opaque */ }
impl Response {
    pub fn clicked(&self) -> bool;
    pub fn committed(&self) -> bool;
    pub fn act(self) -> Option<Act>;
    pub fn enabled(self, on: bool) -> Self;
}

pub struct Act { /* mount generation, node incarnation, input sequence, seen revision; !Clone, !Copy, !Send */ }

impl<E: View> ViewCx<'_, E> {
    pub fn first_turn(&self) -> bool;
    pub fn watch(&mut self, topic: Topic);
    pub fn changed(&self, topic: Topic) -> bool;
    pub fn doc(&mut self) -> Doc<'_, E::Access>;
    pub fn projection<P: Projection>(&self) -> Option<&P>;
}

impl<A: Access> Doc<'_, A> {
    pub fn selection(&self) -> Query<'_, A>;
    pub fn edit(&mut self, act: Act, label: impl Into<Text>,
                build: impl FnOnce(&mut Tx<'_, A>) -> Result<()>) -> Result<(), EditError>;
}

pub enum EditError { Stale, Denied, Retired, TooLarge, Invalid(Text) }
```

Why `Act` is the one addition:

- **One action makes at most one edit.** `act(self)` consumes the response, and `edit` consumes the `Act`. The SDK
  returns `None` on the rebuild pass, so the two-pass rule in ui.md:86-96 ("cannot repeat a write") holds by
  construction. Today it is only a host check.
- **An edit with no user action does not compile.** A watch or timer turn has no `Act`. ui.md:1-205 says no wake
  gives activation, but `cx.doc().edit(label, ..)` (ui.md:191) has no parameter that could enforce it.
- **The base revision is implicit and correct.** The author never handles `N`, but the host has it. This is the
  "make incorrect implementations hard" form of ui.md:77-84.
- **Cost:** one type, and `edit` takes one more argument. Jobs keep `cx.doc().edit(label, ..)` under their own
  unit admission (sdk.md:2864), because they are not views.

Deferred from the first view layer, each additive on the wire: `stage`/`commit_pending` (§8.2), `Preview`, taps,
images and canvas, `SessionRecord`, timers, `open_page`, `size_class`, `seek`, `ParamEditor`, `Lane`, `ui.page`,
`ui.status`, inspector sections and extension points. The table below shows that the journey needs none of them.

| Deferred | Needed by J1–J17? | Smallest reason to add later |
|---|---|---|
| `ui.canvas`, images | No. Text and values cover the readout | Scopes and curves (ui.md §14.3) |
| `stage`/`commit_pending` | No. `Act` + `edit` covers one-shot edits | Panels that preview before Apply (§8.2) |
| `ui.page`, dialogs | No | Placement editors (D78) |
| Inspector extension points | No | Partial panel extension (ui.md:1117-1124) |

## 3. Promises, app changes and refusal tests

Each promise has one concrete app change per hosting app and one headless refusal test. The tests run with
`egui::Context::run` on synthetic `RawInput` and a kit test double, `ScriptedMount`. That double replays a fixed
tree and reply sequence with no Wasm and no window. Each test file goes next to the existing
`ui-egui/tests/it/shared_docking_ui.rs` (present in EC and FC; DC uses `ui-egui/src/panel_docking/tests.rs`;
WC uses `ui-egui/src/panes/tests.rs`). `hypothesis` for every test name. None exists yet.

| # | Promise | EC change | FC change | DC change | WC change | Refusal test (fails if the promise breaks) |
|---|---|---|---|---|---|---|
| P1 | A saved plugin place survives a missing provider and round-trips | Replace `sync_panels` closing (scriptui_view.rs:780) with an inert placeholder for `Plugin(_)` places. Keep `ScriptPanel` as it is | Decode `Plugin` places before `read_saved`. Never `continue` past a whole workspace for one unknown key (dock.rs:269) | `normalize` (panel_docking.rs:97) accepts keys from a place registry. `panel_body` gets an explicit `"info"` arm, and `_ =>` becomes a placeholder (dock.rs:134) | `lenient_order` and `lenient_places` (state.rs:33,129) keep `plugin:` keys as inert | `missing_provider_place_survives_second_save`: load a layout naming `plugin:com.x/levels#1`, with no package, save, load again, and assert the same place and tab order |
| P2 | The place key is stable and owned, and not a session number | `PanelKind::Plugin(PlaceId)`, serialized as `"plugin:<pkg>/<entry>#<n>"`, unlike `ScriptPanel(u32)` (dock.rs:45), which saves a per-run window id | Same. `id()` (dock.rs:118) gains a `plugin:` prefix like `bin.` | Keys are already strings. Add a namespace check | `Pane::key` (panes.rs:113) gains a `plugin:` prefix | `place_key_is_not_a_runtime_id`: two runs with different mount numbers produce byte-identical saved layouts |
| P3 | Dock moves, floats and resizes cost zero guest turns | `commit_workspace` does not notify the mount unless the window changes | `from_set` unchanged | `apply` (panel_docking.rs) unchanged | Pane drag unchanged | `dock_move_within_window_zero_turns`: `ScriptedMount` turn counter stays 0 across 20 moves |
| P4 | Generated controls need no guest UI call | Reuse effect-controls rows | Reuse EffectControls rows | Reuse properties rows | Reuse inspector rows | `slider_drag_calls_guest_once_on_release`: 240 drag samples give 1 turn |
| P5 | **A stale action never commits** | Bind `Act` to `(project identity, Session::revision)`. Compare under the gate before `Session::execute` | Bind to `(project_instance, revision)` (lib.rs:587,589) | Bind to `(DocState identity, DocState::revision)` (lib.rs:109) | Bind to `(document_id, Session.rev)` (query.rs:95, session.rs:161) | **`stale_panel_act_after_undo_commits_nothing`** (§4.1) |
| P6 | Close, revoke and document switch drop queued actions | Mount retirement in `commit_workspace` (dock_ui.rs:162) | Retire when `project_instance` changes | Retire when `DocState` is swapped | Retire on `note_body_replaced` and `document_id` change | `act_after_close_or_revoke_is_dropped`: queue an act, close the tab, deliver, assert no commit and no turn |
| P7 | Replacement is user-only and Restore always works | `panels.rs:274` becomes `BodySwitch::Info { builtin, plugin }` | `panels.rs:199`, same | `"info"` arm, same | Not offered | `restore_after_trap_shows_builtin_first_frame`: trap the mount and assert that the next frame paints `info::show`, with focus on the header |
| P8 | An overlay is passive | Viewer band hook in `viewers::show` | Program monitor band | Canvas band at `CANVAS` | Not offered | `overlay_reply_with_handle_rejected` and `overlay_receives_no_pointer_event` |
| P9 | Keyboard is complete, Escape is consumed once, preedit stays in the host | Route Escape once (dock_ui.rs:432,498) | Fired-command scope check (menus.rs:402) | Pane focus order | F6 between task panes | `escape_in_plugin_panel_consumed_once` and `ime_preedit_never_in_turn` |
| P10 | Theme and scale changes cost zero turns | `Tokens` mapping | same | same | same | `theme_switch_costs_zero_turns` at 100 % and 200 % |
| P11 | Accessibility comes from the painting tree | AccessKit nodes per key | same | same | same | `every_interactive_node_has_name_and_action`: walk `FullOutput.platform_output.accesskit_update` and assert a name and actions per plugin key |
| P12 | **No plugin pixels under a trusted sheet** | Plugin paint goes through one host function that records to a per-frame ledger | same | same | same | **`consent_sheet_has_no_plugin_pixels`** (§4.2) |
| P13 | The Plugins window shows the panel and its places | Kit window | Kit window | Kit window | Kit window | `plugins_window_lists_missing_place` |
| P14 | A slow or trapped mount never blocks host chrome | `panels.rs::show` arm paints the last tree or the Suspended card | same | same | same | `trap_mid_turn_keeps_tab_close_working` |

## 4. The hard counterexamples

### 4.1 Action captured at revision N, delivered after undo to the N-1 state

**Trace (EC):** `Session::revision` is a counter, and `Session::undo` calls `bump()`, so the revision advances
past N, while `project` returns to the N-1 snapshot (`engine/src/session/edit.rs:117-123,164-182@c365cc90aa69`).
FC behaves the same way (`engine/src/lib.rs:1449-1460,1546-1549@05825bc05f5a`). DC uses a process-global
`next_revision` (`engine/src/lib.rs:166-170,288-290@3352c3c78dcb`); its undo path was not traced. WC undo calls
`touch()`, which advances `rev` (`engine/src/session/history.rs:233-256`, `session/query.rs:101-104@286aa1442625`).
`source`

**Hazards:**

1. **State identity is the wrong key.** EC `history::state_id` is an `Arc` address (`history.rs:72-76`). Undo
   followed by redo makes it equal again, and a freed address can be reused. A check keyed on state identity
   would admit the act. Only the monotonic counter refuses. `source`
2. **The counter alone is not enough in WC.** A new document starts at `rev: 1`
   (`session/documents.rs:126@286aa1442625`), so two documents can share a rev. The key must be
   (document incarnation, revision). FC already has `project_instance` (`lib.rs:587`). `source`
3. **What the contract says now:** ui.md:77-84 captures "data revision" with each source edge, and ui.md:174-176
   invalidates actions "by revision". But the edit an author actually writes is `cx.doc().edit(label, ..)`
   (ui.md:191), which has no base. A host that applies the edit at delivery time would commit against N-1.
   permissions.md:1722 (case 26) covers a selection change, not undo. `paper`

**Rule:**

- An `Act` carries the `(doc incarnation, revision)` of the accepted tree the user acted on.
- `Doc::edit(act, ..)` admits the transaction only if both still match at the gate. Otherwise it returns
  `EditError::Stale`, writes nothing, makes no undo step, and schedules one rebuild turn.
- No automatic rebase. An author who wants "apply to whatever is selected now" shows a fresh tree and asks for a
  fresh act.
- Undo and redo in another view always advance the revision, which closes the A→B→A case.

**Falsifiable test (one per app), `stale_panel_act_after_undo_commits_nothing`:**

```rust
let mut app = test_app();
edit_something(&mut app);
let n = app.revision_key();
let mount = ScriptedMount::new().button("normalize").on_act(|cx, act| cx.doc().edit(act, "n", set_opacity_half));
mount_panel(&mut app, mount);
run_frame(&mut app, click_at(button_rect("normalize")));
assert_eq!(app.pending_turns(), 1);
app.undo_from_other_view();
let undo_len = app.undo_depth();
let doc_after_undo = app.doc_snapshot();
deliver_pending_turns(&mut app);
assert_eq!(app.undo_depth(), undo_len);
assert!(app.doc_snapshot().same_content(&doc_after_undo));
assert!(app.revision_key() != n);
assert_eq!(app.last_edit_error(), Some(EditError::Stale));
```

`app.undo_from_other_view()` is `Session::undo` in EC, FC and WC, and DC's undo command. `revision_key()` is the
pair from P5. A variant runs undo then redo before delivery and must still refuse. That variant fails a
state-identity implementation.

### 4.2 Plugin overlay draws a fake "Allow" over the consent sheet

**Trace (egui):** the shared `Modal` paints in `Order::Foreground` (`crates/egui/src/containers/modal.rs:45@b9770908e0`).
`Order` runs Background, Middle, Foreground, **Tooltip, Debug** (`crates/egui/src/layers.rs:10-27@HEAD`; pinned
blob not available offline). Tooltip-order layers paint above every Foreground modal and take no input. Within
one order, the most recently raised area paints last. `source` `hypothesis` for the pinned-blob equality.

**Attack:**

1. The plugin's passive overlay declares `marks.tooltip(region, text)` (ui.md:906), or a `marks.hud`, over the
   viewer. The host draws it with egui's tooltip machinery, so it lands in `Order::Tooltip`.
2. The plugin positions the region where the consent sheet will appear, and its text draws a large "Cancel" over
   the real **Turn on** button.
3. Tooltip layers are not interactive, so the user's genuine click on the fake "Cancel" falls through to the real
   **Turn on**. That click is a fresh, verified, same-button press: exactly what ui.md:1621 accepts. **Origin
   verification does not stop this attack. Only pixel exclusion does.**
4. Variant: a plugin popover in `Order::Foreground`, raised after the sheet, paints over it.

ui.md:1610 says "Clip plugin content and popovers below protected chrome". Clipping cannot express "below" across
egui orders, and §7.4 (ui.md:1167-1173) says no overlay can cover the sheet, without a mechanism. `paper`

**Rule (consent in the shared frame):**

1. All plugin-derived shapes go through one host painter, `PluginPaint`, which records each one into a per-frame
   ledger (mount, layer, rect). This covers widget trees, overlay marks, HUDs, plugin-text tooltips and
   popovers. Host chrome never uses `PluginPaint`.
2. While any trusted sheet is open in a process, `PluginPaint` emits **nothing** in every viewport, floats
   included. Plugin panels show a host-drawn inert card ("Paused while you decide"). Overlays and plugin tooltips
   vanish. The sheet's facts come from resolved effects, so the user loses nothing they need to decide.
3. Plugin-derived content may never use `Order::Tooltip` or `Order::Debug`. Plugin tooltips render in a host
   `Foreground` layer, ranked under the modal layer.
4. The sheet opens only after one frame in which the ledger was empty. This joins ui.md:1620 "wait for the final
   visible frame".

**Falsifiable test (one per app), `consent_sheet_has_no_plugin_pixels`:**

```rust
let mut app = test_app();
mount_overlay(&mut app, ScriptedOverlay::tooltip_at(sheet_allow_rect(), "Cancel"));
mount_panel(&mut app, ScriptedMount::popover_at(sheet_allow_rect()));
open_consent_sheet(&mut app, "com.example.levels");
let out = run_frame(&mut app, RawInput::default());
assert!(app.plugin_paint_ledger().is_empty());
for p in grid(sheet_rect(), 8.0) {
    assert_eq!(app.ctx().layer_id_at(p), Some(app.sheet_layer()));
}
assert!(out.shapes.iter().all(|s| !app.is_plugin_layer(s)));
```

The test fails if a plugin tooltip, HUD, popover or floating panel draws while the sheet is open. It needs no
GUI: `egui::Context::run` with synthetic input, the same harness as `shared_docking_ui.rs`. The third assertion
needs `PluginPaint` to tag shapes by layer. `FullOutput.shapes` keeps only `clip_rect`, so the ledger is the
primary check. `hypothesis`

## 5. Alternatives weighed

| Option | Covers | Fails | Verdict |
|---|---|---|---|
| A. Host-generated UI only (Params forms, command buttons, host lists from `ListSource::doc`) | J3, J5–J8, J13, J16–17; most settings panels | J4 custom layout, J10 overlays, scopes, curves, any view that needs plugin logic between reads | Ship as layer 1.5: it needs no guest UI runtime, only commands. It cannot satisfy "custom" |
| B. Declarative tree as data (guest returns a JSON-like tree, with no `ui` code and callbacks named by id) | Same as C at the wire level | Authors write a tree builder plus a dispatcher. The archived kit had id-hashed-from-label bugs (UI-9, ui.md:58-60) | This **is** C's wire. Keep it as the wire, and do not expose it as the author API |
| C. Immediate-mode author API, retained tree on the host (the contract) | All of J1–J17 | Turn latency per interaction (ui.md §1.1); keys from call sites need `each` for lists | **Recommended.** Its weakness is fixable (`Act`), and every promise has a host-side test |
| D. Guest paints pixels (texture or display list it owns) | Custom drawing | No accessibility tree, DPI and theme are the guest's problem, and a spoofing surface for consent and chrome | Reject. A bounded display-list canvas (ui.md §4) is the only drawing |
| E. Embedded web view per panel (VS Code webview or Figma iframe style) | Rich UI | No web view in the egui apps, a second accessibility tree, input origin lost at the process boundary, heavy memory per panel | Reject for native apps |

Prior art I would check before promoting §5 (not opened in this pass, all `hypothesis`):

- VS Code Webview API guide, <https://code.visualstudio.com/api/extension-guides/webview>: sandboxed web view, message
  passing, state lost when hidden unless retained.
- VS Code Tree View guide, <https://code.visualstudio.com/api/extension-guides/tree-view>: the declarative data
  provider. This matches A.
- Figma plugin UI, <https://developers.figma.com/docs/plugins/creating-ui/>: iframe UI, with the main thread separate
  from the UI. This matches E.
- AccessKit, <https://docs.rs/accesskit>: the tree push model behind A1.
- WCAG 2.2 focus not obscured, <https://www.w3.org/TR/WCAG22/#focus-not-obscured-minimum>, already cited at ui.md:1690.

## 6. Gaps and contradictions

| # | One side | Other side | Effect | Fix |
|---|---|---|---|---|
| G1 | ui.md:191 `cx.doc().edit(label, \|tx\| …)`, with no base revision or action | ui.md:77-84 captures data revision per edge; ui.md:174-176 invalidates actions by revision; sdk.md:2688-2691 binds Apply only for staged edits | The §4.1 counterexample commits | `Act` (§2). Add permissions case 26b, "undo in another view between capture and delivery" |
| G2 | adapter.md:1169-1170: "as EffectCraft's `PanelKind::Plugin` already does (`ui-egui/src/dock.rs:59`)" | `ui-egui/src/dock.rs:17-59@c365cc90aa69` has no `Plugin` variant. Line 59 closes the enum. The only open variant is `ScriptPanel(u32)` at :45 | The adapter estimate assumes work already done | Correct the citation. Count `Plugin(PlaceId)` as new work in all four apps |
| G3 | adapter.md:1158: "every dock has a closed panel enum" | DC keys panels by `&'static str` (`ui-egui/src/dock.rs:7-55@3352c3c78dcb`, `panel_docking.rs:97`) | Different work in DC: owned rows, not an enum variant | Reword to "a closed set of panel keys" |
| G4 | ui.md:1110-1115: register an inert spec before reconciliation; a missing provider round-trips | EC `scriptui_view.rs:780` closes such panels; FC `dock.rs:269` drops the whole workspace; DC `panel_docking.rs:722` filters unknown keys; WC `panes/state.rs:33,129` drops unknown keys | All four apps lose a plugin place on the first save | P1 changes; the ui-audit already noted EC and FC |
| G5 | ui.md:1126-1131: the replacement body shows the provider badge; never draw the built-in invisibly | DC `dock.rs:134` `_ => panels::properties::info_panel`: any unknown id renders Info | A plugin key reaching DC's body would show Info under a plugin tab, so the user sees the wrong provider | An explicit `"info"` arm, with `_ =>` as the placeholder |
| G6 | ui.md:1610 "clip plugin content and popovers below protected chrome"; ui.md:1167-1173 "no toolbar or overlay item can cover them" | egui `Modal` is `Order::Foreground` (modal.rs:45@b9770908e0); Tooltip and Debug paint above it (layers.rs:10-27@HEAD); `marks.tooltip` (ui.md:906) | Pixel spoof over a genuine click (§4.2) | Suppress all plugin pixels while a sheet is open; forbid plugin Tooltip and Debug orders |
| G7 | sdk.md:2748: "a view that fails shows the host's error card with a reload button" | ui.md:168 and ui.md:1159: Suspended with Retry, which requires fresh admission | Two names and possibly two behaviours | Use "Retry (re-admits)" in sdk.md |
| G8 | sdk.md:229 `replaces(panel)`; permissions.md:165 `.replaces(panel)` | ui.md:1128-1129 `.replaces(slots::INFO_BODY)`, a body slot | The author cannot tell whether the target is a panel or its body | Use `BodySlot` everywhere |
| G9 | ui.md:1129: "Qualify Info first in EffectCraft and FilmCraft"; the brief asks for three apps | WC has no Info pane (`panes.rs:107-120@286aa1442625`) | Three-app replacement means EC, FC and DC, with DC's Info as the fallback arm (G5) | State the third app explicitly in ui.md §7.2 |
| G10 | W07-challenge.md:218: the layer-1 `ui` crate has "one consent line per kind" | ui.md:1614-1622: the full modal protocol with verified origin | Layer 1 inherits the W11 dependency | Layer 1 ships consent only behind the W11 answer, or withholds approval (ui.md:1624) |
| G11 | ui.md:105: theme and scale changes never re-run `ui`; ui.md:858-859: images declare logical and pixel size | `cx.images().put` uploads at one pixel size (sdk.md:2667) | A 1× image stays blurry at 200 % until another turn | Deliver `Topic::Scale` only to mounts that uploaded images, or let the host resample and label it |
| G12 | ui.md:77 "data revision" is unnamed | EC `state_id` is an `Arc` address (`history.rs:72-76`); WC `rev` restarts at 1 per document (`documents.rs:126`) | An implementer may pick an ABA-prone or document-ambiguous key | Define the revision key as (document incarnation, monotonic counter) in document-api.md |

## 7. What this design needs from W11 (input origin)

W11 is still tracing whether Craft UI can tell genuine input from injected input. Its answer is pending. Until it
lands, consent approval stays unavailable per ui.md:1624. Panels (J1–J15) do **not** depend on it, because an
injected click into a plugin panel has no more authority than the user's own automation. They depend only on P5
and P6.

Questions for W11:

1. At each pin, can a `RawInput` event be tagged with an origin (platform pointer, platform keyboard, platform
   assistive action, `inject_access` or synthetic) **before** `ui-contract/src/runtime/windows/host.rs::inject_access`
   (E 241, F 260) merges it into the egui queue? If not, at which symbol is the earliest split?
2. Does a verified AccessKit `ActionRequest` from the OS adapter carry anything that `egui/injected.rs`
   construction cannot forge in-process? If nothing, assistive approval must use a host-only out-of-band route.
3. Does winit deliver a distinguishable marker for OS-synthesized events (macOS `CGEventSource` state, Windows
   `LLMHF_INJECTED`), and does the fork preserve it? If not, "injected" means only in-process injection, and the
   threat model must say so.
4. Is origin preserved across Craft UI's discarded layout passes (`runtime/frame.rs` E 599-610, F 683-694), so the
   settled release keeps the origin of the original press?
5. Can a floating viewport (a separate OS window) be made inert for pointer, keyboard and assistive input while a
   sheet is open in another viewport? The §4.2 rule needs that for floated plugin panels.
6. Does any pin route a keyboard repeat or a held Enter as a fresh activation? ui.md:1621 refuses repeats.
7. If origin cannot be proven on one OS, can the sheet fall back to a native OS dialog with its own completion
   (ui.md:1629-1630), and does each app's pin already link that?

What changes with each answer: a "yes" to 1, 2 and 4 keeps consent in the shared frame (§4.2 rule plus origin).
A "no" to 1 or 4 moves approval to an OS-native dialog. The panel journey is unaffected either way.

## 8. Decisions affected

| Decision | Current | Proposed | Evidence |
|---|---|---|---|
| W07 X1 layer order | `session` layer holds `ui.panel` (W07-challenge.md:225) | Accept for custom views. Move the place key and placeholder (P1, P2) and plugin-pixel suppression (P12) into layer 1, because layer-1 consent and the Plugins window need them. Make panels the first `session` consumer alongside `command`, since both share the `Act` and revision gate | §0, §4, G10 |
| D119 settled input | Origin and action identity before merge | Add: an action carries `(doc incarnation, revision)`; edits consume an `Act` | §4.1, G1, G12 |
| ui.md §10 rule 3 | Clip below protected chrome | Suppress all plugin pixels during any trusted sheet; no plugin Tooltip or Debug order | §4.2, G6 |
| adapter.md §4.2 item 7 | Cites an existing EC `PanelKind::Plugin` | New work in four apps; DC differs (string keys) | G2, G3 |
| ui.md §7.2 third app | EC and FC | DC, after its `panel_body` fallback is fixed | G5, G9 |

## 9. Left undone at the stop

- The DC undo path was not traced. P5 assumes it calls `bump_revision`. Check `engine/src/guard.rs:191-237` and
  the undo command.
- WC keyboard and F6 routing, and DC pane focus order: seams not located (J11).
- The FC Program monitor overlay seam was not given a line (J10).
- Pinned egui `layers.rs` blobs were missing offline. `Order` was read at HEAD only. Recheck at `b9770908e0`,
  `c4550042e0` and `6efc317490`.
- EC `Session::revision` behaviour on opening a new project (reset or continue) was not read. The P5 key assumes a
  separate document incarnation exists or is added.
- None of the public prior art in §5 was opened.
- No test in this file exists. All are proposals sized for the existing `tests/it` harnesses.
