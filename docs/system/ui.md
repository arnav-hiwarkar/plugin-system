# Plugin UI

12 December 2026 · Design, not yet built · Chapter of `docs/system/`, under [the spine](00-spine.md)

**Revision 2 (12 December 2026).** Applies D51 (sdk.md signatures: `View::ui(&mut self, ui, cx)`, the `Tool` trait
of sdk.md section 5.13, `Marks`, constructors in the builder), D56 (limits by name, section 12.1), D57, D58 (Jobs
list), D59 to D61 (plugin data, plain consent lines, stale badge), D63 to D66 (publication review, saved locations,
store, model packs), D68 (licences), D75 (plan previews), D76, D78 (bound pages, `Preview`, staged preview in a panel,
`view3d@1` orbit), D79, D80 (`IdMatte`), D81 (hover, parts, stroke targets, rest ticks, `pick3d@1`, app state,
keywords, show tools), D84, D85 (audio meter and bypass), D87 (show events), D92 ("Edit in"), D97, D98, and the rows
of needs/CONTRADICTIONS.md that name this chapter: X-002, X-009, X-014, X-022, X-043, X-046, X-061, X-073, X-074,
X-077, X-103, X-104.

Everything a plugin can put on screen in a Craft app, and how the host runs it. It uses the spine's words and builds on
the archived kit (`archive/pre-redesign-20261212` of `plugins-craft-extensions`: `crates/plugin-sdk/src/{ui,
viewer,wire}.rs`, `crates/plugin-host/src/panel.rs`, `crates/plugin-ui/`) and on
[research/ui-audit.md](research/ui-audit.md). Nothing here is built and nothing was measured. Limits are cited by
their name in [limits.md](limits.md) with the value beside them; limits this chapter needs that limits.md lacks are
proposed in section 12.1. Cost figures marked "est." come from the audit's cost model: one small turn ≈ 0.25 ms codec
+ 0.75 ms guest + 0.5 ms apply ≈ 1.5 ms. Author-facing names and signatures are sdk.md's (D51).

Words this chapter adds (all inside the spine's View and Tool shapes):

| Word | Meaning |
|---|---|
| View | An entry of the View shape, or the tree it builds |
| Mount | One live view in one slot in one window, with its own generation. A panel floated twice is two mounts |
| Turn | One session call that delivers input to a mount, runs `ui` and returns a reply |
| Node | One element of a view tree: a widget, a layout box or a canvas |
| Key | A node's stable identity inside its mount |
| Draft | An uncommitted value the host holds while the user drags or types |
| Pending state | Uncommitted document edits the host holds for a bound page, a staged panel preview or a gesture; shown, never saved |
| Projection | Read-only data a slot hands to a view (the instance's parameters, the selection summary, a frame tap) |
| Preview | A host render of a source shown inside a view. Its pixels go to the screen, never to the plugin |

## 1. Model in one page

The plugin describes; the host draws with Craft UI. Guest code never runs on the UI thread and never paints.

```text
 plugin session actor (kit worker thread,               app UI thread (Craft UI, every frame)
 browser worker or helper process)
 ViewTurn{events, projections, pages} ──►               retained tree per mount (last accepted revision)
   pass 1: ui() sees the events, state changes          layout, paint, scroll, focus, caret, IME, hover,
   pass 2: ui() with no events builds the tree          tooltips, animation, accessibility, hit tests,
   SDK diffs it against the last acknowledged tree      local echo of drafts, previews, cursors
 ◄── ViewReply{Same | Patch | Snapshot, pages, intents}  validated off-thread, swapped at a frame boundary
                                                        events with interest ──► queue ──► next turn
```

**What the plugin writes.** A struct that implements `View` (sdk.md section 5.12). Its `ui` method calls builders on
`Ui`; each call adds a node and returns a response that reads this turn's events. `Ui` holds widgets and nothing
else, so a helper that takes `&mut Ui<'_>` works in any view. `ViewCx` holds everything that reaches outside the
view: the document, watches, timers, taps, images, reports, intents, pages. This is the archived `Panel::ui` style
(`crates/plugin-sdk/src/ui.rs:10-12`), kept because it needs no callbacks across the boundary. One trait serves every
view kind (panel, inspector section, page in any host frame, dialogs included, status item).

```rust
pub trait View: Entry {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>);
}
```

`ui.param`, `ui.overlay` and `ui.lane` use the sibling traits `ParamEditor`, `Overlay` and `Lane` of sdk.md section
5.12 (sections 2.8 and 5.3 here).

**State lives in three places.** The plugin owns its `View` struct (model, query, selection, sort) for the life of
the mount. The host owns presentation state keyed by node key (scroll, expansion, focus, caret, preedit, column
widths, split ratio, preview pan and zoom, drafts, loaded pages); bounded presentation preferences survive in the
workspace. The app owns the document, undo and selection. A widget showing a plugin value takes `&mut` to the field
(`ui.slider(&mut self.gain, 0.0..=4.0)`): the host shows a draft while the user edits and the SDK writes the
committed value into the field in the next turn. A widget bound to app data (`Bind::param_of`, `Bind::prop`) never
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
| A watched topic changed (`cx.watch(Topic::Selection)`, document revision, the slot's own projection, app state) | Resizing within a size class (`Compact` < 240 lp, `Regular`, `Wide` > 480 lp) |
| A timer it set fired (`cx.after(ms)`, `cx.every(ms)`, period at least `ui.timer` (100 ms)) | Theme, scale or locale change (host resolves tokens and messages) |
| Instance-local `Topic::Shared` or admitted `Topic::Record(id)` changed (D117) | Tooltips, host animation, accessibility queries, measurement passes |
| A job or host call it started completed; a frame tap delivered (at most the declared rate) | Dock moves within one window |
| The size class changed and the view read `cx.size_class()` | Preview pan, zoom, compare split, render progress |
| The host dropped the mount's pending state (`Topic::Pending`, section 8.2) | |

**Threads and admission.** `ui` runs on the plugin's session actor (spine section 4). The app UI thread never waits:
it paints the last accepted tree and local drafts. Replies are decoded and validated on a kit worker and swapped at
the next frame boundary together with hit regions and accessibility nodes. One turn is in flight per mount. Motion
and latest-value updates coalesce by node and gesture; clicks, keys, text commits, Begin, Commit and Cancel never
coalesce and never cross a terminal event. Per mount the queue holds `ui.queue` (256 records or 256 KiB) with
`ui.queue.terminal` (16) records reserved for terminal events, and `ui.gestures` (16) active gestures; when full the
host greys the mount's actions and shows Busy before refusing input. Cancel and revoke use a fixed-size signal
outside the queue.

A turn is a call of the View row of [limits.md](limits.md) section 3: `call.memory` (64 MiB), `call.work` (100 ms),
`call.elapsed` (500 ms), `call.output` (2 MiB), `call.host_calls` (64). `call.overruns` (3) overruns in a row suspend
the mount (section 7.3). Host work for all mounts shares `ui.frame.share` (4 ms per frame).

**Text.** Every visible string is a `Text`: `t!("msg.id", name = value)` from `locales/<tag>.toml`, or
`Text::data(s)` (user data, never translated, always bidi-isolated; `&str` converts to it). `cx.memo::<T>(key)`
keeps up to `ui.memo` (16 KiB) of presentation state per mount in the workspace, never document data.

### 1.1 Cost per interaction

Plugin calls per mount. Estimates assume 1.5 ms per small turn (est.).

| Interaction | Plugin calls | Host work |
|---|---|---|
| Idle visible panel, 10,000 repaints; hidden panel | 0 | Paints the retained tree; a hidden mount gets one turn on reveal if a watch changed |
| Hover, tooltip, focus ring, scroll inertia, theme switch | 0 | Local |
| Generated parameter slider, 240-sample drag | 0 UI calls | Draft and preview render through the processor's plan (compute, not UI); one transaction on release |
| Slider on a bound page (`Bind::param_of`), 240-sample drag | 0 | Draft in the page's pending state; canvas and `Preview` re-render from it (section 8.1) |
| Custom slider on a plugin field | 1 on release; `.live()`: Begin + up to `ui.live.rate` (30 Hz) + End | Draft echo every frame |
| Text field, 20 characters typed | 1 on commit (Enter or blur); `.on_change()`: 1 in flight, latest text | Caret, selection, IME, local undo |
| Search field | 1 per 150 ms typing pause, plus 1 on Enter | As text field |
| 100,000-row virtual list, 40 visible | Pages 0-1 in the mount reply; 0 inside loaded cover; 1 per new page frontier; End: 1 (pages 780-781); full scan 781 (pages of `ui.list.page`, 128 rows) | Page cache, anchors, focus pinning, skeletons |
| Same list from a host source (`ListSource::doc`) | 0 | Reads app data directly |
| Button click; static context menu pick | 1 | Press feedback, menu, keyboard |
| Canvas at 120 Hz with host animation, feeds or bound handles | 0 per frame | Animates declared properties |
| Canvas scene change; `request_frame(120)` | 1 per change; at most display rate, one outstanding | Skips frames when the plugin is slow |
| `Preview`: pan, zoom, compare split, playhead move | 0 | Renders the source on the GPU (compute charged to the source, not the view) |
| Preset grid: 24 thumbnails with overrides | 1 to set the overrides | 24 thumbnail renders, visible first (section 3.9) |
| Tool drag (`Samples::Latest`) | Begin + 1 in flight while moving + Commit | Handles and rubber band echo locally |
| Brush stroke (`Samples::All`) | Ordered sample chunks, 1 in flight; rest ticks at the declared rate | Host-drawn stroke echo |
| Tool hover (`.hover()`) | 1 in flight, latest only | Host hit test with parts (section 5.4) |
| Frame-tap scope at 30 Hz | Up to `ui.tap.rate` (30 Hz) while playing; 0 paused or hidden | Drop-oldest; playback never waits |

### 1.2 Mount lifecycle

```text
Closed ── open / restore / slot shown ──► Mounting ── first valid reply ──► Live ◄── reveal ── Hidden
   ▲                                          │ fails                         │  └── hidden ──►
   └── close / entry off / revoked ◄── Suspended(why) [Retry] [Details] ◄─────┘ trap, call.overruns, failed resync
```

The host-issued mount token binds profile, app, digest, entry, slot, workspace, window, document incarnation and
generation; the plugin sees only an opaque id, the slot id and the size class. Closing a mount drops the `View`, host
state, drafts, pending state, captures, popups, IME, pages and accessibility children together (section 13.1 item 1).

### 1.3 Data and edits from a view

A view runs in the session, so `cx.doc()` gives it the same `Doc` a command gets (spine section 6; sdk.md section 7),
limited to the entry's `type Access`: reads, and edits in one transaction (`cx.doc().edit(label, |tx| …)`), one undo
step. Bulk reads page: `query.project::<T>()` returns a `Page<T>` of plain values, one host call per page of up to
`query.page.rows` (4,096 rows or 1 MiB); `query.page()` returns leased handles. Bulk edits take lists
(`tx.set_many`, `tx.items_patch`, `tx.move_rows`); one list is one step of `draft.steps` (1,000) and a View draft
holds `draft.bytes` (8 MiB) of inline values, with raster and blob content by reference (D57, D77).

An entry that declares `common::OwnData` may write parameters, placement data and blobs on placements of its own
package; `common::OwnFrames` lets it read the frames of the inputs bound to its own placement (D60). Neither is a
consent family (section 10.1).

Prefer watched topics to polling: `Topic::Selection`, `Document`, `Time`, `Tool`, `Node(id)`, `Prop(id, key)`,
`Instance`, `Shared`, `Pending`, `Findings`, and app state `Topic::App(AppState::Foreground)`, `Background`, `Brush`
(section 5.4). A panel may move the app's viewer with `cx.intent(Intent::seek(time))`, a host action with no
permission (D98).

## 2. Parameters

A parameter struct with a derive is the main UI of every processor and of many commands and tools. The host builds
the inspector, keyframing, presets, undo, automation and dynamic visibility from it with zero UI calls. It replaces
the archived `params!` macro (`crates/plugin-sdk/src/typed.rs:437-481`) and keeps its readable type errors
(`#[diagnostic::on_unimplemented]`, `typed.rs:319-423`). The derive, its attributes and the wire form of each type
are sdk.md section 4; this section covers what the host builds from them.

### 2.1 The derive

```rust
#[derive(Params)]
#[params(version = 2, migrate)]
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
code runs), typed ids (`GlowParams::RADIUS: ParamId<f32>`), the decoder the host uses for `plan` and `run`, and with
`migrate` a call to the struct's `Migrate` impl (sdk.md section 4.5).

| Attribute | What the host builds |
|---|---|
| `id = "radius"` | Stable id, default the field name. Renaming a shipped id without `id` fails `craft-ext check` (it diffs against the previous schema) |
| `name`, `help` | Label and tooltip; default label from locale key `param.<id>.name` |
| `range`, `soft`, `step`, `precision`, `scale = Scale::Log` | Hard limits, slider span (typing may exceed `soft` up to `range`), keyboard step, digits, mapping |
| `unit`, `default` | Canonical unit (2.3), reset target |
| `group = "colour/advanced"`, `order` | Host section path and order. Default order is declaration order. Sections have a disclosure, group reset and search with group path |
| `show_if`, `enable_if`, `why`, `min_from`, `max_from`, `link` | Host-evaluated predicates, derived bounds and linked editing (2.5) |
| `static`, `expression`, `hidden` | Not animatable; the app's expression affordance; saved and keyed but never shown |
| `editor = "entry-id"` | The package's `ui.param` entry draws the editor cell (2.8) |
| `action = "entry-id"` | On a `Button`: the command or job of this package that the button starts |
| `handle = point(space)`, `radius(centre)`, `angle(centre)`, `rect(space)`, `gradient(space)` | Host-drawn on-canvas handle (2.9) |

`#[derive(ParamEnum)]` on a fieldless enum gives a choice keyed by variant name (or `#[choice(id = "…")]`). Adding a
variant is compatible; removing one needs a migration.

### 2.2 Parameter types

The types and their wire forms are sdk.md section 4.2. The host draws each with a generated editor and keeps a fallback
editor, so a parameter stays editable in an app without the specialist widget.

| Rust type | Generated editor | Fallback |
|---|---|---|
| `f32`, `f64`, `Percent` | Slider + number field | Number field |
| `i32`, `i64`, `u32` | Stepper; slider if `soft` | Number field |
| `Angle` | Dial + number; turns shown past 360° | Number field |
| `Length`, `TimeValue`, `TempoSync` | Number with unit menu; time field; tempo-synced rate menu | Number field with unit |
| `Point2`, `Point3`, `Size2`, `Rect` | Linked fields + pick-in-view; aspect lock; canvas rectangle | Fields |
| `Transform2`, `Transform3`, `Matrix3`, `Matrix4` | The app's transform group; grid of fields | Fields |
| `Colour`, `ColourWheels` | Swatch + host colour picker, alpha, eyedropper; lift, gamma, gain wheels | Channel fields |
| `Gradient`, `Curve`, `Envelope`, `Steps` | Host gradient, curve, envelope and step editors; at most `param.list` (256) stops, knots or steps | Stop, knot or step table |
| `bool`, `ParamEnum`, `Flags<E>`, `Choice` | Switch; dropdown (segmented when 4 or fewer short options); check list; dynamic menu | Same |
| `String` | Text field; `multiline` text area; at most `param.string` (64 KiB) | Same |
| `Font`, `Date` | Host font picker; date field | Text field |
| `NodeRef<K>`, `ParamRef<T>`, `AssetRef<K>` | Host picker filtered to K + pick-in-view; missing state | Picker list |
| `IdMatte` | Picks an id from the input's id plane with an eyedropper in the viewer (D80) | Id list |
| `FileRef` | Host file field: Choose, Reveal, Clear, missing state; the picker is the grant (closes S1) | Same |
| `PathValue` | Draw-on-canvas path | Anchor table |
| `Button` | Button; starts the `action` entry | Same |
| `Group<T>`, `List<T>` | Collapsible section; repeating group with add, remove, reorder, at most `param.list` (256) items | Same |
| `Custom<T: Data>` | Only the plugin's editor; at most `param.custom` (256 KiB) | Summary and Reset |
| `Seed` | Number + New seed | Number field |

The fallbacks fix `crates/plugin-ui/src/controls.rs:292-320`.

### 2.3 Units

Stored canonical, converted by the host: `Px` (shown in the ruler unit), `Pt`, `Mm`, `Seconds` (timecode or frames
where the app has a timebase), `Frames`, `Beats`, `Hz`, `Db`, `Semitones`, `Percent`, `Degrees`, `Kelvin`, `Stops`,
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
| Keyframe toggle, previous, next | Parameter animates and the slot offers `anim@1` (D43) | Add or remove a key at the host clock |
| Expression | `expression` and the app has an evaluator | Host editor; row shows driven value and diagnostics; Disable expression. A call to a function of a missing package keeps its last baked value and shows a diagnostic (D70) |
| Automation lane | Audio and timeline apps whose slot supports it | Lane in the app's timeline or mixer |
| Mixed value | Several instances selected | "—"; an edit sets all |
| Missing reference | `NodeRef` or `FileRef` target gone | Warning tone, Relink, value kept |

Unsupported affordances are absent, not disabled.

**Presets.** The host owns the Presets menu: factory presets, user presets, Save, Rename, Delete, Reset all. A preset
is one payload: parameter values, and optionally the entry's opaque state and stages ([persistence.md](persistence.md)
section 9). The author writes `presets/<entry-id>/<preset-id>.toml`; `craft-ext pack` checks it against the schema
and writes `.craftpreset`; user presets use the same form (D54). Applying one is one validated edit in one of two
modes. `PresetMode::Merge` sets the preset's parameters and keeps everything else. `PresetMode::Replace` resets
parameters the preset does not name to their defaults and replaces state and stages whole. The menu applies Merge;
it offers "Apply, replacing" when the preset carries state or stages. A preset never carries grants, code, action
ids or handles; an older one runs the entry's `Migrate`; unknown fields are listed first. A browser that shows each
preset on the user's own frame uses `Preview` with overrides (section 3.9).

### 2.7 Edit path

```text
drag ─► host draft (mount, instance, fields, base revision, clock, grant epoch, gesture) ─► echo every frame
     ─► preview render with draft values (private: never saved, exported or cached as final)
release ─► revalidate binding, range, target, clock, grant ─► one transaction ─► one undo step
Escape, lost capture, target gone, clock changed, invalid, unchanged ─► no history entry
```

A concurrent accepted edit to the same value wins by revision; the draft is dropped. A host-bound control takes a
`Bind`:

| `Bind` | Target | Used by |
|---|---|---|
| `Bind::param(id)` | A parameter of the placement the marks belong to | `interact@1` marks, element grips |
| `Bind::param_of(&placement, id)` | A parameter of a named placement | Views, pages, tool marks, HUD readouts |
| `Bind::prop(node, prop)` | A document property; needs the edit operation in `type Access` | Any host-bound control |
| `Bind::free(id)` | Nothing: drags go to the tool's `gesture` | Tool marks |
| `Bind::Placement(id)`, `Bind::Draft(pending)`, `Bind::Unbound` | What a page shares its pending state with | `cx.open_page` (section 8.1) |

A bound control uses the path above with no plugin calls. Inside a bound page (section 8.1) it edits the page's
pending state instead of committing.

### 2.8 Custom parameter editors (`ui.param@1`)

An entry can replace the editor cell of one parameter, or of a declared group, with a view. The host keeps the row
(label, keyframe toggle, reset, menu, mixed state). The cell receives a `Draft<T>` and nothing else.

```rust
pub trait ParamEditor: Entry {
    type Value: ParamValue;
    fn ui(&mut self, ui: &mut Ui<'_>, value: &mut Draft<'_, Self::Value>);
}
```

`Draft<T>` has `get`, `begin`, `set` (update inside a gesture: echo and preview), `commit`, `cancel` and `set_once`.
Host widgets given the draft (`ui.curve(value)`) drive it themselves with zero calls until commit. A compound editor
declares every field it writes (`#[params(editor = "light-rig", fields(pos, aim, cone))]`); they commit together.
On a trap, overrun or missing entry the cell shows the generated editor; the row menu always offers it.

### 2.9 On-canvas parameter controls

1. **Declared handles** (`handle = …`): drawn by the host over the viewer while the instance is selected, mapped
   through the app's space transform, snapped, edited as a draft, one undo step. Zero plugin calls.
2. **The overlay function (`interact@1`).** A processor entry may implement `overlay`, the one session-side part of
   a Processor (D42). It runs in the session (not the compute pool) when the instance is selected and after each
   commit. The entry lists `interact@1` in `type Ext`; a slot that does not offer it shows the declared handles
   only. Geometry may reference parameters symbolically so the host redraws it during a drag without a call:

```rust
fn overlay(&self, _params: &BeamParams, marks: &mut Marks<'_>) {
    let (a, b) = (Pt::param(BeamParams::START), Pt::param(BeamParams::END));
    marks.space(Space::Layer);
    marks.line(a, b).stroke(Stroke::hairline(Ink::Accent));
    marks.handle(a).bind(Bind::param(BeamParams::START));
    marks.handle(b).bind(Bind::param(BeamParams::END));
    marks.circle(b, Len::param(BeamParams::WIDTH).times(0.5)).stroke(Stroke::dashed(1.0, Ink::AccentWeak));
}
```

`Pt::param`, `Len::param`, `Angle::param`, `.plus`, `.plus_x`, `.times`, `.rotate` are the only symbolic operations.
Anything else is recomputed by calling `overlay` on commit, or during a drag at up to `ui.live.rate` (30 Hz) when the
function calls `marks.live()`. `interact@1` handles also draw in a `Preview` of the placement and edit the same
pending state (section 3.9). Editable points belong here or in a tool, never in a passive `ui.overlay` (X-103).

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

### 2.11 Published inner parameters (`nest@1`)

A placement whose plan nests other entries (`Op::Entry`, D84) may publish inner parameters (`Published`) with stable
ids kept in its placement data. The host shows them in the placement's inspector as its own rows, under a group the
author names, with the same keyframe, expression and preset affordances. Editing one edits the inner value. A
published parameter the author later drops keeps its value and is listed as "No longer published" with Reset.

## 3. Widget and layout catalogue

Each node lowers to one Craft UI component the host already has (source index in the ui-audit,
`plugins-craft-libs/crates/ui-widgets/src/…` and siblings). The archived `Widget` enum (37 kinds,
`crates/plugin-sdk/src/wire.rs:2437-2624`) is replaced by this catalogue at `ui@1.0`; every archived kind has a row.

**Common properties** on every node: key, `tooltip(Text)`, `enabled(bool)` with `why(Text)`, `visible(bool)`,
`a11y_name(Text)` (defaults to the visible label), `a11y_description`, min/max width and height in lp, `grow(u8)`,
`align`, `tone` (normal, weak, accent, ok, warn, error). **Common events**: focus gained/lost (interest only),
context requested (when a context menu is attached), activate.

**Edit(T)** means Begin, Update(T), Commit(T), Cancel. Default delivery is Commit only; `.live()` adds Begin, Updates
at up to `ui.live.rate` (30 Hz) and End. **Pick(K)** selects by stable key. **Selection** carries keys, lead and
anchor. A screen index is never an action id (fixes archived menu indices, `crates/plugin-sdk/src/ui.rs:1098`).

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
| Icon | `ui.icon(Icon::Warning)` | host icon id or a package SVG asset (at most `ui.icon` (16 KiB), sanitised), tint role, description | — | image (or none if decorative) |
| Image | `ui.image(handle)` | logical size, fit, crop, sampling, alt text | activate (interest) | image |
| Thumbnail | `ui.thumbnail(source)` | node or asset reference, requested size, placeholder, badge; host-drawn, no permission (D79) | activate | image + button |
| FrameView | `ui.frame_view(source)` | node at time, crop, aspect; host-drawn, no permission (D79) | seek request | image |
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
| FileField | `ui.file(&mut Option<FileRef>, spec)` | purpose, read or write, types, saved locations of the package; opens the host picker (the pick is the grant) | chosen, cleared | button + text |
| TextField | `ui.text_field(&mut String)` | placeholder, max length, validator (regex subset, host-run), password-less | Edit(String) on commit; `.on_change()` | text box |
| Search | `ui.search(&mut String)` | placeholder, filters, recents | changed (debounced 150 ms), submit, clear | search box |
| TextArea | `ui.text_area(&mut String)` | rows, wrap, max length, read-only | Edit on blur or Ctrl+Enter | multiline text box |
| TextEditor | `ui.text_editor(&mut TextDoc)` | revisioned text, styled runs, read-only ranges, wrap | Edit(delta, revision), selection (interest) | multiline text box with runs |
| CodeEditor | `ui.code_editor(&mut TextDoc, lang)` | language id (host highlighter list), plugin tokens, diagnostics, folds, tab policy | Edit(delta), completion request, go-to | multiline text box |
| Tokens | `ui.tokens(&mut Vec<K>, source)` | allowed additions, reorder | add, remove, reorder, query | list of buttons + text box |
| Bound | `ui.bound(bind)` | the generated editor of the parameter or property a `Bind` names (section 2.7); host-driven, so a drag costs zero calls | none (host commits, or edits the pending state of a bound page) | as the generated editor |
| Shortcut | `ui.shortcut(command)` | shows and edits the user binding through the host keymap | rebind request (host resolves conflicts) | button |

Text editing stays on the host: caret, selection, preedit, local undo and clipboard UI. Only committed text or
revisioned deltas reach the plugin. A stale delta (older revision or broken UTF-8 boundary) is rejected.

### 3.4 Collections and the paging contract

| Node | SDK | Properties | Events | Role |
|---|---|---|---|---|
| List | `ui.list(&mut Selection<K>, |l| …)` | up to `ui.list.inline` (1,024) keyed rows inline; icons, badges, row actions, rename, reorder | Selection, Activate(K), rename(K, text), move(keys, before) | list, list item (position of total) |
| VirtualList | `ui.virtual_list(&mut Selection<K>)` | `total` (known or at least n), `revision`, row height hint, row template | page request, Selection, Activate, rename, move | list (virtual, set size) |
| Tree | `ui.tree(&mut Selection<K>)` | paged rows with depth, has-children, expansion (host or bound) | expand(K), children page request, Selection, move, rename | tree, tree item with level |
| Table | `ui.table(&mut Selection<K>)` | columns (id, title, width, min, sortable, pinned), sort (`&mut Sort`), paged rows of cells, editable cells | sort, column resize (host), page request, Selection, Edit(cell) | grid with row and column headers |
| TileGrid | `ui.tiles(&mut Selection<K>)` | paged tiles, aspect, min tile size, caption | page request, Selection, Activate, size changed (host) | grid of images |

Rows in VirtualList, Tree, Table and TileGrid are **templates**: up to `ui.row.nodes` (16 nodes, 4 KiB) from a
restricted set (Icon, Text, Badge, Thumbnail, CheckBox, Toggle, IconButton, Swatch, Progress, a small Canvas). This
keeps a page small and lets the host recycle row widgets.

**Paging contract.** (1) A view page is `ui.list.page` (128 rows); page `n` holds rows `128n .. 128n+127`. (2) The
host keeps the current, previous and next pages resident plus pinned rows (focused, renaming, dragged); it asks for a
page when the visible range comes within a quarter page of it, and for pages 0 and 1 at mount. (3) A request names
`(source key, revision, page)` and the reply repeats them; an old revision is dropped; two replies at one revision
with different keys for one row are a protocol error. (4) The plugin bumps `revision` when data, filter or sort
change; the host drops pages, keeps the anchor by key and intra-row offset, and asks again. (5) End asks for the last
two pages together (100,000 rows: 780-781). (6) Unloaded rows are skeletons with no actions, announced once; a
keyboard jump to an unloaded key loads, then focuses. (7) Selection is by key; Select all is
`Selection::All { except }` at a revision. (8) `ListSource::doc(query)` and `ListSource::findings_own()` are host
sources: the host fills declared templates from the app's data and the plugin gets no page turns. The `rows` closure
runs only for requested pages (section 14.2). A plugin that fills rows from the document reads them with
`query.project::<T>()`, whose pages of `query.page.rows` (4,096 rows) cover 32 view pages per host call.

### 3.5 Specialist controls

| Node | SDK | Properties | Events | Role |
|---|---|---|---|---|
| CurveEditor | `ui.curve(&mut Curve)` or `Draft<Curve>` | keyed knots, handles, axes, limits, interpolation, background plot | Edit(curve), Selection(knots) | group; each knot a slider pair; table alternative |
| GradientEditor | `ui.gradient(&mut Gradient)` | keyed stops, interpolation space, alpha | Edit, Pick(stop) | group; stops as list |
| ColourWheels | `ui.wheels(&mut ColourWheels)` | lift, gamma, gain, offset; master sliders | Edit | group of 2D sliders |
| TimelineStrip | `ui.timeline(view)` | rational timebase, extent, lanes of spans and markers, playhead projection | seek, Selection, Edit(span) | group; spans as list items |
| KeyframeStrip | `ui.keyframes(field)` | keyed points, interpolation, current time | add, delete, Selection, Edit(keys) | list of keys |
| KeyframeGraph | `ui.key_graph(fields)` | curves per field, tangents, value and time scales | Edit(keys and tangents), Selection | group; table alternative |
| NodeGraph | `ui.node_graph(&mut Graph)` | nodes, typed ports, edges, positions, viewport, allowed connections | connect, disconnect, Selection, Edit(positions), open | group; nodes as list with ports as buttons |
| Waveform | `ui.waveform(feed)` | peak feed (host or plugin buffer), channels, gain, range | seek, Edit(range), zoom (host) | image + slider for position |
| Spectrum | `ui.spectrum(feed)` | bins, frequency scale, level scale, averaging, peak hold | probe, reset peaks | image with summary text |
| Meter | `ui.meter(feed)` | unit, thresholds, hold, orientation | reset peaks | meter (value polite, not per tick) |
| Histogram | `ui.histogram(data)` or `ui.histogram_of(target, StatSpec)` | channels, log scale, clip markers; `histogram_of` is computed and drawn by the host, values never reach the plugin, no permission | probe | image with summary |
| Scope | `ui.scope(kind, feed)` | waveform, parade, vectorscope (host implementation `imaging/src/ui/scopes/*`) | probe | image with summary |
| Plot | `ui.plot(|p| …)` | keyed series, axes, legend, ranges | probe, Edit(range), toggle series | figure with table alternative |
| Preview | `ui.preview(Preview { source, overrides, region, scale })` | the host's render of a placement, entry, stack, item or plan; overrides, region, scale, before and after, pan and zoom, orbit with `view3d@1` (section 3.9) | activate (interest); none while playing | image with summary |
| FrameViewer | `ui.frame_viewer(clip)` | frames of a clip with a host transport, zoom and pan; tools scoped to it | gestures only | image + transport |
| Viewer3d | `ui.viewer3d(scene)` | host meshes, paths and points in 3D with host orbit, lights and picking | picks only | image with summary |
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
| Progress | `ui.progress(f32)` or `ui.job_progress(&job)` | determinate or not, stage text; for a job: Pause, Cancel, Resume as in the Jobs list (section 8.3) | pause, cancel | progress bar |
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
the host), and submenus, within `ui.menu` (depth 4, 256 items per menu). `menu.lazy()` asks the plugin for items in
one turn when opened, for menus that depend on fresh data. Panel menus (`ui.panel_menu(|m| …)`) merge into the
host's panel header menu below the host's own items. Right-click and Shift+F10 open the context menu of the focused
node. Right-click on a list row selects it first (archived conformance case).

### 3.8 Drag and drop, tooltips, popovers

`node.drag_source(Payload)` and `node.drop_target(accept)` take typed payloads: `Payload::nodes(ids)`, `text`,
`colour`, `asset(handle)`, `own(type_id, bytes)` (same package only, at most `ui.drag.own` (64 KiB)). The host draws
preview, insertion marker and forbidden state with zero calls; a drop is one turn with a `Dropped` value re-validated
at drop time. OS files dropped on an entry that declares `files::Open` arrive as read-only `FileRef` handles for
exactly those files (the drop is the pick); without it nothing is delivered (fixes EffectCraft `plugin_view.rs:920`).
Every drag has a keyboard alternative (Ctrl+↑/↓, or Cut and Paste). `.tooltip(t)` is static and free;
`.tooltip_lazy()` costs one turn after the hover delay, cached by revision. `ui.popover(anchor, &mut open, |ui| …)`
shows a body within `ui.popover.size` (480 × 640 lp) that closes on Escape, outside click and focus leaving.

### 3.9 Preview

`ui.preview(Preview { source, overrides, region, scale })` shows the host's own render of a source inside a view
(D78). The host renders it on the GPU with the plan an export would use, at preview quality, and draws it. The pixels
go to the screen, never to the plugin: no `ViewTurn` carries them, and a preview needs no permission (D79). A plugin
that needs the numbers asks for them under `media.read` with `cx.pixels(target, RenderSpec { region, scale, isolate,
trim })` or `cx.stats(target, StatSpec)` ([document-api.md](document-api.md) section 10).

```rust
pub struct Preview {
    pub source: PreviewSource,
    pub overrides: Overrides,
    pub region: Region,
    pub scale: PreviewScale,
}

pub enum PreviewSource {
    Placement(PlacementId),
    Entry { entry: EntryId, on: NodeId },
    Stack(NodeId),
    Item(ItemId),
    Plan(FamilyPlan),
}
```

| Source | Shows | Typical use |
|---|---|---|
| `Placement(id)` | The placement's output: the pending state of a page bound to it (section 8.1), otherwise the committed state | Filter designers, smart-filter editors |
| `Entry { entry, on }` | An entry of this package applied to a node that has no placement of it | "What you will get" before applying; look browsers |
| `Stack(node)` | The node's evaluated stack, with any pending state | Before and after of a whole layer or clip |
| `Item(item)` | A catalogue item (a library photo or clip) with its develop settings | Culling and retouch views in LightCraft (G-LGT-15) |
| `Plan(plan)` | A typed export plan (`FamilyPlan`, D75) drawn by the host's plan viewer: imposition sheets with marks, a toolpath simulation, a planar placement layout | Imposition and CAM previews before export (X-022) |

**Overrides.** `Overrides::params(values)` or `Overrides::preset(id)` replaces parameter values of a `Placement` or
`Entry` source for this preview only; the document never sees them. One preview per preset makes a preset grid on the
user's own frame (G-FLM-21). A mount shows at most `ui.preview.full` (4) previews at full scale and `ui.preview.thumbs`
(64) thumbnails; past that the host shows placeholders. Thumbnails render visible first, behind the canvas render,
and stop when scrolled away.

**Region and scale.** `Region::Whole`, `Region::Rect(space, rect)` or `Region::Selection`; `PreviewScale::Fit`,
`Fill`, `Factor(f64)` or `Thumbnail(lp)`, a thumbnail being at most `ui.preview.thumb` (256 lp) on its longest side.
`.at(time)` fixes the time; otherwise the preview follows the playhead and renders when playback stops.

**Before and after, pan and zoom.** `.compare(Compare::Split | SideBySide | Toggle)` shows "before" as the source
without the entry (`Placement`, `Entry`) or the committed state (when pending). The split position, pan and zoom
(wheel, pinch, space-drag, 1:1, Fit) are host presentation state with zero calls. `.linked(key)` links pan and zoom of
previews that share the key; `Link::Viewer` links them to the app's viewer.

**Handles and tools.** A `Placement` preview draws the placement's declared and `interact@1` handles, which edit the
same pending state as the canvas. `.tools(&["spot-tool"])` scopes package tools to the preview; the host maps their
spaces through the preview's region and scale, so a stroke drawn in a designer lands where it would on the canvas.

**3D (`view3d@1`).** `.orbit()` on a `Placement` or `Entry` preview of an entry of the same package that draws with
`draw@1` gives a host-owned orbit camera: orbit, pan, dolly, frame all and reset, with zero calls. The host passes the
orbit camera to that entry's plan as the view camera for this preview only; the document's camera is untouched. The
view lists `view3d@1` in `type Ext` and the slot must offer it; EffectCraft offers it in `workspace` and `dialog`
pages (D78).

**Progress and failure.** While a render is out the last frame stays with a host progress ring. A failed render shows
the entry's error card. Rendering is compute charged to the source's placement, not to the view's turn.

**Audience.** A preview in a public slot shows only what the audience surface already shows (section 6.3).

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
        c.hit(i as u32, HitShape::circle(k.at, 8.0)).cursor(Cursor::Grab).drag().role(Role::Slider).name(t!("knot.n", n = i + 1));
    }
});
for ev in out.events() {
    if let CanvasEvent::Drag { hit, phase, at, .. } = ev {
        self.move_knot(*hit, *phase, *at);
    }
}
```

Coordinates are logical points with the origin at the canvas's top-left (or a declared `view_box`). The plugin never
sees physical pixels; `c.scale()` gives the device scale read-only for hairline decisions. A canvas hit region's
geometry is a `HitShape`; `Hit` is the host's hit on a document path (section 5.4).

### 4.2 Display list items

| Item | Fields | Limit |
|---|---|---|
| `Path` | move, line, quad, cubic, arc, close; even-odd or nonzero | `canvas.verbs` (20,000 verbs per path) |
| Shapes | `line`, `polyline`, `polygon`, `rect`, `round_rect`, `circle`, `ellipse` (shorthand paths) | as Path |
| `Stroke` | width (lp or hairline), ink, cap, join, miter limit, dashes and phase | `canvas.dashes` (16 entries) |
| `Ink` | theme token, sRGB or linear RGBA, linear or radial gradient, interpolation space, spread | `canvas.stops` (16 stops); finite values |
| `Image` | `ImageHandle`, source crop, destination, sampling (nearest, linear), opacity | |
| `Text` | `Text`, type role, max width, wrap, alignment, auto direction; host shapes and picks fallback fonts | |
| `Mesh` | indexed triangles, positions, UVs, premultiplied colours, optional image | `canvas.mesh` (65,536 vertices) |
| `Symbol` / `Use` | define once, instance with a transform and ink override | `canvas.uses` (10,000 instances) |
| `Group` | finite invertible affine transform, clip (rect, round rect, path), opacity | |
| `Layer` | key, blend (normal, multiply, screen, add, overlay, difference), isolation, cache hint | |
| `Hit` region | id, `HitShape` (fill, stroke with tolerance, circle, rect, path), slop, cursor, behaviour (`click`, `drag`, `hover`), role, name, value | |

Paint order is list order. The host hit-tests in reverse paint order inside the resolved clip. Every hit region with a
behaviour needs a role and a name (`craft-ext check` and the host reject one without); hit regions become AccessKit
children of the canvas with their bounds. Decorative drawing has no hits.

**Limits per mount** (`canvas.mount`): 50,000 items, 400,000 path verbs, 20,000 hit regions, 5,000 semantic nodes,
32 layers, 8 group and 4 clip levels; `canvas.images` (64 MiB of images per mount, 8 MiB uploaded per turn).
Reservations are charged across all mounts of a package before decoding. Over a limit the reply is rejected whole and
the last good list stays.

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
non-shader fallback drawing (D6; D23 and D96 name the `image`, `canvas` and `surface` interfaces;
[compute.md](compute.md): naga, loop cap, no storage writes). It runs on the app's wgpu device in its own full-screen
fragment pass of the core shader profile (D39), clipped to the rectangle. The shader declares no bindings: the
`canvas` prelude gives it the host's `Canvas` uniform (size, scale, time), the entry's `Params` (the SDK generates a
typed writer) and textures (`ImageHandle`s or host feeds) with a sampler, within `canvas.shader` (64 uniform slots,
4 textures). Uniforms are set in a turn, bound to a host clock, or bound to a widget's draft
(`u.bind("gain", slider_node)`) so a slider drives the shader with zero calls. Output is premultiplied RGBA
composited in place. The host downsamples or pauses a shader over its GPU slice. Hits and semantics come from a
display list on top (`.overlay(…)`); a shader adds no hits. The fallback is a static image or a display list plus a
text description; the host shows it without wgpu, on device loss and in the accessibility tree, and `craft-ext check`
refuses a shader canvas without one. Section 14.3 uses one (`shaders/vectorscope.wgsl`: log of density times gain,
mapped to colour).

### 4.6 Images, textures and frame taps

- `cx.images().put(key, ImageData::rgba8(w, h, &bytes))` returns an `ImageHandle`; bytes travel in an output buffer
  of the turn, not in the message, and count against `canvas.images`. `r32f` and `rgba16f` exist for shader data.
  `ImageHandle::asset(path)` names a package asset the host decodes once.
- `cx.tap(Tap::viewer().size(256).format(TapFormat::Rgba8).max_hz(30))` subscribes to the app's viewer output,
  reduced on the GPU and delivered drop-oldest as a turn input buffer, at most `ui.tap.rate` (30 Hz). Taps are the
  `taps@1` extension of `ui.panel`, `ui.page`, `ui.status` and `ui.lane` ([kinds.md](kinds.md) section 3.2): the
  entry lists it in `type Ext`, the slot must offer it, and it needs `media.read` because these pixels reach the
  plugin. A tap never delays playback; hidden mounts get nothing. `Tap::audio_bus()` delivers sample blocks the same
  way. To show pixels without reading them, use `Preview` (section 3.9).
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

**Capture, focus, IME.** A press on a `drag` hit region or a canvas with drag interest captures the pointer for the
mount until up or cancel; one capture per pointer. A canvas with key interest or interactive hit regions is focusable:
Tab enters, arrows move between hit regions, Enter activates, Escape leaves; the host draws the focus ring.
`c.text_input(rect)` marks an IME area: the host places the candidate window at the caret, keeps preedit local and
delivers commits only. Cancel comes with the last point on Escape, blur, hide, modal, capture loss or revoke; a
display change mid-drag re-maps.

### 4.8 Scale and theme tokens

Geometry is in logical points; `Stroke::hairline()` is one physical pixel at any scale; images declare logical and
pixel size. `Ink` tokens: `Surface`, `SurfaceRaised`, `SurfaceSunken`, `Text`, `TextWeak`, `TextDisabled`, `Line`,
`LineWeak`, `Accent`, `AccentWeak`, `AccentText`, `Focus`, `Selection`, `Ok`, `Warn`, `Error`, `Info`,
`Series(0..8)`, mapped to Craft theme roles (`theme/src/tokens/color.rs:7-145`); type roles to `TypeRole` and motion
to `MotionTokens` (`tokens/type_motion.rs:32,170`). High-contrast themes remap tokens, not literal colours; literal
data colours need a non-colour cue in semantics.

## 5. Viewport integration

The viewport is the app's document view. Plugins draw over it and edit through it with the Tool shape
(`tool.pointer@1`), passive `ui.overlay@1` views, and the `interact@1` marks of selected processor instances (section
2.9). All three draw into `Marks<'_>`, the canvas display list with the viewport additions of section 5.3.

### 5.1 Coordinate spaces

A plugin draws and receives input in a named space (sdk.md section 8.6). The adapter maps it to the screen once,
with the exact transform the app uses (crop, zoom, rotation, pixel aspect, preview reduction, display scale), and uses
the inverse for input. `Viewport` carries the view token (document incarnation, viewport, target, transform revision,
time) and `map(from, to)` between spaces.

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
| `Scene3d` | MC, TC, SO, CC, 3D views | input gives a host ray; picks return a depth-tested hit; needs the `view3d@1` extension of `tool.pointer`, `ui.overlay`, `geometry.snap` and `element.object`. A brush that paints on the rendered surface asks with `pick3d@1` (section 5.4) |
| `Screen` | all | lp relative to the viewport; HUDs and handle offsets only, never saved |

A space the app does not offer makes the tool or overlay unavailable there, with the reason in the Plugins window.

### 5.2 Bands

Bottom to top: document content; pending state (bound pages, staged previews, gestures); passive overlays; app
annotations (guides, grids, selection outline); the active tool's marks; handles; HUD; host chrome (rulers,
scrollbars, warnings). A plugin draws only in its band and cannot cover the selection outline, warnings or chrome.
Marks never reach exported pixels.

### 5.3 Marks, overlays and handles

`Marks` is the canvas display list plus `marks.space(Space)`; `marks.screen(|s| …)` for screen-sized parts anchored
to a space point; `marks.handle(pt).style(Square|Circle|Diamond|Rotate).bind(target)` with a `Bind` of section 2.7;
`marks.snap_targets(|s| …)` to add snap candidates; `marks.hud(anchor, |ui| …)` (section 5.6); and
`marks.tooltip(region, text)`. Bound handles are moved by the host with zero calls.

| Who draws | Trait | Handles | Hits, capture, keys | Tooltip regions |
|---|---|---|---|---|
| A tool | `Tool::overlay` (5.4) | Yes | Through the tool's `gesture`, `pointer` and `key` | Yes |
| A processor with `interact@1` | `overlay` (2.9) | Yes, bound to its parameters | Handles only | Yes |
| A passive `ui.overlay@1` | `Overlay::draw(&mut self, cx, view, marks)` | No | No | Yes |

A passive overlay has no handles, hits, capture or keys. It may declare tooltip regions: the host hit-tests them on
hover and draws the tooltip text itself; no event reaches the plugin (X-043). Editable points belong to a tool or to
`interact@1`, never to `ui.overlay` (X-103): `craft-ext check` refuses `marks.handle` in an `Overlay`, and the host
rejects a reply that carries one. Item badges are `ui.decorations`, not an overlay (D33, X-104).

### 5.4 Tools (`tool.pointer@1`)

Every viewport tool is one kind, `tool.pointer@1`: drawing tools, pens and brushes, selection tools, gizmos and
timeline tools differ only in what they declare, not in contract. 3D picks and handles are the `view3d@1` extension.
A command that asks for a point, distance or angle (`prompts@1`) asks the host for a pick: the host's own prompt line,
pick cursor and snapping answer it, and it does not drive a plugin tool ([kinds.md](kinds.md) section 2.9,
[adapter.md](adapter.md); X-014). Such a question may carry keyword options (`.keywords(&[..])`, at most
`prompt.keywords` (8)), which the host shows on the prompt line and as a menu; the answer is then the keyword (D81).

The trait is sdk.md section 5.13's, with one addition, `pointer`:

```rust
pub trait Tool: Entry {
    fn gesture(&mut self, cx: &mut ToolCx<'_, Self>, g: &Gesture<'_>, tx: &mut GestureTx<'_, Self>) -> Result<()>;
    fn overlay(&mut self, _cx: &ToolCx<'_, Self>, _view: &Viewport, _marks: &mut Marks<'_>) {}
    fn pointer(&mut self, _cx: &mut ToolCx<'_, Self>, _event: &PointerEvent) {}
    fn key(&mut self, _cx: &mut ToolCx<'_, Self>, _key: &KeyPress) -> KeyFlow {
        KeyFlow::Pass
    }
}
```

The tool's `Params` are its options: the host shows them in the app's tool options bar as a generated row, or with
`editor = "…"` through a `ui.param` entry. A tool declares its icon, name, cursor role, spaces, sample mode
(`Samples::Latest` for drag tools, `Samples::All` for brushes and pens), snapping policy, accepted target kinds and a
suggested shortcut (the host resolves conflicts and never assigns one silently). `Gesture` carries `phase()` (`Begin`,
`Update`, `Commit`, `Cancel`), `start()` and `latest()` in the tool's space, samples with pen fields, modifiers, the
host's snapped positions, the hit handle for `free` handles, the `Viewport` and the captured target.

What D81 adds to the pointer contract:

| Need | Contract |
|---|---|
| Hover | A tool registered with `.hover()` receives `PointerEvent::Hover { at, hit }` and `PointerEvent::Leave` through `pointer` while no button is down: one in flight, latest only. A turn may change the tool's state; the host then calls `overlay` again |
| Parts of a path | `hit` is `Option<Hit>`, the host's hit test on document paths of the tool's target kinds: `Hit { node, contour, anchor, part }` with `Part::{Anchor, HandleIn, HandleOut, Segment(t)}`, `t` in 0..1 from that anchor to the next. `g.hit()` gives the same at Begin. Reading the path itself still needs the read operation |
| Stroke targets | A brush tool declares `.stroke_targets(&[StrokeTarget::Layer, StrokeTarget::Mask, StrokeTarget::Channel, StrokeTarget::Selection])`. The host adds the choice to the options bar and `g.stroke_target()` gives the chosen target with its node; dabs and edits go there. A target the app lacks is not offered |
| Rest ticks | A tool registered with `.ticks(hz)`, at most `tool.ticks` (60 Hz), gets an `Update` with no new samples while the pointer is pressed and still; `g.tick()` returns how long it has rested. Brushes use it for build-up. Outside a gesture nothing ticks |
| 3D surface | Under `pick3d@1`, `cx.require::<Pick3d>().at(point)` returns the rendered surface under a viewport point: node, position, normal, UV and depth. MaterialCraft and TextureCraft offer it for 3D painting |
| App state | `cx.app_state(AppState::Foreground)`, `Background` and `Brush` return a `StateValue`; `Topic::App(..)` watches them; `cx.set_app_state(state, value)` sets the app's current colour or brush. It is a host action with no undo and no permission, accepted only in a turn caused by the user's input in that tool or view |
| Shows | A tool that lists `show@1` may be admitted in a show (section 6.3) |

Brush stages follow D17: a tool that paints through a `paint.brush` entry hands it samples; the host runs the stroke
and dab stages.

### 5.5 One drag, one transaction, one undo step

```text
Begin ───► host opens a gesture transaction on the captured target (base revision, time, grant epoch)
           tool.gesture(Begin, tx): tx stages edits relative to base
Update ──► host discards staged edits; tool.gesture(Update, tx) stages the full delta from base again;
           host shows the staged result as pending state (never saved, exported or undoable)
Commit ──► tool.gesture(Commit, tx) ─► host validates and commits once ─► one undo step named by tx.label()
Cancel ──► host drops staged edits; tool.gesture(Cancel) for cleanup; zero history
```

Restating from base makes coalescing safe (a skipped update loses nothing) and avoids drift. Brushes append samples
instead; the host keeps every sample of a committed stroke and cancels the stroke if samples were dropped. Pan and
zoom during a drag are re-projected; a changed target, time map or singular transform cancels. A gesture's staged
edits are a draft of `draft.steps` (1,000) and `draft.bytes` (8 MiB).

### 5.6 Snapping, cursors, HUD, options bar

- **Snapping.** The tool declares a policy (`Snap::points().guides().grid().pixel()`). The host gathers candidates
  from the app (guides, grid, bounds, anchors, keyframes, beats, cell edges), visible marks and the tool, resolves
  with a screen tolerance (6 lp), stable tie order and hysteresis, draws the winning guide with an accessible
  readout, and passes raw and snapped positions. The app's snap-override modifier disables it for the gesture.
- **Cursors** are roles: default, crosshair, pen, brush (host-drawn tip from a declared radius parameter), move,
  grab, grabbing, rotate, resize in 8 directions, text, pick, zoom, forbidden. No bitmaps. Restored on leave,
  cancel, blur and revoke.
- **HUD.** `marks.hud(anchor, |ui| …)`: a small view within `ui.hud.size` (320 × 160 lp), display widgets and bound
  readouts only, beside a point.
- **Options bar.** The tool's `Params`, in the app's tool options slot (EffectCraft `header.rs:228`, PhotoCraft
  `tools/slice_ui.rs:352`, VectorCraft `toolbar.rs:322`, TextureCraft `toolbar.rs:44`).

### 5.7 Cancellation

Zero history on: Escape; another tool selected; capture lost; window blur; a modal opening; target deleted, locked
or hidden; undo during the gesture; an ambiguous mapping after a time-map or transform change; device reset; entry
off or grant revoked; the tool's turn failing or overrunning. The tool gets `Cancel` when its session is alive; the
host drops staged edits either way.

## 6. Slots

The adapter registers its slots; `offers/<app>.json` lists them with version, projection, audience (section 6.3),
the extensions each offers, limits and obligations. Commands fill menus, toolbars and palettes; views fill panels and
sections; tools fill the tool palette. Two view kinds cover every framed and docked surface (D36): `ui.panel@1` is a
view the user docks, and `ui.page@1` is any view in a frame the host owns (import, export, settings, welcome, dialog,
workspace, clip editor, instrument window), chosen with `.slot(PageSlot::…)`. There is no separate dialog kind.

### 6.1 Slot types

| Slot | Code | Kind hosted | Plugin supplies | Cardinality | Host keeps |
|---|---|---|---|---|---|
| Dock panel / task pane | D | `ui.panel@1` | A view | Many; one instance unless `multiple` | Tab, title, close, float, dock layout, header menu, placeholder when missing |
| Inspector section | I | `ui.inspector@1`, generated params, `ui.param@1` | A section for a selected target kind, or params | Many, user order | Section header with provider name, collapse, order, the stale-data badge (8.5) |
| Element properties | I | `ui.inspector@1` bound to an Element kind | The Element's editor | One per Element kind | As inspector |
| Toolbar | T | Command | Icon, name, enabled predicate | Named groups | Overflow, order, customisation; a user may add a button that runs a command with saved arguments (D98) |
| Tool palette | R | `tool.pointer@1` | Tool | Many | Grouping, selection, shortcut |
| Tool options bar | R | The tool's `Params` | Generated row or `ui.param` editor | One per tool | Bar chrome, stroke-target choice |
| Main menu | M | Command | Item in a named group (`file.export`, `layer.new`, `effect.category`) | Many | Top-level menus, ordering, mnemonics |
| Context menu by target | C | Command with `target = Layer|Clip|Track|Path|Node|Text|Cell|Page|Asset|Keyframe|Canvas` | Item, visible when the target matches | Many, in a plugin section | Section, order, root |
| Status bar / footer | S | `ui.status@1` | A compact view within `ui.status.width` (320 lp) | Many | Position, overflow, priority, the Jobs item (8.3) |
| Timeline / track row | L | `ui.lane@1` | A lane view in `Timeline` space | Many | Row header, height, collapse, solo/mute |
| Clip editor (`clip-editor`) | Ce | `ui.lane@1` with `clip@1`, or `ui.page@1`, for a clip that holds an `audio.effect` placement with `clip@1` (D86) | A lane or page under one clip, in clip time | One open per clip | The clip's span and tempo map, transport, zoom and scroll, the placement that follows splits, moves and copies |
| Instrument window (`instrument-window`) | Iw | `ui.page@1` for an `audio.instrument` placement | The instrument's editor | One per placement | Window chrome, preset bar, host keyboard and MIDI input, the instrument's generated parameters beside it |
| Item badge | B | `ui.decorations@1`, a Provider (D33) | Icon, tone, tooltip, count per item id, answered as data, never a view | Many; `ui.badges.shown` (2) shown per item | Placement, overflow, drawing |
| Export page | X | `ui.page@1` (+ `io.exporter`) | A page with its own params | One per exporter | Dialog, destination picker, review and Export button (10.2) |
| Import page | Im | `ui.page@1` (+ `io.importer`) | A page | One per importer | Dialog, file picker, Import button |
| Settings page | P | `ui.page@1`, `PageSlot::Settings` | A page of the entry's settings | One per package | Window, search, Restore defaults |
| Welcome screen | W | `ui.page@1` card, Command | A card within `ui.card.size` (360 × 200 lp) or actions | Many | Layout, dismiss |
| Command palette | Q | Command | Searchable name, keywords | Many | Search, ranking, chord display |
| Quick actions | Qa | Command | Item near the selection | `ui.quick.shown` (3) shown | Mini toolbar |
| Node editor palette | N | `material.node` and other node processors | Node entries | Many | Palette, search, categories |
| Viewport overlay | V | `ui.overlay@1`, `interact@1` marks, tools | Marks | Many | Bands, section 5.2 |
| Dialog (`dialog`) | Dg | `ui.page@1`, `PageSlot::Dialog` | A page, unbound or bound (8.1) | One plugin modal per window | Frame, title with attribution, modality, button row, Escape (section 8) |
| Workspace (`workspace`) | Wk | `ui.page@1`, `PageSlot::Workspace` | A full-window page holding a self-contained editor, unbound or bound (8.1); may use the host widgets `Preview`, `FrameViewer`, `Viewer3d`, `Spectrogram` and `PianoRoll` and tools scoped to them | One per window | Window chrome, transport, Done and Cancel, the host's own render in `Preview` |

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

The four host-framed slots added by D35 and D36 are not columns above. Every app that offers views offers `dialog`
(the existing modal frame, section 8). `workspace` is offered by every app that offers views, once the shared
full-window frame exists (section 13.1 item 16). `clip-editor` is offered by SoundCraft, LoopCraft and FilmCraft, and
`instrument-window` by SoundCraft and LoopCraft; SoundCraft's plugin windows (`plugin_windows.rs:77,217`) are the
seam for both. Pages bound to a placement (section 8.1) need the placement-editor seam of section 13.2 in each app
with processor slots.

### 6.3 Audience and shows

A slot states its audience (D28). **Private** slots are seen by the user or presenter at their own screen: every
editing slot, the presenter view, notes, cue lists. **Public** slots are seen by an audience: a projected show, a
shared or recorded screen. The offer marks each slot; a slot that marks neither is private.

- Notes and device capture (camera, microphone, screen) stay private. A view whose projection holds speaker notes,
  or that taps a device, mounts only in a private slot, and the host never routes a private mount's pixels or data
  into a public surface.
- A public slot gets only a public projection: the content as the audience sees it, nothing from the presenter's
  side. A plugin that shows in both (a poll with a presenter tally and an audience view) has two mounts in two slots,
  one per audience, with separate projections; they share data only through the document.
- On a public surface the host draws no plugin toast, HUD, developer overlay or Busy marker.

**Shows (`show@1`).** During a show or playback the host delivers `ShowEvent::Visit` (a slide, page or frame becomes
current) and `ShowEvent::Reveal` (a build step reveals an element) to the entries that list `show@1`: elements and
admitted tools. They are notifications with no reply. A widget shows its saved fallback to anyone and runs only where
its package is on; its state is per-author records merged by author (D87, [persistence.md](persistence.md) section
13), so two presenters' votes never overwrite each other.

A `tool.pointer` that lists `show@1` is admitted in a show (D81, X-009): it appears in the presenter's show toolbar
and takes only the presenter's own input in the private slot. Its marks draw in the host's show band on both the
presenter and the audience surfaces, so show ink is seen by the audience. Any edit it commits follows section 5.5 and
reaches the audience surface only as document content does. It gets no keys the show uses for navigation.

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

A replaceable panel publishes a **body slot** with an explicit projection and obligations; an entry registers
`.replaces(slots::INFO_BODY)`. Initial allowlist: Info in EffectCraft and FilmCraft (projection: selected item and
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
| First reply slower than `ui.first_reply` (250 ms) | Skeleton with the entry name; host chrome usable | Built-in body until the first valid reply, then swap |
| Turn over budget once | Keep last good tree, actions greyed, Busy | Same |
| `call.overruns` (3) overruns in a row, trap, malformed reply, failed resync | Suspended: last good tree removed, "Stopped: <reason>" with Retry and Details | Built-in body immediately; Retry in the header menu |
| Grant revoked or scope narrowed | Content removed at once, then remount with the new scope | Built-in body |
| Crash at startup (recovery journal marker) | Starts suspended; user retries | Starts with built-in |

Safe mode (Start without plugins) opens every built-in body and no plugin view.

### 7.4 Never replaceable

Consent sheets, permission review, file pickers, save, discard and recovery prompts, update and remove
confirmations, security warnings, publication review and receipts, size and quota prompts, the Jobs list, the
Plugins window, the app shell, title bar, main menu roots, document views (viewer, canvas, stage, page view), the
main timeline, transport controls, export destination and Export button, account and signing UI, OS dialogs. No
toolbar or overlay item can cover them.

## 8. Windows and dialogs

- **Attribution.** Every plugin dialog, page, tab, section, status item, toast and HUD carries a host-drawn entry name
  and provider badge; dialog titles read "<Dialog title> — <Entry name>"; hovering a badge shows package id, version
  and Show in Plugins.
- **Pages and dialogs.** A dialog is a `ui.page@1` in the `dialog` slot (D36); there is no dialog kind.
  `cx.open_page(page, bind)` opens one of the package's pages in its host frame, with `Bind::Unbound`, or bound to a
  placement or a command's pending transaction (section 8.1). A dialog is modal to its app window only, at most one
  plugin modal per window. Opening needs a user activation in the same plugin within `ui.activation` (2 s): a click on
  its UI, its command, its tool. Otherwise the page appears as a notification "Example wants to show a dialog" with
  Open. Escape and close always deliver `Cancel`. The host owns the button row
  (`ui.dialog_buttons(&[Btn::primary("apply"), Btn::cancel()])`). A command that previews its result live while its
  dialog is open uses `preview@1` (`LivePreview`): the host shows the staged result, Cancel restores, OK commits once.
- **Workspaces.** A `ui.page@1` in the `workspace` slot fills a host window and follows the dialog rules above (user
  activation, attribution, Escape delivers `Cancel`). The host owns the window chrome, the transport and the Done and
  Cancel buttons; Cancel drops the page's pending state, and closing mid-gesture cancels the gesture with zero history.
  Its previews are the host widgets of section 3.5, never a plugin-drawn copy of the render.
- **Forms.** `cx.form::<T: Params>(t!("title")).on_submit(|cx, value: T| …)` shows a dialog generated from a params
  struct with zero UI calls; the continuation runs in a later turn. It holds no transaction and no blocked thread.
  This replaces the archived 64-field `Form` (`crates/plugin-sdk/src/wire.rs:1823-1889`); a form has at most
  `ui.form.fields` (256) fields.
- **File pickers.** `cx.files().pick_open(filter)` and `cx.files().pick_save(filter, name)` open the host's native
  picker; the result is a `FileRef`, or a `FolderRef` for a folder, scoped to the chosen item. The picker is the
  grant. No path is ever passed in or out. A file is read by range (`FileRef::read(range)`, `file.read` (4 MiB per
  read)); a folder is listed by page (`FolderRef::list(page)`, `folder.page` (1,000 entries)) (D63). The picker shows
  the package's saved locations and offers to save the chosen folder as one (section 9.2).
- **Jobs.** A Job reports `cx.progress(fraction, text)`; the host shows it in the Jobs list (section 8.3) and as a
  bar in any view that shows `ui.job_progress(&job)`.
- **Notifications.** `cx.notify(Toast::info(t))`: attributed, at most `ui.toasts` (3 a minute per entry),
  deduplicated by key, one optional action that calls back into the plugin. Errors from a plugin go to its log and a
  Problems badge in the Plugins window, not to modal alerts.
- **Floating panels.** A panel can float as a host window. The host creates OS windows; the plugin never sees window
  handles. Floats clamp to visible displays on restore.

### 8.1 Pages bound to a placement or a command's draft

A `ui.page` can share one pending state with the canvas and commit once (D78). Filter suites with their own window
(G-PHO-03), designer pages of film and motion effects, and editors of library photos work this way.

| Binding | Opened by | The page edits | Commit |
|---|---|---|---|
| `Bind::Placement(id)` | The host, when the user opens the editor of a placement: the entry's menu item (a new placement), a double-click on the placement in a layer or effect stack, Edit in its inspector header. Or `cx.open_page(page, Bind::Placement(id))` from a session entry of the same package | The placement's parameters and, under `common::OwnData`, its placement data and blobs | OK commits one transaction, one undo step named after the entry |
| `Bind::Draft(pending)` | A command, as its last act: `let pending = cx.pending(label, \|tx\| …)?; cx.open_page(page, Bind::Draft(pending))` | The command's pending transaction | OK commits it as the command's one transaction |

A processor names its editor page with the `editor(page_id)` modifier, which sdk.md already gives elements and
instruments: `.effect("color-efex", ColorEfex).editor("color-efex-page")`, with
`.page("color-efex-page", Designer::default).slot(PageSlot::Workspace)` (or `Dialog`).

Rules:

1. **One pending state.** While a bound page is open the host holds one pending state for its target. The page's
   widgets, the inspector rows of that placement, its declared and `interact@1` handles, every `Preview` of it and
   the canvas render all read and write that state. An edit in any of them shows in all of them in the next frame.
   Nothing is journaled until commit.
2. **Edits.** Widgets bound with `Bind::param_of(&placement, id)` drive the pending state with zero plugin calls
   (section 2.7). On a bound page `cx.instance::<P>()` reads the pending values, and `cx.doc().edit(label, |tx| …)`
   adds its steps to the pending transaction instead of committing. The pending state holds `draft.steps` (1,000)
   and `draft.bytes` (8 MiB) of inline values; rasters and blobs go by reference (`RasterSource`, D77).
3. **Private render.** The render of pending state is a preview: never saved, exported or cached as final. The app's
   viewer and playback show it.
4. **Commit and cancel.** OK (Done in a workspace) revalidates binding, ranges, target, grants and base revision, and
   commits once. Cancel, Escape, closing the frame, the target deleted, the entry turned off or a grant revoked drop
   the pending state with zero history. Undo inside the page steps back through the pending state, not document
   history. An edit to the target from outside the page (another user, a script, Undo in the document) cancels the
   page with a notice; edits elsewhere in the document continue.
5. **New placements.** When the page opens for a new placement, the placement itself is part of the pending state;
   Cancel leaves no placement behind.
6. **One page per target.** Opening the editor again focuses the open page.
7. **Access.** A binding grants nothing. Editing a placement of the page's own package needs `common::OwnData`
   (D60); a command's pending transaction is limited to the command's `type Access`. The command's `preview@1`
   extension, when offered, is what shows its pending transaction on the canvas; without it the canvas shows the
   committed state until OK and the page's `Preview` still shows the pending one.

### 8.2 Staged preview in a panel (`preview@1`)

A docked `ui.panel` or a `ui.page` with `LivePreview` in `type Ext` may hold one staged preview across turns
(G-PHO-05): a luminosity mask shown before it is made, a look tried on the canvas.

```rust
let pending = cx.pending(t!("mask.undo"), |tx| self.build_mask(tx))?;
cx.show_pending(pending)?;
if ui.button(t!("mask.apply")).clicked() {
    cx.commit_pending()?;
}
if ui.button(t!("mask.cancel")).clicked() {
    cx.cancel_pending();
}
```

The host draws it in the pending band (section 5.2) without journaling it. Showing another one replaces it. It lives
until the panel commits or cancels it, or the document changes: any committed transaction, a switch of active
document, the document closing. It also ends when the mount closes, the entry turns off or a grant is revoked. When
the host drops it the view gets a turn with `Topic::Pending` changed. Commit is one transaction and one undo step;
its edits are limited to the entry's `type Access`. One staged preview per mount.

**What sections 3.9, 8.1 and 8.2 serve.** The twenty rows of needs/GAPS.md theme T-23:

| Rows | Need | Mechanism |
|---|---|---|
| Nik, ON1, Exposure, Dehancer, ViewPoint, Luminar (PC) | A filter's own window over one placement, with handles on the image, committing once | `Bind::Placement` page in `workspace` or `dialog`; `Placement` preview with handles and scoped tools (8.1, 3.9) |
| TK9, Lumenzia, Raya Pro (PC) | A docked panel that shows the result before it is made | Staged preview in a panel (8.2); `Entry` and `Stack` previews in the panel (3.9) |
| P01, P02, P04, P05, P20 (FC) | Preset browsers that render each preset on the user's frame | `Preview` with `Overrides::preset` at thumbnail scale (3.9) |
| P03, P17, P18 (EC) | An orbit view of the plugin's own 3D render | `.orbit()` under `view3d@1` over a `draw@1` entry; EffectCraft offers it (3.9) |
| Aftershoot, Nik, Helicon (LC) | A library photo at a chosen zoom and region in a plugin page, with control points on it | `Item` preview; `interact@1` handles in a `Placement` preview (3.9) |

### 8.3 Jobs list

The Jobs list is a host window opened from the status-bar Jobs item, the Window menu and the Plugins window (filtered
to one package). It shows every Job of every package in this app (D58).

```text
┌ Jobs ───────────────────────────────────────────────────────────────────────────────────┐
│ ▶ Track shot 12 · Planar Tracker     unit 214 · 63 % · 4 min · tracking       [Pause] [Cancel] │
│ ⏸ Index "2026" · Photo Finder        paused at 41 % (12 Dec 14:02)          [Resume] [Discard] │
│ ⏳ Denoise clip 3 · Clean Plate       waiting: 2 jobs running                          [Cancel] │
│ ⚠ Solve camera · Camera Solver       interrupted when EffectCraft closed    [Resume] [Discard] │
│ ? Batch export · Web Export          waiting for you: choose a folder                  [Open] │
│ ✓ Render queue item 4 · H.265 Out    done 14:31 · 1 file · receipt          [Show in folder] │
└─────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Rows.** Entry, package badge, document, target, stage text and fraction from `cx.progress`, unit count, elapsed
  time. At most `job.concurrent` (2) Jobs run per installation; others wait in the queue in order.
- **Pause and Cancel** act at the next unit boundary, after `cx.checkpoint(&cursor)` (`job.cursor`, 1 MiB); the row
  shows "Pausing…" until then. A Job that never checkpoints has no Pause; Cancel sets its cancel flag and it ends at
  its next check or at `job.elapsed` (10 minutes).
- **Keep partial result.** When a cancelled Job ends with `JobEnd::Partial(result)`, the host asks "Keep the result up
  to 63 %?" with **Keep partial result** and **Discard**. Keep leaves the committed units and the partial result.
  Discard reverts the run's undo group as one step. A Job's units join one undo group per run (D57), so Undo after the
  run treats it as one step either way.
- **Resume** is a user action only. It gets fresh handles and starts at the saved cursor (`cx.cursor::<T>()`).
  Reopening a document never resumes a Job (D24); an interrupted Job stays listed with Resume. If the source stamp
  changed since the run started (D61), Resume offers Start over or Discard instead.
- **Waiting for you.** A Job parked on a user action (a pick, a quota prompt) shows Open; it expires after
  `job.parked` (5 minutes) and the Job pauses with that reason.
- **Saved locations.** A recipe or watch that uses a saved location (section 9.2) is listed as "Ready" with Start
  and runs only after the user starts it in this session (D64).
- **Receipts.** A Job that published files shows its receipt (section 10.2) with the host's Show in folder button
  (X-077).

### 8.4 Edit in

"Edit in" is a host action (D92). The user chooses external editors in the app's settings (Settings ▸ External
editors: program, file type, bit depth). A plugin names only a file type and a mode with
`cx.edit_in(file_type, EditMode)`; it never names a program, path or argument. The host action also appears in the
app's own menus (`Layer ▸ Edit in ▸ <program>`).

```text
┌ Edit "IMG_2041" in Retouch Studio? ───────────────────────────────────┐
│ Sends a 16-bit TIFF copy with your adjustments. When you save it in   │
│ Retouch Studio, the result comes back as a new version of this photo. │
│                                                    [Cancel]  [Edit]   │
└────────────────────────────────────────────────────────────────────────┘
```

The host exports the file, starts the program and watches that one file while the document is open. The item shows
an "Editing in Retouch Studio" badge with Stop watching. When the file is saved, the host validates it (format,
size, pixel grid) and imports it as a new version in one undo step; the plugin that asked learns only the new
version's id. Closing the document ends the watch. Large hand-offs between Craft apps also go through the host as
files, not through `transfer.value` (64 MiB).

### 8.5 Placement data state

A placement whose entry keeps placement data shows its state where the placement is listed (layer or effect stack,
inspector header) (D61). `cx.data_state()` gives the entry the same state.

| `DataState` | Badge | Actions |
|---|---|---|
| `Fresh` | none | — |
| `Stale(reason)` | "Analysis out of date": footage relinked, source changed upstream, clip retimed without source-keyed data | Re-run, Details, Clear data |
| `Missing` | "No analysis yet", only when the entry declares the data required | Run |

Re-run and Run start the Job the processor names for its data (`.data::<TrackData>().made_by("track")`); without one
they are absent. The plan decides what it renders from stale data; the badge is the host's. Trim, slip, move and
split keep data fresh (D61). Sizes and Clear per document are in the Plugins window (section 9.1).

## 9. The Plugins window

One trusted Craft UI view in `craft-plugin-ui`, the same in every app; the app supplies its name, offer, file picker
and navigation. Open it from the app menu (**Plugins…**), the command palette, any provider badge ("Show in
Plugins"), in safe mode and before a document is open. It reads one revisioned snapshot of the install store and
grants; every change carries an operation id and the expected revision. Plugin names, descriptions and author reasons
are plain untrusted text; nothing in it is guest-drawn.

```text
┌ Plugins · EffectCraft ────────────────────────────────────────────────── [Install from file…] [Developer ○] ┐
│ [Search plugins and entries        ] [All ▾] [Problems 2]                                                    │
├───────────────────────────────┬────────────────────────────────────────────────────────────────────────────┤
│ ● Paper Light      3 of 4 on  │ Paper Light 1.4.0 · com.example.paper · Local file · Wasm                  │
│ ○ Path Tools       Off        │ Digest 7f3a…c91e [Copy]    Installed 10 Dec 2026                           │
│ ⚠ Glow Pack        1 problem  │ [Entries] [Access] [Data] [Storage] [Jobs] [Limits] [Licence]              │
│ – Old Scopes       Not here   │ [Activity] [Resources] [Versions] [Log]                                    │
│ Model packs                   │ ────────────────────────────────────────────────────────────────────────── │
│ ▪ Depth Large      1.2 GiB    │ This app ▾ EffectCraft                                    [Turn all off]   │
│                               │ [●] Soft light        raster.effect   Active                [Add to layer] │
│                               │ [●] Light controls    ui.panel        Active                [Open panel]   │
│                               │ [●] Light tool        tool.pointer    Active                               │
│                               │ [ ] Better Info       ui.panel        Off · replaces Info   [Use…]         │
│                               │ [–] Light lanes       ui.lane         Not available here    [Why?]         │
│                               │ Other apps: FilmCraft 3 on (12 Dec) · PhotoCraft not installed             │
│                               │ [Turn off in this app]                  [Remove from this app…]            │
└───────────────────────────────┴────────────────────────────────────────────────────────────────────────────┘
```

**States per entry, per app** (spine lifecycle): Not available here (reason), Off, Waiting for access, Needs model
pack (name), Active, Suspended (reason), Failed (stage, reason), Missing (referenced by an open document, not
installed). Desired and effective state show separately during a change ("Turning on…", Cancel). **Why not available
here** is one line from the binding step, generated from the offer and manifest, never author text, with the fix when
there is one: "does not host `ui.lane`", "needs `raster.effect@2`, this app has `@1`", "needs `taps@1`, which this
panel slot does not offer", "needs `ui@1.3`, this app has `ui@1.1`", "needs the `scene` family", "native code is not
allowed on this platform", "needs `network`, which this version of Craft does not allow" (D67).

| Part | Content |
|---|---|
| Entries | Per-app switches, kind, state, next action (Add to layer, Open panel, Use… for replacements, Install model pack), other apps' last-known state with date |
| Access | Each permission in plain words with scope and grant date, [Revoke]; optional access starts off; plain lines for own data and own frames (10.1); saved locations (9.2). Revoke acts at once: grant epoch bumped, mounts remounted or suspended, Jobs cancelled, captures released |
| Data | Plugin data in the open documents, with sizes and Clear (9.1) |
| Storage | Store usage and quota per scope, with Clear (9.3) |
| Jobs | The Jobs list filtered to this package (8.3) |
| Limits | Declared needs, pool use, raises and the last refusal in bytes (9.6) |
| Licence | Shown when the package names a publisher key (9.5) |
| Activity | The local activity log (spine section 8): time, entry, what it did with a grant ("Changed 3 properties in Scene 1", "Read brush.png you picked", "Wrote 1,204 files to Exports"). Filters; `activity.age` (30 days) and `activity.records` (1,000 records per entry); no document values |
| Resources | Per entry, last minute and session: CPU, peak memory, turns, turn time p50/p95, queue high-water, skipped frames, GPU time, open Jobs, last limit hit; for audio entries the meter of 9.7. Unmeasured shows "unknown", never 0 |
| Versions | Installed digests, active one per app, documents pinned to each, Roll back (old grants must still hold) |
| Log, Problems | Failed stage (verify, bind, compile, mount, turn, plan), entry, version, time, count, last success; Retry, Turn off, Open log, Copy report (local, redacted: no paths, text or values) |

**Install from file.** Choose or drop a `.craftplugin`, a model pack (`.craftmodel`, section 9.4) or a licence
(`.craftlicence`, section 9.5). The host stages and verifies a package off the UI thread (archive limits, members up to
`package.member` (256 MiB), manifest, digest, kinds against the offer) without running code, then shows the consent
sheet (section 10). The same digest opens its details. The same id with a new digest shows **Update** with a
side-by-side of version, entries, access changes and pinned documents; grants that ask for the same or less from the
same source carry over. No download or catalogue (owner decision of 3 December 2026: local install first).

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

### 9.1 Plugin data per document

The Data part lists, for each open document, what the package keeps in it (D59): placement values, blobs and records.

```text
Data in "Shot 12" · Planar Tracker
  Placement values   14 placements · 3.1 MiB
  Blobs              6 blobs · 412 MiB of 1 GiB (data.document)
  Records            14 of 16,384 (placement.records)
  Out of date        2 placements: footage relinked                          [Show]
                                                                     [Clear data…]
```

Clear data removes the package's placement values and blobs from that document as one undoable step and states the
bytes it frees. The placements stay and read `DataState::Missing`. A write that would pass `data.document` (1 GiB of
blobs per package per document) asks the user with a size prompt (section 10.3). Catalogue apps account per item, as
the limit does.

### 9.2 Saved locations

A folder the user picks may be saved as a named location for one package in one app profile (D64). The picker offers
"Remember this folder for Web Export as [Exports]"; `cx.location(name)` returns the saved `Location` or asks the user
to choose one. The Access part lists them:

```text
Locations · Web Export
  Exports    ~/Work/Exports    saved 2 Dec · last used 12 Dec · 1,204 files written [Show] [Rename] [Remove]
```

The path is shown here, in trusted UI, and never to the plugin. Documents store the location's name, never authority.
Remove revokes it at once; a document that names it then shows "Location 'Exports' is not set" with Choose. Show
lists the files the package wrote there; a mirror may replace or delete only those.

### 9.3 Store usage and quota

The Storage part shows the package's store (D65) per scope, `cx.store(Scope::User | Library | Project)`, with its two
parts.

```text
Storage · Photo Finder
  User            cache 120 MiB               index 18 MiB (rebuildable)
  Library "2026"  cache 840 MiB of 1 GiB      index 212 MiB of 256 MiB (not rebuildable) · contains data about people
                                                                          [Clear cache] [Clear index…]
```

The cache is `store.cache` (1 GiB per package, never more than 5 % of free disk) and the host may evict it at any
time; Clear cache acts at once. The index is `store.index` (256 MiB per package per library or project); Clear index
asks first and warns when the index is not rebuildable. Data derived from people is marked (D97); it leaves the store
only through a reviewed action. A raise past a default is a size prompt (section 10.3).

### 9.4 Model packs

Model packs (D66) are listed in the window's left column. Each row shows name, version, size, profile
(`craft-nn-1`), the memory it needs on the GPU and on the CPU, and the packages that use it, with Remove. Install
from file accepts a `.craftmodel` of at most `model.pack` (4 GiB) and validates it against the profile without
running plugin code; a pack that fails names the operator or tensor at fault. An entry that needs a missing pack is in
state "Needs model pack 'Depth Large'" with Install from file. Plugins never download a pack.

### 9.5 Licence

The Licence part appears when the package names a publisher key (D68).

```text
Licence · Color Suite
  Publisher key       9c41…e02b, named in the package
  State               Trial until 26 Dec 2026 · all features
  Installation code   K7QF-2MPD-9XWA-…                    [Copy]
                                         [Add licence file…] [Remove licence]
```

The host verifies a `.craftlicence` offline: signature against the publisher key, package, term and, when bound,
the installation code. The states are `Licensed { features, until }`, `Trial { until }` and `None`, as
`cx.entitlement()` returns them. A refusal is one plain line: "This licence is for another package", "Expired on
1 Nov 2026", "Not signed by this package's publisher", "Made for another installation". There is no activation
service, dongle or network. The host never blocks an entry on its licence; the entry decides what it does with
`None`.

### 9.6 Limits

The Limits part shows what each entry declared, what the machine allows and the last refusal, in bytes (D56, D62).
Values come from [limits.md](limits.md) and the machine, never from author text.

```text
Limits · Clean Plate
  Denoise (raster.effect)  memory 2 GiB declared (memory.declared, ceiling 4 GiB) · device 1 GiB per step
  Plugin pool              5.2 GiB of 8 GiB in use (memory.pool: a quarter of RAM)
  Last refusal             12 Dec 14:20 · needs 396 MiB, 210 MiB free in the plugin pool
                           Close other documents, or [Raise for this entry…]
  [ ] Larger offline       doubles call.work and call.elapsed for offline renders and Job units
```

Every refusal states the bytes asked and the bytes free and the action that would help (limits.md rule 3). Raises
the user granted are listed with Lower. The user may lower any limit here.

### 9.7 Audio meter and bypass

For audio entries the Resources part, and the app's mixer insert slot, show a meter of the 99th-percentile `process`
time as a share of the block. It marks a processor that passes the `audio.meter` mark (25 % of the block); the mark
is advisory and takes no action (D85).

When a completed block misses `audio.deadline`, retain its output. Show the overload and the peak and p99
costs. Count missed helper slots and disk misses separately. A trap or `audio.stop` bypasses the placement.
Show the reason once with Turn back on and Details. At `audio.traps` turn the package off for this app and
show why in the Plugins window. The audio thread posts bounded notices to a lock-free queue. It never waits
for the UI. See [engine §11.6](engine.md).

## 10. Consent sheets and trusted UI

```text
┌ Turn on Paper Light in EffectCraft? ────────────────────────────────────────────────┐
│ Paper Light 1.4.0 · com.example.paper · from a local file · not signed              │
│ Light controls (panel) can:                                                         │
│   • Read the selected layers                                                        │
│   • Change the open document (one undo step per change)                             │
│ Light tool (viewport tool) can:                                                     │
│   • Change the open document                                                        │
│ Soft light (effect):                                                                │
│   · Analyses the layers you apply it to                                             │
│   · Keeps its own data on the layers you apply it to                                │
│ The author says: "Reads layers to place lights."                   (author's words) │
│                                 [Cancel]  [Turn on without panel and tool]  [Turn on] │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

Rules:

1. Only the host draws consent and access review, Use-in-this-workspace, file pickers, the Plugins window, provider
   badges and strips, dialog attribution, Restore built-in, Suspended and placeholder states, safe mode, the log,
   publication review and receipts, size prompts, "Edit in" and the Jobs list.
2. Trusted surfaces sit in a trusted modal root (section 13.1 item 7): every plugin surface in every window is inert,
   queued plugin input is discarded, focus starts on Cancel, keys pressed before the sheet appeared are ignored, and
   the accept button arms after 600 ms.
3. Approval needs real user input. Synthetic input, app automation, plugin events, forwarded drops and replayed
   traces cannot press a trusted button; platform accessibility actions can.
4. The SDK has no API for consent styling, shields, lock icons or provider strips; trust icons are host-only.
5. Plugin content never overlaps host chrome or a trusted root: views clip to their slot, marks to their band,
   popovers to their window; plugin dialogs always carry the attribution title.
6. Sheet facts come from resolved operations, not manifest prose. Author text is labelled plain text, at most
   `consent.reason` (240 Unicode scalar values), no links.

### 10.1 Plain lines for own data and own frames

`common::OwnData` and `common::OwnFrames` are not consent families (D60). The sheet shows each as a plain line under
its entry, with no switch: "Keeps its own data on the layers you apply it to" and "Analyses the layers you apply it
to". They need no grant because the user placed the entry on that layer and the entry has no channel out without
another grant. Sensitive reads (D15) and sensitive writes (D97: location, people or faces) each get their own bullet
with its own switch: "Change the location, people or faces recorded in the open document". An entry that declares
data derived from people says so: "Keeps data about people's faces in its own store, for this library".

### 10.2 Publication review and receipts

An export is one publication (D63, D76). Before anything is written the host shows the review:

```text
┌ Export 1,204 files to "Exports"? ──────────────────────────────────────────────────┐
│ Web Export 2.1 · com.example.web                                                   │
│ 1,204 files · about 3.8 GiB · 41.2 GiB free on that volume                         │
│ shot_0001.jpg … shot_0100.jpg, then shot_####.jpg for 1,104 more                    │
│ Replaces 12 files that already exist                                       [Show]  │
│ All or none: if one file fails, nothing is placed and replaced files come back     │
│                                                              [Cancel]  [Export]    │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

- It states the file count and estimated bytes, lists the first names and a pattern for the rest (`output.review`:
  the first 100 names), and lists overwrites, which the host backs up.
- An exporter with `Publish::AllOrNone` (the default) lands all or none; the sheet says so. One with
  `Publish::PerItem` says "Each file is placed when it is ready; a failure leaves the others".
- The host checks free space first and refuses with numbers when the write would break `disk.reserve` (less than
  5 GiB or 5 % free, whichever is smaller): "Needs about 3.8 GiB; that would leave 1.2 GiB free, under the 5 GiB the
  app keeps free".
- Progress runs in the Jobs list. The result is a receipt per file (placed, replaced, failed with reason), shown
  with the host's **Show in folder** button (X-077) and Retry for failed items in per-item mode. The package can read
  its receipts.
- A plan export (`FamilyPlan`, D75) shows its `Preview` of the plan above the review.

### 10.3 Size prompts

A raise past a default is a trusted sheet that states the size (limits.md rules 3 and 5; D56, D62, D65):

```text
┌ Allow Clean Plate more memory? ────────────────────────────────────────────┐
│ Denoise asks for up to 2 GiB. The default is 128 MiB.                       │
│ 9.1 GiB of the plugin pool is free on this computer.                        │
│                                                  [Not now]  [Allow 2 GiB]  │
└──────────────────────────────────────────────────────────────────────────────┘
```

The same form serves `memory.declared` past the shape's default, `data.document`, `store.index` and other user
raises: what asks, how much, the default and what is free. The answer is stored per profile, package and entry and
listed in the Limits part, where the user can lower it.

## 11. Accessibility, keyboard, localisation, right to left, scaling, theming

Each requirement is a test in section 15 (prefix A).

| # | Requirement |
|---|---|
| A1 | Every interactive node and every canvas hit region has a unique AccessKit node with role, a name starting with its visible label, state, value with unit, range, actions and its shortcut. The host builds it from the same tree that paints; no second tree |
| A2 | A view whose interactive node lacks a name is rejected by `craft-ext check`; at runtime the host names it "Unlabelled control" and logs an error |
| A3 | Tab and Shift+Tab move in visual order; arrows move inside composites (lists, grids, radio groups, tabs, canvas hit regions); F6 cycles panes; Enter activates; Escape closes the innermost popup, then returns focus to the panel |
| A4 | Every drag has a single-pointer and keyboard alternative: list moves by Ctrl+arrow, handles by numeric fields and arrow nudges (Shift ×10), curve knots by a table, preview pan and zoom by keys |
| A5 | Virtual rows expose position and set size; focus on an unloaded key loads then focuses |
| A6 | Live regions: errors, Job completion and audio bypass announced once; meters expose a value on demand, never per tick |
| A7 | Contrast: text ≥ 4.5:1, controls and focus indicators ≥ 3:1 in light, dark and high-contrast themes; status never by colour alone |
| A8 | Targets ≥ 24 × 24 lp or equivalent spacing; handles have a hit slop of ≥ 8 lp |
| A9 | Scaling: correct at 100, 125, 150, 200 % and when a window moves between displays mid-edit; mapping error under one physical pixel |
| A10 | Text size ×2 in a narrow pane: no clipped labels, actions reachable, Field stacks, rows wrap before horizontal scroll |
| A11 | Localisation: messages resolve locale → language → package default; a missing default message fails `craft-ext check`; plurals and number, date, unit and byte formatting by the host; 2× pseudo-locale passes A10 |
| A12 | Right to left: chrome, layout, traversal and arrow semantics mirror; canvas and viewport geometry do not; data text keeps its own direction (bidi isolated) |
| A13 | IME: preedit never reaches the plugin; one commit sends one revision; Escape during composition sends nothing; locale switch during composition keeps or explicitly cancels the draft |
| A14 | Reduced motion: loops stop, transitions jump to the end, essential playback-bound animation continues |
| A15 | Theming: a view built from tokens matches adjacent native rows in every app theme; a theme switch costs zero plugin calls |
| A16 | Keyboard conflicts: plugin shortcut suggestions never override system or host chords; conflicts show both providers in the keymap editor; an unassigned command stays reachable from the palette |
| A17 | Trusted sheets stay fully operable by keyboard and screen reader while all plugin surfaces are inert |
| A18 | A `Preview` has a text summary (source, time, region, scale, compare mode) and announces render failure; before and after are reachable by keyboard |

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
  newer than it stay on screen.
- An `Intent` carries an idempotent invocation id: open a page (`cx.open_page`), pick a file, run a host command
  reference, reveal a node, seek the viewer (`Intent::seek`, D98), edit in (`cx.edit_in`).
- A `Preview` node carries its source, overrides, region and scale as props; the host's render never travels in a
  `ViewTurn`.
- A reply is at most `call.output` (2 MiB), carried in wire spans; a larger tree uses virtual lists and pages. The
  other per-mount limits are `ui.reply` (50,000 live nodes, depth 64, 20,000 patch operations per reply), `ui.strings`
  (64 KiB per string, 4 MiB per mount), `ui.queue` (256 records or 256 KiB per event batch), `ui.list.page` (4 pages
  per reply) and `ui.row.nodes`. One turn is in flight per mount, within the package's fair share of
  `ui.frame.share` (4 ms per frame).

**Versioning.** The catalogue is `ui@1.N`; each kind and prop records the minor that introduced it. `craft-ext pack`
writes the minor an entry needs to the manifest; an older app shows "Not available here" with the reason. Optional
features use `ui.if_supported(Feature::CodeEditor, |ui| …, |ui| …)`, a `Choice` node whose first supported branch
renders. Unknown optional props are ignored; an unknown required prop or kind renders the `Choice` fallback or an
"Unsupported control" placeholder naming the version. A new widget is a new `Kind` with a fallback rule, so old
plugins never change and new ones degrade in old apps; `ui@2` would be offered beside `@1` for one release. This
replaces `ui_level` and `Widget::Unknown` (`crates/plugin-sdk/src/wire.rs:213,2437-2624`).

### 12.1 Limits this chapter uses

From [limits.md](limits.md): the View, Tool row of section 3 (`call.memory`, `call.work`, `call.elapsed`,
`call.output`, `call.host_calls`, `call.overruns`), `draft.steps`, `draft.bytes`, `query.page.rows`, `prompt.keywords`,
`job.cursor`, `job.elapsed`, `job.concurrent`, `job.parked`, `placement.records`, `data.document`, `store.cache`,
`store.index`, `file.read`, `folder.page`, `output.review`, `disk.reserve`, `transfer.value`, `package.member`,
`model.pack`, `memory.declared`, `memory.pool`, `audio.deadline`, `audio.stop`, `audio.traps`, `audio.meter`.

The view runtime, canvas and parameter limits (`ui.*`, `canvas.*`, `tool.ticks`, `param.*`) are in limits.md section 17.
The host fixes each one; none is raised by author, app or user. The activity log keeps `activity.age` (30 days) and
`activity.records` (1,000 records per entry).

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
    and 16-17 before it offers views.
16. **Full-window page frame** for the `workspace` slot: a host window with chrome, transport, Done and Cancel and a
    modal relation to its document window, built on the dialog frame of item 7 (`ui-panels/src/dialog/`).
17. **Image view with compare**: a generic surface with pan, zoom, 1:1, Fit, linked views, a split or side-by-side
    compare and a progress ring, filled by a texture the kit supplies, on `canvas/raster/mod.rs::RasterDisplay`.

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

Every app also adds **Plugins…** to its app menu and palette, routes the trusted root, maps its spaces (section 5.1),
shows the status-bar Jobs item, and replaces any local plugin manager (MaterialCraft `plugin_manager.rs:11-29`,
AniCraft's exporter loader `plugin_export_ui.rs:51,172`) with the shared window. Apps with processor slots add the
placement-editor seam: open a bound page from the entry's menu item, a double-click on a placement in a stack, and the
inspector header (section 8.1), and route the pending band (section 5.2) into their viewer. Seams for these are
located by each app plan, not here.

### 13.3 Kit (`craft-plugin-ui`)

Beyond the view runtime of sections 1 to 4: the `Preview` bridge from a source to the app's renderer (section 3.9);
pending state shared by a bound page, the inspector and the canvas (section 8.1); staged previews held by a mount
(section 8.2); the Jobs list (section 8.3); the Plugins window parts of section 9; the sheets of section 10.

## 14. Worked examples

The `plan` side of effects is in [compute.md](compute.md); registration and `Craft.toml` in [sdk.md](sdk.md) section 3
and [tooling.md](tooling.md) section 2. Every example registers entries the one way: a `plugin` function returning
the `Plugin` builder, named in `craft_plugin::export!(plugin)` (D2, D51). Stateful entries are passed as constructors.
`cx.report(result)` shows an error as an inline notice at the top of the mount and logs it; `Ok` shows nothing.

### 14.1 Effect with a generated inspector and one custom curve editor

The inspector comes from `GlowParams` (section 2.1). Only the curve cell is plugin UI. A knot drag costs no call
(the host curve widget drives the draft); `.live()` refreshes the ramp at up to `ui.live.rate` (30 Hz) while
dragging.

```rust
use craft_plugin::prelude::*;

pub struct FalloffEditor;

impl Entry for FalloffEditor {
    type Params = ();
    type Access = ();
    type Ext = ();
}

impl ParamEditor for FalloffEditor {
    type Value = Curve;
    fn ui(&mut self, ui: &mut Ui<'_>, value: &mut Draft<'_, Curve>) {
        ui.curve(value).axes(t!("falloff.distance"), t!("falloff.intensity")).max_knots(8).live();
        let curve = value.get().clone();
        ui.canvas(Size::fill_width(20.0), |c| {
            c.retained("ramp", curve.digest(), |c| {
                let w = c.width() / 64.0;
                for i in 0..64 {
                    let level = curve.eval(i as f32 / 63.0);
                    c.rect(Rect::new(i as f64 * w, 0.0, (i + 1) as f64 * w + 0.5, 20.0)).fill(Ink::grey(level));
                }
            });
        })
        .a11y_name(t!("falloff.preview"));
        ui.row(|ui| {
            if ui.button(t!("falloff.soft")).clicked() {
                value.set_once(Curve::ease_out());
            }
            if ui.button(t!("falloff.hard")).clicked() {
                value.set_once(Curve::linear());
            }
        });
    }
}

pub fn plugin() -> Plugin {
    Plugin::new().effect("glow", Glow).param_editor("falloff-editor", || FalloffEditor)
}

craft_plugin::export!(plugin);
```

### 14.2 Dock panel with a searchable virtual list that edits the selection

Access: reads of node names in the whole document and edits of visibility and selection, so `document.read` and
`document.edit`. A refresh costs one host call per page of `query.page.rows` (4,096 rows); typing costs one turn per
150 ms pause, scrolling one turn per new view page, Hide one transaction and one undo step.

```rust
#[derive(Data, Clone)]
pub struct NameRow { id: NodeId, name: String, kind: NodeKind }

#[derive(Default)]
pub struct Finder { query: String, rows: Vec<NameRow>, rev: u64, picked: Selection<NodeId> }

impl Entry for Finder {
    type Params = ();
    type Access = (common::Names, common::SetVisible, common::SetSelection);
    type Ext = ();
}

impl Finder {
    fn refresh(&mut self, cx: &mut ViewCx<'_, Self>) -> Result<()> {
        self.rows.clear();
        let mut page: Page<NameRow> = cx.doc().query().name_contains(&self.query).project::<NameRow>()?;
        loop {
            self.rows.extend(page.rows().iter().cloned());
            match page.next()? {
                Some(next) => page = next,
                None => break,
            }
        }
        self.rev += 1;
        Ok(())
    }
}

impl View for Finder {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>) {
        let doc_changed = cx.watch(Topic::Document).changed();
        let typed = ui.search(&mut self.query).placeholder(t!("finder.search")).changed();
        if doc_changed || typed || cx.first_turn() {
            let r = self.refresh(cx);
            cx.report(r);
        }
        ui.label(t!("finder.count", n = self.rows.len()));
        let rows = &self.rows;
        let list = ui.virtual_list(&mut self.picked).total(rows.len()).revision(self.rev).rows(|range, out| {
            for n in &rows[range] {
                out.row(n.id, |r| {
                    r.icon(n.kind.icon());
                    r.text(Text::data(&n.name));
                    r.text(n.kind.label()).style(TextStyle::Weak);
                });
            }
        });
        let activated = list.activated().is_some();
        let any = !self.picked.is_empty();
        if ui.button(t!("finder.select")).enabled(any).clicked() || activated {
            let r = cx.doc().select(self.picked.keys());
            cx.report(r);
        }
        if ui.button(t!("finder.hide")).enabled(any).clicked() {
            let r = cx.doc().edit(t!("finder.hide"), |tx| tx.set_many(self.picked.keys(), common::VISIBLE, false));
            cx.report(r);
        }
    }
}

pub fn plugin() -> Plugin {
    Plugin::new().panel("finder", Finder::default).name(t!("finder.title")).menu("window.panels")
}

craft_plugin::export!(plugin);
```

### 14.3 A vectorscope fed by frames

Access: `media::Frames` (`media.read`), because the tapped pixels reach the plugin; extension `taps@1`. One turn per
tapped frame (at most `ui.tap.rate` (30 Hz) while playing, none when paused or hidden). The gain slider drives the
shader uniform directly: zero calls while dragging, one on release.

```rust
pub struct Vectorscope { density: Vec<f32>, image: Option<ImageHandle>, gain: f64 }

impl Entry for Vectorscope {
    type Params = ();
    type Access = (media::Frames,);
    type Ext = (Req<Taps>,);
}

impl View for Vectorscope {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>) {
        if let Some(frame) = cx.tap(Tap::viewer().size(256).format(TapFormat::Rgba8).max_hz(30)) {
            self.density.clear();
            self.density.resize(256 * 256, 0.0);
            for px in frame.pixels().chunks_exact(4) {
                let (u, v) = chroma(px);
                self.density[usize::from(v) * 256 + usize::from(u)] += 1.0;
            }
            self.image = Some(cx.images().put("density", ImageData::r32f(256, 256, &self.density)));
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

Access: `common::OwnData`, so no permission and a plain consent line: the tool edits only placements of its own
package. The centre and radius handles are declared on `SpotParams` (`handle = point(..)`, `handle = radius(centre)`)
and dragged by the host. A drag with the tool sets the centre and radius of the selected Spotlight instance as one
transaction and one undo step. The tool's option is its `Params`, shown in the options bar.

```rust
#[derive(Params, Default)]
pub struct SpotOptions {
    #[param(default = false)]
    pub keep_radius: bool,
}

#[derive(Default)]
pub struct SpotTool;

impl Entry for SpotTool {
    type Params = SpotOptions;
    type Access = (common::OwnData,);
    type Ext = ();
}

impl Tool for SpotTool {
    fn gesture(&mut self, cx: &mut ToolCx<'_, Self>, g: &Gesture<'_>, tx: &mut GestureTx<'_, Self>) -> Result<()> {
        let Some(spot) = cx.instance::<SpotParams>() else { return Ok(()) };
        tx.label(t!("spot.place"));
        let start = g.snapped_start();
        tx.set_param(&spot, SpotParams::CENTRE, start)?;
        if !cx.params().keep_radius {
            tx.set_param(&spot, SpotParams::RADIUS, start.distance(g.snapped_latest()))?;
        }
        Ok(())
    }

    fn overlay(&mut self, cx: &ToolCx<'_, Self>, _view: &Viewport, marks: &mut Marks<'_>) {
        let Some(spot) = cx.instance::<SpotParams>() else { return };
        let (centre, radius) = (Pt::param(SpotParams::CENTRE), Len::param(SpotParams::RADIUS));
        marks.space(Space::Layer(spot.node()));
        marks.circle(centre, radius).stroke(Stroke::dashed(1.0, Ink::Accent));
        marks.hud(centre, |ui| {
            ui.readout(Bind::param_of(&spot, SpotParams::RADIUS)).unit(Unit::Px);
        });
    }
}

pub fn plugin() -> Plugin {
    Plugin::new()
        .effect("spotlight", Spotlight)
        .tool("spot-tool", SpotTool::default)
        .icon("icons/spot.svg")
        .cursor(Cursor::Crosshair)
        .samples(Samples::Latest)
        .snap(Snap::points().guides())
}

craft_plugin::export!(plugin);
```

### 14.5 A replacement for the built-in Info panel

Access: selection reads (`document.read`, selection scope) and `.replaces(..)` (`ui.replace`), both granted on the
Use-in-this-workspace sheet. The slot hands `InfoProjection`; the view re-runs only when it changes.

```rust
#[derive(Default)]
pub struct BetterInfo;

impl Entry for BetterInfo {
    type Params = ();
    type Access = (common::SelectedNames, common::SelectedBounds);
    type Ext = ();
}

impl View for BetterInfo {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>) {
        let info = cx.projection::<InfoProjection>();
        let Some(item) = info.selection() else {
            ui.empty(t!("info.nothing"), |ui| ui.label(t!("info.hint")));
            return;
        };
        ui.heading(Text::data(item.name()));
        ui.properties(|p| {
            p.row(t!("info.kind"), |ui| ui.label(item.kind_label()));
            p.row(t!("info.size"), |ui| ui.label(t!("info.px", w = item.size().w, h = item.size().h)));
            p.row(t!("info.effects"), |ui| ui.label(t!("info.n", n = item.effect_count())));
            if let Some(s) = item.span() {
                p.row(t!("info.span"), |ui| ui.label(t!("info.time", from = s.start, to = s.end)));
            }
        });
        if let Some(fx) = info.focused_effect() {
            ui.link(t!("info.open_controls", name = fx.name()), Dest::reveal(fx.id()));
        }
    }
}

pub fn plugin() -> Plugin {
    Plugin::new().panel("better-info", BetterInfo::default).name(t!("info.title")).replaces(slots::INFO_BODY)
}

craft_plugin::export!(plugin);
```

### 14.6 A suggestions side panel with inline cards

Two entries: a `text.checker` provider and a `ui.panel`. Permission: `document.propose` only; the checker reads the
paragraphs the host hands it. Inline cards are host-drawn from the findings (underlines from
`canvas_controls/spelling_marks`, a popover with message, fixes and Ignore): zero plugin calls. The list is a host
source, so scrolling costs nothing. A fix is a staged transaction the user reviews and the app applies (D30).

```rust
pub struct Plain;

impl Entry for Plain {
    type Params = ();
    type Access = (Propose<text::ReplaceRange>,);
    type Ext = ();
}

impl TextChecker for Plain {
    fn check(&mut self, cx: &mut ProviderCx<'_, Self>, para: &Paragraph<'_>) -> Result<Vec<TextFinding>> {
        let mut out = Vec::new();
        for (range, word) in para.words() {
            if let Some(better) = PLAIN_WORDS.get(word.to_lowercase().as_str()) {
                let fix = cx.fix(t!("plain.use", better = *better), |tx| tx.text()?.replace(range, *better))?;
                out.push(TextFinding::new(range, "plain-words", t!("plain.msg", word = word)).fix(fix));
            }
        }
        Ok(out)
    }
}

#[derive(Default)]
pub struct Suggestions { picked: Selection<FindingId> }

impl Entry for Suggestions {
    type Params = ();
    type Access = (Propose<text::ReplaceRange>,);
    type Ext = ();
}

impl View for Suggestions {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>) {
        let open = cx.watch(Topic::Findings).summary().open;
        ui.label(t!("plain.count", n = open));
        let list = ui.virtual_list(&mut self.picked).source(ListSource::findings_own()).template(|r| {
            r.field(Field::Message);
            r.field(Field::Excerpt).style(TextStyle::Weak);
            r.action("accept", t!("plain.accept")).action("ignore", t!("plain.ignore"));
        });
        if let Some((id, action)) = list.row_action() {
            let r = if action == "accept" { cx.doc().accept_fix(id, 0) } else { cx.doc().dismiss(id) };
            cx.report(r);
        }
        if let Some(id) = list.activated() {
            cx.intent(Intent::reveal_finding(id));
        }
        if ui.button(t!("plain.accept_all")).enabled(open > 0).clicked() {
            let r = cx.doc().accept_all_fixes(FindingFilter::own());
            cx.report(r);
        }
    }
}

pub fn plugin() -> Plugin {
    Plugin::new().text_checker("plain", || Plain).panel("suggestions", Suggestions::default)
}

craft_plugin::export!(plugin);
```

### 14.7 A filter designer bound to its placement, with a preset grid

A colour filter with its own full-window designer (D78, G-PHO-03) and a preset browser that renders each preset on
the user's own frame (G-FLM-21). The effect names the page as its editor, so the host opens the page bound to the
placement from the Filter menu and on a double-click. Sliders bound to the placement drive the pending state with
zero calls; the canvas, the inspector and both previews show it; Done commits once. No pixel reaches the plugin and
no permission is needed (D79); `common::OwnData` covers the edits to its own placement.

```rust
#[derive(Default)]
pub struct Designer { look: Option<PresetId> }

impl Entry for Designer {
    type Params = ();
    type Access = (common::OwnData,);
    type Ext = ();
}

impl View for Designer {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>) {
        let Some(placement) = cx.instance::<ToneParams>() else { return };
        ui.split(Axis::Horizontal, |ui| {
            ui.preview(Preview {
                source: PreviewSource::Placement(placement.id()),
                overrides: Overrides::none(),
                region: Region::Whole,
                scale: PreviewScale::Fit,
            })
            .compare(Compare::Split)
            .linked("main")
            .tools(&["tone-brush"]);
        }, |ui| {
            ui.properties(|p| {
                p.row(t!("tone.warmth"), |ui| ui.bound(Bind::param_of(&placement, ToneParams::WARMTH)));
                p.row(t!("tone.contrast"), |ui| ui.bound(Bind::param_of(&placement, ToneParams::CONTRAST)));
            });
            ui.section(t!("tone.looks"), |ui| {
                ui.wrap(|ui| {
                    for preset in cx.presets() {
                        let thumb = ui.preview(Preview {
                            source: PreviewSource::Placement(placement.id()),
                            overrides: Overrides::preset(preset.id()),
                            region: Region::Whole,
                            scale: PreviewScale::Thumbnail(128.0),
                        })
                        .key(preset.id())
                        .a11y_name(preset.name());
                        if thumb.clicked() {
                            self.look = Some(preset.id());
                        }
                    }
                });
            });
            if let Some(look) = self.look.take() {
                let r = cx.apply_preset(&placement, look, PresetMode::Merge);
                cx.report(r);
            }
        });
    }
}

pub fn plugin() -> Plugin {
    Plugin::new()
        .effect("tone", Tone)
        .editor("tone-designer")
        .page("tone-designer", Designer::default)
        .slot(PageSlot::Workspace)
        .tool("tone-brush", ToneBrush::default)
}

craft_plugin::export!(plugin);
```

On a bound page `cx.apply_preset` adds the preset's values to the pending state like any other edit, so the preset
choice is undone by Cancel.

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
| T12 | Bound handle drag; symbolic `interact@1` geometry | Zero calls during drag; geometry follows |
| T13 | Tool gesture: restate, coalesced updates, Commit; then each cancel trigger of section 5.7 | One transaction equal to the uncoalesced run; zero history on each cancel |
| T15 | Brush stroke with dropped samples | Stroke cancelled, never smoothed across the gap |
| T16 | Canvas hit regions: reverse paint order, clip, keyboard traversal | Same hit as pointer; accessible names present |
| T17 | Host animation, reduced motion on and off | Zero calls; final state under reduced motion |
| T18 | Shader canvas: validator rejects storage write; device loss | Rejected at pack; fallback shown on loss |
| T19 | Frame tap during playback with a slow plugin | No playback stall; drop-oldest; zero taps when hidden |
| T20 | Replacement: choose, trap, revoke, missing package, safe mode, digest change | Built-in restored at once each time; choice not inherited by new digest or imported workspace |
| T21 | Added panel missing at workspace load | Inert placeholder in place; Remove from layout works |
| T22 | Trusted sheet with injected, replayed, automation and pre-sheet input; a dialog without user activation | No approval, accessible Cancel works; the dialog shows as a notification |
| T24 | Version negotiation: unknown optional prop, unknown required prop, `Choice` node | Ignored; fallback; first supported branch |
| T25 | OS file drop on entries with and without `files::Open` | Handles for the dropped files only; nothing without it |
| T26 | Revoke mid-drag and mid-turn | Capture released, draft dropped, late reply discarded |
| T27 | Page bound to a placement: slider drag on the page, handle drag on the canvas, inspector edit, then Done; again with Cancel; again with the placement deleted from outside | Page, inspector, canvas and `Preview` show the same pending values each frame; Done gives one undo step; Cancel and outside deletion give zero history; a new placement leaves nothing on Cancel |
| T28 | Command opens a page bound to its pending transaction; OK, then Cancel | OK commits the command's one transaction; Cancel leaves zero history; edits outside `type Access` fail to compile |
| T29 | Panel staged preview: restage three times, then a committed edit elsewhere, then a document switch | One preview shown at a time; dropped on the edit and on the switch, with a `Topic::Pending` turn; never journaled, saved or exported |
| T30 | `Preview` of each source kind, with overrides, compare, pan, zoom and `.orbit()` | No `ViewTurn` carries pixels; pan, zoom, split and orbit cost zero calls; overrides never reach the document; counts past `ui.preview.full` and `ui.preview.thumbs` show placeholders |
| T31 | Plan preview of an imposition and a toolpath | The host plan viewer draws the plan; the plugin receives nothing back |
| T32 | Tool hover over a path: anchor, in handle, out handle, segment; rest ticks during a held stroke | `Hit { part }` matches the host hit test; one hover in flight; ticks at the declared rate only while pressed and still |
| T33 | Passive overlay with a tooltip region; an overlay that sends a handle | Tooltip drawn by the host, no event to the plugin; the handle reply is rejected |
| T34 | Show tool in a deck show; private note canary | Ink visible on the audience surface; no private data on any public path; navigation keys stay with the show |
| T35 | Jobs list: pause, resume, cancel with a partial result, reopen with an interrupted Job, parked action expiry | Pause at a unit boundary; Resume from the cursor with fresh handles; Keep and Discard behave as section 8.3; reopening never resumes |
| T36 | Plugins window: Clear data, remove a saved location, Clear index, add an expired licence, a refusal on the Limits part | Bytes stated; location revoked at once; the index warning when not rebuildable; one plain refusal line; refusal states bytes asked and free |
| T37 | Publication review of 1,204 files, one failing; all-or-none and per-item | All-or-none restores overwrites and places nothing; per-item places the others; receipts per file; Show in folder works |
| T38 | "Edit in" round trip: save in the program, then close the document mid-edit | New version in one undo step; the watch ends on close; the plugin never sees a program or path |
| T39 | Completed late blocks, one missed helper slot, then traps through `audio.traps` | Overload only for completed blocks, one aligned substitution for the missing slot, bypass on trap, package off at the threshold. No UI wait. |
| A1-A18 | Section 11 | As stated |
| P1 | Same panel built natively and as a plugin, same document and device; local echo | Median frame-cost ratio ≤ 1.2; plugin UI ≤ 2 ms p95 at 60 Hz (≤ 1 ms at 120 Hz); echo next frame p95, correction within two frames p95 |

First proofs, in order: generated glow inspector, dock panel and appended Effect Controls section in EffectCraft, then
FilmCraft with the same digest; the Info replacement in both; the suggestions pane in WordCraft and DesignCraft; a
designer page bound to a placement in PhotoCraft (section 14.7).

## Spine change requests

Requests 1 to 3 and 5 of revision 1 are settled: "mount" is in the spine's words; D28, D33, D35 and D36 fixed the view
kinds and slots; D42 names the processor's session part `interact@1`; D43 registers `anim@1`. One stays open:

4. **Quick actions slot.** Section 6.1 has a quick actions slot (Qa) that spine section 7's slot list lacks. Add it,
   or fold it into the context menu slot.

## Open

1. **Turn cost.** The 1.5 ms per small turn is an estimate. Measure Wasmtime and browser-worker turns with real
   trees before the View row of limits.md section 3 and `ui.frame.share` are confirmed.
2. **Replaceable panels beyond Info.** Which panels the owner wants opened next, in which apps.
3. **Craft UI pin convergence.** Items 1-14, 16 and 17 of section 13.1 need one craft-libs revision per app, and the
   web accessibility bridge (`attach_accessibility_canvas`) exists only on newer pins; the owner decides whether
   apps bump to a common revision before any app, desktop or web, offers views.
4. **Shortcut ownership.** May plugins suggest default chords, or only appear in the palette until a user assigns one?
