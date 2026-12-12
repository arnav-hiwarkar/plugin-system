# PhotoCraft plugin research

[100 Photoshop and related workflows](photocraft.tsv) · PC001–PC100 · 2026-12-12

**The first PhotoCraft proof should be a nondestructive filter on a smart object.** Make the same package work from a dialog, a recorded action, a headless batch and a web build. Reopen the project with the plugin removed, then with a different build. This exercises targeting, color, identity, permissions, cache invalidation and undo in one small feature.

## 1. Evidence and scope

I checked the application sources against `plugins-photocraft` at Storytold main `6f2c920b2f23cf8875bc81f5ac4932076c304ef0`. This is 8,253 commits beyond the original study's mirror at `6f6225b73`. The plugin crate's source, plugin command module and menu module were unchanged between those commits. The surrounding command admission, smart-filter rendering, history, paint and document code changed. Paths below refer to the newer revision. The old kit at `68bd8c3` remains historical evidence. The proposed interface names describe requirements for the [shared contracts](../contracts.md).

The inventory classifies products by user-visible job. It includes 73 plugin rows, one suite, two scripts, ten integrations, four assets, seven built-in host surfaces (PC086–PC092) and three adjacent workflows (PC006, PC051, PC067). These are examples of important workloads, not verified sales or installation rankings. Some rows group several filters from one vendor. The inventory's `needs` and `access` are design inferences. A requested operation may already exist in PhotoCraft but still lack a plugin binding. “Gap” for PC066 means missing plugin access to spot-channel creation.

**Source limits.** Each row links its product, listing or user documentation. The [Smart Filters guide](https://helpx.adobe.com/photoshop/using/applying-smart-filters.html), [droplet guide](https://helpx.adobe.com/photoshop/desktop/automate-tasks/process-a-batch-of-files/create-a-droplet-from-an-action.html), [plugin overview](https://helpx.adobe.com/photoshop/desktop/app-integrations/work-with-plugins-and-extensions.html) and [color book notice](https://helpx.adobe.com/photoshop/kb/pantone-color-books-photoshop.html) describe host behavior. Some vendor sites limited automated access in the original search. Secondary sources include [Exr-IO](https://www.cgchannel.com/2022/03/3d-io-releases-exr-io-2-0-for-photoshop/), [SuperPNG](https://www.softpedia.com/get/Multimedia/Graphic/Graphic-Plugins/SuperPNG.shtml), [AnimDessin2](https://motionographer.com/2014/06/02/ps-animation-gamechanger/) and [OpenFill](https://comfyui-wiki.com/en/news/2026-10-27-openfill-photocraft). Older listings support historical workflows without establishing current compatibility. No vendor SDK, product installation or third-party implementation was inspected. Application claims here come from source inspection. No builds, benchmarks or UI tests were run.

## 2. Current PhotoCraft behavior to preserve

| Surface | Evidence from the updated app | Consequence |
|---|---|---|
| Module and execution | `crates/plugins/src/runtime.rs:14–67,94–120,151,192–225`, `crates/plugins/Cargo.toml`, `Cargo.lock` | ABI 1 uses wasmi 2.0.0 with portable dispatch and disallows imports. Module limit 32 MiB, per-instance linear memory 512 MiB, concurrent band memory target 2 GiB, depth 1,024, fuel 50 million per call plus 4,000 per filter sample. A 60-second native deadline spans the run. Web relies on fuel. Sibling failures retain the first cause. These are legacy defaults, not proposed suite limits. |
| Parameters | `crates/plugins/src/manifest.rs` functions `parse`, `resolve_params`, `preview_factor`, `scale_for_preview`, `printable_name`, `trim_name` | Keep declaration order, validated defaults, clamped numbers, choice validation and safe labels. Reduce lengths marked in pixels for preview, adjusting reduction to respect positive minima. Retain full-resolution values for actions and saved filters. |
| Data and area | `crates/plugins/src/apply.rs:16–34,79–212`, `docs/plugins.md` | The host provides tile-aligned bands with a 4 MiB target before overlap and a fresh instance per band. Native uses bounded Rayon parallelism. Web groups one band at a time. Content bounds can extend outside the canvas. Overlap up to 256 pixels pads edges and is discarded before the selection blend. Huge sparse bounds are checked before allocating a list of bands. |
| Pixel contract | `format_code`, `run_band` and `_image` in the same file | Interleaved f32, straight alpha when present, original 8/16/32-bit depth metadata, Bitmap, Gray, Indexed stored as RGB, RGB, CMYK, Lab, Multichannel and Duotone stored as gray. Preserve finite HDR color above 1. Clamp integer-depth outputs and alpha. Substitute original samples for non-finite output. Host applies fractional selection coverage exactly once. |
| Install and UI | `crates/plugins/src/registry.rs:22–103`, `crates/engine-core/src/cmd/plugin_cmds.rs:169–249`, `crates/engine-core/src/install.rs:112,178`, `crates/ui-egui/src/menus/plugin_ui.rs:25,59`, `crates/ui-egui/src/dialogs/filter_dialog.rs:150,1772` | Process-wide module registry, native preference-folder discovery, separate bad-file reports, nonblocking Unix open and regular-file checks. The web command accepts base64 bytes and rejects paths. Menus expose installed filters and generated live previews. The registry itself is in memory. The browser's IndexedDB preset store is a separate feature. |
| Targets and transaction | `crates/engine-core/src/cmd/plugin_cmds.rs:105–147`, `cmd/channel_cmds/targeting.rs:14–130`, `session/execute.rs:272–338` under the same engine crate | The app resolves channel targets before selecting a raster or smart-object path. Preserve pixel locks, Lock Transparency, alpha, Quick Mask, layer mask and filter mask semantics where enabled. `Session::edit_with` stages a document copy, carries the caller's authority and checks scratch storage before publishing. |
| Saved state | `crates/doc/src/lib.rs:693`, `crates/format/src/manifest.rs:340`, `crates/format/src/convert.rs:185,580` | The native `.pcraft` format carries smart filters. A v1 instance uses `plugin.run` plus ID and resolved params, blend, opacity and visibility. It lacks a pinned package digest and state schema. |
| Replay and cache | `crates/engine-core/src/cmd/plugin_cmds.rs:152`, `filters.rs:214–229`, `jobs.rs:74`, `cmd/smart_cmds/rendering.rs:213–230,554–598`, `cmd/smart_cmds/stack_cache.rs:51` | The session's render gate, when installed, is checked before cache hits. A missing or failed v1 plugin returns `None`. Recomputing that stage uses its input pixels unchanged. Cached pixels are therefore **not guaranteed** after eviction. The stage key hashes the prior stage, command, params, blend and opacity, with a special mask case. No separate plugin binary digest is supplied by v1. |
| Actions and repeat | `crates/engine-core/src/cmd/plugin_cmds.rs:298–305`, `actions_record.rs:218`, `cmd/actions_cmds.rs:77,132`, `filters.rs:683–701` | A run is journaled and eligible for action recording. The Last Filter lookup specifically selects registered `filter.*` commands, so it misses `plugin.run`. Preserve replay authority, distinguish reusable params from the original target and test retargeting explicitly. |

The existing filter receives pixels, geometry and parameters. Its import-free ABI lacks general host calls, custom panels, document transactions initiated by a guest, pointer providers, plugin codecs, model execution, user-controlled progress and cancellation callbacks. Keep automation separate. The challenge-authenticated loopback transport in `crates/automation/src/bridge.rs` is no substitute for plugin authorization.

## 3. Shared operations and PhotoCraft changes

The following are proposed bindings. Resolve them separately for each contribution in one local `.craftplugin`. Wasmtime is preferred on desktop. A separately approved, isolated native implementation may be offered where supported. No guest, including a native helper, receives network access. Missing capabilities disable only the affected contribution. The app supplies the actual document semantics.

| App integration point | Narrow addition |
|---|---|
| `crates/engine-core/src/registry.rs:16–75`, `install.rs`, `crates/ui-egui/src/menus/plugin_ui.rs` | Keep the static built-in table. Merge a session-owned list of validated contribution descriptors into palette, menus, shortcuts and command discovery. Route activated rows through a registered dispatch command carrying a typed identity. Existing menu rows already demonstrate dynamic presentation. Never let a guest replace a built-in ID or use the raw automation bridge. |
| `crates/engine-core/src/session/execute.rs` and `jobs.rs` | Bind the requested operation to a document incarnation, revision, typed target and minimum effects. Run current mode, lock, job-conflict and named-layer checks at commit. UI, automation and recorded actions must reach the same checks. Capture work on a snapshot. Apply one validated proposal inside a single edit after the guest returns. No gesture or dialog may hold the editor's mutation lock. |
| `crates/doc/src/lib.rs:250,716,957,1036`, `crates/compose/src/masks.rs:197`, `filter_mask.rs` | Offer scoped region reads and staged mask/selection writes. Keep named channels, raw storage, selection strength, spot-ink coverage and alpha distinct. `AlphaChannel::selection_strength` accounts for the saved channel's polarity. Bind channel handles to the owning document and generation. Reject ambiguous indices after reorder. |
| `crates/doc/src/adjust.rs:34,233`, `crates/engine-core/src/cmd/channel_cmds.rs:221` | Lower typed curves, color lookup and gradient-map operations into native editable adjustments. Route spot creation through existing `channel.newSpot`. Keep display transforms and document profile conversions host-owned. A color-book file requires a specific read grant and separate swatch-write authority. |
| `crates/engine-core/src/cmd/smart_cmds/{filters,rendering,stack_cache}.rs`, `crates/format/src/convert.rs` | Add a versioned saved instance and typed results for rendered, missing, denied, incompatible and failed cases. Include all external read dependencies in stage keys. Recheck permission before cache lookup. The current `PIN_SPACE` and `works_in_object` logic distinguishes canvas from placed-object bounds for built-in filters. A plugin must explicitly distinguish canvas, bounds-relative and source-local coordinates and supply the correct transform in preview and replay. |
| `crates/paint/src/lib.rs:213`, `brush.rs:563`, `crates/engine-core/src/{brush_defs,preset_store}.rs`, `cmd/preset_import_cmds.rs`, `crates/io/src/abr_map.rs:37–59` | Expose bounded sampled tips, installed brush presets and typed dab streams. Reuse existing `brush.presets.importAbr`, `brush.presets.importImage`, `read_abr_with` and preset validation. A new brush parser is unnecessary. Dynamic stroke processing is a separate extension point. |
| `crates/doc/src/video.rs`, `crates/engine-core/src/cmd/timeline_cmds.rs` | Expose frame indices, rate, work range and layer-track projections for animation commands. Batch frame edits as one named proposal. |
| `crates/io/src/exr_parts.rs`, `exr_native.rs` | Reuse part/group selection, tiled import and scratch budgets. Add a bounded named-plane codec interface and a staged document builder. Preserve raw IDs and coverage separately from display color. Existing EXR chooser entries distinguish Cryptomatte information from pixels. |
| `crates/ui-egui/src/dialogs/filter_dialog.rs`, `apps/photocraft-web/src/indexed_presets.rs` | Use the shared manager, permission sheet, accessibility tree and host-painted control model. Add a zoomable comparison view and overlay coordinates. Persist validated web packages in a separate browser record with its own quota and consent state. Never infer plugin installation from a preset. |

### Interface sketch

These names illustrate the shared contracts. No second PhotoCraft-specific manifest or permission vocabulary is needed.

```rust
enum Footprint {
    Local { halo: Insets, edge: EdgeMode },
    Whole { max_pixels: PixelCount },
    Resize { output: Size, mapping: ImageTransform },
}

enum Target {
    Pixels(LayerRef),
    Channel(ChannelRef),
    LayerMask(LayerRef),
    FilterMask(LayerRef),
    QuickMask(DocumentRef),
}

enum PhotoEdit {
    WriteRegion { target: Target, region: Region, data: StagedTile },
    InsertAdjustment { parent: LayerRef, adjustment: AdjustmentSpec },
    ReplaceSelection { coverage: StagedPlane, mode: SelectionMode },
    ApplyLiveFilter { layer: LayerRef, instance: SavedInstance },
}
```

- A filter receives an input lease for the granted target and an output lease for the declared region. Additional layer, channel, composite, model or asset reads require their own grants and appear in the dependency declaration. Validate dimensions, row stride, channels, bit depth, color space, alpha convention, origin, bytes and transformation before allocation. Block unsupported conversions explicitly.
- A resize is a geometry operation with its own permission. The app must account for masks, sampler points and other geometry-dependent state. A local filter cannot alter dimensions. A multi-layer workflow runs as a command or job that returns staged layers. It cannot run inside a pure render callback.
- Bind each saved instance to package ID, contribution ID, digest, version, state schema, execution semantics, parameters, bounded opaque state and asset identities. Preserve unknown legacy records as unresolved data. No fabricated version, automatic execution or duplicate runtime. On mismatch, offer restoration of the correct build, an explicit tested conversion or a deliberate bake from a valid saved preview. A failed conversion preserves the original. Incomplete rendering blocks faithful export.
- For long tasks, pass the job's cancellation and progress state through the host scheduler. The deadline and resource budget cover the entire run, including queued work and host calls. Progress never renews authority or removes a deadline. Respect the host's irreversible commit boundary. Dispose of abandoned staging and reject late replies. Cache compiled modules by verified digest and runtime configuration. Fresh band state must remain independent even if allocation is pooled.
- Web execution needs a responsive worker or resumable interpreter, feature validation for the shipped module including SIMD, and cancellable transfer of bounded tiles. See the [earlier runtime experiment](../../run-1129/S-SPIKE.md). The Mac experiment did not verify browser parity. No native execution on web.

## 4. Inventory and required host families

| Primary family | Rows | Binding |
|---|---|---|
| Raster (49) | PC001–PC005, PC007–PC023, PC025–PC030, PC032, PC033, PC035, PC037–PC050, PC090, PC097–PC099 | Local, full-image, multi-input or resize planning, immutable previews, live filters, optional offline inference |
| Panel (16) | PC024, PC052–PC061, PC063–PC065, PC069, PC092 | Shared controls, modal preview, shortcuts, contextual state and one edit per commit. The PC092 manager stays host-owned. |
| Tool (3) | PC034, PC036, PC068 | Captured pointer batches, hint strokes, guides and cleanup on lost capture |
| Brush (5) | PC070–PC074 | Validated preset imports or bounded procedural dabs |
| Codec (7) | PC006, PC077–PC082 | Host-picked resources, bounded decode, staged document and atomic export |
| Automation and action (9) | PC062, PC083–PC088, PC095, PC096 | Headless commands, recordable actions, per-item batch results and host-defined mappings |
| Data (4) | PC051, PC066, PC067, PC089 | LUTs, swatches, profile-aware views and CSV bindings to selected text, visibility or images |
| Observer (3) | PC093, PC094, PC100 | Scope-limited tool, layer and save events. Only host-owned input bindings or explicitly authorized file writes. |
| Timeline (2) | PC075, PC076 | Frame and layer-track operations |
| Graph (1) | PC031 | Retained graph editor producing a bounded render plan |
| Scene (1) | PC091 | Perspective guides, planar coordinates and a tool |

For PC066, PC082 and PC097–PC099, remote libraries, hosted compression and local network services are unavailable. An imported color book, offline encoder or packaged model may cover a subset. Hardware integration requests in PC093–PC096 do not authorize arbitrary device access, clipboard monitoring, app automation control or process communication.

## 5. Difficult workflows and failure tests

1. **Localized color editing (PC003, PC005, PC025).** Capture a smart object's source, profile, placement and revision. The comparison window displays a scaled view with host-drawn controls. A point attached to source content follows the inverse placement transform during editing and the forward transform on replay. Persist its coordinate domain. Drop stale preview results after a newer edit. Cancel leaves no history. Reopen after moving, scaling, rotating and changing preview resolution. Test a noninvertible placement and a changed package digest.
2. **Luminosity masks (PC052–PC055).** Request profile-defined luminance or a named channel, calculate coverage in bounded tiles, preview without saving, then submit a selection or mask proposal. A 50 MP f32 plane already costs 200 MB before copies. Avoid allocating another full-frame plane. Exercise both saved-channel polarities, spot ink and Quick Mask. Deny mask writes independently of selection writes. A recorded step must resolve the new document's target and recheck its grants.
3. **Frequency separation (PC023, PC059, PC060).** Prepare low- and high-frequency results with explicit depth and working-space rules. Submit one group with two layers and the intended blend. Verify reconstruction against the source within the declared rounding tolerance at each depth. Trap during the second layer or close the document before completion. No layer, journal entry or history state may escape.
4. **Selection-based generative editing (PC097–PC099).** The [OpenFill report](https://comfyui-wiki.com/en/news/2026-10-27-openfill-photocraft) describes a PhotoCraft panel, selection mask, local ComfyUI service and a new layer in one history step. The integration route into PhotoCraft is unknown. Refuse a contribution requiring a loopback socket. An alternative offline contribution can request a host model, selected pixels and mask, return preview variations and commit one chosen layer. Canvas expansion needs a distinct grant. Show resolution and any upscaling before acceptance. Do not infer model availability from the presence of a GPU.
5. **Stroke stabilization (PC068, PC074).** Feed bounded samples from the focused tool, preserving pressure and timing. Validate output count, coordinates and finite values. A missed deadline must never block input or silently mix processed and raw strokes. Retain the original samples for a host-rendered preview, discard invalid guest output and let the user keep the original or cancel. When tool recording is enabled, record the accepted stroke and deterministic seed. Replay must not apply the stabilizer twice.
6. **Layered EXR (PC077, PC078).** Choose parts and channels, stage f32 layers and explicit data planes, preserve names and metadata, and derive selected mattes from ID/coverage pairs. Never interpret identifier bits as opacity. Reuse host codecs for supported data. Refuse unsupported round trips before writing. Cancel after several parts and verify no partial document or destination file.

Beyond these examples, a panel could expose a reversible mask recipe across selected layers, a seeded editable stack of native adjustments, or a depth-guided blur that also runs in EffectCraft. Keep the shared computation independent of the target app's layer creation and preview controls.

## 6. Replacement gates

Run the previous reference behavior and the new package on equivalent inputs. The baseline tests in `crates/plugins/tests/it/abi.rs` include independent versus parallel bands, selection edges, bad output, bounded input planning, preservation of the original error and refusal of non-regular files. Preserve these behavior checks when removing the old loader.

| Gate | Required observation |
|---|---|
| P1–P3. Raster and live effects | Install a packaged equivalent of `examples/plugins/invert-rs`. Compare a 24 MP RGBA image, a locked-alpha layer, an alpha channel and masks. Save and reopen `.pcraft`, remove the guest, evict caches and test a different build of the same version. Restore the pinned build. Compare 64-pixel halo blur across bands in CMYK, Lab and HDR. |
| P4–P6. Transactions and scope | Trap during layered output, deny mask writes, and return an oversized tile for a local filter. Validate unchanged document, selection, journal and undo state in each case. |
| P7–P9. Failure containment | Cancel during inference, terminate a helper and reject stale replies. Refuse network-dependent contributions while preserving usable siblings. Reject ungranted file references and non-regular files without blocking. |
| P10. Replay | Record one plugin operation, replay it in a 20-file batch, compare successful outputs with interactive execution, deny an out-of-scope destination and report that item independently. Test Last Filter on a different target. |
| P11. Browser | The same compatible package survives reload, prompts for any unavailable grants, renders equivalent tiles under the declared precision policy and remains cancellable. Its native-only sibling is unavailable. |
| P12. Interaction | Simulate a missed pointer deadline, lost focus, keyboard-only confirmation and Escape. No stuck capture, lost input, duplicate edit or stale preview. |
| P13. Performance | Compare cold and warm runs against the built-in effect and upstream v1 on the same machine. Include copies, peak memory, throughput, preview latency and input responsiveness. The 1.1–1.6 s plugin and 3.6–5.1 s built-in figures in `docs/plugins.md` are historical 24 MP measurements on a loaded 14-core Apple Silicon machine. Rebaseline before setting a performance gate. |

After these proofs, retire the v1 registry, loader, direct menu bindings and folder-based autoactivation. Keep the app's target resolution, smart-object stack, edit boundaries, action system, brush and codec readers. Replace automatic folder activation with discovery and explicit consent.
