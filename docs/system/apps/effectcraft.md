# EffectCraft

Design against `plugins-effectcraft` at `c365cc90aa69`. Nothing in this proposal is built yet.
Start with one floating-point glow that cannot disappear between the viewer and output.
The same package must then survive [FilmCraft](filmcraft.md) without an author change.

## 1. Snapshot

Paths use the following roots under `crates/`. A bare manifest or lockfile is at the repository root.

| Prefix | Directory | Role |
|---|---|---|
| P | project/src | project graph and property trees |
| E | engine/src | session, edits, commands, queues |
| R | render/src | evaluation and compositing |
| F | effects/src | effect specifications and implementations |
| G | gpu/src | accelerated composition and effect chains |
| U | ui-egui/src | desktop and browser editor |
| X | export/src | frames, mix and encoding |

EffectCraft is a layer compositor with nested compositions, expressions, animated masks and a render queue.
`apps/effectcraft/src/main.rs:382,576–600` creates the desktop host and starts discovery and recovery.
`crates/host/src/lib.rs:102,136` constructs interactive and headless sessions.
`apps/effectcraft-cli/src/main.rs:527,874` covers rendering and MCP.
`apps/effectcraft-web/src/app.rs:241,275` starts WebRunner.
Browser frames and long jobs use separate workers in `apps/effectcraft-web/src/frames.rs:91` and `apps/effectcraft-web/src/worker.rs:59`.

- craft-libs including Craft UI 0.1.0 is pinned to `842aedc3b7fd` (`Cargo.toml:135`, `Cargo.lock:1897`).
- egui 0.37.0 uses `b9770908e0f3` (`Cargo.toml:263`, `Cargo.lock:3161`). wgpu is 30.0.1 (`Cargo.toml:127`, `Cargo.lock:9117`).
- 706 distinct literal command IDs by the [source census](../research/app-seams.md#counting-commands).
  `E/cmd.rs:105,175–179` collects static specifications once. Live totals depend on generated and conditional entries.
- `P/lib.rs:60–74`, `P/item.rs:27–30` and `P/props.rs:60,192` give Project, item and layer IDs, Property and GroupKind.
  Compositions own ordered layers whose property groups carry effect strings. Nested source items form references across the tree.
- `.ecproj` is typed JSON with a flattened view. The pin defines schema 2 in `crates/ecproj-format/src/lib.rs:66`.
  `P/item.rs:372–400` checks schema on save and rereads in debug builds.
- `E/session/edit.rs:12,52–77,164` edits a project draft, synchronizes dependent state and records native undo.
  `E/history.rs:27` supports merging. Editor selection lives separately (`E/doc_state.rs:63`).
- `E/session/render.rs:10` enters `R/pipeline.rs:624–695`. The compositor selects acceleration, walks layers,
  runs masked sources through effects and blends styled content. Audio mixes separately (`R/audio.rs:50,293`).

### What the archive changes about this design

The [audit](../research/effectcraft-audit.md) compares `archive/pre-redesign-20261212` at `fd39adc29334` with its own base.
Its 4,357 adapter Rust lines and 494 policy rows omit 1,538 lines of document projection elsewhere.
The broader diff outside the adapter and examples covered 498 files, including unrelated work.
Count adapter, domain changes, testing and removals separately.
The 17 packages supplied 22 effects and ten panels. They give test cases, never executable compatibility requirements.

| Archived seam | Keep the behavior | Change the owner |
|---|---|---|
| `crates/plugin/src/effects.rs:349–371` | grid, comp and layer time, shutter, pixel aspect | kit prepares validated buffers from one host snapshot |
| `crates/plugin/src/effects.rs:578–622,984–1004` | deferred reads | renderer resolves declared reads before compute, with broker handles for files |
| `crates/plugin/src/panels.rs:153–193,900–939` | gestures and retained widgets | kit session schedules asynchronously, engine publishes drafts once |
| `crates/plugin/src/gate.rs:154–232` | inspect parameter-dependent authority | kit gate consumes typed operation metadata, no wildcard command table |
| `crates/plugin/src/stamp.rs:4–44` | resource invalidation | immutable content identities survive equal size and mtime |
| `crates/plugin/src/manage.rs:239–246` | detect obsolete state | user accepts a loss report before any migration |
| `plugins/ember/src/lib.rs:103–141` | seekable simulation | host checkpoints replace package-specific replay machinery |

## 2. Kinds hosted and slots

Use the [spine](../00-spine.md#appendix-a-kind-names-version-1), [kinds](../kinds.md) and [adapter](../adapter.md).
These are proposed slots in the generated offer. Anchors identify native behavior to mirror or the branch to extend.
The grade measures integration difficulty. S is a projection, M a mapping, L crosses subsystems and XL changes scheduling or fidelity.
An asset can install at L0. A dependent processor still needs L1, a macro needs its exposed commands, and a panel body extension needs L3.

| Kind | User slot | Anchor | Level | Grade and reason |
|---|---|---|---|---|
| `raster.effect` | layer or adjustment, Effects & Presets | F/lib.rs:679,741,950 | L1 | XL · reorder, halo, temporal and GPU routes |
| `raster.generator` | New Layer, procedural source | R/pipeline.rs:980 | L1 | L · dimensions and transparent extent |
| `raster.transition` | overlapping layers, incoming layer with outgoing source | R/fx_host.rs:170 | L1 | L · two clocks and explicit pairing |
| `raster.blend` | layer mode | R/layers.rs:708–736 | L1 | XL · destination reads and matte ordering |
| `color.transform` | working-space effect | R/color.rs:47–108 | L1 | L · precision and display separation |
| `vector.effect` | Contents, path operator | R/shapes.rs:182,272 | L1 | L · animated copies |
| `vector.generator` | Contents, new path | R/shapes.rs:190 | L1 | M · typed segments |
| `motion.modifier` | text animator or shape copies | R/text.rs:142,176 and R/shapes.rs:210 | L1 | L · selection units and ordering |
| `expr.function` | expression editor function list | crates/expr/src/lib.rs:48,81 | L1 | L · bounded nested evaluation |
| `audio.effect` | layer Audio stack | F/audio_fx.rs:192 and R/audio.rs:293 | L1 | XL · preroll, interpolation and tails |
| `text.checker` | text-layer review | E/cmd/layer.rs:225 | L2 | M · styled ranges |
| `text.completion` | text editing caret | E/cmd/layer.rs:225 | L2 | M · reject old caret |
| `doc.checker` | project or queue preflight | E/render_queue.rs:716 | L2 | M · reachable compositions |
| `geometry.snap` | composition viewer guides | U/panels/viewer/tools.rs:81 | L2 | M · projected distances |
| `asset.source` | Project import browser | E/cmd/file.rs:453 | L2 | M · paged local items |
| `data.connector` | template row source | E/cmd/essential.rs:828 | L2 | L · type-check substitutions |
| `io.importer` | Import as Footage or Composition | E/cmd/file.rs:665,711 | L2 | L · staged graph and media |
| `io.exporter` | Render Queue output module | X/lib.rs:317 | L2 | L · staged output sets |
| `io.codec` | source decoder or encoder | R/pipeline.rs:1373 and X/encode.rs:104 | L2 | XL · seek and streaming |
| `io.preview` | Project item thumbnail | E/session/render.rs:110 | L2 | M · bounded preview |
| `command` | menu, palette, context, shortcut | U/menus/bar.rs:33 and U/panels/dialogs.rs:846 | L2 | M · contextual targets |
| `ui.panel` | Window, floated or docked | U/dock.rs:17,61 and U/dock_ui.rs:341 | L2 | L · saved layout and focus |
| `ui.inspector` | entry inspector, Properties extension at L3 | U/panels/properties.rs:60 | L2 | M · projection identity |
| `ui.param` | custom effect row | U/panels/effect_controls/rows.rs:114 | L2 | M · native key buttons |
| `ui.page` | preferences or render settings | U/panels/settings.rs:1119 and U/panels/render_queue.rs:996 | L2 | M · scoped settings |
| `ui.status` | timeline footer | U/panels/timeline.rs:5237 | L2 | S · local status |
| `ui.overlay` | composition guides | U/panels/viewer_overlays.rs:190 | L2 | L · camera and clipping |
| `ui.decorations` | layer and key badges | U/panels/timeline.rs:2286 | L2 | S · batch marks for visible rows |
| `ui.lane` | timing row beneath layer | U/panels/timeline.rs:2099,2286 | L2 | L · virtualized time and keys |
| `tool.pointer` | tool strip and options | U/header.rs:62,228 | L2 | L · capture and gesture |
| `job` | tracker, solve, batch progress | E/session/edit.rs:67–77 | L2 | L · cancellation and revalidation |
| `hook.event` | selection, save and queue notifications | E/session/edit.rs:64 and E/render_queue.rs:122 | L2 | M · deliver after commit |
| `hook.timer` | periodic project checks | crates/script/src/tasks.rs:30–34 | L2 | M · background scope |
| `hook.check` | save, close or output review | E/cmd/file.rs:113 and E/render_queue.rs:716 | L2 | M · bounded decision |
| `element.object` | editable generated layer or rig | P/props.rs:192 | L3 | XL · owned content and bake |
| `element.field` | data-bound source text | E/cmd/layer.rs:225 | L3 | L · reversible text fallback |
| `element.chart` | data graphic layer | R/shapes.rs:259 | L3 | L · static drawing fallback |
| `asset.preset` | effect and animation presets | F/lib.rs:950 | L0 | M · key alignment |
| `asset.lut` | color effect lookup | R/color.rs:47 | L0 | M · declared domain |
| `asset.palette` | fill and stroke swatches | R/shapes.rs:131 | L0 | S · color values |
| `asset.gradient` | gradient fill | R/shapes.rs:569 | L0 | M · stops and alpha |
| `asset.pattern` | repeating fill source | R/pipeline.rs:980 | L0 | M · bounded tiles |
| `asset.template` | composition templates | E/cmd/essential.rs:828 | L0 | L · nested references |
| `asset.theme` | Appearance | U/theme.rs:49 | L0 | S · semantic colors |
| `asset.workspace` | Window workspace | U/dock.rs:61 | L0 | M · missing panels |
| `asset.keymap` | keyboard presets | U/menus/shortcuts.rs:185 | L0 | M · conflicts |
| `asset.shader` | effect, source or transition browser | G/effects.rs:13 | L0 | L · execution waits for qualified L1 |
| `asset.dictionary` | text review vocabulary | E/cmd/layer.rs:225 | L0 | S · scoped words |
| `asset.snippet` | expression insertion | E/cmd/prop.rs:1605 | L0 | S · insert as text |
| `asset.macro` | Actions menu | E/cmd.rs:175 | L0 | M · check every invocation |
| `asset.model` | tracking or matte model selector | E/session/edit.rs:67 | L0 | L · inference budget |
| `asset.locale` | language resources | U/panels/settings.rs:1119 | L0 | S · namespace strings |

Exclude `mesh.effect` and `material.node` until there is an editable mesh stack or material graph.
A mesh drawn by a generator does not require either.
Exclude `paint.brush` and `asset.brush` from this offer pending a shared dab surface on timed paint strokes.
Exclude `table.function`, `cite.source` and `element.widget` for lack of a spreadsheet, bibliography or interactive delivery surface.
`audio.instrument` and `note.effect` need a note stream. Layer audio supplies samples.

## 3. Document API

Use the [document API](../document-api.md). The common model projects containment once.
Return typed handles for reference edges so following a source never duplicates or recursively expands a composition.

| Node | Properties and references | Identity rule |
|---|---|---|
| Project, folder, footage | name, parent, dimensions, rate, interpretation, proxy status | ItemId and document generation, no source path |
| Composition | dimensions, aspect, duration, rate, work area, background, shutter | ItemId and instance path for evaluated reads |
| Layer | source, start, in/out, stretch, remap, flags, parent, matte, transform | LayerId independent of stack index |
| Group, effect, mask | enabled, mode, path, feather, order, placement | persistent full group UID |
| Property | value type, units, static value, keys, expression, limits | UID with stable parameter ID |
| Key | time, value, interpolation, speed, influence, spatial tangents | stable key handle through retime |
| Text and contents | runs, paragraph attributes, selectors, paths, copies | group identity plus revision-bound range |
| Camera and light | world transform, lens, cone, type, color, intensity | layer and sample time |
| Queue item | composition, range, module, status | handle to staged settings, no output filename |

Expose these family operations as typed edits. The names below describe behavior, with signatures owned by the kit.

- **motion** creates layers, duplicates subgraphs, sets parents with compensation, edits animation and samples bounds.
  Key operations accept an explicit clock. Convert composition to layer ticks once. Keep spatial and temporal interpolation separate.
  Return the actual inserted handles so a later operation can target a new controller in the same transaction.
- **timeline** reads layer spans and markers, trims, slips and precomposes. Offer no track ripple semantics.
- **image** binds effect inputs, masks, mattes and named outputs. Change order using adjacent placement handles.
- **vector** inserts cubic paths, splits segments with tangent preservation and edits shape groups.
- **text** replaces ranges at valid boundaries, preserves untouched styles and creates per-word layers.
- **scene** reads projected cameras and lights and creates solved cameras and nulls. Keep arbitrary mesh mutation out.
- **audio** exposes bounded layer and mix windows and keyable levels. Separate metadata reads from sample grants.

Duplicate a nested composition in topological order. Allocate all destination IDs first.
Copy a shared child once, rewrite edges inside the copy, preserve external references by explicit choice.
Never rewire the source graph temporarily as the archived Organiser did.
Reject a cycle, locked destination or unresolved internal edge before publishing.

### Command exposure

Scan the initialized registry on each target and diff against the 706-ID source list.
Require explicit classification for generated commands and aliases before publishing the offer.
A query returns a filtered snapshot under `document.read`. A draft edit requires `document.edit`.
Sampling another item also requires `media.read`. File-valued operations require picker handles and `files`.
A queued destination remains a binding to a broker resource. Starting output is a separate host action.
Deny management, preferences, raw automation, script evaluation, undo, arbitrary batch strings and unclassified operations.
Classify nested parameter values against the current draft. A property changed to a file slot cannot accept a path string.
Keep `Session::execute` (`E/session/dispatch.rs:10`) as an app caller. Generate typed wrappers around the admitted operations.

| Priority app command | Registration under E/cmd/ | Restriction or use |
|---|---|---|
| `comp.new` | comp.rs:292 | exact duration and frame rate |
| `layer.newText` | layer.rs:48 | staged styled text |
| `layer.newSolid` | layer.rs:56 | bounded solid source |
| `layer.newNull` | layer.rs:57 | controller creation |
| `layer.newShape` | layer.rs:59 | shape rig |
| `layer.newAdjustment` | layer.rs:67 | finishing stack |
| `layer.addItem` | layer.rs:78 | approved project item |
| `layer.replaceSource` | layer.rs:87 | prevent composition cycles |
| `layer.setTrackMatte` | layer.rs:137 | explicit peer |
| `layer.setParent` | layer.rs:145 | reject descendant |
| `layer.precompose` | layer.rs:188 | remap child references |
| `layer.addShapeItem` | layer.rs:216 | operator in explicit group |
| `layer.setText` | layer.rs:225 | preserve runs |
| `mask.new` | mask.rs:758 | layer-space paths |
| `mask.setVertex` | mask.rs:760 | validate segment revision |
| `effect.apply` | effect.rs:1305 | resolve exact active binding |
| `prop.set` | prop.rs:1584 | enforce type, range and lock |
| `prop.addKey` | prop.rs:1593 | explicit tick |
| `prop.setExpression` | prop.rs:1605 | host grammar and budget |
| `renderQueue.add` | render_queue.rs:1237 | staged item, no immediate output |

Capture project generation, revision, selection, clicked target, selected key identities and time together.
A session can propose multiple changes against that snapshot. Apply to one private draft.
Validate reply shapes and result references before `E/session/edit.rs:52` publishes.
Emit one change set, invalidate dependent trackers once, then notify listeners.
On conflict, grant loss or failure at operation two, leave editor state, revision, history, queue and events unchanged.
A later undo restores the original graph and key selection. Gesture coalescing never crosses a user edit.

## 4. Compute integration

Use [compute](../compute.md) for plan validation and [engine](../engine.md) for calls and budgets.
The host resolves one immutable binding snapshot for a render. Each output carries success or a reason tied to the exact placement.
Check authorization again before cache use, presentation, side effects and final publication.

### Ordered stack

1. Before collapse, cache lookup or pruning, walk reachable enabled placements and determine declared inputs.
   Preserve an enabled effect as a collapse barrier even if it is an identity or missing.
   A user bypass explicitly changes the stack. A disabled entry with an enabled placement is unavailable.
2. In `R/pipeline.rs:788–820,905–916`, replace the static tuple and `filter_map` with ordered, owned descriptors.
   Carry the original group index across audio groups and disabled rows.
   A missing descriptor creates a visible failure at that index.
3. Enter at `R/pipeline.rs:1469,1650–1674` after source masks and the conversion into effect space.
   Feed each plan its evaluated group and the previous result. Preserve independent effect coverage and mix once.
   Return to the existing style, matte, transform and composite stages in `R/layers.rs:67,121,607,708–736`.
4. Generate sources inside `source_with` before masking. Give the source its authored dimensions, aspect and duration.
   Empty input is intentional here. An unavailable generator needs a matching bake or a marked empty fallback.
5. Place a transition at an explicit layer pair and interval. Resolve both pre-transition inputs on one comp grid.
   Suppress the paired outgoing contribution only for that pair and interval. Preserve unrelated layers.
   Require adjacent eligible layers and compatible matte and blend relationships. Refuse double use or ambiguous intervening content.
6. Blend entries receive a flattened destination at the native blend operation and the transformed foreground with its coverage.
   Disable opaque-layer elimination when destination reads are declared. Weight opacity exactly once.
7. For adjustments use the current backdrop in `R/layers.rs:774–817`.
   Expand the requested backdrop before the adjustment mask crops it. Keep unrelated layers above out of the input.
   An adjustment cannot use the ordinary layer's temporal self-read. Reject until prior backdrop replay is offered.
8. For collapsed children carry the full instance path through `R/pipeline.rs:350–453`.
   Respect Essential Property overrides, parent transforms and shutter samples.
   Exercise visible content outside a child canvas with the parent effect active, missing and bypassed.
9. For 3D cards map layer pixels through `R/three_d.rs:30` and the sampled camera.
   Classic runs (`R/three_d/compose.rs:501`), advanced runs (`R/three_d/adv.rs:210,340`) and sky (:1167 in compose)
   must either apply the plan at their supported input or reject the placement.
   A flat image effect on a rendered precomposition is valid. Never treat an extrusion, glyph mesh or sky as a flat card by default.

### Time, channels and state

`P/layer.rs:715–725` maps comp ticks to layer ticks using (comp time − start) × 100 / effective stretch.
Use those exact conversion routines in both directions. At 200% two comp frames advance one layer frame at equal rates.
Source time additionally applies remapping, frame interpretation, field choice and blending.
Carry rational composition and footage rates, current Tick, layer span, duration, shutter angle, phase and sample index.
Use `R/frames.rs:9,82,136` for field parity, fractional positions and frame windows.
Do not snap to integer viewer frames on a fractional key, reverse, freeze or nested rate change.
Generate deterministic seeds from placement and requested sample identity. The existing 32-bit seed at `R/pipeline.rs:959` is inadequate for identity.

| Plan input | Native source | Admission and result |
|---|---|---|
| Same layer at another layer time | R/fx_host.rs:112 and R/pipeline.rs:1694 | stop immediately before this group, bound frame count and absolute interval |
| Other layer at comp time | R/fx_host.rs:70,170 | `media.read`, choose raw or through masks and effects, refuse recursive processed self |
| Mask or paths | R/fx_host.rs:89,187 and R/frames.rs:242 | distinguish raster mask from cubic control points, preserve inversion, feather and origin |
| Animated parameters | R/fx_host.rs:126–156 | sample only declared properties, return keys sorted in requested clock |
| Sound | R/fx_host.rs:100 | bound sample span, rate and channels, require `media.read` outside own input |
| Auxiliary planes | R/fx_host.rs:122 and crates/raster/src/channels3d.rs:33 | select named planes, aliases and manifests before EXR decode |
| Camera and lights | R/fx_host.rs:35–58 | extend current projection and first light to sampled transforms and all active lights |

Require `document.read` for external scene or path inspection. Host-supplied own inputs need no grant.
Resolve the plan against a bounded acyclic graph of placement, input stage, time and instance path.
Cap unique requests, aggregate pixels and depth as well as the current depth guard of eight (`R/fx_host.rs:61`).
A transparent sample outside an explicitly empty interval differs from a failed decode.
Resolve velocity units, direction and time base from the source mapping. Otherwise require graph optical flow or refuse.
Keep Z units and invalid-depth convention. Preserve Cryptomatte ID bits, rank pairs, coverage and manifest hashes.
Never color-convert IDs or smooth them like RGB. Sample categorical IDs discretely.
Expose named matte and depth results to explicitly bound consumers. A consumer cannot request a channel its plan omitted.

For feedback, simulate from the declared origin on the layer clock.
The existing `F/util.rs:662–760` SimCache illustrates seeking. The kit owns stream state and memory limits.
Checkpoint after complete steps only. Fold the prior checkpoint identity with each step's upstream pixels, parameters,
camera, auxiliary planes, seed and timing. Include placement, digest, state schema and quality.
Use `R/cache.rs:778` for prefix identity. If absent, replay within the preroll budget or report unavailable.
Seek to the nearest verified predecessor. Serialize dependent steps and parallelize independent streams.
An edit before the group at frame five invalidates the suffix. An edit after the group keeps its checkpoints.
Cold seek, reverse traversal and parallel output must agree with forward playback. A timeout never restarts from empty state.

### Pixels, color and bounds

- `crates/raster/src/lib.rs:3,27,34–52` stores premultiplied floats. The default unmanaged project is 8 bpc
  with working gamma 2.2 (`P/settings.rs:120–127,254–270`). Working encoding need not be linear.
- Follow `R/color.rs:47–108,293–300`. Distinguish Preserve RGB, source profile, working curve, linear blending and display.
  Offer the kit linear premultiplied RGBA32F. Decode the selected working curve around the pass when necessary.
  Transform unassociated RGB with defined zero-alpha handling and restore premultiplication.
  Keep primaries and reference white explicit. Reject uncharacterized input for color-critical plans.
- Restore host effect encoding and quantize at each native barrier (`R/pipeline.rs:892–902,961–965`).
  Round alpha first on 255 or 32,768 intervals, then constrain RGB to it. At 32 bpc preserve negatives and superwhite.
  Validate finite color before rounding. A graph fusion cannot move work past a rounding boundary.
- Separate logical layer bounds, signed allocation origin, actual sample dimensions, row stride, view crop and pixel aspect.
  The buffer offset locates layer zero. Translate point controls by scale and offset exactly once.
  At 200% placement a radius of ten layer units on footage reaches twenty composition pixels.
  A shape already evaluated in composition space keeps ten. Apply inverse projection for viewer tools.
- Walk requested output rectangles backwards. Expand each by its actual read halo and transform outward.
  Disable cropped footage rows (`R/pipeline.rs:1290,1406`) when the source support cannot be bounded.
  A fixed-output glow may read beyond the tile. An expanding glow also changes the allocation and downstream bounds.
- Respect cover and padding checks in `F/lib.rs:282–314,350–381,499–514` and `R/pipeline.rs:843–866`.
  Cover can decline above 16,384. The area ceiling is max(16,777,216, four times input area), side ceiling 30,000.
  A 1,024-square allocation can grow symmetrically by 1,536 each side under that area limit.
  Refuse a required 1,537 before allocation. Never advertise the old 4,096 request cap as guaranteed space.

### Execution routes

Use a graph for common operations, shader for custom resident passes and kernel for custom CPU tiles or simulation steps.
Native remains a contained desktop option after qualification and an explicit `native` grant.
Accelerated working textures are premultiplied `Rgba32Float` (`G/context.rs:114`). Keep integer-depth barriers in the device chain.
Graph CPU and GPU implementations share one validated plan. A shader needs real or software wgpu.
A backend decline before execution can replan to a qualified equivalent. A trap is a failed placement.
Preserve original input until the entire plan and its completion checks succeed.

| Route that can bypass ordinary processing | Required wiring and failure check |
|---|---|
| E/session/render.rs:10,110 and R/frames.rs:218 | pass snapshot through synchronous, item and convenience rendering, fail closed without one |
| U/frames.rs:2097,2146,2180–2260 | cover retained display texture, CPU composition with GPU effects, scoped readback and pure CPU retry |
| G/walk.rs:76,109,157,191 | qualify 3D, split and collapsed runs with the same snapshot as ordinary layers |
| G/walk.rs:222,300,365,400 | check resident effects, picture shortcut and precomp recursion before accepting accelerated content |
| G/walk.rs:446,481,522 | apply adjustment, blend and track matte once in the accelerated walk |
| G/lib.rs:393 and G/effects.rs:109,165–212 | record contiguous compatible operations, preserve resident buffers, download only at CPU boundaries |
| R/pipeline.rs:624–695 | carry binding through Auto timing probes and retries, discard failed device generation |
| R/pipeline.rs:1568–1625 | distinguish raw source viewer, blended layer, evaluated content and solo 3D |
| E/background/remote.rs:230,293,466 | mirror dependency identity with project deltas, reject stale worker frames |
| E/background/offload.rs:55 and apps/effectcraft-web/src/worker.rs:59 | resolve approved local bindings inside job context, never serialize grants into project JSON |
| apps/effectcraft-web/src/frames.rs:91 | attach per frame worker, reject unsupported worker modes before dispatch |
| E/cmd/frame_export.rs:45 and E/cmd/comp_more.rs:273 | Save Frame must request final quality even with a warm viewer |
| U/control.rs:849,1048 | distinguish screenshot of UI from requested composition PNG, validate the latter |
| E/render_queue.rs:122,716 and apps/effectcraft-cli/src/main.rs:527,1016 | same preflight for interactive, watched and headless output, independent of missing-footage waiver |
| E/render_queue.rs:116,407,429,945 | require a matching result identity before skipping existing frames, run post-render import, replacement or proxy only after success |
| X/lib.rs:233,241,317–325 | synchronous and asynchronous exports, movies, image sequences, GIF, WebM and audio |
| X/pipeline.rs:597,616,653,722,840–854 | parallel frames, timing probes and browser async rendering use one snapshot and ordered results |
| X/pipeline.rs:889–952 | direct YUV420 and H.264 must consume the plan or decline before rendering, then crop and resize once |
| X/encode.rs:104,336 | refuse incomplete frames or sound before mux and final file publication |
| E/cmd/timeline.rs:160, E/cmd/lottie.rs:9, E/cmd/blender.rs:60 | report unsupported live features, require explicit bake or cancel |
| E/cmd/aep.rs:27,104 and E/cmd/file.rs:485 | rekey imported groups, report unsupported placements before AEP output |
| E/cmd/watch_folder.rs:57,106 | revalidate every project in the polling session and report failure before writing success status |
| E/cmd/comp_more.rs:294 and E/cmd/edit.rs:359,412 | guard frame copy and remap property placements on paste, require `clipboard` for guest clipboard use |
| E/cmd/essential.rs:828 | reusable template includes exact dependencies and fallback, never authority |

Before the first output file validate all active dependencies and sink capabilities.
Stage the full output set including sidecars and sequences. Recheck every result and authorization before publication.
On cancellation, revoke, missing frame or encoder error, discard staged output and preserve prior destinations.
Do not certify a rendered frame merely because an image exists.

### Other processors

- In `R/shapes.rs:182–210,259–272` insert vector generators into the live path arena and run operators on the declared set.
  Preserve winding and per-copy transforms. Bound emitted segments before committing to the arena.
- Run motion modifiers at the existing selector evaluation in `R/text.rs:142–186` or the corresponding shape copy.
  Supply glyph cluster and character mapping, normalized selection, stable copy index and sampled motion.
  A ligature must not duplicate edits to the source text.
- Resolve `expr.function` within `crates/expr/src/lib.rs:48–59,81`. Use pure typed arguments and declare all dependencies.
  Account recursion and nested sampling against the host evaluator budget as well as the kit budget.
- Route audio groups separately in `R/audio.rs:85,141–145,293–328`.
  Convert interleaved stereo to planar f32, preserve sample-rate and sample offsets, map animation on the layer clock.
  Apply before layer gains. Align nested mixes, preroll, latency and tail with the requested output range.
  On web use the browser engine in a worker for picture calls and an AudioWorklet for live blocks.
  Pre-grow state off the audio thread. No host calls or allocation during a block.
  Exercise playback and scrub (`U/audio.rs:454,474`), sound-to-keys (`E/cmd/keys_more.rs:85`) and export (`X/encode.rs:336`).
  A missed deadline yields an indicated preview bypass. Offline rendering must complete or fail.

### Caches

| Existing key | Additional identity or check |
|---|---|
| R/cache.rs:764–807,888–1025 | digest, entry/version, placement, exact evaluated values, actual declared input identities and relevant times |
| R/layers.rs:414–421 | instance path, overrides, sampled camera and lights, nested and motion dependencies |
| R/pipeline.rs:576,695,759,1650,1705 | clipped region, prefix boundary, halo, full-frame versus partial validity |
| U/frames.rs:190–220,627–648 | RAM frame equality can ignore revision, so add binding and availability generation |
| R/disk_cache.rs:2047,2072–2153 | bump renderer version and fold transitive content into persistent frame keys |
| G/effects.rs:109,183 | shader digest, interface, formats, device and pipeline generation |

Include working transform, precision, quality, draft, scale, field, shutter, seeds, state and output channel wherever they affect output.
Cache immutable content separately from permission to show it. A hit still requires a current binding and resource grants.
Reject stale completions before storing. Keep diagnostic preview images out of reusable successful caches.

## 5. UI integration

Use [UI](../ui.md) for painting, trees, canvas, focus and recovery.
Mount Plugins from the host menu and Home (`U/menus/entries.rs:19`, `U/panels/home.rs:205`).
Build Effects & Presets, menu rows, context actions, shortcut lookup and palette from the same active descriptors.
Show package and version for duplicate display names. Keep missing placements selectable and explain why they cannot run.

- Generate controls at `U/panels/effect_controls/panel.rs:161,304`. Keep host bypass, reset, stopwatch and expression actions.
  Reuse the same property UID and stable parameter ID in compact Properties, the graph editor and Essential Properties.
  Enums store stable choices. Key only animatable types. Show unsupported saved values read-only.
- A processor's optional `overlay` runs in the session for its own controls. Independent guides use `ui.overlay`.
  A custom curve row emits a proposed value through the same validated edit as keyboard input.
  One drag has one draft. Escape, lost capture, project change or disable discards it.
  Resolve the property again on release. Compare exactly with `prop.set` for a numeric nudge.
- `U/panels/effect_controls/viewer.rs:326` and `U/panels/viewer/tools.rs:32,81` supply point and axis behavior.
  Convert logical UI points through viewport scale, pan, pixel aspect, crop, camera and layer inverse.
  Use the forward transform for drawing and a screen-space hit tolerance. Refuse singular inverses.
  Preserve press, release and cancel order when coalescing move events.
- `U/panels/timeline.rs:2099,2286,4583,5237` hosts virtual lanes, badges, key actions and local status.
  Send visible time range and target IDs together. A selection change with the same key count invalidates the view.
- At L2 add keyed dock and floating panels. At L3 extend Effect Controls after each group, Properties below selection,
  Timeline after a layer and Render Queue inside output settings. Start replacement with Info under `ui.replace`.
  Offer Effects & Presets and Effect Controls later, once search, missing rows and key navigation pass native parity tests.
  Keep dock chrome, native warning rows, recovery, consent, Plugins, save prompts and output confirmation host-owned.
  An inactive panel is a placeholder. A hidden idle panel schedules no guest calls.

## 6. Persistence

Follow [persistence](../persistence.md) and the [paired format trace](../../redesign/pair/formats.md).
Unknown JSON members can disappear on typed rewrite. Unknown enum tags can fail during deserialization.
The current reader checks schema after projection (`P/item.rs:398–400`).
The session's skipped template identities (`P/lib.rs:74`) cannot identify a saved placement.

1. Introduce schema 3 in craft-libs and check the header before constructing Project.
   Retain the historic effect-space conversion cutoff at 2. Keep built-in repair in `E/session/edit.rs:249,333–378` away from live records.
   Write schema 3 for projects containing placements. Older schema-2 apps must refuse the new version or unknown variant.
2. Store a distinct placement variant at the ordered `PropGroup` position in `P/props.rs:192`.
   Use the full UID. Put generator ownership on its source, blend on the layer and operator or modifier on its group.
   Store a transition's partner and interval once on the incoming group. Keep expression dependencies with the expression.
3. Keep native Property tracks as the only editable values, mapped by stable parameter ID.
   Keep package and entry IDs, kind version, saved-state version, package version and digest outside editable leaves.
   Store bounded opaque segments, typed links and fallback with this record.
   Preserve unknown segments exactly. Refuse unsafe remaps or unknown outer structures before writing.
4. Opening resolves data only. Missing, off or changed packages never cause installation, grant restoration or execution.
   A missing effect permits a labeled preview bypass. A generated layer uses a verified bake or marked absence.
   Block final output with unresolved required content. Preserve unrelated edits, removal and explicit host bypass.
5. Migrate a copy under the target grant by a pure conversion. Preview dropped keys and remaps.
   Commit once on acceptance. Undo restores the old bytes and pin. A late install cannot silently replace the digest.
6. Use one checked writer for `E/cmd/file.rs:107–143`, autosave in `E/settings/session_settings.rs:369`, collect in
   `E/cmd/file_more.rs:429`, Essential templates, background offload and queue snapshots.
   Reject XML duplicate names before insertion in `crates/interchange/src/xml_project.rs`.
   Validate encoding, bounded size, nested references and reread in release too. Preserve the previous destination on error.

## 7. Required changes

Size estimates count handwritten changed lines per item, including the indicated tests.
S <200, M 200–799, L 800–2,499, XL ≥2,500. These are planning estimates.
The kit owns package validation, binding, sessions, the gate, UI painting, compute, checkpoints, diagnostics and conformance.
Keep `crates/plugin-adapter` limited to offer registration and domain conversions.

### Changes to make once in craft-libs

1. **L · format, ecproj-format, doc.** Add bounded opaque records and schema 3 header inspection.
   Test unknown bytes through read/edit/write and rejection by the schema-2 reader.
2. **M · time, timeline and property bridge.** Supply exact clock, key and choice conversions plus persistent node identifiers.
   Test fractional rates, reversed keys and duplicate labels with distinct IDs.
3. **L · behavior, ui-panels, ui-contract, menu and keymap.** Own dynamic slot identity, placeholders, body restore and input origin.
   Test a missing floating panel, focus restoration and one activation after repeated layout.
4. **M · command metadata and automation.** Generate typed exposure flags and origin-preserving dispatch.
   Fail the fixture on a new unclassified command or synthesized approval.
5. **L · frame, gpu, audio and atomic.** Validate signed grids and typed views and stage output sets.
   Test invalid stride, stale device completion and cancellation after file two. No kit dependency.

### Changes in this app

1. **M · Cargo.toml, crates/plugin-adapter, crates/host, apps/effectcraft* and E/session.**
   Build a per-session offer and install an immutable generation in every renderer before opening projects.
   Compare desktop, CLI, private profile and web eligibility. A private profile must still exercise consent.
2. **M · U/menus, U/panels/home.rs, E/system and settings.**
   Mount the shared Plugins window, file installation, activity, safe mode and missing-entry lookup.
   Install a two-entry package. Enable the pure effect alone, deny the panel, restart offline and verify independence.
3. **L · F/lib.rs, F/migrate.rs, E/cmd/effect.rs and U/panels/effect_controls.**
   Replace borrowed process-lifetime specifications with owned descriptors pinned for a job.
   Apply two equal labels by distinct identity. Reload while rendering and prove old descriptors release after completion.
4. **L · P/lib.rs, P/props.rs, P/item.rs, E/session/edit.rs and E/cmd/prop.rs.**
   Add placement variants, typed parameter projection and checked copies. Preserve native keys and overrides.
   Change a locale, reorder choices, duplicate a nested comp and verify every target after undo and reopen.
5. **L · E/cmd/file*, E/settings/session_settings.rs, E/background, E/cmd/essential.rs and interchange.**
   Route normal, recovery, XML, worker and template writers through schema checks.
   Inject duplicate fields and a failed write. Verify original bytes, recovery pointer and unknown state.
6. **L · R/pipeline.rs, R/layers.rs, R/color.rs and F/lib.rs.**
   Execute the first graph on a masked 32-bpc layer and propagate errors through all callers.
   Compare the impulse below, an odd tiled crop, two depth barriers and an intentionally omitted tile.
7. **L · R/cache*, R/disk_cache.rs, U/frames.rs and E/background/remote.rs.**
   Invalidate complete, partial and prefix caches by actual reads and grant generation.
   Warm a nested frame, revoke, restart without purge and reject the old image and a late worker reply.
8. **XL · G/effects.rs, G/lib.rs, R/accel.rs, U/frames.rs and X/pipeline.rs.**
   Bridge resident chains, shader and software wgpu execution, display and YUV.
   Force each route and device loss. Compare the output before display and after delivery conversion.
9. **L · E/render_queue.rs, E/cmd/frame_export.rs, E/cmd/comp_more.rs, U/control.rs, X and CLI.**
   Add admission, staged outputs and final validation for every branch in §4.
   Revoke between frames on each writer. No destination, sidecar or stale success may appear.
10. **L · R/fx_host.rs, R/pipeline.rs, R/cache.rs and F/util.rs.**
    Map bounded temporal reads and checkpoint history. Prove reverse 200% playback, a feedback seek and prefix invalidation.
    Refuse a cycle and an over-budget preroll.
11. **XL · R/layers.rs, R/three_d, R/fx_host.rs, crates/raster/src/channels3d.rs and G.**
    Add scene, auxiliary and named-output access, adjustment support and projection.
    Compare a masked halo, two lights, velocity units and multipart Cryptomatte IDs on CPU and GPU with one upload per plane.
12. **L · P/layer.rs, R/pipeline.rs and R/layers.rs.**
    Wire paired transitions, generators and blend modes. Test outgoing suppression, a third layer and clipped backdrop.
13. **L · R/shapes.rs, R/text.rs, crates/expr and U/panels/timeline.rs.**
    Add vector operators, glyph modifiers and expression functions.
    Compare ligatures, a repeater and a nested expression cycle with independent expected bounds.
14. **XL · R/audio.rs, F/audio_fx.rs, U/audio.rs and X/encode.rs.**
    Connect inserts to scrub, playback and offline mix. Compare seeked and continuous impulses plus latency and tail.
15. **L · E/cmd.rs, E/session/dispatch.rs, E/session/edit.rs and E/doc_state.rs.**
    Generate command bindings and a single draft transaction for common model, families and app commands.
    Force a bad second parent edge and an indirect file property. Assert no history, event or file read.
16. **L · U/dock*, U/panels, U/header.rs, U/menus and U/panels/timeline.rs.**
    Register session surfaces, parameter widgets, lanes and body switches.
    Float, hide, replace and revoke with a captured pointer. Verify native recovery by keyboard.
17. **L · U/panels/viewer*, U/panels/effect_controls and E/background.**
    Wire tools, tracking jobs and evaluated geometry. Verify half-scale handles, stale selection and cancellation during solve.
18. **L · E/cmd/file.rs, E/render_queue.rs, X and crates/host.**
    Offer import, preview, data, codec and export providers plus event and check hooks.
    Test a failing decoder, refused export, save recovery and a cancelled folder watch with revoked handles.
19. **L · E/cmd/essential.rs, P, R and U/panels/properties.rs.**
    Add live objects, fields, charts and typed transfer. Test an imported text rig with an unavailable owner and valid baked fallback.
20. **XL · crates/plugin, F/plugin.rs, crates/helper-host, crates/host and desktop startup.**
    Delete ABI 1/2, WAT intake, Rust registration, leaked slots and legacy effect-helper discovery.
    Replace `crates/helper-host/src/lib.rs:137` registration with kit-contained execution for new entries only.
    Separate app-owned hardware media services from arbitrary helper discovery.
    Port temporal, crash, quarantine and retry tests. Old binaries and helper search paths must be inert.
21. **L · E/system/library.rs, E/cmd/effect.rs:35–193, E/menus.rs:1038, settings and automation/confine.rs.**
    Remove Plug-in Library, catalog fetch, folder install, startup scan and load commands together.
    Move offline listing, compatibility, approved previews, update, uninstall and missing lookup to the kit.
    Verify management cannot run through MCP, scripts, menu automation or a guest. No network dependency.
22. **XL · E/cmd/scripts.rs, E/scriptui.rs, crates/script, U/panels/scriptui_view.rs and apps/effectcraft*.**
    Remove installed JSX discovery, restored executable panels, lifecycle scripts and unattended extension callbacks.
    Replace with entries, hooks and host forms. Keep explicit user scripts separate from plugin authority and keep document expressions.
    Reopen a legacy profile. No startup code runs. Compare an explicit user action and a denied management call.

Retire displaced paths together with their proved replacements. No parallel loader, old executable migration or compatibility shell.
Run the [audit fixtures](../research/effectcraft-audit.md#seventeen-reference-packages) as new SDK behaviors, including
data-only, denied file inputs and a trapped native helper on a qualified platform.

## 8. Reference plugins

Use the [100 workflows](../../redesign/apps/effectcraft.tsv), [paired refusals](../../redesign/pair/ec.tsv) and
[earlier scorecard](../../AE-PLUGINS.md). These are independent implementations of the named workflows.
The Keylight comparison shares EC035's row. Product names do not imply binary support or identical algorithms.

Document columns name the highest needed level. A dash means no document API.
Grant shorthand is R = `document.read`, E = `document.edit`, M = `media.read`, F = `files`,
P = `document.propose`, T = `transfer`. Scope R to selection unless the operation crosses the graph.
Grants listed together are split across entries. Processors receive only host-resolved inputs.
“Session” and “job” denote control work without a pixel pass.

| ID and workflow | Kinds | Compute by part | Document | Grants | Earliest complete level or limit |
|---|---|---|---|---|---|
| EC001 Sapphire finishing pack | raster.effect, raster.transition, asset.preset | graph glow, shader distortion, graph two-input blend | — | none | L1 |
| EC002 Sapphire Effect builder | ui.panel, raster.effect | session editor, graph stack | common model | R E | L2 |
| EC004 Sapphire LensFlare designer | ui.panel, ui.overlay, raster.effect | session design, shader elements | motion | R E | L2 |
| EC006 Sapphire Glow | raster.effect | graph threshold, convolution and composite | — | none | L1 |
| EC008 Sapphire Feedback | raster.effect | graph mix, host history | — | none | L1 |
| EC014 Sapphire DissolveGlow | raster.transition | graph glow and progress blend | — | none | L1 |
| EC024 Mocha subject masking | tool.pointer, job, command | host inference, kernel contour fit, session keys | image | R M E | L2 |
| EC025 Continuum repair and particles | raster.effect, raster.generator, raster.transition | graph key, kernel simulation, shader sprites | — | none | L1 |
| EC026 Mocha Pro | ui.panel, tool.pointer, job, command | graph pyramid, kernel planar solve, session corner pins | motion, vector | R M E | L2 |
| EC028 Silhouette | ui.panel, tool.pointer, raster.effect | session node canvas, kernel strokes, graph key | image | R M E | L2 |
| EC029 SynthEyes | job, command | kernel feature solve, session camera creation | scene | R M E | L2 |
| EC030 CrumplePop | audio.effect | graph FFT, kernel suppression | — | none | L1 |
| EC031 Trapcode Particular and Trapcode Form | raster.generator, raster.effect | kernel particle state or model grid, graph audio and displacement, shader instancing | scene, audio | R M F | L1 |
| EC032 Red Giant Universe | raster.effect, raster.generator, raster.transition | shader stylization, graph transition | — | none | L1 |
| EC033 Magic Bullet Looks | ui.panel, color.transform | session look designer, graph grade | image | R M E | L2 |
| EC034 Supercomp | raster.effect | graph layer light wrap and edge mix | — | M | L1 |
| EC035 Primatte and Keylight-class keyers | raster.effect | host color pick, graph screen difference, kernel spill and matte | — | none | L1 |
| EC039 Redshift passes | io.importer, raster.effect | kernel EXR unpack, graph composite | image | F E | Partial · no external renderer |
| EC041 Element 3D | raster.generator, ui.panel, asset.model | kernel tessellation, shader instanced depth and AO | scene, vector | R E F | L2 |
| EC042 Optical Flares | ui.panel, ui.overlay, raster.effect | session designer, shader occlusion and lens | motion | R E M | L2 |
| EC043 Saber | raster.effect | kernel path distances, graph glow | vector, text | R | L1 |
| EC044 FX Console | ui.panel, command | session search, host snapshot | app commands | R E M F | L2 |
| EC047 Twixtor | raster.effect, tool.pointer | graph flow and warp, session guides | motion | R E | L2 |
| EC048 RSMB | raster.effect | graph motion estimation and integration | — | none | L1 |
| EC053 Plexus | raster.generator | kernel adjacency, shader facets | scene, vector | R F | L1 |
| EC054 Stardust | ui.panel, raster.generator | session graph design, kernel state, shader draws | scene | R E M | L2 |
| EC055 Deep Glow | raster.effect | graph multiscale blur and tone, shader dirt | — | none | L1 |
| EC058 Lenscare | raster.effect | graph depth sampling, shader aperture | — | none | L1 |
| EC059 Neat Video | ui.param, raster.effect | session profile region, kernel statistics, graph temporal denoise | common model | R E | L2 |
| EC063 ProEXR Cryptomatte | ui.overlay, raster.effect | session pick, kernel bit match, graph matte | common model | R E | L2 |
| EC064 Lockdown | tool.pointer, job, raster.effect | kernel tracking mesh, shader pinned warp | motion, vector | R E M | L2 |
| EC065 Newton | job, command | kernel rigid-body solve, session key bake | motion | R E | L2 |
| EC069 Duik | command, ui.panel, expr.function | session rig and controllers, kernel IK | app commands | R E | L2 |
| EC070 Rubberhose | vector.generator, command | kernel bend geometry, session controllers | motion, vector | R E | L2 |
| EC071 Overlord | command, asset.source | session typed transfer and mapping | text, vector | T E | L3 |
| EC075 Motion Studio | ui.panel, command | session align, anchor, nulls and keys | app commands | R E | L2 |
| EC083 Bodymovin | io.exporter | session translate supported paths and keys | motion, vector | R F | L2 |
| EC087 Templater | data.connector, job, command | session parse rows, host render per draft | app commands | R E F | L2 |
| EC095 PreFlight | doc.checker, hook.check | session dependency checks and proposed fixes | common model | R P | L2 |
| EC099 Animation Composer | asset.preset, ui.panel, command | host preview, session key placement | motion | R E | L2 |


### All 100 cases

Count each inventory ID once at the first level that supports its stated workflow, including any L0 data.
These are design estimates assuming all listed attachments pass. Partial means a useful subset.
Blocked means the defining action remains unavailable. Numbers are EC suffixes.

| Result | Count | Inventory numbers |
|---|---:|---|
| L1 | 39 | 1, 6–8, 11–23, 25, 30–32, 34–35, 43, 45–46, 48–53, 55–58, 60–61, 67 |
| L2 | 49 | 2–5, 9–10, 24, 26–29, 33, 36–38, 41–42, 44, 47, 54, 59, 63–66, 68–70, 72–75, 78–87, 91, 93–96, 99–100 |
| L3 | 1 | 71 |
| Partial | 10 | 39–40, 62, 76–77, 88–90, 92, 98 |
| Blocked | 1 | 97 |

Cumulative complete totals are 39, 88 and 89. Count EC031 once for the particle and grid comparison.
The older scorecard supplies Form (#2) and Keylight (#37) without expanding the denominator.
EC010 needs a session action to capture a hold level. EC036 needs a lens designer. Both count at L2.
EC035 uses the host's own color parameter picker. Sampling transparent black leaves the key unchanged.

- EC039, 040 and 062 can exchange scenes or passes and render a subset locally.
  Proprietary production renderers, live external scene bridges and unrestricted GPU APIs remain unavailable.
- EC076 and 077 get trusted command buttons and presets. Arbitrary installed scripts are excluded.
- EC088–090, 092 and 098 can prepare or submit local queue items.
  Service lifetimes, separate process orchestration, server control and headless startup belong to the host.
- EC097 requires a remote farm. The current gate refuses remote submission, credentials and external process control.

## 9. First five plugins to prove

1. **Float glow, EC006.** First exercise the [migration](../migration.md) blur fixture as the install smoke test.
   Install one local package and enable with no prompt.
   Expand the same proof into the migrated Lumen Glow package. Use the [paired reference](../../redesign/pair/README.md) with threshold 1 and a one-delivered-sample box radius.
   At strength 0.5 a transparent surround and center (10,0,0,1) yield center (10.5,0,0,1)
   and neighbor (0.5,0,0,0.5). Break one tile deliberately. Detect the fault in viewer, CLI, still and queue.
   Key strength, undo, save, reopen, disable and compare a warm cache with cold output.
   Hand the exact glow package bytes to FilmCraft before the feedback proof.
2. **Feedback trail, EC008.** Verify frame 15 sought cold, after sequential play and during parallel export.
   Change an upstream key at frame five. Prove prefix reuse and suffix rebuild even at negative stretch.
3. **Flare designer, EC004.** Pair shader and session entries with separate grants.
   Drag through a half-resolution nested view, cancel once, then commit one undo. Revoke while the panel floats.
4. **Planar pin, EC026.** Solve a known track from a bounded media window. Return cubic masks and corner keys.
   Delete the source before completion and prove zero writes. Repeat successfully, undo and reopen.
5. **Particle field, EC031.** Exercise checkpointed motion, two moving lights, occlusion and shader instancing.
   Compare cold seeks, reverse playback, a software device and a rejected out-of-budget render.

## 10. Risks and open questions

1. **Render gaps.** Instrument each route in §4 with a placement-specific output sentinel.
   A skipped invocation without a verified cache result fails that route.
2. **Precision.** Measure maximum channel error before and after each 8/16/32-bpc barrier and compare transformed exports.
   Require exact integer grid behavior and the compute contract's float tolerance.
3. **Temporal cost.** Record peak memory and p95 seek time over the same feedback and particle sequence at two scales.
   Set advertised preroll from the largest bounded pass.
4. **Accelerator parity.** Compare graph, software wgpu and device execution on a real HDR and Cryptomatte fixture.
   Require the GPU run to report actual dispatch and plane upload counts.
5. **Compatibility.** Round-trip every writer with missing entries and unknown segments, then open with the old reader.
   A successful lossy rewrite blocks schema rollout.
6. **Legacy retirement.** Compare the replacement capability matrix against the archive and current upstream separately.
   No admission until each displaced behavior has a passing proof or an explicit scope decision.
7. **Adapter growth.** Report handwritten adapter lines separately from domain, deletion and test changes.
   Move repeated projection, checkpoint or view code into the kit before FilmCraft duplicates it.

## Spine change requests

- Connect named plan outputs to persistent, typed matte consumers across placements, including raw ID planes.
  EC035 and EC063 need an unambiguous result beyond the main image.
- Specify indexed geometry, instance buffers and depth attachments for shader passes.
  EC031 and EC041 need these operations without access to the device.
