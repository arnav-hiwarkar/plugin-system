# Eleven packages that should travel between apps

These are proposed proof plugins. Each starts with a real workflow from the inventories, then tests how far the same guest can travel. The linked IDs identify inspirations, including built-ins and adjacent workflows. The linked app studies identify the host changes. None of these packages has been implemented or qualified.

## What earns a portability claim

Install the same local `.craftplugin` through the Plugins window in both apps. Before activation, show the compatible contributions, the exact reason for each unavailable one and the minimum permissions for this app. Grant only the initial read scope. Preview in a host panel or overlay. Ask for a distinct approval when applying a proposal, choosing another input or publishing an output. Disable the plugin during a second run and verify that no late result appears. Reopen a saved result without the plugin.

For each example record the bundle digest **and the Wasm module digest**, resolved operations, grants, selected inputs, expected result, undo or output receipt and observed failure. A package containing independent guest implementations for each app proves packaging only. The same module must do the shared computation. App-specific operations adapt the results. Keep the guest offline. These proofs require no native guest, hardware control or access to another running app.

The operation names below are proposed signatures under the [portable contracts](contracts.md). Read means a bounded immutable projection. Propose means a reviewed edit to one target. Publish means a separate host-controlled output. Each example names its first missing capability. **Kit** means shared mechanics, **family** means a reusable domain contract, **adapter** means app semantics and **boundary** means the app must retain authority. These labels classify work still required for the proposed contracts.

## 1. Compare revisions

[GC006](apps/gridcraft.tsv) · [WC048](apps/wordcraft.tsv) · [CC044](apps/cadcraft.tsv) · [NC027](apps/notecraft.tsv)

**Kit gap — multiple read scopes.** Choose a current selection and an earlier version, then inspect additions, removals and ambiguous matches side by side. The same guest matches stable keys first, then scores typed content and parent context. `compare.inputs(left, right) → Pair<Projection>` requires two independently authorized snapshots. `review.findings(pair, matches)` grants navigation within each approved projection. No edit or export is required.

[GridCraft](apps/gridcraft.md) distinguishes formula changes from equal displayed values. [WordCraft](apps/wordcraft.md) supplies story and tracked-change boundaries. [CADCraft](apps/cadcraft.md) must distinguish entity handles reused in unrelated drawings. [NoteCraft](apps/notecraft.md) excludes protected pages, including their names and counts. Two identical paragraphs or blocks must remain ambiguous until matched by context or confirmed. Change the comparison file during review. The panel must identify the old snapshot and refuse any stale reconciliation.

**Architecture change.** Generalize the invocation's single read snapshot to a bounded, ordered set of named immutable inputs. Each has a separate origin, revision, projection, grant epoch and quota, with an aggregate cap. A host may provide a detached snapshot or a validated data-only handoff. Never open an untrusted comparison document as an active session. Require explicit consent to combine the selected projections. Revoke either input and discard the combined output. An optional reconciliation still targets one live document and checks all dependencies at acceptance. This design also serves table-driven creation and linked-resource review.

## 2. Inspect dependencies

[MC001](apps/materialcraft.tsv) · [GC080](apps/gridcraft.tsv) · [CA021](apps/craft-anything.tsv)

**Family gap — graph projections.** Select a node and choose “Show upstream”. `graph.slice(roots, direction, bounds) → Nodes + Edges + Frontier` reads only authorized topology, dimensions and approved captions. The guest collapses strongly connected components, lays out a stable diagram and returns a keyboard-navigable list. An incomplete frontier is labeled as such.

[MaterialCraft](apps/materialcraft.md) may offer `graph.moveNodes` for selected nodes as one undoable layout proposal. [GridCraft](apps/gridcraft.md) represents formula dependencies and possible cycles. Moving a diagram label must never move a cell. [Craft Anything](apps/craft-anything.md) can visualize a supplied local history graph without authority over repository references. Verify that a cyclic range terminates, hidden dependencies reveal no identifiers, and repositioning material nodes leaves cooked pixels unchanged.

## 3. Draw editable comparisons

[GC092](apps/gridcraft.tsv) · [DK045](apps/deckcraft.tsv) · [FG038](apps/figcraft.tsv) · [DC083](apps/designcraft.tsv)

**Family gap — data to editable marks.** Select a table or pick a local table snapshot, assign actual and planned columns, then preview a variance chart. `table.project(columns, rows)` reads only those values and units. The guest returns `ChartPlan(series, marks, stableKeys, labels, textSummary)`. The host offers a separately reviewed insertion or refresh.

[DeckCraft](apps/deckcraft.md) can target its native chart model. [GridCraft](apps/gridcraft.md) must disclose and separately authorize helper ranges. [FigCraft](apps/figcraft.md) and [DesignCraft](apps/designcraft.md) can offer keyed editable groups where native chart semantics are unavailable. Identify the output kind before acceptance. Reorder the source rows, preserve an edited label by key, reject a duplicate key and verify that no hidden helper sheet appears. A creative extension uses the same mark plan for tactile patterns alongside color.

## 4. Check contrast where it is actually rendered

[FG081](apps/figcraft.tsv) · [PD077](apps/pdfcraft.tsv) · [DK013](apps/deckcraft.tsv) · [CA072](apps/craft-anything.tsv)

**Family gap — rendered evidence.** Pick a text object or a color pair. `appearance.evidence(target, bounds) → Foreground + Backdrop + Coverage + ColorProfile` grants scoped samples and the host's compositing context. The guest reports the worst supported sample with an anchor and a confidence explanation. Reading nearby text, browsing layers and editing styles remain separate rights.

[FigCraft](apps/figcraft.md) resolves layers, [DeckCraft](apps/deckcraft.md) resolves master styles, [PdfCraft](apps/pdfcraft.md) may have only flattened pixels and [Craft Anything](apps/craft-anything.md) may receive just two colors. A swatch check cannot certify a document. Put text over a gradient, hide a layer and repeat. Recompute the affected result. Where foreground separation is impossible, report insufficient evidence. Only offer a color patch on hosts with a real, editable target.

## 5. Check terminology without sending text anywhere

[WC018](apps/wordcraft.tsv) · [MA086](apps/mailcraft.tsv) · [NC065](apps/notecraft.tsv) · [CA024](apps/craft-anything.tsv)

**Adapter gap — legal text spans.** Choose a local terminology list and review matches in the selected content. `text.slice(scope, projection)` returns host-defined edit stops, language and protected spans. The guest matches terms and punctuation and emits `text.replace(anchor, expected, replacement, policy)` proposals. A dictionary bundled as data needs no external file grant.

[WordCraft](apps/wordcraft.md) preserves tracked changes and nested stories. [MailCraft](apps/mailcraft.md) limits the projection to drafted text, excluding quoted history, recipients and send authority. [NoteCraft](apps/notecraft.md) checks external revisions. [Craft Anything](apps/craft-anything.md) can supply owned prose but withhold edits to identifiers. Test a combining sequence and a concurrent edit. No split cluster, stale replacement or merged typing undo is acceptable. A user can retain read-only suggestions after declining edits.

## 6. Transfer motion between unlike clocks

[EC074](apps/effectcraft.tsv) · [AC075](apps/anicraft.tsv) · [LP033](apps/loopcraft.tsv)

**Family gap — curve interchange.** Capture one selected interval, inspect the normalized curve and apply it to another selection. `curve.capture(span) → Curve(knots, interpolation, units, domain)` reads only the chosen channel. Transfer the curve as data. `curve.fit(target, tolerance)` produces a preview and a separate proposal. No scripts, clocks or target handles travel with the preset.

[EffectCraft](apps/effectcraft.md) resolves key tangents in composition or layer time. [AniCraft](apps/anicraft.md) can bake a sampled ease. [LoopCraft](apps/loopcraft.md) quantizes onto one automation lane, with a host tempo map. Show fitting error and out-of-range overshoot. Reject an unrepresentable discontinuity instead of silently smoothing it. Reopen without the plugin and compare the baked curve at breakpoints and between them. A musician could shape a filter sweep with the timing of a hand-drawn bounce.

## 7. Make cues from sound

[FC014](apps/filmcraft.tsv) · [AC022](apps/anicraft.tsv) · [LP041](apps/loopcraft.tsv) · [SC031](apps/soundcraft.tsv)

**Family gap — offline analysis and target mapping.** Select an audio region, preview detected attacks with confidence and remove unwanted cues. `audio.pages(region, format)` grants only selected samples. The guest carries overlap across pages and returns sample-indexed `CueSet` data. The host maps cues to a separately chosen destination. No live audio callback, microphone or full-project grant is needed.

[FilmCraft](apps/filmcraft.md) maps source time through trims and speed changes. [AniCraft](apps/anicraft.md) can suggest pose boundaries, with no claim to infer dialogue phonemes from peaks. [LoopCraft](apps/loopcraft.md) proposes slice triggers in a pattern. [SoundCraft](apps/soundcraft.md) can target a marker ruler. Its `6d26c33` `crates/engine/src/cmd/event.rs::add_marker` can default to the current playhead, so the adapter must provide explicit positions. Split a transient at a page boundary, move the playhead and vary page size. Expect one cue at the same source sample. Colliding destination frames require an explicit merge policy.

## 8. Publish a review sheet or frame atlas

[LC030](apps/lightcraft.tsv) · [AC099](apps/anicraft.tsv) · [PC083](apps/photocraft.tsv)

**Kit gap — bounded collections of render leases.** Select photos, symbol frames or layers and choose a sheet size. `images.describe(selection)` yields ordered dimensions, optional pivots and opaque keys. The guest solves placement from metadata, then requests only the needed preview tiles. `output.stage(sheet, optionalIndex)` requires a user-approved destination only on export.

[LightCraft](apps/lightcraft.md) supplies developed previews without exposing originals or location metadata. [PhotoCraft](apps/photocraft.md) must specify isolated layers versus composited appearance. [AniCraft](apps/anicraft.md) needs frame order, trimming offsets and pivots. A review sheet can rotate a photo by policy. An atlas must preserve orientation or encode the rotation in its index. Vary tile order and memory pressure. The same placement must result and a canceled index must never be advertised as a complete atlas.

## 9. Export texture levels with channel meaning intact

[MC012](apps/materialcraft.tsv) · [TC022](apps/texturecraft.tsv) · [PC081](apps/photocraft.tsv)

**Family gap — typed maps and mip provenance.** Choose a profile, map channels and inspect a decoded preview. `map.level(resource, level, derivation)` reads scoped planes with dimensions, semantic role, precision and encoding. A common Wasm encoder streams one supported format into a staged sink. Expose only formats that fit memory and pass round-trip tests. No unrestricted native codec or raw device access is assumed.

[MaterialCraft](apps/materialcraft.md) may recook the graph at every level. [TextureCraft](apps/texturecraft.md) resolves channel semantics and distinct tile extents. [PhotoCraft](apps/photocraft.md) may only provide a base image to downsample. A request for fresh procedural levels must fail on that last host. Verify that normal vectors are renormalized, scalar masks avoid display transforms and unequal tile sizes never sample neighboring tiles. Include derivation in cache identity.

## 10. Produce personalized editions

[WC075](apps/wordcraft.tsv) · [DK062](apps/deckcraft.tsv) · [PD006](apps/pdfcraft.tsv) · [EC087](apps/effectcraft.tsv) · [DC015](apps/designcraft.tsv)

**Kit gap — bounded batches with independent outcomes.** Choose a template and local table, bind fields, preview one row and select a destination. `template.slots` and `table.project` authorize only designated fields. The guest produces typed per-row substitutions. The host creates disposable drafts, validates each result and publishes approved outputs with per-row receipts. The source template remains untouched. No send, server, macro or background folder access is needed.

[WordCraft](apps/wordcraft.md) and [DesignCraft](apps/designcraft.md) detect overflow after composition. [DeckCraft](apps/deckcraft.md) remaps reused slide IDs. [PdfCraft](apps/pdfcraft.md) checks form constraints and signed-document restrictions. [EffectCraft](apps/effectcraft.md) admits render jobs independently. Treat input cells as values even when they resemble commands. Fail row three after two publications. A retry must reconcile the two receipts, avoid overwriting outputs and disclose the partial result. A batch is never described as one undoable edit.

## 11. Arrange a sheet across print and fabrication hosts

[DC016](apps/designcraft.tsv) · [VC067](apps/vectorcraft.tsv) · [PD035](apps/pdfcraft.tsv) · [ST044](apps/stencilcraft.tsv) · [SO003](apps/solidcraft.tsv)

**Boundary — geometry proposals stop before execution.** Choose parts and a virtual sheet. `layout.inputs(selection)` provides approved 2D outlines, units, quantities, margins and placement constraints. The guest returns `SheetPlan(sourceKeys, transforms, side, residuals)`. Preview the arrangement and report unplaced pieces. No device, toolpath or machine authority is exposed.

[DesignCraft](apps/designcraft.md) and [PdfCraft](apps/pdfcraft.md) distinguish front and back, bleed and page order. [VectorCraft](apps/vectorcraft.md) uses artboard regions and mark dependencies. [StencilCraft](apps/stencilcraft.md) validates contours with its own layout model. [SolidCraft](apps/solidcraft.md) must derive approved planar outlines and preserve grain direction and occurrence identity. A box that fits after rotation can still violate a grain constraint. Reject the placement. After changing the source geometry, the previous plan must be stale. Approval to edit an artboard cannot trigger physical output.

## Recommended proof order

1. **Compare revisions and transfer motion.** These expose incorrect assumptions about one snapshot, stable identity, clock conversion and saved state before freezing the SDK.
2. **Make audio cues and export texture levels.** Use the same physical resource accounting and cancellation rules for paged samples and tiled planes. Check actual peak memory and output equivalence while changing chunk sizes.
3. **Produce personalized editions and arrange sheets.** Force the distinction between a reversible edit, a partially published batch and a host-only external action. A successful preview grants none of the subsequent rights.
4. **Run the remaining packages on at least two hosts each**, including one web host where supported. Remove a required operation and an optional grant independently. Confirm that only the affected contribution is disabled or reduced, with a visible explanation.
