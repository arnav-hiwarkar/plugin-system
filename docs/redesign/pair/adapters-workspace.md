# Adapters · MailCraft, NoteCraft and Craft Anything

Use the shared [panel, recovery and identity rules](panels.md) for all placements below.

Design note for [ui.md](../ui.md), [SDK.md](../SDK.md), [interaction.md](interaction.md) and [documents.md](documents.md). It covers what the earlier studies did not: which UI framework each host links today, what binding the shared plugin renderer needs, where panels may be added or replaced, how editors stay fast, and what stays trusted. Row IDs come from [mailcraft.tsv](../apps/mailcraft.tsv), [notecraft.tsv](../apps/notecraft.tsv) and [craft-anything.tsv](../apps/craft-anything.tsv).

**Verdict: ISSUES.** None of the three hosts can link the target `craft-ui` renderer at its current pins. Qualify equivalent behavior for each local patch on the renderer's actual dependency stack before switching. Headless contributions such as commands, checks, text providers and proposals do not depend on that and can go first.

Labels used below: **Confirmed** means read in source at the revision given. **Proposed** means a design in this note that nobody has built.

## Method and revisions

I read local Git objects only. There were no builds, app launches, agents or web fetches. Licences were checked by the earlier studies, and all three apps are `MIT OR Apache-2.0`.

| Source | Revision inspected | Note |
|---|---|---|
| UI framework | plugins-craft-libs `10b2df659eae8a3be83c52cd13114c821bfb8873` (2026-12-12) | `docs/craft-framework.md`, `docs/ui-docking.md`, `crates/craft/src/egui_fork.rs`, `crates/ui-panels/src/docking/{panels,spec}.rs`, `crates/behavior/src/dock/policy.rs` |
| MailCraft | `../main/mailcraft` HEAD `14cad0f656b337fec30542f317d22f7d97bc59c1` | The [study](../apps/mailcraft.md) pinned `81be7e70`. I rechecked every symbol cited here at the newer HEAD. |
| NoteCraft | `../main/notecraft` HEAD `ca0ba582abab56d5a94262c06da05a31db201fae` | Same revision as the [study](../apps/notecraft.md) |
| Craft Anything | `../main/craft-anything` HEAD `46ed8278a5bfaaf09c818c95bcdfd01e856014b2` | Same revision as the [study](../apps/craft-anything.md) |
| Kit | `plugins-craft-extensions` `7c9c70be` (workspace branch) | Holds only `ext-core` and `ext-store`. No renderer, runtime or Wasmtime pin exists here, so every kit piece below is proposed. |

**Doc drift (confirmed).** `craft-framework.md` §3.7 says the egui fork is pinned at `dcd4de1f`. At the same commit, the code pins `REV = "131f0f905fe8836407e92f2d7a3628133e2bcb6e"` (`crates/craft/src/egui_fork.rs:6`) and `WINIT_REV = "60d49bec0ab21a0f085dd0f89587771d42fdeda4"` (`:12`), matching root `Cargo.toml:340-352`. Trust the code. `craft::egui_fork::check_lockfile` is the gate each app should run.

## The binding every host needs

**Confirmed facts.**

| Host | egui and eframe in `Cargo.lock` | winit | craft-libs it links | Plugin runtime today |
|---|---|---|---|---|
| MailCraft | crates.io `0.37.0` | `UCSLabs/winit@1477b126` (`Cargo.toml:212`: KWin activation token #144, Wayland file drops #523, HTML and picture paste #1217) | **None**. Zero `storytold/craft-libs` entries in `Cargo.lock`. | None |
| NoteCraft | crates.io `0.37.0`, with `eframe` and `epaint` vendored (`Cargo.toml:100-103`: TalkBack under NativeActivity #673, right-to-left word order #857) | vendored `vendor/winit` (Wayland pinch #64, pen tablets #8). `accesskit_winit` is also vendored. | `craft-i18n@92d392c`, `craft-print@60ede99`, `craft-gpu@d01306b`. `crates/craft-update` is a copy from `1b34eba`. | None |
| Craft Anything | `storytold/egui@399fc6e`. `egui-wgpu` is vendored for WARP filtering (`Cargo.toml:153`). | `storytold/winit@3fd7ae6` | `craft-ui`, `craft-host` and format crates at `763a806`. `craft_ui` is used only for fonts (`crates/ui-egui/src/theme.rs:10`). | Wasmtime `49.0.7` component model behind `wasm-plugins` (`crates/engines/Cargo.toml:30,37`) |

So the hosts link three different egui builds, and none matches `131f0f9`. As `craft-framework.md` §3.7 notes, two egui revisions in one build produce incompatible `Ui` types. A host-linked renderer therefore has to be compiled against each host's own egui.

**Proposed binding.**

1. Split the renderer so that the stable layer carries no egui. A new `craft-plugin-surface` crate (Tier 0, no egui) holds the versioned snapshot and patch schema, the reducer, semantic actions, limits and the display-list validator. The optional kit integration [compiled against Craft UI](framework.md) maps the checked tree to host controls and canvases. Only general UI mechanisms belong in craft-libs. The guest sees the schema.
2. Each app gets a **versioned app binding**: `plugin_surface::Binding { schema: u16, app: AppId, services: &Host }`. It supplies host services through the existing `craft-host` convention (§3.5: services in, edits out). Edits come back to the app as `EditEvent::{Begin, Update, Commit, Cancel, Set}` and are applied to the app's own undo.
3. Qualify one renderer-bearing Craft stack per host, including matching framework fork revisions and `check_lockfile`. The 10b2df6 pins are a reference snapshot.

## MailCraft

**UI entry and model (confirmed).** `apps/mailcraft/src/main.rs:207` `impl eframe::App for App` (`logic` at `:211`, `ui` at `:277`) drives `MailApp` (`crates/ui-egui/src/lib.rs:1996`). The layout is fixed `egui::Panel`s, with no dock model: `nav.rs:71` module rail, `nav.rs:1211` folders, `mail_view.rs:136/153` message list, `calendar_view.rs:1142` `calendar_side`, `tasks_view.rs:57` `task_details`, `chrome.rs:358/473` title and status. The model is `Session` (`crates/engine/src/session.rs:1413`) with `history: Vec<Undo>` (`:1567`). `Session::run` wraps commands in `catch_unwind` (`:5422`). Commands are `CommandSpec` (`crates/engine/src/lib.rs:159`). Untrusted callers are already gated by `agent::classify` (`agent.rs:912`) and `agent::check` (`:2204`), with `NEEDS_IDS` (`:2156`) and `MAX_UNSUBSCRIBE_MAIL = 20` (`:2137`). The approval UI is `agent_gate.rs`, with `WAIT_MS = 50_000` (`:26`).

**Binding (blocked for surfaces).** The crate graph uses no craft-libs. Prove KWin activation, file drops and paste (#144, #523 and #1217) against the proposed fork before retiring patches. Test the resolved stack in `xtask`. Until then offer only toolkit-free features.

**Adapter wiring (proposed).**

- `crates/plugin` (new, L4.5, no egui) implements `MailHost`: projections (`MessageView`, `DraftView`, `EventView` from the study §4.3), proposals, and `SendCheckProvider`. Carry the authenticated entry principal separately from `agent::Class`, which identifies a requested permission. Use host-derived local reads and reviewed proposal types only. Apply the existing `agent::check` restrictions as an additional ceiling. No ambient command or agent rights.
- `crates/ui-egui/src/plugin_panes.rs` (new) renders guest surfaces through `craft_ui::patterns::dock::PaneArea` (`ui-docking.md`, "PaneArea"). That component is built for task panes beside a document and needs no `Workspace` migration. Its `PaneRequest`s are applied in order, and `PaneSpec::menu = true` keeps a host header menu on every pane.
- Text providers generalise `mailcraft_spell::HostChecker` (`crates/spell/src/lib.rs:47`). The existing `spelling.rs:119–136` check is synchronous. `spelling_rev` tracks settings and dictionaries. Send immutable projections to a worker. Validate account, compose identity, paragraph anchor, committed revision, settings, grant epoch and expected span before painting or accepting. Test two drafts containing identical paragraphs.

**Panels.**

- **Add:** a reading-side pane (MA001-MA010) and a compose-side pane (MA052, MA078) as `PaneArea` panes. Plugin commands go in a ribbon group through a host-owned dynamic companion to the static command table. There is a reader banner slot under the host's sender bar.
- **Replaceable (user-chosen):** only `calendar_side` and `task_details`. Their bodies are plain lists that the app can rebuild from `Session` at any time.
- **Never replaceable:** the message body renderer (`crates/html`, `reading/*`), the compose body (`compose/editor.rs`), send warnings (`reading/warnings.rs`, `send_warnings.rs`), `agent_gate`, `security.rs`, `smtp_permission.rs`, `secret_field.rs`, account setup, folder navigation and the title or status chrome.

**Editor fast path (proposed).** Typing never waits on a guest. On paragraph idle the host sends `(authorized text, full revision token)` and receives ranges. The host paints them with `spelling::paint_squiggle` (`:846`) in a separate plugin colour role. Nothing is sent while IME preedit is non-empty (`compose/editor.rs:866`). Accepting a suggestion produces one `RichBody` edit (`crates/model/src/rich/body.rs:76`) with `expect` text.

**Host changes.**

| Area | Change |
|---|---|
| Project | `Mailbox.plugin_data` sidecar scoped to the authenticated principal (study §4.4). Inert when the plugin is missing. |
| Commands | Compute effects from typed arguments and actual resolved targets. Keep mutation and snapshot metadata host-owned. |
| Events | `selection.changed`, `compose.opened`, `recipients.changed`, coalesced to the latest. |
| Render | Host draws everything. Guest display lists appear in panes only. |
| History | One `Undo` per accepted proposal, labelled with the plugin. Gesture previews are never in `history`. |
| Persistence | Separate [grant and provider identities](panels.md) in the local profile. |

**Hard creative case nobody covered: a time-blocking planner** (adjacent to MA028 and MA033). The user drags tasks onto a week grid that the plugin draws, and the plugin packs them around free/busy time. **Missing API:** a calendar view geometry token mapping time to pixels, so a guest overlay can sit on the built-in week view rather than replace it. Also missing: a staged `EventPatch::TentativeHold` batch that previews without entering `history` or the sync queue, and a recurrence-aware move proposal. Commit one local-only undoable proposal, outside all sync queues. Remote publication is a separate native workflow. Reject invitees, false read-only claims or an account switch before any prompt, send, sync or partial change.

**Acceptance proof.**

- **Positive:** a pane plugin with a `SelectedMessage` + `Headers` grant shows sender facts. Independently choose a task provider with an approved task projection for `task_details`.
- **Denial:** a synthetic click on the replacement chooser, the Restore row or the agent gate is dropped and logged. A guest request for `compose.send` gets `Verdict::Refuse`.
- **Timing:** measure keystroke-to-paint in the compose body with a looping text provider against the same draft with plugins off. Also measure send-check `didn't answer` latency against the 50 ms budget.
- **Recovery:** if the replacement body traps, `task_details` falls back to the built-in body with a banner. A new digest stays on the old digest until approval and rebind. **Start without plugins** restores every built-in.

## NoteCraft

**UI entry and model (confirmed).** `apps/notecraft/src/main.rs:26` `impl eframe::App for Shell` hosts `crates/ui-egui/src/app.rs`, which is 25,110 lines. Its fixed panels are `ribbon` (`:9043`), `tree` (`:15275`), `organisers` (`:15585`), `pages` (`:15632`), `accessibility` (`:14127`) and `status` (`:16993`), plus `spelling` and `thesaurus` (`app/proofing.rs:330,515`) and `recording`/`playback` (`app/recording.rs:435,486`). The page editor is `pageedit.rs` (`Caret` at `:82`) and the pen surface is `inkpad.rs`. `Pad::settle` (`:465`) is a general history boundary. `Pad::add_recognised(hand, shape, kind)` (`:484`) is the built-in shape recogniser. Commands come from `registry()` (`crates/engine/src/commands.rs:1600`) and `Session::run_with_origin` (`crates/engine/src/session.rs:289`). `InvocationOrigin::{LocalUi, Automation, Headless}` (`crates/engine/src/voice.rs:7`) is the existing origin tag. Writers use `writer` and `page_writer` (`crates/store/src/coordination.rs:14,19`), and page history is `History`/`Step` (`crates/ui-egui/src/history.rs:47,76`). `Stroke` (`crates/ink/src/lib.rs:168`) has no ID or capture time.

**Binding (blocked for surfaces).** Three craft-libs revisions are linked. The vendored winit, eframe, epaint and accesskit_winit carry the pen, pinch, TalkBack and right-to-left fixes. Qualify #8, #64, #673 and #857 behavior on the chosen egui and winit stack before unifying the UI pin. The pen patch (#8) gates live ink, so the fork move needs a pressure-pen regression proof before any plugin work depends on it.

**Adapter wiring (proposed).**

- `crates/plugin` (new, no egui) implements the study's `query`/`preview`/`commit` against `notecraft-store`. It adds `InvocationOrigin::Plugin(EntryPrincipal)`, so every guest call carries its origin through `run_with_origin`.
- `crates/ui-egui/src/app/plugins.rs` (new) hosts plugin panes through `PaneArea` on the right edge, beside `spelling` and `thesaurus`. Adopting `DockArea` across the 25k-line `app.rs` is out of scope.
- Offer original strokes only when native recognition declines. `add_recognised` already replaces the hand stroke and records undo.

**Panels.**

- **Add:** right-edge panes (NC006, NC024, NC080), page context commands and ribbon group entries.
- **Replaceable (user-chosen):** `organisers` and the `thesaurus` pane. Both are derived views.
- **Never replaceable:** the page editor body, the `inkpad` surface, `tree` and `pages` navigation (they are the recovery path to every page), `accessibility`, section protection prompts (`store/src/protect.rs`), recording consent and the backup or restore dialogs.

**Editor fast path (proposed).**

- Pen samples never reach a guest while drawing. Only on completion of a newly drawn raw stroke, never after a move or undo, the host offers the frozen stroke with a new `StrokeId` and an optional capture time to recognisers on a worker. The result is a host-painted ghost overlay.
- Accepting creates one `InkPatch` that replaces source strokes with a shape. Undo restores the source strokes.
- Text: the semantic layer computes ranges off the UI thread against the page revision. The host paints decorations, and a stale revision drops them.

**Host changes.**

| Area | Change |
|---|---|
| Project | Optional versioned stroke ID and timing in `ink.svg` metadata. Generated-region IDs. Plugin sidecar per notebook. |
| Commands | `CommandSpec` entries with declared effects. `InvocationOrigin::Plugin`. |
| Events | `PageCommitted`, `TreeCommitted`, `SelectionChanged`, coalesced. A plugin's own writes are suppressed. |
| Render | Overlay display lists in page coordinates through the host transform. Kept out of print and export. |
| History | A composite ink and text entry in `History`. Previews are never stepped. |
| Persistence | Multi-file journal (study §Commit). Local grants use the full principal and scope. |

**Hard creative case nobody covered: a live geometry tutor.** The user sketches a triangle, and the plugin snaps it, labels angles and keeps the labels attached when a vertex moves. **Missing API:** stable `StrokeId` plus a typed constraint record linking ink shapes to generated labels that survives `move_each` (`inkpad.rs:545`). Also missing: a host re-evaluation hook so a moved vertex invalidates and recomputes the labels as one proposal rather than as a guest-driven write.

**Acceptance proof.**

- **Positive:** draw, settle, accept a recognised shape, undo back to the original strokes, save and reopen.
- **Denial:** a recogniser asking for a different page's ink gets `Denied`. A synthetic event on the replacement chooser is dropped.
- **Timing:** pen-sample-to-paint latency and frame time while a recogniser runs on a 2,000-stroke page, against the same page with plugins off.
- **Recovery:** if a guest traps mid-overlay, the ghost is removed and the stroke stays as drawn. If a replaced `organisers` body faults, it falls back to the built-in. A crash between file publications runs journal recovery before plugins see the notebook.

## Craft Anything

**UI entry and model (confirmed).** `crates/ui-egui/src/lib.rs` implements `eframe::App`. `workbench.rs:96` lays out fixed panels: `wb-rail-icons`, `wb-rail`, `wb-right` (the inspector, `right` at `:890`) and `wb-console` (`bottom` at `:1062`). There is also `project.rs:1399` `project-side` and `chat.rs:143` `ask-side`. CA has no in-app source editor. Code shows read-only through `workbench.rs:651` `code_text`, and the only multiline inputs are `prompt_box.rs`, `schema_form.rs` and `menu.rs`.

Today's plugins are external MCP servers (`crates/engine/src/plugins.rs:47` `McpPlugin`) and an import-free Wasm component, `craft-anything:plugin@0.1.0` (`crates/engines/wit/plugin.wit`), with fuel and memory caps (`wasm_plugin.rs:123-148`). **Confirmed defect:** `PluginJudge` reports a check that could not run as passed (`crates/ai/src/rebuild/kinds/plugin_check.rs:61`, `CheckResult::new(.., true, ..)`). Its own test asserts that (`:149`).

**Binding gate.** Qualify the WARP filtering behavior in the selected fork before retiring the path patch in `Cargo.toml:145,154`. Even one path-based egui-wgpu fails the reference `crates/craft/src/egui_fork.rs:15–56` check. Port behavior and tests before retiring the Wasmtime 49 component runtime.

**Adapter wiring (proposed).**

- `crates/engine/src/kit_plugins.rs` (new) replaces `wasm_plugins.rs`. It publishes generation-numbered descriptors merged with the static `ToolSpec` registry at lookup.
- `PluginJudge` returns `Assessment::Unavailable` instead of passing, and it goes through `Engine::call`. Replace `plugin_check.rs:50–112` whole-directory collection with a bounded immutable selection of granted file identities. Do not include prompts, unrelated paths, metadata or stack. Require complete input and candidate digests. Missing, truncated or stale evidence cannot pass. Place canaries outside selection and change a file during evaluation.
- Surfaces: CA adopts `DockArea` for the workbench, because its four panels are already dock-shaped. The `wb-console`, `wb-right` and `project-side` bodies become legacy host-body panels. Fully framework-rendered bodies omit `host_body()`. Plugin panels are new [persistent surface keys](panels.md) with host-chosen dock permissions.

**Panels.**

- **Add:** inspector tabs for findings, SARIF, coverage and accessibility views (CA064, CA065, CA066-CA078), plus a console tab.
- **Replaceable (user-chosen):** the `wb-right` inspector body for one selected evidence kind, for example a JSON graph view (CA060).
- **Never replaceable:** `approvals.rs`, `settings_ui.rs` plugin and server consent, Clean room mode, `model_pick.rs`, `usage.rs`, the chat transcript and `prompt_box`. The prompt drives agents that can reach remote services after `46ed827` (R5.3). The evidence ledger rows (`evidence_ui.rs:204` `ledger_row`) are also never replaceable, because provenance must be host-drawn.

**Editor fast path (proposed).** The guest annotates the read-only code view with gutter findings anchored to `(FileId, Revision, ByteRange)`. Painting is host-side and needs no guest call per frame. A plugin may contribute slash commands as registry commands, but it never rewrites the prompt text.

**Host changes.**

| Area | Change |
|---|---|
| Project | Versioned plugin evidence records with digest provenance. They stay readable without the bundle. |
| Commands | One shared dispatch for desktop, CLI and inbound MCP. Owned descriptors replace leaked `'static` strings. |
| Events | `SelectionChanged`, `RevisionChanged`, `CheckRoundStarted`, per contribution. |
| Render | Display lists for graph and coverage views inside dock panels. |
| History | `ChangeSet` applied as one transaction. Undo is a new transaction. |
| Persistence | Project positions are inert. Provider preference lives only in the user's local workspace. |

**Hard creative case nobody covered: an architecture map editor.** The plugin draws a live module graph from evidence. The user drags a module into another package, and the plugin proposes the file moves and import rewrites. **Missing API:** `ChangeSet` has only `ReplaceText` and `CreateFile`. It needs `MoveFile { from: FileId, to: SafeRelativePath, rev }` with a host-computed reference rewrite preview. A graph display list also needs hit regions keyed to `FileId`, so a drop names files rather than coordinates.

**Acceptance proof.**

- **Positive:** port `examples/wasm-plugin-wordcount` and `wasm-plugin-readme-check` to a `.craftplugin`. They give the same results on desktop and CLI.
- **Denial:** a check that traps shows `Unavailable` and blocks a verified status. This test fails at HEAD. A guest cannot read files outside its selection.
- **Timing:** console and inspector frame time with an idle plugin tab shows zero guest calls. Measure a check round on a 5k-file project with plugins on and off.
- **Recovery:** a replaced inspector falls back on a fault. Reopening a project never re-runs or re-grants. Disable cancels jobs, and late results are dropped.

## Shared rules for replacement and trust (proposed)

- A host declares `ReplaceableBody { slot: SlotId, builtin: BuiltinBody }` on a pane or panel. Any slot not declared is not replaceable. A guest can only offer a body for a slot.
- Only the user enables a replacement, through **Use for this panel…** in the host-drawn pane header menu (`PaneSpec::menu`, or the dock's `panel_rows`). The guest cannot draw that menu or its Restore row.
- A replacement uses the [full local provider identity](panels.md). A new digest keeps running the previous one until the user approves the new one and rebinds.
- If a replacement faults, overruns its budget, is revoked or misses its schema, the host shows the built-in body with a reason row. **Restore built-in** is always available. Safe mode never restores replacements.
- Consent, Versions, Remove, the replacement chooser and each host's approval UI (`agent_gate`, CA `approvals`) are absent from `ui.inspect` and automation. Synthetic input aimed at them is dropped and logged. This follows decision 5 in [interaction.md](interaction.md).
- A canvas or editor slot uses `Permissions::PROTECTED` (`crates/behavior/src/dock/policy.rs:10`) and is never a `ReplaceableBody`.

## Negative tests (each must fail closed)

1. A guest returns a surface that names `agent_gate`, approvals or the chooser as a target. It is rejected, and that contribution is disabled.
2. A synthetic `Commit` arrives on the replacement chooser through MCP or the control server (`apps/mailcraft/src/control_server.rs`). It is dropped and logged, and the binding is unchanged.
3. A replacement for a slot the host never declared, such as the compose body or `inkpad`, is unavailable in this host. Keep valid siblings eligible and the package installed disabled.
4. A new digest arrives while a replacement is active. The old digest keeps rendering, the new one stays disabled, and there is no silent rebind.
5. A text provider answer arrives for `rev` N after the paragraph reached N+1. Nothing is painted and no edit is applied.
6. A recogniser answer arrives after the user undid the stroke. It is discarded with zero history.
7. CA `PluginJudge` gets a guest trap. The result is `Unavailable`, not passed. This test fails at `46ed827`.
8. A guest display list contains non-finite coordinates or exceeds its command count. It is rejected, replacements restore built-in content, and independent panes may retain only authorized inert content.
9. `check_lockfile` runs after the fork move and finds a second egui or winit source or a local path to egui-wgpu. The build fails.

## Limits

- The three hosts are blocked or have issues on egui and winit pins. Until they move, every surface claim here is design only.
- MailCraft was studied at `81be7e70` and rechecked at `14cad0f`. Rows were not re-traced.
- I did not run any web research this round. The external claims rest on the studies' already-cited sources.
- There are no timing numbers here. Each timing proof is a measurement still owed, against a plugins-off baseline.
- The kit checkout in this workspace has no renderer or runtime, so `craft-plugin-surface` and the `plugin_surface` binding are new proposals.
