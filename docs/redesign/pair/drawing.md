# Plugin drawing and high-performance interaction

Design note for [ui.md](../ui.md) "Custom surfaces", [SDK.md](../SDK.md), [interaction.md](interaction.md) and [queue.md](queue.md). It specifies how a plugin draws and responds to input inside the shared trusted craft-ui renderer: node editors, realtime scopes, keyframe curves and editor overlays. It covers the capability, its bounds and how it is proved, from the craft-libs code as it exists. **Verdict: ISSUES.** The retained-scene model holds. It needs eight craft-libs changes (§8) and two app bumps before any custom drawing is more than polylines, 8-bit textures and rectangular clips. EffectCraft does not yet paint the viewer through the framework canvas.

## 0. Method, revisions, limits

- Read-only. No build, run, benchmark or launch. Every number below is either a committed fixture quoted with its path or a **proposed** budget.
- Primary UI source: `plugins-craft-libs@10b2df659eae8a3be83c52cd13114c821bfb8873` (= checked-out HEAD), `docs/craft-framework.md`, `docs/ui-docking.md`, `docs/gpu-backends.md` and the crates named below, read with `git show`/`git grep`.
- Apps: EffectCraft (EC) `plugins-effectcraft@c365cc90aa69966e73eee78e0e95263078dd5b40`, FilmCraft (FC) `plugins-filmcraft@05825bc05f5a007b2925fc7d830aa86eacabacdc`, both checked-out HEADs. Pins come from each app's own `Cargo.toml`/`Cargo.lock`. EC resolves 51 packages at craft-libs `842aedc3`, 21 at `33be3562` (including `craft-timeline` and the media crates), plus single packages at `241ed386`, `1f6c3a21` and `98583a57`. FC resolves all 108 at `51ae85bc`. Both pins are ancestors of `10b2df65`.
- plugins-home was inspected at HEAD `350bae73`. The brief cites `c3437947`. The [panel contract](panels.md) integrates the subsequent review.
- External claims rely only on W3C, WHATWG, ITU and Unicode documents (§11). No vendor SDK, GPL source or product code was opened.

## 1. What exists, what each app resolves, what each app uses

"Pin" means the crate exists at the app's resolved craft-libs rev. "Used" means a call site exists at the app SHA.

| Capability at `10b2df65` | Facts that constrain plugins | EC pin / used | FC pin / used |
|---|---|---|---|
| `craft-ui-canvas` `Canvas`, `CanvasSpace`, `ToolHost`, `CanvasTool` (`src/canvas/{mod,space,tool,tool_host}.rs`) | A tool reads no egui. `press/drag/release/hover/cancel/key/paint/cursor/access/claims/regions`. `ToolPointer{pos (screen pts), mods, sample, button, clicks, time, kind}`. `time` is **the pass's time**. A drag is delivered **once per pass at the latest position** unless `takes_every_move()`. `ToolHost::inject` delivers automation input "as a hand's does" | locked (`842aedc3`) / **only** `runtime::focus::host_canvas` (`crates/ui-egui/src/framework.rs:151`). The viewer is EC's own painter (`panels/viewer/*.rs`) | locked / `host_canvas` (`framework.rs:355`). Monitors and the graphics canvas are FC's own (`panels/graphics/canvas.rs`, `monitor_view.rs`) |
| `CanvasView` (`craft-behavior/src/canvas/view.rs:18`) | `rect, center, zoom, rotation (deg), flip_x`, pixel aspect. `space::pixel_aligned` | — | — |
| `Draw` (`ui-contract/src/primitives/draw.rs`) | `PaintShape::{Rect, Circle, Polygon (non-crossing), Path (open polyline)}`. **No Béziers, no fill rule, no path clip** (`clipped(rect)` only). Colours only `StyleColor`/`DataColor`. `StrokeWidth` named or `DataWidth`. `Dashes`. `texture`/`texture_quad`. `kept_mesh(id, key, build)` caches tessellation. `kit::ramp` is a **linear, axis-aligned** multi-stop ramp. No blend modes | in lock | in lock |
| Raster display (`canvas/raster/mod.rs`, `raster_source.rs`, `textures/limits.rs`) | `RasterSource{size, revision, damage(since), read(region, factor, out)}`, output **sRGBA8 premultiplied**. Detail textures above the reduced base. `MAX_TEXTURE = 4096`. `AppPaint` lets the app add a GPU paint callback | locked / not used | locked / not used |
| `CanvasBody::display_part` (`canvas/display_part.rs`) | A keyed `GRAPHICS_OBJECT` access node, **read-only: not focusable, not clickable** | **absent at `842aedc3`** | present / not used |
| `NodeGraph`/`NodeKind` (`ui-widgets/src/graph/*`) | Free layout over app-stored `positions`. `geometry_changes(topology_revision, dirty_nodes)`. `NodeEvent::{Wired, WireEnded, Clicked, Edit}`. Wires are 16-segment polylines (`CURVE_SEGMENTS`). `timings::FrameWork` spans | locked / not used. EC's Flowchart is its own (`panels/flowchart.rs`) | locked / not used |
| `GraphEditor` (`craft-timeline/src/ui/graph.rs`) | `GraphCurve{samples, keys}`, `GraphKey` with Bézier handles, `GraphKeyDrag::{Host, Preview}`, `GraphAction` | `craft-timeline` locked at **`33be3562`**, not `842aedc3` / not used. EC has its own `panels/graph.rs` (1,239 lines, `keys.*` commands) | **used**: `panels/effect_controls/graphs.rs:3`, `GraphKeyDrag::Preview` (`appearance.rs:291`) |
| `craft-scopes` + `craft-imaging::ui::scopes::VideoScopes` | `Signal` decimated to ≤480×270. `histogram_hdr_into`, `linear_to_pq`. `paint` produces premultiplied RGBA8 | **absent** / EC uses `effectcraft_raster::scopes` (`panels/scopes_panel.rs`) | present / **used** through `scope_worker` off the UI pass (`panels/scopes.rs:5-6`) |
| `craft-tablet` | Windows Ink reports **every coalesced frame oldest-first**. Wayland gives ordered actions. Browser reader | **absent** | present / not used |
| `ImeSurface` (`primitives/ime_surface.rs`) | The runtime owns IME and preedit for a framework editor part | present | present |
| Memo, `Lazy`, collections (`craft-framework.md` §3.6) | Settled views replay records. Out-of-view content does not run. The access tree covers the view only | present | present |
| `craft-gpu` | `canvas`, `vector`, `budget`, `health` are **"next"**. On wasm32 there is no adapter | — | — |
| App GPU picture | `viewer_f16`, Project Settings ▸ HDR clip/compand (`app/viewer_frames.rs:55`, `color_picker.rs:749`). Own wgpu sampler (`viewer/frame.rs:88`) | — | Rgba16Float compositor gate (`crates/ui-egui/src/gpu.rs:6-20`) |

Committed reference measurements. Machines are unspecified, so use them only as relative baselines. `crates/ui-bench/baseline/foundation.json` (`a2676b8e`, 2026-11-12) gives these medians: `canvas-50-controls` 0.057 ms, `canvas-view-4k` 0.217 ms, `inspector-500-fields` 9.675 ms, `virtual-list-10000` 0.727 ms. `crates/ui-widgets/docs/windows-graph-phases.csv` gives wired graph medians of 7.87–10.19 ms and p95 11.5–13.5 ms with accessibility. The CSV does not record the node count.

**Consequences.** (a) The renderer can reuse `Draw`, `kept_mesh`, `RasterDisplay`, `NodeGraph`, `GraphEditor` and `VideoScopes`. It must add curves, fill rules, path clips, gradients and coalesced samples. (b) Plugin drawing at EC's pin needs a craft-libs bump. Plugin drawing in EC's viewer and graph also needs adapter work, because those surfaces do not use the framework. (c) No plugin can get HDR or blend modes in chrome until the craft-gpu canvas lands.

## 2. Decision: three tiers, one wire model

Prefer the lowest tier that works. All three share the surface key, generation, gesture ledger and semantics of [interaction.md §3–4](interaction.md).

| Tier | Plugin supplies | Host draws with | Typical use |
|---|---|---|---|
| **A. Host component** | Typed data and events for a known component: `NodeGraph`, `GraphEditor`, `VideoScopes`, `LevelMeter`, `Table`, inspector | The app's pinned craft-ui component | 80% of node editors, curve rows, scopes and meters |
| **B. Guest scene** | A retained, versioned `Scene` of paths, paints, text, images, instances, hit regions and semantics, plus host-local manipulators | `craft-ui-scene` (new, §8) lowered to `Draw`, meshes and textures | Bespoke node bodies, custom curve controls, overlays, instruments |
| **C. Pixels** | An image plan run by host kernels ([performance.md](../performance.md)) | Shown by surface reference through `RasterSource`/`AppPaint` | Previews, thumbnails, scope traces computed by a plugin |

Rules that hold for every tier:

1. **No guest code runs per frame.** The guest produces scene patches and proposals at event rate. The host animates, scrolls, zooms, hit-tests and echoes drags locally from retained data.
2. **The guest never sees a pointer to egui, wgpu or the app.** It sees bytes in `craft.scene/1`.
3. **Guest content is never drawn in a host-modal, consent, chrome or trusted layer.** The renderer draws guest content only inside the surface's clip, on its own layer below every host overlay. Guest content cannot be raised above it (§9 D14).
4. **Tokens are references.** Theme, contrast, density, DPI, locale and reduced-motion changes re-resolve on the host without a guest call. Only measured text that the guest subscribed to triggers a `LayoutChanged` event.

## 3. The scene model (`craft.scene/1`)

Proposed types. They specify ownership and limits. They are not claimed to compile.

```rust
pub struct SceneRev(pub u64);
pub struct ElemKey(pub u64);

pub enum Space { Surface, View(ViewToken), Screen }

pub enum PathVerb { Move(P2), Line(P2), Quad(P2, P2), Cubic(P2, P2, P2), Arc(ArcTo), Close }
pub struct PathData { verbs: Vec<PathVerb>, rule: FillRule }
pub enum FillRule { NonZero, EvenOdd }
pub struct StrokeStyle { width: Width, join: Join, miter_limit: f32, cap: Cap, dash: Option<DashArray> }
pub enum Width { Named(StrokeWidth), Data(f32), Hairline }

pub enum ColorRef { Token(SemanticRole), Data(DataSlot), Value(ColorValue) }
pub struct ColorValue { space: ColorSpaceId, components: [f32; 3], alpha: f32 }
pub enum ColorSpaceId { Srgb, LinearSrgb, DisplayP3, Oklab, Rec2100Pq, Rec2100Hlg }

pub enum Paint {
    Solid(ColorRef),
    Linear { from: P2, to: P2, stops: Stops, interp: Interp, spread: Spread },
    Radial { center: P2, radius: f32, focus: Option<P2>, stops: Stops, interp: Interp, spread: Spread },
    Conic { center: P2, start_deg: f32, stops: Stops, interp: Interp },
    Image { image: ImageRef, sampling: Sampling, tile: Option<Spread> },
}
pub enum Blend { Normal, Multiply, Screen, Overlay, Darken, Lighten, Difference, Additive }

pub enum Elem {
    Fill { path: GeomRef, paint: Paint },
    Stroke { path: GeomRef, style: StrokeStyle, paint: Paint },
    Text(TextBlock),
    Image { image: ImageRef, dest: Quad, sampling: Sampling },
    Instances { symbol: SymbolRef, items: InstanceBuffer },
    Plot(PlotSpec),
    Group { children: Vec<ElemKey>, transform: Affine, clip: Option<GeomRef>, opacity: f32, blend: Blend, bound: Option<Binding> },
    TextBox(HostTextBox),
}

pub struct HitRegion { key: ElemKey, shape: HitShape, z: i32, sense: Sense, cursor: NamedCursor, role: Role, manip: Option<ManipKey> }
pub struct SemNode { key: ElemKey, role: Role, name: MessageRef, value: Option<SemValue>, actions: ActionSet, pos_in_set: Option<(u32, u32)> }

pub enum ScenePatch {
    Full { rev: SceneRev, root: ElemKey, elems: Vec<(ElemKey, Elem)>, hits: Vec<HitRegion>, sem: Vec<SemNode> },
    Delta { base: SceneRev, rev: SceneRev, ops: Vec<PatchOp> },
}
pub enum PatchOp { Put(ElemKey, Elem), Remove(ElemKey), Hits(Vec<HitRegion>), Sem(Vec<SemNode>), Geom(GeomKey, PathData) }
```

**Coordinates and device scale.** `Space::Surface` is in logical points from the surface origin. `Space::View(token)` uses the host's versioned document↔screen mapping. That mapping is built from `CanvasView` (zoom, rotation, flip, pixel aspect), crop and preview reduction, and EC/FC's `PointSpace::{Source, Output}` ([interaction.md §5](interaction.md)). `Space::Screen` is for handle-sized decorations that keep their size under zoom. The host alone multiplies by `pixels_per_point` and pixel-aligns crisp axis lines through `pixel_aligned`. `Width::Hairline` is one physical pixel. A guest never reads physical pixels or monitor identity. A DPI change re-tessellates on the host, because `kept_mesh` already keys on `pixels_per_point`.

**Paths.** Flatten curves on the host with a tolerance of ¼ physical pixel, so curves stay smooth at every zoom. Fill rule, join, miter limit and cap follow [SVG 2 painting](https://www.w3.org/TR/SVG2/painting.html) (default miter limit 4). Shared geometry goes in a `GeomKey` table, so a thousand wires reuse one shape and differ only by transform.

**Colour.** Chrome uses `Token`. Plotted series, channel colours and node tones use `Data(slot)`, which the theme resolves and the contrast pass checks. That matches the framework's "State cue: curve and channel colours 4.5:1 in high contrast". `Value` is allowed only for document data that the user chose: a swatch, a pixel sample, a gradient being edited. Like the framework's "Exempt" class, it is never used for text or controls. In high-contrast mode the host replaces `Data` with high-contrast tokens and outlines `Value` fills with the overlay-halo pair. Gradients interpolate in a declared `Interp` (sRGB, linear, Oklab), have ≤16 stops and follow `craft-cms` conversions. They are never converted in the guest.

**HDR.** Scene colours carry their space. Chrome passes through egui's 8-bit sRGB pipeline, so `Value` in PQ, HLG or extended linear is tone-mapped by the host to SDR in chrome. SDR graphics white is anchored at 203 cd/m², following [ITU-R BT.2408](https://www.itu.int/dms_pub/itu-r/opb/rep/R-REP-BT.2408-9-2026-TOC-HTM-E.htm). HDR passes through unclipped only in a **content viewport** that the app already renders on the GPU: EC `viewer_f16` and FC's Rgba16Float compositor. There a Tier C surface reference keeps float pixels and a Tier B overlay stays SDR graphics white. On the web, offer HDR only where [`dynamic-range: high`](https://www.w3.org/TR/mediaqueries-5/) holds and a GPU path exists. Today that is nowhere (`docs/gpu-backends.md` wasm32 gap).

**Blending.** Formulas follow [Compositing and Blending Level 1](https://www.w3.org/TR/compositing-1/). egui composites premultiplied source-over only. v1 therefore accepts `Normal` plus group opacity everywhere. The remaining modes are an **optional operation** `scene.blend@1` that is available only on a host whose craft-gpu `canvas` renders isolated groups offscreen. A package that requires it is ineligible elsewhere, and the reason is shown in Plugins. CPU emulation is not offered: it would cost a readback per group per frame.

**Text and typography.** The guest sends `TextBlock{runs: [(MessageRef | Literal(String), TextStyle)], wrap, align, max_lines, elide}`. `TextStyle` is a `TypeRole` (Caption…Mono) for chrome, or `ContentText{font: FontRef, size_pt, features, axes}` for document text. `FontRef` names a font the host font store can supply, or a licensed font packaged with the plugin, which is validated and subset by `craft-font-subset` on install. The host shapes with `DocText`/`FaceRun`, applies bidi ([UAX #9](https://www.unicode.org/reports/tr9/)) and cursor segmentation ([UAX #29](https://www.unicode.org/reports/tr29/)), and scales roles by the Text size setting (0.83–1.33×). Guests never send glyph IDs. A guest that needs metrics asks `measure(TextBlock, max_width) -> TextMetrics` as a bounded request. The answer is keyed by locale, font and scale revision, and a later change raises `LayoutChanged`.

**Images and textures.** An `ImageRef` is host-issued: a packaged asset, a picked document asset, a Tier C output surface, or a guest-uploaded tile. Uploads are `Rgba8Premul{srgb}` or `Rgba16FLinear`, in tiles of at most 1024² charged to the ledger. The egui path stores RGBA8. A float upload on the egui path is converted on the host. Images larger than `texture_side()` (4096 by `MAX_TEXTURE`, or the device's limit; WebGPU's default `maxTextureDimension2D` is 8192, [WebGPU limits](https://www.w3.org/TR/webgpu/#limits)) are shown as `RasterSource` detail tiles, never as one texture. Sampling is `Nearest` or `Linear`. `RasterDisplay` already picks sharp sampling at whole zooms and ≥200%.

**Plots and data feeds (realtime path).** `PlotSpec{feed: FeedRef, kind: Polyline | Bars | Points | Trace(ImageFeed), x: AxisMap, y: AxisMap, decimate: MinMaxPerColumn | Latest}` binds a primitive to a **host-owned ring**. A feed is produced either by a host analyzer the user selected (`craft-scopes::compute_into` on a scope worker, as in FC) or by a plugin compute job at a declared rate ≤ display rate. The renderer draws the newest complete frame at display rate with no guest call. Old frames are replaced. Peaks are aggregated across skipped frames with min/max per column, `PeakHold` semantics as in `ui-widgets::meter`. A feed never back-pressures audio or playback ([ui.md](../ui.md) delivery table).

**Instances.** `Instances{symbol, items}` draws N copies of a cached symbol mesh with a per-item `Affine` and `ColorRef`, for graph ports, keyframe diamonds and scatter points. Hit regions can be instanced the same way (`HitShape::InstancesOf(symbol, reach)`).

**Large virtual views.** A surface declares `Virtual{extent: Rect64 | TimeRange, chunk: Size, lods: [ZoomBand]}`. The host requests `chunk(key, lod)` for the view plus one chunk of margin. Pending chunks show the last good LOD, never blank. Off-view chunks drop their meshes but keep keys, extents and semantic `pos_in_set`, matching the framework's `Lazy` and collection rules. Focus or a reveal of an off-view key asks the guest for that chunk first ("reveal by key"). Residency is capped (§6), and the cap evicts least-recently-visible chunks.

## 4. Interaction fast path

**Host-local manipulators** are the core performance mechanism. A guest declares what a drag means. The host then executes the drag at full input rate with zero guest calls until it ends:

```rust
pub enum Manip {
    Point { value: P2, space: Space, bounds: Option<Rect>, snap: SnapSpec },
    Axis { value: f32, along: Vec2, range: Range, step: Option<f32> },
    Angle { value: f32, center: P2, step_deg: Option<f32> },
    Translate { selection: SelectionRef, grid: Option<f32> },
    Lasso | Marquee { mode: SelectMode },
}
pub struct Binding { manip: ManipKey, to: BindTarget }
pub enum BindTarget { GroupOffset, GroupRotation, ParamDraft(ParamId), HandleOf(ElemKey) }
```

- The host maps samples through the same view mapping it draws with, applies the constraint and snapping (`ToolContext::snap*`) and moves bound groups locally. It runs the gesture ledger: `Begin → Update* → End | Cancel(reason)`, using `craft_behavior::CancelReason` and `document_moved()` semantics. For parameter bindings it uses the [private draft](interaction.md), with one commit only on acceptance.
- The guest receives a **coalesced** `ManipUpdate{seq, value}` at most once per host frame, newest only, and always the final `ManipEnd{seq, value}`. It may answer with a scene patch, for example re-routing wires or snapping to a port. A reply whose `seq` is older than the newest sent update is discarded. A missing reply never blocks the echo.
- Free-form input that only the guest can interpret (a custom brush, a gesture recognizer) uses `Sense::Samples`. The host batches ordered `Sample{t_us, pos, pressure, tilt, rotation, rotation_available, eraser, wheel}` chunks of ≤256 samples. Timestamps come from the device, not the pass, and come from `craft-tablet` where available. While the guest works, the host draws an **ink echo** with predicted points. Predicted points are never delivered for commit and are discarded when real samples arrive, the role the web's [`getPredictedEvents`](https://www.w3.org/TR/pointerevents3/) plays. Losing credits cancels the draft instead of connecting across a gap ([ui.md](../ui.md)).
- Hit testing is host-side over the retained hit regions, using `ToolContext::reach()` (`size.hit.target`). Measure effective targets and spacing in the final viewport against the [WCAG 2.5.8 criteria](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html). A reach halo alone cannot guarantee compliance. Overlapping regions resolve by `z`, then key order. Hover is opt-in per region, latest only.
- Keys go first to the host modal, then the focused host text box, the active tool and the surface's claimed chords, the same `ToolClaims` model (`keys`, `nudges`, `deletes`). Space, F6, Tab, Escape and system chords stay the runtime's (`craft-framework.md` §2.2).

**IME and text editing.** Guests never receive composition events. Editable text in a scene is an `Elem::TextBox(HostTextBox{key, value, kind: SingleLine | Multi | Number{unit}})`. The host renders it with its own `TextField`/`ImeSurface` at the scene-mapped rect. It owns caret, preedit and candidate placement, and follows [UI Events composition](https://www.w3.org/TR/uievents/#events-compositionevents) ordering on the web. The guest receives `TextCommitted{key, value, input_rev}` only at commit, never during composition. That covers node rename (F2), note text and numeric handle fields.

**Accessibility.** Every hit region with `Sense` other than `None` must have a `SemNode` with the same key. Validation rejects a scene that lacks one. The renderer maps roles onto AccessKit through the app's pin and adds a new `CanvasBody::interactive_part` (§8). The surface is a `graphics-document`, objects are `graphics-object` and markers are `graphics-symbol`, as in the [WAI-ARIA Graphics Module](https://www.w3.org/TR/graphics-aria-1.0/). Keyboard: one Tab stop per surface, arrows move a roving lead through semantic order, Enter activates, F2 renames, Shift+F10 or the Menu key opens the context menu. Every manipulator has numeric `spin` children (SetValue, Increment, Decrement), as the handle rule in [interaction.md §4](interaction.md) requires. `pos_in_set` covers virtual chunks. Announcements are `polite` and never fire per meter tick. Host-driven tweens (`Tween{target, duration: MotionToken}`) collapse to zero under reduced motion. A guest cannot run a timer-driven animation.

## 5. Typed API examples (guest SDK, proposed)

### 5.1 Bespoke node editor: Tier A graph with Tier B bodies

```rust
#[craft::surface(id = "patch-graph", version = 1, kind = Panel, placements = [Dock])]
fn patch_graph(cx: SurfaceCx<'_>, doc: GraphView<'_>) -> Result<Surface> {
    let mut g = NodeGraphSpec::new(doc.revision());
    for n in doc.nodes() {
        g.node(n.id(), n.position(), NodeLook {
            title: n.title_key(),
            header: Some(Tone::Data(n.category().slot())),
            ports: n.ports().map(|p| PortSpec::new(p.name_key(), p.direction(), p.tone())),
            body: Some(BodyScene::keyed(n.preview_rev(), |s| {
                s.image(n.thumbnail(), Fit::Contain)?;
                s.plot(n.activity_feed(), PlotKind::Bars, Decimate::MinMaxPerColumn)
            })),
        })?;
    }
    for w in doc.wires() { g.wire(w.id(), w.from(), w.to())?; }
    g.virtualize(ChunkGrid::points(1024.0), [ZoomBand::below(0.35).boxes_only()]);
    g.on(|ev, edit| match ev {
        GraphEvent::Wired { from, to, .. } => edit.propose(GraphEdit::connect(from, to)),
        GraphEvent::Moved { nodes, delta } => edit.propose(GraphEdit::translate(nodes, delta)),
        GraphEvent::Renamed { node, text } => edit.propose(GraphEdit::rename(node, text)),
        _ => Ok(()),
    });
    Ok(Surface::graph(g))
}
```

The host renders `NodeGraph` with a generated `NodeKind` that paints each body from the cached scene. Node moves are `Manip::Translate`, echoed locally. The guest sees only `Moved` at End, as one proposal and one undo step. Wiring uses the existing `NodeEvent::Wired`. A refused port is the host's `WireEnded{refused}`. Port names feed the existing port access nodes. Missing in craft-libs: dirty-node updates for very large graphs beyond `geometry_changes`, and chunk virtualization of `positions` (§8).

### 5.2 Realtime scope: Tier A analyzer or Tier B plot over a feed

```rust
#[craft::surface(id = "phase-scope", version = 1, kind = Panel)]
fn phase_scope(cx: SurfaceCx<'_>) -> Result<Surface> {
    let src = cx.require(Source::PickedAudioBus)?;
    let feed = cx.feed(FeedSpec::xy_pairs(src, Rate::display(), Capacity::frames(4), Window::samples(2048)))?;
    let mut s = Scene::new(Space::Surface);
    s.stroke(Geom::circle(P2::ZERO, 1.0), StrokeStyle::named(StrokeWidth::Thin), ColorRef::Token(Role::LineMuted))?;
    s.plot(PlotSpec::points(feed).map_unit_square().fade(MotionToken::Slow))?;
    s.text(TextBlock::role(msg!("scope.correlation"), TypeRole::Caption))?;
    s.semantics(SemNode::graphics_document(msg!("scope.name")).live_value(feed.summary(Summary::Correlation), Live::OnChangeAtMost(Hz(2))))?;
    Ok(Surface::scene(s))
}
```

The guest runs once. The host draws the feed at display rate. A video scope instead binds `Analyzer::Waveform{source, kind}`, which FC already computes on `scope_worker` and draws with `VideoScopes`. The plugin contributes settings and a custom graticule. A plugin-computed trace is a Tier C `ImageFeed` (RGBA8 ≤480×270, ≤518 KB per frame) with latest-wins delivery.

### 5.3 Keyframe curve control

On hosts with `GraphEditor` (FC), the plugin supplies only an interpolation: `#[craft::easing(id = "spring")] fn spring(t: f64, p: &SpringParams) -> f64`. The host samples it into `GraphCurve.samples` at the view's resolution and caches by `(params, range, px)`. Key drags stay the host's (`GraphKeyDrag::Preview` in FC). In EC the adapter must feed the same samples into `panels/graph.rs::GraphView`, because EC does not use `GraphEditor`.

A custom ease editor inside a plugin panel:

```rust
let ease = cx.param::<CubicEase>("ease")?;
let mut s = Scene::new(Space::Surface).with_frame(Rect::unit());
s.stroke(Geom::cubic(P2::ZERO, ease.c1, ease.c2, P2::ONE), StrokeStyle::named(StrokeWidth::Medium), ColorRef::Data(DataSlot(0)))?;
for (k, at) in [(H1, ease.c1), (H2, ease.c2)] {
    s.handle(k, at, Manip::Point { value: at, space: Space::Surface, bounds: Some(Rect::new(0.0, -1.0, 1.0, 2.0)), snap: SnapSpec::step(0.01) })
        .bind(BindTarget::ParamDraft(ParamId::sub("ease", k)))
        .name(msg!("ease.handle", k))?;
}
s.bind_curve_to_drafts(Geom::cubic_from_params("ease"))?;
```

During a drag the host redraws the curve from the **draft** parameter values, so preview needs no guest call. End produces one proposal with the final value: one undo step, zero steps on Escape. Each handle exposes X/Y spin nodes. The preset row and Reset are ordinary inspector controls generated from the schema ([ui.md](../ui.md) "One parameter inspector").

### 5.4 Editor overlay on the viewer

```rust
#[craft::overlay(id = "lens-guides", version = 1, on = Viewer, space = PointSpace::Source)]
fn guides(cx: OverlayCx<'_>, p: &LensParams) -> Result<Scene> {
    let mut s = Scene::new(Space::View(cx.view_token()));
    s.stroke(Geom::ellipse(p.center, p.radii), StrokeStyle::named(StrokeWidth::Thin).dashed(), ColorRef::Token(Role::OverlayStroke))?;
    s.handle(CENTER, p.center, Manip::Point { value: p.center, space: Space::View(cx.view_token()), bounds: None, snap: SnapSpec::host() })
        .bind(BindTarget::ParamDraft(ParamId::new("center")))
        .name(msg!("lens.center"))?;
    s.handle(RADIUS, p.center + p.radii, Manip::Axis { value: p.radii.x, along: Vec2::X, range: 1.0..=10_000.0, step: None })
        .bind(BindTarget::ParamDraft(ParamId::new("radius")))?;
    Ok(s)
}
```

The overlay is clipped to the viewer picture rect. Overlays are passive by default. Only the active tool's overlay receives input. Overlays are excluded from export and from Tier C capture. A view-token mismatch or a singular transform cancels the gesture. The overlay re-renders from retained data on zoom and pan without a guest call, because geometry is stored in view space and mapped by the host.

## 6. Resource bounds (proposed defaults, per surface; per package ≤ 3× unless noted)

| Resource | Cap | On exceed |
|---|---|---|
| Elements / hit regions / semantic nodes materialized | 50,000 / 20,000 / 5,000 | Apply the [panel failure policy](panels.md) |
| Path verbs per path / per scene | 20,000 / 400,000 | Rejected before tessellation |
| Coordinate magnitude, all floats | finite, \|x\| ≤ 2²⁴, transforms invertible with det ≥ 1e-9 | Rejected |
| Group nesting, clip depth, gradient stops, dash entries | 8, 4, 16, 16 | Rejected |
| Text per scene | 256 KiB UTF-8, 5,000 runs, 64 font refs | Rejected |
| Resident images / bytes / upload per frame | 64 / 64 MiB / 8 MiB | Upload deferred to later frames. Over the cap rejected |
| Virtual chunks resident | 256 | LRU eviction |
| Feeds / ring bytes | 8 / 1 MiB each | Feed refused at declaration |
| Patch size / patches in flight / patch rate | 1 MiB / 1 / ≤ display rate | Coalesced. Newer replaces queued |
| Tessellation per frame (host) | 2 ms worker time per surface | Remaining work continues next frame on the last mesh |
| Measure requests | 64 in flight per package | Busy indication, no queue growth |

All charges flow into the [performance.md §6](../performance.md) `Reservation` ledger. Repeated overruns pause the surface with a reason. Other surfaces keep working.

## 7. Budgets and lifecycle

**Proposed, measurable targets** (qualify per machine, [performance.md](../performance.md) method):

| Path | Target |
|---|---|
| Input sample → host-local echo painted | ≤ 1 display frame at p95, 0 guest calls |
| Manip update → guest patch visible | ≤ 2 frames at p95 for snap/route replies. Late replies dropped, never shown stale |
| Host rendering of all visible plugin surfaces | ≤ 2 ms p95 per frame at 60 Hz, inside ui.md's shared 4 ms plugin servicing ceiling |
| Unchanged scene | Replayed as a memoized view: 0 guest calls, 0 tessellation, allocations equal to the `canvas-50-controls` class |
| Plugin `NodeGraph` vs native `NodeGraph` same workload | ≤ 1.2× median frame (the [performance.md](../performance.md) relative goal) |
| Feed draw | ≤ 1 ms p95 per scope at 60 Hz. Audio underruns = 0 attributable |
| Hidden or minimized surface | 0 guest calls, 0 uploads, feeds paused unless declared background meters |

**Lifecycle.** `Declared → Mounted(gen) → Visible ⇄ Hidden → Revoked`. On Hidden: cancel gestures (`Removed`), drop meshes, keep the retained scene and keys. On return revalidate authority, view and dependencies before redisplay, and request one fresh snapshot for any gap. On DPI, theme, contrast or locale change: host-only re-resolve, plus `LayoutChanged` for measured text. On device loss: drop the GPU generation, rebuild meshes and textures from retained data and host-held image bytes, and show an explicit unavailable state for Tier C references until their producer republishes. On revoke: advance the generation before removing registrations, reject late patches and release every image and feed. On guest trap: keep the last good scene inert with an error row.

**Worker, GPU and web.** Guests run in Wasmtime on desktop and wasmi in a browser worker ([SDK.md](../SDK.md)). Scene validation and path flattening and tessellation run on a host worker that produces `epaint::Mesh` keyed by `(ElemKey, geom rev, pixels_per_point)`. The UI thread only uploads and submits. On the web, patches cross `postMessage` as transferable `ArrayBuffer`s. The host renderer stays in egui's canvas. Guests never get an `OffscreenCanvas` or a [WebGPU](https://www.w3.org/TR/webgpu/) device. There are no guest shaders anywhere in UI. Tier C pixel work uses only the sealed kernels of [performance.md](../performance.md). Web pen fidelity depends on `craft-tablet`'s browser reader or egui's event path. Missing coalesced samples lower ink fidelity, not correctness.

## 8. Implementation deltas

**Proposed dedicated kit.** A new egui-free crate `ext-scene` holds the `craft.scene/1` types, canonical encoding, validator, patch applier, resource accounting and a CPU reference flattener for tests. It is used by the guest SDK and every host. The SDK gains `#[craft::surface]`, `#[craft::overlay]`, `#[craft::easing]`, `Scene`, `Manip` and `FeedSpec`. `craft-ext test` gains a scene driver that asserts semantics, hit and bounds. It is not a picture diff, matching the framework's "no test compares pictures".

**craft-libs (one PR series, landed before the app bumps).**

1. `ui-contract::primitives::draw`: `Draw::path(&kurbo::BezPath, FillRule, Paint)` and `stroke_path_styled` with joins, caps and miter. Tessellate fills with nonzero/even-odd support, because the current `Polygon` requires non-crossing edges. Tolerance follows `pixels_per_point`.
2. Gradients: radial and conic plus multi-stop linear in a declared interpolation space through `craft-cms`, as mesh vertex colours with subdivision bounded by error. Path clip via stencil-free mesh clipping for convex clips. General path clips go to the GPU path.
3. General scene primitives provide keyed geometry, semantics and manipulators. The [kit integration](framework.md) alone maps `ext-scene` to these primitives and implements `SceneTool: CanvasTool`. Keep the framework independent of kit types. Add corresponding ui-bench scenarios.
4. `CanvasBody::interactive_part(key, rect, actions)` beside the read-only `display_part`, so drawn objects can be focusable and actionable in the one access tree.
5. `ToolPointer`: add `samples: &[TimedSample]` from `craft-tablet` coalesced frames and `predicted: &[TimedSample]` (host echo only). Wire `craft-tablet` into `ToolHost`.
6. `NodeGraph`: chunked positions for virtual graphs, a generated-kind path for host-rendered scene bodies, and `Moved` as an `EditEvent` stream for host-local translation.
7. `GraphEditor`: `GraphCurve` sampling callback with a cache key, so plugin easings never run per frame.
8. `craft-gpu::canvas` ("next"): isolated group rendering for `scene.blend@1` and float content viewports. Until it lands, those operations stay unavailable.

**EffectCraft** (`c365cc90`). Bump craft-libs to a rev with `craft-tablet`, `display_part` and items 1–7, and unify the split `33be3562`/`842aedc3` pins first. Overlays: export the view mapping from `panels/viewer/{view,geometry}.rs` as a `ViewToken`, host `SceneTool` beside `panels/viewer_tools.rs`, draw plugin overlays in `panels/viewer_overlays.rs` below EC's own handles, and add the private draft projection that [interaction.md §3](interaction.md) requires. Curves: an adapter from plugin easings into `panels/graph.rs::GraphView` sampling. Scopes: Tier A only after `effectcraft_raster::scopes` is reconciled with `craft-scopes`. Until then, Tier B plots only.

**FilmCraft** (`05825bc0`). Curves: plugin easings feed `effect_controls/graphs.rs` `GraphCurve.samples`, with Preview drags unchanged. Scopes: register plugin analyzers and graticules with `scope_worker` and `VideoScopes`. Overlays: Program monitor through `monitor_view.rs` view state mapped to a `ViewToken`, below `panels/graphics/{handles,overlay}.rs`. HDR content viewports reuse the `gpu.rs` Rgba16Float gate. Never put float pixels in egui textures.

## 9. Negative tests (each must fail closed)

| # | Setup | Expected |
|---|---|---|
| D1 | Patch with NaN, ±∞ or a coordinate of 2³⁰ | Whole patch rejected, last good scene kept, local diagnostic, no partial apply |
| D2 | One path with 20,001 verbs, or a scene of 400,001 | Rejected before tessellation. Tessellator never invoked (counter = 0) |
| D3 | Gradient with 17 stops, group depth 9 or clip depth 5 | Rejected with a typed reason code |
| D4 | `ImageRef` minted for another package, entry or generation | Refused. No pixels sampled. Cross-entry probe logged |
| D5 | Upload of 9 MiB in one frame, or a 65th resident image | Deferred, or refused at the cap. UI frame time unaffected |
| D6 | Guest element positioned over the consent sheet, title bar or a host modal | Clipped to the surface. Host layers stay above. Pixel probe at the consent sheet shows host content only |
| D7 | Guest text "Allow" styled like a host button inside its surface, then `ToolHost::inject` or MCP `ui_click` at the consent control | Consent unaffected. Trusted surfaces refuse synthetic input ([interaction.md N6](interaction.md)) |
| D8 | Hit region with `Sense::Click` and no `SemNode` | Scene rejected by validation and kittest audit |
| D9 | Handle with a 12 pt target and no spacing | Host reach halo applied. Check effective geometry, spacing and accessible alternatives after clipping, not by guest geometry |
| D10 | Guest requests predicted samples in a commit or proposal | Type-level absence. Fixture forging the field is refused at decode |
| D11 | Manip reply with an older `seq` arrives after a newer update | Discarded. Echo continues. No flicker frame shows the old value |
| D12 | Escape mid-drag on 5.3 and 5.4 | Zero history. Parameter equals the Begin value. Guest receives `Cancel(Escape)` once |
| D13 | Undo via menu during a staged handle drag | Draft discarded. Undo targets only the last committed edit |
| D14 | Guest asks for a layer order above host overlays, or a custom bitmap cursor | No such field in the wire format. Only `NamedCursor` decodes |
| D15 | Guest tries to read preedit, or receives keys while a host text box composes | No composition events delivered. `TextCommitted` only after compositionend |
| D16 | Literal `ColorValue` used for text or a control fill | Rejected: chrome requires `Token`. Data paints only |
| D17 | High contrast on, with a `Data` series at 2:1 against its plot | Host substitutes the high-contrast data token. Contrast check passes 4.5:1 |
| D18 | PQ `ColorValue` at 1,000 cd/m² in chrome | Tone-mapped to SDR. Nothing above graphics white in chrome |
| D19 | `scene.blend@1` required on a host without craft-gpu canvas | Entry ineligible with reason. No CPU fallback, no silent Normal |
| D20 | Patch with `base` ≠ current rev, or after revocation | Rejected as stale. Resnapshot requested once. After revoke, rejected by generation |
| D21 | Feed producer 10× faster than display | Latest-wins. Ring bounded. Peaks preserved across skipped frames. Audio underruns 0 |
| D22 | Hidden surface receives document changes for 60 s | 0 guest calls, 0 uploads. One resnapshot on show |
| D23 | Device loss during an overlay drag | Gesture cancelled with draft discarded if unresolved. Meshes rebuilt from retained scene. No stale texture sampled |
| D24 | Locale switch with measured text open | No guest call except one `LayoutChanged`. Keys and focus kept |
| D25 | Reduced motion on, guest tween of `MotionToken::Slow` | Zero duration. Final state painted in the same frame |

## 10. Performance tests (proposed fixtures, built on `ui-bench`'s harness and counting allocator, plus `FrameWork`-style spans)

| ID | Fixture | Metrics and pass rule |
|---|---|---|
| P1 `scene-static-10k` | 10k mixed elements, no input | Steady-state guest calls 0, tessellations 0, allocations ≤ `canvas-50-controls` baseline +10% |
| P2 `scene-graph-drag` | Same graph through native `NodeGraph` and through a plugin (Tier A + Tier B bodies), 2,000 nodes / 3,000 wires, drag 50 | Plugin/native median ≤ 1.2×. Guest calls ≤ 1 per frame during drag, 1 proposal at End, 1 undo step |
| P3 `scene-virtual-100k` | 100k nodes, chunked, pan across 50 screens then reveal by key | Resident chunks ≤ cap. Memory flat after warm-up. Reveal visible ≤ 2 frames after chunk reply |
| P4 `scene-ink-1khz` | Injected 1 kHz pen samples with device timestamps | Sample→echo ≤ 1 frame p95. Committed stroke contains every sample in order. Predicted points absent from commit |
| P5 `scene-overlay-4k` | `canvas-view-4k` plus 5.4 overlay, rotating pan each frame | Added frame time ≤ 0.5 ms p95. 0 guest calls during pan |
| P6 `scene-scope-60hz` | 5.2 at 60 Hz plus a 480×270 trace feed during playback | Host feed cost ≤ 1 ms p95. UI thread never waits on guest. Audio underruns 0 |
| P7 `scene-patch-storm` | Guest emits patches at 1 kHz | ≤ 1 in flight. UI p95 within 5% of the no-plugin run |
| P8 `scene-text-5k` | 5k labels, locale and text-size change | Reshape on host worker. ≤ 1 guest call. No frame over 2× median |
| P9 `scene-device-loss` | Inject loss through `DeviceHealth` | Recovery to first correct frame recorded. No stale texture. No panic |
| P10 `scene-web-worker` | P2 and P6 in the browser with wasmi | Reported separately. Never mixed into desktop gates |

CI gates structure and counts (calls, allocations, tessellations, residency, history steps). Wall-clock targets are qualified on named machines with published variance, as [performance.md](../performance.md) prescribes.

## 11. Limitations (stated, not hidden)

- No guest shaders, no WebGPU device, no custom fragment effects in UI. Blend modes beyond Normal and HDR in panels wait for `craft-gpu::canvas`, which is "next".
- egui textures are 8-bit sRGB and the largest side is 4096 on the egui path. HDR is faithful only in existing GPU content viewports.
- Text is host-shaped. No guest glyph IDs, no custom text engines, and plugin fonts only through validated packaging.
- Guests cannot animate per frame. Motion is host tweens on tokens.
- Accessibility of drawn content depends on the author's semantic nodes. Validation can force their presence, not their quality.
- EffectCraft needs a pin unification and bump, plus adapter work for its own viewer, graph and scopes, before any Tier B overlay or Tier A curve slice.
- The 1.2× and millisecond targets are proposals. Nothing here was measured.

## 12. Public evidence

Method: targeted searches restricted to w3.org, whatwg.org, itu.int and unicode.org on 12 Dec 2026. I read result summaries and used only claims they state directly. UAX #9 content was not surfaced by the search, so only its existence is cited.

- [Pointer Events Level 3](https://www.w3.org/TR/pointerevents3/): coalesced and predicted samples, now a Recommendation ([news](https://www.w3.org/news/2026/pointer-events-level-3-is-now-a-w3c-recommendation/)).
- [Compositing and Blending Level 1](https://www.w3.org/TR/compositing-1/): separable and non-separable modes, Porter–Duff, isolation groups.
- [SVG 2 painting](https://www.w3.org/TR/SVG2/painting.html) and [property index](https://www.w3.org/TR/SVG2/propidx.html): fill-rule, joins, miter limit default 4.
- [WebGPU](https://www.w3.org/TR/webgpu/): `maxTextureDimension2D` default 8192, compatibility 4096. Device limits are fixed at creation.
- [ITU-R BT.2408](https://www.itu.int/dms_pub/itu-r/opb/rep/R-REP-BT.2408-9-2026-TOC-HTM-E.htm): HDR reference and graphics white. 203 cd/m² verified in the [2017 edition](https://www.itu.int/dms_pub/itu-r/opb/rep/R-REP-BT.2408-2017-MSW-E.docx), not checked in edition 9. [CSS Color HDR draft](https://www.w3.org/TR/2026/WD-css-color-hdr-1-20261026/) anchors SDR at the same value.
- [Media Queries Level 5](https://www.w3.org/TR/mediaqueries-5/): `dynamic-range`, `prefers-reduced-motion` (Working Draft).
- [WCAG 2.5.8 Target Size](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html), [2.5.7 Dragging](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements.html), [WCAG2ICT](https://www.w3.org/TR/wcag2ict-22/).
- [WAI-ARIA Graphics Module](https://www.w3.org/TR/graphics-aria-1.0/): graphics-document, graphics-object, graphics-symbol.
- [UI Events composition](https://www.w3.org/TR/uievents/): compositionstart/update/end ordering.
- [HTML OffscreenCanvas](https://html.spec.whatwg.org/multipage/canvas.html): considered and rejected for guests (§7).
- [UAX #29](https://www.unicode.org/reports/tr29/) grapheme clusters, [UAX #9](https://www.unicode.org/reports/tr9/) bidi.

## 13. Proof obligations before any host claims this capability

D1–D25 pass in `ext-scene` fixtures and in each app's kittest. P1–P9 are recorded against the same revision's native baselines with machine, build and variance. 5.2 and 5.3 run in windowed FC with the craft-libs deltas pinned. 5.4 runs in EC only after its pin unification and draft isolation. Record app SHAs, craft-libs rev, package digest and action traces. Until then, Tier A host-component bindings with declared-point handles ([interaction.md §2.6](interaction.md)) remain the first shippable slice. Tier B starts with Normal-blend, SDR, egui-path scenes.
