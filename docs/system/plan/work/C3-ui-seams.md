# C3 · Host seams under C1's smallest UI contract

Worker C3, 13 December 2026. Design research only. No code was built, no app was launched and no test was run.
Only this file was written. Scratch copies of pinned sources are in `~/.cache/c3-1213/`.

Question: do the host seams that C1 left untraced (C1 §9) support C1's smallest UI contract, or do they break it?
The contract under test is `View::ui(&mut self, ui, cx)` registered with `Plugin::panel(id, make)`. Edits go
through `Doc::edit(act, label, build)`, which consumes a single-use `Act` bound to document revision and identity.
The saved place and the missing-plugin placeholder live in layer 1. No plugin pixels are drawn while a consent
sheet is open. P1 owns egui layer order and `Act` against undo-redo in the four hosts. Those are not repeated
here, except where DesignCraft's undo path is the missing input to P1's X32 work.

## Evidence tags and pins

| Tag | Meaning |
|---|---|
| `source` | Read with `git --no-lazy-fetch show <rev>:<path>` at the pin, cited as path:line@rev |
| `hypothesis` | Inference or proposal. Not run |

| Short | Repo and pin | Notes |
|---|---|---|
| DC | `plugins-designcraft@3352c3c78dcb` | egui `6efc317490d9` |
| WC | `wordcraft@286aa1442625` | craft-libs `823197fcff9e`, egui `c4550042e06a` |
| FC | `plugins-filmcraft@05825bc05f5a` | egui `c4550042e06a` |
| CL | craft-libs `823197fcff9e`, read from `plugins-craft-libs` | WC's pinned runtime (`ui-contract/src/runtime`) |
| EG | egui `text_edit/builder.rs`, blob `2084f91cb459` | Identical blob at `6efc317490d9` and `c4550042e06a`; read from `~/.cargo/git/db/egui-057e9a0485eda407` because the workspace egui clone lacks it offline |

App paths are under `crates/`. CL paths are under `crates/ui-contract/src/`.

## 0. Verdict

| Q | Seam | Breaks C1? | One-line reason |
|---|---|---|---|
| 1 | DC undo and revision | **No** | Undo and redo take a fresh process-global revision. Every path that puts an older value back also puts back the same document `Arc`. The only document writes without a bump are link metadata, by design |
| 2 | WC and DC keys, focus, IME | **Yes, two promises as written** | (a) An egui `TextEdit` writes preedit into the bound string (EG), so P9 "preedit stays in the host" fails if a plugin `text_field` binds guest memory, which is the case in DC. (b) In WC, host undo during composition in a just-committed plugin field runs the document undo and leaves the field composing. The later commit carries a fresh `Act` that the gate admits |
| 3 | FC Program monitor overlay | **No** | A clean passive band exists between the picture and the app's annotations. Hit-testing stays safe if the overlay registers no egui widget. The view transform needs one capture |

The contract's shape survives. Two rules need to change, and both get simpler. The hard counterexample does not
break the `Act` gate. It goes around it, because the stale part is the IME composition, not the action.

## 1. The stronger alternative first

**Rule K (keys): the guest never receives a key, text or IME event and never owns a chord. Every widget in a
plugin panel is the host's own framework component, with the routing the app already gives its own widgets.**

C1's API already sends no raw keys: it has no `canvas`, no `key` callback and no `request_focus`. So only one
plugin-specific input surface is left: `text_field(&mut String)`. Rule K turns the hard counterexample into an
existing app property, namely what the app does with Mod+Z in its own focused field during composition. It then
needs one fix in craft-libs (§3 rows W4 and W5), not a plugin routing layer. That is stronger than per-plugin
routing rules such as "plugin panels never take focus for host shortcuts". That rule would break keyboard
completeness (P9, ui.md A13) and would still leave the IME question open for text fields.

**Stronger still for layer 1: defer `text_field`.** The C1 journey (J1–J17, Levels readout) never types text. It
uses labels, `each`, a button and `params`. Without `text_field`, no plugin panel holds an IME composition, and
the whole §3 class is gone. `params` rows are the app's own rows, bound to host-owned values, so the app's
behaviour covers them. Add `text_field` back once the §3 test passes in every host. `hypothesis`

Recommendation: adopt Rule K and defer `text_field`. Keep the §3 test as the entry gate for adding it back.

## 2. Question 1: DesignCraft undo path and the revision counter

C1 §4.1 assumed DC undo calls `bump_revision`, and the trace confirms it. The counter is process-global, so two
documents never share a value. That differs from WC, where a new document starts at `rev: 1` (C1 §4.1, hazard 2).

| # | Seam (file, symbol, line@3352c3c78dcb) | Today | Change C1 needs | Size | Risk |
|---|---|---|---|---|---|
| D1 | `engine/src/lib.rs` `NEXT_REVISION`, `next_revision` :166-170; `DocState::bump_revision` :288-290; fields `revision`, `uid`, `identity_epoch` :109,117-120 | Each bump takes a fresh value from one process-wide atomic. `identity_epoch` changes on Revert even when `uid` is kept | `Act` key = `(uid, identity_epoch, revision)`. `revision` alone is already unique per process | S | Low |
| D2 | `engine/src/cmd/edit.rs` `edit.undo` :276-298 (bump :292), `edit.redo` :300-321 (bump :316) | Undo and redo restore the history snapshot's **document** under a **new** revision. They never restore an earlier counter value. A→B→A by undo then redo gives three different revisions | None. C1's `stale_panel_act_after_undo_commits_nothing` and its undo-redo variant are satisfiable on DC | — | Low |
| D3 | `engine/src/lib.rs` `Session::edit` :1151-1182 (bump :1180); `Session::execute` :813-857 | Every command edit goes through `edit` and bumps. `execute` first ends a canvas IME composition (:840-847) and settles a selection gesture (:849-856), then runs inside `guarded` | Route each plugin `Doc::edit` through `execute` of one adapter command (for example `plugin.edit`). That gives the guard rollback, one undo step, the IME end and the gesture settle for free. Never write `st.doc` from the adapter | S | Medium if skipped |
| D4 | Paths that put an older value back: `engine/src/tooling.rs` `preview` :413-421 (resets to the start revision, then the command bumps), `cancel_interaction` :463-475, `cancel_interaction_of` :480-490; `cmd/object.rs` no-op Text Frame Options :3352-3357; `guard.rs` panic rollback `self.docs = docs` :256 | Each one restores the revision **together with the same document `Arc`** it had at that revision. Revision → document stays a function | None for the gate: an `Act` captured at R stays valid after a cancelled gesture, and the content is identical. Pin it with the §2 property test | S | Low |
| D5 | **Bypass:** `cmd/native_links.rs` `Session::poll_link_checks` :557-570 → `apply_one` → `current` :608-613 (`Arc::make_mut(&mut st.doc)`, no bump), called every frame from `ui-egui/src/app/frame.rs:49`; `cmd/links.rs` `remember_link_files` :730-760 (`Arc::make_mut`, no bump), called from `ui-egui/src/canvas/frames.rs:288` and `panels/properties/links.rs:63` | Asset link fingerprint, linked source and proxy change under an unchanged revision. This is deliberate: "Nothing found changes what a document shows" (native_links.rs:552-556) | `Act` gate: none needed. Projections: a layer-1 projection cache must not key asset and link facts on `revision` alone. Add a link-status topic or a metadata counter | M | Low for edits; medium for a links or proof plugin (O1 "Copy Proof"), which would show stale status |
| D6 | Selection is part of the revision: `cmd/edit.rs` `selection.set` :357, `selection.toggle` :378, `selection.key` :391, `edit.selectAll` :415, `edit.deselectAll` :421 | A selection click advances the revision | Layer 1 must define Stale as "document **or selection** changed since the tree was built", and every host must supply both. DC already does. EC, FC and WC were not checked here (P1) | S | Medium: without one definition, a plugin's tests pass in one host and fail in another |
| D7 | IME on the canvas is an interaction: each composition preview runs through D4 `preview` and bumps | An `Act` delivered while the canvas is composing is Stale. A plugin edit routed per D3 ends the composition first and keeps the marked text as typed | None beyond D3 | — | Low |

**Verdict Q1: does not break.** Undo never restores an earlier counter value. No user-visible edit in the traced
command paths bypasses the bump. The restore paths keep revision → document a function. The one bypass (D5) is
link metadata, written without a bump on purpose.

**Falsifiable headless test (fails today): `dc_equal_revision_means_same_document`.** It goes in
`engine/src/cmd/links/tests.rs`, next to the existing `remember_link_files` cases (:329-339).

```rust
let (mut s, checked, aid, file) = linked_fixture();
let (rev, doc) = (s.doc().unwrap().revision, Arc::clone(&s.doc().unwrap().doc));
assert_eq!(remember_link_files(&mut s, &checked, &[(aid, file)]), 1);
let st = s.doc().unwrap();
assert!(Arc::ptr_eq(&st.doc, &doc) || st.revision != rev, "same revision, different document");
```

The property form runs random sequences over {edit command, `edit.undo`, `edit.redo`, `selection.set`,
begin/preview/cancel interaction, no-op `object.textFrameOptions`, seeded `poll_link_checks`,
`remember_link_files`}. It keeps every document `Arc` alive so addresses are never reused, and asserts that an
equal revision means a pointer-equal document. Today it fails at D5 and holds at D2 and D4. If the owner keeps D5
as designed, change the assert to compare documents with asset link metadata masked. The test then guards every
future bypass. `hypothesis`: the fixture helper `linked_fixture` does not exist and is built from the setup at
links/tests.rs:320-334.

## 3. Question 2: keyboard focus, shortcuts and IME (WordCraft and DesignCraft)

### 3.1 DesignCraft

| # | Seam (line@3352c3c78dcb) | Today | Change C1 needs | Size | Risk |
|---|---|---|---|---|---|
| K1 | `ui-egui/src/menus/keys.rs` `shortcuts` :37-46. It runs once in pass 0 before any panel lays out (`ui-egui/src/app.rs:296-300`) | All or nothing. A focused egui `TextEdit` (`ctx.text_edit_focused()`), a dialog, Quick Apply, canvas composition, a context menu or the menu search (`keys_taken` :91-97) takes **every** host shortcut, including Save, Delete and tool keys. A focused non-text widget takes none, so Delete with a plugin **button** focused deletes the document selection. `craft_keymap::Active { panel: None }` (:121): no panel-scoped shortcuts | Under Rule K a plugin field behaves like DC's own fields: accept K1 as it is. Do not invent plugin-only routing | — | Low |
| K2 | `ui-egui/src/menus/invoke.rs` `activate_native` :172-200, `TEXT_FIELD_COMMANDS` :213, `forward_to_text_edit` :216-232 | On macOS the native menu takes ⌘Z, ⌘⇧Z, ⌘A, ⌘C, ⌘X and ⌘V before the window. With a text field focused, they are sent back to the field as synthetic key events. Document undo never runs from the keyboard while a DC `TextEdit` is focused | None (consistent with K1) | — | Low |
| K3 | `ui-egui/src/canvas/ime.rs` `ime_canvas_pass` :383-396, `ime_observe` :399-420; `canvas.rs` `take_key_focus` :250-266 | The canvas owns the IME only when no text field is focused and no modal is open. Its marked text is an engine interaction (Q1 D7). The canvas takes key focus at the end of the pass only when nothing else holds it | None | — | Low |
| K4 | **EG** `TextEdit` IME arms :1516-1570 (Preedit inserts into the bound buffer at :1545), undo arm :1442-1456 (⌘Z replaces the whole text from the undoer, with no composition check) | DC's text fields are egui `TextEdit`s. If the host binds `text_field(&mut String)` to one over guest memory, **preedit text reaches the guest**. ⌘Z during composition also rewrites the text under a live composition. The next Preedit then clears a stale range (`clear_preedit_text` :1493) | The plugin `text_field` is CL's framework text part (`contract/text.rs`, which keeps `preedit` apart from `draft`, :570-588), bound to a **host-owned draft**. The guest sees committed text only (ui.md:536-537). DC already links `craft_ui` (keys.rs:74) | M | **High**: breaks P9 and ui.md A13 |

### 3.2 WordCraft (and the craft runtime it pins)

| # | Seam | Today | Change C1 needs | Size | Risk |
|---|---|---|---|---|---|
| W1 | CL `runtime/keys/input.rs` `Strip::use_of` :381-438; `edits` closure :796; `egui_edits` :818 | One router. For a chord, the order is: a claim; else an edit command listed in the focused stop's `KeyUse.edits` (`PressUse::Edit`, the field's own edit); else egui; else Tab, Pane, Escape, menu bar or keymap. A focused plugin **field** takes only its edit set, so Save still reaches the host. A focused plugin **button** takes no chord | None. Keep plugin nodes out of `stage_claims` (no plugin chord claims, Rule K) | — | Low |
| W2 | WC `ui-egui/src/app/command_board.rs` `run_fired` :400-461; `edit.undo` and `edit.redo` take back running gestures first (:425-429); WC's native menu holds About and Quit only (`apps/wordcraft/src/native_menu.rs:12-28`) | Host shortcuts reach the app through one path: the runtime's `Fired` list. There is no second macOS menu path as in DC (K2) | None | — | Low |
| W3 | CL `runtime/ime.rs` `Engine.owner` and `next` :23-31; `input_hook` :353-405, with the keys guarded during composition at :383-387 | The IME owner is the focused text stop. It follows focus, so a page composition and a focused plugin panel cannot coexist: losing focus interrupts the old owner. During composition only Enter, Escape, Backspace, Delete and Space are held back. **Mod+Z passes to the key stage** | None here. See W4 and W5 | — | — |
| W4 | CL `contract/text.rs`: after Enter the field's history is cleared, "so Undo and Redo … go on to the app's commands" (:1092-1100) | In a plugin field that was just committed, Mod+Z during a **new** composition is not the field's own edit (W1). It fires the document `edit.undo`. WC clears IME state after a replacement (`ui-egui/src/app/commands.rs` `interrupt_ime_after_replacement` :208-237), but only for the **page** canvas preedit. The plugin field keeps composing | A fired command that is not the focused field's own edit ends that field's composition first (drop the preedit, `request_interrupt` :627). This is the same rule DC's engine applies to the canvas (lib.rs:840-847), lifted into CL `commands/board.rs` before dispatch. It also closes the PLAN note at board.rs:2388 | S–M (CL) | Medium |
| W5 | CL `contract/text.rs` resync :1077-1080, which calls `adapter::clear_history` and not `end_composition` (:673-685) | When the undone value comes back through the panel rebuild, the field resyncs its text and history **but keeps the preedit**. The composition goes on over text that undo replaced | The resync branch calls `end_composition`. One line in CL | S (CL) | Medium |
| W6 | Pane cycling: CL `commands/library.rs:165-178` (`NextPane` → `WindowShortcut::Pane`), input.rs:429-430. WC notes F6 is taken by the runtime ahead of its own recorder (`ui-egui/src/dialogs/customize_keyboard.rs:458`) | F6 belongs to the runtime. How WC registers task panes into the pane order was **not traced** | A plugin task pane registers as a runtime pane, like WC's own panes (`panes.rs:113` key, from C1) | S | Low |

### 3.3 The hard counterexample, step by step

*A plugin panel has keyboard focus. During IME composition in WordCraft, the user presses the host undo shortcut.*

1. The composition cannot be on the page. Focus is in the plugin panel, so the CL engine moved IME ownership to
   the focused stop and interrupted the page's composition when focus left (W3). `source`
2. If the focused plugin widget is a button, nothing is composing. Mod+Z fires the document `edit.undo` (W1, W2).
   That is correct, and it shows a focused plugin panel does not swallow host undo. `source`
3. If the focused widget is a plugin `text_field` composing "にほ":
   - **With local history** (typing since focus): Mod+Z is the field's own edit (W1). The document does not
     change, and the guest gets no turn. How the CL adapter applies `Edit(Undo)` over a live preedit was **not
     traced**.
   - **Just committed** (history cleared, W4): Mod+Z fires the document undo, and the revision advances. The
     field is still composing (W4). The panel rebuild resyncs the value but keeps the preedit (W5). The user
     then commits "日本", and the field hands the guest undone value + "日本" with a fresh `Act` at the new
     revision. **The gate admits it.** The `Act` is fresh, and the stale part is the composition that started
     before the undo. `source` for each step; the end-to-end run is `hypothesis`.
4. The same press in DC with an egui `TextEdit` bound to guest memory: the guest has already seen "にほ" in its
   string (K4). ⌘Z then rolls the string back under the live composition. The document is untouched (K1, K2).
   `source` for EG and DC; whether macOS IMEs pass ⌘Z through during marked text is a platform `hypothesis`.

So C1's `Act` gate is sound, and the fix belongs in the host field: no composition outlives a document change
(W4, W5), and no preedit lives in guest-bound memory (K4). Deferring `text_field` (§1) removes all of step 3.

**Verdict Q2: breaks P9 as written for DC, and lets a stale composition commit in WC.** It does not break
`View`/`Plugin::panel`/`Act`. Needed: Rule K, a host-owned draft (K4), and two CL fixes (W4, W5). Or defer
`text_field`.

**Falsifiable headless test (fails today): `undo_chord_during_plugin_field_preedit`**, one parametrised test per
host. It uses `egui::Context::run` with synthetic `RawInput`, and a `ScriptedMount` with one `text_field` bound to
a guest-side `String` probe.

```rust
let mut app = host_with_plugin_text_field("ab");
commit_field(&mut app);
let rev = app.revision_key();
run_frame(&mut app, [Ime(Enabled), Ime(Preedit { text: "にほ".into(), active_range_chars: None })]);
assert_eq!(app.guest_string(), "ab");
assert_eq!(app.pending_turns(), 0);
run_frame(&mut app, [key(Z, Modifiers::COMMAND)]);
assert!(!app.field_composing() || app.revision_key() == rev);
run_frame(&mut app, [Ime(Commit("日本".into()))]);
assert!(app.revision_key() == rev || app.last_edit().is_none());
```

Today DC fails the first assert (EG :1545 puts "abにほ" in the bound string). WC fails the third, because the
document undo runs and the field keeps composing (W4, W5). Both are by source reading; the test was not run. The
helpers `host_with_plugin_text_field`, `commit_field`, `guest_string`, `field_composing` and `last_edit` are
proposals on C1's `ScriptedMount` harness (C1 §3).

## 4. Question 3: FilmCraft Program monitor overlay

All rows are at `ui-egui/src/panels/monitor.rs@05825bc05f5a` unless named otherwise.

| # | Seam | Today | Change C1 needs | Size | Risk |
|---|---|---|---|---|---|
| F1 | `show` :537; `picture_canvas` :183-446; canvas body closure `canvas.show_at(ui, area, \|ui, body\| …)` :290-405 | One immediate-mode closure per monitor, in this order: (a) interactive Guides :292-294; (b) Program-only controls for graphics, graphics session, masks and transform handles :295-300; (c) the tool pass, `tool_pass(&body.env)` → `ToolHost` :305-347; (d) content, `AppPaint` → `raster.show_at` :331-363; (e) passive annotations: playing badge :368-378, Safe Margins :380-382, centre grid :383-386, display-mode label :387-403 | **Overlay band:** a host `plugin_overlays(ui, body.rect, view, aspect)` between :363 and :368, after content and before the app's annotations. That matches ui.md:895-898 (content, then passive overlays, then app annotations) | M | Low |
| F2 | View transform: only `picture_rect` leaves the paint closure (:333-337). Frame pixels become document units by `x * pixel_aspect` (:207-210; guides do the same at :232-238) | No `CanvasView` is available outside `AppPaint` | Capture the `CanvasView` the way `picture_rect` is captured. Map overlay marks from frame pixels through the aspect, then `view`. Without this, anamorphic media puts marks in the wrong place | S | Medium |
| F3 | Mode flags: `reference`, `cinema` (:184), `armed` eyedropper (:264), `Which::Source` | Controls are drawn only for `Program && !reference && !cinema && !armed` (:295) | Gate overlays with the same expression. No overlay in Compare, Cinema or an armed eyedropper | S | Low |
| F4 | Hit-testing: presses reach controls registered at :292-300 and the tool via `tool_pass`. A press nothing took is a background press (`canvas_space` :301-304 → `deselect_on_monitor` :409-413) | A passive overlay drawn with a painter registers no egui widget, so it cannot take a press, a drag or hover. Annotations drawn with craft widgets (`Stack`/`Row`/`Badge` :368-378) **do** register widgets in the body after the controls | Overlays paint through `ui.painter()` only. The host hit-tests `marks.tooltip` regions **geometrically** (`ctx.pointer_hover_pos()` ∈ region) and registers no widget. No `marks.hud` widgets in layer-1 overlays | S | Medium: a widget-backed tooltip or HUD over a transform handle steals hover and the cursor, and a clickable one steals presses |
| F5 | External display: `ui-egui/src/panels/monitor_view.rs` `choose_display` :571 | The Program monitor can live in another viewport | The consent pixel ban (P12) must reach that viewport. P1 owns the rule; this is the FC seam for it | S | Medium |

**Verdict Q3: does not break.** C1's P8 "Program monitor band" now has a line (F1). Passivity holds by
construction if the overlay draws only through a painter and the host hit-tests tooltips without widgets (F4).

**Falsifiable headless test (fails today): `program_overlay_is_passive_and_aligned`.** It goes in FC
`ui-egui/tests/it/`, next to `shared_docking_ui.rs`.

```rust
let mut app = fc_test_app_with_clip(anamorphic(2.0));
set_program_zoom(&mut app, 2.0, pan(37.0, -12.0));
mount_overlay(&mut app, ScriptedOverlay::new().line_at_frame_x(100.0).tooltip(full_frame(), "probe"));
let drawn = run_frame(&mut app, []).overlay_line_screen_x();
assert!((drawn - app.program_view().to_screen_x(100.0 * 2.0)).abs() < 0.5);
let with = drag_transform_handle(&mut app, Corner::TopLeft, vec2(20.0, 0.0));
let without = { unmount_overlays(&mut app); drag_transform_handle(&mut app, Corner::TopLeft, vec2(20.0, 0.0)) };
assert_eq!(with, without);
assert_eq!(app.overlay_turns(), 1);
assert_eq!(app.overlay_pointer_events(), 0);
set_cinema(&mut app, true);
assert_eq!(run_frame(&mut app, []).overlay_shapes(), 0);
```

It fails today because `picture_canvas` has no overlay band (F1) and no `CanvasView` leaves the paint closure
(F2). `overlay_turns() == 1` is the first build; the drags cost none. All helpers are proposals. `hypothesis`

## 5. Changes to C1's contract

| C1 item | Change | From |
|---|---|---|
| §2 API | Defer `text_field` from the first view layer. Add it back when `undo_chord_during_plugin_field_preedit` passes in every host | §1, §3 |
| P9 | Replace it with Rule K: the guest receives no key, text or IME event and owns no chord. Host widgets in a plugin panel are the app's framework components, with the app's own routing. A text field binds a host draft and delivers commits only | K1, K4, W1 |
| P5 (DC column) | Key = `(uid, identity_epoch, revision)`. `Doc::edit` runs as one `Session::execute` command | D1, D3 |
| P5 (all hosts) | Define Stale as "document or selection changed since the tree", and give each host both counters | D6 |
| New, CL | A fired command that is not the focused field's own edit ends that field's composition first. Field resync ends the composition | W4, W5 |
| New, text commit | A Stale text commit keeps the draft in the field and shows an inline reason. The typing is never silently dropped | §3.3 |
| Layer-1 projections | Link and asset facts get their own topic, not `revision` | D5 |
| P8 (FC column) | Overlay band at monitor.rs:363-368. Capture `CanvasView`. Use the controls' mode gate. Painter only; tooltips hit-tested geometrically | F1–F4 |

## 6. Left undone at the stop

- How CL's text adapter applies `Edit(Undo)` while a preedit is live (§3.3, first case under step 3).
- How WC registers task panes for F6 (W6). Whether WC's selection changes advance `rev` (D6, which overlaps P1).
- Whether macOS and Windows IMEs pass Mod+Z to the app during marked text. This is platform behaviour, unverified.
- FC paint order inside the canvas body versus egui layers (P1), and EC's seams (out of scope).
- None of the three tests exists or was run. "Fails today" is by source reading at the pins.
