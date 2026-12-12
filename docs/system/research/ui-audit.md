# Craft plugin UI audit and proposed contract

12 December 2026. Design input. Source inspection only. No builds, launches, timing samples or assistive technology runs.
Use one Rust author API and one checked UI protocol for Wasmtime and isolated helpers.
Generate ordinary parameter rows without executing UI code. Run custom views on change. Let Craft own interaction and paint.
Let a person choose an alternative panel body. Keep the frame, provider identity and recovery controls in the host.

## Reading the evidence

- Facts below refer to workspace snapshots in plugins-home/docs/redesign/BASELINES.md:1 and the per-app lock records below.
- L means plugins-craft-libs/crates at 10b2df659e. A crate path under L starts at that crate's src directory when the prefix says so.
- H means plugins-home/docs/redesign. K and E below name archived source. Every path and line uses one-based numbering.
- Sections marked proposal are original specifications and estimates. Their basis is cited by section. They make no claim of shipped functionality.
- “Unverified” means no positive evidence for that capability here. A lock record alone cannot establish a feature flag, runtime wiring or platform behavior.
- Preserve the current design's separate saved place, provider and live authority, plus private edits. H/pair/panels.md:29, H/pair/interaction.md:32.
- Tighten admission, virtual range exchange, keyed editing, display invalidation and action routing. H/ui.md:53, H/pair/framework.md:75, H/pair/drawing.md:118.
- The earlier design used retained replies, localization and a painter interface. Read it as history. plugins-home/docs/reference/designs/D-UI.md:255.

## What Craft UI actually supplies

The facade re-exports runtime, widgets, panels, canvas, patterns and shell. Cloud UI has separate egui code. L/ui/src/lib.rs:3–39.
The workspace also names behavior, theme, test kit and macros. plugins-craft-libs/Cargo.toml:76,251–263.
The reference patches egui, winit integration and graphics backends to 131f0f905f. plugins-craft-libs/Cargo.toml:344–348.
Pure drag, press, navigation, item layout and editing rules live in L/behavior/src/lib.rs:1–5. L/tablet/src/lib.rs:2–6 describes supplemental pen input.
InstallSpec configures the runtime. Its egui plugin filters input and brackets passes. L/ui-contract/src/runtime/install.rs:22 and L/ui-contract/src/runtime/egui/plugin.rs:14–41.
Component derives and story registration live in L/ui-macros/src/lib.rs:1–2. The appearance viewer is L/ui-gallery/src/lib.rs:1.
Reuse the child viewport driver and scenario harness in L/ui-test-kit/src/lib.rs:1–2 and L/ui-bench/src/lib.rs:1–5.
A component has measure, update, paint, paint_over, access and finish phases. L/ui-contract/src/contract/mod.rs:366–593.
Leaf, container and collection shapes differ. The host supplies typed bodies and items. L/ui-contract/src/contract/mod.rs:184–217,598,660,913–947.
AppCatalog, Fired, CommandState and CommandChain separate commands from invocation. L/ui-contract/src/runtime/commands/mod.rs:74,202,295,655.
Use a host dispatch table keyed by approved mount and command. A guest string must never directly select an app command.

### Resolved UI dependencies

Read each row as Craft UI git prefix, egui git prefix, AccessKit version, then the three lock record starts in that order.
All listed egui records report 0.37.0. Compare sources as well as versions. Revisions below are abbreviated only for reading.

| Checkout | craft-ui | egui | AccessKit | Lock evidence |
|---|---|---|---|---|
| plugins-effectcraft | 842aedc3b7 | b9770908e0 | 0.25.1 | plugins-effectcraft/Cargo.lock:1897, 3161, 6 |
| plugins-filmcraft | 51ae85bca9 | c4550042e0 | 0.25.2 | plugins-filmcraft/Cargo.lock:2515, 3455, 6 |
| plugins-photocraft | fe49a18926 | c4550042e0 | 0.25.2 | plugins-photocraft/Cargo.lock:2490, 3230, 6 |
| plugins-vectorcraft | 6eb5aad6c7 | c81dc5608e | 0.25.2 | plugins-vectorcraft/Cargo.lock:2312, 2984, 31 |
| plugins-figcraft | 6086036ba1 | c4550042e0 | 0.25.2 | plugins-figcraft/Cargo.lock:1972, 2685, 6 |
| plugins-anicraft | 75cec4842c | 861d60a65c | 0.25.2 | plugins-anicraft/Cargo.lock:2007, 2646, 6 |
| plugins-lightcraft | cbb530cb7a | 07c20531f8 | 0.25.1 | plugins-lightcraft/Cargo.lock:2405, 3247, 22 |
| plugins-materialcraft | 038a272f9c | 079906a4e0 | 0.25.2 | plugins-materialcraft/Cargo.lock:1595, 2243, 6 |
| plugins-texturecraft | 6086036ba1 | c4550042e0 | 0.25.2 | plugins-texturecraft/Cargo.lock:1607, 2271, 6 |
| plugins-soundcraft | 33da5638d0 | c4550042e0 | 0.25.2 | plugins-soundcraft/Cargo.lock:1790, 2441, 6 |
| plugins-designcraft | 586aec6c0f | 6efc317490 | 0.25.2 | plugins-designcraft/Cargo.lock:1902, 2964, 6 |
| wordcraft | 823197fcff | c4550042e0 | 0.25.1 | wordcraft/Cargo.lock:2231, 2950, 6 |

I inspected the following exact symbols in each available Git tree. Numbers are source lines at the row's pin.
A dash means no match in that file. A question mark means the file or object could not be read at that path.
First four columns use L/ui-panels/src/docking/spec.rs at the named pin.
Grid uses L/ui-widgets/src/layout_components/mod.rs. Edit uses L/ui-widgets/src/form/slider_field.rs.
Web uses L/ui-contract/src/runtime/egui/plugin.rs. Parts uses L/ui-canvas/src/canvas/display_part.rs.

| Pin | host_body | command_scope | allow_float_resize | least_width_from_content | of_columns | edit_target | attach_accessibility_canvas | CanvasBody |
|---|---|---|---|---|---|---|---|---|
| 842aedc3b7 | 374 | - | - | - | - | - | - | ? |
| 51ae85bca9 | 431 | 319 | 375 | - | 404 | 308 | - | 17 |
| fe49a18926 | 431 | 319 | 375 | - | 404 | 308 | - | 17 |
| 6eb5aad6c7 | 431 | 319 | 375 | - | 404 | 308 | - | 17 |
| 6086036ba1 | 431 | 319 | 375 | - | 404 | 308 | - | 17 |
| 75cec4842c | 409 | - | 353 | - | - | - | - | ? |
| cbb530cb7a | 409 | - | 353 | - | - | - | - | absent path |
| 038a272f9c | 409 | - | 353 | - | - | 292 | - | ? |
| 6086036ba1 | 431 | 319 | 375 | - | 404 | 308 | - | 17 |
| 33da5638d0 | 431 | 319 | 375 | - | 404 | 308 | - | 17 |
| 586aec6c0f | 431 | 319 | 375 | - | 404 | 303 | - | 17 |
| 823197fcff | 431 | 319 | 375 | - | 404 | 308 | - | 17 |

[Pass 22](delivery-review.md#recovering-the-locked-ui-files) recovered the LightCraft sources by blob ID. The table now includes that reading.
EffectCraft's AppCatalog rejects non-app commands. FilmCraft's accepts panel scopes. See L/ui-contract/src/runtime/commands/mod.rs:78–83 at 842aedc3b7 and lines 66–89 at 51ae85bca9.
At reference HEAD the four spec methods are at 449, 330, 386 and 400 respectively. L/ui-panels/src/docking/spec.rs:330–449.
EffectCraft also needs the split timeline dependency audited. H/pair/framework.md:17–26.
Prefer one bridge source compiled against the app's exact stack, with feature probes per pin. H/pair/framework.md:29–34.
Enforce one resolved UI type universe per frontend. Reject a second egui source even at equal versions. Do this in a consuming fixture.
On older pins use a stack of labeled rows where Grid lacks owned columns. Never leak vectors to manufacture static slices.
Withhold scoped command, float or web offers until an equivalent route passes. Keep generated controls available where qualified.

### Settled input and saved places

**Pass 03, 12 December.** Re-read the twelve lockfiles above and inspected the ten distinct locally readable
Craft UI revisions in Git. LightCraft's eleventh revision was unavailable in the mirror and the local Cargo
Git database. [Pass 22](delivery-review.md#recovering-the-locked-ui-files) adds the eleventh row by joining two object stores. The reference tree `10b2df659e` is a comparison point. None of these checks establish enabled
features, runtime behavior, screen reader output or a qualified target.

These are line numbers under `crates/` at each lock. E and F below mean the first two host rows.
In `ui-contract/src/runtime/` look up `windows/host.rs::inject_access` and the corresponding
`egui/injected.rs` construction of `Event::AccessKitActionRequest`. The last columns identify
`ui-panels/src/docking/spec.rs::command_scope` and
`ui-canvas/src/canvas/display_part.rs::CanvasBody::display_part`. A dash records no symbol at that path.

| Host or group | Craft UI | Injection | Queued action | Panel scope | Canvas part |
|---|---|---:|---:|---:|---:|
| E · EffectCraft | `842aedc3b7` | 241 | 731 | — | — |
| F · FilmCraft | `51ae85bca9` | 260 | 856 | 319 | 23 |
| MaterialCraft, AniCraft, LightCraft | `038a272f9c`, `75cec4842c`, `cbb530cb7a` | 241 | 793 | — | — |
| DesignCraft, SoundCraft | `586aec6c0f`, `33da5638d0` | 260 | 856 | 319 | 23 |
| FigCraft, TextureCraft | `6086036ba1` | 260 | 856 | 319 | 23 |
| PhotoCraft, WordCraft | `fe49a18926`, `823197fcff` | 260 | 856 | 319 | 23 |
| VectorCraft | `6eb5aad6c7` | 261 | 856 | 319 | 23 |

All eleven expose the injection path. Seven have both listed scope and display-part methods.
The latter registers read-only geometry in F (lines 17–48). It sets focusable and clickable false.
No inspected pin supplied `attach_accessibility_canvas` in the runtime plugin file above.
The reference revision's `runtime/egui/plugin.rs:65–72` returns a success flag. Test installation failure
and actual traversal before offering a web route. Check the consuming dependency graph separately.
E locks `craft-timeline` to `33be35625e`, distinct from its UI revision. A second copy of a shared UI
type at a public seam is a blocker. A lockfile alone cannot prove that the types cross.

| Boundary | What the locked sources do | Required bridge behavior |
|---|---|---|
| Trust and focus | `ui-panels/src/dialog/modal.rs` offers `initial_focus` and `close_on_enter` at E 218/255, F 252/300. Both `dialog/blocking.rs:59` set Keep and ignore cancel. The injected queue can construct an accessibility request | Bind origin before input joins that queue. Use explicit Cancel focus and disable implicit Enter approval. A dialog result or a shared event variant cannot distinguish injection. Exercise the same action and node through both origins |
| Frame settlement | `ui-contract/src/runtime/frame.rs` E 599–610, F 683–694 checks layout discard as well as egui discard. A rerun lacks the first pass's edge. `ui-contract/src/contract/memo_view.rs` E 199, F 272 defines the event outbox | Hold the first release with its source and target until the pass settles. A second pass can invalidate it. Sending each pass duplicates work and looking only at the final pass loses it |
| Gestures | `behavior/src/value.rs` E 221, F 235 represents a single-step change or same-pass begin and commit as `Set`, without a gesture ID | Use the original input sequence. Submit one value or stage it in the open draft. Do not manufacture a second terminal event |
| Commands | `keymap/src/scope.rs:59` uses a static string in both. `AppCatalog::new` in the runtime commands module rejects non-app scopes in E and context scopes in F | Use owned scopes with a live generation. Withhold unsupported panel shortcuts. Never leak labels or lift panel shortcuts into global scope |
| Saved places | `behavior/src/dock/workspace.rs` E 489–495, F 514–519 removes unregistered keys from layout into hidden state. E also filters floated panels | Decode the saved key and register an inert place before reconciliation. A missing provider must round-trip through a second save |
| Retirement | `ui-contract/src/runtime/memory.rs` E 375/433, F 494/552 restricts `forget` and `forget_saved` to the crate | Require public owner retirement including popups, access children and saved state. Changing a widget ID does not show reclamation |

**Apply at the two frontends.** Paths below are under `crates/ui-egui/src/` in the app snapshots.
These are adapter tasks for [UI §§1, 3, 7 and 10](../ui.md).

- EffectCraft `c365cc90aa` checks focused, maximized and saved panel references in
  `workspace_state.rs:84–96`. Include all of them in place validation. Route a consumed Escape or clipboard
  action once across `framework.rs:91,125–127,173` and `dock_ui.rs:432,498`. Never forward it to the root.
  Keep the Info key at `panels.rs:274`. Native `panels/info.rs:9–43` can sample the viewer and report timing
  and selected keys. Disclose those losses when reviewing a name-only body. Do not run the sampler for it.
- FilmCraft `05825bc05f` skips unreadable entries in `dock.rs:265–269`. Decode missing-provider places
  before that test. Validate the scoped target before dispatch in the single fired-command path
  (`menus.rs:402`, `framework.rs:191–200`, `app/keys.rs:11–34`). Keep the Info key at `panels.rs:199`.
  Native `panels/info.rs:19–60` follows subclips and displays media metadata. Explain that loss separately.
  The shared name-only projection gives no access to source media or sequence statistics.

### Bounded checks of the UI proposal

These calculations test the proposed rules on small inputs. They do not exercise a running bridge.

- **Action order.** Enumerate every nonempty string of A and B through length six. Reading two click
  booleans in declaration order preserves only A, B and AB. It loses repetitions or order in 123 of
  126 strings. Ending a batch at each discrete action reproduced all 126. This assumes stable targets.
  Invalidate a changed target instead of substituting the control under the cursor ([T40–42](../ui.md#15-conformance)).
- **One review.** For each of verified, injected and unknown origin, permute presentation, activation,
  invalidation and two completion attempts. Assume an isolated window and a matching target. The
  first completion may consume a live decision once. Check independently that presentation precedes
  activation and some completion falls strictly between activation and invalidation. Of 360 orders,
  eight publish once, all with verified origin. The other 352 publish nothing. Both checks agreed.
  This assumes the host can tell the three origins apart. Proving that assumption is [adapter D3](../adapter.md).
- **Paging.** With 128 rows per page, 100,000 items occupy 782 pages, ending in a 32-row page.
  Loading the first two together and each later page individually takes 781 turns. End requests pages
  780 and 781 when neither is present. The host source has no guest paging turns.
- **Drawing.** Enumerating [the fallback](../ui.md#143-a-vectorscope-fed-by-frames) visited every index from 0 through
  65,535 exactly once across 256 bins. The f32 upload takes 262,144 bytes before framing. This checks
  coverage and size alone. Render output, semantics and performance still need the real target.

### Docking, styling and input

- PanelSpecs supplies data. DockPanels renders body, rail footer, fixed footer, content version and optional group view. L/ui-panels/src/docking/panels.rs:20,75–110.
- PanelSpec::new sets the label. Builders add tab count, documents, commands, icon, limits, window kind and canvas policy. L/ui-panels/src/docking/spec.rs:303–456.
- DockArea::new binds workspace, specs, panels and configuration. show returns DockAreaOutput including float events on this pin. L/ui-patterns/src/patterns/dock/area.rs:73–112,255,1046.
- The dock can replay a column when versions and layout hold. An omitted content version runs it each pass. L/ui-panels/src/docking/panels.rs:92–103.
- Body scroll belongs inside its content. host_body changes the style treatment of existing egui content. L/ui-panels/src/docking/panels.rs:75–83.
- Use normal Craft components and report a combined content version for plugin bodies. Reserve host_body for existing app code that requires it.
- Tokens group color, shape, space, size, stroke, typography, elevation and motion. L/theme/src/tokens.rs:16–38.
- Surface, text and line palettes have semantic roles. Status has its own kind. L/theme/src/tokens/color.rs:7–145.
- TypeRole, Motion and MotionTokens carry type and timing policy. L/theme/src/tokens/type_motion.rs:32,170,179.
- Theme definitions include accent seeds, overrides, contrast, text size and interface font. L/theme/src/theme.rs:16,48,145,349,382,437.
- Tween retargets a value. Presence and loop_phase cover visibility and loops. L/ui-contract/src/runtime/motion.rs:151–209,595.
- Access records role, name, numeric range, grid position, expanded, shortcut, live state and text selection. L/ui-contract/src/runtime/access.rs:146–196,308–542.
- SubNode carries keyed bounds, directed text runs and custom actions. L/ui-contract/src/runtime/access.rs:593,690–801.
- The egui hook handles AccessKit output. The wasm bridge exposes a boolean installation result. L/ui-contract/src/runtime/egui/plugin.rs:35–69.
- ImeSurface associates a custom caret with the editor focus widget. The pipeline owns routing. L/ui-contract/src/primitives/ime_surface.rs:1–23.
- PenSource accepts a sample and barrel state. The canvas tool host supports samples, run, cancel and switch. L/ui-contract/src/runtime/pen.rs:27–73 and L/ui-canvas/src/canvas/tool_host.rs:247,651,905,962.
- ContentPainterCx exposes Draw, fade, clipping and text layout. AppPaint wraps a local callback. L/ui-contract/src/primitives/content.rs:27–130 and L/ui-canvas/src/canvas/app_paint.rs:12–27.
- CanvasBody::display_part reports a read-only graphics object. It cannot focus or click. L/ui-canvas/src/canvas/display_part.rs:17–48.
- Lazy retains measured extent and known focus stops. An unseen child needs reveal. MemoView replays registered content. L/ui-contract/src/contract/lazy.rs:18–38,60.
- List accepts key types, lead, selection drag, filters, anchors, payloads and drop kinds. L/ui-widgets/src/list/view.rs:63,127–146,210–273.
- NodeGraph accepts positions, node kinds and wires, plus dirty nodes and zoom. L/ui-widgets/src/graph/mod.rs:346–403.

### Reusable widget source index

Each entry gives the Rust name and the component implementation or public show method.
Expand the crate heading under L and append the listed path. The index covers public concrete Component declarations found with their implementation,
the core crates' inherent show helpers, layout macro expansions and domain components. Internal parts and test fixtures are excluded.
Re-export reachability, generated implementations outside these patterns and target-specific availability remain unverified.
A host can use these controls internally. A guest only receives the typed catalogue later in this document.

#### L/ui-widgets/src/

- `ListRow` list/row/show.rs:59 · `HexField` text/hex.rs:234
- `AlignBar` bars/align.rs:126 · `Bar` bars/bar.rs:403
- `BreadcrumbBar` bars/breadcrumb.rs:199 · `ConstraintFields` bars/constraint_fields.rs:175
- `BarItems` bars/items.rs:397 · `BarHome` bars/lead.rs:36
- `BarTool` bars/lead.rs:92 · `StatusMessage` bars/status.rs:115
- `StatusProgress` bars/status.rs:242 · `StatusReadout` bars/status_readout.rs:226
- `Button` buttons/button.rs:338 · `CommandSearch` buttons/command_search.rs:82
- `IconButton` buttons/icon_button.rs:230 · `Link` buttons/link.rs:156
- `SplitButton` buttons/split_button.rs:204 · `ToggleButton` buttons/toggle_button.rs:153
- `Checkbox` choice/check.rs:50 · `Radio` choice/radio.rs:180
- `RadioGroup` choice/radio.rs:86 · `Rating` choice/rating.rs:93
- `Segmented` choice/segmented.rs:180 · `Swatch` choice/swatch.rs:545
- `SwatchTable` choice/swatch_table.rs:584 · `Switch` choice/switch.rs:51
- `Disclosure` controls/disclosure.rs:218 · `Badge` display/badge.rs:108
- `Divider` display/divider.rs:75 · `Icon` display/icon.rs:48
- `InspectOverlay` display/inspect_overlay.rs:102 · `Kbd` display/kbd.rs:195
- `Picture` display/picture.rs:174 · `Progress` display/progress.rs:106
- `Spinner` display/spinner.rs:80 · `StatusCard` display/status_card.rs:107
- `TargetMark` display/target_mark.rs:93 · `Text` display/text.rs:241
- `Field` form/field.rs:159 · `FieldGroup` form/group.rs:60
- `SliderField` form/slider_field.rs:586 · `NodeGraph` graph/mod.rs:522
- `Node` graph/node.rs:275 · `Stack` layout_components/mod.rs:205
- `Row` layout_components/mod.rs:213 · `Grid` layout_components/mod.rs:219
- `EventList` list/events.rs:279 · `FindingsList` list/findings.rs:186
- `FindingsSummary` list/findings.rs:267 · `UndoList` list/undo.rs:153
- `List` list/view.rs:279 · `MenuBar` menu/bar.rs:537
- `EditMenu` menu/edit.rs:28 · `MenuIconRow` menu/icon_row.rs:97
- `MenuItem` menu/item.rs:611 · `PanelMenu` menu/panel.rs:90
- `Menu` menu/popup.rs:515 · `RadialMenu` menu/radial.rs:517
- `LevelMeter` meter/mod.rs:306 · `NoticeCenter` notices/center.rs:287
- `Notice` notices/notice.rs:703 · `SettingsNotices` notices/settings.rs:172
- `ToastStack` notices/toasts.rs:25 · `ComboBox` pickers/combo_box.rs:186
- `DatePicker` pickers/date.rs:249 · `Calendar` pickers/date/calendar.rs:685
- `CalendarPopover` pickers/date/popover.rs:208 · `SelectFace` pickers/face.rs:164
- `IconPicker` pickers/icon_picker.rs:225 · `ReferencePoint` pickers/reference_point.rs:211
- `Select` pickers/select.rs:397 · `TreePicker` pickers/tree_picker.rs:294
- `UnitSelect` pickers/unit_select.rs:150 · `Popover` popover/anchored.rs:208
- `DropVeil` popover/drop_veil.rs:128 · `PopupList` popover/popup_list.rs:102
- `MetadataTable` table/metadata.rs:234 · `Table` table/view.rs:173
- `DocumentTabs` tabs/document.rs:371 · `TabStrip` tabs/strip.rs:1050
- `Tab` tabs/tab.rs:482 · `AltTextField` text/alt_text.rs:146
- `ChipField` text/chips.rs:331 · `LinkedFields` text/linked.rs:327
- `NumberField` text/number.rs:1075 · `SelectableText` text/selectable_text.rs:119
- `TextField` text/text_field.rs:469 · `WordRun` text/word_run.rs:293
- `ZoomField` text/zoom_field.rs:159 · `TileGrid` tile_grid/grid.rs:919
- `ThumbnailSlider` tile_grid/slider.rs:165 · `Tile` tile_grid/tile.rs:1085
- `AngleDial` value_drag/angle_dial.rs:302 · `PointPicker` value_drag/point_picker.rs:455
- `RangeSlider` value_drag/range_slider.rs:262 · `Slider` value_drag/slider.rs:383
- `ThumbRow` value_drag/thumb_row.rs:1054

#### L/ui-contract/src/

- `FooterSlot` contract/footer_slot.rs:43
- `PopupBody` contract/overlay/ui.rs:240

#### L/ui-panels/src/

- `Alert` dialog/alert.rs:101 · `BlockingOverlay` dialog/blocking.rs:127
- `DialogFrame` dialog/frame.rs:465 · `JobProgress` dialog/job_progress.rs:64
- `Dialog` dialog/modal.rs:557 · `Prompt` dialog/prompt.rs:374
- `StandardPrompt` dialog/prompts.rs:643 · `RecoveryDialog` dialog/recovery.rs:284
- `UnsavedChangesDialog` dialog/unsaved.rs:227 · `DockColumn` docking/dock_column.rs:501
- `FloatingGroup` docking/floating.rs:597 · `Flyout` docking/flyout.rs:173
- `GroupGrip` docking/group.rs:181 · `DockGroup` docking/group.rs:670
- `IconicColumn` docking/iconic.rs:603 · `SplitArea` docking/mod.rs:559
- `DockRoot` docking/root.rs:90 · `Splitter` docking/splitter.rs:57
- `StackSections` docking/stack.rs:188 · `WindowMenuRows` docking/window_menu.rs:54
- `ToolbarDrawer` rails/drawer.rs:348 · `FlyoutButton` rails/flyout.rs:337
- `ToolRail` rails/tool.rs:871 · `FooterBar` sections/footer.rs:1412
- `DropAction` sections/footer.rs:364 · `GroupBox` sections/group_box.rs:66
- `Panel` sections/panel.rs:231 · `ReorderableSections` sections/reorderable.rs:171
- `Section` sections/section.rs:206 · `SectionStack` sections/stack.rs:182
- `TitleRow` sections/title_row.rs:468

#### L/ui-patterns/src/

- `DockArea` patterns/dock/area.rs:1046 · `PaneFrame` patterns/dock/panes.rs:591
- `PaneArea` patterns/dock/panes.rs:695 · `WorkspaceSwitcher` patterns/dock/switcher.rs:134
- `DeleteWorkspaceDialog` patterns/dock/workspace_dialogs.rs:203 · `EditWorkspacesDialog` patterns/dock/workspace_dialogs.rs:540
- `NewWorkspaceDialog` patterns/dock/workspace_dialogs.rs:98 · `AboutDialog` patterns/form_dialogs/about.rs:328
- `ParamDialog` patterns/form_dialogs/dialog.rs:719 · `ExportAsDialog` patterns/form_dialogs/export/as_dialog.rs:223
- `FormatOptionsDialog` patterns/form_dialogs/export/options.rs:410 · `OutputPathRow` patterns/form_dialogs/export/path_row.rs:93
- `FileListPicker` patterns/form_dialogs/file_list.rs:181 · `FormDialog` patterns/form_dialogs/form.rs:489
- `GuideLayoutDialog` patterns/form_dialogs/guides.rs:331 · `NewGuideDialog` patterns/form_dialogs/guides/new_guide.rs:227
- `ListManager` patterns/form_dialogs/list_manager.rs:786 · `NavigatorOptionsDialog` patterns/form_dialogs/navigator_options.rs:125
- `NewDocumentDialog` patterns/form_dialogs/new_document.rs:716 · `PasswordFields` patterns/form_dialogs/password.rs:303
- `PasswordDialog` patterns/form_dialogs/password.rs:440 · `PathRow` patterns/form_dialogs/path_row.rs:121
- `PdfExportDialog` patterns/form_dialogs/pdf_export.rs:415 · `PreviewPane` patterns/form_dialogs/preview.rs:468
- `PreviewZoom` patterns/form_dialogs/preview.rs:723 · `PanePager` patterns/form_dialogs/preview.rs:831
- `PropertiesDialog` patterns/form_dialogs/properties.rs:321 · `ReportDialog` patterns/form_dialogs/report.rs:172
- `ParamRows` patterns/form_dialogs/rows.rs:318 · `SaveForWebDialog` patterns/form_dialogs/save_for_web.rs:652
- `SectionList` patterns/form_dialogs/section_list.rs:76 · `CanvasSize` patterns/form_dialogs/sizing/canvas.rs:179
- `ImageSize` patterns/form_dialogs/sizing/image.rs:181 · `Watermark` patterns/form_dialogs/watermark.rs:203
- `MissingPackBar` patterns/language_packs.rs:278 · `EventsPanel` patterns/panels/events.rs:69
- `Inspector` patterns/panels/inspector.rs:155 · `ModifierKeysPanel` patterns/panels/modifier_keys.rs:40
- `CommandPalette` patterns/panels/palette.rs:234 · `Tour` patterns/panels/tour.rs:115
- `PreferencesPage` patterns/preferences/page.rs:137 · `PathSetting` patterns/preferences/path_setting.rs:60
- `PreferencesWindow` patterns/preferences/window.rs:267 · `PresetBrowser` patterns/presets/browser.rs:935
- `PresetFooter` patterns/presets/footer.rs:187 · `PresetManager` patterns/presets/manager.rs:111
- `NamedPresetRow` patterns/presets/named.rs:320 · `PresetPicker` patterns/presets/picker.rs:389

#### L/ui-canvas/src/

- `CropOverlay` canvas/crop/mod.rs:649 · `FullWindowDialog` canvas/full_window.rs:247
- `FullWindowCanvas` canvas/full_window_parts/canvas.rs:200 · `FullWindowSide` canvas/full_window_parts/side.rs:158
- `FullWindowStatus` canvas/full_window_parts/status.rs:77 · `FullWindowTitle` canvas/full_window_parts/title.rs:76
- `FullWindowZoomBar` canvas/full_window_parts/zoom_bar.rs:89 · `Canvas` canvas/mod.rs:1386
- `NavigateBar` canvas/navigate/bar.rs:103 · `Navigator` canvas/navigator/preview.rs:292
- `NavigatorZoomRow` canvas/navigator/zoom_row.rs:68 · `NavigatorPanel` canvas/navigator_panel.rs:83
- `Pasteboard` canvas/pasteboard/mod.rs:382 · `RasterDisplay` canvas/raster/mod.rs:597
- `RotateView` canvas/rotate.rs:155 · `Rulers` canvas/rulers/mod.rs:478
- `CanvasScrollbars` canvas/scrollbars/mod.rs:638 · `SplitViews` canvas/split/mod.rs:482
- `TipCell` canvas_controls/brush/cursor.rs:386 · `FalloffPreview` canvas_controls/brush/falloff.rs:146
- `SourceMarker` canvas_controls/brush/source_marker.rs:43 · `StrokeTrail` canvas_controls/brush/trail.rs:255
- `CanvasGrid` canvas_controls/grid/mod.rs:225 · `Guides` canvas_controls/guides/mod.rs:534
- `StraightLinePreview` canvas_controls/line_preview.rs:67 · `Marquee` canvas_controls/marquee/mod.rs:222
- `HoverOutline` canvas_controls/outline/mod.rs:442 · `SelectionOutline` canvas_controls/outline/mod.rs:621
- `PixelGrid` canvas_controls/pixel_grid/mod.rs:249 · `SafeMargins` canvas_controls/safe_margins/mod.rs:55
- `SmartGuides` canvas_controls/smart_guides/mod.rs:377 · `SpellingMarks` canvas_controls/spelling_marks/mod.rs:48
- `TaskBar` canvas_controls/task_bar.rs:369

#### L/ui-shell/src/

- `ShellRegion` shell/app_shell.rs:308 · `AppShell` shell/app_shell.rs:837
- `CanvasPanel` shell/canvas_shell.rs:98 · `CaptionButton` shell/caption_button.rs:290
- `DocumentWindow` shell/document_window.rs:251 · `OpeningCard` shell/opening.rs:75
- `BarGrip` shell/options_place.rs:150 · `RecentList` shell/recent_list.rs:208
- `ScreenModeButton` shell/screen_mode_button.rs:47 · `StartScreen` shell/start.rs:754
- `TitleBar` shell/title_bar/bar.rs:306 · `ViewportWindow` shell/viewport_window.rs:118

#### L/color-ui/src/

- `ColorArea` ui/area.rs:224 · `BalanceWheel` ui/balance_wheel.rs:114
- `ColorChoice` ui/choice.rs:129 · `CompareSwatch` ui/compare.rs:143
- `ColorDisc` ui/disc.rs:334 · `DropperButton` ui/droppers.rs:128
- `EyedropperBar` ui/eyedropper.rs:236 · `GradientEditor` ui/gradient/editor.rs:272
- `GradientBar` ui/gradient/editor/bar.rs:704 · `HarmonyWheel` ui/harmony.rs:184
- `HarmonyPanel` ui/harmony.rs:469 · `ColorHud` ui/hud.rs:142
- `InfoPanel` ui/info.rs:356 · `LutPicker` ui/lut_picker.rs:230
- `PaintChip` ui/paint_chip.rs:653 · `PaintList` ui/paint_chip/paint_list.rs:277
- `SwatchPair` ui/pair.rs:416 · `SwatchPalette` ui/palette.rs:252
- `ColorPanel` ui/panel.rs:671 · `TrackRamp` ui/picker/channel.rs:129
- `ChannelRow` ui/picker/channel.rs:268 · `ColorPicker` ui/picker/mod.rs:502
- `ColorPopover` ui/popover.rs:107 · `ColorRamp` ui/ramp.rs:399
- `ColorReadout` ui/readout.rs:132 · `SampleSizeSelect` ui/sample_size.rs:27
- `ColorSamplerMarks` ui/samplers.rs:210 · `SamplerOptions` ui/samplers.rs:548
- `ScreenColorPicker` ui/screen_picker.rs:237 · `ColorStrip` ui/strip.rs:122
- `SwatchesPanel` ui/swatches/panel.rs:293 · `ThemeColorMenu` ui/theme_menu.rs:115
- `ColorWarningChip` ui/warning.rs:123 · `ColorWheel` ui/wheel.rs:456

#### L/audio/src/

- `MeterBridge` ui/meter.rs:493
- `LevelMeter` ui/meter.rs:81
- `ResponsePlot` ui/response.rs:414

#### L/browse/src/

- `CompareTile` ui/compare/tile.rs:288
- `FreeBin` ui/freebin/mod.rs:396

#### L/draw/src/

- `AddBesideHandles` ui/add_beside/mod.rs:196 · `AdjustHandles` ui/adjust_handles/mod.rs:40
- `ArtboardOverlay` ui/artboard/overlay.rs:444 · `TipEllipse` ui/brush_settings/ellipse.rs:198
- `BrushStrokeStrip` ui/brush_settings/preview.rs:125 · `ConnectorHandles` ui/connector/handles.rs:131
- `CornerWidgets` ui/corner/widgets.rs:248 · `PerspectiveCropQuad` ui/crop/perspective_crop.rs:330
- `GradientOverlay` ui/gradient/gradient_overlay/mod.rs:283 · `GradientSwatch` ui/gradient/swatch.rs:99
- `RulerOverlay` ui/measure/overlay.rs:167 · `OffsetHandles` ui/offset/mod.rs:166
- `BezierOverlay` ui/pen/bezier/mod.rs:1669 · `SliceOverlay` ui/slice/overlay.rs:405
- `StrokeButton` ui/stroke/button.rs:140 · `SymmetryHandles` ui/symmetry/handles.rs:189
- `SymmetryOverlay` ui/symmetry/overlay.rs:50 · `TransformBox` ui/transform/transform_box.rs:1845

#### L/font-manager/src/

- `FamilyCard` panel/browse/cards.rs:343
- `FamilyCards` panel/browse/cards.rs:466
- `FontPicker` picker.rs:1467

#### L/imaging/src/

- `LevelsEditor` ui/adjust/levels_editor.rs:548 · `BlurPinsOverlay` ui/blur_pins/overlay.rs:369
- `CurveGraph` ui/curve/graph.rs:607 · `CurvePreview` ui/curve/preview.rs:67
- `ToneRamp` ui/curve/ramp.rs:48 · `Histogram` ui/histogram/plot.rs:305
- `LassoLine` ui/liquify/canvas/lasso.rs:60 · `ClipWarning` ui/scopes/clipping.rs:145
- `ClippingOverlay` ui/scopes/clipping.rs:262 · `LevelPlot` ui/scopes/levels.rs:191
- `VectorscopePlot` ui/scopes/vectorscope.rs:235 · `ToneZones` ui/scopes/zones.rs:202
- `TransformPreview` ui/transform_preview/mod.rs:173 · `VanishingPlanes` ui/vanishing_point/editor/control.rs:95
- `WarpBend` ui/warp/bend.rs:188 · `CylinderWarp` ui/warp/cylinder.rs:357
- `WarpGrid` ui/warp/grid.rs:488 · `PerspectiveWarp` ui/warp/perspective/overlay.rs:385
- `PinWarp` ui/warp/pin/overlay.rs:472 · `ConstraintLines` ui/wide_angle/lines.rs:129

#### L/menu/src/

- `Keytips` keytips.rs:369
- `Gallery` ribbon/gallery.rs:569
- `ChordRecorder` shortcuts/recorder.rs:94

#### L/pages/src/

- `ColumnBar` ui/column_bar.rs:187 · `PageGrids` ui/grid.rs:108
- `HeaderFooterZones` ui/header_footer.rs:270 · `MarginHandles` ui/margins.rs:431
- `TextFrameMarks` ui/marks.rs:210 · `VerticalRuler` ui/page_rulers.rs:179
- `ReadingView` ui/reading.rs:283 · `EdgePicker` ui/table/edges.rs:353
- `CellSelectionOverlay` ui/table/selection.rs:108 · `TableSizePicker` ui/table/size_picker.rs:144
- `TextMarks` ui/text_selection.rs:746

#### L/review/src/

- `AnnotationOverlay` ui/annotate/overlay.rs:246
- `Avatar` ui/avatar.rs:110
- `RemoteCursor` ui/presence.rs:280
- `FollowFrame` ui/presence.rs:419
- `DrawPad` ui/signature.rs:277

#### L/table/src/

- `ErrorTag` ui/error_tag.rs:89 · `FilterButton` ui/filter.rs:99
- `CellGrid` ui/grid.rs:271 · `GridRow` ui/grid/row.rs:82
- `OutlineBand` ui/outline.rs:255 · `SelectionStatsReadout` ui/stats.rs:256

#### L/text/src/

- `ParagraphPreview` ui/character/paragraph_dialog.rs:1041 · `ColumnsPreview` ui/columns.rs:818
- `ColumnsPresetTile` ui/columns.rs:906 · `TextEditor` ui/editor.rs:842
- `NotesEditor` ui/notes.rs:413 · `PathTextMarkers` ui/path_text.rs:431
- `TextRuler` ui/ruler.rs:600

#### L/theme-store/src/

- `ThemeChip` ui/chip.rs:146

#### L/timeline/src/

- `ClipLane` ui/clips.rs:1586 · `GraphEditor` ui/graph.rs:914
- `GraphScale` ui/graph/scale.rs:74 · `KeyframeLane` ui/keyframes.rs:318
- `MarkerStrip` ui/markers.rs:405 · `TimelineOverview` ui/overview.rs:165
- `TopStrip` ui/panel.rs:2059 · `FramePreview` ui/preview.rs:164
- `RowItem` ui/property_rows.rs:1036 · `RowsCollection` ui/property_rows.rs:939
- `TimelineRuler` ui/ruler.rs:766 · `LinedScript` ui/script.rs:1751
- `SlipMonitor` ui/slip.rs:131 · `TrackRow` ui/stack.rs:1010
- `TrackStack` ui/stack.rs:772 · `TimecodeField` ui/timecode.rs:305
- `TransitionLane` ui/transition.rs:618 · `TimelineView` ui/view.rs:825
- `WaveformStrip` ui/waveform.rs:137


## Archived implementation and lessons

K means plugins-craft-extensions at archive/pre-redesign-20261212, under crates/.
E means plugins-effectcraft at archive/pre-redesign-20261212, under crates/.
These references describe source and test intent. No archived behavior was executed.

- Panel::ui gets an SDK Ui carrying the frame and reply. Keys, nested paths, subscriptions and timers shape a reply. K/plugin-sdk/src/ui.rs:10–102,246–268.
- Text styles include heading, weak, mono, error, caption, strong, title and spans. K/plugin-sdk/src/ui.rs:102–143.
- Buttons, checkboxes, slider, number, ranged drag, text edit, popup, color, separator and space have builders. K/plugin-sdk/src/ui.rs:147–245.
- Row, column, group, canvas, image, scroll, collapse, tabs, progress, tooltip, grid and drag targets compose. K/plugin-sdk/src/ui.rs:258–354.
- List and table request row windows. Selection can be single or multiple. K/plugin-sdk/src/ui.rs:362–437,558–610.
- Icon, toggle, radio, text area, menu, context menu, split, curve, gradient, gap, name and focus extend the set. K/plugin-sdk/src/ui.rs:438–549.
- Canvas supports lines, Béziers, rectangles, circles, text, polygons, images and frames. K/plugin-sdk/src/ui.rs:659–708.
- Viewer marks use layer or comp space. Point, angle, radius, rectangle and custom bindings attach handles. K/plugin-sdk/src/viewer.rs:9–60.
- The viewer caps marks, points, label length and handles at 4096, 4096, 512 and 256. K/plugin-sdk/src/viewer.rs:62–102.
- Tools receive down, move, up, scroll, key, context and open. Samples include time, zoom, tilt, eraser and rotation. K/plugin-sdk/src/viewer.rs:206–261.
- Retained owns pending input, views and replies. It coalesces during flight and tracks unanswered controls. K/plugin-host/src/panel.rs:20–71,200,230–265,318–440.
- The SDK feels immediate during a turn. The worker need not run on every paint. Legacy redraw differs. K/plugin-host/src/panel.rs:482,640.
- Theme and Host supply type sizes, localization, registration, textures, triangulation, transfers and specialist editors. K/plugin-ui/src/lib.rs:27–140.
- The painter keeps local values during outstanding edits and traverses Widget directly with egui. K/plugin-ui/src/panel.rs:98–154,288–408.
- Form controls resolve field state and actions. The list painter has its own cursor, rename, landing and row logic. K/plugin-ui/src/form.rs:14–92 and K/plugin-ui/src/list.rs:19–190,421.
- Images cache textures. Marks bound concavity work. Pen readings are assigned to movements and sanitized. K/plugin-ui/src/images.rs:7–33, K/plugin-ui/src/marks.rs:66–94, K/plugin-ui/src/pen.rs:34–88.
- EffectCraft distinguishes panels and inline controls. The latter's Owner carries only an instance number. E/plugin/src/panels.rs:600–636.
- Remote work returns to SessionHost. Gesture admission and folding bracket project and history snapshots. Target::set calls prop.set. E/plugin/src/panels.rs:211–223,435–449.
- Forms retain default values and ticket, filter closed projects and match by project and ID on answer. E/plugin/src/forms.rs:11–55.
- The viewer requests overlays, routes drag and tool work and can put a tool away. E/plugin/src/viewer.rs:68,136,184,221–232.
- The frontend mounts panel, panel menu, status and options rows, then provides theme, form and custom editor hooks. E/ui-egui/src/panels/plugin_view.rs:291,330,401,415,588,611,728–873.
- Context commands and toolbar actions have separate sites. E/ui-egui/src/menus/plugin_commands.rs:25,53.
- Tools reach the viewer and effect controls render handles. E/ui-egui/src/panels/plugin_tools.rs:40,103 and E/ui-egui/src/panels/effect_controls/plugin_overlay.rs:41.

### Preserve the 42 case traces

The harness defines steps, expectations, a simulated plugin and run_all. K/plugin-ui/src/conformance.rs:67–211.
Each line below groups related case names in that file. The assertion loop is K/plugin-ui/src/tests.rs:326.

- Icon by hint, pending image in nested grid, toggle, radio click and radio keys, multiline Enter. K/plugin-ui/src/conformance.rs:389–451.
- Unknown sibling, paragraph spacing, accessible name and requested focus. K/plugin-ui/src/conformance.rs:453–485.
- Submenu numbering, contextual item numbering, right-click row selection, keyboard menu. K/plugin-ui/src/conformance.rs:487–513.
- Both split halves, single click, row activation, bounded scrolling, Down and End reveal. K/plugin-ui/src/conformance.rs:515–560.
- Tree arrows, disclosure independent of selection, multi-select ranges and secondary click selection. K/plugin-ui/src/conformance.rs:562–604.
- Rename, cancel, reorder, invalid drop, blur commit, scroll sizing and keyboard move. K/plugin-ui/src/conformance.rs:606–659.
- Column 17, sort reversal, refused sort, slow text and slow slider. K/plugin-ui/src/conformance.rs:660–716.
- Status click, option toggle, frame name, canvas context and double click ordering. K/plugin-ui/src/conformance.rs:717–762.
- Also port focus traversal, grid semantics, split keyboard, unsupported curves and image upload tests. K/plugin-ui/src/tests.rs:334,352,393,481,690.

### Change these behaviors in the redesign

- The backlog loop only evicts motion and separately appends text. Bound total bytes and discrete count before accepting input. K/plugin-host/src/panel.rs:257–263.
- Menu depth-first indices can change under insertion. Send immutable action keys and reject withdrawn actions. K/plugin-sdk/src/ui.rs:1098.
- A UI label can register in draw order. Use mount and semantic key instead. E/ui-egui/src/panels/plugin_view.rs:1024.
- A test explicitly permits dropped files without files.read. Issue a scoped resource after a host drop review. E/ui-egui/src/panels/plugin_view.rs:920.
- Special editors can be absent. Advertise capabilities and generate a usable fallback at admission. K/plugin-ui/src/controls.rs:292–320.
- Keep keyed local echo and row tracking. Replace direct writes plus history folding with draft publication. K/plugin-host/src/panel.rs:717–777 and E/plugin/src/panels.rs:211–223.
- Replace the parallel egui controls with the shared Craft implementation. Preserve semantics through trace replay on every supported pin. K/plugin-ui/src/panel.rs:139 and L/ui/src/lib.rs:22–38.

## Public design precedents

These are product and framework comparisons. Recommendations after each citation are design choices.

- Figma plugins exchange messages with an iframe. [UI guide](https://developers.figma.com/docs/plugins/creating-ui/). Keep explicit messages and reject guest HTML.
- Figma widgets describe per-instance synchronized state and deterministic output. [Widget state](https://developers.figma.com/docs/widgets/widget-state/). Share domain state only where the app chooses.
- VS Code offers tree, welcome and webview content in view containers. [Views](https://code.visualstudio.com/api/ux-guidelines/views). Offer ordinary list and empty states first.
- Its custom webview guidance addresses functionality beyond built-ins. [Webviews](https://code.visualstudio.com/api/ux-guidelines/webviews). Keep the escape hatch inside a clipped drawing surface.
- Photoshop UXP distinguishes persistent panels and commands. [Panel behavior](https://developer.adobe.com/uxp/guides/explanation/concepts/panels-and-commands/). Distinguish mount lifetime from invocation.
- UXP documents incomplete HTML and CSS support. [Unsupported features](https://developer.adobe.com/photoshop/uxp/guides/uxp_guide/unsupported/). Publish a finite capability list.
- Blender users move and pin panels by their headers. [Panel manual](https://docs.blender.org/manual/en/latest/interface/window_system/tabs_panels.html). Keep headers under user control.
- CLAP GUI distinguishes floating and parented display, scale and resize negotiation. [GUI overview](https://dplug.dpldocs.info/dplug.clap.types.CLAP_WINDOW_API_WIN32.html). Negotiate size without sharing native handles.
- Zed describes manifest contributions, WebAssembly and local development installs. [Development](https://zed.dev/docs/extensions/developing-extensions). Make the same verifier serve reloads.
- Elm separates model updates from rendering. [Architecture](https://guide.elm-lang.org/architecture/buttons). Send typed actions into a reducer.
- Flutter reconciles lists locally using child keys. [Inside Flutter](https://docs.flutter.dev/resources/inside-flutter). Avoid comparing every node to every other node.
- Xilem exposes messages, rebuilding and memoization. [View concepts](https://docs.rs/xilem_core/latest/xilem_core/). Cache immutable unchanged subtrees.
- Dioxus renderers consume edits and return events. [Custom renderer](https://dioxuslabs.com/learn/0.7/guides/depth/custom_renderer/). Make both directions independently testable.
- Airbnb used screens as units of server-driven UI. [Design account](https://airbnb.tech/uncategorized/flexible-authentication-reimagining-authentication-for-millions-of-users-at-airbnb/). Validate a whole proposed change before showing it.
- egui documents immediate mode and multiple passes on Wasm. [egui on Wasm](https://docs.rs/egui/latest/wasm32-unknown-unknown/egui/). Never let layout replay repeat a guest edit.
- AccessKit uses tree updates and assistive actions. [Architecture](https://accesskit.dev/how-it-works/). Generate semantics and hit testing from the same checked scene.

## Boundary decision · proposal

Basis in H/pair/framework.md:29–83, H/pair/interaction.md:41–54 and H/pair/drawing.md:37–54.
Use schema, keyed tree, then bounded scene as progressively more expressive layers. All three project into the same host controls.
The unit of composition is an owned view. A UI capability never implies document access.

### Cost model

These numbers are unverified engineering estimates. Count a guest turn as one request with one result, including all events and the resulting view.
Exclude rendering jobs, external file actions and independent data producers. Count UI work even when the helper shares a process transport optimization.
For planning assume 0.25 ms queue and codec, 0.75 ms guest work and 0.5 ms apply per small update, or 1.5 ms total.
These are allocations for comparison. No transport, helper startup, browser or Wasm speed has been measured.
Let F be 16.67 ms at 60 Hz or 8.33 ms at 120 Hz. A missed latch adds at least one interval to the previous display opportunity.
Complexity ranks count independent integration problems. They exclude the common sandbox, package and permissions work.

| Model | Guest cost and response estimate | Complexity and disposition |
|---|---|---|
| Parameter schema | Zero UI calls after admission. Local response by next paint, zero to F before scanout. | Low. Map types and constraints. Default for effects. |
| Retained keyed view | Zero unchanged. One turn per dirty batch. Local echo by next paint. Semantic correction about 1.5 ms plus zero to F if unqueued. | Medium. Reconcile keys, validate actions, retain focus, request pages. Primary custom UI. |
| Immediate guest loop | One turn per repaint, up to 120/s per active panel before extra passes. Synchronous budget loses 1.5 ms per panel per frame. | High. Duplicate layout, input, fonts and semantics. Reject. |
| Guest raster texture | One frame per change plus upload and composition. A queued frame adds F. Raw 1024² RGBA8 at 120 Hz costs 480 MiB/s before copies. | High. Separate hit and access trees, synchronization, color and recovery. Restrict to media resources. |
| Webview | Idle message count depends on page. Budget one bridge round trip and one extra compositor interval for interactive changes, about 1.5 ms plus F to 2F. | Very high. Another focus, IME, network, lifecycle and accessibility boundary. Exclude. |

The comparison assumes the same small reducer. Pixel generation, web layout and cold startup costs are unknown. Measure before enabling any platform.
Four synchronous guest panels at that illustrative rate consume 6 ms of 8.33 ms. Keep the UI thread independent of guest progress.

### Turn counts that an instrumented host must report

- Unchanged visible panel over 10,000 repaints after mount, zero. Hidden panel, zero. Focus ring, tooltip, scroll inertia and theme-only repaints, zero.
- Mount a custom panel once with initial projection and size class. Return initial visible list data in that result when available.
- Generated slider, zero UI calls for down, 240 samples and up. The host publishes one accepted edit. A render job is measured separately.
- Custom slider with commit delivery, zero while moving and one on release. Escape sends zero if the guest never saw the draft.
- Optional live delivery, one Begin, at most 30 latest updates over one second, one End with final sample. At most 32 turns before batching.
- A 100,000-row guest list with 40 visible rows uses 128-row pages. Keep current, previous and next page. At the top request pages 0 and 1 together.
- Initial rows cost one batched range turn if absent from mount. Scrolling inside loaded cover costs zero until the prefetch frontier moves.
- Advancing one page costs one new range turn. End jumps to page 781 and requests 780–781 together in one turn. Page 781 contains 32 rows.
- A complete sequential scan loads 782 distinct pages. At most 781 range turns with that initial pair, no eviction revisits and a stable revision.
- A host-backed list reads the same ranges directly and uses zero guest UI turns. Explicit selection is a separate action.
- A 120 Hz canvas with a host feed, animation or declared handle costs zero turns per frame. One changed scene costs one update.
- Explicit procedural frames are an optional offer. Grant at most one outstanding callback. At 120 Hz, at most 120 turns per visible second, including coalesced input.
- A slow callback skips frames. A denied frame offer leaves a static view, local gestures and an explicit unsupported reason. No guest timers bypass the offer.

### Ownership and protocol

- The package declares entries, localized messages, parameter schemas, contribution IDs, required offers, optional offers and fallback choices.
- The host resolves a slot before instantiation. An offer names major, minor, mode, target, projection, permitted intents, obligations, limits and fallback.
- Match major exactly. Negotiate the common minor and named features. An unknown required node fails that offer. Optional branches require a checked alternative.
- Generate Rust Slot<Projection, Action> and Param<T> handles from those definitions. Keep UI toolkit types out of the SDK and wire.
- A worker owns guest state and a pure view(state) function per custom surface. Include approved external projections in state.
- Within one turn, apply the input batch in order, collect proposed intents, rebuild dirty views once and return a result. A value-only host binding can skip rebuilding.
- The SDK builds a snapshot first. Later it can emit a parent-local keyed diff against the last acknowledged base. Never patch an unacknowledged base.
- The kit owns encoding, shape constraints, feature checks, resource accounting, a deterministic reducer and a reference trace runner.
- The bridge owns native components, actual size, styles, layout, scroll, popup position, focus, selection, preedit, responsive breakpoints and animation.
- The adapter owns the slot table, projection filters, command resolution, coordinate maps, history, save, render invalidation and action receipts.
- Give the helper the same serialized schema as Wasm. No OS window IDs, pointers, Rust layouts, closures, toolkit IDs or device objects cross it.
- Host issues Mount(profile, app, installation, digest, entry, runtime, grant epoch, workspace, window, document incarnation, instance, generation).
- The wire echoes an opaque session token. Recover every authority field from a host table. Do not trust echoed names.
- InputBatch carries mount, tree revision, projection cursor, transform revision, event sequence range, monotonic time and bounded records.
- A record carries node key, node incarnation, action variant, typed payload, gesture ID, phase, sequence and input source.
- Result carries mount, accepted-through sequence, base revision, next revision, read revisions, patch or snapshot, intent list and resource references.
- Distinguish processed input from accepted edits. An intent result supplies invocation ID, applied revision, canonical value or refusal with localized reason.
- Validate bytes, nesting, lengths, finite values, handle provenance, slot rights and dependencies before touching live state.
- Apply Insert, Remove, Move, SetProps, ReplaceKind and ReplaceChildren in a scratch tree. Check uniqueness, acyclic structure, references and budgets there.
- Reconcile siblings by key using an index. Expected linear work in touched sibling lists. Bound comparisons and bytes even when key distributions are hostile.
- A move within the same parent preserves state. A kind change, cross-parent move or reinsert gets a fresh incarnation and retires old focus and events.
- Reject a patch with a stale base. Ask once for a fresh snapshot. Reject an out-of-order snapshot too. No partial application or speculative edit on failure.
- Swap tree, semantics, hit regions and visible action table together at a frame boundary. Paint all passes from one immutable revision.
- Keep the latest unacknowledged draft per field. Acknowledging sequence 7 cannot erase 8. On final refusal restore committed data and announce the reason.
- Allow one in-flight turn per mount. Coalesce motion by pointer and latest values by gesture between discrete records. Never coalesce across a terminal event.
- Proposed initial quota per mount is 256 records or 256 KiB combined, with 16 terminal slots reserved and at most 16 active gestures.
- Reserve terminal bytes at Begin. If admission fails, reject before echo. Cancel active work locally, show Busy and request a new snapshot on recovery.
- Use a fixed-size cancellation signal outside the event queue. Revocation or loss of a worker cannot depend on queue space.
- Apply a package-wide fair scheduler. Share a time and byte budget across mounts. Prioritize cancellation and focus over background range fetches.
- A visible surface may subscribe to filtered revisions. Merge invalidations, retain newest cursor and flag gaps. A gap requires a fresh projection.
- A hidden surface cancels capture and suspends UI delivery. On reveal recheck the binding and refresh before accepting input.
- A worker trap makes an added panel inert with Retry and Details. A replacement immediately restores its native body. Revoke removes sensitive content entirely.
- Use idempotent invocation IDs. If confirmation is lost query the host receipt. Never resubmit an edit with a fresh ID just because the worker restarted.

### Changes to Craft UI itself

Basis in L/ui-panels/src/docking/panels.rs:75–110, L/ui-contract/src/runtime/access.rs:528–542 and H/pair/framework.md:102–128.
Keep the following generic. The plugin kit supplies policy and validation.

1. Add a scoped subtree lifetime. Closing it releases memory, editors, IME, focus stops, capture, pending requests, popups, drags, replay and accessibility children together.
2. Support runtime command owners scoped by window, panel and focused part. Resolve a chord once. Retire registrations with their scope.
3. Surface a settled frame event batch with stable event IDs across discarded measurement passes and separate float windows.
4. Add interactive canvas parts with semantic children, local actions, clipped bounds, hit shapes, keyboard lead and a consistent focus ring.
5. Provide an asynchronous paged item source with total, missing range, reveal by key, focus pinning and stable anchors across row measurements.
6. Make host edit phases and cancellation explicit for all continuous controls, including compound color, gradient, curve, graph and timeline widgets.
7. Add a trusted modal root that makes siblings inert across native floats and excludes app automation while preserving operating-system accessibility.
8. Expose generic bounded scene replay and device invalidation. Keep GPU resource admission and guest formats outside Craft UI.
9. Expose owned runtime message keys and scoped font and locale invalidation where static word sets cannot represent package tables.
10. Provide test-kit hooks for multi-window focus, composed text, virtual accessibility actions, late replies, retired IDs and explicit frame clocks.
11. Qualify or reuse existing equivalent behavior before adding APIs. In particular retain the dock's generic P, the existing component pipeline and native theme tokens.

## Proposed author catalogue

Basis in the source index above, H/ui.md:38–52 and H/pair/drawing.md:37–54.
Each row defines a public node, its specific properties and the semantic events it can emit. “None” means no action.
An offer selects a versioned subset. The SDK checks mandatory fallback branches. The host checks the decoded version again.
Common properties are stable key, localized label and help, accessible name, visibility, enabled and reason, size limits, grow, align, tone, tooltip and action bindings.
Common optional events are focus entered, focus left, context requested and activate where the corresponding action exists. Hover remains local.
Edit(T) means begin, change(T), commit(T) and cancel(reason). Delivery can be commit-only. Every final sample includes the value.
Pick(K) changes selection by stable key. Activate(K) invokes it. Selection(Set) includes lead and anchor. No screen index is an action ID.
Use logical start and end, host spacing tokens and bounded flex weights. Decorative nodes cannot own focus or actions.

### Layout and content

| Node | Properties | Events |
|---|---|---|
| Column | gap, padding, children, sticky header and footer | None |
| Row | gap, baseline, alignment, overflow policy, children | None |
| Wrap | row gap, column gap, minimum item width, children | None |
| Grid | fixed, intrinsic and fractional tracks, spans, gaps, cells | None |
| Stack | layered children, alignment, clip, hit order | None |
| Box | inset, border role, radius role, surface role, child | None |
| Responsive | ordered width thresholds, equivalent keyed alternatives | class changed if subscribed |
| Spacer | fixed token or bounded flex | None |
| Separator | axis, inset, optional heading | None |
| Scroll | axes, anchor key, reveal request, max extent | edge reached, visible range |
| Section | title, summary, expanded, collapsible, children | expansion changed |
| Group | legend, description, controls, invalid summary | None |
| Tabs | keyed labels, closable flags, selected key, bodies | Pick, close request, reorder |
| SplitView | axis, minimum sizes, ratio, collapse side, two bodies | Edit(ratio), collapse |
| PropertyGrid | keyed groups and fields, label width, filters, reset policy | reset, expand, filter |
| Field | label, editor, hint, error, units, trailing actions | reset, help |
| Text | message, type role, wrap, line cap, selectable | copy request if permitted |
| RichText | localized spans, emphasis, code, language, action runs | Activate(run) |
| Icon | approved symbol or bounded vector, tint, description | None |
| Badge | text, status role, redundant icon | None |
| KeyHint | command reference, current platform chord | None |
| EmptyState | title, explanation, approved action | activate |
| Notice | severity, message, details, actions, dismissible | Activate(action), dismiss |

### Inputs and choices

| Node | Properties | Events |
|---|---|---|
| Button | label, icon, variant, busy, command | activate |
| IconButton | icon, required name, command, pressed state | activate |
| SplitButton | primary action, keyed secondary menu | activate, Pick(action) |
| Link | message, host destination reference | open request |
| CheckBox | true, false or mixed, label | Edit(bool) |
| Switch | checked, label, on and off descriptions | Edit(bool) |
| ToggleButton | selected, icon, label, group | Edit(bool) |
| RadioGroup | keyed options, selected, orientation | Pick |
| Segmented | options, single or multiple, selection | Selection |
| Slider | numeric domain, step, scale, unit, ticks, value | Edit(number) |
| RangeSlider | domain, two values, minimum span, crossing rule | Edit(pair) |
| NumberField | numeric type, value, range, precision, unit, drag speed, fine step | Edit(number) |
| VectorField | named axes, ranges, units, link mode, values | Edit(vector), linked |
| AngleDial | angle, unit, zero axis, wrap, snap | Edit(angle) |
| PointPicker | point, space token, extent, aspect lock | Edit(point), pick in view |
| ColorPicker | color, working profile, alpha, model choices, gamut policy | Edit(color), sample request |
| Swatches | keyed colors, palette label, selected, columns | Pick, save swatch request |
| GradientEditor | keyed stops, interpolation space, spread, alpha | Edit(gradient), Pick(stop) |
| CurveEditor | keyed knots, handles, axis scales, limits, interpolation | Edit(curve), Selection |
| Dropdown | keyed options, icons, groups, current, disabled reasons | Pick |
| ComboBox | query, option source, custom value policy, current | search, Pick, commit text |
| UnitPicker | dimensions, allowed units, preferred unit | Pick(unit) |
| DatePicker | calendar value, range, locale policy | Edit(date) |
| FileField | purpose, read or write, allowed types, display name | choose request, clear |
| TextField | value, placeholder, length, validation, commit policy | Edit(text), submit |
| SearchField | query, placeholder, filters, recents policy | query changed, submit, clear |
| TextArea | value, rows, wrap, length limit, read-only | Edit(text), submit |
| TextEditor | revisioned text, styles, selection, read-only ranges, wrap | Edit(delta), selection, link |
| CodeEditor | revisioned text, language ID, tokens, diagnostics, folds, tab policy | Edit(delta), completion request, navigate |
| TokenField | keyed chips, allowed additions, reorder, input | add, remove, reorder, search |
| ShortcutField | command, existing binding, allowed scope | rebind request, clear request |

### Collections and specialist controls

| Node | Properties | Events |
|---|---|---|
| List | keyed rows, icons, badges, selection mode, row actions | Selection, Activate, rename, move |
| VirtualList | source, total, estimate, page revision, anchor, selection | range, reveal, Selection, Activate |
| Tree | source, parent keys, expansion, lazy child counts, selection | expand, children request, Selection, move, rename |
| Table | columns, cells, header, sort, widths, pinned columns, row source | sort, resize, range, Selection, Edit(cell) |
| TileGrid | source, aspect, minimum tile, captions, selection | range, Selection, Activate, size changed |
| Image | resource, logical size, fit, crop, sampling, alt text | activate if actionable |
| Thumbnail | source revision, requested scale, placeholder, badge, alt text | reveal, activate |
| FrameView | authorized surface, clock, crop, transfer, aspect | seek request, sample request |
| Timeline | rational timebase, extent, lanes, markers, playhead, view | seek, range, Selection, Edit(span) |
| KeyframeStrip | field key, timebase, keyed points, interpolation, current time | add, delete, Selection, Edit(keys) |
| NodeGraph | nodes, typed ports, edges, positions, viewport, allowed connections | connect, disconnect, Selection, Edit(positions), open |
| Waveform | peak feed, channels, timebase, gain, range | seek, Edit(range), zoom |
| Spectrum | bins, frequency map, level scale, averaging, peak hold | probe, Edit(band), reset peaks |
| Meter | level feed, unit, thresholds, hold, text equivalent | reset peaks |
| Plot | keyed series, axis maps, sampling, legend, summary | probe, Edit(range), toggle series |
| Canvas | scene revision, view, semantic parts, input policy | pointer batch, key action, manipulate, frame |
| ShaderCanvas | approved program, inputs, uniforms, quality, accessible alternative | Edit(uniform), device status |

### Navigation, transfer and feedback

| Node | Properties | Events |
|---|---|---|
| Toolbar | keyed groups, overflow priority, host command references | Activate(command) |
| Breadcrumb | keyed ancestors, current, compact policy | Pick |
| Menu | keyed items, check state, radio groups, sections, submenus | Activate(item) |
| ContextMenu | target key, filtered actions, anchor, keyboard default | Activate(item), dismiss |
| Tooltip | message, optional key hint, placement preference | None |
| Popover | anchor key, disclosure, bounded body, dismiss policy | open, dismiss |
| DragSource | data type, opaque payload reference, allowed actions, preview | begin, ended |
| DropTarget | allowed types and operations, highlight, insertion policy | enter, leave, drop(token, position) |
| Modal | task title, bounded body, actions, safe default, cancel | submit, cancel |
| Toast | status, message, optional local action, deduplication key | activate, dismiss |
| Progress | job, completed, total or unknown, stage, cancellable | cancel request |
| Busy | localized reason, job, static reduced-motion symbol | None |
| StatusItem | text, icon, priority hint, detail action | activate |

### Collection and text rules

- Fixed rows use arithmetic for index lookup. Variable rows use a prefix sum over measured pages. Correct the anchor by key and intra-row offset after measurement.
- A page result repeats source, revision, range and stable keys. Bound row bytes separately. Reject overlapping replies with inconsistent keys at one revision.
- During a cold seek display skeletons with no actions. Announce loading once. Pin focused or edited rows within the cap. Never move focus to the recycled widget.
- An accessible jump can request a key absent from cache. Resolve to a current index, scroll, materialize, then focus or announce deletion.
- Tree expansion changes the visible-order revision. Sort and filter invalidate old requests. Use ranges or a revisioned all-except selector for large selections.
- Keep text preedit, caret, selection, undo and clipboard UI local. Send only committed changes. Reject stale text deltas by revision and UTF-8 boundary.
- Completion is an asynchronous data request for an approved slice. Discard replies after caret or revision changes. Never execute guest syntax or markup in a host editor.
- All interim host edits stay inside the draft. A local undo during composition has priority over document undo.

## Proposed drawing and input contract

Basis in H/pair/drawing.md:54–149,239–293, L/ui-contract/src/primitives/content.rs:27–130 and L/ui-canvas/src/canvas/display_part.rs:17–48.
Prefer a specialist host node when its interaction model fits. Use a retained scene for custom visuals and a host shader graph for image computation.
The APIs below describe messages. The host implements them with its own renderer.

### Display list

- Scene(root, revision, viewBox, units, clip, resources, nodes, semantics) has a finite logical extent and a mandatory slot clip.
- Group(key, transform, clip, opacity, children) establishes nested state. Only the host can set the outer projection and window clip.
- Layer(key, order, blend, isolation, cacheHint, children) requests local compositing. Restrict ordering to this slot. Offer normal, multiply and screen explicitly.
- Transform uses a finite invertible affine matrix. Convert large world coordinates relative to a host floating origin before narrowing for paint.
- Clip accepts rect, round rect or a bounded path. Intersect with ancestor clips for rendering, hits, focus and access bounds.
- Path accepts move, line, quadratic, cubic, elliptical arc and close, with even-odd or nonzero fill. Validate counts before flattening.
- Stroke specifies color, width, logical or hairline units, cap, join, miter bound, dash lengths and phase. Reject negative or degenerate arrays.
- Fill accepts solid, linear or radial gradient, bounded stops, interpolation space and spread. Reject unsorted offsets and nonfinite colors.
- Rect, round rect, ellipse, line, polyline and polygon are shorthand paths. Shared symbols plus keyed instances cover repeated markers.
- Mesh carries indexed triangles, bounded positions, UV and premultiplied color. Validate every index and multiplication before allocation.
- Text carries message or approved data, type role, width, locale, direction, wrap, alignment, emphasis and overflow. Host shapes and selects fallback fonts.
- Text measurement is a bounded asynchronous request keyed by text hash, role, locale, scale and font epoch. Reflow only dependent geometry.
- Image carries an immutable scoped resource, intrinsic dimensions, source crop, destination, sampling, opacity and color interpretation.
- Large images use tiles and level of detail. Host waits for a producer fence off the UI thread. A pending image retains the last authorized compatible version.
- A ContentSurface uses the app's managed color path. Tag display content separately from theme chrome. Never reinterpret HDR samples as display bytes.
- Plot binds host feed, channel mask, axes and decimator. Keep extrema across skipped frames. Audio producers never wait on UI consumers.
- Hit(key, geometry, hitSlop, actions, cursor, semanticKey) can target fill, stroke or bounded handle. Test in reverse paint order inside the resolved clip.
- Semantic(key, parent, role, localizedName, description, value, range, state, actions, order) must exist for every interactive key.
- Decorative drawing has no hits. A complex chart supplies a summary and navigable values. A handle supplies numeric editors for each degree of freedom.
- Cache by mount, geometry revision, style dependencies, zoom band, pixel ratio and device epoch. A dirty region covers both old and new expanded bounds.
- Tessellate and validate on a worker. Repaint the last complete authorized scene until geometry, hit map and access nodes can advance together.
- Quantize subpixel stroke placement only after projection. Preserve source coordinates for hit tests. Snap hairlines to the current physical pixel grid.

### Shader canvas

- First release accepts a host-defined shader program ID and typed uniforms. No source shader, driver bytecode, guest callback or native surface embedding.
- A later optional offer accepts a bounded expression DAG over constants, position, normalized UV, time token, theme samples, texture reads and arithmetic.
- Input resources are read-only views issued to this mount. Output is a host-allocated private texture. Forbid atomics, storage writes, recursion, loops and arbitrary buffers.
- Validate acyclicity, dimensions, formats, texture coordinates, precision, operation count and worst-case pixel work before generating host code.
- Prototype limits are 64 operations per pixel, four sampled inputs, one output and one pass. Downsample to stay within the host's measured GPU reservation.
- Compile approved variants asynchronously. Cache by validated graph and device class. Change uniforms without rebuilding pipelines.
- Require a deterministic CPU or static alternative and an accessible equivalent. Reject required GPU-only entries on unqualified devices.
- On timeout or device loss invalidate pending frames, release reservations, show the alternative and recreate only from checked data.
- Pointer and keyboard semantics remain host overlays above the texture. A shader cannot add a click target or read the screen.
- This extends the sealed-kernel direction in H/pair/drawing.md:273. Guest-authored shader expressions remain unverified and deferred.

### Input and clocks

- Follow [Pointer Events](https://www.w3.org/TR/pointerevents/) for pointer identity, capture, tilt and cancellation terminology.
- Pointer records carry local ID, mouse, touch or pen kind, phase, buttons, changed button, modifiers, timestamp, screen points, scene point and transform revision.
- Include optional normalized pressure, signed tilt X and Y in degrees, twist, tangential pressure, eraser, barrel and contact ellipse. Missing differs from zero.
- Preserve ordered coalesced samples for ink within the byte budget. Signal dropped history explicitly. Never synthesize a smooth stroke across a gap.
- Wheel records distinguish lines and pixels. Pinch supplies centroid, scale and rotation. Dispatch only gestures the selected tool negotiated.
- One host capture per pointer. Only active tools or pressed handles may capture. Passive overlays get neither raw keys nor captured streams.
- The host arbitrates modal, focused editor, temporary navigation, selected tool, scoped command then app command. Consume each action once.
- Preserve system shortcuts. Resolve conflicts in the host keymap with both providers visible. A denied binding keeps palette access.
- Key events carry logical key, optional physical key, modifiers, repeat and phase while focused. Text entry uses the native editor and committed text channel.
- Cursor is an approved role such as crosshair, pen, pan, resize, pick or forbidden. Restore it on leave, cancel, blur and revoke.
- RequestFrame(reason, maxHz, expiry) needs visibility and a granted animation offer. Pass monotonic time and elapsed duration. Skip overdue requests.
- Prefer host Tween(property, motionToken) and clock-bound uniforms. Stop settled animations. Reduced motion selects the final state unless essential playback is explicitly active.
- Use a host projection for playhead, transport and meters. UI time never drives audio, timeline evaluation, undo or saved effects.
- Cancel with the last sampled point on focus loss, hidden tab, modal takeover, capture loss, invalid mapping, device reset, tool change, Escape or revoke.
- Host drags expose a typed preview and operation. Cross-surface transfer revalidates both ends and source revision. Never pass a path or a source grant through a drop.

### Viewport adapters

A ViewToken identifies document incarnation, viewport, target, camera, clip, transform revision, sample clock and space. Basis in H/pair/drawing.md:124–149,290–292.
Emit world geometry and screen-sized handles separately. Apply the app's exact mapping once. Use its inverse for pointer samples and numeric picks.
Reserve ordered bands for content, passive annotations, active tool previews, native handles and HUD. Keep native selection and warning controls reachable.
Resolve snap candidates on the host using tolerance in screen points, target kind, policy, stable tie order and hysteresis. Show winning guide and accessible readout.
Capture the edit target independently of the camera. Reproject allowed pan and zoom. Cancel on a changed target, time map or singular inverse.
These are proposed family contracts. The per-app anchors below identify the actual integration sites.

- Compositing uses comp, layer, source pixels and viewer points. Invert the layer transform at the captured evaluation time. Use comp and layer badges for space changes.
- Video uses source or program monitor, clip, sequence ticks, media ticks and track. Honor pixel aspect, letterbox, crop, nesting, reverse and holds.
- Raster uses document pixels, layer pixels and selection coordinates. A rotated or mirrored view changes the pen basis. Keep brush radius units explicit.
- Vector and collaborative design use document, artboard, parent and object space. Snap to guides and anchors. Resolve nested component transforms and current edit scope.
- Animation uses stage, symbol instance path, layer, frame and subframe. Reject a stale nested placement even when the source symbol still exists.
- Photo development uses original, oriented, crop and mask coordinates. Supply a mapped footprint for nonlinear corrections or decline editable handles.
- Material graphs use graph coordinates and typed ports. 3D handles request a host ray and depth-tested intersection with camera and object revisions.
- Texture work uses mesh hit, tangent basis, UV tile, texel and brush footprint. Keep seams and mirrored UVs visible. Reject missing hit data.
- Audio uses samples, channel, track, beat and tempo-map revision. Draw ranges and peaks off the audio callback. Snap to grid or host markers.
- Page layout uses pasteboard, spread, page, frame and story anchors. Word processing uses semantic text ranges mapped to current line boxes.
- A reflow remaps surviving anchors. Changed text invalidates edit proposals. A single text range may produce several disjoint rectangles.
- Spreadsheet expansion uses sheet, stable cell or range, frozen pane, visible row and column maps. Treat merged cells and hidden rows explicitly.
- The cell contract is a future proposal. No spreadsheet frontend was audited here. Related prior design is H/pair/adapters-office.md:40.

## App slot map

Each heading is the source prefix for its lines. These are concrete places to add a registration or body dispatch.
The contribution names and example actions are proposals. A function that draws native content is evidence of a seam only.
“Closed” means this proposal withholds a slot. “Unverified” means no entry point was confirmed. Do not invent a capability from a similar-looking widget.
The inspector line in each app also defines where its generated parameter projection belongs.

### EffectCraft · plugins-effectcraft/crates/ui-egui/src/

- Dock a scopes panel and allow an Info summary. Extend PanelKind, DockSpecs and EffectPanels together. dock.rs:17, dock_ui.rs:406,653,709.
- Put effect groups in Effect Controls and a compact summary in Properties. panels/effect_controls/panel.rs:304 and panels/properties.rs:60.
- Add tool and options buttons at header.rs:62,228. Draw comp guides and point handles at panels/viewer_overlays.rs:190 and panels/effect_controls/viewer.rs:326.
- Add command rows and palette results at menus/entries.rs:19, menus/bar.rs:33 and panels/dialogs.rs:846. Add key actions at panels/timeline.rs:4583.
- Use timeline rows, layer badges and local footer status at panels/timeline.rs:2099,2286,5237. No global status slot assumed.
- Add render settings in the queue at panels/render_queue.rs:996. Preferences and home actions go to panels/settings.rs:1119 and panels/home.rs:205.
- Keep layer-property targeting in the adapter. Resolve the exact prop UID at publication. panels/effect_controls/rows.rs:114.

### FilmCraft · plugins-filmcraft/crates/ui-egui/src/

- Dock a shot report and offer an Info body. Extend PanelKind, FilmSpecs and FilmPanels. dock.rs:13 and dock_ui.rs:62,380,541.
- Add clip controls and curve projections at panels/effect_controls.rs:161, panels/effect_controls/values.rs:44,265 and panels/effect_controls/graphs.rs:73.
- Add rail tools at panels/tools.rs:30,45 and browser buttons at panels/media_browser.rs:285. Use panels/monitor.rs:537 and panels/graphics/overlay.rs:69 for Program guides.
- Register menus and palette metadata in menu_model.rs:76 and menus.rs:402,454. Add clip and track actions at panels/timeline/menus.rs:149,476.
- Insert timeline lanes and track or clip badges via panels/timeline/model.rs:295,351,475. Use scope status at panels/scopes.rs:161.
- Add export sections at panels/export_mode.rs:204, preferences at panels/settings.rs:1094 and welcome actions at panels/home.rs:305.
- Bind keyframes through the clip's actual time mapping. plugins-filmcraft/crates/project/src/track.rs:202. Preserve the monitor distinction.

### PhotoCraft · plugins-photocraft/crates/ui-egui/src/

- Register a histogram companion with owned keys beside panels/registry.rs:76,81 and dispatch via panels/panel_docking.rs:314,412.
- Append selected-layer parameters at panels/registry.rs:129,131 and panels/properties.rs:136,151. Add badges at panels/layers.rs:18,233. Put animation rows in panels/timeline_ui.rs:176.
- Add rail commands at panels/toolbar.rs:452 and options beside tools/slice_ui.rs:352. Mount passive document drawing near canvas/tile_overlay.rs:269.
- Add menu groups and palette entries at menus.rs:129, menus/bar.rs:30 and dialogs/palette.rs:48. Use canvas/layer_pick_ui.rs:220 for layer actions.
- Add task status in panels/status_bar.rs:123. Extend export options beside dialogs/export_dialog.rs:152,340 and menus/invoke.rs:772.
- Preferences and welcome actions use prefs/prefs_ui/dialogs.rs:198 and canvas/start_screen.rs:32. Keep file selection host-owned.
- A smart-filter editor must pin its layer and selection revision. Do not infer permission to read all open images.

### VectorCraft · plugins-vectorcraft/crates/ui-egui/src/

- Add a pressure profile panel to registration, opening, tracked specs and body dispatch at panel_docking.rs:130,493,1316,1334,1476.
- Mount stroke fields in panels/properties.rs:55 and path badges in panels/layers/rows.rs:99. Timeline closed.
- Add toolbar groups and rail tools via toolbar.rs:209,322,457. Project pen samples and guides through canvas/tool_adapter.rs:58,84 and canvas/guides.rs:65.
- Add menu rows, contextual path operations and search results via menus/model.rs:410, menus/context.rs:9 and palette.rs:986.
- Use chrome/status_bar.rs:21 for selection status and panels/asset_export.rs:517 for asset options.
- Add settings at prefs_dialog.rs:274 and recent-work actions at canvas/home.rs:64. Exercise a mirrored artboard with two selected strokes.

### FigCraft · plugins-figcraft/crates/ui-egui/src/

- Use a named side section beside panels/layers.rs:174 and panels/right.rs:162. A free-floating dock offer is unverified. Runtime setup is framework.rs:51.
- Add component fields through panels/right.rs:50,68,326 and layer badges at panels/layers.rs:1412. Respect mixed values and branch scope.
- Add bottom toolbar tools at toolbar.rs:215,302,666. Use canvas.rs:546 and canvas/guides.rs:336 for review pins and guide feedback.
- Register actions at menus.rs:99,385,510 and menus/palette.rs:37. Open contextual actions from canvas/input.rs:601.
- Motion timeline rows belong at motion/timeline.rs:171,226. Use an inline review summary at panels/right.rs:162. Global status unverified.
- Extend dialogs/export.rs:88, dialogs.rs:282 and home.rs:175 for export, preferences and welcome. Keep collaboration and sharing chrome closed.

### AniCraft · plugins-anicraft/src/

- Use its own persisted four-sided dock. Extend Panel and the Window list at dock.rs:1–11,19,41 and body dispatch at dock_ui.rs:205.
- Add symbol controls at panels.rs:840 and a tool group at dock_ui.rs:471. Add library actions at library.rs:458 and stage guides at stage.rs:326.
- Use menus.rs:12, panels.rs:797 and dialogs.rs:292 for menus, contextual actions and search. Replace the old command contribution path at dialogs.rs:295.
- Put frame lanes and depth badges at timeline.rs:521 and layer_depth.rs:105. Add status at panels.rs:475.
- Existing exporter menu and sheet are plugin_export_ui.rs:51,172. Move approved schema fields there without retaining a second loader.
- Add preferences at dialogs.rs:420 and welcome at start.rs:66. Require a Craft runtime bridge before claiming widget parity. H/pair/adapters-design.md:29–31.

### LightCraft · plugins-lightcraft/crates/ui-egui/src/

- Extend the serialized Panel and Content dispatch at docking.rs:21,672,777. Offer a Develop helper with a stable saved key.
- Use panels/right.rs:38 for selected-photo fields, panels/masking.rs:96,1477 for mask tools and component actions and panels/detail.rs:171 for overlays.
- Use panels/topbar.rs:28 for comparison buttons. Add menus at menus/menubar.rs:1114 and grid context actions at panels/grid.rs:1414.
- Supply search metadata at menus/ui_commands.rs:31. A separate palette renderer is unverified.
- Use panels/bottombar.rs:41 for status and panels/strip.rs:73 for photo badges. Timeline closed. A filmstrip is a photo collection.
- Add export fields at dialogs.rs:1970, settings at dialogs/settings.rs:76,129 and welcome actions at dialogs.rs:153. Verify the resolved features and trusted input before rollout.

### MaterialCraft · plugins-materialcraft/crates/ui-egui/src/

- Register Graph Navigator with Panel, VIEWS and body dispatch at docking.rs:29,41,331,361. Keep the protected central graph intact. docking.rs:7,88.
- Append node parameters where Properties dispatches at docking.rs:370. Add graph annotations and node badges at graph/canvas.rs:30,99.
- Use toolbar.rs:19, graph/toolbar.rs:18 and graph/add_node_menu.rs:2 for buttons and node tools. Use graph/context_menu.rs:17 for contextual operations.
- Add commands to commands.rs:185,435,485. A standalone command palette is unverified. Add status at toolbar.rs:29 and 2D guides at view2d/viewport.rs:45.
- Add export sections at export/mod.rs:63, preferences at preference/mod.rs:40 and welcome at home_screen.rs:54. Timeline closed.
- Replace the empty manager table with the trusted shared window at plugin_manager.rs:11–29. A guest cannot supply that replacement.

### TextureCraft · plugins-texturecraft/crates/ui-egui/src/

- Extend Panel, view lookup, mode availability, workspace validation and dispatch at docking.rs:28,73,82,212,516,655.
- Add layer fields at dock.rs:1708,1755, badges at dock.rs:394 and contextual actions at dock.rs:1335. Add layer buttons at layer_toolbar.rs:102.
- Add paint options, shelf and rail tools via toolbar.rs:44,272,462,552. Use frame_gizmo.rs:83,420 for projected handles.
- Add menu action state and dispatch at menus.rs:152,213,303. A separate command palette is unverified. Use toolbar.rs:575 for cache or bake status.
- Add export options via export_window.rs:1881 and preferences via settings_window.rs:54. Offer a new-project preset at new_project_advanced.rs:75.
- General welcome and timeline slots closed. A disabled paint tool must not stay selected after a mode change.

### SoundCraft · plugins-soundcraft/crates/ui-egui/src/

- Add analysis panels per Edit or Mix workspace via docking.rs:24,108,121,697,774. Keep capture and meters independent of window visibility.
- Add insert choices at mix_window/plugin_menu.rs:5,45. Mount parameters in a dedicated host editor reached through plugin_windows.rs:77,217.
- Add tool buttons and transport-adjacent actions via toolbar.rs:22,182,587. Draw sample overlays near waveform.rs:16.
- Register menu and palette entries via menus.rs:285 and palette.rs:98. Use edit_window/input.rs:566 and edit_window/tracks.rs:426 for clip and track context.
- Add track lanes and badges at edit_window/tracks.rs:252 and edit_window/header.rs:10. Put status in edit_window.rs:105.
- Add bounce fields at dialogs.rs:651 and preferences at preferences.rs:777. Welcome unverified. Keep state capture and render start in bounce.rs:9–18.

### DesignCraft · plugins-designcraft/crates/ui-egui/src/

- Add a Review panel via dock.rs:11,59 and panel_docking.rs:118,1280,1432. Add selected-object fields at panels/properties.rs:120.
- Add actions and tool groups through toolbar.rs:11,104,182. Draw spread overlays at canvas.rs:279 and layer badges at panels/layers.rs:124.
- Add menu and canvas context actions at menus/bar.rs:138, menus/context.rs:154 and canvas/input.rs:125. Search through menus/quick_apply.rs:36.
- Add status via chrome/status_bar.rs:21. Track Changes at panels/interactive.rs:647 is a review list. Timeline closed.
- Add output fields at export_batch_dialog.rs:318, preferences at dialogs/preferences.rs:171 and welcome actions at chrome/start_screen.rs:3.
- Bind story suggestions to exact revisions. Keep accept and reject commands under host review.

### WordCraft · wordcraft/crates/ui-egui/src/

- Add a Review task pane through panes.rs:46,98,113,143,165,190 and panes/host.rs:34. Do not assume general dock placement.
- Append selection properties at panes/inspector.rs:13 and navigation badges beside headings at panes/nav.rs:235. Layer and timeline slots closed.
- Add ribbon commands through ribbon.rs:88,227 and mini toolbar actions through mini_toolbar.rs:111. Host ink tools use ink.rs:110,121,141.
- Add contextual actions at canvas/context_menu.rs:52. Use chrome/search.rs:110 and dialogs/search_commands.rs:60 for command discovery.
- Draw range markers at canvas.rs:828. Use chrome/status_bar.rs:29 for a count and backstage/pages.rs:191 for export settings.
- Add preferences at options.rs:1155 and welcome actions at backstage/home.rs:85. Never read document text simply because the task pane is open.

## Proposed panel selection and recovery

Basis in H/pair/panels.md:29–74, H/pair/framework.md:84–128 and H/ui.md:67–69.

- Add creates a user-opened dock item or task pane. Show provider in Window, search, header menu and inspector. Reopening focuses the existing instance unless multi-instance is declared.
- Append creates an attributed section at a named anchor. Sort by user order, then host group, package, entry and local ID. Keep the result stable across translations.
- Wrap means host composition of an optional before section, untouched native body and optional after section. No intercepted input, copied child tree or suppressed actions.
- Replace means one provider supplies the body of an allowlisted slot. Preserve the native panel key, tab, chrome, title, close, resize, menu, commands and restore action.
- Hoist data refresh, worker scheduling, subscriptions and validation out of a displaced native body before enabling its replacement. Drawing an invisible native body is forbidden.
- Start with read-only Info summaries in EffectCraft and FilmCraft. Require empty state, identity, freshness, selected-instance facts and a route to native controls.
- Defer layer lists until providers satisfy selection, reveal, locks, filtering, reorder policy, keyboard navigation and unavailable-row fixtures.
- Consent, access review, file grants, save and discard prompts, recovery, update and remove confirmation, trusted warnings and the Plugins window are permanently closed.
- Protected document canvases, account controls, signing and system dialogs accept no wraps or replacements. A toolbar extension cannot cover trusted chrome.
- From a native header choose Panel content, preview an eligible provider with its data access, then explicitly select Use in this workspace.
- Installation, approval, opening a file, importing a layout and requesting a role never choose a provider. Never promote the next installed alternative on failure.
- Persist provider choice by profile, app, workspace, slot major, installation, digest, entry and surface. A digest change requires fresh selection.
- Persist separate host-issued place keys for added panels. Store layout, dock group, order, visibility, size, last safe title and opaque optional settings version.
- Validate keys, sizes, cycles and collisions on import. Remap duplicate place IDs before dock pruning. Keep imported contributions inert.
- Preserve native layout data for missing providers. An added panel becomes a movable placeholder with Locate, Details and Remove from layout.
- A missing replacement immediately shows the native body in the same place. Offer a reason in its header menu. Do not hide other providers' compatible appends.
- Restore built-in is always reachable from header, keyboard command and Plugins. Safe mode opens original panels with all guest surfaces inactive.
- Reverting retires the old generation before input routing, cancels drafts, closes descendants and restores focus to the nearest surviving native control.
- Keep plugin state out of the workspace except bounded validated preferences. A disabled document instance retains opaque data and its exact version binding.
- Test with two floats showing the same instance. Closing one releases its memory and capture without changing the other's caret or the saved workspace.

## Proposed parameter contract

Basis in H/ui.md:47–69, H/pair/interaction.md:11–54 and L/ui-widgets/src/form/slider_field.rs:83,212.
The twelve inspector entries above name adapter injection points. An app without an effect stack can offer command or tool settings with the same form semantics.

- Define Param<T> with stable ID, schema version, type, canonical units, default, valid range, suggested range, step, scale, precision and localizable description.
- Include group path, order, enum option keys, visibility and enable predicates, reset semantics, animation and expression eligibility, optional editor and optional handle.
- Generate controls by type. Use switches for booleans, numeric fields plus sliders for bounded scalars, linked fields for vectors and pickers for enums and colors.
- Store underlying values in canonical units. The host converts display values and rejects invalid precision, overflow, NaN and out-of-domain edits.
- Compile show, enable and derived bounds from a bounded typed predicate DAG. Reject cycles or unavailable dependencies. Evaluate on the host against the draft.
- A hidden field preserves its value. Cancel its active edit before hiding it. A disabled field explains the reason without disclosing ungranted projection data.
- Keep group expansion local per mount. Show search matches with their parent path. Provide reset field, reset group and reset all through the same host validation.
- The host row owns label, mixed state, units, reset, warnings, keyframe diamond, interpolation, previous and next key, expression button and context actions.
- Only offer keyframes when both field and target support them. Show current evaluated value, animation status and an accessible add or remove action at the host clock.
- Expression support requires the app's own evaluator and explicit opt-in. Show source, driven value, errors and Disable expression. Never evaluate guest source as host code.
- In a driven field require an explicit host choice to edit source, set an allowed offset or remove the binding. Hide unsupported actions from the executable action map.
- Let an author replace only the editor cell with a checked subtree bound to Param<T>. The generated editor remains available from the row menu and on failure.
- A compound editor declares all affected fields. Validate and publish together. A read-only helper cannot mutate a sibling through a writable editor binding.
- The host owns the Presets menu. Show factory and local sets, preview changes, save, rename, delete and reset. Import requires exact schema or a reviewed migration.
- A preset applies a validated value map in one edit. Never import grants, code, action IDs, workspace choice or live handles. Flag unknown fields before applying.
- A handle references the same field, space, constraint, snap rule and clock as its numeric editor. Point, rectangle, radius and angle get keyboard and click-to-place equivalents.
- Capture DraftKey(mount, instance, fields, base revision, clock, grant epoch, gesture). Echo identical drafts in approved linked views while keeping independent editor state.
- Stage all samples in a private namespace excluded from autosave, sharing, final export and ordinary render caches. Keep monotonically increasing preview revisions.
- On release include the last sample even between frames. Revalidate binding, range, target, clock and grant at the serialized publication point. Commit once or report conflict.
- Escape, lost capture, deletion, stale selection, changed clock, failed validation, cancellation and unchanged value produce no history entry.
- A concurrent accepted edit wins by revision. Restore the latest committed value and offer reapply after review. Never roll back another editor's changes.
- In EffectCraft map a comp pick to layer time. In FilmCraft resolve the clip instance again after reorder and map sequence to media time. H/pair/interaction.md:17–21.
- In SoundCraft schedule accepted automation through its audio adapter. Never run a UI guest on the audio thread. In text apps show a diff before replacing ranges.
- Verify one glow strength slider, falloff curve and point handle through generated, custom and viewport paths. Require equal saved values, key times and undo results.

## Proposed shared Plugins window

Basis in H/ui.md:9–36, H/pair/interaction.md:32–40 and plugins-home/STATUS.md:10–16.
Use one trusted Craft view over a revisioned management service. Each app supplies its identity, capabilities, policy, file picker and navigation.
Open Plugins from the app menu and command palette before opening a document, during normal editing and in safe mode.

### Layout and states

- The header identifies the app and profile. Provide Install from file, Download from URL where permitted, and a separate Developer mode switch.
- The left list searches installed names, IDs, entries and providers. Filter by enabled here, disabled, incompatible, missing, update staged or problems.
- Each row shows icon, claimed publisher, active version, source, enabled entry count, status and problem count. Treat guest text as untrusted plain text.
- The detail header shows package ID, installation, active digest, full digest copy, execution class and Show in app. Include a persistent Disable here action.
- The Entries page shows an app selector, per-app master switch, entry switches, role, actual compatibility, dependencies and required access.
- Other app rows show last-known state with timestamp. Changes for another app must pass that app's policy and consent path. Offline means pending, never implied success.
- Distinguish installed, allowed, enabled, running, suspended, unavailable and failed. Show desired and effective states separately during transitions.
- Selecting an entry reveals placements, command bindings, disabled reasons, current panel choices, Restore built-in and a focused next action such as Open panel.
- Narrow windows use list, detail and review views with Back restoring focus, query and scroll. The empty view explains local offline installation.
- Problems includes missing references from open documents. Show affected uses and exact required content. Locate invokes the same verifier.

### Installation, access and recovery

- Stage a chosen or dropped .craftplugin as immutable bytes. Verify archive limits, manifest, identity, compatibility and available runtime without running guest code.
- Same digest opens its existing details. Same claimed ID with different content opens a side-by-side comparison. Never overwrite the active package silently.
- A URL requires a fresh human action in the host. Show origin, redirect result, size, progress and Cancel. Apply H/ui.md:32–35. No guest networking or unattended updates.
- Review shows app, actual execution mode, source, verification status, digest, entry, actions, data scope, duration and changes since the last decision.
- Generate reasons from resolved host operations. Label author explanations separately. Optional access starts off. Required denial leaves that entry inactive.
- Offer Cancel, Install disabled and Install and enable selected. Focus Cancel initially. Ignore inherited keypresses. Keep the underlying interface inert.
- Block injected app actions and guest automation. Preserve trusted platform accessibility actions. No guest content in the consent subtree.
- Bind approval to exact app, profile, installation, digest, entry, runtime, rights and grant epoch. Recheck on activation. Never infer approval from Developer mode.
- Permissions lists active resources and optional rights. Revoke one right or all. Invalidate its epoch before cancelling jobs, captures, subscriptions and affected registrations.
- Versions shows staged versus active content, changed rights, incompatible documents and rollback. Require exact valid approval before switching. Keep pinned instances available.
- If activation fails keep the previous working binding. Leave the failed candidate inert with a step-specific error and Retry. Never silently migrate document state.
- Remove from this app releases its reference only. Explain retained document pins, shared bytes and local preferences. Offer separate confirmed deletion of unused data.
- Subscribe before reading the initial snapshot. Use operation ID and expected revision for all changes. On gaps reread state. A delayed completion updates its own entry only.

### Diagnostics and development

- Diagnostics groups errors by stage, entry, version and time. Show recovery steps, last success, retry, disable, restart isolated worker and open affected panel.
- Keep bounded redacted logs with severity and source filters. Hide paths, document values, raw text and credentials. Copy a user-reviewed report locally.
- Resources shows measured guest CPU, memory, GPU reservations, last turn, queue depth, skipped frames, outstanding jobs and limit reason. Mark unavailable measurements unknown.
- Developer mode enables local development bundles, manual reload and an opt-in file watcher. Stage a complete new digest before retiring a working instance.
- Reload checks access again, closes stale scopes and restores compatible view preferences only. A failed reload leaves the previous digest running.
- The inspector shows validated node keys, layout, theme roles, semantics, projection versions, event sequences, receipts, rejection reasons and turn cost.
- Limit inspection to the selected development entry. Exclude trusted flows, other providers and private content. Allow replay with synthetic data only.

## Proposed release tests

Use [WCAG 2.2](https://www.w3.org/TR/WCAG22/), [AccessKit](https://accesskit.dev/how-it-works/), H/ui.md:89 and H/pair/drawing.md:239–271 as the baseline.
These are acceptance criteria. All actual host results remain unverified.

1. For every actionable widget and hit target assert a unique semantic ID, role, name starting with visible label, bounds, state, value, actions and current shortcut where applicable.
2. Exercise native screen readers on each supported OS and the browser bridge separately. Verify focus, selection, invalid state, editable text, announcements and action results.
3. On failed accessibility bridge attachment withhold the affected offer. Never treat an AccessKit dependency as proof of a connected reader.
4. Verify Tab and reverse Tab enter and leave composites, arrows move the lead, F6 cycles panes, Enter activates and Escape returns focus. Test both dock and float.
5. Invoke each pointer action by keyboard and assistive action. Provide a single-pointer alternative to dragging. Test Menu key and Shift+F10 on a virtual row.
6. With a review modal open, assert zero underlying actions from keyboard, pointer, automation or stale focused controls. Verify accessible Cancel still works.
7. Require text contrast at least 4.5 to 1 and meaningful controls and focus at least 3 to 1 in light, dark and high contrast. Never rely solely on hue.
8. Test targets at least 24 logical points across or equivalent safe spacing. Require larger effective touch targets for thin handles without ambiguous hit order.
9. At 100%, 125%, 150% and 200% scale, move a float across displays mid-edit. Recompute text, hits and caret. Require mapping error under one physical pixel.
10. Double text size in a narrow pane. Require readable labels, reachable actions and no clipped focus. Reflow controls before allowing horizontal scrolling.
11. Test Arabic and Hebrew with embedded Latin IDs, CJK and combining marks. Mirror chrome and traversal. Preserve document geometry, physical axes and authored text direction.
12. Resolve locale, language then package default. Reject missing required default messages. Test plurals, number and date formatting, bidirectional isolation and 2× pseudo-localized strings.
13. Switch locale during composition. Preserve selection and draft or cancel explicitly. A Japanese preedit sends no guest text, one commit sends one revision and Escape sends none.
14. Reduced motion stops decorative loops and completes transitions immediately. Meters expose a readable current value without announcing each tick.
15. Replay the archived cases plus duplicate keys, stale bases, wrong windows, forged handles, repeated presses, queue saturation, worker death and revoked grants. Require no unintended edit.
16. Exercise 100,000 items, End, sort, filter and deleted lead. Assert the stated turn counts, bounded resident pages and no activation of reused rows.
17. Keep all visible plugin rendering within 2 ms p95 and total UI plugin service within 4 ms p95 at 60 Hz. At 120 Hz target 1 ms and 2 ms respectively.
18. Require local echo by the next display frame p95 and eligible asynchronous correction within two frames p95. Count skipped and stale results separately.
19. Measure native versus plugin graph under identical edits. Target median ratio at most 1.2. Require no guest call, tessellation or resource upload on pure replay.
20. Start with a 1 MiB patch, one in flight, 5,000 live semantic nodes, 20,000 hit regions, 50,000 elements, 64 MiB images and 8 MiB uploads per frame per surface.
21. Bound scene paths to 400,000 verbs total, 20,000 per path, eight group levels, four clips and 16 gradient stops. Charge aggregate reservations across the package before decoding expansions.
22. Run simultaneous playback, audio, slider drags and shader rebuild. Reject UI-attributable audio underruns, unbounded queues and UI waits for guest, GPU or I/O.
23. Record app and library revisions, runtime, device, viewport, scale, cold and warm samples, bytes, calls, p50, p95, p99, missed frames and peak residency. Separate timing studies from deterministic correctness tests.
24. Reopen a saved workspace missing a provider, restore it, revoke it mid-drag and restart in safe mode. Require preserved layout, native recovery, no duplicate registrations and zero stale writes.
25. First prove generated glow, dock panel, appended section and opted-in Info replacement in EffectCraft and FilmCraft. Then prove one shared suggestions pane in WordCraft and DesignCraft. H/pair/queue.md:1.
