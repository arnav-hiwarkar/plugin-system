# Plugin UI

12 December 2026 · Design, not yet built · Chapter of `docs/system/`, under [the spine](00-spine.md)

Everything a plugin can put on screen in a Craft app, and how the host runs it. It uses the spine's words and builds on
the archived kit (`archive/pre-redesign-20261212` of `plugins-craft-extensions`: `crates/plugin-sdk/src/{ui,
viewer,wire}.rs`, `crates/plugin-host/src/panel.rs`, `crates/plugin-ui/`) and on
[research/ui-audit.md](research/ui-audit.md). Nothing here is built and no number was measured: numbers are design
limits the host enforces, or estimates ("est.") from the audit's cost model, one small turn ≈ 0.25 ms codec + 0.75 ms
guest + 0.5 ms apply ≈ 1.5 ms.

Words this chapter adds (all inside the spine's View and Tool shapes):

| Word | Meaning |
|---|---|
| View | An entry of the View shape, or the tree it builds |
| Mount | One live view in one slot in one window, with its own generation. A panel floated twice is two mounts |
| Turn | One session call that delivers input to a mount, runs `ui` and returns a reply |
| Node | One element of a view tree: a widget, a layout box or a canvas |
| Key | A node's stable identity inside its mount |
| Draft | An uncommitted value the host holds while the user drags or types |
| Projection | Read-only data a slot hands to a view (the instance's parameters, the selection summary, a frame tap) |

## 1. Model in one page

The plugin describes; the host draws with Craft UI. Guest code never runs on the UI thread and never paints.

```text
 plugin session actor (kit worker thread,               app UI thread (Craft UI, every frame)
 browser worker or helper process)
 ViewTurn{events, projections, pages} ──►               retained tree per mount (last accepted revision)
   pass 1: ui() sees the events, state changes          layout, paint, scroll, focus, caret, IME, hover,
   pass 2: ui() with no events builds the tree          tooltips, animation, accessibility, hit tests,
   SDK diffs it against the last acknowledged tree      local echo of drafts, cursors
 ◄── ViewReply{Same | Patch | Snapshot, pages, intents}  validated off-thread, swapped at a frame boundary
                                                        events with interest ──► queue ──► next turn
```

**What the plugin writes.** A struct that implements `View`. Its `ui` method calls builders on `Ui`; each call adds
a node and returns a response that reads this turn's events. This is the archived `Panel::ui` style
(`crates/plugin-sdk/src/ui.rs:10-12`), kept because it needs no callbacks across the boundary. `View` replaces
`Panel`; one trait serves every view kind (panel, inspector section, parameter editor, page in any host frame,
dialogs included, status item, lane, overlay).

```rust
pub trait View: Send + 'static {
    fn ui(&mut self, ui: &mut Ui<'_>);
}
```

**State lives in three places.** The plugin owns its `View` struct (model, query, selection, sort) for the life of
the mount. The host owns presentation state keyed by node key (scroll, expansion, focus, caret, preedit, column
widths, split ratio, drafts, loaded pages); bounded presentation preferences survive in the workspace. The app owns
the document, undo and selection. A widget showing a plugin value takes `&mut` to the field
(`ui.slider(&mut self.gain, 0.0..=4.0)`): the host shows a draft while the user edits and the SDK writes the
committed value into the field in the next turn. A widget bound to app data (`Bind::param`, `Bind::prop`) never
involves the plugin (section 2.7).

**Keys.** The default key is `(parent key, call site, occurrence)`: builders are `#[track_caller]`, so the SDK takes
file, line and column and counts repeats at that site under one parent. A label change never changes a key (fixes
archived bug UI-9, ids hashed from label text, `ui.rs:24-29`). Repeated content uses explicit keys:
`ui.each(items, |i| i.id, |ui, i| …)` or `.key(k)`; the developer inspector flags stateful siblings that share a call
site. Keys are 64-bit hashes on the wire; a duplicate in one mount rejects the reply. A key that changes kind,
parent, or is removed and re-added gets a fresh incarnation: its host state goes and its queued events are dropped.

**Events.** The host sends only events a node has interest in. Interest comes from what the last pass read: calling
`.clicked()` marks click interest, a `&mut` widget always has commit interest, a canvas declares pointer interest.
Other events are handled locally and cost nothing. Events arrive in order in the next turn.

**One or two passes per turn.** If the batch holds events, pass 1 runs `ui` with them visible (`&mut` widgets write
committed values, `.clicked()` is true) and its tree is discarded; pass 2 runs with no events and its tree is the
reply. Text that depends on a value edited further down is therefore always current. A turn without events runs one
pass. Never more than two.

| Re-runs `ui` (one turn per batch) | Never re-runs `ui` |
|---|---|
| An event with interest: click, commit, selection, activate, drop, menu pick, page request | Repaint, hover, focus moves, scrolling inside loaded pages |
| A watched projection changed (`ui.watch(Topic::Selection)`, document revision, the slot's own projection) | Resizing within a size class (`Compact` < 240 lp, `Regular`, `Wide` > 480 lp) |
| A timer it set fired (`ui.after(ms)`, `ui.every(ms)`, minimum 100 ms) | Theme, scale or locale change (host resolves tokens and messages) |
| `cx.views().invalidate(entry)` from another entry of the plugin | Tooltips, host animation, accessibility queries, measurement passes |
| A job or host call it started completed; a frame tap delivered (≤ declared rate) | Dock moves within one window |
| The size class changed and the view read `ui.size_class()` | |

**Threads and admission.** `ui` runs on the plugin's session actor (spine section 4). The app UI thread never waits:
it paints the last accepted tree and local drafts. Replies are decoded and validated on a kit worker and swapped at
the next frame boundary together with hit regions and accessibility nodes. One turn is in flight per mount. Motion
and latest-value updates coalesce by node and gesture; clicks, keys, text commits, Begin, End and Cancel never
coalesce and never cross a terminal event. Per mount: 256 queued records or 256 KiB, 16 terminal slots reserved,
16 active gestures; when full the host greys the mount's actions and shows Busy before refusing input. Cancel and
revoke use a fixed-size signal outside the queue. The UI turn budget is 50 ms wall; three overruns in a row suspend
the mount (section 7.3).

**Text.** Every visible string is a `Text`: `t!("msg.id", name = value)` from `locales/<tag>.toml`, or
`Text::data(s)` (user data, never translated, always bidi-isolated; `&str` converts to it). `ui.memo::<T>(key)`
keeps ≤ 16 KiB of presentation state per mount in the workspace, never document data.

### 1.1 Cost per interaction

Plugin calls per mount. Estimates assume 1.5 ms per small turn (est.).

| Interaction | Plugin calls | Host work |
|---|---|---|
| Idle visible panel, 10,000 repaints; hidden panel | 0 | Paints the retained tree; a hidden mount gets one turn on reveal if a watch changed |
| Hover, tooltip, focus ring, scroll inertia, theme switch | 0 | Local |
| Generated parameter slider, 240-sample drag | 0 UI calls | Draft and preview render through the processor's plan (compute, not UI); one transaction on release |
| Custom slider on a plugin field | 1 on release; `.live()`: Begin + ≤ 30/s + End | Draft echo every frame |
| Text field, 20 characters typed | 1 on commit (Enter or blur); `.on_change()`: ≤ 1 in flight, latest text | Caret, selection, IME, local undo |
| Search field | 1 per 150 ms typing pause, plus 1 on Enter | As text field |
| 100,000-row virtual list, 40 visible, 128-row pages | Pages 0-1 in the mount reply; 0 inside loaded cover; 1 per new page frontier; End: 1 (pages 780-781); full scan ≤ 781 | Page cache, anchors, focus pinning, skeletons |
| Same list from a host source (`ListSource::doc`) | 0 | Reads app data directly |
| Button click; static context menu pick | 1 | Press feedback, menu, keyboard |
| Canvas at 120 Hz with host animation, feeds or bound handles | 0 per frame | Animates declared properties |
| Canvas scene change; `request_frame(120)` | 1 per change; ≤ 120/s, one outstanding | Skips frames when the plugin is slow |
| Tool drag (`Samples::Latest`) | Begin + ≤ 1 in flight while moving + End | Handles and rubber band echo locally |
| Brush stroke (`Samples::All`) | Ordered sample chunks, ≤ 1 in flight | Host-drawn stroke echo |
| Frame-tap scope at 30 Hz | ≤ 30/s while playing; 0 paused or hidden | Drop-oldest; playback never waits |

### 1.2 Mount lifecycle

```text
Closed ── open / restore / slot shown ──► Mounting ── first valid reply ──► Live ◄── reveal ── Hidden
   ▲                                          │ fails                         │  └── hidden ──►
   └── close / entry off / revoked ◄── Suspended(why) [Retry] [Details] ◄─────┘ trap, 3 overruns, failed resync
```

The host-issued mount token binds profile, app, digest, entry, slot, workspace, window, document incarnation and
generation; the plugin sees only an opaque id, the slot id and the size class. Closing a mount drops the `View`, host
state, drafts, captures, popups, IME, pages and accessibility children together (section 13.1 item 1).

### 1.3 Data and edits from a view

A view runs in the session, so `ui.doc()` gives it the same `Doc` a command gets (spine section 6), under its
grants: synchronous reads, edits in a transaction (`ui.doc().transaction(label, |tx| …)`), one undo step. Prefer
watched topics (selection, document revision with changed ids, time, active document, tool, findings, app topics).

## 2. Parameters

A parameter struct with a derive is the main UI of every processor and of many commands and tools. The host builds
the inspector, keyframing, presets, undo, automation and dynamic visibility from it with zero UI calls. It replaces
the archived `params!` macro (`crates/plugin-sdk/src/typed.rs:437-481`) and keeps its readable type errors
(`#[diagnostic::on_unimplemented]`, `typed.rs:319-423`).

### 2.1 The derive

```rust
#[derive(Params)]
#[params(version = 2)]
pub struct GlowParams {
    #[param(range = 0.0..=4.0, default = 1.0)]
    pub strength: f32,
    #[param(unit = Unit::Px, range = 0.0..=2000.0, soft = 0.0..=200.0, default = 24.0)]
    pub radius: f32,
    #[param(default = Falloff::Smooth)]
    pub falloff: Falloff,
    #[param(show_if = eq(falloff, Falloff::Custom), editor = "falloff-editor")]
    pub curve: Curve,
    #[param(group = "colour")]
    pub tint: Colour,
    #[param(group = "colour", enable_if = not(eq(tint_mode, TintMode::Source)), why = t!("glow.tint_why"))]
    pub tint_amount: Percent,
    #[param(group = "colour")]
    pub tint_mode: TintMode,
    #[param(handle = point(Space::Layer))]
    pub centre: Point2,
}
```

The derive generates a schema (`ParamSchema`, written into the manifest so the host builds the inspector before any
code runs), typed ids (`GlowParams::RADIUS: ParamId<f32>`), a reader over the evaluated values the host passes to
`plan` and `run`, and a pure migration hook (`fn migrate(from: u32, values: &mut ValueMap)`).

| Attribute | Meaning |
|---|---|
| `id = "radius"` | Stable id, default the field name. Renaming a shipped id without `id` fails `craft-ext check` (it diffs against the previous schema) |
| `name`, `help` | Label and tooltip; default label from locale key `param.<id>` |
| `range`, `soft`, `step`, `precision`, `scale = Scale::Log` | Hard limits, slider span (typing may exceed `soft` up to `range`), keyboard step, digits, mapping |
| `unit`, `default` | Canonical unit (2.3), reset target |
| `group = "colour/advanced"`, `order` | Host section path and order. Default order is declaration order. Sections have a disclosure, group reset and search with group path |
| `show_if`, `enable_if`, `why`, `min_from`, `max_from`, `link` | Host-evaluated predicates, derived bounds and linked editing (2.5) |
| `static`, `expression`, `hidden` | Not animatable (numbers, angles, points, colours, gradients, curves animate by default); offer the app's expression affordance; saved and keyed but never shown |
| `editor = "entry-id"` | The package's `ui.param` entry draws the editor cell (2.8) |
| `handle = point(space)`, `radius(centre)`, `angle(centre)`, `rect(space)`, `gradient(space)` | Host-drawn on-canvas handle (2.9) |

`#[derive(ParamEnum)]` on a fieldless enum gives a choice keyed by variant name (or `#[choice(id = "…")]`). Adding a
variant is compatible; removing one needs a migration.

### 2.2 Parameter types

| Rust type | Generated editor | Anim. | Stored as |
|---|---|---|---|
| `f32`, `f64` | Slider + number field | yes | f64 |
| `i32`, `i64`, `u32` | Number field; slider if `soft` | hold | i64, exact |
| `Percent` | Slider 0-100 | yes | f64 fraction |
| `Angle` | Dial + number; turns shown past 360° | yes | radians |
| `Point2`, `Point3` | Linked fields + pick-in-view | yes | f64 per axis, in the declared space |
| `Size2` | Linked fields with aspect lock | yes | f64 × 2 |
| `Colour` | Swatch + host colour picker, alpha, eyedropper | yes | linear RGBA f32 tagged with the document working space |
| `Gradient` | Host gradient editor | yes | keyed stops, interpolation space |
| `Curve` | Host curve editor | yes | keyed knots and handles, ≤ 256 knots |
| `bool` | Switch (checkbox in dense groups) | hold | bool |
| `ParamEnum` | Dropdown; segmented when ≤ 4 short options | hold | choice key |
| `String` | Text field; `multiline` text area | hold | UTF-8 ≤ 64 KiB |
| `Font` | Host font picker | no | family, style, optional file digest |
| `NodeRef<K>`: `Layer`, `Clip`, `Track`, `Node`, `Page`, `Path`, `Mask` | Host picker filtered to K + pick-in-view; missing state | no | stable node id |
| `FileRef` | Host file field: Choose, Reveal, Clear, missing state | no | broker handle record, never a path (closes S1) |
| `Button` | Button; calls the entry's `button` handler | no | nothing |
| `Group<T: Params>` | Collapsible section of T's fields | per field | nested ids `group.field` |
| `Custom<T: Serialize>` | Only the plugin's editor; fallback shows a summary and Reset | no | CBOR ≤ 256 KiB |
| `Seed` | Number + New seed | no | u64 |

Every kind has a fallback editor so a parameter stays editable in an app without the specialist widget (curves and
gradients fall back to a knot or stop table), fixing `crates/plugin-ui/src/controls.rs:292-320`.

### 2.3 Units

Stored canonical, converted by the host: `Px` (shown in the ruler unit), `Pt`, `Mm`, `Seconds` (timecode or frames
where the app has a timebase), `Frames`, `Hz`, `Db`, `Semitones`, `Beats`, `Percent`, `Degrees`, `Kelvin`, `Stops`,
`None`. Input accepts any unit of the same dimension; invalid text stays with an inline reason.

### 2.4 Linked parameters

`link(height)` on `width` shows a chain toggle that scales (`ratio`) or copies (`equal`) the partner; the pair
commits as one edit. `max_from = radius` clamps on the host.

### 2.5 Visibility and enablement without a plugin call

`show_if`, `enable_if`, `min_from` and `max_from` take a typed predicate the derive compiles to data in the schema.
The host evaluates it against the current draft on every change.

```text
pred  := eq(field, literal) | ne(field, literal) | lt(field, number) | gt(field, number)
       | between(field, number, number) | is_set(field) | all(pred, …) | any(pred, …) | not(pred)
bound := field | literal | scaled(field, number)
```

The derive rejects unknown fields, type mismatches and cycles; the host re-checks at load. A hidden parameter keeps
its value and animation; an edit in progress on it is cancelled. A disabled one shows `why` as its tooltip.

### 2.6 Keyframe, expression and automation affordances

The host owns the row. A plugin is never called for any of these.

```text
[◆] Radius ········· [====●=======] [ 24.0 px ] [↺] [⋯]
 │                                                │   └ Reset, Copy, Paste, Presets of this parameter,
 │                                                │     Edit with generated editor, Add expression, Show in graph
 │                                                └ reset (hidden at default)
 └ keyframe toggle: hollow none, filled key at current time, half between keys; ◀ ▶ on hover and focus
```

| Affordance | Shown when | Host action |
|---|---|---|
| Keyframe toggle, previous, next | Parameter animates and the slot target supports animation (offer `anim@1`) | Add or remove a key at the host clock |
| Expression | `expression` and the app has an evaluator | Host editor; row shows driven value and errors; Disable expression |
| Automation lane | Audio and timeline apps whose slot supports it | Lane in the app's timeline or mixer |
| Mixed value | Several instances selected | "—"; an edit sets all |
| Missing reference | `NodeRef` or `FileRef` target gone | Warning tone, Relink, value kept |

Unsupported affordances are absent, not disabled.

**Presets.** The host owns the Presets menu: factory presets (`presets/*.json`, validated against the schema at
pack), user presets, Save, Rename, Delete, Reset all. Applying one is one validated edit. A preset never carries
grants, code, action ids or handles; an older one runs the entry's `migrate`; unknown fields are listed first.

### 2.7 Edit path

```text
drag ─► host draft (mount, instance, fields, base revision, clock, grant epoch, gesture) ─► echo every frame
     ─► preview render with draft values (private: never saved, exported or cached as final)
release ─► revalidate binding, range, target, clock, grant ─► one transaction ─► one undo step
Escape, lost capture, target gone, clock changed, invalid, unchanged ─► no history entry
```

A concurrent accepted edit to the same value wins by revision; the draft is dropped. `Bind::param(instance, id)` and
`Bind::prop(node, prop)` put a host-bound control on any parameter or document property the entry may edit, with
this path and no plugin calls.

### 2.8 Custom parameter editors (`ui.param@1`)

An entry can replace the editor cell of one parameter, or of a declared group, with a view. The host keeps the row
(label, keyframe toggle, reset, menu, mixed state). The cell receives a `Draft<T>` and nothing else.

```rust
pub trait ParamEditor: Send + 'static {
    type Value: ParamValue;
    fn ui(&mut self, value: &mut Draft<'_, Self::Value>, ui: &mut Ui<'_>);
}
```

`Draft<T>` has `get`, `begin`, `set` (update inside a gesture: echo and preview), `commit`, `cancel` and `set_once`.
Host widgets given the draft (`ui.curve(value)`) drive it themselves with zero calls until commit. A compound editor
declares every field it writes (`#[params(editor = "light-rig", fields(pos, aim, cone))]`); they commit together.
On a trap, overrun or missing entry the cell shows the generated editor; the row menu always offers it.

### 2.9 On-canvas parameter controls

1. **Declared handles** (`handle = …`): drawn by the host over the viewer while the instance is selected, mapped
   through the app's space transform, snapped, edited as a draft, one undo step. Zero plugin calls.
2. **Overlay function.** A processor entry may implement `overlay(&self, p: &Self::Params, ov: &mut Overlay)`. It runs
   in the session (not the compute pool) when the instance is selected and after each commit. It is the `interact@1`
   extension ([kinds.md](kinds.md) section 3.2): the entry lists it in `uses`, and a slot that does not offer it shows
   the declared handles only. Geometry may reference parameters symbolically so the host redraws it during a drag
   without a call:

```rust
fn overlay(&self, _p: &BeamParams, ov: &mut Overlay) {
    let (a, b) = (Pt::param(BeamParams::START), Pt::param(BeamParams::END));
    ov.space(Space::Layer);
    ov.line(a, b).stroke(Stroke::hairline(Ink::Accent));
    ov.handle(a).bind(BeamParams::START);
    ov.handle(b).bind(BeamParams::END);
    ov.circle(b, Len::param(BeamParams::WIDTH).times(0.5)).stroke(Stroke::dashed(1.0, Ink::AccentWeak));
}
```

`Pt::param`, `Len::param`, `Angle::param`, `.plus`, `.plus_x`, `.times`, `.rotate` are the only symbolic operations.
Anything else is recomputed by calling `overlay` on commit, or at ≤ 30 Hz with `#[overlay(live)]`.

### 2.10 Where each app hosts generated parameters

| App | Inspector site (ui-audit app slot map; paths in `crates/ui-egui/src/`) | Keyframes |
|---|---|---|
| EffectCraft | Effect Controls `panels/effect_controls/panel.rs:304`, rows `rows.rs:114`; summary `panels/properties.rs:60` | comp → layer time |
| FilmCraft | `panels/effect_controls.rs:161`, `values.rs:44,265`, `graphs.rs:73` | sequence → media time (`crates/project/src/track.rs:202`) |
| PhotoCraft | `panels/properties.rs:136,151`; smart filters `panels/registry.rs:129,131` | `panels/timeline_ui.rs:176` |
| VectorCraft | `panels/properties.rs:55` | no |
| FigCraft | `panels/right.rs:50,68,326` | `motion/timeline.rs:171` |
| AniCraft | `src/panels.rs:840` | frame grid |
| LightCraft | `panels/right.rs:38` | no |
| MaterialCraft | `docking.rs:370` | no |
| TextureCraft | `dock.rs:1708,1755` | no |
| SoundCraft | host editor `plugin_windows.rs:77,217`; inserts `mix_window/plugin_menu.rs:5,45` | automation, scheduled by the audio adapter |
| DesignCraft | `panels/properties.rs:120` | no |
| WordCraft | `panes/inspector.rs:13` (command and tool settings) | no |
| 10 planned apps | located by each plan in [apps/](apps/README.md) | per app |

## 3. Widget and layout catalogue

Each node lowers to one Craft UI component the host already has (source index in the ui-audit,
`plugins-craft-libs/crates/ui-widgets/src/…` and siblings). The archived `Widget` enum (37 kinds,
`crates/plugin-sdk/src/wire.rs:2437-2624`) is replaced by this catalogue at `ui@1.0`; every archived kind has a row.

**Common properties** on every node: key, `tooltip(Text)`, `enabled(bool)` with `why(Text)`, `visible(bool)`,
`a11y_name(Text)` (defaults to the visible label), `a11y_description`, min/max width and height in lp, `grow(u8)`,
`align`, `tone` (normal, weak, accent, ok, warn, error). **Common events**: focus gained/lost (interest only),
context requested (when a context menu is attached), activate.

**Edit(T)** means Begin, Update(T), Commit(T), Cancel. Default delivery is Commit only; `.live()` adds Begin, Updates
at ≤ 30 Hz and End. **Pick(K)** selects by stable key. **Selection** carries keys, lead and anchor. A screen index is
never an action id (fixes archived menu indices, `crates/plugin-sdk/src/ui.rs:1098`).

### 3.1 Layout

| Node | SDK | Properties | Events | Role |
|---|---|---|---|---|
| Column | `ui.column(|ui| …)` | gap token, padding, sticky header and footer child | — | group (none if no name) |
| Row | `ui.row(|ui| …)` | gap, baseline align, overflow: wrap, scroll or shrink | — | group |
| Wrap | `ui.wrap(|ui| …)` | row gap, column gap, min item width | — | group |
| Grid | `ui.grid(cols, |g| …)` | tracks: `Fixed(lp)`, `Auto`, `Fr(n)`; spans; gaps | — | grid when cells are interactive, else group |
| Stack | `ui.stack(|ui| …)` | layered children, alignment, clip | — | group |
| Box | `ui.boxed(style, |ui| …)` | surface role, border role, radius role, inset | — | none |
| Responsive | `ui.responsive(|r| r.compact(…).regular(…).wide(…))` | alternatives by size class, each keyed | class changed (no turn; host picks) | none |
| Space, Separator | `ui.space(Space::M)`, `ui.separator()` | token or flex; axis, optional heading | — | separator |
| Scroll | `ui.scroll(axes, |ui| …)` | axes, anchor key, reveal key, max extent | edge reached (interest) | scroll area |
| Section | `ui.section(title, |ui| …)` | summary text, open, collapsible | expanded changed (interest) | group with expanded state |
| Group | `ui.group(legend, |ui| …)` | legend, description, invalid summary | — | group (fieldset) |
| Tabs | `ui.tabs(&mut key, |t| …)` | keyed labels, icons, closable, reorderable | Pick, close request, reorder | tab list, tab, tab panel |
| Split | `ui.split(axis, |a| …, |b| …)` | min sizes, ratio (host state, or `&mut f32`), collapse side | ratio Edit when bound | splitter (value = ratio) |
| PropertyGrid | `ui.properties(|p| …)` | keyed rows: label + editor, label width, filter | reset, filter | group of labelled controls |
| Field | `ui.field(label, |ui| …)` | label, hint, error, unit, trailing actions | help | label relation to its editor |

**Flex rules.** Children take their measured minimum. Leftover space on the main axis goes to children with
`grow > 0` in proportion. When minimums exceed the space: Row with `wrap` wraps; Row with `shrink` shrinks children
down to their minimum then clips with an ellipsis on text; Row with `scroll` scrolls. A Field stacks label above
editor when label + editor minimum exceed the width. Grid `Fr` tracks reflow to one column in `Compact`. All spacing
is a theme token; no raw pixel gaps outside canvas. Logical start and end are used everywhere (section 11).

### 3.2 Text and display

| Node | SDK | Properties | Events | Role |
|---|---|---|---|---|
| Text | `ui.label(t)`, `ui.heading(t)`, `ui.text(t).style(TextStyle::Caption)` | type role (body, caption, heading, title, strong, weak, mono, error), wrap, line cap, selectable | copy (local) | label / heading with level |
| RichText | `ui.rich(|r| r.span(t).strong(t).code(t).link(key, t))` | spans, language per span | Activate(link key) | text with links |
| Icon | `ui.icon(Icon::Warning)` | host icon id or a package SVG asset (≤ 16 KiB, sanitised), tint role, description | — | image (or none if decorative) |
| Image | `ui.image(handle)` | logical size, fit, crop, sampling, alt text | activate (interest) | image |
| Thumbnail | `ui.thumbnail(source)` | node or asset reference, requested size, placeholder, badge | activate | image + button |
| FrameView | `ui.frame_view(source)` | node at time, crop, aspect; requires `media.read` for non-own items | seek request | image |
| Badge | `ui.badge(t)` | status role, icon (never colour alone) | — | status |
| KeyHint | `ui.key_hint(command)` | host command reference; renders the current platform chord | — | none (text) |
| Readout | `ui.readout(Bind)` | a bound parameter or property with unit; updates with no call | — | status |
| Empty | `ui.empty(title, |ui| …)` | explanation, one action | activate | group |
| Notice | `ui.notice(severity, t)` | details, actions, dismissible | Activate(action), dismiss | alert (polite or assertive by severity) |

### 3.3 Inputs

| Node | SDK | Properties | Events | Role |
|---|---|---|---|---|
| Button | `ui.button(t)` | icon, variant (primary, normal, quiet, danger), busy | activate | button |
| IconButton | `ui.icon_button(icon, name)` | required name, pressed state | activate | button / toggle button |
| SplitButton | `ui.split_button(t, |m| …)` | primary action, keyed menu | activate, Pick(item) | button + menu button |
| Link | `ui.link(t, Dest)` | host destination: help page in package, entry, command; no URLs in core | open | link |
| CheckBox | `ui.checkbox(&mut bool, t)` | tri-state with `Option<bool>` | Edit(bool) | checkbox |
| Switch | `ui.switch(&mut bool, t)` | on/off descriptions | Edit(bool) | switch |
| Toggle | `ui.toggle(&mut bool, icon, t)` | group key for exclusive toggles | Edit(bool) | toggle button |
| RadioGroup | `ui.radio(&mut K, options)` | keyed options, orientation | Pick(K) | radio group |
| Segmented | `ui.segmented(&mut K, options)` | single or multiple (`&mut Set<K>`) | Pick / Selection | radio group or toolbar of toggles |
| Slider | `ui.slider(&mut f64, range)` | step, scale, unit, ticks, `.live()` | Edit(f64) | slider (value, min, max, text with unit) |
| RangeSlider | `ui.range_slider(&mut (f64, f64), range)` | min span, crossing rule | Edit(pair) | two sliders |
| Number | `ui.number(&mut T, range)` | integer or float, precision, unit, drag speed, fine step | Edit(T) | spin button |
| Vector | `ui.vector(&mut [f64; N], axes)` | axis names, link toggle | Edit | group of spin buttons |
| Angle | `ui.angle(&mut Angle)` | zero axis, wrap, snap | Edit | slider (degrees) |
| Point | `ui.point(&mut Point2, space)` | extent, aspect lock, pick-in-view | Edit, pick request | group of spin buttons + button |
| Colour | `ui.colour(&mut Colour)` | alpha, models, gamut warning, eyedropper | Edit | button opening colour dialog (value = hex and name) |
| Swatches | `ui.swatches(&mut K, colours)` | keyed colours, columns | Pick(K) | listbox |
| Dropdown | `ui.dropdown(&mut K, options)` | groups, icons, disabled reasons | Pick(K) | combobox (select-only) |
| ComboBox | `ui.combo(&mut String, source)` | static or paged option source, free text policy | query (debounced), Pick, commit text | combobox (editable) |
| UnitPicker | `ui.unit(&mut Unit, dimension)` | allowed units | Pick | combobox |
| Date | `ui.date(&mut Date)` | range, locale format | Edit | date picker |
| FileField | `ui.file(&mut Option<FileRef>, spec)` | purpose, read or write, types; opens the host picker (the pick is the grant) | chosen, cleared | button + text |
| TextField | `ui.text_field(&mut String)` | placeholder, max length, validator (regex subset, host-run), password-less | Edit(String) on commit; `.on_change()` | text box |
| Search | `ui.search(&mut String)` | placeholder, filters, recents | changed (debounced 150 ms), submit, clear | search box |
| TextArea | `ui.text_area(&mut String)` | rows, wrap, max length, read-only | Edit on blur or Ctrl+Enter | multiline text box |
| TextEditor | `ui.text_editor(&mut TextDoc)` | revisioned text, styled runs, read-only ranges, wrap | Edit(delta, revision), selection (interest) | multiline text box with runs |
| CodeEditor | `ui.code_editor(&mut TextDoc, lang)` | language id (host highlighter list), plugin tokens, diagnostics, folds, tab policy | Edit(delta), completion request, go-to | multiline text box |
| Tokens | `ui.tokens(&mut Vec<K>, source)` | allowed additions, reorder | add, remove, reorder, query | list of buttons + text box |
| Shortcut | `ui.shortcut(command)` | shows and edits the user binding through the host keymap | rebind request (host resolves conflicts) | button |

Text editing stays on the host: caret, selection, preedit, local undo and clipboard UI. Only committed text or
revisioned deltas reach the plugin. A stale delta (older revision or broken UTF-8 boundary) is rejected.

### 3.4 Collections and the paging contract

| Node | SDK | Properties | Events | Role |
|---|---|---|---|---|
| List | `ui.list(&mut Selection<K>, |l| …)` | ≤ 1,024 keyed rows inline; icons, badges, row actions, rename, reorder | Selection, Activate(K), rename(K, text), move(keys, before) | list, list item (position of total) |
| VirtualList | `ui.virtual_list(&mut Selection<K>)` | `total` (known or at least n), `revision`, row height hint, row template | page request, Selection, Activate, rename, move | list (virtual, set size) |
| Tree | `ui.tree(&mut Selection<K>)` | paged rows with depth, has-children, expansion (host or bound) | expand(K), children page request, Selection, move, rename | tree, tree item with level |
| Table | `ui.table(&mut Selection<K>)` | columns (id, title, width, min, sortable, pinned), sort (`&mut Sort`), paged rows of cells, editable cells | sort, column resize (host), page request, Selection, Edit(cell) | grid with row and column headers |
| TileGrid | `ui.tiles(&mut Selection<K>)` | paged tiles, aspect, min tile size, caption | page request, Selection, Activate, size changed (host) | grid of images |

Rows in VirtualList, Tree, Table and TileGrid are **templates**: up to 16 nodes from a restricted set (Icon, Text,
Badge, Thumbnail, CheckBox, Toggle, IconButton, Swatch, Progress, a small Canvas). This keeps a page small and lets
the host recycle row widgets.

**Paging contract.** (1) Pages are 128 rows; page `n` holds rows `128n .. 128n+127`. (2) The host keeps the
current, previous and next pages resident plus pinned rows (focused, renaming, dragged); it asks for a page when the
visible range comes within 32 rows of it, and for pages 0 and 1 at mount. (3) A request names `(source key, revision,
page)` and the reply repeats them; an old revision is dropped; two replies at one revision with different keys for
one row are a protocol error. (4) The plugin bumps `revision` when data, filter or sort change; the host drops pages,
keeps the anchor by key and intra-row offset, and asks again. (5) End asks for the last two pages together (100,000
rows: 780-781). (6) Unloaded rows are skeletons with no actions, announced once; a keyboard jump to an unloaded key
loads, then focuses. (7) Selection is by key; Select all is `Selection::All { except }` at a revision. (8)
`ListSource::doc(query)` and `ListSource::findings_own()` are host sources: the host fills declared templates from
the app's data and the plugin gets no page turns. The `rows` closure runs only for requested pages (section 14.2).

### 3.5 Specialist controls

| Node | SDK | Properties | Events | Role |
|---|---|---|---|---|
| CurveEditor | `ui.curve(&mut Curve)` or `Draft<Curve>` | keyed knots, handles, axes, limits, interpolation, background plot | Edit(curve), Selection(knots) | group; each knot a slider pair; table alternative |
| GradientEditor | `ui.gradient(&mut Gradient)` | keyed stops, interpolation space, alpha | Edit, Pick(stop) | group; stops as list |
| ColourWheels | `ui.wheels(&mut Wheels)` | lift, gamma, gain, offset; master sliders | Edit | group of 2D sliders |
| TimelineStrip | `ui.timeline(view)` | rational timebase, extent, lanes of spans and markers, playhead projection | seek, Selection, Edit(span) | group; spans as list items |
| KeyframeStrip | `ui.keyframes(field)` | keyed points, interpolation, current time | add, delete, Selection, Edit(keys) | list of keys |
| KeyframeGraph | `ui.key_graph(fields)` | curves per field, tangents, value and time scales | Edit(keys and tangents), Selection | group; table alternative |
| NodeGraph | `ui.node_graph(&mut Graph)` | nodes, typed ports, edges, positions, viewport, allowed connections | connect, disconnect, Selection, Edit(positions), open | group; nodes as list with ports as buttons |
| Waveform | `ui.waveform(feed)` | peak feed (host or plugin buffer), channels, gain, range | seek, Edit(range), zoom (host) | image + slider for position |
| Spectrum | `ui.spectrum(feed)` | bins, frequency scale, level scale, averaging, peak hold | probe, reset peaks | image with summary text |
| Meter | `ui.meter(feed)` | unit, thresholds, hold, orientation | reset peaks | meter (value polite, not per tick) |
| Histogram | `ui.histogram(data)` | channels, log scale, clip markers | probe | image with summary |
| Scope | `ui.scope(kind, feed)` | waveform, parade, vectorscope (host implementation `imaging/src/ui/scopes/*`) | probe | image with summary |
| Plot | `ui.plot(|p| …)` | keyed series, axes, legend, ranges | probe, Edit(range), toggle series | figure with table alternative |
| Preview | `ui.preview(source)` | the host's render of a placement, an entry output or the stack at a chosen time, region and scale, on the GPU; before/after split | none while playing; a turn on parameter change | image with summary |
| FrameViewer | `ui.frame_viewer(clip)` | frames of a clip with a host transport, zoom and pan; tools scoped to it | gestures only | image + transport |
| Viewer3d | `ui.viewer3d(scene)` | meshes, paths and points in 3D with host orbit, lights and picking | picks only | image with summary |
| Spectrogram | `ui.spectrogram(feed)` | time-frequency view of audio; selection by brush, lasso and box | selection commits | image + selection as list |
| PianoRoll | `ui.piano_roll(notes)` | notes with per-note lanes, selection and drag, in clip time | commits only | grid; notes as list items |

The last five are the host widgets of [kinds.md](kinds.md) section 3.2. They show the host's own render and media,
so a workspace preview never drifts from export; they appear mainly in `workspace`, `clip-editor` and
`instrument-window` pages.

A feed is a host projection (viewer output, audio bus, playhead) or a plugin buffer updated in a turn; the host
uploads and draws it at display rate. Audio feeds are written by the audio engine into lock-free buffers and never
wait on UI.

### 3.6 Feedback

| Node | SDK | Properties | Events | Role |
|---|---|---|---|---|
| Progress | `ui.progress(f32)` or `ui.job_progress(job)` | determinate or not, stage text, cancel | cancel | progress bar |
| Busy | `ui.busy(t)` | reason; static symbol under reduced motion | — | status |
| Toast | `cx.notify(Toast)` (section 8) | severity, message, one action, dedupe key | activate, dismiss | alert |
| StatusItem | inside `ui.status@1` views | text, icon, priority | activate | button or status |

### 3.7 Menus and context menus

```rust
ui.menu_button(t!("sort"), |m| {
    m.item("name", t!("sort.name")).checked(self.sort == Sort::Name);
    m.sub("more", t!("more"), |m| { m.item("reset", t!("reset")); });
});
ui.button(t!("layer")).context_menu(|m| { m.item("rename", t!("rename")).shortcut(Chord::F2); });
```

Menus are declared in the tree, so opening one costs no call. Items have stable keys, check and radio state,
disabled reasons, host command references (`m.command(cmd)` shows the command's label and chord and runs it through
the host), and submenus (depth ≤ 4, ≤ 256 items per menu). `menu.lazy()` asks the plugin for items in one turn
when opened, for menus that depend on fresh data. Panel menus (`ui.panel_menu(|m| …)`) merge into the host's panel
header menu below the host's own items. Right-click and Shift+F10 open the context menu of the focused node.
Right-click on a list row selects it first (archived conformance case).

### 3.8 Drag and drop, tooltips, popovers

`node.drag_source(Payload)` and `node.drop_target(accept)` take typed payloads: `Payload::nodes(ids)`, `text`,
`colour`, `asset(handle)`, `own(type_id, ≤ 64 KiB)` (same package only). The host draws preview, insertion marker
and forbidden state with zero calls; a drop is one turn with a `Dropped` value re-validated at drop time. OS files
dropped on an entry that declares `files` arrive as read-only `FileRef` handles for exactly those files (the drop is
the pick); without `files` nothing is delivered (fixes EffectCraft `plugin_view.rs:920`). Every drag has a keyboard
alternative (Ctrl+↑/↓, or Cut and Paste). `.tooltip(t)` is static and free; `.tooltip_lazy()` costs one turn after
the hover delay, cached by revision. `ui.popover(anchor, &mut open, |ui| …)` shows a body ≤ 480 × 640 lp that closes
on Escape, outside click and focus leaving.

## 4. Canvas

A canvas is a node whose content is a display list the plugin builds. The host draws it natively, hit-tests it and
exposes its semantic parts without a call. It replaces the archived seven-shape list
(`crates/plugin-sdk/src/ui.rs:659-697`) and the last-pointer-only input (SDK-19).

### 4.1 API

```rust
let out = ui.canvas(Size::fill_width(180.0), |c| {
    c.retained("grid", self.grid_rev, |c| self.grid_lines().for_each(|l| { c.line(l.a, l.b).stroke(Stroke::hairline(Ink::LineWeak)); }));
    c.path(&self.curve_path).stroke(Stroke::new(1.5, Ink::Accent));
    c.group(Affine::translate(8.0, 8.0), |c| { c.text(Pt::ZERO, t!("scope.label"), TextStyle::Caption); });
    for (i, k) in self.knots.iter().enumerate() {
        c.circle(k.at, 4.0).fill(Ink::Accent);
        c.hit(i as u32, Hit::circle(k.at, 8.0)).cursor(Cursor::Grab).drag().role(Role::Slider).name(t!("knot.n", n = i + 1));
    }
});
for ev in out.events() {
    if let CanvasEvent::Drag { hit, phase, at, .. } = ev {
        self.move_knot(*hit, *phase, *at);
    }
}
```

Coordinates are logical points with the origin at the canvas's top-left (or a declared `view_box`). The plugin never
sees physical pixels; `c.scale()` gives the device scale read-only for hairline decisions.

### 4.2 Display list items

| Item | Fields | Limits |
|---|---|---|
| `Path` | move, line, quad, cubic, arc, close; even-odd or nonzero | 20,000 verbs per path |
| Shapes | `line`, `polyline`, `polygon`, `rect`, `round_rect`, `circle`, `ellipse` (shorthand paths) | as Path |
| `Stroke` | width (lp or hairline), ink, cap, join, miter limit, dashes and phase | ≤ 16 dash entries |
| `Ink` | theme token, sRGB or linear RGBA, linear or radial gradient, interpolation space, spread | ≤ 16 stops; finite values |
| `Image` | `ImageHandle`, source crop, destination, sampling (nearest, linear), opacity | |
| `Text` | `Text`, type role, max width, wrap, alignment, auto direction; host shapes and picks fallback fonts | |
| `Mesh` | indexed triangles, positions, UVs, premultiplied colours, optional image | 65,536 vertices |
| `Symbol` / `Use` | define once, instance with a transform and ink override | 10,000 instances |
| `Group` | finite invertible affine transform, clip (rect, round rect, path), opacity | |
| `Layer` | key, blend (normal, multiply, screen, add, overlay, difference), isolation, cache hint | |
| `Hit` | id, geometry (fill, stroke with tolerance, circle, rect, path), slop, cursor, behaviour (`click`, `drag`, `hover`), role, name, value | |

Paint order is list order. The host hit-tests in reverse paint order inside the resolved clip. Every `Hit` with a
behaviour needs a role and a name (`craft-ext check` and the host reject one without); hits become AccessKit
children of the canvas with their bounds. Decorative drawing has no hits.

**Limits per mount:** 50,000 items, 400,000 path verbs, 20,000 hits, 5,000 semantic nodes, 32 layers, 8 group and
4 clip levels, 64 MiB images, 8 MiB uploads per turn. Reservations are charged across all mounts of a package before
decoding. Over a limit the reply is rejected whole and the last good list stays.

### 4.3 Retained versus rebuilt

The closure runs in every pass that builds its parent, but the wire carries only change. `c.retained(key, rev, f)`
skips `f` and sends "keep" when `rev` is unchanged: use it for grids, graticules and backgrounds. Other items are
diffed by the SDK against the last acknowledged list; an unchanged list sends nothing. The host caches tessellation
by layer key, geometry revision, zoom band, scale and device epoch.

### 4.4 Host-side animation of declared properties

```rust
c.circle(p, 6.0).fill(Ink::Accent).key("pulse").animate(Anim::opacity(0.3..=1.0).loop_ms(900));
c.group_keyed("needle", Affine::IDENTITY, |c| { c.line(o, tip).stroke(Stroke::new(2.0, Ink::Text)); })
    .animate(Anim::rotate_to_deg(self.target).motion(Motion::Standard));
```

Animatable: transform, opacity, fill and stroke ink, stroke width, dash phase, clip rect, shader `f32` uniforms.
Drivers: a target with a motion token, a loop, or a host clock (`Clock::Playhead`, `Clock::Wall`) through a linear
map. Zero calls per frame. Reduced motion jumps to the target and stops loops unless marked essential (playback
bound).

### 4.5 Shader canvas

`ui.shader(size, &shader, |u| …)` fills a rectangle with a WGSL fragment shader from the package. Plugin WGSL in
canvases is allowed through the same validator and runner as effect shaders, with interface `canvas`, and requires a
non-shader fallback drawing (spine decisions D6 and D23; [compute.md](compute.md): naga, loop cap, no storage writes).
It runs on the app's wgpu device in its own full-screen fragment pass of the core shader profile, clipped to the
rectangle. The shader declares no bindings: the `canvas` prelude gives it the host's `Canvas` uniform (size, scale,
time), the entry's `Params` (the SDK generates a typed writer) and up to four textures (`ImageHandle`s or host
feeds) with a sampler. Uniforms (≤ 64 slots) are set in a turn, bound to a host clock, or bound to a widget's draft
(`u.bind("gain", slider_node)`) so a slider drives the shader with zero calls. Output is premultiplied RGBA composited
in place. The host downsamples or pauses a shader over its GPU slice. Hits and semantics come from a display list on
top (`.overlay(…)`); a shader adds no hits. The fallback is a static image or a display list plus a text description;
the host shows it without wgpu, on device loss and in the accessibility tree, and `craft-ext check` refuses a shader
canvas without one. Section 14.3 uses one (`shaders/vectorscope.wgsl`: log of density times gain, mapped to colour).

### 4.6 Images, textures and frame taps

- `ui.images().put(key, ImageData::rgba8(w, h, &bytes))` returns an `ImageHandle`; bytes travel in an output buffer
  of the turn, not in the message. `r32f` and `rgba16f` exist for shader data. `ImageHandle::asset(path)` names a
  package asset the host decodes once.
- `ui.tap(Tap::viewer().size(256).format(TapFormat::Rgba8).max_hz(30))` subscribes to the app's viewer output,
  reduced on the GPU and delivered drop-oldest as a turn input buffer. Taps are the `taps@1` extension of `ui.panel`,
  `ui.page`, `ui.status` and `ui.lane` ([kinds.md](kinds.md) section 3.2): the entry lists it in `requires` or
  `uses`, the slot must offer it, and it needs `media.read`. Never delays playback; hidden mounts get nothing.
  `Tap::audio_bus()` delivers sample blocks the same way.
- `Feed::playhead()`, `Feed::meter(bus)` give host-drawn data with zero calls.

### 4.7 Input

`c.on_pointer(Interest::press().drag().wheel())` declares interest; `hover`, `move` and `gesture` are opt-ins.

| Event | Fields |
|---|---|
| `Pointer` | id, kind (mouse, pen, touch), phase (down, move, up, cancel), at (canvas points), buttons, changed, modifiers, time |
| Pen fields | pressure 0-1, tilt x/y degrees, twist, tangential pressure, eraser, barrel; each `Option` (missing ≠ 0) |
| `samples` | ordered coalesced samples since the last event plus a `dropped` flag; never smoothed across a gap |
| `Wheel`, `Pinch` | delta in lines or pixels; centre, scale, rotation |
| `Click`, `Drag`, `HoverEnter`/`Leave` | hit-region events, no raw pointer interest needed |
| `Key`, `Text` | key, physical key, modifiers, repeat, phase while focused; committed IME text |

**Capture, focus, IME.** A press on a `drag` hit or a canvas with drag interest captures the pointer for the mount
until up or cancel; one capture per pointer. A canvas with key interest or interactive hits is focusable: Tab enters,
arrows move between hits, Enter activates, Escape leaves; the host draws the focus ring. `c.text_input(rect)` marks an
IME area: the host places the candidate window at the caret, keeps preedit local and delivers commits only. Cancel
comes with the last point on Escape, blur, hide, modal, capture loss or revoke; a display change mid-drag re-maps.

### 4.8 Scale and theme tokens

Geometry is in logical points; `Stroke::hairline()` is one physical pixel at any scale; images declare logical and
pixel size. `Ink` tokens: `Surface`, `SurfaceRaised`, `SurfaceSunken`, `Text`, `TextWeak`, `TextDisabled`, `Line`,
`LineWeak`, `Accent`, `AccentWeak`, `AccentText`, `Focus`, `Selection`, `Ok`, `Warn`, `Error`, `Info`,
`Series(0..8)`, mapped to Craft theme roles (`theme/src/tokens/color.rs:7-145`); type roles to `TypeRole` and motion
to `MotionTokens` (`tokens/type_motion.rs:32,170`). High-contrast themes remap tokens, not literal colours; literal
data colours need a non-colour cue in semantics.

## 5. Viewport integration

The viewport is the app's document view. Plugins draw over it and edit through it with the Tool shape
(`tool.pointer@1`), passive `ui.overlay@1` views, and the overlays of selected processor instances (section 2.9).

### 5.1 Coordinate spaces

A plugin draws and receives input in a named space. The adapter maps it to the screen once, with the exact
transform the app uses (crop, zoom, rotation, pixel aspect, preview reduction, display scale), and uses the inverse
for input. `ViewCx` carries the view token (document incarnation, viewport, target, transform revision, time).

| Space | Apps | Notes |
|---|---|---|
| `Document` | all 2D apps | canvas, pasteboard or artboard origin, document unit |
| `Layer(id)` | EC, FC (clip), PC, AC, FG, VC, TC | layer pixels, layer transform at the evaluation time |
| `Comp` | EC | comp pixels |
| `Page(id)`, `Spread(id)` | DC, WC, PD, DK, NC | pt; a text range maps to one or more line-box rects |
| `Timeline`, `Track(id)` | EC, FC, SC, AC, LP | rational time × row or lane |
| `Cell` | GC | row, column; merged and hidden cells explicit |
| `Graph` | MC | graph units |
| `Uv(tile)` | TC | seams and mirrored UVs visible |
| `Scene3d` | MC, TC, SO, CC, 3D views | input gives a host ray; picks return a depth-tested hit; needs the `view3d@1` extension of `tool.pointer`, `ui.overlay`, `geometry.snap` and `element.object` |
| `Screen` | all | lp relative to the viewport; HUDs and handle offsets only |

A space the app does not offer makes the tool or overlay unavailable there, with the reason in the Plugins window.

### 5.2 Bands

Bottom to top: document content; passive overlays; app annotations (guides, grids, selection outline); the active
tool's overlay and preview; handles; HUD; host chrome (rulers, scrollbars, warnings). A plugin draws only in its
band and cannot cover the selection outline, warnings or chrome. Overlays never reach exported pixels.

### 5.3 Overlays and handles

`Overlay` is the canvas display list plus: `ov.space(Space)`; `ov.screen(|s| …)` for screen-sized parts anchored
to a space point; `ov.handle(pt).style(Square|Circle|Diamond|Rotate).bind(target)` where the target is a parameter,
a document property (`Bind::prop`, needs `document.edit`) or `free(id)` (drags go to the tool's `gesture`); and
`ov.snap_targets(|s| …)` to add snap candidates. Bound handles are moved by the host with zero calls. A passive
`ui.overlay@1` has no hits, no capture and no keys.

### 5.4 Tools (`tool.pointer@1`)

Every viewport tool is one kind, `tool.pointer@1`: drawing tools, pens and brushes, selection tools, gizmos and
timeline tools differ only in what they declare, not in contract. 3D picks and handles are the `view3d@1` extension;
a CAD command that asks for a point can drive a tool through `prompts@1` ([kinds.md](kinds.md) section 2.9).

```rust
pub trait Tool: Send + 'static {
    fn options(&mut self, _ui: &mut Ui<'_>) {}
    fn overlay(&mut self, _view: &ViewCx, _ov: &mut Overlay) {}
    fn gesture(&mut self, g: &Gesture<'_>, tx: &mut GestureTx<'_>) -> Result<()>;
    fn key(&mut self, _k: &KeyEvent, _view: &ViewCx) -> KeyFlow { KeyFlow::Pass }
}
```

A tool declares its icon, name, cursor role, spaces, sample mode (`Samples::Latest` for drag tools, `Samples::All`
for brushes and pens), snapping policy, accepted target kinds and a suggested shortcut (the host resolves conflicts
and never assigns one silently). `Gesture` carries phase (Begin, Update, End, Cancel), `start` and `at` in the tool's
space, samples with pen fields, modifiers, the host's snapped position, the hit handle for `free` handles, the
`ViewCx` and the captured target.

### 5.5 One drag, one transaction, one undo step

```text
Begin ──► host opens a gesture transaction on the captured target (base revision, time, grant epoch)
          tool.gesture(Begin, tx): tx stages edits relative to base
Update ─► host discards staged edits; tool.gesture(Update, tx) stages the full delta from base again;
          host shows the staged result as a private preview (never saved, exported or undoable)
End ────► tool.gesture(End, tx) ─► host validates and commits once ─► one undo step named by tx.label()
Cancel ─► host drops staged edits; tool.gesture(Cancel) for cleanup; zero history
```

Restating from base makes coalescing safe (a skipped update loses nothing) and avoids drift. Brushes append samples
instead; the host keeps every sample of a committed stroke and cancels the stroke if samples were dropped. Pan and
zoom during a drag are re-projected; a changed target, time map or singular transform cancels.

### 5.6 Snapping, cursors, HUD, options bar

- **Snapping.** The tool declares a policy (`Snap::points().guides().grid().pixel()`). The host gathers candidates
  from the app (guides, grid, bounds, anchors, keyframes, beats, cell edges), visible overlays and the tool, resolves
  with a screen tolerance (6 lp), stable tie order and hysteresis, draws the winning guide with an accessible
  readout, and passes raw and snapped positions. The app's snap-override modifier disables it for the gesture.
- **Cursors** are roles: default, crosshair, pen, brush (host-drawn tip from a declared radius parameter), move,
  grab, grabbing, rotate, resize in 8 directions, text, pick, zoom, forbidden. No bitmaps. Restored on leave,
  cancel, blur and revoke.
- **HUD.** `ov.hud(anchor, |ui| …)`: a small view (≤ 320 × 160 lp, display widgets and bound readouts) beside a point.
- **Options bar.** `Tool::options` is an ordinary view in the app's tool options slot (EffectCraft `header.rs:228`,
  PhotoCraft `tools/slice_ui.rs:352`, VectorCraft `toolbar.rs:322`, TextureCraft `toolbar.rs:44`).

### 5.7 Cancellation

Zero history on: Escape; another tool selected; capture lost; window blur; a modal opening; target deleted, locked
or hidden; undo during the gesture; an ambiguous mapping after a time-map or transform change; device reset; entry
off or grant revoked; the tool's turn failing or overrunning. The tool gets `Cancel` when its session is alive; the
host drops staged edits either way.

## 6. Slots

The adapter registers its slots; `offers/<app>.json` lists them with version, projection, audience (section 6.3),
the extensions each offers, limits and obligations. Commands fill menus, toolbars and palettes; views fill panels and
sections; tools fill the tool palette. Two view kinds cover every framed and docked surface (spine decision D36):
`ui.panel@1` is a view the user docks, and `ui.page@1` is any view in a frame the host owns (import, export,
preferences, welcome, dialog, workspace). There is no separate dialog kind.

### 6.1 Slot types

| Slot | Code | Kind hosted | Plugin supplies | Cardinality | Host keeps |
|---|---|---|---|---|---|
| Dock panel / task pane | D | `ui.panel@1` | A view | Many; one instance unless `multiple` | Tab, title, close, float, dock layout, header menu, placeholder when missing |
| Inspector section | I | `ui.inspector@1`, generated params, `ui.param@1` | A section for a selected target kind, or params | Many, user order | Section header with provider name, collapse, order |
| Element properties | I | `ui.inspector@1` bound to an Element kind | The Element's editor | One per Element kind | As inspector |
| Toolbar | T | Command | Icon, name, enabled predicate | Named groups | Overflow, order, customisation |
| Tool palette | R | `tool.pointer@1` | Tool | Many | Grouping, selection, shortcut |
| Tool options bar | R | `Tool::options` | A view | One per tool | Bar chrome |
| Main menu | M | Command | Item in a named group (`file.export`, `layer.new`, `effect.category`) | Many | Top-level menus, ordering, mnemonics |
| Context menu by target | C | Command with `target = Layer|Clip|Track|Path|Node|Text|Cell|Page|Asset|Keyframe|Canvas` | Item, visible when the target matches | Many, in a plugin section | Section, order, root |
| Status bar / footer | S | `ui.status@1` | A compact view (≤ 320 lp) | Many | Position, overflow, priority |
| Timeline / track row | L | `ui.lane@1` | A lane view in `Timeline` space | Many | Row header, height, collapse, solo/mute |
| Clip editor (`clip-editor`) | Ce | `ui.lane@1` with `clip@1`, or `ui.page@1`, for a clip that holds an `audio.effect` placement with `clip@1` | A lane or page under one clip, in clip time | One open per clip | The clip's span and tempo map, transport, zoom and scroll, the placement that follows splits, moves and copies |
| Instrument window (`instrument-window`) | Iw | `ui.page@1` for an `audio.instrument` placement | The instrument's editor | One per placement | Window chrome, preset bar, host keyboard and MIDI input, the instrument's generated parameters beside it |
| Item badge | B | `ui.decorations@1`, a Provider (spine decision D33) | Icon, tone, tooltip, count per item id, answered as data, never a view | Many, ≤ 2 shown per item | Placement, overflow, drawing |
| Export page | X | `ui.page@1` (+ `io.exporter`) | A page with its own params | One per exporter | Dialog, destination picker, Export button |
| Import page | Im | `ui.page@1` (+ `io.importer`) | A page | One per importer | Dialog, file picker, Import button |
| Preferences page | P | `ui.page@1` | A page of the entry's settings | One per package | Window, search, Restore defaults |
| Welcome screen | W | `ui.page@1` card, Command | A card (≤ 360 × 200 lp) or actions | Many | Layout, dismiss |
| Command palette | Q | Command | Searchable name, keywords | Many | Search, ranking, chord display |
| Quick actions | Qa | Command | Item near the selection | ≤ 3 shown | Mini toolbar |
| Node editor palette | N | `material.node` and other node processors | Node entries | Many | Palette, search, categories |
| Viewport overlay | V | `ui.overlay@1`, processor overlays, tools | Overlay | Many | Bands, section 5.2 |
| Dialog (`dialog`) | Dg | `ui.page@1` | A page | One plugin modal per window | Frame, title with attribution, modality, button row, Escape (section 8) |
| Workspace (`workspace`) | Wk | `ui.page@1` | A full-window page holding a self-contained editor; may use the host widgets `Preview`, `FrameViewer`, `Viewer3d`, `Spectrogram` and `PianoRoll` and tools scoped to them | One per window | Window chrome, transport, Done and Cancel, the host's own render in `Preview` |

### 6.2 Which app has which slot

✓ seam located in the ui-audit app slot map (file in its section) · ~ partial or local only · ? not confirmed ·
— closed by design · + needs a new seam (section 13).

| App | D | I | T | R | M | C | S | L | B | X | Im | P | W | Q | Qa | N | V |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| EffectCraft | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ footer | ✓ | ✓ | ✓ queue | + | ✓ | ✓ | ✓ | + | — | ✓ |
| FilmCraft | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ scopes | ✓ | ✓ | ✓ | + | ✓ | ✓ | ✓ | + | — | ✓ |
| PhotoCraft | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ anim | ✓ | ✓ | + | ✓ | ✓ | ✓ | + | — | ✓ |
| VectorCraft | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | — | ✓ | ✓ | + | ✓ | ✓ | ✓ | + | — | ✓ |
| FigCraft | ~ side | ✓ | ✓ | ✓ | ✓ | ✓ | ? | ✓ motion | ✓ | ✓ | + | ✓ | ✓ | ✓ | + | — | ✓ |
| AniCraft | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | + | ✓ | ✓ | ✓ | + | — | ✓ |
| LightCraft | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | — | ✓ | ✓ | + | ✓ | ✓ | ? | + | — | ✓ |
| MaterialCraft | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | — | ✓ | ✓ | + | ✓ | ✓ | ? | + | ✓ | ✓ |
| TextureCraft | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | — | ✓ | ✓ | + | ✓ | — | ? | + | — | ✓ |
| SoundCraft | ✓ | ✓ editor | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ bounce | + | ✓ | ? | ✓ | + | — | ✓ |
| DesignCraft | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | — | ✓ | ✓ | + | ✓ | ✓ | ✓ | + | — | ✓ |
| WordCraft | ~ task pane | ✓ | ✓ ribbon | ? | ✓ | ✓ | ✓ | — | ✓ nav | ✓ | + | ✓ | ✓ | ✓ | ✓ mini | — | ✓ |

**Planned** (seams from studies, not code, [research/app-seams.md](research/app-seams.md)): LoopCraft, GridCraft,
DeckCraft, PdfCraft, CADCraft, SolidCraft, StencilCraft, MailCraft, NoteCraft, Craft Anything. Each gets D, I, M, C,
Q, P and V at adoption, plus L in LoopCraft; their plans in [apps/](apps/README.md) own the final row. Im and Qa need
one shared Craft UI seam each (section 13.1 items 12, 13) before any app offers them.

The four host-framed slots added by spine decisions D35 and D36 are not columns above. Every app that offers views
offers `dialog` (the existing modal frame, section 8). `workspace` is offered by every app that offers views, once
the shared full-window frame exists (section 13.1 item 16). `clip-editor` is offered by SoundCraft, LoopCraft and
FilmCraft, and `instrument-window` by SoundCraft and LoopCraft; SoundCraft's plugin windows
(`plugin_windows.rs:77,217`) are the seam for both.

### 6.3 Audience

A slot states its audience (spine decision D28). **Private** slots are seen by the user or presenter at their own
screen: every editing slot, the presenter view, notes, cue lists. **Public** slots are seen by an audience: a
projected show, a shared or recorded screen. The offer marks each slot; a slot that marks neither is private.

- Notes and device capture (camera, microphone, screen) stay private. A view whose projection holds speaker notes,
  or that taps a device, mounts only in a private slot, and the host never routes a private mount's pixels or data
  into a public surface.
- A public slot gets only a public projection: the content as the audience sees it, nothing from the presenter's
  side. A plugin that shows in both (a poll with a presenter tally and an audience view) has two mounts in two slots,
  one per audience, with separate projections; they share data only through the document.
- On a public surface the host draws no plugin toast, HUD, developer overlay or Busy marker.

DeckCraft shows are the first case ([apps/deckcraft.md](apps/deckcraft.md)): presenter and audience overlays bind as
different slots, and its conformance cases send a private note canary through every public path.

## 7. Extending and replacing built-in panels

### 7.1 Extension points

A built-in panel may publish named extension points `<app>.<panel>.<point>@<major>`
(`ec.effect_controls.after_effect@1`, `fc.export.after_format@1`, `pc.layers.row_badge@1`,
`wc.review.after_comments@1`). Each declares its shape (section, row accessory, footer, column, menu group),
cardinality, maximum height, projection and accepted actions. An extension point is a place in one built-in panel, not
an extension of a kind. The host composes its own content, then plugin sections in user order (then package id, entry
id), each with a provider strip. A plugin cannot traverse surrounding widgets or suppress host actions. Wrapping is
host-composed before and after sections around an untouched host body; there is no interception.

### 7.2 Replacement

A replaceable panel publishes a **body slot** with an explicit projection and obligations; an entry declares
`replaces = "ec.info.body@1"`. Initial allowlist: Info in EffectCraft and FilmCraft (projection: selected item and
focused effect summaries; no pixel readout, no media paths). Candidates after proof, each with its own projection
and obligation fixtures: PhotoCraft histogram, navigator, scopes, DesignCraft Track Changes list, WordCraft Review
pane. Layer lists, timelines and document views wait until a provider can meet selection, reveal, locks, filtering,
reordering, keyboard and unavailable-row obligations. The host keeps the dock key and layout identity, tab, title
with provider badge, close, float, resize, header menu, shortcut, help, and **Restore built-in** in the header menu,
Window menu, palette and Plugins window. It never draws the built-in body invisibly.

```text
 header menu ▸ Panel content ▸ ( ) Built-in   (•) Better Info · com.example.info   [Preview…]
 Preview shows: what it displays, what it can read (document.read: selection), what the built-in did that the
 replacement does not ("pixel readout under the cursor"), and [Use in this workspace] [Cancel]
```

Choosing **Use in this workspace** is the user activation that grants `ui.replace` for that entry, slot and
workspace (spine section 8: "When the user chooses it"). It also grants any `document.read` scope the replacement
declares, on the same sheet. The choice is stored per profile, app, workspace, slot major, package digest and entry.
Install, enable, opening a document or importing a workspace never chooses a replacement. A new digest needs a new
choice. Two eligible providers never auto-select; the default is always built-in.

### 7.3 Missing, off, slow or crashed

| Situation | Added panel or section | Replacement body |
|---|---|---|
| Package missing or entry off | Panel: inert placeholder in its saved place with Locate, Details, Remove from layout. Section: absent; the extension point shows nothing | Built-in body immediately, header note "Better Info is off" with Show in Plugins |
| First reply slow (> 250 ms) | Skeleton with the entry name; host chrome usable | Built-in body until the first valid reply, then swap |
| Turn over budget once | Keep last good tree, actions greyed, Busy | Same |
| Three overruns, trap, malformed reply, failed resync | Suspended: last good tree removed, "Stopped: <reason>" with Retry and Details | Built-in body immediately; Retry in the header menu |
| Grant revoked or scope narrowed | Content removed at once, then remount with the new scope | Built-in body |
| Crash at startup (recovery journal marker) | Starts suspended; user retries | Starts with built-in |

Safe mode (Start without plugins) opens every built-in body and no plugin view.

### 7.4 Never replaceable

Consent sheets, permission review, file pickers, save, discard and recovery prompts, update and remove
confirmations, security warnings, the Plugins window, the app shell, title bar, main menu roots, document views
(viewer, canvas, stage, page view), the main timeline, transport controls, export destination and Export button,
account and signing UI, OS dialogs. No toolbar or overlay item can cover them.

## 8. Windows and dialogs

- **Attribution.** Every plugin dialog, page, tab, section, status item, toast and HUD carries a host-drawn entry name
  and provider badge; dialog titles read "<Dialog title> — <Entry name>"; hovering a badge shows package id, version and
  Show in Plugins.
- **Dialogs.** A dialog is a `ui.page@1` in the `dialog` slot (spine decision D36); there is no dialog kind.
  `cx.dialog(page, init)` opens one of the package's pages in a host frame, modal to its app window only, at most
  one plugin modal per window. It needs a user activation in the same plugin within 2 s (a click on its UI, its
  command, its tool); otherwise it appears as a notification "Example wants to show a dialog" with Open. Escape and
  close always deliver `Cancel`. The host owns the button row (`ui.dialog_buttons(&[Btn::primary("apply"),
  Btn::cancel()])`). A command that previews its result live while its dialog is open uses the `preview@1` extension
  of `command`: the host shows the staged result, Cancel restores, OK commits once.
- **Workspaces.** A `ui.page@1` in the `workspace` slot fills a host window and follows the dialog rules above (user
  activation, attribution, Escape delivers `Cancel`). The host owns the window chrome, the transport and the Done and
  Cancel buttons; Cancel restores the preview state, and closing mid-gesture cancels the gesture with zero history.
  Its previews are the host widgets of section 3.5, never a plugin-drawn copy of the render.
- **Forms.** `cx.form::<T: Params>(t!("title")).on_submit(|cx, value: T| …)` shows a dialog generated from a params
  struct with zero UI calls; the continuation runs in a later turn. It holds no transaction and no blocked thread.
  This replaces the archived 64-field `Form` (`crates/plugin-sdk/src/wire.rs:1823-1889`); the limit becomes 256.
- **File pickers.** `cx.pick_open(PickSpec)` and `cx.pick_save(PickSpec)` open the host's native picker; the result is
  a `FileRef` handle scoped to the chosen file or folder. The picker is the grant. No path is ever passed in or out.
- **Progress for jobs.** A Job shape entry reports `job.progress(fraction, stage)`; the host shows it in the app's job
  list or status area with Cancel, and as a determinate bar in any view that shows `ui.job_progress(job)`. Cancel
  sets the job's cancel flag at once; the job ends at its next check or at its deadline.
- **Notifications.** `cx.notify(Toast::info(t))`: attributed, ≤ 3 per minute per entry, deduplicated by key, one
  optional action that calls back into the plugin. Errors from a plugin go to its log and a Problems badge in the
  Plugins window, not to modal alerts.
- **Floating panels.** A panel can float as a host window. The host creates OS windows; the plugin never sees window
  handles. Floats clamp to visible displays on restore.

## 9. The Plugins window

One trusted Craft UI view in `craft-plugin-ui`, the same in every app; the app supplies its name, offer, file picker
and navigation. Open it from the app menu (**Plugins…**), the command palette, any provider badge ("Show in
Plugins"), in safe mode and before a document is open. It reads one revisioned snapshot of the install store and
grants; every change carries an operation id and the expected revision. Plugin names, descriptions and author reasons
are plain untrusted text; nothing in it is guest-drawn.
```text
┌ Plugins · EffectCraft ─────────────────────────────────────── [Install from file…] [Developer ○] ┐
│ [Search plugins and entries        ] [All ▾] [Problems 2]                                       │
├───────────────────────────────┬─────────────────────────────────────────────────────────────────┤
│ ● Paper Light      3 of 4 on  │ Paper Light 1.4.0 · com.example.paper · Local file · Wasm       │
│ ○ Path Tools       Off        │ Digest 7f3a…c91e [Copy]    Installed 10 Dec 2026                │
│ ⚠ Glow Pack        1 problem  │ [Entries] [Access] [Activity] [Resources] [Versions] [Log]       │
│ – Old Scopes       Not here   │ ─────────────────────────────────────────────────────────────── │
│                               │ This app ▾ EffectCraft                         [Turn all off]   │
│                               │ [●] Soft light        raster.effect   Active      [Add to layer] │
│                               │ [●] Light controls    ui.panel        Active      [Open panel]   │
│                               │ [●] Light tool        tool.pointer    Active                     │
│                               │ [ ] Better Info       ui.panel        Off · replaces Info [Use…] │
│                               │ [–] Light lanes       ui.lane         Not available here  [Why?] │
│                               │ Other apps: FilmCraft 3 on (12 Dec) · PhotoCraft not installed   │
│                               │ [Turn off in this app]           [Remove from this app…]         │
└───────────────────────────────┴─────────────────────────────────────────────────────────────────┘
```

**States per entry, per app** (spine lifecycle): Not available here (reason), Off, Waiting for access, Active,
Suspended (reason), Failed (stage, reason), Missing (referenced by an open document, not installed). Desired and
effective state show separately during a change ("Turning on…", Cancel). **Why not available here** is one line from
the binding step, generated from the offer and manifest, never author text, with the fix when there is one: "does
not host `ui.lane`", "needs `raster.effect@2`, this app has `@1`", "needs `taps@1`, which this panel slot does not
offer", "needs `ui@1.3`, this app has `ui@1.1`", "needs
the `scene` family", "native code is not allowed on this platform", "required access `network` was denied".

| Part | Content |
|---|---|
| Entries | Per-app switches, kind, state, next action (Add to layer, Open panel, Use… for replacements), other apps' last-known state with date |
| Access | Each permission in plain words with scope and grant date, [Revoke]; optional access starts off. Revoke acts at once: grant epoch bumped, mounts remounted or suspended, jobs cancelled, captures released |
| Activity | The local activity log (spine section 8): time, entry, what it did with a grant ("Changed 3 properties in Scene 1", "Read brush.png you picked"). Filters; 30 days or 10,000 rows per package; no document values |
| Resources | Per entry, last minute and session: CPU, peak memory, turns, turn time p50/p95, queue high-water, skipped frames, GPU time, open jobs, last limit hit. Unmeasured shows "unknown", never 0 |
| Versions | Installed digests, active one per app, documents pinned to each, Roll back (old grants must still hold) |
| Log, Problems | Failed stage (verify, bind, compile, mount, turn, plan), entry, version, time, count, last success; Retry, Turn off, Open log, Copy report (local, redacted: no paths, text or values) |

**Install from file.** Choose or drop a `.craftplugin`. The host stages and verifies it off the UI thread (archive
limits, manifest, digest, kinds against the offer) without running code, then shows the consent sheet (section 10).
The same digest opens its details. The same id with a new digest shows **Update** with a side-by-side of version,
entries, access changes and pinned documents; grants that ask for the same or less from the same source carry over.
No download or catalogue (owner decision of 3 December 2026: local install first).

```text
┌ Developer · Paper Light (dev build, /work/paper) ────────────────────────────────────────────────┐
│ [Reload ⟳ Ctrl+R] [Watch files ●] [Open log] [Inspector] [Overlay ●] [Replay trace…]             │
│ Light controls · mount 3 (Effects dock) · rev 418 · 212 nodes · last turn 0.9 ms · 3 turns/s    │
│ ▾ Column                     key 9f2c…  props: gap=M                                             │
│   ▾ Section "Shape"          key 11ae…  open (host)                                              │
│       Slider Radius          key 4c07…  value 24.0 · interest: commit · site panel.rs:88:13      │
│       ⚠ Text ×3 at panel.rs:102:9 share a call site; give them keys                               │
│ Events: #1931 Commit(4c07, 24.0) → turn 418 (2 passes, 0.9 ms, patch 3 ops, 212 B)              │
└───────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Developer mode** is a per-profile switch that grants nothing: unpacked dev builds from a folder, reload and file
watching, the view-tree inspector (keys, kinds, props, host state, interest, call sites, rejections), turn traces
with replay against synthetic projections, logs, and a host-drawn performance overlay per mount (turns/s, turn time,
bytes, nodes, skipped frames). A reload stages the new digest beside the running one, re-checks access and swaps
only on success; dev builds take the same consent as installed ones (fixes `Lifecycle::load_for_session` granting
every permission). Narrow windows use list → detail → sheet pages with Back restoring query, scroll and focus.

## 10. Consent sheets and trusted UI

```text
┌ Turn on Paper Light in EffectCraft? ───────────────────────────────────────────┐
│ Paper Light 1.4.0 · com.example.paper · from a local file · not signed         │
│ Light controls (panel) can:                                                    │
│   • Read the selected layers                                                   │
│   • Change the open document (one undo step per change)                        │
│ Light tool (viewport tool) can:                                                │
│   • Change the open document                                                   │
│ Soft light (effect) needs no access.                                           │
│ The author says: "Reads layers to place lights."              (author's words) │
│                              [Cancel]  [Turn on without panel and tool]  [Turn on] │
└────────────────────────────────────────────────────────────────────────────────┘
```

Rules:

1. Only the host draws consent and access review, Use-in-this-workspace, file pickers, the Plugins window, provider
   badges and strips, dialog attribution, Restore built-in, Suspended and placeholder states, safe mode, the log.
2. Trusted surfaces sit in a trusted modal root (section 13.1 item 7): every plugin surface in every window is inert,
   queued plugin input is discarded, focus starts on Cancel, keys pressed before the sheet appeared are ignored, and
   the accept button arms after 600 ms.
3. Approval needs real user input. Synthetic input, app automation, plugin events, forwarded drops and replayed
   traces cannot press a trusted button; platform accessibility actions can.
4. The SDK has no API for consent styling, shields, lock icons or provider strips; trust icons are host-only.
5. Plugin content never overlaps host chrome or a trusted root: views clip to their slot, overlays to their band,
   popovers to their window; plugin dialogs always carry the attribution title.
6. Sheet facts come from resolved operations, not manifest prose. Author text is labelled plain text, ≤ 280
   characters, no links.

## 11. Accessibility, keyboard, localisation, right to left, scaling, theming

Each requirement is a test in section 15 (prefix A).

| # | Requirement |
|---|---|
| A1 | Every interactive node and every canvas hit has a unique AccessKit node with role, a name starting with its visible label, state, value with unit, range, actions and its shortcut. The host builds it from the same tree that paints; no second tree |
| A2 | A view whose interactive node lacks a name is rejected by `craft-ext check`; at runtime the host names it "Unlabelled control" and logs an error |
| A3 | Tab and Shift+Tab move in visual order; arrows move inside composites (lists, grids, radio groups, tabs, canvas hits); F6 cycles panes; Enter activates; Escape closes the innermost popup, then returns focus to the panel |
| A4 | Every drag has a single-pointer and keyboard alternative: list moves by Ctrl+arrow, handles by numeric fields and arrow nudges (Shift ×10), curve knots by a table |
| A5 | Virtual rows expose position and set size; focus on an unloaded key loads then focuses |
| A6 | Live regions: errors and job completion announced once; meters expose a value on demand, never per tick |
| A7 | Contrast: text ≥ 4.5:1, controls and focus indicators ≥ 3:1 in light, dark and high-contrast themes; status never by colour alone |
| A8 | Targets ≥ 24 × 24 lp or equivalent spacing; handles have a hit slop of ≥ 8 lp |
| A9 | Scaling: correct at 100, 125, 150, 200 % and when a window moves between displays mid-edit; mapping error under one physical pixel |
| A10 | Text size ×2 in a narrow pane: no clipped labels, actions reachable, Field stacks, rows wrap before horizontal scroll |
| A11 | Localisation: messages resolve locale → language → package default; a missing default message fails `craft-ext check`; plurals and number, date and unit formatting by the host; 2× pseudo-locale passes A10 |
| A12 | Right to left: chrome, layout, traversal and arrow semantics mirror; canvas and viewport geometry do not; data text keeps its own direction (bidi isolated) |
| A13 | IME: preedit never reaches the plugin; one commit sends one revision; Escape during composition sends nothing; locale switch during composition keeps or explicitly cancels the draft |
| A14 | Reduced motion: loops stop, transitions jump to the end, essential playback-bound animation continues |
| A15 | Theming: a view built from tokens matches adjacent native rows in every app theme; a theme switch costs zero plugin calls |
| A16 | Keyboard conflicts: plugin shortcut suggestions never override system or host chords; conflicts show both providers in the keymap editor; an unassigned command stays reachable from the palette |
| A17 | Trusted sheets stay fully operable by keyboard and screen reader while all plugin surfaces are inert |

## 12. The wire

All types live in `craft-plugin-wire` (spine section 2), in the compact binary encoding, with JSON for tools.

```rust
pub struct ViewTurn { pub mount: MountToken, pub base: Rev, pub events: Vec<Event>, pub projections: Vec<Projection>,
    pub pages: Vec<PageRequest>, pub timers: Vec<TimerId>, pub size_class: SizeClass }
pub struct ViewReply { pub mount: MountToken, pub acked: Seq, pub base: Rev, pub next: Rev, pub tree: TreeBody,
    pub pages: Vec<Page>, pub watch: Vec<Topic>, pub timers: Vec<TimerSpec>, pub intents: Vec<Intent> }
pub enum TreeBody { Same, Snapshot(Vec<Node>), Patch(Vec<PatchOp>) }
pub struct Node { pub key: Key, pub kind: Kind, pub props: Props, pub children: u32 }
pub struct Props(pub Vec<(PropId, Value)>);
pub enum PatchOp {
    Insert { parent: Key, before: Option<Key>, nodes: Vec<Node> },
    Remove { key: Key },
    Move { key: Key, parent: Key, before: Option<Key> },
    Set { key: Key, props: Props },
    Unset { key: Key, props: Vec<PropId> },
    Replace { key: Key, nodes: Vec<Node> },
}
pub struct Event { pub key: Key, pub incarnation: u32, pub seq: Seq, pub kind: EventKind, pub gesture: Option<GestureId> }
```

- A snapshot is the tree in pre-order; `children` counts direct children. `Key` is a 64-bit hash; `Kind` and
  `PropId` are `u16` from the registry in `craft-plugin-wire`; bit 15 of `PropId` marks a prop **required**.
- The SDK sends a snapshot first, then patches against the last tree the host **acknowledged** (`base`). A stale base
  is rejected and the host asks once for a snapshot. A reply is applied in a scratch tree, validated whole (one root,
  unique keys, legal parent kinds, no cycles, finite numbers, valid ranges, handles owned by this mount, limits) and
  swapped at a frame boundary. Nothing is applied partially. `acked` is the last event sequence processed; drafts
  newer than it stay on screen. An `Intent` (open dialog, pick file, run a host command reference, reveal a node)
  carries an idempotent invocation id.

| Limit (per mount) | Value |
|---|---|
| Encoded reply | 1 MiB; 4 MiB for a snapshot |
| Nodes, depth, patch ops | 50,000 live; 64; 20,000 per reply |
| Strings | 64 KiB each; 4 MiB total |
| Event batch | 256 records or 256 KiB |
| Pages | 4 per reply; row template 16 nodes, 4 KiB |
| Turns | 1 in flight; package-wide fair share of a 4 ms per frame UI service budget (D-UI) |

**Versioning.** The catalogue is `ui@1.N`; each kind and prop records the minor that introduced it. `craft-ext pack`
writes the minor an entry needs to the manifest; an older app shows "Not available here" with the reason. Optional
features use `ui.if_supported(Feature::CodeEditor, |ui| …, |ui| …)`, a `Choice` node whose first supported branch
renders. Unknown optional props are ignored; an unknown required prop or kind renders the `Choice` fallback or an
"Unsupported control" placeholder naming the version. A new widget is a new `Kind` with a fallback rule, so old
plugins never change and new ones degrade in old apps; `ui@2` would be offered beside `@1` for one release. This
replaces `ui_level` and `Widget::Unknown` (`crates/plugin-sdk/src/wire.rs:213,2437-2624`).

## 13. Work list

### 13.1 Craft UI (craft-libs)

Paths under `plugins-craft-libs/crates/`. Generic changes only; no plugin types enter craft-libs.

1. **Mount owner and retire**: a public `MountOwner::retire` over `ui-contract/src/runtime/memory.rs::{forget,
   forget_saved}` dropping descendants, memo, layout, lazy stops, popovers, IME, gestures and access children.
2. **Runtime command scopes**: owned, generation-tagged panel scopes in `keymap/src/scope.rs::CommandScope`,
   `ui-panels/src/docking/spec.rs::PanelSpec` and `ui-contract/src/runtime/commands/mod.rs::AppCatalog`.
3. **Settled event batch** with stable ids across discarded passes and floats (`runtime/frame.rs::will_rerun`,
   `contract/mod.rs` `Outbox`).
4. **Interactive canvas parts**: hits, focus, keyboard lead, cursor and `SubNode` semantics for
   `ui-canvas/src/canvas/display_part.rs:17-48` (`runtime/access.rs:593,690-801`).
5. **Async paged item source** in `behavior/src/item_source.rs::ItemSource` (total, missing ranges, reveal by key,
   focus pinning, anchors), adopted by `ui-widgets/src/{list/view,table/view,tile_grid/grid,pickers/tree_picker}.rs`.
6. **Edit phases** (`behavior/src/value.rs::EditEvent`) in `color-ui/src/ui/gradient/editor.rs`,
   `imaging/src/ui/curve/graph.rs`, `ui-widgets/src/graph/mod.rs`, `timeline/src/ui/{graph,keyframes}.rs`.
7. **Trusted modal root**: inert siblings across floats, synthetic input discarded, arming delay
   (`ui-panels/src/dialog/{modal,blocking}.rs`).
8. **Bounded scene replay** with device invalidation (`ui-contract/src/primitives/content.rs`,
   `ui-canvas/src/canvas/app_paint.rs`).
9. **Owned messages**: package messages through `runtime/env/label.rs::Label::Shared` instead of static
   `i18n/src/words.rs::Word`, with scoped locale and font invalidation.
10. **Test kit**: multi-window focus, composed text, virtual accessibility actions, late replies, retired ids, frame
    clock (`ui-test-kit/src/windows.rs`, `ui-contract/src/testing/fixture.rs`).
11. **Dock placeholders**: owned titles and inert placeholders (`ui-panels/src/docking/{spec,panels}.rs`); keep
    unknown keys in `behavior/src/dock/workspace.rs::Workspace::{validate,reconcile}`.
12. **Import dialog pages**: `ui-patterns/src/patterns/form_dialogs/` `ImportDialog` mirroring
    `export/options.rs::FormatOptionsDialog`.
13. **Quick actions bar** anchored to the selection, on `ui-canvas/src/canvas_controls/task_bar.rs`.
14. **Shader surface**: a clipped wgpu content surface in `ui-canvas` (model `canvas/raster/mod.rs::RasterDisplay`)
    the kit fills; no shader validation in craft-libs.
15. **One stack per app**: the 12 apps resolve 11 craft-ui pins and 7 egui sources (ui-audit). One kit renderer
    source compiles against each pin with feature probes; each app bumps craft-libs to a revision with items 1-14
    and 16 before it offers views.
16. **Full-window page frame** for the `workspace` slot: a host window with chrome, transport, Done and Cancel and a
    modal relation to its document window, built on the dialog frame of item 7 (`ui-panels/src/dialog/`).

### 13.2 App shells

Each app's UI shell gains these seams (paths in `crates/ui-egui/src/`, from the ui-audit app slot map):

| App | Dock (`PanelKind::Plugin(PanelKey)` + spec + body) | Inspector branch | Viewport bands and spaces | Menus, palette, context |
|---|---|---|---|---|
| EffectCraft | `dock.rs:17`, `dock_ui.rs:406,653,709` | `panels/effect_controls/panel.rs:304` | `panels/viewer_overlays.rs:190`, `effect_controls/viewer.rs:326` | `menus/entries.rs:19`, `panels/dialogs.rs:846` |
| FilmCraft | `dock.rs:13`, `dock_ui.rs:62,380,541` | `panels/effect_controls.rs:161` | `panels/monitor.rs:537`, `graphics/overlay.rs:69` | `menu_model.rs:76`, `menus.rs:402,454` |
| PhotoCraft | `panels/registry.rs:76,81`, `panel_docking.rs:314,412` | `panels/properties.rs:136` | `canvas/tile_overlay.rs:269` | `menus.rs:129`, `dialogs/palette.rs:48` |
| VectorCraft | `panel_docking.rs:130,493,1316` | `panels/properties.rs:55` | `canvas/tool_adapter.rs:58,84` | `menus/model.rs:410`, `palette.rs:986` |
| FigCraft | `panels/right.rs:162` (side section) | `panels/right.rs:50` | `canvas.rs:546` | `menus.rs:99`, `menus/palette.rs:37` |
| AniCraft | `src/dock.rs:1-41`, `dock_ui.rs:205` | `src/panels.rs:840` | `src/stage.rs:326` | `src/menus.rs:12`, `dialogs.rs:292` |
| LightCraft | `docking.rs:21,672,777` | `panels/right.rs:38` | `panels/detail.rs:171` | `menus/menubar.rs:1114` |
| MaterialCraft | `docking.rs:29,41,331,361` | `docking.rs:370` | `view2d/viewport.rs:45`, `graph/canvas.rs:30` | `commands.rs:185` |
| TextureCraft | `docking.rs:28,73,212,516` | `dock.rs:1708` | `frame_gizmo.rs:83,420` | `menus.rs:152,213` |
| SoundCraft | `docking.rs:24,108,697` | `plugin_windows.rs:77` | `waveform.rs:16` | `menus.rs:285`, `palette.rs:98` |
| DesignCraft | `dock.rs:11,59`, `panel_docking.rs:118` | `panels/properties.rs:120` | `canvas.rs:279` | `menus/bar.rs:138`, `menus/quick_apply.rs:36` |
| WordCraft | `panes.rs:46-190`, `panes/host.rs:34` | `panes/inspector.rs:13` | `canvas.rs:828` | `ribbon.rs:88`, `chrome/search.rs:110` |

Every app also adds **Plugins…** to its app menu and palette, routes the trusted root, maps its spaces (section 5.1)
and replaces any local plugin manager (MaterialCraft `plugin_manager.rs:11-29`, AniCraft's exporter loader
`plugin_export_ui.rs:51,172`) with the shared window.

## 14. Worked examples

The `plan` side of effects is in [compute.md](compute.md); registration and `Craft.toml` in [kinds.md](kinds.md) and
[tooling.md](tooling.md) section 2. Every example that registers entries does it the one way: a `plugin` function
returning the `Plugin` builder, named in `craft_plugin::export!(plugin)` (spine decision D2).
`ui.report(result)` shows an error as an inline notice at the top of the mount and logs it.

### 14.1 Effect with a generated inspector and one custom curve editor

The inspector comes from `GlowParams` (section 2.1). Only the curve cell is plugin UI. A knot drag costs no call
(the host curve widget drives the draft); `.live()` refreshes the ramp at ≤ 30 Hz while dragging.

```rust
use craft_plugin::prelude::*;

pub struct FalloffEditor;

impl ParamEditor for FalloffEditor {
    type Value = Curve;
    fn ui(&mut self, value: &mut Draft<'_, Curve>, ui: &mut Ui<'_>) {
        ui.curve(value).axes(t!("falloff.distance"), t!("falloff.intensity")).max_knots(8).live();
        let curve = value.get().clone();
        ui.canvas(Size::fill_width(20.0), |c| {
            c.retained("ramp", curve.digest(), |c| {
                let w = c.width() / 64.0;
                for i in 0..64 {
                    let level = curve.eval(i as f32 / 63.0);
                    c.rect(Rect::new(i as f32 * w, 0.0, w + 0.5, 20.0)).fill(Ink::grey(level));
                }
            });
        })
        .a11y_name(t!("falloff.preview"));
        ui.row(|ui| {
            if ui.button(t!("falloff.soft")).clicked() { value.set_once(Curve::ease_out()); }
            if ui.button(t!("falloff.hard")).clicked() { value.set_once(Curve::linear()); }
        });
    }
}

pub fn plugin() -> Plugin {
    Plugin::new().effect("glow", Glow).param_editor("falloff-editor", FalloffEditor)
}

craft_plugin::export!(plugin);
```

### 14.2 Dock panel with a searchable virtual list that edits the selection

Permissions: `document.read`, `document.edit`. Typing costs one turn per 150 ms pause, scrolling one turn per new
page, Hide one transaction and one undo step.

```rust
#[derive(Default)]
pub struct Finder { query: String, rows: Vec<NodeSummary>, rev: u64, picked: Selection<NodeId> }

impl Finder {
    fn refresh(&mut self, doc: &Doc) -> Result<()> {
        self.rows = doc.query(Query::all().name_contains(&self.query))?;
        self.rev += 1;
        Ok(())
    }
}

impl View for Finder {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let doc_changed = ui.watch(Topic::Document).changed();
        let typed = ui.search(&mut self.query).placeholder(t!("finder.search")).changed();
        if doc_changed || typed || ui.first_turn() {
            let r = self.refresh(ui.doc());
            ui.report(r);
        }
        ui.label(t!("finder.count", n = self.rows.len()));
        let rows = &self.rows;
        let list = ui.virtual_list(&mut self.picked).total(rows.len()).revision(self.rev).rows(|range, out| {
            for n in &rows[range] {
                out.row(n.id(), |r| { r.icon(n.icon()); r.text(Text::data(n.name())); r.text(n.kind_label()).style(TextStyle::Weak); });
            }
        });
        let activated = list.activated().is_some();
        let any = !self.picked.is_empty();
        if ui.button(t!("finder.select")).enabled(any).clicked() || activated {
            let r = ui.doc().select(self.picked.keys());
            ui.report(r);
        }
        if ui.button(t!("finder.hide")).enabled(any).clicked() {
            let r = ui.doc().transaction(t!("finder.hide"), |tx| {
                self.picked.keys().try_for_each(|id| tx.set(id, Prop::VISIBLE, false))
            });
            ui.report(r);
        }
    }
}
```

### 14.3 A vectorscope fed by frames

Permission: `media.read`. One turn per tapped frame (≤ 30 Hz while playing, none when paused or hidden). The gain
slider drives the shader uniform directly: zero calls while dragging, one on release.

```rust
pub struct Vectorscope { density: Vec<f32>, image: Option<ImageHandle>, gain: f64 }

impl View for Vectorscope {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if let Some(frame) = ui.tap(Tap::viewer().size(256).format(TapFormat::Rgba8).max_hz(30)) {
            self.density.clear();
            self.density.resize(256 * 256, 0.0);
            for px in frame.pixels().chunks_exact(4) {
                let (u, v) = chroma(px);
                self.density[usize::from(v) * 256 + usize::from(u)] += 1.0;
            }
            self.image = Some(ui.images().put("density", ImageData::r32f(256, 256, &self.density)));
        }
        let gain = ui.slider(&mut self.gain, 0.5..=16.0).scale(Scale::Log).label(t!("scope.gain")).node();
        let image = self.image.clone();
        ui.shader(Size::square_fill(), &shaders::VECTORSCOPE, |u| {
            image.iter().for_each(|img| u.texture("density", img));
            u.bind("gain", gain);
        })
        .fallback(t!("scope.fallback"))
        .overlay(|c| c.retained("graticule", 1, draw_graticule));
    }
}

fn chroma(px: &[u8]) -> (u8, u8) {
    let [r, g, b] = [px[0], px[1], px[2]].map(|c| f32::from(c) / 255.0);
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let cb = ((b - y) / 1.8556 + 0.5).clamp(0.0, 1.0);
    let cr = (0.5 - (r - y) / 1.5748).clamp(0.0, 1.0);
    ((cb * 255.0) as u8, (cr * 255.0) as u8)
}
```

### 14.4 A viewport tool with handles

Permission: `document.edit`. Dragging a handle is host-only (bound). A drag with the tool sets the centre and radius
of the selected Spotlight instance as one transaction and one undo step.

```rust
#[derive(Default)]
pub struct SpotTool { keep_radius: bool }

impl Tool for SpotTool {
    fn options(&mut self, ui: &mut Ui<'_>) { ui.checkbox(&mut self.keep_radius, t!("spot.keep_radius")); }
    fn overlay(&mut self, view: &ViewCx, ov: &mut Overlay) {
        let Some(spot) = view.selected_instance::<SpotParams>() else { return };
        let (centre, radius) = (Pt::param(SpotParams::CENTRE), Len::param(SpotParams::RADIUS));
        ov.space(Space::Layer(view.target()));
        ov.circle(centre, radius).stroke(Stroke::dashed(1.0, Ink::Accent));
        ov.handle(centre).bind(Bind::param(spot, SpotParams::CENTRE));
        ov.handle(centre.plus_x(radius)).style(HandleStyle::Circle).bind(Bind::radius(spot, SpotParams::RADIUS, SpotParams::CENTRE));
        ov.hud(centre, |ui| { ui.readout(Bind::param(spot, SpotParams::RADIUS)).unit(Unit::Px); });
    }
    fn gesture(&mut self, g: &Gesture<'_>, tx: &mut GestureTx<'_>) -> Result<()> {
        let Some(spot) = g.view.selected_instance::<SpotParams>() else { return Ok(()) };
        tx.label(t!("spot.place"));
        tx.set(spot, SpotParams::CENTRE, g.snapped_start())?;
        if !self.keep_radius {
            tx.set(spot, SpotParams::RADIUS, g.snapped_start().distance(g.snapped_at()))?;
        }
        Ok(())
    }
}

pub fn plugin() -> Plugin {
    Plugin::new()
        .effect("spotlight", Spotlight)
        .tool("spot-tool", SpotTool::default())
        .icon("icons/spot.svg")
        .cursor(Cursor::Crosshair)
        .samples(Samples::Latest)
        .snap(Snap::points().guides())
}

craft_plugin::export!(plugin);
```

### 14.5 A replacement for the built-in Info panel

Permissions: `document.read` (selection) and `ui.replace`, both granted on the Use-in-this-workspace sheet. The slot
hands `InfoProjection`; the view re-runs only when it changes.

```rust
#[derive(Default)]
pub struct BetterInfo;

impl View for BetterInfo {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let info = ui.projection::<InfoProjection>();
        let Some(item) = info.selection() else {
            ui.empty(t!("info.nothing"), |ui| ui.label(t!("info.hint")));
            return;
        };
        ui.heading(Text::data(item.name()));
        ui.properties(|p| {
            p.row(t!("info.kind"), |ui| ui.label(item.kind_label()));
            p.row(t!("info.size"), |ui| ui.label(t!("info.px", w = item.size().w, h = item.size().h)));
            p.row(t!("info.effects"), |ui| ui.label(t!("info.n", n = item.effect_count())));
            if let Some(s) = item.span() { p.row(t!("info.span"), |ui| ui.label(t!("info.time", from = s.start, to = s.end))); }
        });
        if let Some(fx) = info.focused_effect() { ui.link(t!("info.open_controls", name = fx.name()), Dest::reveal(fx.id())); }
    }
}

pub fn plugin() -> Plugin {
    Plugin::new().panel("better-info", BetterInfo).name(t!("info.title")).replaces(slots::INFO_BODY)
}

craft_plugin::export!(plugin);
```

### 14.6 A suggestions side panel with inline cards

Two entries: a `text.checker` provider and a `ui.panel`. Permission: `document.propose` only; the checker reads the
text runs the host hands it. Inline cards are host-drawn from the findings (underlines from
`canvas_controls/spelling_marks`, a popover with message, fixes and Ignore): zero plugin calls. The list is a host
source, so scrolling costs nothing.

```rust
pub struct Plain;

impl TextChecker for Plain {
    fn check(&mut self, run: &TextRun<'_>, out: &mut Findings) -> Result<()> {
        for (range, word) in run.words() {
            if let Some(better) = PLAIN_WORDS.get(word.to_lowercase().as_str()) {
                out.add(range).rule("plain-words").message(t!("plain.msg", word = word)).fix(t!("plain.use", better = *better), *better);
            }
        }
        Ok(())
    }
}

#[derive(Default)]
pub struct Suggestions { picked: Selection<FindingId> }

impl View for Suggestions {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let open = ui.watch(Topic::Findings).summary().open;
        ui.label(t!("plain.count", n = open));
        let list = ui.virtual_list(&mut self.picked).source(ListSource::findings_own()).template(|r| {
            r.field(Field::Message);
            r.field(Field::Excerpt).style(TextStyle::Weak);
            r.action("accept", t!("plain.accept")).action("ignore", t!("plain.ignore"));
        });
        if let Some((id, action)) = list.row_action() {
            let r = if action == "accept" { ui.doc().accept_fix(id, 0) } else { ui.doc().dismiss(id) };
            ui.report(r);
        }
        if let Some(id) = list.activated() { ui.intent(Intent::reveal_finding(id)); }
        if ui.button(t!("plain.accept_all")).enabled(open > 0).clicked() {
            let r = ui.doc().accept_all_fixes(FindingFilter::own());
            ui.report(r);
        }
    }
}

pub fn plugin() -> Plugin {
    Plugin::new().checker("plain", Plain).panel("suggestions", Suggestions::default())
}

craft_plugin::export!(plugin);
```

## 15. Conformance

`craft-plugin-ui` ships the suite; every app runs it against its own Craft UI pin through the real renderer with the
test kit's frame clock. Timing studies (P1) are separate from the deterministic cases.

**Carried forward: the 42 archived painter cases** (`crates/plugin-ui/src/conformance.rs:386-733`), re-expressed as
view trees and event traces with the same expected events: icon by hint; pending image in a nested grid; toggle;
radio click and radio keys; multiline Enter; unknown sibling; paragraph spacing; accessible name; requested focus;
submenu and contextual item keys (now stable keys, not numbers); right-click row selection; keyboard menu; both split
halves; single click; row activation; bounded scrolling; Down and End reveal; tree arrows; disclosure independent of
selection; multi-select ranges; secondary-click selection; rename; rename cancel; reorder; invalid drop; blur commit;
scroll sizing; keyboard move; column 17; sort reversal; refused sort; slow text; slow slider; status click; option
toggle; frame name; canvas context; double-click ordering. Also the archived `tests.rs` cases: focus traversal, grid
semantics, split keyboard, unsupported curves, image upload (`crates/plugin-ui/src/tests.rs:334,352,393,481,690`).

**New cases.**

| Id | Case | Pass condition |
|---|---|---|
| T1 | Turn counts of section 1.1, each row | Instrumented host reports exactly the listed counts |
| T2 | Two-pass turn: label above an edited slider | Pass-2 tree shows the new value; one turn |
| T3 | Keys: label text changes during a click | Click delivered; no state loss |
| T4 | Duplicate key, cycle, dangling parent, stale base, out-of-order snapshot | Reply rejected whole; one resync; no partial apply |
| T5 | "a" reply arrives after "ab" typed | Field keeps "ab"; acked range correct |
| T6 | Queue saturation with discrete input only | Busy shown before admission fails; Cancel still works |
| T7 | Mount close, float twice, reparent, 100 reloads | All host state released; memory flat |
| T8 | 100,000-row list: End, sort, filter, deleted lead, select all | Page counts per section 3.4; no activation of a reused row; `All{except}` selection |
| T9 | Generated param drag of 240 samples, Escape mid-drag | Zero UI calls; one undo on release; zero history on Escape |
| T10 | Visibility predicate hides a parameter being edited | Edit cancelled; value kept |
| T11 | Custom editor traps | Generated editor shown in the same cell; row chrome intact |
| T12 | Bound handle drag; symbolic overlay geometry | Zero calls during drag; geometry follows |
| T13 | Tool gesture: restate, coalesced updates, End; then each cancel trigger of section 5.7 | One transaction equal to the uncoalesced run; zero history on each cancel |
| T15 | Brush stroke with dropped samples | Stroke cancelled, never smoothed across the gap |
| T16 | Canvas hit regions: reverse paint order, clip, keyboard traversal | Same hit as pointer; accessible names present |
| T17 | Host animation, reduced motion on and off | Zero calls; final state under reduced motion |
| T18 | Shader canvas: validator rejects storage write; device loss | Rejected at pack; fallback shown on loss |
| T19 | Frame tap during playback with a slow plugin | No playback stall; drop-oldest; zero taps when hidden |
| T20 | Replacement: choose, trap, revoke, missing package, safe mode, digest change | Built-in restored at once each time; choice not inherited by new digest or imported workspace |
| T21 | Added panel missing at workspace load | Inert placeholder in place; Remove from layout works |
| T22 | Trusted sheet with injected, replayed, automation and pre-sheet input; a dialog without user activation | No approval, accessible Cancel works; the dialog shows as a notification |
| T24 | Version negotiation: unknown optional prop, unknown required prop, `Choice` node | Ignored; fallback; first supported branch |
| T25 | OS file drop on entries with and without `files` | Handles for the dropped files only; nothing without `files` |
| T26 | Revoke mid-drag and mid-turn | Capture released, draft dropped, late reply discarded |
| A1-A17 | Section 11 | As stated |
| P1 | Same panel built natively and as a plugin, same document and device; local echo | Median frame-cost ratio ≤ 1.2; plugin UI ≤ 2 ms p95 at 60 Hz (≤ 1 ms at 120 Hz); echo next frame p95, correction within two frames p95 |

First proofs, in order: generated glow inspector, dock panel and appended Effect Controls section in EffectCraft, then
FilmCraft with the same digest; the Info replacement in both; the suggestions pane in WordCraft and DesignCraft.

## Spine change requests

Decided:

1. **Add "mount" to the words.** Done in spine section 11, without a lead decision: a mount is one live view in one
   slot in one window, with its own generation.
2. **View and provider kinds and their slots.** `ui.page`, `ui.lane`, `ui.overlay` and the Provider
   `ui.decorations` are in spine Appendix A; D33 keeps `ui.decorations` as the one name for item badges; D36 folds
   dialogs into `ui.page` in the `dialog` slot; D35 adds the `workspace`, `clip-editor` and `instrument-window`
   slots; D28 makes every slot state its audience. Spine section 7 lists the slots of section 6.1 except quick
   actions (request 4).
3. **A processor's `overlay` runs in the session.** Done in spine Appendix A, without a lead decision: a Processor
   entry may carry one session-side `overlay` function. [kinds.md](kinds.md) names it the `interact@1` extension,
   which section 2.9 follows.

Open:

4. **Quick actions slot.** Section 6.1 has a quick actions slot (Qa) that spine section 7's slot list lacks. Add it,
   or fold it into the context menu slot.
5. **`anim@1`.** Section 2.6 shows keyframe affordances only where the slot "offers `anim@1`", but the extension
   registry ([kinds.md](kinds.md) section 3.2) has no such entry. Register it, or make keyframe support a plain slot
   property in the offer.

## Open

1. **Turn cost.** The 1.5 ms per small turn is an estimate. Measure Wasmtime and browser-worker turns with real
   trees before fixing the 50 ms budget and the 4 ms frame share.
2. **Replaceable panels beyond Info.** Which panels the owner wants opened next, in which apps.
3. **Craft UI pin convergence.** Items 1-14 and 16 of section 13.1 need one craft-libs revision per app, and the web
   accessibility bridge (`attach_accessibility_canvas`) exists only on newer pins; the owner decides whether apps
   bump to a common revision before any app, desktop or web, offers views.
4. **Shortcut ownership.** May plugins suggest default chords, or only appear in the palette until a user assigns one?
