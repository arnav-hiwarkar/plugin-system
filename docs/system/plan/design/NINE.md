# Nine reference plugins and the shared SDK

15 December 2026 · Working designs informed by [the local lab](../../../../../plugins-craft-extensions/crates/craft-plugin-lab/README.md).
Each experiment proves one operation on synthetic inputs. The editor workflows below are proposals.
Read [START](START.md) for the signed first picture, [ARCH](ARCH.md) for versions and [LIMITS](LIMITS.md)
for outstanding decisions. These nine products must earn support separately. A passing kernel earns no
editor, installed, GPU or release credit.

## Where the boundary goes

An artist picks a target, inspects the request and explicitly enables the reviewed build. The host resolves
the actual selection and its revision, then supplies just the requested data. The plugin produces pixels,
a mask, a time-indexed result or a proposed edit. The editor chooses whether to preview or commit it.
A request cannot obtain a filesystem path, registry, device handle or editor session. No network.

| Owner | Responsibility | Keep out |
|---|---|---|
| Author | One typed function, a data preset, or an analysis returning a proposal | Pointers into the editor, host locks, permission prompts |
| Kit | Package validation and version negotiation, receipt identity, bounded execution, memory and fuel accounting, cancellation, result validation, common review state | Editor-specific tracks, layer IDs and undo stacks |
| Optional family | Units and semantics for tiles, strokes, frames, audio, edits, scenes and model jobs | Dependencies for apps omitting the family |
| Editor | Native picker and consent, actual source and selection lifetime, projection and colour conversion, preview destination, atomic adoption, undo, persistence | Second runtime or local fallback loader |

**Today** the five Glow commands, review comparison, mask presets and lab kernels run as separate pieces.
The isolated [Wasmtime example](../../../../../plugins-craft-extensions/experiments/tile/README.md) takes
the grade function through a real guest boundary. The app review crate cannot execute it. No one should
package guest bytes inside Glow1. Pass the same case natively first, then through a guest, then a private
editor route before adding a general SDK operation. A second consumer is the test for a common feature.

## EffectCraft

### 1. Mesh and material renderer

- **Artist** chooses a mesh, positions instances in a composition and adjusts materials under a selected light.
  **Today** [scene](../../../../../plugins-craft-extensions/crates/craft-plugin-lab/src/scene.rs) projects triangles
  with a fixed pinhole camera, depth, flat shading and one light. It refuses out-of-depth vertices.
- **Next** pass bounded vertex, index, material and transform arrays plus an immutable camera sample.
  The adapter resolves the occurrence, view, layer space, lens, shutter time and light identity. Ask separately
  for a chosen texture. Return linear colour and an optional depth plane with declared units.
- **Decide with** intersecting triangles drawn in reverse order, a renamed light, an invisible shadow caster and
  nested transforms. A shading-only change should reuse geometry. No device or unrestricted scene access.
  Clipping, texture filtering, instancing, shadows, camera integration and GPU scheduling remain open.

### 2. Particles and fluid motion

- **Artist** emits from an animated layer and scrubs backwards. **Today**
  [swarm](../../../../../plugins-craft-extensions/crates/craft-plugin-lab/src/swarm.rs) uses seeded fixed steps
  and a prescribed flow field. Pressure, viscosity, collisions and two-way coupling are absent.
- **Next** the kit gives the author a reset state, a fixed time step and a bounded checkpoint buffer.
  EffectCraft supplies emission masks and exact time samples. Separate advancing the simulation from drawing a
  shutter sample. Keep the latest compatible checkpoint under a byte budget and replay from reset on eviction.
- **Decide with** a cold seek versus pre-roll, eight extra shutter samples, a reversed time map and a changed
  force halfway through a shot. Invalidate the affected suffix. A later fluid solver must pass mass conservation,
  stable boundaries and memory limits on a compact grid before a GPU path is proposed.

### 3. Tracked lighting and optics

- **Artist** picks a highlight, paints a holdout and adds glow. **Today**
  [Beacon](../../../../../plugins-craft-extensions/crates/craft-plugin-lab/src/beacon.rs) follows a nearby
  luminance peak, calls the host Glow kernel and masks the composite.
- **Next** pass a time-indexed track, transformed mask, original linear source and a declared halo. Keep lens
  parameters in the plugin. The editor owns target sampling, camera changes and invalidation after retiming.
- **Decide with** an occluded highlight and crossing tracks. On lost tracking show the last verified time and
  allow a new anchor. A masked-out pixel stays identical even where the halo extends. Lens ghosts and usable
  object tracking need separate fixtures.

## FilmCraft

### 4. Dialogue multicamera editor

- **Artist** assigns microphones to cameras, reviews suggested switches, then accepts a subset. **Today**
  [Dialogue](../../../../../plugins-craft-extensions/crates/craft-plugin-lab/src/dialogue.rs) uses energy on
  two isolated channels, a minimum hold and confirmation windows. The master is borrowed unchanged.
- **Next** give the analyzer bounded audio spans and time maps. Return speaker intervals and uncertainty.
  FilmCraft converts samples to sequence time once, resolves duplicate clip occurrences and shows a cut list.
  Commit only selected camera switches in one transaction. Never rewrite master audio.
- **Decide with** silence, crosstalk, a locked track and a trim between suggestion and Apply. Stale proposals
  must make zero edits. Compare the master sample-for-sample through undo, redo and reopen. Mixed-track speaker
  identification requires a separate local model job.

### 5. Temporal restoration

- **Artist** removes flicker and noise without ghosting across cuts. **Today**
  [temporal](../../../../../plugins-craft-extensions/crates/craft-plugin-lab/src/temporal.rs) compares same-position
  pixels on up to two explicit neighbours and rejects cuts. It does no motion estimation.
- **Next** the plugin declares window, halo and precision. FilmCraft resolves source time, missing frames, proxies,
  reverse playback and scene boundaries. The kit meters distinct decodes and supplies read-only planes.
  Motion vectors are an optional input with a confidence plane.
- **Decide with** a pan over fine texture, a hard cut and a dissolve. A direct seek must equal sequential output.
  Explicitly offer a cheaper preview when the window will not fit. Preserve the original on cancellation.

### 6. Colour and film pipeline

- **Artist** adjusts a look and compares the highlight roll-off. **Today**
  [grade](../../../../../plugins-craft-extensions/crates/craft-plugin-lab/src/grade.rs) runs a matrix and shoulder
  natively and in a Wasmtime tile. Both paths use premultiplied linear Rec.709 and preserve alpha.
- **Next** expose matrix and shoulder parameters, then a separately selected lookup table. FilmCraft owns
  decode, transfer function, working-space transforms, scope and display. The plugin owns the look.
- **Decide with** transparent pixels, partial alpha, over-white patches and a clipped tile boundary. Compare
  identical inputs through preview and export. Missing profiles or tables must be explicit. A replaced table
  invalidates its own cached result. Do not claim an entire colour-managed pipeline from the tile comparison.

## PhotoCraft and reusable brushes

### 7. Object removal and repair

- **Artist** paints damage and chooses a donor region. **Today**
  [Mend](../../../../../plugins-craft-extensions/crates/craft-plugin-lab/src/mend.rs) searches a small neighbourhood
  on an immutable scan, writing only selected defects. This is deterministic repair without a learned model.
- **Next** distinguish read extent from write mask. Ask separately to search beyond the selection. Stage
  repair privately and commit a new layer with one undo. Offer a local model only after the model identity,
  licence, memory limit, cancellation and fallback are explicit.
- **Decide with** a scratch over a tile boundary, a distant donor, no donor and a selection change during analysis.
  No partial layer on failure. A local model must never silently switch to a service.

### 8. Portable brush packs

- **Artist** shares a small data file. **Today** [two presets](../../../../../plugins-craft-extensions/crates/craft-brush-pack/examples/retouch-brushes.json)
  declare format 1, mask painting and pressure. The kit validates ranges and capability names, resamples ordered
  points and stamps an 8-bit mask. A lab test uses one stroke for both retouch and tracked light.
- **Next** PhotoCraft maps tablet coordinates to a canvas mask, EffectCraft to an occurrence holdout, and a future
  animation app to a cel. Each supplies its own inversion, clipping and undo transaction. Require explicit
  brush selection and a new stroke after cancellation. Keep format 1 data-only. A procedural guest would require
  a separate compute capability and cannot be smuggled in as a preset.
- **Decide with** the same stroke split across input batches, transformed canvases, stylus lift, cancellation,
  and a device without pressure. Refuse a required missing input. A distinct constant-pressure preset can be
  selected explicitly. Test stable spacing at chunk boundaries before streaming. Texture tips and tilt are later.

### 9. Editable portrait retouch

- **Artist** adjusts detail and tone independently under a painted mask. **Today**
  [portrait](../../../../../plugins-craft-extensions/crates/craft-plugin-lab/src/portrait.rs) separates two bands
  on RGB8 data. Resetting gains reconstructs the original exactly.
- **Next** expose a bounded blur and signed detail plane in the document's precision. PhotoCraft creates a
  linked group with named masks and editable controls as one action. Reuse the bands for gain changes. Keep
  mask generation optional. No face recognition or network request is needed.
- **Decide with** a 16-bit gradient, untouched skin texture outside the mask and a source edit after separation.
  Check one undo, stable layer IDs, reopen with the plugin missing and recovery after it returns.

## Order and cost controls

1. Keep the current author API and shared Off review small. Remove old execution paths. Verify the same
   package and receipt in each engine, then invalidate an old request on A → B → A with zero author code.
2. Only after actual selection tracking, wire explicit Enable, a single private preview and Cancel. Then
   Apply, undo, save and reopen. Compare to built-in work on the same machine and input. Installed checks
   remain held for O2. Never upgrade a mock or a source audit to a working editor claim.
3. Use grade to qualify custom tiles, brushes for two consumers and dialogue for proposals. Then open
   temporal inputs, layers, scenes and model jobs independently. Negotiate each required family by major
   version and minimum minor. Preserve unsupported placements inert. No silent conversions.
4. Give each developer one owned diff and a failing example. Use Medium for bounded work and reserve High
   for a disputed contract or a coupled removal. Share a commit and focused file links, no copied transcript.
   Reuse unchanged evidence. Run targeted checks locally and review the result once. Stop on completion.
   Record the first failure and the next test in LIMITS and QUEUE. No standing pool, manager, or review loop.
