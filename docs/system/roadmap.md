# Getting the first package through two editors

This is the implementation order for API 4. All gates are pending. The [migration ledger](migration.md)
lists files and tests by step number. Those numbers identify work. The dependencies below decide what
can start in parallel and what has to pass first. Within an app use its [host plan](apps/README.md).
A step is complete only for the targets and paths named in its evidence.

## Who owns each change

| Owner | Build once | Boundary an independent checker exercises |
|---|---|---|
| Kit in `plugins-craft-extensions` | Wire registry, Rust SDK, descriptor extraction, loader, engines, authority gate, typed drivers, parameter model, host UI, compute and tools | A new kind cannot require a new package reader, permission bypass, raw app command tunnel or UI toolkit dependency in a guest |
| Shared library in `plugins-craft-libs` | Generic record preservation and format gates, trusted input origin, Craft UI slots and lifecycle, generic gestures and accessibility | Two apps with different dependency pins use one source. Verify the resolved types in each dependency graph and require the old reader to refuse unsafe writes |
| Each writable app mirror | Adapter, actual document semantics, undo, source identity, render or evaluation graph, native writers, shell and headless driver | The same package, operation and failure use the same gate on every app path. A new native domain operation belongs to that app |
| Reference author and independent verifier | Port examples from the [archive](../redesign/BASELINES.md), derive expected outputs independently and record exceptions | Install the exact artifact in clean profiles. Deliberately route one consumer around the driver and require the check to detect it |
| Planning repository | Decisions, studies, coverage, dependencies, acceptance criteria and evidence pointers | Reconcile every changed contract across wire, SDK, drivers, offers, fixtures and user-visible errors |

Keep the catalogue and signing work separate. Host download feeds the same verifier as Install file.
Local development needs only file install. Replace existing host download behavior before retiring it. Use only writable project branches for implementation.
WordCraft's current checkout is a read-only reference. Its adapter needs a writable fork before changes.

## First dependency graph

| Gate | Depends on | Work and exit test |
|---|---|---|
| Baselines | Captured [revisions](../redesign/BASELINES.md) | Record resolved app, library and UI revisions. Inventory every existing loader, automatic activation path, saved field and output consumer. Build a known-good native-only reference and an intentionally wrong result for each proof. Record pre-existing failures. |
| Wire and package | Baselines | Kit steps 1–8. From one typed descriptor generate wire, SDK and inspector data. Pack twice, compare content identities, inspect with zero execution, refuse an invalid member and run a bounded guarded guest. Prove cancellation during initialization and cleanup. Retain charges through unwind and recover pool capacity. Exercise authenticated immutable cache hits, changes during load and the no-disk-reuse path (D115–116). |
| Reader safety | Baselines | Start step 15 and each host's §9 reader prerequisites immediately. Preserve an unknown placement through unrelated edits, undo, recovery and all writers. Run [R01–R08 and applicable save cuts](research/persistence-review.md#acceptance-matrix) including old cleanup and recovery. A failed gate blocks even L0. |
| Attachment | Driver controls E0, reader investigation D-read and FilmCraft route inventory R alongside one another | Step 13 (A) attaches a private Rust operation to an EC layer, FC clip and FC adjustment before running a guest in either app. Fail on unchanged pixels, a skipped tile, stale output, wrong mask position and missing dependencies. Check over black and white. |
| Trust and UI foundation | Baselines | Exercise trusted actions, keyboard and assistive input on the exact framework revisions. Exclude injected app automation. Demonstrate a persistent dock key, safe detach, built-in recovery and a private preview. This precedes exposing an approval action. |
| Local installation | Wire and package, reader safety, attachment, trust and UI foundation | Steps 9–12 and the install/consent portion of step 23. Install off, reopen, enable the pure entry separately, deny the panel and verify an unsupported sibling remains inert. Change authority between request and completion. Prove that no pending result then publishes. Repeat across sibling entries, documents, projections and grant generations. A private marker must never appear in a weaker context, even with one package mailbox (D117). |
| Editable placement | Attachment and reader safety per host | Prove typed writers D-write and private generated-inspector drafts B5-core before the first edit. Cancel leaves autosave and history unchanged. Prove state-only undo, complete lane conversion and failure rollback with U01–U05 before offering upgrade. B0 renderer and B1 trusted input precede any approval. |
| EffectCraft | Local installation and editable placement | [EffectCraft §9](apps/effectcraft.md) packages 1–4, steps 14–17 and the paired fixture in 19. Exercise E1–E8. Qualify acceleration (18) separately. Withhold L1 until all applicable sinks pass. Freeze the E8 bytes and expected vectors. |
| Motion and custom UI | EffectCraft | Steps 20–23. Add a rig, keys and an expression, then a bound custom page. Reject a bad last edit with zero partial writes. Cancel the page during autosave. Restore a replaced panel after a failure. Exercise a tool and panel using separate authorities and one scoped record. |
| FilmCraft | E8 and FilmCraft's own reader, draft, writer and trust gates | Step 24 first half, F0–F5. Verify [FilmCraft §9](apps/filmcraft.md) packages 1–4 including flat and folder history, a second placement and independent grants. Custom pages and motion can proceed independently. Qualify the first transition separately after F5. |
| PhotoCraft | FilmCraft | Step 24 second half. Reuse the glow on a masked smart filter. Check tile halos and non-RGB refusal or a declared compatible path. Missing code must not silently flatten a document or change export. |
| Further author proofs | Shared features qualified in the first pair | Steps 25–35 cover guarded shader work, tools, the other archived packages, author fixtures, browser and native qualification. Run browser and helper checks by target. A platform failure withdraws only affected offers. |
| Host download | Local installation | Step 36. Check failure and cancellation on host-owned downloads, compare file and download verification, and prove no guest obtains a network capability. Required before replacing the existing library. |
| Cutover | App-specific replacement evidence and step 36 where replacing a download route | Steps 37–38 and 40. Prove parity for each replaced behavior, disable the old dispatch at the source, remove obsolete activation and rescan paths and reopen historical projects. Preserve non-plugin scripting and inert records. No dual live system. |

### What the video comparison must show

Use the [paired queue](../redesign/pair/queue.md) for E0–E8 and F0–F5 fixtures. The API 4 contracts
govern execution. [Component tests](../redesign/pair/experiments.md) found two typed serializers
dropping unfamiliar fields and two placements dropping zero-alpha radiance. The test ZIP held an
**emission** kernel, with 105 checked dispatches per engine. Only scratch arithmetic exercised
**coverage** through those placements. Keep separate identities for that ZIP, the SDK example,
the [coverage fixture](../redesign/pair/README.md#coverage-fixture-v1) and the archival port.

Run the coverage graph first. In [126 paired scalar trials](../redesign/pair/cost.md), median elapsed
ratios to direct native were 1.015 for a fixed host plan and 8.317 for guest pixels. Those trials kept
alpha unchanged, with fuel and no SIMD. Retest both paths with D115 guards. Require separate dispatch,
numerical and timing receipts. Neither those trials nor the [SIMD kernel](research/engine-perf.md)
qualify editor latency. See the [recount and source pins](needs/checks/video-contract.md).

Use the same `.craftplugin`, module and entry schema in both apps. Freeze archive, content and module
digests, pins, settings, layouts, denials and reference planes after E8. For the first test fix radius
to a one-sample box at every delivered scale, zero outside, fixed output extent and a tagged linear
Rec.709 D65 working grid. Refuse emission at admission. Over opaque white the lit neighbor becomes
`(1,0.5,0.5,1)`. Place an unaffected sentinel above the FC adjustment and two moving sources below.
Compare effect planes directly and each decoded export to its own color and codec oracle. Reopen the
affected EC proof and repeat both consumers after a kit change. A host-specific rebuild fails F5. Test [preset exchange](research/persistence-review.md#a-preset-in-the-second-host)
separately once both hosts offer animated presets. The paired glow alone proves no project interchange.

Match the delivered grid, premultiplied
linear color, sample time, mask and edge condition. Keep a distinct exercise for the app's ordinary color
and quantization rules. An incompatible delivery must produce the declared conversion or refusal.
At threshold 1, radius one delivered sample and strength 0.5, the central red impulse `(10,0,0,1)` in a
clear surround must give `(10.5,0,0,1)` at the center and `(0.5,0,0,0.5)` in the adjacent sample.
Check this against an independent oracle. A matching file hash establishes identity only.

Run a distinct custom SIMD entry against the same oracle before measuring. Exercise EffectCraft preview, CLI, still, render
queue and direct encode. Exercise FilmCraft clips, adjustments, proxies, nested and multicam sources,
monitor and both off-screen export branches. A cache hit must name the exact dependencies. Replace a
package on disk, change an upstream key, revoke between frames, fail one tile and remove a dependency of
only the second placement. Require an accurate diagnostic at the affected placement and no partial final
output. See the [path checks](../redesign/pair/checks.md) and [format study](../redesign/pair/formats.md).

Use the [comparison fixtures](research/performance-review.md#comparison-fixtures) at each
available sink. Keep a matched direct reference, a validated plan and a custom kernel separate.
Compare fresh authority, steady use and pressure. Require the [paired evidence](compute.md#comparison-protocol)
before reporting a regression. Kernel studies alone confer no host qualification.

### How to decide whether the first design generalizes

- **Second editor.** If the author needs an application branch for the glow math, inspect the typed input
  and grid definitions before extending the SDK. An editor's choice of effect position remains local.
- **Second domain.** After E8 and the draft gate, step 39 can proceed alongside FilmCraft.
  Require both the video and text comparisons before generalizing. Run the same
  [repeated-word checker](sdk-examples.md#f-doubled-words-a-textchecker-with-a-fix)
  in WordCraft and DesignCraft. Verify retained runs, exact anchors, trusted review, dismissal and a
  single undo. Exercise story boundaries, split styles and protected text. Switch documents before
  acceptance. Test a coupled tracked move separately from the proposed spelling fix.
- **Second audience.** Mount the same UI on the editor and a projected display. Deny private input in the
  public binding. Drop a pending response after rebind and recover the original panel after a crash.
- **Second implementation.** Before adding another kind, try a different combination of existing operations,
  extension offers and slots. If the semantic invariant is genuinely new, state the author input, target,
  output, refusal, persistence and two host proofs. Record any single-host exception in the decision log.

## Expand by reusable behavior

Begin repository inspection and format checks independently. Bind an entry only after its own host prerequisites
pass. Each row links to the changes, examples and negative cases for that host. Explicitly recheck study-only
source claims in [the revision ledger](apps/provenance.md).

| Shared work | Hosts and the independent second check |
|---|---|
| Time, expression evaluation and sampled state | [EffectCraft](apps/effectcraft.md) proves cold seek versus sequential history. [FilmCraft](apps/filmcraft.md) checks retiming and both sides of a cut. [AniCraft](apps/anicraft.md) checks symbol instances, undo and published playback separately. |
| Raster and raw inputs | [PhotoCraft](apps/photocraft.md) proves editable content. [LightCraft](apps/lightcraft.md) checks the same glow at a declared develop stage and a batch that fails halfway. |
| Text and publishing | [WordCraft](apps/wordcraft.md) and [DesignCraft](apps/designcraft.md) lead. Reverse the recipient order and check each [letter](apps/wordcraft.md#one-letter-per-record) against its frozen row, including the header. [MailCraft](apps/mailcraft.md) forbids sending and hidden recipients. [NoteCraft](apps/notecraft.md) invalidates stale findings on a sync edit. [PdfCraft](apps/pdfcraft.md) proves signed-byte preservation, sidecar detachment and sanitized release. |
| Data, graphics and presentation | [GridCraft](apps/gridcraft.md) checks formula recalculation, spills and delayed replies. Replay [private trials](document-api.md#private-formula-trials) in manual mode and verify that only approved variables change. [DeckCraft](apps/deckcraft.md) takes the shared chart only when series bindings match. [FigCraft](apps/figcraft.md) shares the icon picker and public poll with DeckCraft. Qualify private and public state separately. |
| Curves and production | [VectorCraft](apps/vectorcraft.md) proves path edits and live painted effects. [CADCraft](apps/cadcraft.md) checks exact units and snap generations. [SolidCraft](apps/solidcraft.md) validates imported solids. [StencilCraft](apps/stencilcraft.md) compares the nesting plan with a native preview. Hardware dispatch remains with the host. |
| Graphs, texture and tools | [MaterialCraft](apps/materialcraft.md) checks deterministic node output and invalidation. [TextureCraft](apps/texturecraft.md) reuses a node, then proves tile seams, preemption and brush cancellation. |
| Audio | [SoundCraft](apps/soundcraft.md) and [LoopCraft](apps/loopcraft.md) run the same gain and note cases. Require a full block schedule, latency alignment, late-block retention, overload and disk reporting, bounded arm and offline equivalence before adding instruments. Gate foreign retirement on [inert round trips and prior readers](research/platform-review.md#foreign-records). Keep the excluded workflows visible. |
| Project tools | [Craft Anything](apps/craft-anything.md) checks local analysis and reviewed generation. An unexecuted check must remain visibly unexecuted. |

Use the [pass 13 checks](needs/checks/publishing-contract.md) before exposing the remaining
document slots. Prove old deck refusal, audience separation, matched booklet sides and
verified scan output. Compare planned sync payloads before and after local draft edits.
Preserve a competing external notebook generation. Require a complete project check roster
even when a required entry cannot load.

### Design host dependencies

Use the [pass 10 fixtures](needs/checks/design-contract.md) in this order. At L2 prove isolated
FigCraft drafts and player state, VectorCraft part selection and width preservation, and DesignCraft
story and row identities. Prove a failed last record leaves the previous edition intact. At L3
test public choice only after verified editor continuity, ordered recovery and stale fallback handling
work on a peer without the package. Keep private voting excluded. For static paths verify each
direction separately after both native readers preserve closure and both hosts can confirm one
release. File exchange, a working clipboard and a receiver screenshot cannot qualify that route.

### Photo host dependencies

Use the [pass 11 checks](needs/checks/photo-contract.md#bounded-checks) before offering each route.
At L1 compare a nonlinear masked stack against one cumulative mix in PhotoCraft. Compare cropped
and full sensor samples on each host and withhold a point that cannot expose its calibration or
balance state. Verify encoder and decoder drain independently. Qualify each model and device
separately from the codec. At L2 detach one shared source, change the other during review and
check that a rejected commit preserves both. In LightCraft interrupt delivery between verified
publication and stack adoption. Retry against a reordered version list and require one file and
one import. Keep an unattached file visible when the catalogue commit fails.

## Evidence required to advance

For each feature, attach the exact app, library and kit revisions, resolved offer and target, package and
entry identities, fixture inputs, runtime and device, reference outputs and tolerances, observed outputs,
negative control, resource and latency data, recovery state and outstanding exclusions. Record the failing
stage when a test cannot run. Distinguish **planned**, **source checked**, **component exercised**, **app
verified** and **qualified on a named target**. A test of a same-named built-in or a skipped backend earns no
plugin evidence. A second reviewer should be able to change the expected pixel, grant or saved ID and see
the gate fail for the right reason.
