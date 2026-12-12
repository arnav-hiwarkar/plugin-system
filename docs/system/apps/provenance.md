# Source checks for the ten hosts first mapped from studies

12 December 2026 · [App plans](README.md) · [Adapter](../adapter.md) · [Persistence](../persistence.md)

**Nine hosts have local source evidence for panels, execution and save or undo.** All twelve cited revisions for
those hosts resolved in the read-only `work/main` checkouts. LoopCraft was absent. This check narrows the
"from study" qualifications in the app plans only for the symbols below. Other study claims remain unverified.

[Pass 13](../needs/checks/publishing-contract.md#pinned-source-checks) checks further paths at
the recorded DeckCraft, PdfCraft, MailCraft, NoteCraft and Craft Anything revisions and compares
them with DesignCraft. Its [later comparison](../needs/checks/publishing-contract.md#ui-and-revision-boundaries)
updates local HEAD observations for the selected files. Keep the original pins below.

## Revision ledger

The middle column gives the full commit behind each study pin. Where two snapshots appear, the source references
below apply to both. The final column records the local comparisons at the time of the earlier checks.
It says nothing about other files, remote branches or dependency resolution.

| Plan | Study commit | Comparison with local HEAD |
|---|---|---|
| [CADCraft](cadcraft.md) | `47d9d01f98f5899a59e757d0621e01e032b28f7e` | Cited files unchanged at `8273ef22d617` |
| CADCraft geometry | `3a0d1da22ca2d4239c56e21a1c2e00c5600004ed` | Cited files unchanged at `8273ef22d617` |
| [Craft Anything](craft-anything.md) | `46ed8278a5bfaaf09c818c95bcdfd01e856014b2` | Same commit |
| [DeckCraft](deckcraft.md) | `720c81d951b5e74f4c3d547334a27fc89d952405` | Same commit |
| [GridCraft](gridcraft.md) | `a13d6261ae6585032c7150415f3609950eda4cc7` | [Trial files](gridcraft.md#private-calculation-path) unchanged at `d5c81bc2b802`. Other comparisons refer to the earlier check |
| [LoopCraft](loopcraft.md) | `ecb7062f08eaf81a3342d738ec7a806f8eb5dfba` | No local checkout. Commit and symbols unverified |
| [MailCraft](mailcraft.md) domain | `81be7e70b928bf18e7c7abdc712f2f5f0eacc698` | Engine `session.rs` and `store.rs` changed by `4e80e1eed5c5`. Cited symbols still present |
| MailCraft UI | `14cad0f656b337fec30542f317d22f7d97bc59c1` | Cited files unchanged at `4e80e1eed5c5` |
| [NoteCraft](notecraft.md) | `ca0ba582abab56d5a94262c06da05a31db201fae` | UI `app.rs` changed at `d7bd78ba14b5`. See updated lines below |
| [PdfCraft](pdfcraft.md) | `4ba163843b92d8d4f1c0dfa72b231317faa18e98` | Same commit |
| [SolidCraft](solidcraft.md) | `3c7e5fd00a85fba7366b84151a10cc3ca752f3d4` | Cited files unchanged at `ab288fc87f47` |
| SolidCraft geometry | `0e0826f7b78c2dc3e3ce25debd6fba5a4c3e2eab` | Cited files unchanged at `ab288fc87f47` |
| [StencilCraft](stencilcraft.md) | `de655a65dd660892592082ffdfcb5bb07fab2b07` | Same commit |

## Pass 20 source comparison

At pass 20 all twelve study commits for nine hosts still resolved offline. In the
[source tables](#confirmed-source-locations), expand each abbreviated Rust path, remove duplicate
paths within each host and compare blob IDs with the recorded local commits below. Use both geometry commits for each
of CADCraft and SolidCraft, and split MailCraft by UI and engine. This gives **44 distinct host and
path pairs, 55 comparisons**. Verified local availability of each pinned blob with
`git --no-lazy-fetch cat-file -s <blob>`. Six comparisons differ across five files. Line numbers
in this table refer only to the indicated later commits.

| Host | Later commit | Changed files and locations to recheck |
|---|---|---|
| MailCraft | `5f54c234fceb` | `E/session.rs:5257,5290` undo and run, `E/store.rs:1773,3251` open and save |
| NoteCraft | `bb6dcaaf753e` | `U/app.rs:15594,20804–20805` organiser and proofing panels |
| SolidCraft | `2679e73561b0` | `E/lib.rs:6377,6533,6963` compute and acceptance differ in file identity from both pins |
| StencilCraft | `345972349afc` | `apps/stencilcraft/src/main.rs:1526,1560,1583,1601` retains the listed panel sites in a changed file |

The other local heads compared were CADCraft `8273ef22d617`, Craft Anything `46ed8278a5bf`,
DeckCraft `720c81d951b5`, GridCraft `b118cb30a6f1` and PdfCraft `11ba8d884c67`.
Two sibling checkouts advanced during the audit. A second comparison at SolidCraft
`37fb38693b92` gave the same six file identities as `2679e73561b0`. At PdfCraft
`17b486b0def5` one additional file differed. In `U/panels/side_panels.rs`, `PanelId`
remains at 36, `dock` moves to 631 and `native_windows(false)` to 682.
Use the first comparison for the totals above.

An unchanged file cannot establish unchanged dependencies. A changed blob alone cannot establish
a behavior change. Keep the original plan pins.

## Confirmed source locations

Paths start at the app repository root. In these tables `U/` expands to `crates/ui-egui/src/`, `E/` to
`crates/engine/src/` and `D/` to `crates/doc/src/`. Line numbers refer to the study commits.

### Panel and execution paths

| Host | Panel | Execution |
|---|---|---|
| CADCraft | `U/docking.rs:474` defines `LiveDock`. The panel body at 670 routes Properties at 683–685 to `U/palettes.rs:1005` `properties_section`. | `E/session/execute.rs:11,28` routes `Session::execute` to `execute_guarded`. The outer panic path restores the drawing and selection. |
| Craft Anything | `U/workbench.rs:108,902,914,1062` has the right panel, `RightTab::Inspector` dispatch, `inspector` and `bottom` console. | `E/lib.rs:374` defines `Engine::call_inner` with a tool ID, parameters, options and journal position. |
| DeckCraft | `U/panels.rs:60,113,149` defines `Pane` and the `PaneContent` implementation's `body`. | `E/lib.rs:668` defines `Session::execute`. `crates/render/src/slide.rs:58` defines `render_slide`. |
| GridCraft | `U/panes.rs:11,113,171` defines `show`, `watch` and `format_chart`. | `E/lib.rs:720` defines `Session::execute`. Formula dispatch is in `crates/calc/src/eval/call.rs:19` and `recalc_all` in `crates/calc/src/recalc.rs:331`. |
| MailCraft | `U/mail_view.rs:113,136` shows the message list. `U/calendar_view.rs:1142` creates the left calendar panel and `U/tasks_view.rs:57` the right task details panel. | `E/session.rs:5277,5422` defines `Session::run` and guards the command invocation with `catch_unwind`. |
| NoteCraft | `U/app.rs:15575` defines `organiser_panes`. Calls at 20768–20769 lead to `spelling_panel` and `thesaurus_panel` in `U/app/proofing.rs:308,503`. At `d7bd78ba14b5` the same `app.rs` locations are 15588 and 20781–20782. | `E/session.rs:289` defines `Session::run_with_origin`, which takes an invocation origin. |
| PdfCraft | `U/panels/side_panels.rs:36,628,679` defines `PanelId` and `dock` with native windows disabled. `U/panels/right.rs:27` defines `panel_body`. | `E/session/editing.rs:49,141` defines `run_checked_edit` and `Session::apply`. |
| SolidCraft | `U/panel_runtime/production.rs:24,568,711,1375` defines `Product`, `enable_production`, `drain_production_actions` and the panel `registry`. | `E/cmd/plugin.rs:271` has the existing `run` handler. In `E/lib.rs:6352,6508,6513`, `compute_commands` prepares work and `accept_commands` checks `is_current`. The separate `accept_computed` at 6938 takes a session. |
| StencilCraft | `apps/stencilcraft/src/main.rs:1526,1560,1583,1601` implements `DockPanels` for `WorkspaceContent`. Its `body` routes `WorkspacePanel::Contour` to `contour_panel`. | `E/lib.rs:961` defines `Engine::run`. `E/document.rs:676` defines the document command handler `run`. |

### Save and undo paths

| Host | Confirmed at the cited commits | What still blocks qualification |
|---|---|---|
| CADCraft | `E/session/execute.rs:106` defines `undo`. `D/format.rs:19,21` lists readable and writable drawing formats. `E/autosave.rs:438` invokes the writer with `autosave.dxf`. | Identify where opaque records survive each supported drawing writer and DXF recovery. Demonstrate old-reader protection before a placement write. |
| Craft Anything | `E/workspace.rs:490,1280` defines `Manifest` and a save path under a manifest lock. `crates/platform/src/fs.rs:153` defines single-path `write_atomic`. | Prove recovery and rollback across the entire file set. Exercise project undo independently from file publication and isolate tool authority. |
| DeckCraft | `E/lib.rs:813` edits cloned presentation and selection values. `crates/format/src/lib.rs:21,25,32,41,74,79,104` re-exports `VERSION`, separates and restores chart parts, and delegates package writing and manifest opening. | Verify the pinned shared format's reader gate, retained interchange parts and recovery. Compare slide, presenter and exported output. |
| GridCraft | `E/lib.rs:976,998,1074` defines `group_begin`, `group_end` and `group_rollback`. `E/cmd/file.rs:136,220` defines `save` and `save_bytes`. | Test cancelled edits, cached formula and unknown-record preservation, blocked spills and stale recalculation replies. |
| MailCraft | `E/session.rs:5244` defines `undo`. `E/store.rs:131,134,1773,3244` distinguishes `SPLIT_VERSION` from `INDEX_VERSION` and defines `open_with` and `save`. | Verify local draft records through both storage paths and recovery. Check no inherited send authority, including after undo or an account switch. |
| NoteCraft | `U/history.rs:76,155` defines `History` and `undo`. `crates/store/src/coordination.rs:19,40` defines `page_writer` and `Revision`. `crates/store/src/page.rs:1046` defines `save_body_checked`. | Test coordinated metadata, ink and body writes against an external sync edit. Keep the third version during conflict recovery. |
| PdfCraft | `E/session/editing.rs:455` defines `undo`. `E/session/save.rs:14,43,57` separates `save_bytes`, `save_full_bytes` and `check_save`. | Verify sidecar identity and recovery with signed inputs. Compare covered bytes before and after each allowed save. |
| SolidCraft | `E/lib.rs:1130` defines `ComputedCommands::coalesce_undo`. `D/plugin_data.rs:54,104` defines `Meta` and `Files`. `D/format.rs:277,646,647,663` computes `FORMAT`, peeks at the header and routes newer files to `D/newer_file.rs:70` `read`. | Exercise newer-file recovery and unsafe-write refusal. Verify stable topology, guarded adoption and removal of dual activation before cutover. |
| StencilCraft | `E/lib.rs:3837,3853` defines `undo` and `redo`. `D/recovery.rs:63` defines `Recovery::snapshot`. `D/lib.rs:11,13` re-exports the shared document model and format extension. | Inspect the pinned shared reader and writer. Verify contour identity through recovery and ensure a cancelled export never reaches the device queue. |

## LoopCraft remains study-only

The [LoopCraft plan](loopcraft.md) cites `U/plugin.rs` for the editor, `E/lib.rs:613` for `Session::execute`
and undo, `crates/audio/src/hosted.rs` for `Hosts::build`, and `crates/project/src/sanitise.rs:256` for
`Project::sanitise`. None was checked against the named commit. Verify the UI dependencies, undo behavior,
renderer fingerprints and handling of newer versions before relying on the proposed repair and install sequence.

## Scope of the check

For each available revision, the audit checked repository rules, the workspace licence declaration
(`MIT OR Apache-2.0`) and inheritance by the sampled crates. It used local Git objects with lazy fetching disabled.
To reproduce a location, use `git --no-lazy-fetch show <commit>:<path>` in the corresponding checkout.
Compare the same path at the intended implementation pin before changing an adapter.

This was a source inspection only. No app, build or plugin ran. The check does not certify offers, target parity,
command counts, save compatibility or the proposed adapter behavior. Those require the proofs in each app plan.
