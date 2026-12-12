# Author challenge · what the plugin UI still cannot build

> Independent challenge to the earlier drafts. [Panel decisions](panels.md) resolve the alternatives, including renderer ownership, assistive input, time, draft isolation, placement and recovery. The backlog and proposed exceptions below are preserved as review evidence.

**Verdict: ISSUES.** The direction holds: host-rendered snapshots, semantic actions, a trusted consent path and user-chosen panel replacement. Five rounds of hard cases found **four contradictions to settle before any plugin panel ships** and **nine missing primitives**. Most gaps have one root: the guest sits inside loops that run at pointer, scroll or frame rate. The fixes are small data shapes the host evaluates, not more guest power.

This note challenges [ADR 0002](../../decisions/0002-portable-plugin-kit.md), [SDK.md](../SDK.md), [ui.md](../ui.md), [interaction.md](interaction.md) and [queue.md](queue.md) against the craft-ui code. It does not repeat the pixel, format or export findings in [board.md](board.md), [formats.md](formats.md) and [checks.md](checks.md).

## 0. Method, revisions and limits

- Read-only. Nothing was built, run, launched or measured. No subagents. No GPL or vendor SDK source was opened.
- plugins-home HEAD was `350bae73` with `docs/redesign/pair/` untracked (the brief names `c3437947`). EffectCraft (EC) `c365cc90`, FilmCraft (FC) `05825bc0`. craft-libs study revision `10b2df65` (12 Dec 2026); EC locks `842aedc3`, FC locks `51ae85bc` (both 11 Dec 2026).
- Marks: **[C]** read in code at the named revision, **[D]** read in a craft-libs doc at `10b2df65`, **[P]** proposed here, **[W]** public page found by web search.
- **Web limit.** I had search only, with no direct page fetch. Every [W] claim rests on the search summary of a first-party page. Each link needs one direct read before it is quoted as fact. The LSP page returned topic titles only and is cited as a pointer.
- Performance probes below are counts and relations, never timings. No probe has run.

## 1. Facts that change the plan

| # | Fact | Where | Consequence |
|---|---|---|---|
| G1 | Both apps already host the framework dock. Every panel is `PanelSpec::host_body()`: the app's own egui code. | [C] EC `crates/ui-egui/src/dock_ui.rs:653-671,709`; FC `crates/ui-egui/src/dock_ui.rs:62-84,541` | A plugin panel would be the **first framework-rendered panel body in either app**. Tab, Escape and edit chords follow different rules for a framework stop and for an app widget [D `craft-framework.md` §2.2]. The first proof must cross that boundary on purpose. |
| G2 | The dock model already expects plug-in panels. `Workspace::reconcile` moves panels "not registered now (plug-ins, on-demand or numbered panels)" to `hidden` with their location and brings them back once registered. `MAX_PANELS` is 4096. | [C] craft-libs `crates/behavior/src/dock/workspace.rs:489-501`, `dock/limits.rs:10`; present at both app pins | Additive panels need no new dock mechanism. They need a **stable, copyable panel key**. |
| G3 | The panel key is a closed `Copy` enum saved with serde. EC has `ScriptPanel(u32)` and `Viewer(u32)`; `id()` is the `Debug` text and `from_name` matches **titles** over `ALL`. FC has `Bin(u32)`, which is "never saved". | [C] EC `crates/ui-egui/src/dock.rs:16-57,137-150`; FC `crates/ui-egui/src/dock.rs:12-46,295,430` | A session counter cannot key a plugin panel: workspaces are saved and can move between machines. A title match would let a plugin capture a panel name, as [interaction.md](interaction.md) N5 found for effects. |
| G4 | Automation can answer any dialog on the app's `DialogHost`: `ui.dialog.confirm {dialog, choice}`. Automation can also inject clicks, keys and **file drops**. A pass that carries injected input is detectable. | [C] craft-libs `crates/automation/src/dialogs.rs:86-94`; `crates/ui-contract/src/runtime/windows/host.rs:144,179,217` (`inject_click`, `injected_files`, `injected_pass`) | A consent sheet built as an ordinary framework dialog is confirmable by an agent. The framework already holds the tool to refuse: `WindowHost::injected_pass`. |
| G5 | The framework's raster display reads **8-bit sRGBA premultiplied** tiles with a damage rectangle and a power-of-two factor. | [C] craft-libs `crates/ui-canvas/src/canvas/raster_source.rs:74-95` | A plugin preview pane can ride this path today for SDR. HDR or wide-gamut preview needs the GPU canvas surface, which is "next" [D §9.3]; EC's lockfile has no `craft-gpu` package. |
| G6 | The canvas tool contract is host code called each pass: `press`, `drag`, `release`, `hover`, `cancel(CancelReason)`, `paint`, `cursor`, `regions`, `claims`. Pen readings carry pressure, tilt, rotation, eraser and wheel; the queue keeps at most 4096 readings between passes. | [C] craft-libs `crates/ui-canvas/src/canvas/tool.rs:874-990`; `crates/behavior/src/press.rs:95-113`; `crates/ui-contract/src/runtime/pen.rs:9` | One host-side `CanvasTool` can front every guest tool. The guest can never be called from `hover` or `paint`. |
| G7 | Raw painting is limited to "allowlisted" content painters. Data colours go through `data_shapes`; `Draw` keeps keyed meshes and textures (`kept_mesh<K>`, `cached_texture<K>`). | [C] craft-libs `crates/ui-contract/src/primitives/content.rs:25-38`, `contract/mod.rs:593`, `primitives/draw.rs:778,994`, `primitives/kit.rs:993` | The display list should map to these calls and to nothing lower. |
| G8 | Thirteen lockfiles pin thirteen different craft-libs revisions. EC also locks 21 media crates at `33be3562`. One symbol I checked differs between the pair: `leftover_events` is absent at `842aedc3` and present at `51ae85bc`. | [C] each app's `Cargo.lock` at the heads in the workspace; `git grep` at both pins | "Shared renderer" can only mean shared **source built against each pin**. It needs a compile matrix as a gate (§6 B0). |
| G9 | The library ships components that [ui.md](../ui.md) does not name: `NodeGraph`, `FindingsList`, `Inspector`, `ParamDialog` with a Preview check box, `LevelMeter`, `Table`. A memoized view replays its last run when its props key is unchanged. Out-of-view content is absent from the access tree. | [D] `components-index.md` rows 71, 129, 131, 132, 195, 214; `craft-framework.md` §3.6 | The surface vocabulary should name these components, and patches should carry a revision per subtree so the host can memoize. |

## 2. Five rounds of "but what about…?"

Verdict column: **No** = impossible under the current drafts, **Clumsy** = possible but slow, fragile or hostile to the author, **Gap** = the drafts are silent.

### Round 1 · the author

| Case | What the user does | Verdict and where it breaks | Needs |
|---|---|---|---|
| A1 Ease library and stagger tool (EC) | Picks an ease for the selected keys, or offsets twelve layers by three frames each | **No.** [interaction.md](interaction.md) N12 refuses any guest-supplied time and says the guest never sees keyframe times. An ease is a statement about a segment's duration. A stagger is a time delta. | Relative time (§3 S9) |
| A2 Rig controller panel | One slider drives 40 properties on 12 layers | **Clumsy.** Each pointer move is a guest call, a decoded view and 40 host edits through the gesture ledger. The shared 4 ms servicing ceiling in [ui.md](../ui.md) is spent on encoding. | Host-evaluated blend (S3) |
| A3 Transcript cut panel (FC `PanelKind::Text`) | Selects words in a three-hour transcript and deletes them as ripple cuts | **No** with a bounded snapshot: tens of thousands of rows cannot be one view. Selection by range also has no shape. | Windowed collection (S4), range proposal already in [queue.md](queue.md) "Scoped edits" |
| A4 Scopes replacement (`PanelKind::LumetriScopes`, in both enums) | Watches a vectorscope during playback | **Clumsy.** A display list re-sent per frame carries 100k points as control records. [ui.md](../ui.md) forbids pixels in widget messages but gives plots no typed buffer. | `Series` and image marks (S5), drop-oldest tap |
| A5 Paint or roto tool | Paints with a pressure pen | **No** at pointer rate. A stroke the user sees only after the guest answers is unusable. | Host-drawn echo (S6) |
| A6 Node-based look builder | Wires 2,000 nodes in a panel | **Gap.** `NodeGraph` exists [G9] but is not in the vocabulary. A canvas of raw marks would lose its access nodes and wire dragging. | Name the component; window by viewport (S4) |
| A7 Panel plus tool plus effect in one package | A tool reads brush settings chosen in the package's panel | **No.** [SDK.md](../SDK.md) forbids linking entries' memories, storage or messages. | Host-held options (S8) |
| A8 Copy and paste of the plugin's own data | Copies an ease or a node group and pastes it in another project | **Gap.** Neither draft mentions the clipboard. Only typed drag payloads exist. | Typed clipboard (S7) |
| A9 Help link | Clicks "Documentation" | **Gap.** `Cx::open_url` opens `http`, `https` and `mailto` [D §2.2]. A runtime-built URL is a data exit through the query string. | Manifest-only link targets (S7) |

### Round 2 · the designer

| Case | Verdict and where it breaks | Needs |
|---|---|---|
| D1 Replace Effect Controls and keep it useful | **No** as "swap the body". The built-in body owns the stopwatch, the pick session (`fx_pick_session`), the layer lock (`effect_controls_lock`, EC `dock_ui.rs:680-690`) and automation ids such as `effectControls.prop.<uid>.stopwatch`. Commands and agents that target them would hit nothing. | Replace slot with obligations (S1) |
| D2 Seventeen themes, 28 mode variants, two contrast levels, two sizes | **Gap.** The display list has no colour vocabulary. A literal guest colour cannot follow a theme or the contrast pass [D §5.1, §5.7.3]. | Token inks (S5) |
| D3 Text size 1.33×, Compact and Comfortable, right-to-left | **Gap.** Glyph runs with pixel sizes overflow. Chrome mirrors but sliders, number fields and plots must not [D §7.1]. | Text by role; a `mirrors` flag per canvas layer (S5) |
| D4 The panel in an iconic column, a flyout and a floating OS window | **Gap.** `PanelSpec` needs an icon, `SizeLimits`, `DockHeights` and `FlyoutHeight` [D `ui-docking.md`]. The manifest declares none. A floating OS window is its own pass; Wayland has no native float. | Static panel spec in the manifest (S1) |
| D5 Animated panel content | **Clumsy.** A guest tick per frame breaks "idle surfaces make zero guest calls" and ignores reduced motion. | Host-interpolated transitions between two snapshots; no frame tick (§5) |
| D6 A replaced panel that looks like a host trust prompt | **Gap.** Canvas marks can draw anything. | Host-drawn provider strip that marks cannot cover (S1); trusted sheets are app-modal only (S2) |

### Round 3 · the accessibility user

| Case | Verdict and where it breaks | Needs |
|---|---|---|
| X1 A screen-reader user approves a plugin | **Contradiction.** [interaction.md](interaction.md) §2.5 drops synthetic events on trusted surfaces. An assistive-technology activation is an action request, not a pointer event. Refusing it locks these users out. Accepting everything admits the agent. | Split by source (S2) |
| X2 A slow user fills a plugin form | **Over-constraint.** [SDK.md](../SDK.md) gives a user wait "a bounded lease". If the form dies with the lease, that is a time limit the user cannot extend [W WCAG 2.2.1]. | The lease covers resources, never the user's draft (§4 O2) |
| X3 A canvas with 5,000 objects | **Gap.** "Semantic children" for every drawn object floods the tree. The framework itself keeps out-of-view content out of the tree [G9]. | Semantic windowing with position and total (S4, S5) [W APG] |
| X4 Small handles | **Gap.** Guest hit regions have no minimum. The library has `size.hit.grab` for WCAG 2.5.8 [D Appendix A]. | Host enforces the minimum or refuses (S5) |
| X5 Strobing thumbnails; announcement floods | **Gap.** An autoplaying preview of a strobe effect can flash more than three times a second [W 2.3.1]. Guest `live` text has no rate bound. | Thumbnails are still unless focused or hovered and stay still under reduced motion; announcements are coalesced and counted |
| X6 Deceptive names | **Gap.** A guest label with bidirectional override characters can read as a host control [W UTR #36]. An access name that differs from the visible label misleads speech users. | Host derives `name` from the visible label; guest text is sanitized (S2) |
| X7 Free-form strokes by keyboard | **Limit.** No numeric alternative exists for a painted path. | Declare `essential_path` with a reason. Any resulting geometry must be editable numerically afterwards. |

### Round 4 · the system maintainer

| Case | Verdict and where it breaks | Needs |
|---|---|---|
| M1 One renderer for thirteen pins | **Contradiction.** [interaction.md](interaction.md) §2.4 says the kit UI crate has no toolkit dependency and each adapter renders. The owner's direction is one shared trusted craft-ui renderer. Both cannot be the plan [G8]. | Decide first (B0) |
| M2 Workspace files that name plugin panels | **Gap** [G3]. Uninstalled plugins leave hidden entries; `reconcile` drops the oldest unregistered past 4096, which is acceptable. | Content-derived slot (S1) |
| M3 Upstream renames or removes a replaced panel | **Gap.** A replacement bound to `PanelKind::Info` breaks on an enum change. | Adapter-owned `ReplaceSlotId` with a version (S1) |
| M4 A replaced panel that fails every time it opens | **Gap.** "Built-in recovery" has no trigger rule. | Pause after a counted number of failed first views; the user's choice stays recorded (S1) |
| M5 Craft rule 14: panels change state only through commands, so automation can do all a panel does | **Tension, both ways.** Semantic actions give automation parity for free. But "only users enable replacement" is deliberately not a command. | Record the departure from the SHOULD in the PR. Restore-built-in **is** a command, because it only lowers authority. |
| M6 Whose frame hitch is it? | **Gap.** No per-surface attribution. | Count view runs, guest calls and decoded bytes per surface per pass (S10) |
| M7 Shortcuts scoped to a replaced panel | **Gap.** FC gives panels a `CommandScope` (FC `dock_ui.rs:77-79`). Scoped built-in commands would act on a hidden body. | Scoped commands of a replaced slot are disabled with a reason unless the slot lists them as obligations |

### Round 5 · the near-native performance engineer

| Case | Verdict and where it breaks | Needs |
|---|---|---|
| P1 Slider drag with a linked limit | **Clumsy.** [ui.md](../ui.md) asks for "one bounded pure derivation" but does not say who runs it. If the guest runs it, every sample is a round trip. | Closed rule table run by the host (S3) |
| P2 Type-to-filter over 10,000 rows | **Clumsy.** A guest call per keystroke. | `Filter::Host(field)` (S4) |
| P3 Hover highlight and drop validity | **No** at pointer rate with a guest in the loop [G6]. | Hover styles and accepted payload kinds are declared ahead; the guest validates on drop only (S5) |
| P4 Panel open on a cold module | **Gap.** Compile and instantiate must not block a pass. | The first view is static manifest data; zero guest instances at first paint (S1) |
| P5 Patches | **Gap.** Without a revision per subtree the host cannot key a memoized view and re-runs the tree [G9]. | Keyed patch with subtree revisions (S10) |
| P6 Preview pane | **Clumsy** for HDR [G5]. | State the limit: SDR through `RasterSource` now; HDR waits for the GPU surface |

## 3. The smallest orthogonal additions

Ten shapes. Signatures show ownership and are not claims that they compile. Names are ours.

**S1 · Surface slot and replace slot.** One mechanism serves an added panel and a replaced body.

```rust
pub struct SurfaceSlot(u64);
pub enum BodyProvider { BuiltIn, Plugin { slot: SurfaceSlot, digest: ContentId, schema: u16 } }
pub struct ReplaceSlot { id: ReplaceSlotId, version: u16, obligations: &'static [Obligation] }
pub enum Obligation { Command(CommandId), AutomationPrefix(&'static str), PickSession, Drop(PayloadKind) }
pub struct PanelFacts { title_key: MsgKey, icon: AssetRef, limits: SizeLimits, heights: DockHeights, flyout: FlyoutHeight, first_view: View }
```

- `SurfaceSlot` is the first eight bytes of SHA-256 over a fixed tag, package id, entry id and surface id. It is `Copy`, hashable, serde-stable and the same on every machine. A collision refuses the second surface. Each app adds one variant, `PanelKind::Plugin(SurfaceSlot)`, and one arm in `DockPanels::body`.
- Replacement swaps the **body provider** of an existing panel key. The dock key, tab, place in every workspace, header, lock and panel menu stay the host's. Resetting a workspace therefore never changes the provider, and restoring the built-in never moves a panel.
- The adapter lists replaceable slots by hand. The default list is empty. Never the document canvas, a viewer or monitor, the timeline, the Plugins window, Preferences, pickers or any trusted sheet.
- An obligation the replacement does not declare is served by a **peek**: the host shows the built-in body in that group until the command ends. Built-in automation ids of a replaced slot answer "replaced by ‹provider›" with the restore command's id. They never resolve to a guest control.
- Recovery ladder, all host-drawn: a first row in the panel menu through `DockPanels::panel_rows`; a Window menu row; the command `plugins.restoreBuiltInPanels`; safe mode; automatic pause after three consecutive failed first views.
- *Alternatives.* A session counter like EC `ScriptPanel(u32)`: rejected, the key dies with the session [G3]. A string key: rejected, the key type is `Copy`. A new panel key for the replacement: rejected, every saved workspace would lose the panel's place.
- *Evidence.* A browser that lets an extension take over a page asks the user on first use and offers a one-step return to the previous setting [W [Mozilla](https://support.mozilla.org/en-US/kb/extension-changed-my-new-tab-page)]. A diagnostic mode turns off extensions, themes and layout changes together and restores them on exit [W [Mozilla](https://support.mozilla.org/en-US/kb/diagnose-firefox-issues-using-troubleshoot-mode)]. A workspace reset returns panels to the saved layout [W [Adobe](https://helpx.adobe.com/premiere/desktop/get-started/tour-the-workspace/change-create-reset-workspaces.html)]. A host keeps its own parameter view beside a plugin's editor [W [Apple](https://support.apple.com/guide/logicpro/work-in-the-plug-in-window-lgcpbc21a1fd/mac)].

**S2 · Trusted surface class and input source.**

```rust
pub enum InputSource { WindowSystem, AssistiveAction, Injected, Guest }
pub enum Principal { User, Automation { roots: RootSet }, Guest { binding: BindingId } }
```

- A trusted sheet is not registered on the app's automatable `DialogHost` [G4]. It is absent from `ui.inspect`. It sets `FrameInput::app_modal`, so floated plugin windows go inert. It ignores every press and key in a pass where `WindowHost::injected_pass()` is true and writes one local log line.
- It **accepts** platform accessibility action requests. Input that arrives through the operating system, including an OS-level agent, is the user's input. That boundary belongs in [isolation.md](../isolation.md) as a stated limit.
- A semantic action carries its principal. An automation principal can drive any plugin surface (rule 14 parity) but cannot mint a user gesture: no picker, no consent, no replacement, no handle from an injected file drop.
- The host derives each access `name` from the visible label. Guest text loses bidirectional overrides and invisible format characters and is length-capped before display [W [UTR #36](https://www.unicode.org/reports/tr36/tr36-15.html)].
- *Alternative.* An OS-native dialog is immune to in-app injection by construction but cannot show a permission diff, is weaker for assistive technology and does not exist on the web. Rejected, but its immunity is the property the tests must show.

**S3 · Host-evaluated rules and bindings.** This removes the guest from pointer-rate loops.

```rust
pub enum Bind { Param(ParamId), Option(OptionId), Draft(FieldKey), Host(HostTopic) }
pub struct Cmp { lhs: Bind, op: CmpOp, rhs: Scalar }
pub struct Rule { any_of: Vec<Vec<Cmp>>, then: Effect }
pub enum Effect { Hide(NodeKey), Disable(NodeKey), ClampMax(ParamId, Bind), ClampMin(ParamId, Bind) }
pub struct Blend { driver: ParamId, stops: Vec<(Scalar, Vec<(ParamId, Value)>)>, curve: BlendCurve }
```

- Rules are data: an OR of ANDs of comparisons. No expressions, functions, loops or strings to parse. `HostTopic` is a closed list (playhead timecode, selection label, job progress, meter level), which is what keeps a clock or progress panel at zero guest calls.
- `Blend` interpolates stored value sets as one control moves. All driven parameters change inside one gesture mark and one undo step.
- Anything a rule cannot say is a guest round trip at commit, or a coalesced "latest" call. **Stop rule:** the first request for an expression language is refused.
- *Evidence.* A node-based 3D tool declares hide and disable conditions as brace groups of comparisons, ANDed inside a group and ORed across groups, with no expression functions allowed [W [SideFX](https://www.sidefx.com/docs/houdini/ref/windows/optype.html)]. A motion tool's rig drives many parameters from one widget by interpolating recorded snapshots, and a parameter belongs to one widget [W [Apple](https://support.apple.com/guide/motion/how-does-rigging-work-motn13f20579/mac)]. The rejected alternative is scripted expressions, which that manual itself flags as slower and a security risk from unknown authors [W [Blender](https://docs.blender.org/manual/en/latest/animation/drivers/drivers_panel.html)].

**S4 · Windowed collection.**

```rust
pub struct Collection { key: NodeKey, count: Count, estimate: RowSize, columns: Vec<Column>, filter: Filter, select: SelectModel }
pub enum Count { Exact(u64), AtLeast(u64) }
pub enum Filter { None, Host { field: ColumnId }, Guest }
pub struct RowsRequest { collection: NodeKey, range: Range<u64>, view: ViewRev }
pub struct RowPage { range: Range<u64>, rows: Vec<Row>, view: ViewRev }
```

- The host asks only for the rows its collection reports in view, plus overscan, and keeps a keyed cache under a byte budget. Unanswered rows draw as skeletons at the estimate. Selection is by key and by key range.
- Each built row exposes its position and the total, which is the desktop form of the APG large-grid rule [W [APG](https://www.w3.org/WAI/ARIA/apg/practices/grid-and-table-properties/)]. Lazy detail on demand follows the resolve idea in editor protocols [W [LSP 3.17](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/), titles only].
- The same request serves `Table`, `FindingsList`, a tile grid and `NodeGraph` (range becomes a viewport rectangle).

**S5 · Canvas display list with token inks.**

```rust
pub enum Ink { Token(TokenRole), Data(TaggedColor) }
pub enum Mark {
    Path { key: MarkKey, path: PathRef, ink: Ink, stroke: StrokeRole },
    Text { key: MarkKey, role: TextRole, run: MsgOrData, at: Point },
    Image { key: MarkKey, handle: ImageHandle, rect: Rect },
    Series { key: MarkKey, buffer: SpanRef, layout: SeriesLayout, ink: Ink },
}
pub struct Region { key: MarkKey, shape: Shape, cursor: CursorRole, hover: HoverStyle, accepts: Vec<PayloadKind>, semantic: SemanticNode }
pub struct Layer { marks: Vec<Mark>, regions: Vec<Region>, mirrors: bool, space: CanvasSpace }
```

- Chrome-like ink is a token role. Data ink is a tagged colour drawn through the data path, so the Disabled look dims it [G7]. The host draws overlay strokes on their halo and picks the text ink on a data fill, so contrast is the host's job.
- Text is sized by role. `Series` reads a typed byte span, never JSON, and the host reduces it to one minimum and maximum per pixel column.
- A `Region` without a `semantic` node is invalid. Regions under the grab minimum are inflated, or refused when they would overlap. Above a declared count the layer must name a navigation order and expose position and total.
- **Stop rule:** no shader, mesh program, font file or blend-mode list. A mark kind is added only when two hosts need it.

**S6 · Host-drawn echo for tools.**

```rust
pub enum Echo { Handle(PointSpace), Band(BandShape), Stroke { tip: Tip, ink: Ink }, None }
pub struct ToolFacts { takes: Buttons, echo: Echo, cursor: CursorRole, autoscrolls: bool, essential_path: Option<MsgKey> }
```

One host `CanvasTool` implementation reads `ToolFacts`, draws the echo in `paint` and the cursor in `cursor`, and forwards ordered sample chunks. The guest's answer replaces the echo. If credits run out the draft is cancelled, as [ui.md](../ui.md) already says.

**S7 · Typed clipboard, drops and links.**

```rust
pub struct Payload { kind: PayloadKind, bytes: Bytes, text: Option<String> }
pub enum LinkTarget { Manifest(u16) }
```

Copy runs only when the host routes a user's copy to the focused surface. Paste delivers only kinds the surface declared, and only from a user's paste. A dropped file mints a scoped handle only in a pass that is not injected [G4]. A link opens a URL listed in the manifest, shown on the consent sheet, never one built at run time. The web platform draws the same line: clipboard reads are tied to user interaction with a paste control [W [W3C](https://www.w3.org/TR/clipboard-apis/)].

**S8 · Host-held options.** A package declares one `options` schema. The host stores values per workspace. Each entry declares which options it reads and writes, and the consent sheet shows it. A panel writes brush size, the tool reads it, and no guest memory is linked. The library's options-bar cells [D §9.5 step 3] render the same schema for free.

**S9 · Relative time for motion entries.** Replace "the guest never sees keyframe times" with "the guest never sees or supplies an absolute time".

```rust
pub struct Segment { from: KeyRef, to: KeyRef, span: Rational, domain: TimeDomain, ease: Ease }
pub enum MotionStep { SetEase(KeyRef, KeyRef, Ease), ShiftKeys(Vec<KeyRef>, Rational), InsertKey { after: KeyRef, fraction: Rational, value: Value } }
```

`TimeDomain` is an opaque host token. FC still maps through `Track::effect_time_at`; the guest sees spans and order only. This is how the reference tools present easing: influence and speed are properties of a keyframe's neighbourhood, while spacing on the ruler sets timing [W [Adobe](https://helpx.adobe.com/after-effects/using/keyframe-interpolation.html)].

**S10 · Keyed patch with subtree revisions and counters.**

```rust
pub struct ViewPatch { surface: SurfaceKey, base: ViewRev, next: ViewRev, ops: Vec<PatchOp> }
pub enum PatchOp { Put { key: NodeKey, node: Node, rev: u32 }, Remove(NodeKey), Reorder { parent: NodeKey, keys: Vec<NodeKey> } }
pub struct SurfaceCounters { guest_calls: u32, view_runs: u32, decoded_bytes: u64, rows_built: u32 }
```

A patch applies whole or not at all against `base` [W [RFC 6902](https://www.rfc-editor.org/rfc/rfc6902.html) error handling]. The host shows each keyed container as a memoized view whose props are the node and its revision. The counters are the unit every performance probe reads.

## 4. Over-constraints to relax, and constraints to add

| # | Today | Change |
|---|---|---|
| O1 | N12: any guest time is refused | Refuse absolute time only (S9). Without this, eases, staggers and beat tools cannot exist. |
| O2 | A user wait has a bounded lease | The lease bounds held resources. The user's typed draft outlives it. Confirm re-snapshots and revalidates; a stale target opens Review or Discard with the input intact. |
| O3 | Entries cannot share anything | Keep it for memory and rights. Add host-held options (S8). |
| O4 | [interaction.md](interaction.md) §2.5 drops all synthetic input on trusted sheets | Drop injected input only. Accept assistive actions (S2). |
| O5 | "First slice: declared-point handles only" | Keep as the first slice. Add one passive canvas (a `Series` plot) before any guest tool, because it proves inks, access and the tap without capture. |
| C1 | [interaction.md](interaction.md) §2.1 makes write-through with a mark the gesture norm | **Add three isolation rules.** The owner's direction is staged previews with no real undo until commit. A mark keeps history clean, but the project still changes. While a mark is open: autosave and recovery write the mark's base; observers and subscriptions receive no delta; export, copy and peers read the base. If a host cannot hold all three, it must use a draft overlay for plugin gestures. |
| C2 | Display-name fallbacks | No panel, command or effect lookup may match a plugin by title [G3]. |
| C3 | Subscriptions | A selection topic names only objects the binding may read. Otherwise the count and a kind are all it gets. |

## 5. Where to stop

Refuse these in the first design, with the reason recorded once:

- Guest egui, native widget pointers, child windows, webviews, HTML. *Direction.*
- Shaders, mesh programs or GPU callbacks in display lists. *Unbounded; ADR 0002 engine choice 5.*
- An expression language in rules or blends. *It turns a spec into a program.*
- Package fonts. *Parser attack surface and glyph spoofing of host UI.* Text uses host fonts by role.
- A guest tick per frame. *Breaks idle-is-zero.* Use host-interpolated transitions or a `HostTopic` bind.
- New widget kinds defined by a guest. Composition of the vocabulary plus a canvas is the creative surface.
- Replacing the document canvas, viewers, timeline, title bar, menu bar, Plugins window, Preferences or any trusted sheet.
- Replacement chosen per workspace. One choice per app profile.
- Messages between packages. Full-screen or second-display clean output from a plugin panel.
- HDR preview panes before the GPU canvas surface lands in the app's own lockfile.

## 6. Ordered backlog, each with its check

Each row is producer → independent checker. A row hands off only when its probe passes in the kit fixture **and** in each app's own kittest at that app's pins. Nothing below has run.

| ID · needs | Change | Probe that must pass | Stop case |
|---|---|---|---|
| **B0** · none | Settle M1: where the renderer source lives and what "shared" means. Options: (a) in craft-libs beside `craft-ui-patterns`, upstream-owned, which the fork cannot push; (b) one kit crate built against each app's pin; (c) a toolkit trait the adapters implement. Kit writer → craft-libs reader. | Compile-only matrix: the one renderer source builds against `842aedc3` and `51ae85bc` with each app's egui fork check still passing. A fixture corpus of wire snapshots produces the same semantic tree dump in both. An unknown node kind renders its declared fallback row. | If one source cannot build against both pins without `cfg` per app, choose (c) and count the renderer in the adapter budget. No shim that hides a pin difference. |
| **B1** · B0 | Trusted surface class, input source and principal (S2). Authority reviewer checks. | `ui.dialog.confirm` on the consent sheet answers "no such dialog". `ui.click` on the Enable rectangle changes nothing and logs once. A `WindowInput::Dropped` session cannot enable anything. A screen-reader activation enables it (recorded as a separate assistive-technology check). | Any automation path that enables an entry stops all UI work. |
| **B2** · B1 | Additive panel: `SurfaceSlot`, `PanelFacts`, static first view (S1). UI writer → workspace reviewer. | The panel paints with **zero** guest instances. Disable moves it to `hidden`; enable returns it to the same group and tab index. A workspace saved in one profile opens in an empty profile with the same slot. Tab and F6 pass through it between two `host_body` panels in visual order. A plugin titled like a built-in panel is not found by `PanelKind::from_name`. | FC's "bins are never saved" filter must not drop plugin slots. If the framework body and the app style disagree visibly, fix the renderer, not the app. |
| **B3** · B2 | Keyed patches, subtree revisions, counters (S10). Kit writer → performance reviewer. | With input stopped: `guest_calls` and `view_runs` are 0 over 100 passes. Changing one of 500 rows re-runs one subtree. A patch against a stale `base` changes nothing. The reducer orderings in [ui.md](../ui.md) "Evidence" still converge. | If memoization needs guest-visible ids beyond keys, the design is wrong. |
| **B4** · B3 | Rules, binds, blend, options (S3, S8). Kit writer → accessibility operator. | A 200-sample slider drag with a linked clamp makes 0 guest calls and one undo step. A blend over 40 parameters makes 0 guest calls per sample. Keyboard, pointer, assistive action and automation produce the same saved delta. A rule that names an undeclared parameter fails `craft-ext check`. | First expression request: refuse and record. |
| **B5** · B2, EC mark and revert from [interaction.md](interaction.md) §3 | Draft isolation rules (C1) in both hosts. Edit writer → recovery reviewer. | Force an autosave during an open mark: the recovery file equals the base. An observer entry subscribed to the target receives 0 deltas until commit and exactly one after. An export started during the mark reads the base. | A host that fails any of the three keeps plugin gestures on forms (`OnCommit`) only. |
| **B6** · B3 | Windowed collection (S4) mapped to `Table` and `FindingsList`. UI writer → accessibility operator. | Over 30,000 rows: `rows_built` never exceeds rows in view plus overscan. A reply with more rows than requested is refused whole. Host filter typing makes 0 guest calls. Each built row reports position and total. A selection survives a re-sort by key. | Guest filter is allowed only as "latest", never per keystroke. |
| **B7** · B1–B5 in both apps | Replacement of one low-obligation tool panel present in both enums (`Markers`), then one with real obligations. Adapter writer → independent app operator. | Only a real user activation in the Plugins window enables it. Header, lock and panel menu are unchanged. The first menu row restores the built-in in one step with no layout change. An undeclared command peeks the built-in body. A new digest keeps the previous body until approved. Three failed first views pause it and show the built-in. Safe mode shows built-ins. Old automation ids answer "replaced". | No replacement of Effect Controls until its obligation list is written and reviewed. |
| **B8** · B6 | Passive canvas: `Series`, `Image`, token inks (S5), fed by a drop-oldest tap. Then regions. Imaging reviewer checks. | Token dumps: zero literal chrome colours reach the painter across every theme variant. Tap frames dropped under load never delay playback. A region without a semantic node fails validation. Small regions are inflated to the grab minimum. | HDR input is refused with a reason, not tone-mapped silently. |
| **B9** · B5, B8 | Host tool with echo (S6); typed clipboard and drops (S7); relative time (S9). | A cancelled stroke leaves no marks and no history. The echo is drawn in the same pass as the sample. An injected file drop mints no handle. A paste of an undeclared kind delivers nothing. A guest step with an absolute time is refused; a `ShiftKeys` by three frames at 200% speed in FC lands where a host-made shift lands. | Free-form guest tools wait until [interaction.md](interaction.md) N1–N3 pass in both hosts. |

**Why this order.** B0 and B1 are cheap and decide everything after them. B2–B4 give authors a useful panel with no canvas and no replacement. B5 protects documents before any plugin gesture exists. Replacement (B7) comes before canvases because its risks are authority and recovery, which B1–B5 already cover, and because the owner asked for it by name.

## 7. Negative tests to keep as fixtures

| # | Setup | Expected |
|---|---|---|
| T1 | Agent calls `ui.dialog.confirm` with the consent sheet open | Error "no such dialog"; entry stays disabled; one local log line |
| T2 | Injected click at the Enable rectangle while a real pointer rests there | No change in that pass |
| T3 | Assistive-technology activation of Cancel, then of Enable | Both take effect |
| T4 | Plugin panel titled "Info" | Window menu, palette and `from_name` still open the built-in; the plugin shows a provider suffix |
| T5 | Two surfaces whose slots collide | Second surface refused at install with the reason |
| T6 | Workspace file names a slot whose package is not installed | Panel is hidden with its place; the file is not rewritten lossy; installing restores it |
| T7 | Replacement enabled, then the workspace is reset | Layout resets; provider unchanged |
| T8 | Replaced panel receives a host command it did not declare | Built-in body peeks; the command completes; the replacement returns |
| T9 | Replacement's package updated to a new digest | Previous digest keeps rendering; the new one waits for approval; if the old bytes are gone the built-in shows with a notice |
| T10 | Guest label containing a right-to-left override | Rendered and announced without the override |
| T11 | Form left open past its lease, then confirmed | Draft intact; targets revalidated; no silent discard |
| T12 | Rule references a parameter of another entry | Refused by `craft-ext check` and by the host validator |
| T13 | Guest sends 10,000 rows for a 40-row request | Whole page refused; the surface shows a scoped error row |
| T14 | Crash injected during an open gesture mark | Reopened document equals the pre-gesture state |
| T15 | Observer plugin and a write-through drag on the same target | Observer runs once, after commit |
| T16 | Link whose target is not in the manifest | Not rendered as a link; validation error |
| T17 | Preview thumbnail of a strobe effect, pointer elsewhere | Still frame; still frame under reduced motion even when hovered |
| T18 | Guest step `InsertKey` with an absolute time field | Refused as an unknown field |
| T19 | Display list with a literal colour on a `Text` mark | Refused; text takes a role or sits on a data fill with host-chosen ink |
| T20 | Automation drives a plugin panel button that opens a picker | Action refused for the automation principal with a stated reason |

## 8. Limits of this note

- The typed shapes are sketches. None was compiled. S3 and S5 need a schema pass against real author code before they are frozen even for the pair.
- I did not audit how each app's renderer evaluates parameters, so the draft overlay named in C1 is unpriced. The mark-and-revert path is priced in [interaction.md](interaction.md) §3.
- G8's symbol difference is one sample, not an API diff of the two pins.
- The assistive-technology boundary in S2 treats OS-level input as the user. An OS-level agent is outside what an in-app check can see.
- I checked two apps' dock code. The other eleven lockfiles list the library crates, but I did not read their dock integration.
- Public evidence supports interaction conventions only. It says nothing about any product's internals or about Craft compatibility.
