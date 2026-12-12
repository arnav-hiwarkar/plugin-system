# One plugin in two editors, then across the suite

**Design recommendation, 12 December 2026.** Start in EffectCraft and FilmCraft with one installed file, an image operation and a generated inspector. Make authors productive with built-in operations, local bindings and Craft UI components. Also let them write custom Wasm computation, design their own panels and draw interactive scenes. A plugin can combine these features without inheriting unrelated access.

The package and adapter system is proposed. The [component experiments](experiments.md) and [timing study](cost.md) ran. **No production host, browser, native helper, approval flow or app-level performance claim has passed.**

| Goal | Start here |
|---|---|
| Build a plugin | [SDK walkthrough with effect, command, panel and text observer](author-api.md) · [bundle, CLI, wire format and permissions](../SDK.md) |
| Design a custom interface | [Add, extend or replace panels](panels.md) · [Craft UI integration](framework.md) · [drawing and input](drawing.md) · [Plugins window](../ui.md) |
| Implement the engine | [ADR 0002](../../decisions/0002-portable-plugin-kit.md) · [shared contracts](../contracts.md) · [isolation](../isolation.md) · [compute and realtime](../performance.md) |
| Start the first two hosts | [Ordered work queue](queue.md) · [EffectCraft changes](effect.md) · [FilmCraft changes](film.md) · [project format and recovery](formats.md) · [interaction](interaction.md) |
| Check a claim | [Driver, bypasses and failure tests](checks.md) · [external precedents](precedents.md) · [architectural objections](board.md) · [author challenge](author-challenge.md) |
| Plan other hosts | [Creative dependencies](studio.md) · [documents, geometry and local actions](documents.md) · [all inventories](../README.md) · [allocation and independent checks](../factory.md) |

This document and [panels](panels.md) resolve the review alternatives for the proposed ADR. Use [queue](queue.md) for ordering and [formats](formats.md) for durable records. Identifiers in research sketches are illustrative until generated from the kit's single contract registry. [Earlier work](../history.md) remains behavioral evidence.

## The central design choice

Keep code that interprets user intent separate from work that runs on every pixel, pen sample or audio block. Bind one of three paths **per entry and target**.

1. **Host execution.** The author describes an image recipe, parameter binding, edit proposal, automation envelope or drawing scene. The host validates and runs the work in its own optimized engine. For a specific scalar glow, a Wasm request selecting a fixed native recipe took 1.015× the native time at the median. This narrow result motivates the default. It does not measure a general graph evaluator.
2. **Custom computation.** The author can supply an original Wasm algorithm that the host does not know. Plan reads first, run on bounded tiles or blocks, then publish a checked result. In the [same trial](cost.md) the scalar guest took 8.317×, mostly inside guest dispatch. Performance-critical plugins need separate measurement, SIMD, chunking, prepared work and an explicit target. Keep this path even when the host recipe is faster. It is how novel algorithms enter the system.
3. **Optional native worker.** Offer only after platform-specific containment and teardown tests. Same policy, same staged results, same UI protocol. No ambient host access or automatic promotion from Wasm. Existing foreign format hosting is a separate migration problem. Preserve its session data and prove existing behavior before replacement. Do not route a denied Craft entry into a legacy helper, script, agent or startup loader.

Start Wasmtime on desktop. Keep the portable module import-free with bounded turns, no callback into the host during transforms, and an adapter-independent wire format. Admit browser workers and pinned deterministic replay separately. A family, operation, placement, fidelity, schedule and platform together determine support. The exact same guest can work in many apps where those promises match. A new host operation is necessary when they do not.

## First package and acceptance

**Paper Light** in the SDK examples is an author walkthrough. **Halo** in the executable probe is a test-only emission kernel. The first live file below is a third, deliberately specified **coverage** fixture. Keep separate IDs, tests and artifact digests. No proprietary effect reproduction or binary compatibility claim follows.

- Start E0 with a built-in positive control and a deliberately wrong result. Run D-read and R alongside it. **Before any guest runs in the apps**, attach one private test operation to both renderers. Return a typed missing/fault result as well as good pixels. Check both upstream and downstream of placement. This is A in the queue.
- Inspect and gate the package in EC. Include a code-free preset, the spatial entry, a distinct custom kernel entry and one understood history entry outside the initial offer. Build the plan and custom variants against the same oracle. Exercise each independently in EC and FC and retain distinct receipts. Qualify a separately packed optional panel after the generated inspector. Do not infer custom computation from a plan pass.
- Treat the first file as a candidate until F5. One EC layer, one FC clip before Motion and one FC adjustment of the composite below it. Verify an overlapping two-track fixture with a protected upper sentinel and timed audio. Compare equivalent effect inputs and outputs before encoding. Compare each final image to its own placement, color and codec reference.
- E8 starts a second independent dimension alongside FilmCraft. Give WordCraft a committed-visible-text observer that can suggest changes. Feed the same module to DesignCraft across visible threaded frames. Insist on real host review, stale rejection, one undo and zero access to skipped content. This prevents the SDK from hardening around pixels alone.

### Coverage fixture v1

Use controlled linear RGB with Rec.709 primaries, D65, common relative SDR white, premultiplied RGBA32F, finite values and alpha in [0,1]. Include negative and over-range RGB. Explicitly reject untagged or mixed-gamut inputs without a proven interpretation. Reject nonzero RGB at zero alpha at this boundary. The separately named emission variant must preserve those pixels through the entire host pipeline. [Direct placement tests](experiments.md) show why these are different contracts.

Fix threshold to 1, radius to one delivered sample at the full-scale reference and `strength` to a finite keyable [0,1] with default 0.5. Values below are evaluated on the actual delivered input grid, row-major, no implicit unpremultiplication. For each output sample p and channel c:

```text
excess(q,c) = max(input(q,c) - 1, 0)
light(p,c)  = strength * sum(excess(q,c) for q in box(p,r)) / (2*r+1)^2
rgb_out     = rgb_in + light
a_out       = a_in + (1-a_in) * clamp(max(light.r, light.g, light.b), 0, 1)
```

Use a transparent-black border beyond the source. The read halo is r. Write only the fixed input extent. Use r = 1 for the first delivered-grid operation at every scale. A document-space radius is a separate parameter variant with explicit per-axis conversion. For an impulse [10,0,0,1] surrounded by zeros, strength 0.5 yields [10.5,0,0,1] at the center and [0.5,0,0,0.5] at a neighboring transparent sample. Over opaque white the neighbor becomes [1,0.5,0.5,1]. A zero strength is identity only when the implementation and conversion policy prove it. Compare odd tiles and seams against independent untiled reference values. Apply masks exactly once outside the kernel. Require nontrivial controls on identical test inputs to detect a bypass.

Do not infer scale from preview settings. Record source grid, logical and allocated bounds, signed origin, actual scale per axis, pixel aspect, depth, color and alpha contract, clock map and requested footprint. Keep EffectCraft's default unmanaged 8-bpc path as a distinct quantization test. Require a declared conversion path or explain incompatibility. Never compare its screenshot bitwise with a linear float frame. Test growth separately where the host preserves expanded origins. The [EC evidence](ec-surfaces.md) and [FC evidence](fc-surfaces.md) cover [seven EC attachments](ec-surfaces.tsv) and [eleven FC attachments and internal reads](fc-surfaces.tsv).

### What the adapter must deliver

| Boundary | Shared rule | Application responsibility |
|---|---|---|
| Discovery | Owned immutable descriptions plus expiring execution leases. A typed package/entry key is distinct from a built-in, label or legacy effect ID. | Map to real catalog, drag type, focused instance, menu, search and stable control IDs. No leaked descriptors or permanent slot table. Reclaim snapshots when the last reader exits. |
| Registration | Generate the offer from operation, slot, version, capability, scheduling, budget, semantics and passed fixture IDs. Report rejection per entry. | Bind the projection and the exact attachment. Classify every other command as host-only or unavailable. Guard alternate CLI, automation, startup and legacy routes. |
| Edit | Resolve all actual effects, including nested changes, against a snapshot. Reserve receipt, stage in isolation, revalidate and publish once. | Validate domain constraints, current revision, collaboration, lock set, history, autosave and recovery. Preview edits never enter the durable graph. |
| Render | Return success evidence, an explicit diagnostic preview or a typed failure. Never represent a failed active entry by a successful identity frame. | Propagate through CPU, GPU planner, previews, nested sources, render queues, direct encoders and CLI. A backend may decline before doing work. A trapped effect cannot be skipped. |
| Reuse | Key by exact content, entry, semantic version, instance state, dependencies, time, region, quality, backend semantics and evaluated inputs. Separately fence reads and publication by current binding and authority. | Include RAM frames, textures, disk caches, render bars, checkpoints, negative lookups and nested composites. Disable reuse when provenance is incomplete. Do not trust an author-supplied identity predicate. |
| Save | Persist typed live identity, exact digest, schema, stable parameter and choice IDs, animation, bounded opaque state and declared fallback. Never persist grants. | Shared format gate first. EC schema 3 and FC schema 23 are provisional. Old readers must refuse before lossy changes. Test copy, split, presets, offline resave, autosave and crash recovery. |
| Upgrade | Installing B keeps A pinned. Revoke A at a warm frame without editing. Explicitly approve and rebind B with a checked migration, then undo. | Reinstalling A restores eligible projects only after approval. Undo changes the record and never restores a grant. Refuse incompatible writes and report lost mappings before acceptance. |
| Export | Validate the entire effective graph before output creation. Stage all artifacts, fence every publication and preserve prior targets. | Identify the failing instance, dependency, time and attachment. No footage waiver, silent dissolve, sidecar or successful partial result. Require an explicit document change to bypass or bake. |

The receipt for a cold proof names host and kit revisions, resolved dependency pins, package and module digests, entry, instance, binding generation, target and frame, submitted and validated operation, actual kernel revision or custom dispatch, passes, surface layout, backend, cache origin, result and output artifact. A cache hit must point back to a compatible receipt. A same-digest match alone cannot prove execution. [Checkers](checks.md) must catch a deliberately broken adapter.

## All 22 host plans

Each link gives source locations, actual UI dependencies, adapter work and refusal scenarios. The [original studies](../README.md) add inventories and deep workflow traces. Later audits sometimes use newer commits than the studies. Check the recorded revisions before implementation.

| Host | First useful plugin behavior | Hard requirement |
|---|---|---|
| [EffectCraft](effect.md) | Glow, then a designer, sample button and recursive feedback | Stable instances, signed bounds, time dependencies and failure-aware queue |
| [FilmCraft](film.md) | Same glow, transition and pause-cut review | Media clocks, side handles, all affected tracks and preview invalidation |
| [PhotoCraft](adapters-image.md) | Paint a tonal range on a scope | Joint histogram, mask projection and nondestructive filter state |
| [VectorCraft](adapters-image.md) | Adjust variable widths across several paths | Stable stroke row, transform and geometry validation |
| [LightCraft](adapters-image.md) | Compare catalog selections under a preset | Revisioned recipe previews, per-item authority and separate XMP writes |
| [FigCraft](adapters-design.md) | Swap a selected asset from a library view | Stable targets, branch and collaboration revalidation |
| [AniCraft](adapters-design.md) | Audition poses on selected exposures | Timeline-local edit, symbol identity and separate playback proof |
| [DesignCraft](adapters-design.md) | Review a suggestion in a reflowed story | Visible runs, composition invalidation and atomic tracked edits |
| [MaterialCraft](adapters-surface.md) | Navigate and extend a procedural graph | Port types, cycle checks, deterministic cooking and cache identity |
| [TextureCraft](adapters-surface.md) | Pressure-controlled seam brush | Ordered samples, UDIM and channel leases, both commit paths |
| [SoundCraft](adapters-audio.md) | Automate multiple channels with a custom editor | Instance-correct preparation, sample offsets, compensation and tails |
| [LoopCraft](adapters-audio.md) | Playable rack editor and pattern processor | Stable instrument, note and parameter IDs, prepared events and recall |
| [WordCraft](adapters-office.md) | Offline writing suggestions in Proofing | Anchors, tracked changes, IME, stale text and collaborative edits |
| [GridCraft](adapters-office.md) | Explore formula uncertainty | Private recalculation, dependency graph, spill and trust rules |
| [DeckCraft](adapters-office.md) | Find and align overlapping slide objects | Stable nested shape identity, reviewed changes and presenter safety |
| [PdfCraft](adapters-office.md) | Build navigable bookmarks | Accurate destinations, document rights, signatures and reader limits |
| [CADCraft](adapters-geometry.md) | Traverse table and checked drawing | Units, coordinate frames, snaps and locked entities |
| [SolidCraft](adapters-geometry.md) | Assembly audit and editable BOM | Scratch feature recomputation, links and grouped adoption |
| [StencilCraft](adapters-geometry.md) | Inspect contours and nest parts | Topology, print transform and host-only device output |
| [MailCraft](adapters-workspace.md) | Reading pane and tentative calendar planner | Account-bound projections, no send or sync authority |
| [NoteCraft](adapters-workspace.md) | Interpret a completed ink stroke | Stroke identity, protection changes and notebook journal |
| [Craft Anything](adapters-workspace.md) | Local checks and evidence views | Selected-file input, honest unavailable verdicts and staged change set |

## Trace a feature to a proposed first implementation

From plugins-home, run the following. Omit the final argument to export all rows. A workflow ID is exact. Other queries search the joined text. The command validates all rows and the creative dependency graph before printing even a filtered result.

```sh
cargo run --quiet --locked --manifest-path tools/xtask/Cargo.toml -- plan docs/redesign EC008
cargo run --quiet --locked --manifest-path tools/xtask/Cargo.toml -- plan docs/redesign FC027
cargo run --quiet --locked --manifest-path tools/xtask/Cargo.toml -- plan docs/redesign Grammarly
```

[EC decisions](ec.md) and [FC decisions](fc.md) link [100 EC cases](ec.tsv) and [100 FC cases](fc.tsv) to minimum capabilities, a first useful result and a distinct refusal each. We incorporated [nine review corrections](review.md). Of these 200, **184** propose a local slice, **9** a partial one, **6** host-only behavior and **1** an excluded remote workflow. The other 2,100 map to **132 groups** in [studio](studio.md) and [documents](documents.md), including the second SoundCraft reference study. Passing a group proof only unlocks its next operation. These are workflow samples and proposed tests, with the [source limitations](../evidence.md) of the research. They do not establish rankings, plugin compatibility or complete parity.
