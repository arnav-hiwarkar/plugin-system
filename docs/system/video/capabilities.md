# What a plugin can ask each editor to do

[Video plan](README.md) · [Requirements by workflow](requirements.tsv) · [Host changes](changes.md) · [All 22 host plans](../apps/README.md)

Start with the task the artist wants to finish. Find the corresponding row in the
[After Effects](ae.tsv), [Premiere](pr.tsv) or [Sapphire](sapphire.tsv) inventory.
Look up its ID below to identify which parts of the SDK and editor must work **together**.
The product row supplies the scope, limits, known loss and success test. Each row in this chapter
adds a failure test. A match means a dependency, including a dependency the proposed host cannot yet
satisfy. No feature becomes available just because it has a row.

## Lookup

From the `plugins-home` root, use the first command to see what one workflow needs,
the second to see which workflows depend on an independent picture, and the third to read
the actual workflow and source. Omit the last argument to `needs` to check the whole mapping.

```sh
cargo run --offline --quiet --manifest-path tools/xtask/Cargo.toml -- needs docs/system/video SP293
cargo run --offline --quiet --manifest-path tools/xtask/Cargo.toml -- needs docs/system/video peer
cargo run --offline --quiet --manifest-path tools/xtask/Cargo.toml -- video docs/system/video SP293
```

These short keys index engineering work. **Never copy them into a manifest or a permission
prompt.** Only generated operations, slot versions, typed access and actual host offers authorize
work. Shared names indicate reusable semantics. They do not mean one universal document type.
The same product can have different tasks in the two samples. SP rows break down the suite, so
counting them alongside products would overweight one vendor.

## From a simple glow to a tracked matte

The map indexes the task in the proof column. Budget optional modes separately. For example,
the [Glow study](sapphire-optics.md#where-the-mask-enters) suggests four development steps.
Only the first is the bounded SP001 claim.

1. **Glow on a layer or clip.** Use `image` and [generated parameter controls](changes.md#keep-the-ordinary-api-small).
   Let the host execute the threshold, spread and add operations on resident pixels. With a
   floating-point linear fixture, double an over-white emitter and measure the halo. With zero
   gain, require identical coverage and source values. The baseline needs no project traversal.
2. **Add a chosen matte.** Add `peer` for an independent plate. In [EffectCraft](changes.md#effectcraft-first)
   choose the exact layer stage. In [FilmCraft](changes.md#filmcraft-second) bind the clip occurrence
   and clock. With the bright point inside a tiny matte, light must spill outside it. Multiplying
   the finished frame by that matte fails. An intentionally unbound input can use its declared
   default. Losing the saved matte must stop delivery until the artist fixes or clears the binding.
3. **Follow a moving subject.** Add `motion`, `analyze`, `path` and `controls` for a job that produces
   editable contours. Keep the job separate from the processor. Pin the shot, stage, interval and
   input revision. Let an artist adjust a contour, then trim the shot before the job returns.
   Reject the late result and preserve the correction. Rendering must never launch tracking.
4. **Offer a dedicated editor.** Add `panel` only when the inspector and handles are insufficient.
   Render the same approved draft through [EffectCraft's UI](../apps/effectcraft.md#5-ui-integration)
   and [FilmCraft's UI](../apps/filmcraft.md#5-ui-integration). A panel can request a preview.
   It cannot read the displayed frame back. Disable the panel mid-drag, discard the draft and
   verify the saved glow still renders with the ordinary inspector.

Package these as independently negotiated entries where their authority or lifetime differs.
Benchmark each enabled combination against the matching native operation at equal precision.
Record the source projection, upload, graph, readback and final writer separately. Reusing a
host blur alone gives no evidence about the cost of projection or tracking.

## Always required

- **Install, update and recover.** `AppHost` attaches one verified generation. The Plugins window
  shows each entry, scope and reason, distinguishes a missing implementation from a denied grant,
  and can revoke an entry independently. Reopen never executes a project-supplied module.
  `PlacementHost` preserves digest, schema, parameters, blobs, bindings and unknown data across
  copy, save and recovery. Old readers must refuse unsafe saves before repair.
- **Control and edit.** `ParamBridge` maps stable field IDs, units, defaults and interpolation.
  The host owns basic controls and ordinary keyframing. A command or page edits a private draft.
  `DocumentPort` rechecks revision, visible and affected sets and authority at commit. Accept once
  as one undoable action. Cancel leaves autosave, observers, render and export on the base.
- **Render and deliver.** Every enabled placement either contributes through all required sinks or
  reports a specific failing dependency. Match temporal identity, input scope, complete coverage and
  grant generation even on a cache hit. Require the actual writer to consume the intended result.
  Preview, export, direct hardware path, CLI and browser qualify separately where offered.
- **Contain and measure.** Guard desktop Wasmtime, use no ambient files, processes, credentials or
  network, and require independently proven containment and consent for any optional native helper.
  Match native quality and sink before timing. Report planning, copy and device costs separately.
  Include a cancellation during submission and demonstrate resource reclamation. See
  [costs and proof gates](changes.md#safety-and-performance-are-part-of-the-design).

The [adapter ports](../adapter.md#2-the-host-traits) implement these obligations. The table keys
mark additional work, so an ordinary effect need not repeat entries for parameter UI, undo, the
package manager or downstream export. For example, `writer` means the plugin controls a delivery
operation. Ordinary consumption of a filtered frame is already mandatory.

## Images and time

| Need | Shared SDK or kit | EffectCraft adapter | FilmCraft adapter | Authority and failure test |
|---|---|---|---|---|
| `image` | Raster plan over one declared picture, typed color, association, extent, crop and sample support | Respect per-effect precision, signed origin, growth and layer or comp grid | Pre-Motion clip grid, adjustment backdrop and output crop | Bound pixels only. Reject a missing edge tile even if the frame center looks correct. |
| `synth` | Generated image, procedural field or original overlay with time and stable seed | Composition bounds, transparent extent, sampled layer origin | Generator or composited output at declared sequence dimensions | No implicit plate. Re-render the same frame after seeking and check off-origin tiles. |
| `cut` | Two chronological inputs with independent clocks, direction and half-open progress | Explicit overlapping layer pair on a common grid with supported blending | Validate adjacency, source handles, angle, adjustment backdrop and both mapped spans | A disabled endpoint differs from an explicitly empty side. Refuse absent media before applying. |
| `peer` | Resolve an additional chosen picture by occurrence, stage, interpretation, producer and time | Project a stable layer before or after masks or composition according to the binding | A processor needs the proposed clip or track projection. PR072 only shows a second Stack | Selected `media.read` for pixels. Display alone grants no read. Reorder near-identical sources and revoke one. Neither cache nor export may substitute a neighbor. |
| `plane` | Typed coverage, ID, depth, normal, flow or other data with units and validity, separate from display color | Bind an admitted auxiliary plane or named output with matching grid and namespace | Explicitly calibrated map where supported. No inferred scene, motion or depth from ordinary RGB | Check owner and channel scope. Refuse reversed depth without a known convention and any mismatched producer. |
| `time` | Resolve timestamp brackets, anchors, field order, shutter and time map once per input | Separate layer, composition, expression and placement time | Separate presentation, sequence, clip, key and held-frame clocks | Stay inside the admitted span. Remove a bracket at a reverse hold and require a refusal. |
| `history` | Initialize retained state at a declared origin. Replay verified prefixes, key checkpoints by dependencies | Include upstream changes, placement identity and nested occurrence | Invalidate a changed prefix after slip, retime, proxy or angle replacement | Only prior authorized state. Seek twice at one frame, change an earlier input and prove the suffix changes. |
| `motion` | Flow or tracked geometry with confidence, time basis, corrections and a validity interval | Bind masks, corner pins and transforms in owner space | Bind the declared shot or selected cut side. Resolve row time and [recheck crop on trim](scene-inputs.md#crop-and-rolling-shutter) | A render port gives no independent job read. Change a cut while solving and reject late adoption. |
| `color` | Declared transfer, primaries, range, reference white, LUT or profile identity and precision | Respect project color and depth barriers | Distinguish interpretation, working, monitor and delivery transforms | Verify package content or selected asset. Move the monitor transform and prove exported pixels stay unchanged. |
| `scene` | Use owned geometry or [negotiate sampled inputs](scene-inputs.md#particle-time-and-scene-projection) for camera, lights, mesh, orientation and projection | Missing sampled inputs must be typed before offering live scene access | Restrict to local projected geometry or baked images where no scene exists | Scope scene reads. Remove light two and forbid falling back to light one. |
| `sim` | Seeded fixed-step integration, bounded arrays, ordered collision and checkpoint rules | Distinguish preview sampling from simulation steps and proposed key baking | Replay a self-contained effect only if its execution route qualifies | Bound memory, steps and lifetime. Compare cold seek to play after a force change. |
| `audio` | Typed sample windows or prepared audio processor with timestamps, channel layout, latency and tail | Bound layer sound and stereo inserts, no general sidechain offer | Clip and mixer clocks, allowed layouts, sidechain and explicit program versus stem feeds | A visual tap grants no bus enumeration. Verify per-channel impulses and tail offline, with no callback allocation. |
| `model` | Validated local model, preprocessing, supported operations, resource bounds, explicit output and identity | Bind matte to layer and frame. [Reopen enlarged outputs](media.md#models-and-local-assets) before media adoption | Map masks, captions or separated sound back through source timing | Input, people-data and release rules apply independently. Refuse unsupported operations or missing weights without remote fallback. |

## Authoring and interaction

| Need | Shared SDK or kit | EffectCraft adapter | FilmCraft adapter | Authority and failure test |
|---|---|---|---|---|
| `graph` | Typed nodes, lane targets, port validation and private previews. Distinguish a raster recipe from an automation graph | Key child parameters by node and occurrence | Preserve two independent sources through parent mix and child ordering | Restrict editable state to the bound owner. Reject rewiring that redirects a keyed field, expands access or creates a cycle. |
| `controls` | Custom parameter editor, viewer handles, accessible scene, numeric alternative and grouped gesture | Invert the exact composition and layer projection | Bind Program or Source, pre-Motion basis, letterbox and proxy transform | Input only on the admitted surface. Cancel on singular transform, lost capture or target change. |
| `panel` | Host-rendered dock or page, state by mount, accessible focus, display-only previews | Expose selected property or placement and current draft | Bind sequence, monitor, track or placement explicitly per window | No screen read. Body replacement separately needs `ui.replace` on a permitted slot. Disable during a draft and restore native focus and body. |
| `library` | Local asset source, preset, fragment, typed search and thumbnail | Place a composition or animation with explicit relative timing and a pinned target | Resolve local title or cut elements, protected ranges and source handles | Package resources or scoped file handle. Missing references stay visible. Preview cannot authorize acquisition. |
| `analyze` | Host statistic or cancellable job with bounded input pages, progress, source stamp and atomic adoption | Choose exact pre-stack, placement or approved render target | Pin rendition, occurrence, time range and selected side. Reject a proxy substituted during solving | Own bound frames differ from selected media reads. Reject an incomplete final page or old epoch. |
| `selection` | Read a typed, ordered snapshot and separately request changes | Layer, property, key or locally visible mask point selection | Distinguish selected clips, clicked item, focused track and active sequence | `document.read` on visible objects. Selection changes require the matching operation. An away-and-back change invalidates pending actions. |
| `keys` | Stable key IDs, time basis, interpolation, tangents and reversible edits | Preserve incoming and outgoing ease and separated dimensions | Resolve clip versus effect time and held keys with the native interpolator | Use host sampling for render. Session reads and edits require their own scopes. Refuse ambiguous inverses. |
| `structure` | Typed document traversal and edits over stable references | Duplicate, reparent, collapse or expand compositions and preserve expression targets | Project bins, source relinks, sequence graphs and nested occurrences | Check read and affected write sets separately. Reject alias loss on shared descendants and partial duplication. |
| `path` | Ordered contours, winding, topology revisions, transform and shape sampling | Native shapes, masks, authored text outlines and path animation | Project only the admitted title, mask or guide. Use [selected ink](scene-inputs.md#titles-and-path-binding) for union trails | Explicit path read or declared input. Preserve holes and reject a changed point order under old keys. |
| `expression` | Typed expression functions, declared dependencies and bounded evaluation | Distinguish authored keys, pre-expression values and evaluated samples in a composition | Do not expose arbitrary expression execution. Offer editable native keys for a separate bake | Preserve authored source on failure. Refuse recursive dependencies and mistaken links after renaming. |
| `rig` | Reusable constraints, control identities and a precise choice between live and baked results | Resolve parent spaces and pose controls atomically with native undo | No assumed live rig. An explicitly baked animation has a different capability | Scope all dependent edits. Reject singular parent inversion and missing controllers on reopen. |
| `timeline` | Half-open intervals, explicit map and reviewed change set | Layer in/out, marker and composition duration rules | Ripple, trim, sync, angle, locked tracks, nesting, cue projection and linked sound | Reject a changed write set including an indirect audio change. A picture retime cannot edit duration. |
| `text` | Text spans with revision, style, language, metrics, time and target identity | Per-unit animation, live bounds and typography | Transcript words, cue ownership, graphic layout and final safe area | Avoid hidden text. Reject stale offsets after reshaping or edits, preserve grapheme boundaries. |
| `command` | Registered typed action with declared parameters and private transaction | Forward only exposed operations on eligible targets | Resolve visible action chains to native validated edits | Never inject shortcuts or invoke privileged menus. One refused step must leave the full chain unapplied. |

## External effects and boundaries

| Need | Shared SDK or kit | EffectCraft adapter | FilmCraft adapter | Authority and failure test |
|---|---|---|---|---|
| `batch` | Explicit work set, per-item scope, progress, cancel, receipts and restart semantics | Freeze substitutions, composition and render settings per queued item | Pin sequence, selected ranges and stream mapping for each item | No new item or destination on retry. Distinguish pending, handed off, settled and adopted. |
| `codec` | Guarded Wasm or qualified native helper, [packet refill](media.md#from-bytes-to-pictures), seek and directional drain | Footage identity, interpreted stream, render queue format | Master source options, per-stream identity, proxies, frame ordering, timeline delivery | Limit input handles and output staging. Refuse ambiguous channels on relink or missing delayed frames. |
| `file` | Scoped chooser, handle, range reads and staged writes | Import composition resources or resolve an approved path relative to a folder | Resolve selected assets, media and approved collection roots | No guest path authority. Revoke during read and reject a location substituted before delivery. |
| `writer` | Explicit output role, validated stream plan, coverage and settlement receipt | Match queue item, module, frame range and sidecars | Expose only approved tracks or program mix and enforce selected range | A completed dispatch cannot prove writer consumption. Supply a stale plane to a successful encoder and require refusal. |
| `service` | Document a remote, companion, hardware or privileged dependency separately from any viable local workflow | Local import or approved output can replace part of a transfer | Distinguish local assets, selected outputs and host-only device or clipboard actions | External accounts, process control, network, loopback and raw device access stay unavailable. [Refuse before dispatch](media.md#all-twenty-blocked-workflows). |
| `script` | Compare unbounded script execution with a closed list of typed actions | A command or macro cannot run an arbitrary host program | No bridge to menu automation, a shell or another editor | Refuse unknown steps before starting. Do not make a more powerful operation available through a macro. |

## How these requirements should shape the SDK

1. **Generate the ordinary experience.** From one declaration derive the author bindings, parameter rows, serialized field identities, access explanation and host comparison. A first effect only needs a definition and a plan. An author choosing `image` and `time` here should encounter the actual typed graph and temporal methods in the SDK. No second capability language.
2. **Use a separate entry for a separate lifetime.** A panel displays, a job analyzes, a command edits and a processor renders. Give each its own minimum scope. Attach results via a typed value with a validated owner and freshness stamp. Disabling analysis need not disable playback of an already authorized, fresh result.
3. **Give authors a counterexample.** For each selected target report the first missing operation, the exact slot and a minimal failing case. Example for SP293, the transition receives both images but the job cannot currently select one side through the singular placement input. Neither a preview nor a broad grant supplies that call. See the [side selection proposal](changes.md#analyze-one-side-of-a-cut).
4. **Admit the complete path.** A product that needs a scene projection, a UI and an output must test the combination on the same enabled installation and target. A successful sample, display or GPU pass alone is insufficient. Native is an optional qualified implementation route. None of the proposed tasks should require native merely because it processes many pixels.
5. **Reuse beyond video only where semantics agree.** Test the ordinary image path in PhotoCraft, a reviewed text proposal in WordCraft and DesignCraft, a clocked audio block in SoundCraft and LoopCraft and a graph editor in MaterialCraft. Reuse UI and transport while keeping word anchors, audio deadlines and graph cooking in their domain contracts. Use [each host's actual offer and first proof](../apps/README.md) before advertising a portable entry.

## Build order

Keep the [writer and unchanged package proofs](changes.md#delivery-order-and-stop-conditions) first.
Then take one unambiguous extra input through both editors, one controlled transition, one
analysis result reused after reopening and one actionable edit per host. For example, compare
SP022 and SP077. They share the need to bind another picture, while flow and replay add risks
only to the second. Proving the first does not close the second. For every later task, qualify
the existing pieces first and make the smallest missing call the next proposed SDK change.
The inventory verdict remains authoritative for the bounded case. The mapping includes required
but unavailable features, and never raises a grade or overrides the [limits](../limits.md).
