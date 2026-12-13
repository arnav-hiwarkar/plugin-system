# App plans

13 December 2026 · Design through D196 · [Spine](../00-spine.md) · [Decisions](../decisions.md) · [Adapter](../adapter.md)

**22 planned hosts. None has passed an in-app proof of this design.** Start with
[EffectCraft](effectcraft.md) and take the same coverage package to [FilmCraft](filmcraft.md).
Then prove the [text pair](../roadmap.md#the-text-pair) in WordCraft and DesignCraft.
The [remaining 18 hosts](../roadmap.md#expand-by-reusable-behavior) each have a first
test, reviewer and recovery check. For each host, §1
identifies the source snapshot, §2 lists planned bindings and the final work packages describe the proofs still owed.
The [study index](../needs/README.md) maps hosts to their reference ecosystems. The launcher is outside this count.

## What can bind

An app names a slot, its kind and version, the extensions it serves and the level where it adds them. Match each
entry independently against the target's offer. A package can supply an eligible effect and an unavailable panel.
The [kind registry](../kinds.md) defines the contracts. The app plans supply the proposed host lists until adapters
generate `offers/<app>.<target>.json` for each build target (D27, D31, D95, D105). A desktop offer gives no
assurance about a browser build. In all tables “Same” refers to slot semantics. Apply the
[platform gates](../adapter.md#61-what-an-app-publishes) independently, including to file,
background, live audio and shader rows. For each slot, one implementation must qualify on every
required route within a compatible profile. A Wasm preview and a native export cannot complete
each other's evidence. Product grades describe proposed host workflows.
They imply no OS, browser, mobile or native-helper qualification.

| Level | Host obligation |
|---|---|
| Before L0 | Preserve unknown records through edit, save and recovery. Check the format before repair and refuse unsafe writes. Opening a document runs no plugin code. |
| L0 | Install a local package in the Plugins window with entries off. Register code-free assets through native libraries when enabled. |
| L1 | Run Processors through the host pipeline. Use the same driver for every output path, including cached, headless and final output. |
| L2 | Serve session entries such as commands, providers, views, tools, hooks and Jobs. Stage edits privately and reject stale replies. |
| L3 | Add the named Elements, panel extensions, user-selected replacements or reviewed transfers that this host offers. |

The first level that runs code supplies the headless runner (D29). Five hosts go from L0 to L2 directly.
A level alone never qualifies a kind. The kit owns the gate, runtime and shared UI. The app owns document meaning,
undo, scheduling and output routes. [Adapter §9](../adapter.md#9-shared-changes-made-once-in-craft-libs) lists the
shared library changes. The gate refuses network, local services and device access in the core (D67, D69).

## Host dependencies and proofs still owed

**Local** means the plan revision matches the current checkout here. All twelve matched.
**Study** marks ten plans first based on earlier observations. The
[pass 20 comparison](provenance.md#pass-20-source-comparison) verifies 12 study commits across
nine of those hosts. LoopCraft remains unverified. The [publishing review](../needs/checks/publishing-contract.md#pinned-source-checks)
checks six hosts in detail. Check pins, readers and writers again before implementation.
WordCraft is read-only. The [lock review](../research/delivery-review.md#host-lock-inventory)
covers 24 snapshots for 21 hosts and recovers selected LightCraft and PdfCraft UI files.
Use the [effective target](../adapter.md#61-what-an-app-publishes) for every displayed level.
No source revision or lock proves a working slot.

Levels below refer to §2 of each chapter. The third column gives representative bindings. Each proof requires
the actual app. Follow the [roadmap](../roadmap.md) for the cross-app sequence.

### Motion, video and animation

| Plan and revision | Levels | Example bindings | Dependency and first proof |
|---|---|---|---|
| [EffectCraft](effectcraft.md) · Local `c365cc90aa69` | L0–L3 | Layer `raster.effect`, `motion.modifier`, `expr.function` | Gate schema 3 before saving. Check install and separate entry approvals, then key and undo the masked float glow (EC006). Break one tile and detect it in the viewer, CLI, still and queue. |
| [FilmCraft](filmcraft.md) · Local `05825bc05f5a` | L0–L3 | Clip and adjustment `raster.effect`, `raster.transition`, `audio.effect` | After EffectCraft §9 steps 1–4, match both package and module digests with fresh app grants. Gate schema 23 and folder layout 3. Check FC064 on two placements across reverse seek, undo, reopen, proxy and export. Refuse a transition missing a required frame. |
| [AniCraft](anicraft.md) · Local `3466648aa806` | L0–L3 | Sampled `expr.function`, `command`, `io.exporter` | Gate version 7. Apply an ease (AC075), remove its package and compare every inbetween. Verify an edit to one exposure leaves its sibling unchanged. Prove command, frame-action, export and ease replacements before removing the loader. |

In both video editors [swap the writer's input](../adapter.md#what-reached-the-writer)
after two successful dispatches. Reject the stale plane before publication. Revoke before
[broker handoff](../permissions.md#output) and require unchanged files. Revoke after it
and require recovery of the admitted set, even after uninstall. Stop subsequent items.

### Images, paths and materials

| Plan and revision | Levels | Example bindings | Dependency and first proof |
|---|---|---|---|
| [PhotoCraft](photocraft.md) · Local `6f2c920b2f23` | L0–L3 | Smart-filter `raster.effect`, `paint.brush` | Gate the v2 manifest. Compare ported invert with the existing filter across modes, masks and tile edges before removal. After the text pair, reuse E8 and test missing-filter export separately from the Lumen port. |
| [LightCraft](lightcraft.md) · Local `97d2fe48064c` | L0–L3 | Develop `raster.effect`, `color.transform`, `io.exporter` | Unify four craft-libs pins and protect format 18 before L0. Make `Op::Batch` atomic and fail its middle operation. Compare scene-stage glow at preview and full size. |
| [VectorCraft](vectorcraft.md) · Local `98524ed58d7e` | L0–L3 | `vector.effect`, `vector.generator`, painted `raster.effect` | Round-trip the path representation shared with FigCraft and EffectCraft. Check painted glow at two resolutions, v4 record retention and live offset fallback. Prove example parity before loader removal. |
| [FigCraft](figcraft.md) · Local `3edf3755897f` | L0–L3 | Layer `raster.effect`, `doc.checker`, `element.widget` | Preserve v1 and v2 data. Compare desktop and browser glow. Merge two votes and show an accurate host tally or visibly stale custom art to an inert peer. Exclude private simultaneous reveal (D112). |
| [MaterialCraft](materialcraft.md) · Local `66008fcf601f` | L0–L3 | `material.node`, `expr.function`, `mesh.effect` | Qualify a single UI type identity and gate archive layout 2. Run a seeded node in two child graphs. Corrupt one output and require UI, CLI and export to reject that branch. |
| [TextureCraft](texturecraft.md) · Local `9db7c11ba5a5` | L0–L3 | `paint.brush`, `material.node`, `raster.blend` | Detect v5 before recovery. Replay a stitch across unequal tiles, revoke before release and check cancellation leaves pixels unchanged. Reuse MaterialCraft's first node package. |

### Audio

| Plan and revision | Levels | Example bindings | Dependency and first proof |
|---|---|---|---|
| [SoundCraft](soundcraft.md) · Local `6d26c3317e52` | L0–L2 | `audio.effect`, `audio.instrument`, `note.effect` | Gate session v4 and the bundle reader. Detect a wrong sample, then exercise an automated keyed EQ across track, clip and master. Check latency, tails and offline output. |
| [LoopCraft](loopcraft.md) · Study `ecb7062f08ea` | L0–L2 | Channel `audio.instrument`, mixer `audio.effect`, `note.effect` | Protect built-in render fingerprints, verify the project gate and qualify the shared UI stack. Reuse SoundCraft's driver, captures and package bytes on rack, pattern and mixer paths. |

Neither audio offer lists L3. SoundCraft keeps Clips body replacement outside the L2 offer.
Adapter size estimates for L3 do not establish bindings. For every live audio host, D109–110 and D120–122
govern the [timing and streaming proofs](../needs/audio-proof.md#5-the-proof-set). Keep authorized valid
late output for an open destination.
Test a missed helper block, a trap and a stop separately. Measure stream misses and verify offline renders wait.

### Publishing, documents and local tools

| Plan and revision | Levels | Example bindings | Dependency and first proof |
|---|---|---|---|
| [DesignCraft](designcraft.md) · Local `3352c3c78dcb` | L0–L3 | Object `raster.effect`, story `text.checker`, `io.exporter` | Preserve v5/v6 records and isolate failing edits before reflow. Compare glow on screen and in PDF, then test the WordCraft checker across threaded frames. |
| [WordCraft](wordcraft.md) · Local `286aa1442625` | L0, L2, L3 | `text.checker`, `text.completion`, `element.field` | Use a writable fork. Preserve unknown parts and range identities. Run the same checker bytes in DesignCraft, dismiss without change, accept one tracked correction and undo it. Refuse stale completion. |
| [DeckCraft](deckcraft.md) · Study `720c81d951b5` | L0–L3 | Slide `raster.effect`, `raster.transition`, `element.chart` | Prove the old reader refuses the new container. Compare glow across editor, show and export. Blank and revisit without disclosing presenter notes. |
| [PdfCraft](pdfcraft.md) · Study `4ba163843b92` | L0, L2, L3 | `doc.checker`, `job`, `element.object` | Bind sidecars to the right document without altering signed bytes. Reject an invalid last bookmark with zero edits. Compare sheet sides, explicit blanks and protection with DesignCraft. |
| [GridCraft](gridcraft.md) · Study `a13d6261ae65` | L0–L3 | `table.function`, `data.connector`, `element.chart` | Keep cached formulas inert on open. Wire the calculation graph and test mixed blanks, errors, a blocked spill and an obsolete asynchronous reply. |
| [MailCraft](mailcraft.md) · Study `14cad0f656b3` (UI), `81be7e70` (domain) | L0, L2, L3 | `text.checker`, `hook.check`, `ui.panel` | Qualify Craft UI. Prove that local proofing never changes a sync payload. Keep hidden recipients private. Refuse Send. |
| [NoteCraft](notecraft.md) · Study `ca0ba582abab` | L0, L2, L3 | `text.checker`, `io.importer`, `element.field` | Recover a multi-file edit without overwriting a sync client's third version. Reuse the checker on HTML and Markdown and reject stale findings after external edits. |
| [Craft Anything](craft-anything.md) · Study `46ed8278a5bf` | L0, L2, L3 | `doc.checker`, `hook.check`, `ui.panel` | Keep project tools' authority separate. Compare a README check across desktop, headless and rebuild. Missing or truncated evidence must never pass. Test rollback of staged files separately from document undo. |

In both writing hosts test the same [clipped selection](../research/final-challenge.md#a-word-at-a-cut).
Selecting the first seven bytes of “the theater” must offer no deletion. In a complete
“the the” paragraph, moving the selection away and back must invalidate a pending fix.

### Drawing and fabrication

| Plan and revision | Levels | Example bindings | Dependency and first proof |
|---|---|---|---|
| [CADCraft](cadcraft.md) · Study `47d9d01f98f5`, later `3a0d1da22ca2` | L0–L3 | `vector.generator`, `geometry.snap`, `command` | Audit readers. Keep inserted hatches after library removal. Compare plotted and preview geometry, then reject a stale snap on command replay. No v1 `cad.feature` slot (D100). |
| [SolidCraft](solidcraft.md) · Study `3c7e5fd00a85`, later `0e0826f7b78c` | L0–L3 | `cad.feature`, `mesh.effect`, `io.exporter` | Qualify the vendored UI and prevent dual activation. Rebuild a gear and compare dependent names and exact geometry. Block dependent regeneration and exact export when its entry is missing. |
| [StencilCraft](stencilcraft.md) · Study `de655a65dd66` | L0–L3 | `vector.effect`, `doc.checker`, `io.exporter` | Separate print fills from cut contours. Reuse VectorCraft's offset and SolidCraft's planar nesting fixtures. Compare units and winding across preview, print and CLI. Verify failed sheet export reaches no device queue. |

## Checked product workflows

The [needs studies](../needs/README.md) examined 332 product rows. A row can describe one workflow, a product
family or part of a product. The [independent checks](../needs/GAPS.md) assessed the earlier design and found
46 buildable, 197 with a stated loss and 89 blocked. The [pass 20 audit](../needs/checks/coverage.md) matched
**all 332 study IDs** to the plans. Seven earlier buildable claims lose part of the studied workflow.
The following grades were counted at D182 and remain unchanged through D196. No host has demonstrated them in a running app.

- **Buildable** means the plan names contracts for the studied workflow.
- **Loss** means the chapter identifies a missing part of that workflow.
- **Blocked** means the defining action remains unavailable.

These counts say nothing about installed packages, measured performance or product compatibility. Use each plan's
§8 for its reasons, or §9 for audio. Count the final verdict per study ID, expanding grouped IDs.
Craft Anything has no graded study. Its inventory still has 100 proposed tests.

| Study and app | IDs | Rows assessed | Buildable | Loss | Blocked |
|---|---|---:|---:|---:|---:|
| [EffectCraft render](../needs/checks/ae-render.md) | P01–P28 | 28 | 11 | 17 | 0 |
| [EffectCraft session](../needs/checks/ae-session.md) | 1–28 | 28 | 5 | 18 | 5 |
| [FilmCraft](../needs/checks/film.md) | P01–P30 | 30 | 8 | 20 | 2 |
| [PhotoCraft](../needs/checks/photo-contract.md#product-decisions) | 3.1–3.28 | 28 | 4 | 22 | 2 |
| [LightCraft](../needs/checks/photo-contract.md#product-decisions) | 1–28 | 28 | 5 | 18 | 5 |
| [VectorCraft](../needs/checks/design-contract.md#vectorcraft-products) | T01–T18 | 18 | 4 | 11 | 3 |
| [FigCraft](../needs/checks/design-contract.md) | T19–T35 | 17 | 1 | 10 | 6 |
| [MaterialCraft](../needs/checks/material-texture-ani.md) | M1–M10 | 10 | 4 | 4 | 2 |
| [TextureCraft](../needs/checks/material-texture-ani.md) | T1–T10 | 10 | 5 | 3 | 2 |
| [AniCraft](../needs/checks/material-texture-ani.md) | A1–A10 | 10 | 5 | 5 | 0 |
| [SoundCraft and LoopCraft](../needs/checks/audio-contract.md) | 01–30 shared | 30 | 8 | 17 | 5 |
| [DesignCraft](../needs/checks/design-contract.md#designcraft-products) | D1–D12 | 12 | 0 | 11 | 1 |
| [DeckCraft](../needs/checks/publishing-contract.md) | K1–K9 | 9 | 0 | 4 | 5 |
| [PdfCraft](../needs/checks/publishing-contract.md) | P1–P8 | 8 | 0 | 8 | 0 |
| [WordCraft](../needs/checks/office-contract.md) | W1–W10 | 10 | 1 | 4 | 5 |
| [GridCraft](../needs/checks/office-contract.md) | G1–G10 | 10 | 0 | 9 | 1 |
| [MailCraft](../needs/checks/publishing-contract.md) | M1–M6 | 6 | 0 | 1 | 5 |
| [NoteCraft](../needs/checks/publishing-contract.md) | N1–N10 | 10 | 2 | 8 | 0 |
| [Craft Anything](../needs/checks/publishing-contract.md#project-tools) | No original study rows | 0 | — | — | — |
| [CADCraft](../needs/checks/cad-fab.md) | A01–A10 | 10 | 2 | 8 | 0 |
| [SolidCraft](../needs/checks/geometry-contract.md) | S01–S11 | 11 | 1 | 9 | 1 |
| [StencilCraft](../needs/checks/cad-fab.md) | T01–T09 | 9 | 6 | 0 | 3 |
| **Distinct current rows** | | **332** | **72** | **207** | **53** |

[EffectCraft](effectcraft.md#checked-product-rows-after-revision-2) now has 16 buildable, 35 with
loss and five blocked across its two studies. [FilmCraft](filmcraft.md#checked-product-rows-after-revision-2)
lists all 30 rows in one table. Use the last arrow for PhotoCraft, LightCraft, VectorCraft and FigCraft.
The [recount](../needs/checks/coverage.md#product-join) gives the original and revised totals,
the changed IDs and the checks that would justify restoring credit.

Both audio chapters assess the same 30 IDs. The [audio study](../needs/audio.md) tags 19 for SoundCraft
(4 buildable, 14 with loss, 1 blocked) and 13 for LoopCraft (3, 8, 2). Nine have both tags (1, 8, 0).
Seven additional rows have neither tag (2, 3, 2). Count the overlap once and include those seven once.

## Editor operations and inventory evidence

An operation grade asks what an author can request through a public contract. The
[operation audit](../needs/checks/coverage.md#operation-recount) checks the IDs, corrections and
evidence for each series. A complete route remains a design claim. Keep the series separate.

| Host and operation review | Tasks | Complete | Partial | Missing | Excluded |
|---|---:|---:|---:|---:|---:|
| [EffectCraft motion](../needs/checks/motion-contract.md) | 234 | 225 | 2 | 0 | 7 |
| [FigCraft design and whiteboard](../needs/checks/design-contract.md) | 311 | 107 | 84 | 66 | 54 |
| [PhotoCraft image editing](../needs/checks/photo-contract.md) | 361 | 196 | 88 | 61 | 16 |
| [GridCraft spreadsheet](../needs/checks/office-contract.md) | 131 | 52 | 50 | 23 | 6 |
| [WordCraft word processing](../needs/checks/office-contract.md) | 112 | 46 | 44 | 17 | 5 |

The [earlier inventory](../needs/workflows.md) contains 2,300 IDs across 23 lists. All have
individual proposed tests, including the [300 audio workflows](../needs/checks/audio-workflows.md).
The underlying audio study still has [34 direct tags and 266 grouped IDs](../needs/checks/coverage.md#inventory-join).
FC079 can test subtitle burn-in while FilmCraft P27 still lacks a
safe-area report. The [141 API requirements](../research/api-scope.md#checks-run) form another sample.

## Where the design still needs work

- The [video checks](../needs/checks/video-contract.md) give discriminating fixtures for the three
  hosts. Verify the same graph in both editors, audio-edge transitions in FilmCraft and the missing
  legacy Test Movie actions in AniCraft before claiming those replacements.
- For [design hosts](../needs/checks/design-contract.md) qualify disconnected recovery, public votes,
  inline flow preview, the six directed transfers, pressure profiles and keyed range refresh.
- **Craft Anything** has [two limited comparisons](../needs/checks/publishing-contract.md#project-tools).
  A dedicated graded product study remains open. The note workflows belong to NoteCraft.
- The [geometry review](../needs/checks/geometry-contract.md) applies D111–113 and D124–126 to 68 rows.
  VectorCraft T03 and T04 retain losses. SolidCraft S08 and S09 gain partial routes for scoped sensitivity
  and static bodies. A qualified decoder is still required for any named format.
- The [inference review](../needs/checks/model-contract.md) applies D123 to D114. Eighteen host
  plans propose the service. None has qualified a graph on a target. Reassess each product against its
  full workflow, including preprocessing, model availability and the cost of producing editable results.
- The [18 suite recommendations](../decisions.md#left-for-the-owner) remain provisional.
  See the local proposals for [LightCraft catalogue upgrades](lightcraft.md#10-risks-and-open-questions),
  [PhotoCraft baked output](photocraft.md#10-risks-and-open-questions),
  [VectorCraft cutover](vectorcraft.md#10-risks-and-open-questions) and
  [FigCraft private choices](figcraft.md#10-risks-and-open-questions).

Before retiring a loader, demonstrate each replacement on a pinned app and kit. Record the app and kit revisions,
target offer, package digest, runtime, platform and observed results, including failures. Check that old files retain
unavailable data and that the retired path cannot execute. A shared test package still needs a receipt in every host.
