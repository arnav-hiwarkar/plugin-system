# Native plugin SDK roadmap

**Recommendation** — Start with a developer preview built from matching editor and SDK revisions. Put twelve worked examples in front of artists. Promote a capability to stable only after an independent author can build a different example and the editor passes interruption, reopen and output checks. The version numbers below are planning milestones. No SDK version or editor release is certified by this document.

[Try the twelve examples](first-release.md) · [Capability register](capabilities.tsv) · [Independent author checks](conformance.md) · [Source checkpoints](ledger.md)

## How to read the plan

The [register](capabilities.tsv) gives every capability a stable ID, the current author boundary, a proposed decision milestone, an acceptance check and a source location. Filter on **gate** for the release discussion and **status** to see what still needs engineering. The gate is the earliest milestone at which to resolve that check. A gap can be deferred explicitly with a documented refusal, provided that its absence cannot cause data loss or silently change output.

| Status | What it means |
|---|---|
| wired | There is an authorable path in source for the stated scope. It still needs executable verification. |
| partial | A narrower path exists. The boundary column names the limitation. |
| host | An editor or Studio owns this behavior. A package cannot independently define it. |
| gap | No suitable author path was identified. |
| excluded | Outside this native SDK design. |

The source prefixes are [sdk](https://github.com/arnav-hiwarkar/plugin-system-sdk), [ec](https://github.com/arnav-hiwarkar/plugin-system-effectcraft), [fc](https://github.com/arnav-hiwarkar/plugin-system-filmcraft) and [pc](https://github.com/arnav-hiwarkar/plugin-system-photocraft). Read paths at the corresponding ledger checkpoint. A dash means there is no implementation to cite. The register assesses building blocks. [Artist workflows](workflows.tsv), [contribution types](types.tsv), [flagships](targets.tsv) and [site examples](sites.tsv) ask different questions. Their counts overlap and must never be added into a coverage score.

## Current engineering priorities

1. **Persistent procedural objects.** Store the accepted native result or an editor-readable recipe. Surface, Pattern and WindowSweep support explicit upgrades. A lathe needs a compatible shape and schema. A generated FilmCraft loop stores its settings and timing independently of the package. Verify old readers, manual edits, missing files and Undo separately for each type. There is no general registration API for arbitrary saved classes.
2. **Composable edits.** [Compile an ordered graph](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/feature/native-entries-1217/docs/compose.md) to a single tool. Studio can [review the ordered steps and convert them to an editable tool](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/feature/native-entries-1217/docs/studio-compose.md). PhotoCraft supports selection curves, channel arithmetic and masked finishing. FilmCraft supports pause cuts with optional reviewed notes. Tile → Cycle builds either an EffectCraft effect on a solid or a FilmCraft generated bin item. The graph has at most six nodes and five edges. Extra branches, cycles and unused operations must be refused. The compiled tool owns one consent boundary and one native edit. Studio and the CLI can [export the five supported tool shapes back to a graph](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/integration/native-1217/docs/compose.md#go-back-from-a-tool-to-editable-steps). Generated step names replace unavailable labels. Recompilation must reproduce the exact package bytes. Standalone Curves cannot safely imply a selection-only scope.
3. **Interactive controls.** Reuse typed panel sections and handles, numeric alternatives and resets. Authors can expose named colors with per-channel input and independent resets. Move settings explicitly with [exact-build presets](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/feature/native-entries-1217/docs/panel-preferences.md). Desktop presets use an explicitly chosen local JSON file. Loading shows the individual changes and leaves the project untouched until an approved edit. PhotoCraft can also save and load pressure strokes with an explicit file choice. An author cannot install a global input listener or replace the editor's window system.

The current SDK also includes bounded indexed expressions, selected GPU neighborhood operations, temporal tools, parametric geometry, and native audio and media operations. Further generalization of those five areas is deferred. Require a bounded CPU reference, typed ownership of inputs and saved output, and an executable verification plan before widening any of them.

## What an author can try

- [Fork a panel](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/feature/native-entries-1217/docs/fork-a-panel.md) to bind controls to a new ID. For a project check, [adapt CleanSlate](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/feature/native-entries-1217/docs/capabilities.md) and set a delivery pixel ceiling.
- [Export an editor profile](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/feature/native-entries-1217/docs/host-profiles.md) from the matching CLI. Check the same suite against that snapshot and a deliberately reduced profile. Check the entry decision and the saved editing reader independently. Missing reader information in an older snapshot leaves re-editing unconfirmed. A snapshot describes SDK support. A particular device, project or selection can still refuse the operation.
- Compare [two versions of one example](https://github.com/arnav-hiwarkar/plugin-system-sdk/tree/feature/native-entries-1217/examples/updates) with Studio or [craft-ext compare](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/feature/native-entries-1217/docs/compare.md). Try an update, a rollback through Undo and an offline reopen. Package updates preserve the existing kind. FilmCraft can separately migrate WindowSweep record v1 to v2 without altering transition timing.
- [Plan optical reads and damage](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/feature/native-entries-1217/docs/optical-regions.md) before measuring a stack. These queries expose bounds. Editor adoption of tiled rendering remains separate.

## 1.0 · Reliable everyday editing

**Artist outcome.** Choose a local package, see the correct editor command and eligible selection, review access, preview privately, apply once and reopen the result after removing the package. Start with First Light and one of Motion Desk, Cut Room or Print Lab. Keep specialist experiments in the developer gallery.

**Author outcome.** Start from a template with a new ID. Bind typed settings, verify a package against its editable source and see why each editor accepts or declines it. Use a suite for related tools with independent approval. Keep versioned recipe, card and tool readers data-only.

| Area | Required for the first supported set | Block or narrow the release if |
|---|---|---|
| Identity and updates | Recheck the exact reviewed entry, version and bytes. Keep edits and grants scoped to one live document and request. | A replacement file or stale picker can act on the new document. |
| Close and recovery | Cancel previews and auditions, discard temporary work, preserve accepted output and respect cancelled close prompts. | A late callback applies a change, writes a file, or discards another project's edits. |
| Editing | Show the planned inputs and writes. Stage the whole edit and offer one undo. Preserve native playback and exports. | An edit changes unrelated objects, loses alpha or silently skips a required operation. |
| Resources | Document ceilings per operation and refuse unsafe inputs before allocation. Keep a CPU reference for accelerated work. | A normal preview can exceed its budget, block close indefinitely or silently change color. |
| Distribution | Begin with local, explicitly selected files. Keep developer examples distinct from trusted distribution. | A digest is presented as proof of authorship or an update acquires access automatically. |

**Recovery drill.** Start a desktop editor with [inspection-only mode](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/feature/native-entries-1217/docs/safe-start.md). Confirm that the shared approval path is disabled while saved edits remain available. Cancel a quit prompt, then confirm a close with a preview in progress. The [native preview deadline](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/feature/native-entries-1217/docs/preview-limits.md) is cooperative. A blocked worker holds its slot until it actually exits.

Exercise every [featured package](first-release.md) in all advertised editors. Use the [baseline inventory](baseline.tsv) to check earlier bytes and supported behaviors. Release a matched revision list, compatibility reports and rollback instructions. Withhold affected packages when the checks fail. Public installer, signing and managed updates require separate verification.

## 1.1 · Better tools for authors and returning artists

- **Studio.** Fork a template, change a binding, use keyboard and numeric alternatives to handles, resize a short dock, save a workspace, reopen and pack. Keep package inputs, private workspaces and editor approvals separate. Give conditional and unsupported controls an explanation.
- **Reusable building blocks.** Author ordered graph nodes and pinned fragments. Validate input types, reject cycles and price the expanded graph before preview. Preserve the source alongside flattened packages so a recipient can edit a copy.
- **Recovery.** Start with EffectCraft Surface, FilmCraft WindowSweep and VoiceLift, and PhotoCraft MintIslands. Preserve native objects, state schema, package ID, version, digest and enough output identity to detect changed content. Identify a matching package through the selected library or file picker. Require a fresh preview and explicit approval to regenerate. Keep the edited object if the source is missing, newer or ambiguous.
- **Updates.** Keep side-by-side releases discoverable. Reject conflicting bytes under the same identity. Prove that a failed upgrade leaves the old native result and parameters untouched. A migration needs a named source schema, target schema, previewable diff and one undo. Until a migration exists, show the saved native result and decline incompatible editing.
- **Reliability.** Give authors actionable diagnostics for unsupported capabilities, oversized input and stale proposals. Studio and the CLI can stage, retire and restore [local copies](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/feature/native-entries-1217/docs/local-copies.md). Two reviewed worker failures or timeouts pause the exact build until deliberate reset or process exit. Public distribution still needs authenticated publishers, crash recovery and a rollback policy.

**Exit check.** An author outside the editor team should be able to build a custom-ID suite, explain each entry's permission and fallback, replace one member, and re-review it without affecting a sibling. Test on a second installation without the original author workspace.

### Saved results and their limits

These are source boundaries for the matched editors. A package digest identifies content. It cannot establish who authored it. Keep an unchanged project copy before testing a newer reader.

| Result | What remains without the package | What requires a fresh decision |
|---|---|---|
| [EffectCraft Surface](https://github.com/arnav-hiwarkar/plugin-system-effectcraft/blob/integration/native-1217/docs/plugin-surface.md) | Embedded vertices and triangles. Unsupported text, JSON object or array records survive up to 2 KiB. Larger records are discarded on open. | Regeneration needs the unchanged original mesh and exact package. Upgrade only to a higher compatible version with the same shape and record schema. |
| [EffectCraft Looping Texture](https://github.com/arnav-hiwarkar/plugin-system-effectcraft/blob/integration/native-1217/docs/plugins.md) | The effect keeps its recipe and Phase. Unreadable settings pass through the underlying layer. The inventory flags animated recipes as unchecked. | Edit Phase in Effect Controls. A native effect alone cannot identify its author package. |
| [FilmCraft WindowSweep](https://github.com/arnav-hiwarkar/plugin-system-filmcraft/blob/integration/native-1217/docs/wipe-plugins.md) | The native wipe and timing remain. The project still needs the original footage and sufficient handles. | A v1 record needs its original package to migrate to v2. Once at v2, a separate package upgrade can proceed without the prior file. |
| [FilmCraft audio](https://github.com/arnav-hiwarkar/plugin-system-filmcraft/blob/integration/native-1217/docs/audio-chain.md) | VoiceLift and Spectrum keep native clip processing. The source media and applicable trim checks must still pass. The optional edit record is limited to 512 bytes. | Restore the exact build and Wet setting for review. Preserve bypass and rack order. Explicit replacement and removal are separate decisions. |
| [FilmCraft generated loop](https://github.com/arnav-hiwarkar/plugin-system-filmcraft/blob/integration/native-1217/docs/loop-plugins.md) | A seekable bin item carries its motion settings and timing. | Creating another item requires a new bin choice and review. The generator does not add a new decoder API. |
| [PhotoCraft Pattern](https://github.com/arnav-hiwarkar/plugin-system-photocraft/blob/integration/native-1217/docs/plugins.md) | Native raster and four saved channels stay editable in the project. Layer XMP stores a recipe of up to 4 KiB. | Regenerate the original or explicitly compare a newer build. Changed outputs, duplicate layers or incompatible data block in-place recovery. |

A cancelled close should leave the same document and review usable. Successful replacement must retire the old owner before processing a picker answer, failed preview or completed private write. Perform the [two-project checks](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/integration/native-1217/docs/host-lifecycle.md) on each desktop platform before declaring support.

## 1.2 · Multi-step operations and expensive media

Choose workflows that combine typed steps. A suite groups entries. Running a suite never implies permission for all its members.

| Editor | First demanding example | Acceptance boundary |
|---|---|---|
| EffectCraft | PinFollow corrected tracking into Corner Pin or another layer's Position, Crosswind seek and bake, Surface regeneration | Approve each source and destination, preserve offsets and unrelated keys, refuse cycles and conflicting keys. Random seeks and linear playback must agree at the same seed. |
| FilmCraft | JoinNotes, WindowSweep, HalfStep, VoiceLift and RoomTone | Preview linked trims, optional caption remaps and selected marker changes as one edit. Reject transitions and stale bindings before commitment. Audition, seek, playback and final export must agree. |
| PhotoCraft | SoftProof, ProtectSkies, DayWindow and MintIslands | Combine a private matte, optional retouch and ordered native Curves. Preserve the selection and source. Refuse invalid channel names, changed material maps, profile ambiguity and oversized merges. |
| Shared | Read-only project checks and compatibility reports | Ask for metadata only, expose findings by native item, allow cancellation and leave the document and history unchanged. |

**Performance priorities.** Reuse immutable plans and overlapping approved frames. Invalidate on source identity, crop, time, settings, device or grant changes. Keep compatible GPU passes together, account for all live scratch, and compare against the CPU reference. Respect shot edges and trim boundaries even when a decoder supports prefetch. A slow cold seek and a warm cache hit need separate measurements. No speedup is established by source inspection.

**Exit check.** A third party must be able to vary the steps in a supported composition without an editor change. Reject conflicting targets and excess work before committing anything. Arbitrary command chains, new native object classes and new render backends require additional host design.

## After 1.2

| Milestone | Candidate additions | Prerequisite and reason to defer |
|---|---|---|
| 1.3 | More region queries, reusable masks, wider channel layouts, typed asset sources, batch reports, contextual actions and range-aware analysis | Demonstrate bounded input enumeration, per-source approval, partial failure reporting, reference rendering and migration fixtures before expanding scope. |
| 1.x maintenance | Add compatible controls and handlers behind new named capabilities, maintain older reader fixtures, retire obsolete examples with a replacement guide | Preserve old meanings and bytes. A removed optional feature must have an explicit fallback. A missing required operation must stop with an explanation. |
| 2.0 design review | General third-party media and custom typed object families, checkpointable simulation and incompatible graph or state changes | First prove safe persistence, offline playback, selective invalidation, bounded checkpoints, rollback and reopening in a reader without the new capability. Use a major release only for breaking contracts. |
| Outside scope | Foreign plugin runtimes, opaque binary loaders, unrestricted scripts, remote services and model execution | Keep native algorithms, typed adapters and local data exchange as the extension boundary. |

## How to add a capability

1. Write the smallest author example, a refusal case, and the expected saved result. If the operation already exists, use a different package ID and settings.
2. For a genuinely new operation, define the typed settings, validation, version, identities, exact read and write scope, cost and cancellation points. Add it to the shared registry. Advertise only editors with a working adapter.
3. Connect Studio and the CLI to one validator. Add an editor review that freezes inputs and checks them again before adoption. Keep new permissions off by default.
4. Add a positive fixture, a reduced-capability fixture, a stale-source case, and a save/reopen case without the package. Update the register and append exact evidence to the ledger. Keep incomplete hosts unavailable.
5. Verify before promotion. For each matched build record platform, adapter, package and sample hashes, settings, elapsed time, peak memory, fallback reason and resulting native state. Include the regressions and any remaining owner decision in release notes.
