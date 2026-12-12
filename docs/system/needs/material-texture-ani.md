# Materials, surface painting and animation

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under [the spine](../00-spine.md)

## 1 Summary

- Nothing in the design is built. These are contract checks and proposed tests.
- Of 30 teardowns, 12 are Buildable, 12 Buildable with a named loss and 6 Blocked.
- MaterialCraft scores 3 / 5 / 2. TextureCraft scores 4 / 3 / 3. AniCraft scores 5 / 4 / 1.
- All 300 inventory rows have one primary disposition in §4. The sample includes built-ins and adjacent tools.
- A single square 8K colour plane at the kit boundary costs 1 GiB. Only bounded work fits.
- Graph instances, a pixel function and a nested plugin need three different evaluation rules.
- A mesh map is an input. Changing how rays hit the mesh is a different job.
- Particle collisions and painted-normal shading both need surface data missing at the point of execution.
- Editable keys survive tool removal. A player action still needs a target runtime after export.
- Prove local work first. Keep live connections unavailable and make any loss visible before publishing.

## 2 Inventory check

### What the market evidence supports

I compared [Designer](../../redesign/apps/materialcraft.tsv), [Painter](../../redesign/apps/texturecraft.tsv)
and [Animate](../../redesign/apps/anicraft.tsv) with their [material](../../redesign/apps/materialcraft.md),
[painting](../../redesign/apps/texturecraft.md) and [animation](../../redesign/apps/anicraft.md) studies.
The 40 difficult cases appear in [requirements](../research/requirements.md) Part 4. H12 and H23 concern
rigs and engine materials. Part 5 adds B04, B05, B10, B12–14 and B18 on transfer, composition, unattended work,
inert packs, missing dependencies, reusable analysis and browser viewing. I test both sets here.

| Evidence | What it changes |
|---|---|
| Designer marketplace sorted by best selling [S01] shows STW Edge Wear 2 with 32 ratings. Dete sells ten nodes [S02]. The five-node Flood Fill offer has two ratings [S03]. | Keep MC051. Test both high fan-in and exact per-cell work. A modest review count can still expose an architectural limit. |
| Painter best-selling results [S04] include stylized materials. Aren's pack has eight ratings and four reviews [S05]. The stitch listing shows one rating [S06]. | TC001–014 subdivide two tool suites. They underweight bought assets, procedural masks, custom shaders and simulated paint. |
| Animate users recommend EDAPT, Toonmonkey and other command packs [S07]. EDAPT describes its own reach [S08]. Adobe confirms maintenance and continued availability [S09]. | AC001–044 mostly sample one suite. Keep it as a demanding production workflow. Add independent tests for motion, mixed media and delivery. |

Search order, ratings, the publisher's description and a small recommendation thread cannot establish install share,
sales rank across stores or current use of each historical tool. The sample deliberately includes difficult outliers.
Source keys point to §9. A store claim describes the advertised workflow. Internal algorithms are design proposals.

### Changes to the sample

| Inventory | Add or split | Correct or retain as historical |
|---|---|---|
| MC | Separate reusable child graph, editable pixel function, Sampler single-photo material [S10–S13], tangent-provider bake [S14] and large graph stress [S15]. Separate the local library from the account service. | Flag MC034 as legacy model-graph input [S16]. This says nothing about availability of an old converter. Recheck MC066 before counting it as a current sale. Leave MDL and Iray out of current renderer tests after Designer 16.0 [S17]. |
| TC | Add a physical particle preset collection [S18–S19], Aren's pack, Painterly Filter [S20], a local preview connection [S21], a stamp pack [S22] and the online Assets dock [S23]. | TC097 needs a painted channel [S24]. TC019 automates existing bakers [S25]. TC048–049 are outside-app precedents [S26]. TC098 is a real host feature [S27], still unsuitable as a third-party recovery authority. |
| AC | Add built-in automatic dialogue mapping [S28], authoring-time library conflicts [S29], camera attachment and parallax [S30], atlas reconstruction in Unity [S31], video handoff [S32] and JavaScript event parity [S33]. | Mark AC066 discontinued [S34] and AC091 retired [S35]. Keep the problems. AC093 is a playback comparison. AC099 covers a different artifact from the atlas importer. |

A baker selector proves a user can choose operations. I found no proof it loads third-party tracing code. I found a
custom
tangent calculation in Designer, Painter bake automation and a separate projection editor [S14, S25, S26, S36].
I could not establish a general commercial market for arbitrary baker callbacks. Likewise the Animate camera,
lip-sync and exporter controls are well documented built-ins. Community extensions cluster around manipulating
the artwork, rigs and exposure ranges these features consume. S07, S08 and S37–S41 give examples.

### How to read the build sheets

Buildable covers the stated desktop creative workflow on the proposed offer, within its declared bounds. A named loss
leaves a useful result with one or more missing operations. Blocked means the defining outcome is unavailable.
Rewriting in Rust or reauthoring data is assumed. No vendor file reader, external editor or licensed algorithm
comes for free. "Missing" in a build sheet describes required Craft behavior. Source-side removal is unknown
unless explicitly documented. Public product facts come from the cited pages. Needs are engineering deductions.

| Key | Chapter and rule applied to every sheet |
|---|---|
| M, T, A | [MaterialCraft](../apps/materialcraft.md), [TextureCraft](../apps/texturecraft.md), [AniCraft](../apps/anicraft.md) §§2–6 for slots, operations, compute, UI and files respectively. An app's slot table wins over a general host list. |
| K, S, D | [Kinds](../kinds.md) §§1.5, 2 and 3.2 govern binding, contracts and extensions. [Spine](../00-spine.md) §13 gives adapter levels. D numbers are [lead decisions](../decisions.md). [SDK](../sdk.md) §3 and D51 supply the builder and declarations. |
| C, E | [Compute](../compute.md) §§2–10 and [engine](../engine.md) §§8, 10. Graph is host work, Shader is validated WGSL, Kernel is guest work on buffers. Session means ordinary Wasm logic outside a compute plan. Data needs no runtime. No sheet requires Native. |
| Doc | [Document API](../document-api.md) §§2–5 common nodes and transactions, §7 typed families, §8 app operations, §10 media, §§11–12 transfer and headless. “Bound” means no document calls. |
| U | [UI](../ui.md) §§2–6 for parameters, widgets, canvas, viewport and slots. Generated means the host supplies the inspector. Dialogs and export pages are host-framed. |
| P | [Permissions](../permissions.md) §§1–4, 6, 8–9, 13. R = `document.read`, W = `document.edit`, Mx = `media.read`, F = `files`, B = `background`. Limit each to the stated target. D47 shares session memory while checking each entry separately. D48 requires a worker able to block for web session calls. |
| Save | [Persistence](../persistence.md) §§2, 4, 6–11. Live means a versioned placement pinned to entry and package digest, typed params and links, opaque state and verified fallback. Opening runs nothing (D24). Missing live outputs need current final coverage or stop. |
| Sink | K §2.6, P §§6, 8, D21, D26. The host gets the destination. A bound exporter needs no F for its sink. Keep its settings and block that target if missing. Prior files stand. Stage before publication. A document undo never rolls files back. |

Local unless stated means the proposed port works offline. It makes no claim about vendor activation or host
subscriptions. Existing store files are evidence only. Tests below use independently authored fixtures.
Gap references such as G-01 abbreviate G-MTA-01 in §6.

## 3 Teardowns

### M1 · Dete Node Pack · MC049

#### Anatomy

Import ten published SBSAR nodes and open the included SBS example. Extract an atlas cell, blend two inputs and wire
the separate intersection mask into roughness. Another node mixes up to eight textures. Other controls tune cracks,
cables and surface detail. The author lists personal, business and studio or educational licences and restricts
redistribution [S02].

#### Needs

One operation has consumers with different roles. A grey mask must survive a colour transform. A disconnected input
differs from black. Preserve wires and instance settings independently of catalogue order.

#### Build sheet

M §§2–5, K §§2.3, 2.13, U §§2, 6. Ship ten L1 `material.node` entries in Add Node and an independent L0
`asset.template` example. Use Graph for blending and cropping, Kernel for seeded detail. Bound, no grants. Multiple
material outputs are core. No raster `outputs@1` requirement.

Save live nodes with port IDs and generated parameters. A missing operator leaves a typed shell. A valid saved mask
can satisfy its own consumers even if the colour port lacks a final image. Split an eight-input mix into passes before
adding another sampler (C §§3, 5).

#### Verdict

**Buildable.** The operations fit a local rewrite. A template alone cannot introduce new operations. Test the second
output without demanding the first.

### M2 · Flood Fill Node Package · MC057, MC084

#### Anatomy

Load five editable or published operators. Feed separated shapes into a flood stage. Choose binary output, bounded
brightness, weighted hue ranges, snapped gradients or aligned textures. The seller supplies both SBS and SBSAR and
supports up to four custom colour ranges [S03, S42].

#### Needs

A single-pixel bridge can join cells across four tiles. A wrapped cell needs one identity and a consistent axis. A
border edit can invalidate an entire cell. Tile-local component numbers give unstable colours.

#### Build sheet

M §4, K §2.3, C §§4, 8. L1 `material.node` in the palette with generated controls. Bound, no grants. Graph components
merges borders, reserves zero and selects minimum global index plus one. Use host labels for Graph mapping. Custom
Kernel alignment needs exact Label input plus bounds.

Save live outputs and dependencies. Unresolved labels stay missing (Save §4). Try a diagonal touching the wrap corner
under both connectivities. Compare all IDs after reversing tile order. A colour preview cannot certify integer
identity.

#### Verdict

**Buildable with a named loss.** A fused mask works. Reusable exact label outputs and global 8K alignment lack a
complete wire and bounded reduction path (G-02, G-10).

### M3 · Reusable graph instances · added case

#### Anatomy

Extract a repeated chain, declare ports and insert instances in two graphs. Override a parameter locally, then edit
the common graph. An instance can reference another package. A missing, damaged or incompatible dependency produces a
load diagnostic [S10, S11].

#### Needs

Separate definition identity from invocation path, inherited resolution, wrap axes, seed and precision. Sharing a
child definition must preserve independent overrides. Function graphs do not inherit image sizing the same way.

#### Build sheet

M §§2–4, Doc §§5, 7.8, 8. L0 `asset.template` copies a native closure. An L2 `command` on graph selection with R/W on
the graph stages extraction, rewiring and instance insertion. Show exposed inputs in Properties. Native Graph
evaluation suffices.

For a child plugin inside a plan require `material.node` with `nest@1` (K §3.2, depth four). That cap concerns nested
entries. The editable graph follows M §4 cycle checks. Save stable IDs, bindings and resource digests. Missing
children block dependent ports. Reject a cycle via another package.

#### Verdict

**Buildable.** Native reusable definitions fit. Check redistribution before copying any dependency into a pack.

### M4 · Pixel Processor and function construction · MC027

#### Anatomy

Open the inner function, choose grey or colour output, derive normalized position and sample a selected input there.
Each output pixel evaluates independently. The result can also be procedural. Adobe demonstrates generating the
function in automation [S12, S43, S44].

#### Needs

A parameter expression returns a value. A pixel function can compute a different address in each lane. User editing
changes its operations after installation. Dynamic offsets require proven support or admission of a whole source.

#### Build sheet

M §§3–5, K §§2.3–2.4, Doc §§7.8, 8. Create an L2 `command` with graph R/W and optional docked `ui.panel`. Submit a
typed function DAG. L1 `expr.function` handles explicit values. A fixed `material.node` can apply a packaged Shader or
tiled Kernel with bounded offsets. Both are bound, no grants.

Save the native DAG and links. Pin custom calls. Preserve expressions and report missing functions. Compare a
half-texel offset at odd width with the equivalent crop. Reject undeclared reads even if the requested texel happens
to be resident (C §§3, 5).

#### Verdict

**Buildable with a named loss.** Generated native functions fit. Portable editable sampling programs inside custom
nodes and arbitrary 8K gathers are uncontracted (G-09, G-10).

### M5 · Substance 3D Assets · MC046 and a Painter addition

#### Anatomy

Search materials, filter by type and download from the signed-in service. Painter has a dock next to local assets and
a download queue, absent on Steam. The catalogue lists materials, atlases, models and generators and advertises
subscriber access [S23, S45]. I verified the Painter dock only.

#### Needs

Preserve item ID, revision, digest and applicable licence separately from account state. Fetch thumbnails
independently. A cancelled download cannot become a document asset.

#### Build sheet

M/T §§2, 5, K §2.6. L2 `asset.source` supplies paged rows, thumbnails and typed drops in Library or Assets. Data and
session only. Bound local content needs no grant. F for a picked collection. The host imports on drop. Keep native
copies and dependencies when the shelf disappears (Save §§4, 11).

The service needs host-owned accounts and `network`. P §9 refuses it now. Even the later broker defaults to 2 MiB
decoded replies. A large material needs a verified content path. Never pass an account token to a node.

#### Verdict

**Blocked.** Local browsing survives. The subscribed catalogue and authenticated delivery cannot operate (G-06).

### M6 · Sampler Image to Material · added adjacent tool

#### Anatomy

Load a photo, choose learned or procedural conversion and inspect channels. The learned route estimates normals,
height and roughness and removes lighting from colour. The procedural route also offers metallic and occlusion. Lower
working resolution reduces iteration cost. Export can send to Designer or Painter [S13, S46].

#### Needs

Distinguish colour from inferred data. Maintain scale and orientation. A tile without context can mistake shadow for
relief. Preserve the source and algorithm settings separately from the derived maps.

#### Build sheet

M §§2–4, K §§2.3, 2.6, 2.10. L2 `io.importer` takes a picked image through the host. A bound L1 `material.node` with
generated controls produces channels using Graph and Kernel, no grants. An analysis `job` needs R/Mx for the image and
W for inserted maps. Keep baked resources if the job vanishes.

Learned mode needs `inference@1` on the job and a licensed `asset.model`. C §9 restricts weights, operators, tensors
and tiling. M §2 offers a mesh chooser. That does not establish a weights slot. Use the sink for large deliveries (P
§2).

#### Verdict

**Buildable with a named loss.** Procedural reconstruction fits. No assured learned mode or direct third-party send
(G-05, G-01).

### M7 · Custom tangent-space normal baker · MC090 plus a missing variation

#### Anatomy

Select mesh subsets and bakers. Configure output names and target maps. Designer can select a custom tangent
calculation in project preferences. The automation tool can select it too. Painter uses supplied tangents or
recomputes with its supported convention [S14, S36]. This customizes a baker stage.

#### Needs

Read low and high meshes, corner UVs, normals, tangent sign, cage, transforms and distances. Rasterize covered texels,
cast bounded rays and project hits into the target basis. Keep misses separate. A basis change invalidates a normal
map even when positions are identical.

#### Build sheet

M §§3–5, Doc §7.9, C §§4, 8–9, K §§2.3, 2.10. L2 `job` in Bake with R on scene, F for additional meshes or output, W
for attaching results. Graph ray queries and host acceleration, Kernel basis math via a bound L1 `mesh.effect` where
offered. Use a `ui.panel` for settings.

Keep baked maps, source hashes, basis ID and miss mask. Missing job prevents recomputation. Flip one UV island,
reorder triangles and vary cage distance past a known hit. Check orientation and distinguish a valid zero from a miss.

#### Verdict

**Buildable with a named loss.** A standalone map job is feasible. Replacing basis computation inside the stock bake
and guaranteeing identical display basis lack a handoff (G-02, G-11).

### M8 · Substance 3D Automation Toolkit · MC026, MC029–032, MC035

#### Anatomy

Choose a package and dependencies, cook SBS into SBSAR, render bitmap variants and run mesh bakes. Adobe demonstrates
repeatable variations and programmatic function creation. Its learning page names the enterprise collection. Support
answers differ over time on which tools ship with Designer [S43, S47, S48].

#### Needs

Freeze inputs once. Bind variants by stable parameter IDs. Track tool revision, output settings and errors per item.
Retrying successful work must not overwrite a later edit. A render farm cannot answer a picker midway.

#### Build sheet

M §§3–4, Doc §§8, 12, K §§2.6, 2.10, 3.2. L2 `job` with `batch@1` for headless runs and the same queue from a docked
`ui.panel`. R/Mx on selected graphs and maps, F for approved files. Call offered cook jobs. Graph renders and a
separate `io.exporter` stages outputs.

Store item receipts, hashes and settings. Resume by checking grants and revision. Finished bitmaps survive removal. A
missing operator stops its variant. M §4 limits portable material v3 to representable graphs.

#### Verdict

**Buildable with a named loss.** Variants and local baking fit. Unattended reopening of arbitrary projects, foreign
runtime cooking and unbounded loose-file drops do not (G-01, G-03, G-14).

### M9 · MaterialX export for renderers · MC092

#### Anatomy

Open Export outputs for a graph and select a material definition. Enabled, connected outputs with compatible usages
participate. One may drive several properties. Deliver XML and texture dependencies for a renderer [S49]. Adobe
identifies MaterialX as the interchange direction after retiring MDL graphs [S17].

#### Needs

Preserve channel semantics, ranges, transfer function, relative asset names and normal orientation. Report unmapped
roles. A material assembled from output images need not reproduce the source graph in the destination.

#### Build sheet

M §§3–4, K §2.6, Doc §§7.3, 8. L2 `io.exporter` and `ui.page` in Export Outputs. R for the graph interface, Mx for
maps outside the projection. Use the sink. Graph converts and packs. Session logic constructs XML against a bundled
definition.

Freeze one revision for metadata and images. Preserve options as `asset.preset`. Stage a single archive for portable
delivery. If missing, block this profile. Open the unpacked result in an independent reader and compare scalar lanes
before display conversion.

#### Verdict

**Buildable.** Baked-output exchange fits. No assertion of arbitrary shader translation, custom Designer viewport
support or universal receiver support.

### M10 · Substance for Unreal and Designer Live Link · MC036, MC007

#### Anatomy

In the documented UE4 flow import SBSAR, name the material and instance, adjust parameters, outputs, seed and size,
then exchange .sbspr presets. The plugin creates textures and material wiring [S50]. UE5 has a separate listing [S51].
Xolotl links Designer to applications such as Blender, configures renderer outputs and requires online licence
verification [S52].

#### Needs

A receiving evaluator must resolve inputs, regenerate textures and rebind a material. A push link needs destination
identity, ordering, acknowledgements and reconnect handling. A preset records choices but cannot regenerate maps
alone.

#### Build sheet

M §§3–4, K §§2.6, 2.11, Doc §§8, 11. L2 `io.exporter` with an export `ui.page` delivers maps and metadata. R/Mx on
resolved outputs, Graph cook and session serialization. Optional `hook.event` with B when closed flags changes. No
unattended publication. Keep exported files and preset if disabled.

Runtime import belongs in the destination. A paired service would require `local-service` and licence traffic needs
`network`. P §§2, 9 prohibit both today. Neither Native nor `transfer` supplies a control channel.

#### Verdict

**Blocked.** Runtime regeneration and live scene updates need an outside component (G-01, G-06). Texture export is
covered by M9.

### T1 · Substance Painter Stamp Pack · added brush and alpha case

#### Anatomy

Choose among paw, fur, spot and filigree tips in the pack [S22]. Position the brush over the model and paint with the
active tool settings [S53]. The listing describes four paw and four leopard brushes among the set. This case exercises
static marks.

#### Needs

Preserve tip coverage independently of pigment. A black texel can be opaque. In 3D the host resolves viewpoint,
surface, pressure, orientation and projection. Test a faint edge on a transparent mask as well as a coloured layer.

#### Build sheet

T §§2, 4–6, K §2.13. L0 `asset.brush` for the brush shelf and `asset.pattern` only for separately reusable, repeatable
alphas. Bound data, no grants. Let the host handle size, pressure, compositing, chosen channels and path. No custom
Kernel or executable brush.

Retain native pixels and optional provenance. Missing assets disable future selection. Reopen the painted layer with
the pack absent and compare coverage before colour conversion. A tip placed over a UV hole cannot paint into the next
set.

#### Verdict

**Buildable.** Static tips fit. This verdict does not imply converting every vendor brush preset or dynamic stamp.

### T2 · Dynamic Stitch Brush Vol.5 · TC046

#### Anatomy

Install the SPPR brush or path variant. The seller lists brush support from Painter 7.3 and Path Tool support from
9.0, pattern parameters and metallic stitches, with standard and commercial tiers [S06]. Dynamic resources generally
support stamp index, time or seed and bounded cycling [S54].

#### Needs

Keep the same physical pitch across changes in tile resolution. Replaying a path requires its surface coordinates,
ordered misses, phase, seed, pressure and variation index. A short sample batch may legitimately emit zero dabs.

#### Build sheet

T §§3–5, D17, K §2.3. L1 `paint.brush` with built-in stroke stage and Kernel dab stage. Store pitch residual and
ordinal across batches. Host stamps channel values. Bound, no grants. L2 `tool.pointer` with `view3d@1` for editing
the path needs R/W on the target. Show pattern parameters in brush options.

Save editable path and exact dabs or committed pixels (T §6). Missing brush retains pixels. Mark a pixel-only resize.
Test 1, 7 and 64 samples per batch, including one empty emission and a seam between unequal tiles. Never substitute a
default stamp for a deliberate gap.

#### Verdict

**Buildable with a named loss.** A flat stitched stroke fits. Surface hit data, material dab values and the
distinction between silence and an omitted stage need a shared contract (G-04).

### T3 · Substance Care Package Vol.1 and physical brushes · added case

#### Anatomy

The 45-item collection mixes ordinary and particle brushes with materials [S18]. For the physical class, choose a
preset, paint onto the mesh and let collisions spawn the receiving effect. Painter stores emitter and receiver
together using PKFX behaviors. Physical projection also uses particles [S19, S55]. The seller does not specify
individual forces.

#### Needs

A gravity test needs deterministic emission, fixed time, velocity, age, surface collision, secondary spawning and
termination. A hit after leaving the original triangle has a new tangent frame and UV. Sampling the paint buffer
cannot find that triangle.

#### Build sheet

T §4, D17, K §§2.3, 3.2. L1 `paint.brush` with brush options and `asset.brush` tips. Use Kernel stroke smoothing
followed by bounded fixed-step dab integration. Bound, no grants. Require `canvas-read@1` only for wet pickup. It
grants private tiles. It supplies no geometric collision queries.

The host keeps ordered scratch, barriers and release. Undo once. Preserve committed pixels if removed. Hit a second
island across a gap, then exceed the particle limit. Accept an explicit End or Cancel. Compare IDs under rebatching.
No service calls during a brush pass (C §§8–9).

#### Verdict

**Blocked.** Particle scatter in a plane is feasible. A mesh-colliding emitter and receiver cannot be implemented from
the shared brush inputs (G-04).

### T4 · Smart Materials, Smart Masks and anchors · TC062–064

#### Anatomy

Make a layer group or mask effect stack and save a reusable preset. Drop the material on layers or the mask in
effects. Reference an earlier anchor to reuse a result in the same set. Painter stores SPSM and SPMSK assets. Applied
smart material contents lose the original preset association [S56–S58].

#### Needs

Copy a subtree with internal references, dependencies and channel meanings. Instantiate against destination mesh maps.
A mask of zero and missing curvature lead to different results. A copied anchor must not point back into the source
group.

#### Build sheet

T §§2–4, K §§2.13, 2.3. L0 `asset.preset` on the smart material or mask shelf for host features. Use `asset.snippet`
for explicit subtree insertion. Data, bound, no grants. Host assigns IDs. A separate L2 `command` to capture a
selected stack needs R and a host-supported save route.

Native Graph evaluates copied recipes. A live `material.node` with `mesh-maps@1` is needed only for a new procedural
operator. Retain copied groups after removal. Keep missing live map requirements unresolved. Test two inserts, then
move one anchor past its consumer and require rejection.

#### Verdict

**Buildable.** Applying local, self-contained recipes fits. A standing link to every earlier use is outside the
documented behavior.

### T5 · Aren 3 in 1 Generators Pack · added case

#### Anatomy

Insert the published SBSAR. Combine dirt and scratches, choose a gradient based on UV or position, or mix up to ten
maps. Adjust masks, blend modes, transforms and colour per input. The listing includes curvature masks and tri-planar
projection and offers several licence tiers [S05].

#### Needs

Resolve positions and normals with explicit space and coverage. Preserve linear scalar masks. Changing one map should
invalidate only consuming channels. A shader reading ten images and ten masks simultaneously exceeds the default eight
sampled views.

#### Build sheet

K §§2.3, 3.2, T §§3–5, C §§3–5. Three bound L1 `material.node` entries in procedural fills and masks, `mesh-maps@1`
for bake inputs. Generated controls. Graph chains ordered blends. Use Shader for projection in small passes with a
carried accumulator. No grants for wired inputs.

Save live nodes with per-output dependencies, tile IDs, bake provenance and transforms. Missing required position
stops that branch. Change only roughness and compare untouched mask hashes. Check seams on mirrored geometry and admit
a bounded working grid before dispatch.

#### Verdict

**Buildable.** This works on admitted grids with explicit map slots. Ten textures do not require ten simultaneous
shader bindings.

### T6 · Painterly Filter · added case

#### Anatomy

Drag the published StylizationFilter SBSAR onto a material. Adjust colour, normals, brushstroke direction and quantity
[S20]. These are live appearance controls. They do not require a history of pointer events.

#### Needs

Read the stack before this operation. Derive an orientation field, apply a bounded stylization pass and re-normalize
signed data. A colour-only invocation should not force normal readback. The proposed algorithm targets the advertised
controls. The seller's algorithm is undisclosed.

#### Build sheet

T §4, K §§2.2–3, C §§2–5. Use a bound L1 `material.node` in a procedural group, with colour and normal inputs and
corresponding outputs. Graph gradients through convolution, Kernel directional taps or a fixed Shader. Generated
inspector. No grants. A single-role `raster.effect` suffices only for the colour variant.

Keep placement settings, input anchors and last valid maps. If missing, block dependent flatten or final export
without coverage. Rotate the direction, crop on a tile edge and compare full evaluation. Check unit normals outside
uncovered pixels.

#### Verdict

**Buildable.** The two-channel result fits via the procedural group. Do not advertise a one-input colour filter as a
two-channel stack operation.

### T7 · AutoBaker Pro and editable projection · TC019, TC048–049

#### Anatomy

Pick a high and low mesh and maps or recursively scan folders. The tool recognizes several filename conventions,
queues pairs, bakes and exports beside the inputs [S25]. Painter has its own bake mode and cage painting [S59, S60].
Toolbag separately stores per-group offset and skew corrections with different effects on range and angle [S26].

#### Needs

Distinguish job orchestration from a custom tracer. Bind each pair to cage, basis, UV revision, tile exclusions,
distance and sample limits. Never carry old skew through an unreviewed UV change. Keep existing maps during
cancellation.

#### Build sheet

T §§3–5, K §§2.9–10, Doc §§7.9, 8. L2 `ui.panel` in Baking, `job` with `batch@1`, F list/read/create for approved
folders, R/W for current bake slots. Host bake operations use Graph rays. Use `tool.pointer` with `view3d@1` and R/W
for a separate correction editor. No guest GPU calls on a job.

Persist correction planes, provenance and batch receipts. Keep completed maps on removal. Test two possible highs, a
stale cage and cancellation after one item. P §6 defaults to depth zero, allows offered recursion to eight and caps
matching entries at 1,000.

#### Verdict

**Buildable with a named loss.** Current-project bakes fit. Automatic temporary project creation, arbitrary sibling
writes and editable correction adoption are incomplete (G-03, G-11, G-14).

### T8 · World Space Normal shader · TC097

#### Anatomy

Install the GLSL asset, choose it in Shader Settings and add a specific RGB16 user channel. Put a world or object
normal map in a bottom fill, then paint faceted normals. The vendor describes metal/rough lighting and alpha testing,
with height detail excluded on that path [S24, S61].

#### Needs

One interpolated geometric normal cannot represent two differently painted values at one vertex. The shader needs the
composite at the current UV, a declared space, transform, coverage, lighting, view and channel encoding. A diagnostic
colour view is a different result.

#### Build sheet

T §§2, 5, D23, K §2.13, C §§5–6. L0 `asset.shader` in viewport material, L1 Shader with `surface`. Bound, no grants,
generated parameters. The host owns the draw. C §5 gives world point and normal, UV, tint and instance. It specifies
inverse transpose but lacks a lit material channel binding.

Keep painted pixels. Retain selected shader identity, show a labelled stock view if missing and prevent misleading
final viewport captures. This recovery policy needs specifying. Compare two fills of opposite normals on unchanged
geometry under a moving light.

#### Verdict

**Blocked.** A normal diagnostic fits. The actual custom lit result lacks a channel and lighting contract plus
surface-specific persistence (G-07).

### T9 · Folder Exporter and engine presets · TC020, TC086–089

#### Anatomy

Select layer folders, queue isolated passes, choose sets and UDIMs, inspect predicted names and warnings, then export
flat or into subfolders. The plugin retains path and options [S62]. Painter supports custom component routing, embeds
used templates on save and lists Unreal packed and Unity metallic presets [S63–S65].

#### Needs

Freeze visibility per pass without toggling the visible stack. Keep scalar components linear. Test RGB occlusion,
roughness, metallic and a separate smoothness alpha. Dilate inside island ownership, then build correctly filtered
mips. Check case-folded names before writing.

#### Build sheet

T §§3–5, K §§2.6, 2.10, 2.13. L0 `asset.preset`, L2 `ui.panel` with R on selected folders, `job` with `batch@1` and
R/Mx on chosen sets, `io.exporter` plus export `ui.page`. Graph packs channels. Host or `io.codec` encodes. Use the
sink. F only for independent approved batch destinations.

Save template, naming options and receipts. Never replay a stored path as a grant. If missing, keep profiles and block
the exporter. Try 21 sets with five filenames each. A 105-file request exceeds P §6 before accounting for sidecars.

#### Verdict

**Buildable with a named loss.** A reviewed flat export or archive fits. Persistent destination reuse and automatic
nested publication exceed the broker contract (G-03).

### T10 · NVIDIA Painter Connector live sync · added historical case

#### Anatomy

Install both matching components, set a folder and listening port, send the mesh, then enable updates. Painting or
changing properties updates textures in USD Composer. Options include material rebuild and stage save. The manual
gives 8111 as the usual port and explicitly deprecates live sync [S21].

#### Needs

A real link has two effects. It publishes consistent USD and textures, then asks a receiver to adopt them. A receiver
disconnect after publication gives unknown delivery. Another edit must not allow an old acknowledgement to win.

#### Build sheet

T §§2–4, K §§2.6, 2.11. L2 `hook.event` on commits with B if the view closes, docked `ui.panel`, `io.exporter` for
manual snapshots. R/Mx on selected maps. Graph cooks, session packages. Keep last export receipt and disconnect on
removal. Require fresh approval for another write.

P §§2, 6, 9. A live receiver needs `local-service` and a paired endpoint. Folder permission cannot become a signalling
mechanism. One reviewed `transfer` carries a typed value between Craft apps only. A file-watching peer used elsewhere
[S66] does not expand this offer.

#### Verdict

**Blocked.** A stage snapshot is useful, but there is no permitted continuous transport or receiver control (G-01,
G-06).

### A1 · Smart Magnet Rigs, KineFlex and controllers · AC002, AC004, AC011, AC019–021

#### Anatomy

Build a joint hierarchy, create effectors and drag a limb. KineFlex uses rig metadata and temporary bones while
transforming the pose. Modifier gestures rotate or translate. Slider controls can group elements and key them together
[S37–S39]. This preserves ordinary timeline authoring. EDAPT offers free tools and separate premium downloads [S08,
S67].

#### Needs

Resolve a particular occurrence, exposure, transformation point, parent matrix, joint limits, grouped targets and
current pose. Do inverse or forward solving during the drag. Separate the saved controller from the symbol artwork it
drives.

#### Build sheet

A §§2–5, Doc §§5, 7.1–2, 8, K §§2.7–2.9, 2.12. L2 `ui.panel`, `command`, `tool.pointer` and `geometry.snap` in rig,
Tools and stage slots. R/W for the selected chain and affected keys. Session math and private pose drafts. L3
`element.object` for the controller itself, pure rendition and grips, no grants for own data.

Use the tool to commit coordinated keys, never the pure element render. Store typed target links outside opaque bags.
Keep native poses and measured controller fallback (A §6, Save §§4, 10–11). Duplicate the rig, move just the copy and
cancel. Require both hierarchies and history unchanged.

#### Verdict

**Buildable.** Author-time pose and owned controls fit. This does not imply an independently running solver mutating
other objects during playback.

### A2 · EDAPT Tween Manager · AC023

#### Anatomy

Open the extension panel, select spans with one symbol per layer and apply an ease thumbnail. Edit anchors, smooth or
cusp mode and handles. Save, name and reorder curves. Procedural staircase eases depend on exact span length [S40].

#### Needs

A continuous ease and a stepped exposure have different discontinuities. A normalized sample table may reproduce a
particular span while losing the handles required for later editing. Recheck length at application.

#### Build sheet

A §§3–5, Doc §§7.1–2, 8, K §§2.4, 2.7–8. L2 `ui.panel` with U §4 canvas, `command` with `preview@1`, R/W on selected
spans. Session curve editor. Optional bound L1 `expr.function` for explicit numerical sampling. Save sampled native
eases or exact stepped keys.

Keep named control points in private settings or `asset.preset`. Original keys survive removal (A §6). Change a
12-frame staircase to 13, resample from the source and compare every boundary. Reject invalid endpoints before
modifying any layer.

#### Verdict

**Buildable with a named loss.** Applying a curve fits. Exact reconstruction of an editable source curve from the
document after native timing edits is unspecified (G-13).

### A3 · Toonmonkey commands and EDAPT shortcuts · AC046–047, AC050–052

#### Anatomy

Install commands and invoke them on stage selections or timeline ranges. Toggle outlines or guides, convert a tween to
keys on twos, enter a nested symbol at its displayed frame and return. Toonmonkey documents different behavior for
Single Frame. EDAPT also distributes command shortcuts [S41, S68]. Both collections have community recommendations
[S07].

#### Needs

Capture focus, locks, selection, span ends, first frame, loop policy and occurrence path before changing editor
context. Sample the original span before writing any key. A command affecting several layers needs one undo unit.

#### Build sheet

A §§3–5, K §§2.7, 2.13, Doc §§5, 7.2, 9. L2 `command` entries in menu, palette and shortcuts. Optional `asset.keymap`
and `asset.macro` for approved typed steps. Session logic, R on selection and timeline, W on changed layers and spans.
No script interpreter.

Save ordinary holds, guide settings and editor state as appropriate. Missing commands leave edits intact. Preserve the
last pose on an odd-length span. Enter the second occurrence of a repeated child and verify Return restores its own
parent cycle.

#### Verdict

**Buildable.** Selected command behaviors fit as typed implementations. No execution of the original command files is
implied.

### A4 · Animate automatic lip-sync · replacement case for AC066

#### Anatomy

Prepare mouth poses as frames in a graphic symbol. In Properties map twelve viseme categories to those frames, pick
the audio layer and run Sync. Inspect generated keys and correct individual poses with Frame Picker [S28, S69].
SmartMouth itself is discontinued [S34].

#### Needs

Use heard PCM after trim and loops, the exact frame rate, exposure start, chosen symbol and mouth-frame mapping.
Replacing the symbol after analysis invalidates its pose IDs. Never integrate rounded samples per frame.

#### Build sheet

A §§3–5, Doc §§7.1–2, 7.7, 8, 10, K §§2.8, 2.10. L2 `job` with R/Mx for the chosen sound interval and W for the mouth
track. Use offered host lip-sync and analysis commands. Session smoothing, `ui.panel` mapping and `ui.lane` review. No
microphone, network or third-party weights needed on this route.

Save native graphic keys and mapping choices. A missing analysis tool leaves all poses. At 48 kHz and 24 fps a frame
spans 2,000 samples. Repeat at a fractional rate over a loop and compare frame-start differences. Reject a locked
second span without applying the first.

#### Verdict

**Buildable.** The built-in analysis route covers the workflow. Recognition quality is unmeasured. Supplying a
different learned voice model would also require G-05.

### A5 · Library symbol copy and conflict resolution · AC034 plus an added case

#### Anatomy

Choose a library item or stage instance and copy between documents. On a name collision replace the existing item or
keep both under different names. Search can use symbol or linkage names. Adobe also distinguishes shared assets [S29].
This case covers author-time copies.

#### Needs

Preserve registration, graphic versus movie clip, child timeline, bitmaps, sounds, masks, labels and loop modes. Two
branches referencing one nested symbol should still share a single new definition. A name conflict is not identity
equality.

#### Build sheet

A §§2–3, Doc §§5, 8, 10–11, D16. L0 `asset.template` for detached packs. L2 `asset.source` for Library browsing and
`command` with R/W on the destination library for duplication or conflict repair. Host-mediated copy or F for picked
assets. Session remaps nodes, no compute plan.

Preserve unknown placements and associated renditions. Keep native copies when the pack vanishes (Save §§4, 11).
Reject ambiguous opaque links. Test a diamond dependency, a cycle and a conflicting destination definition already
used by another scene.

#### Verdict

**Buildable.** Detached copies and typed symbol graphs fit. Runtime loading of a shared external library is outside
the authoring case.

### A6 · Animate camera and layer depth · added case

#### Anatomy

Pan, zoom, rotate or key the camera. Set near and far layer depths for different apparent motion. Attach foreground
artwork such as a display overlay to the camera. Adobe describes this built-in as replacing work done with third-party
extensions [S30, S70].

#### Needs

Capture camera transform, registration, layer depth, parent transforms and attachment policy. A layer fixed to screen
space must remain stationary during zoom. A parallax calculation on a 2D scene needs no depth buffer.

#### Build sheet

A §§3–5, Doc §§7.1, 7.9, K §§2.4, 2.8–9. L2 `tool.pointer` with stage guides in `ui.overlay` and R/W on named layer
motion tracks. Session computes transforms. Write ordinary pose keys. A bound `motion.modifier` supplies local deltas
only. No `scene@1` assumption.

Store keyed artwork. Disable the tool and compare exported positions. Move the parent after baking to expose the
difference between counter-motion keys and a real camera attachment. A §3 describes camera reads and transforms
without an explicit attachment edit.

#### Verdict

**Buildable with a named loss.** Baked parallax fits. Editable camera-relative parenting with independent depth
animation needs explicit operations and evaluation order (G-12).

### A7 · Generate Sprite Sheet · AC099

#### Anatomy

Select symbol frames and generate a sheet. Choose a layout, trim transparent edges and consolidate duplicates. Save
image and mapping data for a consumer [S31, S71]. The frame sequence must play correctly even when several indices
share one rectangle.

#### Needs

Read evaluated RGBA, timing, original dimensions, pivot, trim offset and blank frames. A transparent hold still
consumes time. Deduplicate only complete compatible pixels. Preserve positions independently of shared texture
storage.

#### Build sheet

A §§3–5, K §2.6, C §§2, 9. L2 `io.exporter` with export `ui.page`. Host renders a frozen range. R for symbol metadata
and Mx for extra frames if outside the supplied projection. Session packing and host image encoding. Use the sink.

Keep options in `asset.preset`. Deliver an image and manifest together in a single archive. Missing exporter blocks
regeneration. Reconstruct a sequence with an empty cel, equal pictures with different pivots and a rotated crop.
Compare stage composites and durations rather than atlas bytes.

#### Verdict

**Buildable.** A static sheet with a sidecar in a portable archive fits. Keep packing within admitted page and image
limits.

### A8 · Texture atlas and Unity importer · added bridge beside AC087

#### Anatomy

Choose one or several symbols, preview and export the atlas. Animate writes Animation.json, spritemap.json and
spritemap.png. A separate Unity importer and shader reconstruct motion, masks and colour effects [S31]. The atlas
holds reusable parts, unlike a collection of rendered frames.

#### Needs

Preserve child identity, local clocks, transforms, pivots, draw order, mask stacks, tint and texture coordinates. A
moving mask can reveal pixels outside the visible region at export time. A flattened sheet discards replaceable parts.

#### Build sheet

A §§3–4, K §2.6, D21. L2 `io.exporter` plus export `ui.page`. R/Mx for reachable symbols and bitmaps. Session emits
structure and host-rendered parts with Graph image conversion. Use one archived sink and a report for dropped effects.
No right to install engine code.

Keep the publish profile and previous files. Block that target on removal. Run a fixture with a shared child on
different clocks, an animated mask and a colour transform. Compare independent reconstruction at mask boundaries. Doc
§7 lacks an explicit evaluated per-part stream.

#### Verdict

**Buildable with a named loss.** Static atlas data and authored transforms fit. Guaranteed reconstruction of evaluated
parts and automatic Unity integration remain outside the contract (G-01, G-15).

### A9 · HTML5 Canvas, Actions and frame events · AC096–098

#### Anatomy

Select a frame or object, edit JavaScript in Actions, bind an interaction, preview and publish. Animate produces HTML
and JavaScript for browser execution using CreateJS [S33]. That browser runs after the authoring application closes.

#### Needs

Distinguish authored source, an installed editor extension, the Test Movie session and an independent player. Each
needs its own lifecycle. A click addressed to a nested instance cannot target its sibling after a seek. Publishing
executable content has consequences beyond writing bytes.

#### Build sheet

A §§3–4, K §§2.7, 2.11–2.13, D19. L2 `command` with R/W on exposures and `asset.snippet` for validated actions.
`hook.event` receives a player step, no document edit, B if unattended. Session returns bounded ordered go-to, play,
stop or variable changes. Discard the whole reply after a seek or budget violation.

L2 `io.exporter` with export `ui.page`, R/Mx for referenced assets. Keep source inert, retain player bindings and
block required missing behaviors. A §4 forbids embedding installed modules. `show@1` on `element.widget` does not
create an exported runtime. Test a looping jump, stale response and unavailable handler.

#### Verdict

**Blocked.** Full JavaScript authoring, preview and exported event parity are unavailable. A linear movie cannot
implement a click (G-08, G-15).

### A10 · Video export and Media Encoder · added case

#### Anatomy

Export timeline animation to video and use the companion encoder for other formats. Adobe documents the intermediate
QuickTime MOV workflow and HD output [S32]. Treat the authoring application and transcoder as separate programs.

#### Needs

Freeze the camera, nested clocks, movie range, audio trims, channel layout, alpha and rate. Deliver presentation order
even if the encoder reorders packets. Flush delayed frames and tails. Do not carry interactive player state into a
linear render.

#### Build sheet

A §§2, 4, K §2.6, C §9. L2 `io.exporter` with an export `ui.page`, R/Mx for selected timeline frames and mixed sound
outside the projection. Use offered host encoders, staged sink and session mux logic. A §2 lists bitmap and sound
`io.codec` slots only. No promised video codec registration.

Keep the profile and prior movie. Missing exporter blocks new delivery. A one-frame clip with a delayed final packet
and a fractional-rate range expose missing flush and drift. Confirm both streams use the same revision before
publishing.

#### Verdict

**Buildable with a named loss.** A host movie or sequence is useful. No companion application dispatch or explicit
synchronized audio and video exporter input is guaranteed (G-01, G-15).

## 4 The rest of the inventory

Ranges are inclusive within each prefix. Each suffix occurs once. Rows headed by a teardown inherit its
combined verdict. Other rows assess the stated workflow class, with G-MTA prefixes omitted from the last
column. With loss means Buildable with a named loss. Added cases have no invented inventory ID.

| Class or teardown | IDs | Kinds and extensions | Verdict | Gaps |
|---|---|---|---|---|
| **MC** | | | | |
| M1 | 049 | `material.node`, `asset.template` | Buildable | — |
| M2 | 057, 084 | `material.node` | With loss | 02,10 |
| M4 | 027 | `command`, `expr.function`, `material.node` | With loss | 09,10 |
| M5 | 046 | `asset.source` | Blocked | 06 |
| M7 | 090 | `job`, `mesh.effect` | With loss | 02,11 |
| M8 | 026, 029–032, 035 | `job`, `io.exporter`, `batch@1` | With loss | 01,03,14 |
| M10 | 007, 036 | `hook.event`, `io.exporter` | Blocked | 01,06 |
| M9 | 092 | `io.exporter` | Buildable | — |
| Layout, search, snippets, functions, trim masks | 001–005, 011, 022, 028 | `command`, `asset.snippet`, `ui.panel` | Buildable | — |
| Mesh and spline tools, paths, curve pen | 006, 008–010, 087–088 | `io.importer`, `material.node`, `vector.effect`, `mesh.effect`, `tool.pointer`, `view3d@1` | With loss | 02 |
| Mip recooks, flipbooks and containers | 012–013, 098–099 | `job`, `io.codec`, `io.exporter`, `batch@1` | Buildable | — |
| Local scan and community libraries | 014, 047 | `asset.source`, `command` | Buildable | — |
| Tracking, socket clients and outside runtimes | 015–017, 020, 024, 037–045 | `command`, `io.exporter`, `hook.event` | With loss | 01,06 |
| User-confirmed graph edits via host automation | 018 | `command` | Buildable | — |
| Main-thread code injection | 019 | No binding | Blocked | 16 |
| Batch forms, specialization, scripted variations | 021, 023, 033 | `ui.panel`, `job`, `command`, `batch@1` | With loss | 14 |
| Reusable native templates and patterns | 025, 050, 052, 055, 060, 064, 073 | `asset.template`, `asset.pattern` | Buildable | — |
| Legacy model graph geometry | 034 | `io.exporter`, `mesh.effect` | With loss | 02,16 |
| Renderer role conversion and validation | 048, 094 | `io.exporter`, `doc.checker` | Buildable | — |
| Bounded wear, tiling, pattern, blur, SDF and scatter operators | 051, 053–054, 056, 059, 061–063, 067–072, 082–083, 085–086, 089 | `material.node`, `raster.effect`, `expr.function`, `gpu-compute@1` where required | Buildable | — |
| Per-component cleanup and gradients | 058, 065–066 | `material.node` | With loss | 02,10 |
| Mesh-dependent dirt | 074 | `material.node`, `mesh-maps@1` | Buildable | — |
| Tool entry, scripting, debugger and project defaults | 075, 078–080 | `command`, `asset.preset`, `ui.panel` | With loss | 16 |
| Installation and packaging authority | 076–077 | No binding | Blocked | 16 |
| Reusable cooked graph for a foreign player | 081 | `io.exporter` | With loss | 01 |
| Scenes, artboards, graph and layered interchange | 091, 093, 095–096, 100 | `io.importer`, `io.exporter`, `material.node` | With loss | 15,16 |
| GPU image network, bounded 2D surfaces only | 097 | `material.node`, `gpu-compute@1` | Buildable | — |
| **TC** | | | | |
| T2 | 046 | `paint.brush`, `tool.pointer`, `view3d@1` | With loss | 04 |
| T4 | 062–064 | `asset.preset`, `asset.snippet` | Buildable | — |
| T7 | 019, 048–049 | `job`, `batch@1`, `tool.pointer`, `view3d@1` | With loss | 03,11,14 |
| T8 | 097 | `asset.shader` | Blocked | 07 |
| T9 isolated folder output | 020 | `job`, `batch@1`, `io.exporter` | With loss | 03 |
| T9 host engine profiles, selected sink | 086–089 | `asset.preset`, `io.exporter` | Buildable | — |
| Layer, ID, collection, resource, macro and channel actions | 001–005, 008, 010, 027, 031–032, 041, 059–061, 065, 093–094, 096 | `command`, `ui.panel`, `asset.macro`, `asset.keymap` | Buildable | — |
| Local pairing and host map bakes | 006–007, 047, 079–085 | `job`, `batch@1` | Buildable | — |
| Batch replacement in separate projects | 009 | `job`, `batch@1` | With loss | 14 |
| Export profiles, previews, layered files and containers | 011–014, 022–024, 026, 090–091 | `ui.panel`, `io.exporter`, `io.codec`, `batch@1` | Buildable | — |
| Photoshop and mod folder delivery | 021, 025 | `io.exporter`, `io.codec` | With loss | 01,03 |
| Local maps, project inputs and tile discovery | 015–018, 034, 052–053, 056–058 | `io.importer`, `command`, `material.node` | Buildable | — |
| Backup rotation | 028 | `hook.event`, `job` | With loss | 16 |
| Turntable from rendered viewport | 029 | `job`, `io.exporter` | With loss | 07,15 |
| Picker, buffer, projection, polygon and scale tools | 030, 050, 068–070, 074–075 | `tool.pointer`, `view3d@1`, `ui.overlay`, `command` | Buildable | — |
| Studio, renderer, sculpt and editor bridges | 033, 035–040, 054–055, 092, 100 | `io.exporter`, `io.importer`, `hook.event` | With loss | 01,06 |
| Normal synthesis, directional signals and mask generation | 042–043, 051, 066–067 | `material.node`, `mesh-maps@1` where required | Buildable | — |
| Channel stamps | 044–045 | `asset.brush` | Buildable | — |
| Dynamic paths, symmetry and multichannel paint | 071, 076–078 | `paint.brush`, `tool.pointer` | With loss | 04 |
| Clone and wet feedback | 072–073 | `paint.brush`, `canvas-read@1` | With loss | 04 |
| Radial shortcuts without a global popup | 095 | `ui.panel`, `command` | With loss | 16 |
| Own project recovery | 098 | No binding | Blocked | 16 |
| Reviewable UV replacement | 099 | `mesh.effect`, `command` | With loss | 02 |
| **AC** | | | | |
| A1 | 002, 004, 011, 019–021 | `command`, `tool.pointer`, `element.object` | Buildable | — |
| A2 | 023 | `ui.panel`, `command`, `preview@1` | With loss | 13 |
| A3 | 046–047, 050–052 | `command`, `asset.keymap` | Buildable | — |
| A4 replacement workflow | 066 | `job`, `ui.lane` | Buildable | — |
| A5 | 034 | `asset.template`, `command` | Buildable | — |
| A7 | 099 | `io.exporter` | Buildable | — |
| A9 typed authoring subset | 096–097 | `command`, `asset.snippet` | With loss | 08 |
| A9 interactive publication | 098 | `hook.event`, `io.exporter` | Blocked | 08,15 |
| Rig setup, cleanup, keying, snapping and starter rig | 001, 003, 005–010, 012–016, 035–036, 044 | `command`, `geometry.snap`, `tool.pointer`, `asset.template` | Buildable | — |
| Pick, swap, enter, scrub and sync instances | 017–018, 022, 037, 049, 053, 063–064, 069, 073, 080, 084–086, 088, 094 | `ui.panel`, `ui.lane`, `command`, `tool.pointer` | Buildable | — |
| Exposure, library, layer, guide and naming edits | 024–026, 029–030, 033, 038–040, 048, 054–055, 057–061, 065, 067–068, 070–072, 083 | `command`, `io.importer` | Buildable | — |
| Paths, appearance, motion tracks, trace and text edits | 027–028, 056, 074, 076–077, 079, 082, 095 | `command`, `tool.pointer`, `vector.effect`, `raster.effect` | Buildable | — |
| Symbol batch swap and native effect keys | 031–032 | `command` | Buildable | — |
| Command menu and own preferences only | 041–043 | `ui.panel`, `command`, `ui.page` | Buildable | — |
| Timing chart and custom tween reuse | 045, 075, 081 | `expr.function`, `ui.panel`, `command` | With loss | 13 |
| Test range player control | 062 | `hook.event`, `command` | With loss | 08 |
| Rendered preview and vector sequence | 078, 100 | `io.exporter`, `batch@1` | Buildable | — |
| Game tracks, attachments and skeletal interchange | 087, 092 | `io.exporter`, `ui.panel` | With loss | 01,15 |
| Web animation and legacy conversion | 089–091 | `io.exporter`, `doc.checker` | With loss | 08,15 |
| Full SWF execution | 093 | `io.preview` cannot execute a movie | Blocked | 08,16 |

## 5 Capability matrix

Each row describes an observable requirement. A referenced gap limits the specific operation even when another
part of the same product works. The quantitative probes below are derived test inputs, not vendor benchmarks.

| Need | Cases | Provision or gap |
|---|---|---|
| Inspect without executing installed code | All | D1, D40, S §§3–4, K §1.5 |
| Bind independently, including extension and minimum resource checks | All | D27, D31, P §§3–4 |
| Inert packs, host-applied copies, retained embedded content | M1, M3, T1, T4, A5 | K §2.13, Save §§4, 9, 11 |
| Dependency ownership and licence-aware redistribution | M1, M3, M5, M6 | M §7 indexes metadata. G-06 for managed acquisitions. Author authorization still required. |
| Paged search and typed drops | M5, A5 | K §2.6, U §§3, 6 |
| Account-backed catalogue, entitlement and binary download | M5, M10 | P §9, G-06 |
| Large picked originals and immutable decode | M6–8, T7, A5 | P §6, C §9. 512 MiB per picked file and 1 GiB per action by default |
| Stable port ID, order, roles and optional input absence | M1–4, T4–6 | D22, K §2.3, M §§3–4 |
| Grey, Colour, signed vector arity and typed Value | M1, M4, T5–6 | K §2.3, SDK §5.5 mismatch G-02 |
| Exact label readback and nearest sampling | M2, M7, T7 | C §§2, 4, E §8.1 gap G-02 |
| Spline editing and mesh attributes by domain | M7, T7, MC008–009 | D22, C §8, G-02 |
| Output-specific dependencies, independent completion | M1–4, T5–6 | M §4, T §4, K §2.3. G-02 for branch parameters |
| Parent overrides, precision barriers and independent wrap axes | M1–4, M8 | C §§2, 8, M §4 |
| Seeded spatial variation independent of worker order | M1–2, T2–3, T5 | C §§4, 9 |
| Editable child graph and closure on copy | M3, M8 | Doc §7.8, M §§3–4, Save §11 |
| Nested entry with independently pinned state and fallback | M3 | K §§1.6, 3.1–3.2. `nest@1` specifies depth, C §3 lacks explicit child operation. G-09 |
| Function DAG construction and vectorized value evaluation | M4, A2 | M §3, K §2.4, C §8 |
| Editable pixel function with access to image ports | M4 | G-09 |
| Bounded pixel support, per-axis seams and exact coverage | M1–4, T5–6 | C §§2–5, G-10 for whole domains |
| Ordered global component merge, root tie and wrap | M2 | C §4, M §4, G-10 for peak storage |
| GPU binding fan-in, mips and budgeted readback | M1, M9, T5, T9 | D38–39, C §§3, 5, 7 |
| Re-evaluation at independent output sizes | M3, M8, MC012 | D12, M §4. Invoke a separate cook for each level. |
| Scene geometry, cage, tangent sign and ray hit | M7–8, T7 | Doc §7.9, C §§4, 9, M/T §4 |
| Replace tangent derivation and adopt painted corrections | M7, T7 | G-11 |
| Baked maps with slot provenance and invalidation | M7, T4–7 | `mesh-maps@1` in K §3.2, T §§3–4 |
| Local learned inference, model binding and allowed graph | M6, optional A4 | C §9, K §§2.13, 3.2, G-05 |
| A pin per variant and headless receipts | M8, T7, T9 | Doc §12, K §§2.10, 3.2, P §6 |
| Isolated temporary documents per approved file | M8, T7 | G-14 |
| Independent file receipt versus atomic output set | M8–9, T7, T9–10, A7–10 | D26, P §§6, 8, G-03. Single archive for one receipt. |
| Renderer usage projection and channel conversion | M9–10, T9 | M/T §4, Doc §7.3, C §9 |
| Runtime recomputation or foreign app action | M6, M8, M10, T10, A8, A10 | G-01 |
| Continuous subscription, peer identity and cancellation | M10, T10 | P §9, G-06 |
| Asset tip, pressure and pigment-independent coverage | T1, T2 | K §§2.3, 2.13, T §4 |
| Stroke samples, phase residual and fixed-step dabs | T2–3 | D17, K §2.3, C §8, G-04 |
| Brush-surface hit and subsequent particle collision | T2–3 | T §4, G-04. `view3d@1` applies to a tool, not a brush |
| Feedback barrier, overrun outcome and deterministic replay | T2–3, TC072–073 | K §§2.3, 3.2, SDK §5.6, G-04 |
| Set-qualified sparse tiles, actual dimensions and seams | T1–7, T9 | T §§3–4 |
| Subtree copy and earlier anchors only | T4–6 | Doc §§5, 7.3, 7.8, T §§3–4 |
| Projection, tangent-space conversion and multi-role outputs | T5–6 | T §4, K §2.3 |
| Viewport normal, material samples, lighting and view | T8 | D23, C §§5–6, G-07 |
| Isolated folders, names, padding, mips, inversion and UDIM selection | T9 | T §§3–4, P §6, G-03 |
| Ordered gesture capture, snapping and cancellation | A1, A6, T2, T7 | K §§2.6, 2.9, U §5 |
| Owned controller with remappable targets and native pose keys | A1 | D20, K §2.12, A §3, Save §§10–11 |
| Bone limits, parent cycles and keyed transforms | A1 | Doc §7.1 plus A §3 app operations |
| Editable curve canvas and presets | A2 | U §§2–4, Save §9, G-13 for source fidelity |
| Batch commands, shortcuts and one undo | A1–4 | K §2.7, Doc §§5, 8–9, P §4 |
| Definition, instance, cycle and hold | A1, A3–9 | A §§3–4 |
| Trimmed PCM, exact boundaries and keyed visemes | A4 | A §§3–5, Doc §§7.7, 10 |
| Library conflict resolution and reference remap | A5 | A §§3, 6, Save §§10–11 |
| Camera depth, motion and attachment | A6 | A §4, G-12 |
| Frame trim, pivot, deduplication and packing | A7 | A §4, C §9, K §2.6 |
| Evaluated parts, masks, tracks and shared clocks | A8–9 | G-15 |
| Bounded replies scoped to one player step | A9 | D19, K §2.11, SDK §5.15, A §4 |
| Exported executable behavior and independent target tests | A8–9 | G-08, G-01 |
| Video, sound, reordered packets and final drain | A10 | D21, C §9, K §2.6, G-15 |
| Revocation between preview, commit and delivery | All | P §§4, 8, Save §6 |
| Missing entry, pin conservation and old-reader refusal | All live entries | D24–25, Save §§2–7, M/T/A §6 |

### Boundary cases across apps

- M6 needs a model that fits C §9, including static tensors of rank at most four, at most 128 MiB of weights,
  64 MiB per tensor and 256 MiB live. A single 4096² f32 RGB image needs 192 MiB. Halos and stride alignment
  must be proven before tiling inference. The procedural route remains a separate user choice.
- M8 and T7 should admit each job unit under P §13 and surface progress every 500 ms. Test cancellation within
  100 ms of a request under K §2.10. A timeout cannot turn provisional images into successful results.
- P §2 caps one decoded transfer at 64 MiB. A 4096² f32 scalar uses the whole allowance before descriptive
  metadata. A linked material cannot smuggle in a path or an executable dependency. Send a small native graph
  only after checking its dependencies, or export a separately chosen file.
- P §9 defaults to ten requests per minute per entry, each reviewed individually even after broker approval.
  One brush update per second already means sixty requests per minute. Coalescing helps bandwidth but does not
  establish standing consent. In the current phase, require zero transport attempts including on loopback.

### Square material grids and work limits

Designer recommends batch export for an 8192 target to avoid recomputing the working graph and thumbnails [S15].
C §7 uses 4K video dimensions. Here 4K and 8K mean square textures. Count width × height × bytes per texel,
excluding row alignment, halos, work buffers and cached siblings. A MiB is 1,048,576 bytes.

| Logical grid | Texels | One f32 or u32 | RGBA32F | Three RGBA32F | 256² interiors |
|---|---:|---:|---:|---:|---:|
| 4096² | 16,777,216 | 64 MiB | 256 MiB | 768 MiB | 256 |
| 8192² | 67,108,864 | 256 MiB | 1,024 MiB | 3,072 MiB | 1,024 |

- E §§8, 10 and P §13 allow a 64 MiB span and 128 MiB Processor instance. One 4K scalar fits a span exactly.
  An input and output together leave no room for code data or scratch. A 256² RGBA32F interior costs 1 MiB.
  A radius-eight input needs 272² × 16 = 1,183,744 bytes. Reserve all concurrently live inputs before dispatch.
- C §§5, 10 default to 256 MiB new device allocation per step and a 256 MiB material graph cache.
  These are different limits. Cache eviction cannot pay for simultaneously live work. An 8192 edge fits the
  dimension ceiling while one full colour plane consumes the entire best-case aggregate budget (P §13).
- C §3 allows 268,435,456 requested input texels per evaluation step. Four full 8K inputs exactly reach it.
  Eight full 8K images request twice that. Demand tiles and fold ordered passes. Never assume subdivision
  resets an aggregate limit. A whole-source random gather needs a separate admission decision.
- For M2 compare a checkerboard, one giant component, a diagonal and a one-texel bridge. Cross index 2²⁴
  to catch labels rounded through f32. Compare wrapped neighborhoods against a repeated reference. Opposite
  edge centres are different samples. Requiring equal colours there would reject valid periodic textures.
- For M3 request two instances at different sizes, seeds and precisions in both orders. Vary one output-only
  parameter. Count actual cook requests, compare missing-child behavior and require an invalid cycle to fail
  before any work. Quantize at authored U8/U16/F16 boundaries even if fusion would remove a round trip.
- For T2 use UV (1.5, −0.5) in two sets. T §4 maps this to tile 1012. Vary that tile's size and leave 1002
  absent. Check the host's 64² sparse blocks, compare replay across release routes and revoke before adoption.
- For A9 put the same graphic and movie clip across keys 3 and 8. With child length four and first frame zero,
  A §4 gives frames 1 and 2 respectively at frame 9 outside Test Movie. Interrupt a pending player step by
  seeking to a second occurrence. No stale reply may affect the new path, exported frames or authoring undo.

## 6 Ranked gaps

Rank considers lost workflows, whether the core result disappears, and reuse in §4. Counts are affected
teardowns, not sales or independent votes. A loss counts when it prevents the named operation. Adjacent
pressures and optional paths are distinguished. IDs are stable identifiers, not scores. Size means a local
schema fix (S), a bounded implementation across a driver and adapter (M), or a new execution path (L).
“Yes” requires an owner decision. No proposed extension is counted as currently offered.

| Rank and ID | Affected cases | What fails | Smallest change and chapter owner | Size | Owner |
|---|---|---|---|---|---|
| 1 · G-MTA-01 | 6 · M6, M8, M10, T10, A8, A10 | A local export cannot recook a graph, install an importer, adopt a remote material or queue a companion encoder. | Define versioned, testable artifact profiles in Doc §11 and M/T/A §4. Include dependencies, omissions and receiver versions. Keep a separately installed consumer outside plugin authority. This only restores a handoff. | L | Yes |
| 2 · G-MTA-03 | 3 · M8, T7, T9. Also pressures M9, A7–10. | A preset cannot authorize a path. A late file failure can strand a partial set. | P §6 and K §2.6 should negotiate one archive, a proven fresh-directory promotion or explicitly independent items. Add a trusted manifest review for a directory tree. Default to one archive. | M | Yes |
| 3 · G-MTA-06 | 3 · M5, M10, T10 | Account checks, large asset retrieval and paired live updates fail before connection. A one-use grant cannot sustain a stream. | Keep P §9 off. Separately decide verified asset fetch by digest and a time-limited, visibly stoppable paired session with bounded deltas, acknowledgement and revocation. Never grant a generic socket. | L | Yes |
| 4 · G-MTA-15 | 3 · A8–10 | Export cannot count on synchronized part transforms, masks, frames and mixed audio at one revision. | K §2.6 and A §4 should expose a host snapshot cursor with an optional hierarchy and optional timed audio, both keyed to the same clock. State unsupported effects and flush order. | L | Yes |
| 5 · G-MTA-04 | 2 · T2, T3 and TC072–073 | A stroke cannot reliably encode a hit, collision between contacts, intentional no-op, channel values or exact feedback under rebatching. | K §2.3, SDK §5.6, T §4. Align sample availability, fixed-step results and cancellation. Extend the brush offer with host-projected hit records, limited swept collision requests resolved between steps and typed channel dabs. | L | Yes |
| 6 · G-MTA-02 | 2 · M2, M7 plus mesh, path and ID rows | Logical Label, Mesh, Spline and typed Value profiles do not survive every boundary. A parameter used only in planning can evade output dependency inference. | Register exact layouts in E §8.1. Generate K §2.3 and SDK §5.5 port schemas and dependency supersets from one definition. Verify them against the plan. Withhold incompatible slots. | M | Yes |
| 7 · G-MTA-10 | 2 · M2, M4. Also stresses M1, T5. | A full-resolution label reduction or random gather can exceed the live set despite valid dimensions. | C §§3–5, 10. Advertise per-operation bounds. Implement host banded equivalence merges and bounded source windows with deterministic refusal for unbounded support. Measure peak reserved bytes. | L | Yes |
| 8 · G-MTA-08 | 1 · A9 plus AC062, AC089–091, AC093 | A typed reply in the editor has no guaranteed counterpart in a published file. Unsupported arbitrary scripts stay inert. | A §4, K §§2.6, 2.11 and Save §6. Define a closed portable action subset, host-owned target runtime, ordered event trace tests and an explicit active-content review. Keep foreign execution refused. | L | Yes |
| 9 · G-MTA-11 | 2 · M7, T7 | Replacing a tangent calculation and saving editable per-texel ray corrections lack a typed adoption operation. | Doc §7.9 and M/T §4. Take versioned corner bases and reviewed correction planes keyed by topology and UVs. Reuse host rays and invalidate dependent maps. | M | Yes |
| 10 · G-MTA-14 | 2 · M8, T7 plus TC009 | A batch item list does not confer permission to open, reset, save and close projects. | Doc §12 and P §§4, 6. Let the host create a private disposable item snapshot from reviewed handles. Return maps and a receipt. No general project lifecycle command. | M | Yes |
| 11 · G-MTA-07 | 1 · T8 plus TC029 | Surface shading lacks painted channel mapping and lighting. A missing surface has no specific delivery rule. | C §§5–6, K §2.13, Save §4. Bind a host material table, space and orientation, lighting/view inputs and cutout policy. Specify a badged stock preview and block dependent final shots. | M | Yes |
| 12 · G-MTA-09 | 1 · M4 plus M3 nested-entry variant | No detailed lowering for an editable sampling graph or child entry reference in the pass vocabulary. | C §3, K §§2.3, 3.2. Validate a host function DAG with port access and inferred footprints. Expand pinned children before plan admission, charging descendants once per occurrence. | L | Yes |
| 13 · G-MTA-05 | 1 · M6 plus optional A4 | A mesh chooser does not bind tensor weights. A portable speech or image model may exceed the supported operators. | M/A §2, C §9 and K §3.2. Advertise model purpose, accepted tensor profile and job inference explicitly. Test a licensed small fixture first. Reject unsupported models. | M | Yes |
| 14 · G-MTA-12 | 1 · A6 | Keys cannot express attachment to a later-edited camera without recalculation. | A §§3–4 and Doc §7.9. Add typed camera-relative attachment and depth-track edits with a defined parent, camera and layer order. | M | Yes |
| 15 · G-MTA-13 | 1 · A2 | Editing native timing can orphan the original handles or steps. | A §§3, 6. Keep optional typed curve control points and source span with the sampled table. Invalidate on conflict. Offer explicit resampling. | S | Yes |
| 16 · G-MTA-16 | Inventory only | Legacy execution, management, recovery, unsupported import semantics and global UI are not ordinary commands. | Preserve P §4 refusals. Route management to trusted tools, U §§6, 9. Publish precise supported import subsets and disabled reasons. No arbitrary code path. | S for diagnostics | No for retaining refusal |

### Contract conflicts to resolve before implementation

- **D22 and D54 versus SDK §5.5 and E §8.1.** K §2.3 separates Vector2, Vector3 and Value. The SDK lists Vector and
  omits Value. Its example relies on inferred dependencies. E lists f32 paths and stride-based meshes but no
  registered unsigned label image or full cubic layout. D54 requires f64. M/T §4 sometimes
  reduce labels to derived masks. Those hosts must decline entries requiring exact label sockets until aligned.
- **D17 versus SDK §5.6.** K §2.3 models optional pressure, ordered fixed steps and explicit End or Cancel.
  SDK samples carry mandatory pressure, the canvas is described at batch start and an empty dab result can
  trigger the native engine. Batch-start feedback differs from a barrier after each step. Specify omission at
  registration. A batch producing zero dabs can represent accumulated spacing.
- **D23, D54 versus T §8 and Save §4.** K §2.13 calls surface assets data. Save gives only a derived raster fallback.
  C §5 does fix world normal orientation. It leaves the user-painted input unresolved. M §2 advertises raster
  shader installation only. D54 names only the image entry functions. Preserve the separate C §6 viewport form.
  Do not infer a MaterialCraft surface offer from its preview window.
- **D39 versus K §§2.1, 3.2, 4.** Core is fragment only. The older text includes compute. Composition row 33
  names `gpu-compute@1` for a baker made of job, page and exporter. None qualifies under §3.2. Use host rays
  or a separately bound eligible Processor. D42 also replaces the old overlay wording in A §5 with `interact@1`.
- **D21 and D26 versus K §2.6.** A group is promised atomic publication, but P §6 describes consumption per
  file. A host can meet both by packaging the group once. Independent loose-file receipts cannot prove that.
- **K §2.3 versus C §8.** Opposite edge pixels need not be equal. Compare the repeated signal, including its
  footprint, to an uncut reference. Use a periodic ramp with genuinely different endpoint centres as a control.
- **A §8 versus A §4.** AC098 is counted complete for a portable action bundle. Neither arbitrary JavaScript
  parity nor a browser event runtime follows. K §2.11 records no saved hook state while A §6 saves player
  bindings. Keep the binding on the exposure and define missing required behavior separately from notification loss.

## 7 Author experience

These are relative porting estimates for an experienced vendor with rights to its own algorithms. No reliable
schedule follows from a product listing. A medium port rewrites one interactive path. A large port changes a
pipeline and its fixtures. A multi-product effort also requires an independently tested receiving runtime.

| Port | Cost and easy part | Awkward work | Refusal point |
|---|---|---|---|
| M4 pixel graph | Large. Numerical functions and static ports are straightforward. | Lower editable functions to bounded vector operations, prove sampling reach, preserve precision and compare hardware with software at both sizes. | A vendor selling a programmable node will reject converting every customer edit into a newly built package. |
| M10 Unreal and link | Multi-product. Texture output and a preset are straightforward. | Maintain receiver version compatibility, recook identities, renderer wiring, account policy and reconnect tests. | An engine integration vendor cannot promise runtime controls from bitmap export alone. Online activation cannot be assumed. |
| T3 physical brush | Large. Tip packs and a seeded source are simple. | Port forces, collision and spawn rules, retain ordered state, measure latency on mixed-resolution tiles and prove replay across both release paths. | No projected hit or secondary contact means no equivalent physical brush. Access to pixels alone is insufficient. |
| A1 rig | Large. Native pose edits avoid a playback dependency. | Convert occurrence identities, temporary solves, copy remaps, slider target sets, keyboard interaction and cancellation into one draft. | A rigging vendor needs a copied controller to address the copied limb and a file to animate without the authoring extension. |
| A9 interactive publication | Multi-product. Typed event lists and local validation are relatively small. | Match event order, symbol clocks, cancellation, asset loading and user input in an independent player. Test unsupported actions before delivery. | A studio shipping interactive work cannot accept silent flattening, inert buttons or an editor plugin bundled into every export. |

## 8 What we should build first to prove this ecosystem

1. **A two-output cell node inside two graph instances (M1–4).** One user parameter affects colour alone.
   Verify dependency pruning, precision boundaries, corner connectivity, 4K correctness and explicit 8K admission
   or refusal. Disable the child and compare the remaining valid branch on reload.
2. **A corrected normal bake with a worn material and packed output (M7, T4–5, T7–9).** Mirror a UV island,
   change one cage pixel, then flip a painted normal under fixed light. Compare map validity, preview and
   decoded engine lanes. Refuse stale bakes and publish no partial archive after cancellation.
3. **A dripper with an editable stitch control case (T2–3).** Reuse the same recorded input across batch sizes.
   Emit no mark for the first short interval. Require an actual second-surface hit, distinguish End from Cancel
   and revoke between GPU completion and commit. Compare history and saved pixels after reopening without it.
4. **A dialogue puppet (A1–6).** Copy a rig with two shared mouth symbols, solve one arm and key trimmed audio.
   Edit an ease, move the camera and verify a fixed foreground label. Remove the package and compare the motion
   of the native keys. An unresolved live controller must remain selectable.
5. **A branching atlas publisher (A7–10).** Send one masked loop, one blank hold and a click to a reference
   receiver. Compare reconstructed frames, sound boundaries and action traces. Make an unsupported handler fail
   before publication. Also test a denied live send with zero transport and a separate user-picked export.

These proofs use local fixtures. First prove that the driver catches a broken result. Record live bytes, calls,
failed admissions, p95 preview latency, output digests and rollback state against the equivalent native path.
No test here requires granting network access.

## 9 Sources

Each date is the date of research. Evidence includes public descriptions indexed by search. No source-code
inspection, installation, paid download or vendor runtime test was used to infer private behavior.

| Key | Public product page, manual, marketplace or discussion | Read |
|---|---|---|
| S01 | [ArtStation Designer best-selling node search](https://www.artstation.com/marketplace/game-dev?q=node&section=best_selling&softwares=substance-designer) | 12 December 2026 |
| S02 | [Dete Node Pack contents and licensing](https://dete.gumroad.com/l/nodepack) | 12 December 2026 |
| S03 | [Flood Fill Node Package](https://nickbeaufait.gumroad.com/l/LkHOd?layout=profile) | 12 December 2026 |
| S04 | [ArtStation Painter materials best-selling search](https://www.artstation.com/marketplace/game-dev?q=materials+Substance&section=best_selling&softwares=substance-painter) | 12 December 2026 |
| S05 | [Aren 3 in 1 Generators Pack](https://www.artstation.com/marketplace/p/DnYrr/3-in-1-substance-3d-painter-generators-pack) | 12 December 2026 |
| S06 | [Dynamic Stitch Brush Vol.5](https://salehdarakhshan.gumroad.com/l/dynamic-stitch-brush-for-substance-painter) | 12 December 2026 |
| S07 | [Animate add-on recommendations](https://www.reddit.com/r/adobeanimate/comments/1tv6ep0/what_addons_do_you_recommend/) | 12 December 2026 |
| S08 | [EDAPT project and user accounts](https://flash-powertools.com/the-project/) | 12 December 2026 |
| S09 | [Animate maintenance FAQ](https://helpx.adobe.com/animate/desktop/kb/maintenance-mode.html) | 12 December 2026 |
| S10 | [Graph instances and inheritance](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/substance-graphs/graph-instances-sub-graphs) | 12 December 2026 |
| S11 | [Dependency warnings](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/resources/warnings-from-dependencies) | 12 December 2026 |
| S12 | [Pixel Processor](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/substance-graphs/nodes-reference-for-substance-graphs/atomic-nodes/pixel-processor) | 12 December 2026 |
| S13 | [Image to Material](https://experienceleague.adobe.com/en/docs/substance-3d-sampler/using/filters/tools/image-to-material) | 12 December 2026 |
| S14 | [Custom tangent space by application](https://experienceleague.adobe.com/en/docs/substance-3d/bakers/features/tangent-space) | 12 December 2026 |
| S15 | [Designer performance guidance and 8192 export](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/best-practices/performance-optimization-guidelines) | 12 December 2026 |
| S16 | [End of model graph support](https://helpx.adobe.com/substance-3d-stager/desktop/getting-started/supported-formats/removal-of-substance-model-support.html) | 12 December 2026 |
| S17 | [Designer MDL and Iray retirement](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/technical-issues/mdl-graph-iray-eol) | 12 December 2026 |
| S18 | [Substance Care Package Vol.1](https://cubebrush.co/kennedwards/products/q1b9ow/substance-care-package-vol-1) | 12 December 2026 |
| S19 | [Creating particle presets](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/painting/presets/creating-particles-presets/creating-particles-presets) | 12 December 2026 |
| S20 | [Painterly Filter](https://www.artstation.com/marketplace/p/VRAVy/painterly-filter-substance-painter) | 12 December 2026 |
| S21 | [NVIDIA Connector manual and deprecation](https://docs.omniverse.nvidia.com/connect/latest/substance-3d-painter/manual.html) | 12 December 2026 |
| S22 | [Substance Painter Stamp Pack](https://twistedsorrow.gumroad.com/l/wupja) | 12 December 2026 |
| S23 | [Painter Assets service dock](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/interface/substance-3d-assets) | 12 December 2026 |
| S24 | [World Space Normal shader requirements](https://www.artstation.com/marketplace/p/nzx3W/world-space-normal-substance-painter-shader) | 12 December 2026 |
| S25 | [AutoBaker Pro](https://www.artstation.com/marketplace/p/WjjrB/autobaker-pro-substance-painter-plugin) | 12 December 2026 |
| S26 | [Toolbag projection tools](https://docs.marmoset.co/docs/projection-tools/) | 12 December 2026 |
| S27 | [Painter Autosave](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/features/plugins/autosave) | 12 December 2026 |
| S28 | [Animate visemes and frame picker](https://helpx.adobe.com/animate/desktop/multimedia-and-video/symbol-instances.html) | 12 December 2026 |
| S29 | [Library conflicts and shared assets](https://helpx.adobe.com/animate/desktop/multimedia-and-video/library.html) | 12 December 2026 |
| S30 | [Camera and attachments](https://helpx.adobe.com/animate/desktop/multimedia-and-video/working-with-camera-in-animate.html) | 12 December 2026 |
| S31 | [Sprite sheets, atlases and Unity](https://helpx.adobe.com/animate/desktop/exporting-and-publishing/create-sprite-sheet.html) | 12 December 2026 |
| S32 | [Video and encoder workflow](https://helpx.adobe.com/in/animate/desktop/exporting-and-publishing/exporting.html) | 12 December 2026 |
| S33 | [HTML5 Canvas publication and Actions](https://helpx.adobe.com/animate/desktop/interactivity/creating-publishing-html5-canvas-document.html) | 12 December 2026 |
| S34 | [SmartMouth discontinuation](https://ajarproductions.com/pages/products/discontinued.php?product=smartmouth) | 12 December 2026 |
| S35 | [Swiffy shutdown announcement](https://ads-developers.googleblog.com/2016/06/sunset-of-googles-swiffy-tool.html) | 12 December 2026 |
| S36 | [Designer baker selection](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/bakers/bakers) | 12 December 2026 |
| S37 | [EDAPT rig FAQ](https://flash-powertools.com/faq/) | 12 December 2026 |
| S38 | [IK control objects](https://flash-powertools.com/create-and-manage-ik-objects/) | 12 December 2026 |
| S39 | [KineFlex gestures](https://flash-powertools.com/kineflex/) | 12 December 2026 |
| S40 | [Tween Manager](https://flash-powertools.com/tween-manager-panel/) | 12 December 2026 |
| S41 | [Toonmonkey Flash extensions](https://toonmonkey.com/extensions.html) | 12 December 2026 |
| S42 | [Adobe Flood Fill](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/substance-graphs/nodes-reference-for-substance-graphs/node-library/filters/effects/flood-fill) | 12 December 2026 |
| S43 | [Adobe automation learning series](https://www.adobe.com/learn/substance-3d-designer/web/substance-automation-toolkit) | 12 December 2026 |
| S44 | [Function graph values](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/substance-function-graphs/function-graphs) | 12 December 2026 |
| S45 | [Assets catalogue and sign-in](https://substance3d.adobe.com/assets/allassets/fb662d63163aae4c295deba6d87ff83809424344) | 12 December 2026 |
| S46 | [Sampler export window](https://experienceleague.adobe.com/en/docs/substance-3d-sampler/using/getting-started/export/export-window) | 12 December 2026 |
| S47 | [Adobe support on cooking and rendering](https://community.adobe.com/questions-50/publish-to-different-output-formats-625625) | 12 December 2026 |
| S48 | [Adobe support on toolkit availability](https://community.adobe.com/questions-50/how-to-install-substance-3d-designer-or-substance-3d-automation-toolkit-on-linux-626429) | 12 December 2026 |
| S49 | [MaterialX export requirements](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/substance-graphs/export-materialx) | 12 December 2026 |
| S50 | [Unreal 4 import and controls](https://experienceleague.adobe.com/en/docs/substance-3d/ecosystem/game-engines/unreal-engine/unreal-engine-4/plugin-overview-ue4) | 12 December 2026 |
| S51 | [Unreal 5 availability](https://experienceleague.adobe.com/en/docs/substance-3d/ecosystem/game-engines/unreal-engine/unreal-engine-5/unreal-engine-5) | 12 December 2026 |
| S52 | [Xolotl Designer Live Link](https://xolotlstudio.gumroad.com/l/WKayC) | 12 December 2026 |
| S53 | [Painter brush](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/painting/paint-tools/paint-brush) | 12 December 2026 |
| S54 | [Dynamic strokes](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/painting/dynamic-strokes/enabling-dynamic-stroke-feature) | 12 December 2026 |
| S55 | [Physical projection](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/painting/paint-tools/projection) | 12 December 2026 |
| S56 | [Smart materials and masks](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/features/smart-materials-and-masks) | 12 December 2026 |
| S57 | [Anchor points](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/effects/anchor-point) | 12 December 2026 |
| S58 | [Library file types](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/content/importing-assets/adding-content-on-the-hard-drive) | 12 December 2026 |
| S59 | [Painter bake mode](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/baking/how-to-bake-mesh-maps) | 12 December 2026 |
| S60 | [Cage painting](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/baking/cage-painting) | 12 December 2026 |
| S61 | [Custom viewport shaders](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/features/custom-shaders) | 12 December 2026 |
| S62 | [Folder Exporter](https://www.artstation.com/marketplace/p/Yyq1m/folderexporter-plugin-for-substance-painter) | 12 December 2026 |
| S63 | [Create export templates](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/export/output-templates/creating-export-presets) | 12 December 2026 |
| S64 | [Output template channels](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/export/export-window/output-templates) | 12 December 2026 |
| S65 | [Engine presets](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/export/output-templates/default-output-templates/default-presets) | 12 December 2026 |
| S66 | [TexLink public project description, search excerpt only](https://github.com/Rox3DA/texlink) | 12 December 2026 |
| S67 | [EDAPT downloads](https://flash-powertools.com/downloads/) | 12 December 2026 |
| S68 | [EDAPT command installation](https://flash-powertools.com/installation-support/) | 12 December 2026 |
| S69 | [Auto lip-sync walkthrough](https://www.adobe.com/learn/animate/web/auto-lip-sync) | 12 December 2026 |
| S70 | [Timeline depth](https://helpx.adobe.com/animate/desktop/workspace-and-workflow/timeline-layers.html) | 12 December 2026 |
| S71 | [Adobe sprite sheet options](https://helpx.adobe.com/sk/animate/desktop/workspace-and-workflow/create-sprite-sheet.html) | 12 December 2026 |

## 10 Unverified

- No independent cross-store download, revenue or active-install ranking surfaced. Recommendations, reviews and
  publisher claims support selection only. Current support for legacy commands, the specific MC066 retirement
  notice and availability of old assets on particular host builds remain unconfirmed.
- No blanket guarantee about activation, subscriptions, redistribution, source access or model rights. The
  Xolotl licence check is documented. Its transport protocol and client behavior on disconnection are unknown.
  I did not verify a Designer counterpart of the Painter download dock or account-specific download limits.
- Vendor-specific CPU versus GPU dispatch, performance, file embedding, crash behavior and missing-resource
  recovery were not established unless stated. Algorithms in Needs and Build sheets are proposed equivalents.
  Exact pixels, learned weights, speaker coverage, rig internals and renderer matching remain untested.
- No public general-purpose commercial baker callback was established for either host. The custom tangent
  provider is narrower. I verified the presence of particle presets, but could not establish a count of brushes
  or the forces in any one preset. The collision fixture tests the documented general mechanism.
- UE4 controls are not evidence for every UE5 version. Unity importer compatibility with current editor releases,
  the future availability of the deprecated NVIDIA link and HTML event parity across browsers remain untested.
- The remaining inventory is classified from its stated tasks. I did not independently revalidate every URL,
  feature combination or binary. The 300 tasks are not 300 distinct shipping plugins.
- No Craft offer, latency, resource bound, browser parity, persistence migration, receiver or output was tested
  in a running application. Passing the proposed checks is still required.
