# Engineering plan for the two video hosts

[Inventories](README.md) · [Sapphire implementation routes](sapphire.md) · [Host audit](sapphire-hosts.md) · [Gate order](../roadmap.md#first-dependency-graph)

**Recommendation.** Make a single-image plugin small enough to author from the
[existing glow example](../sdk.md#13-a-complete-first-plugin). Let the editor supply parameters,
animation, masks, controls, preview, cache, undo and persistence. Let the plugin author write the
image recipe. Introduce a second timed image for transitions, a separate job for analysis and an optional
page for custom editing only when the workflow needs them. Keep each independently authorized.
This is a set of implementation proposals against API 4 at `fe0fa21`. New interfaces below are
candidates for the existing registry and conformance process. Nothing here changes the effective offer.

## Who does what

| Author task | Shortest entry and operation | Host responsibility | Cases |
|---|---|---|---|
| Filter pixels | `Raster` with `Source`, typed parameters, `g.read`, host operations and `g.output` | Supply immutable association, color and grid, schedule, cache and validate the complete result | AE029–030, PR036, SP001 |
| Create or mix images | Generator or transition. Build from time, seed or chronological `FromTo` | Support declared stage, origin and exact sample maps. Check both sides before applying a cut | PR064, PR066, PR068–070, SP165, SP232–298 |
| Implement a new pixel algorithm | Package a checked shader or bounded CPU kernel with a reference profile | Validate addresses, support, storage, work, outputs and guards. Require a qualified route for every required sink | SP077–078, SP113, SP166 |
| Analyze a shot | `job` on a bound placement, `OwnFrames` for its ordered inputs and `OwnData` to seal results | Recheck the source stamp before adoption. Render from immutable state, never wait on an editor | AE004, AE037, PR041, PR044 |
| Change a project | Scoped command or job returns one validated private draft | Resolve full write set, get approval where required and commit once. Reject stale or inaccessible dependencies | AE057–060, PR001, PR011, PR015 |
| Create an editor | Generated controls first, then `ui.param`, `interact@1`, `ui.page` or `ui.panel` | Paint in Craft UI, bind the mount and placement, own the input session and trusted actions | AE026, AE032, PR031, SP015, SP230 |
| Supply a format | `io.importer`, `io.codec`, `io.exporter` as applicable | Separate [packet supply](media.md#from-bytes-to-pictures) from buffer work. Prove final consumption and broker settlement | AE092–097, PR082–088 |

One deterministic `.craftplugin` may contain all of these. A user enabling one effect in EffectCraft
does not consent to FilmCraft, a command in the same package or a native alternative. Reuse Rust code
and immutable bundled assets across entries. Share user-authored state through declared, typed placement
data. Never share mutable guest memory as a substitute for a document transaction.

### Keep the ordinary API small

The [SDK](../sdk.md) already has the simple case. An effect author should be able to declare a
radius and animate it without knowing anything about the package store or frame transport.
Use a developer acceptance test with three independent changes to a generated example.

1. **Add a second parameter.** Set its default and display range on the typed field. Regenerate
   the descriptor and inspector from that declaration. Save keys for both parameters, rename the
   visible labels and reopen without retargeting them. Reusing a stable ID for a new type fails.
2. **Reuse the image body.** Give a second entry different inputs and a phase envelope. Keep
   the exposure function in ordinary Rust graph-building code called while planning. Start with
   two invocations in one transition. There is no need for a dynamic plugin registry call.
   Use `nest@1` only if artists must actually edit a graph of child identities.
3. **Add an optional editor.** Reopen a panel-authored instance with the page disabled. Generated
   parameter rows and the renderer still work. Denying the editor must remove the page and
   cancel private drafts without removing the user's saved effect.

Omit a required access marker and expect a Rust type error. Check declared port names at
[build](../tooling.md#registering-entries-and-the-descriptor-export) with C4031. Compare required input
points with the host offer at binding. On a nondefault branch return a graph with a computed
undeclared port name and reject it at runtime. Keep that distinct from *unbound optional*, *pending*,
*stale*, *unavailable*, *denied*, *invalid*, *over budget* and *device lost*.
A missing input that was once supplied must stay identifiable through saves. A particular diagnostic
must include the entry, placement, port, stage, output route and corrective action where visible.
Hide names and locations outside the grant. The host CLI and Plugins window should use the same reason.

## Changes to pursue in the shared kit

Each proposal has a simpler route to try first. Begin it at major zero only if a fixture proves
that the current contract fails. Use the [existing proposal checks](../tooling.md#11-versioning-and-compatibility-for-authors)
before promotion. None requires a new ambient permission or a new engine.

### Bind an image without pretending every document has layers

**Problem.** The [SDK layer call](../sdk.md#515-extensions-other-times-other-layers-sound-nesting-models-files)
requires a layer reference. FilmCraft's [offer](../apps/filmcraft.md#22-extension-offers) mentions
clips and tracks. Its source currently passes an integer track index in `crates/render/src/vfx.rs:153`.
That index can select different media after reorder. The gap affects independent maps,
[depth](https://borisfx.com/documentation/sapphire/ae/zdefocus/) and
[guide images](https://borisfx.com/documentation/sapphire/ae/distort/) alike.

**Candidate.** First try an adapter-local projection if it preserves every distinction below.
Otherwise replace the planned layer-only parameter for this purpose with one opaque
`PictureRef<Role>` from a host picker. A role encodes the required representation such as
color, scalar coverage, metric depth or two-component flow. Its binding record carries the
document, containing occurrence, typed target (layer, clip or track), stable identity, output,
sample stage, clock, basis and explicit interpretation. Separate that persistent record from
a short-lived permit to read it. The plugin cannot construct the permit from serialized data.

For current-only use resolve the port to an image or a typed absence.
[Animated sprites](scene-inputs.md#particle-time-and-scene-projection) need a timed
input before graph construction. Reuse `Temporal` with that scoped `Input` and
reject a rendered `Image` where a source is required. The host maps the
requested time, grid and color exactly once, verifies `media.read` on the selected target and
checks the read would precede the requesting placement. Build a dependency key over the entire
binding, resolved sample, revision, grant epoch and interpretation. Unresolved stored references
stay unresolved after reorder, replacement or an ambiguous split until explicitly rebound.
A granted clip does not grant the rest of its track. Never turn a track into a flattened document read.

**Test.** Choose the second of two identical clip names under a nested sequence. Bind one map
as scalar and another as coverage. Reorder tracks, trim the second, reverse the first and switch the
proxy. Substitute an equal-size plate with a changed center texel. Check which dependencies
changed. Try the same operation as a non-authorized child.
For [SP109](https://borisfx.com/documentation/sapphire/ae/mathops/) subtract an explicitly
authorized hidden track B from opaque A at 0.2. Change only B from 0.6 to 0.1. Require
−0.4 then +0.1 before clipping, including on a warm lookup. FilmCraft
`render/src/vfx.rs:153–158` wraps a selected track in `Some` even when
`render/src/lib.rs:235–245` returns early with a canvas. Cancellation, depth overflow
or revoked access must fail separately from a valid black plate.

### Analyze one side of a cut

A Processor already receives two inputs under [D131](../decisions.md).
An editor page receives a display-only preview. Neither gives an analysis job the right to
read both streams. [MochaWhip](https://borisfx.com/documentation/sapphire/ae/mochawhip/)
is the concrete counterexample. First try binding the user's one chosen side to
[`Placement::input()`](../sdk.md#514-job-and-placement-data) at Job launch.
If the host cannot express that selection, test `placement.input_for(side: From | To)`
for transition Jobs only. Either route must enforce the same side, stage and occurrence
at launch, delivery, resume and adoption. Try [single timed reads](../sdk.md#78-files-clipboard-media)
under `common::OwnFrames` at each requested placement time. Use a bulk scan only where
[source and placement order agree](sapphire-time.md#job-pages-and-private-data).
Reject reads beyond that binding.
A referenced source outside it still needs its own explicitly selected `media.read`.

Key results by the chronological side, placement, clip occurrence, approved sample range, stage,
upstream revisions, source and output clocks, grid and tracking settings. Reverse changes reveal
direction, never the selected side. Supply the analysis to the same installation and placement via
`OwnData`. Commit a result only against the matching snapshot. A tracked spline consists of
time-stamped contours, point identities, validity, confidence and user corrections. A correction
pins a new segment boundary. Invalidate subsequent derived samples up to the next independent anchor.
A failed track is a named gap in coverage. The artist can delimit a valid range, correct a key
or rerun it. Do not extrapolate across a missing cut or inherit the opposite side.

**Proof.** Cut at frame 24 over [22,26). A starts at source 4 on timeline 0. B starts at source 8
on timeline 24. Render A26–29 and B6–9, progress 0, ¼, ½, ¾. At 26 show B10 only.
Check the handles A28–29 and B6–7 separately. A cut that can render them still has to
bind the chosen range for analysis. [Adobe describes](https://helpx.adobe.com/premiere/desktop/add-video-effects/apply-video-transitions/clip-handles-settings.html)
both warned repeats and refusal. For this [FilmCraft test](../apps/filmcraft.md#transition-admission-and-dispatch),
restrict B's In to 7. Refuse the whole cut before editing because frame 22 needs B6.
Track a circle on A and a triangle on B. Reversing the reveal must leave the circle bound to A.
Slip A while its Job finishes. A changed stamp means `Conflict` at adoption. For an
already saved [source-keyed result](../persistence.md#source-stamps-for-analysis), a slip
keeps covered source times valid. Newly exposed times without data have no result.
Then track To after Motion. Hold B10 and key horizontal position to its effect clock.
FilmCraft `project/src/track.rs:194–218` gives positions 6,7,8,9 with Hold Filters off
and 10 throughout with it on. Require four presentation-indexed results and reject late
results after toggling. The [source-keyed example](authoring.md#three-exercises) cannot
index that motion by B10 alone. Withhold this mode until a stage and presentation key
survives save, resume and lookup. Refuse an adjustment requiring an ungranted backdrop.

### Read large inputs without loosening limits

A 64 MiB ordered page cannot carry one full UHD float RGBA image.
See the [UHD and DCI 4K page splits](sapphire-time.md#the-64-mib-boundary) and
[scan order conflict](sapphire-time.md#job-pages-and-private-data). The existing
[region reader](../sdk.md#79-pixels-in-session-code) already works for a resolved render target
under a separate pixel grant. Reuse its grid, tile and range validation. A job with only
`OwnFrames` cannot implicitly acquire that grant or a random-access render target. First use
a graph reduction, a host-created proxy with an explicit quality contract or a
bounded frame where it suffices. Where genuine full-detail analysis is needed propose
a **strip cursor** on the existing authorized input. The host supplies consecutive row
ranges for one resolved frame before advancing its time cursor. Include row pitch, original
origin, grid, plane layout, sample identity, authorized crop, final-row marker and an opaque
continuation. Reject reuse, overlapping requests, changed scope, changed format, cancelled
generation or advancing to the next frame early. Release the current loan before reusing storage.
Host reads count against the same transfer, CPU, call and elapsed limits. The author stages any
retained boundary rows explicitly. A cursor reduces peak bytes. It cannot reduce total work by
declaration or permit stitching together an unauthorized picture.

**Proof.** Compare a regional statistic crossing row 1092 of 3840-wide RGBA32f with a trusted
whole-frame reduction. Change the epoch on the second page. No partial result or old profile
may be committed. Keep random frame access separate. An algorithm requiring arbitrary
whole-frame random access must present a validated full allocation or a different plan.

### Capture a statistic

For SP222–229 expose a host-owned capture button on a numeric parameter or its bound page.
A render plan may read a reduction and use it for that evaluation. It may never write the baseline.
Start with the [bounded capture](sapphire-time.md#selection-and-measurement) and typed
parameter draft. If only summaries are authorized, never fetch pixels. For a weighted
summary beyond the existing offer, consider adding a coverage binding, transform,
channel, inversion and weight rule to StatSpec. Check both inputs under media::Stats
for this paired measurement. Return only the approved mean, contributing count and
region identity pinned to both versions, or Empty. Keep partial sums and masks private.
A second plate or mask needs scope covering its own binding. A page with only display access can
preview but cannot recover a statistic from the preview.

Pressing the button pins frame, region, weights, channels, grant epochs and revision. The host
shows the measured value and its target. Accept makes one ordinary undoable edit under the bound
placement's data authority. Cancel, a zero denominator, an absent guide or an intervening
change leaves the prior value intact. Never substitute a denominator chosen by an undocumented
epsilon. Make an intentional minimum part of the effect and the saved parameter schema.
At render time, prefer an equivalent host reduction where available. Cache by all declared
dependencies. Reject a probe exceeding [probe limits](../compute.md#content-probes).

### Build a designer without another scripting language

Use a bound `ui.page` with native lists, a node graph or a retained clipped canvas.
The **saved** state is a typed value of optical elements or an acyclic recipe.
The **working** state is a private draft. The **device** state is disposable and keyed to the
validated plan. A flare element needs a stable ID, type, relative anchor, color space, size,
render order and optional occlusion. The selected element and panel zoom are view state.
Move the optical pivot using the same coordinate transform as the native viewer and offer numeric
fields for keyboard users. Do not rerun the plugin per pointer sample.

For SP230–231 start with [D129](../needs/checks/motion-contract.md#building-one-effect).
A fixed plugin can scale different internal values directly. In an artist-editable graph,
the current published lane shares exactly one value. To enable offset and multiplier links,
propose just one additional mapping on a numeric child target, `Affine(scale, offset)`,
with identity as the existing case. Source and target must have the same unit, compatible
precision, finite coefficients and a representable result throughout the admitted source range.
Check both endpoints even when scale is negative. Reject conflicts, implicit clipping, invalid
interpolation or more than one writer. Evaluate once on the host at the sampled tick, persist
with the target ID and include the mapping in the dependency key. Test x=0.4 on identity and
0.5x+0.1, yielding 0.4 and 0.3 within the stated precision. Change order and language, reload and undo.

Preview a single graph by staging it on the private bound page. D193 parameter overrides alone do
not describe 30 graphs of different topology. Prefer sequential private previews and cached static
thumbnails. Consider a new host-only immutable preview token only if that fails the author test.
Bind token to digest, host, mount, validated candidate, visible inputs, authorizations and base revision.
Discard on any invalidation. An image displayed by this path is never handed to the plugin as bytes.
Do not allow loading arbitrary binaries, scripts, plugins from other packages or third-party preset data.

## The adapter boundary

The kit validates one descriptor and the minimum access for each entry. A host publishes eligible
slots with versioned operations. A local offer is the intersection of contract, built target, tested
routes and active policy. Lookup is by package identity, digest, entry and stable placement. Never
address an effect by its display title or slot index. These paths are relative to each host's
`crates/` unless prefixed with `apps/`. The [pin audit](../needs/checks/video-contract.md#source-pins)
and the two host plans are the file-level work lists.

### EffectCraft first

At `c365cc90aa69` the stack in `render/src/pipeline.rs:906–919` only includes definitions
returned by lookup. The existing plugin path in `effects/src/plugin.rs:725–728` can return the
input after a failure. Lines 730–732 let a later success clear the error for that ID.
Fail the first of two placements of one effect and succeed on the second. Require a
failure for the first occurrence at the writer even if the shared diagnostic is clear.

1. **Discovery and persistence.** Use one offer resolver in `host/src/lib.rs`, desktop and
   `apps/effectcraft-cli/src/main.rs`. Keep unknown records and stable field/choice IDs through
   edit, copy, undo, backup, recovery and reopen. Keep missing rows visible. Inspect the old
   loader, library, helper, scripts and bundle paths against the
   [replacement list](../migration.md) before cutover. The target has one plugin system.
2. **Attachment and output.** In `render/src/pipeline.rs` resolve every enabled placement to
   a concrete producer or a typed failure and align accelerated groups to the same ordered stack.
   Replace globally keyed plugin errors with occurrence-specific failures. Carry the result
   through the actual viewer, disk cache, queue, frame export, direct video and CLI. A preview
   may retain an explicitly stale display. Final output refuses missing required work.
3. **Sampled inputs.** Replace the boolean choice in `render/src/fx_host.rs:70` with a negotiated
   stage projection. Distinguish the current input prefix, masks, pre-effect image, composited peers,
   prior output and a bound auxiliary plane. Pin transforms, composition path and time. Animate two
   lights and choose the second by identity. The existing scene helper at line 35 cannot substitute
   a single implicit light. Admit path, mesh and camera extras only once both author call and
   renderer prove the projection. This is why AE016, AE019 and AE026 remain partial.
4. **Motion tools.** Bind typed property IDs, selected key identities, time bases, interpolation,
   graph handles, expression ownership and parent transforms to a private edit in the engine.
   Reuse the [operation review](../needs/checks/motion-contract.md). Easing a selected interval
   must preserve unselected neighboring slopes. Refuse a nonlinear time mapping with no unique
   inverse. Reopen a rig and move its controller to prove the live dependency. The
   [automation checks](ae-automation.md) separate missing author edits for paired
   transitions from adapter work such as replacing both ease sides at the same tick.
5. **UI and jobs.** Put generated rows in `ui-egui/src/panels/effect_controls`, handles through
   its viewer, panels through the named dock and run submission through `engine/src/render_queue.rs`.
   Check a second queued render against the exact newer source and preset, while the first keeps
   its approved snapshot. A script or panel never becomes a general worker controller.

See [the complete EffectCraft change list](../apps/effectcraft.md#7-required-changes) and
[implementation units](../apps/effectcraft.md#9-first-work-packages).

### FilmCraft second

At `05825bc05f5a`, `render/src/vfx.rs:121–158` uses pointer equality to stop at an effect,
skips earlier temporal effects in this replay and addresses a track by index. These semantics
cannot produce a stable reusable input reference. The fix belongs in the host and the shared
binding contract, outside any individual effect.

1. **Occurrence and history.** Make clip, adjustment, track, transition side, placement, parameter
   and sequence occurrence identities stable across copy, move, trim, split, reorder and undo.
   Distinguish project format, sequence history, autosave, backup and writer versions.
   Preserve opaque closures through a mixed-history recovery, including unknown blobs and bindings.
2. **Render paths.** In `render/src/lib.rs`, `render/src/effects.rs`, `render/src/vfx.rs` and
   `render/src/plan.rs` share a prefix resolver with cycle and frame limits. Resolve clip effects
   before Motion in owner coordinates. Resolve a transition after the two contributions reach the
   same grid. On an adjustment use the same underlying backdrop for the paired evaluation.
   Exercise nested sequences, selected camera angles, proxies, preview files, accelerated plans,
   off-screen export, frames and sidecars. Require path-specific consumption receipts.
3. **Cut admission.** Connect `edit/src/transitions.rs`, `engine/src/commands.rs`,
   `engine/src/sequence_extras.rs` and `render/src/transitions.rs` to the same source-range resolver.
   Check locks, alignment, restricted subclips, handles, reverse and hold, interior extrema,
   presentation timestamp brackets and additional samples. An explicit empty side differs from a
   disabled clip or failed decode. No silent shortening. A shorter candidate is a new user choice.
4. **Editorial automation.** PR001 and PR011–018 require a role-preserving selection projection,
   markers, exact source and timeline clocks, links, sync locks and a reviewed change list.
   Resolve both pauses of a two-range extraction against one base sequence. Build a private result
   including reachable audio and nested changes, verify the reviewed set has not expanded, then
   commit once. Refuse the whole change when a linked audio track is locked. A palette exposes
   approved typed operations only. It cannot click native menus.
5. **Editor and sound.** In `ui-egui/src/panels/effects.rs`, effect controls and monitor code,
   use typed drag payloads. Show the eligible placement, source range and any missing handle
   before drop. Keep Program and Source gestures in their own spaces. A caption has language,
   time, styling and export implications beyond drawing text. An audio plugin must handle
   latency, layout, tails, cancellation, realtime deadlines and offline rendering separately.
   Test a 5.1 track with unique impulses on each channel before advertising speech tools.

See [the complete FilmCraft change list](../apps/filmcraft.md#7-required-changes) and
[implementation units](../apps/filmcraft.md#9-first-work-packages).

## What artists must see

Use [Craft UI](../ui.md) through the adapter at the actual framework revision. The package carries
typed UI state and events, no toolkit ABI. Keep UI rendering common in source, compiled at each
verified dependency pin. Make these acceptance cases mandatory for the affected product classes.

Start with an additive dock panel in both editors. The first optional body replacement at L3 is
**Info** under `ui.replace`, showing a separately authorized selection name. Disclose what goes
away. In [EffectCraft](../apps/effectcraft.md#5-ui-integration) that includes pixel, time and key
readouts. In [FilmCraft](../apps/filmcraft.md#5-ui-integration) it includes media and sequence
detail. Keep the native panel key, focus, tab position and one-action recovery. Require independent
acceptance for replacing search, key navigation or scope refresh. No hidden panel may poll the guest.

| Artist action | Visible behavior | Failure and recovery |
|---|---|---|
| Install one local file | Host lists effect, follow-up analysis, panel and native variant separately with reasons for unavailable slots, scope and digest | Default off. An app automation event cannot accept the sheet. Preserve genuine assistive actions. Updating never silently approves new content. |
| Apply and animate | Ordinary rows with defaults, units, keys, expressions where supported and host-native undo | Disable halfway through a drag. Discard the draft and prevent cached results from reappearing as current. |
| Design a look | Optional workspace page, keyboard controls, curve or element editor, live private monitor and visible Apply/Cancel | The base remains observable to autosave and export. A page trap closes the draft without affecting the last saved graph. |
| Dock or replace a panel | Stable mount identity, disclosure of provider, host chrome, restored position and one native restore action | Only user-selected eligible bodies from the [host UI lists](../apps/README.md) are replaceable. Never replace consent, error recovery or export approval. Restore built-in body on a fault. |
| Open an absent package | Preserve parameter IDs, expressions, masks, keys, blobs and a named diagnostic | Show exact missing digest and rebind option. A newer version cannot silently claim a saved placement. |
| Analyze or batch | Explicit source range, resource estimate, progress, cancel, stale result and review of changes | No implicit background access. A cancelled job cannot publish a late result. A partly completed file set is reconciled through the broker. |

## Safety and performance are part of the design

**Run short decisions in Wasm.** Use guarded Wasmtime on desktop under [D115–117](../decisions.md).
A planner returns a declarative graph. Validate graph shape, named input roles, transitive scope,
cycles, upper work bounds and live memory before scheduling execution. Guest code makes no
synchronous calls from the pixel path. Keep independent authority contexts for views, processors
and jobs. Revalidate grants on input delivery, cache reuse, state attachment and output handoff.
A shared compiled module is not permission to share mutable instances.

**Run bulk work near the data.** Prefer existing CPU or resident GPU kernels for convolution,
morphology, resampling, distance, flow, reductions and color. Use a bounded shader or tiled CPU
kernel for original math. Keep both a reference and an execution trace. The plugin supplies no
raw device handles or arbitrary native device commands. A native alternative needs its own
consent, platform qualification and [isolated helper](../native.md). If containment cannot be
proven, the native candidate is unavailable. Browser and worker routes qualify separately.

**Do not ask for the network to avoid a design gap.** No cloud sync, loopback, direct devices,
shell commands, generic credentials, arbitrary paths or cross-process application control under
the current [policy](../permissions.md). An explicitly selected local file is a distinct operation.
A panel can offer an offline preview or create an export for the owner. That does not satisfy a
vendor-hosted collaboration workflow. Likewise a local model needs its own rights, operator coverage,
data limits and quality assessment. This plan does not grant use of any vendor assets or weights.

**Prove near-native route by route.** [Earlier scalar trials](../needs/checks/video-contract.md#first-effect)
measured a 1.015× median for one host plan and 8.317× for one guest pixel loop against direct native.
Those results are specific to a historical benchmark. Do not extrapolate them to guarded Wasm,
an actual editor or a complete suite. Run the [qualification protocol](../compute.md#14-performance-contract)
on matched quality, clocks, device and sinks. Use 32 interleaved pairs per short batch. Record
cold compile, warm dispatch, validation, waits, transfers, live bytes, cache misses, cancellations,
tail latency and final delivered frames. The existing targets include 1 ms warm planning,
no extra resident graph pixel copies and 1.10× for a guarded shader versus the equivalent trusted
pass. Report a failed class independently from the classes that pass. Never compensate by quietly
reducing samples or resolution.

### Worked admission checks

Use the [video cost models](performance.md) to extend these lower bounds through
odd mip grids, validation, overlapping temporal loans and the actual output sink.

I checked the following arithmetic separately from any rendering. For an unpadded float RGBA surface,
payload bytes are 16wh. A strip with no other data fits at most floor(64 MiB / (16w)) rows,
capped by image height. Include stride, headers, retained halos and active loans in real scheduling.
The visit column assumes one texel per tap per output pixel. Recompute against the actual
validated kernel, including every repeat and filter. These are optimistic bounds.

| Grid | Bytes per full plane | Rows in one payload | Full-plane reads under the 268,435,456 texel limit | Three new planes in MiB |
|---|---:|---:|---:|---:|
| 1920 × 1080 | 33,177,600 | 1080 | 129 | 94.92 |
| 3840 × 2160 | 132,710,400 | 1092 | 32 | 379.69 |
| 4096 × 2160 | 141,557,760 | 1024 | 30 | 405.00 |
| 7680 × 4320 | 530,841,600 | 546 | 8 | 1518.75 |

- A proposed 13 + 13 tap blur and seven other full-resolution reads cost 273,715,200 visits
  at UHD. Reject before device dispatch. The same shape at 1080p costs 68,428,800. Tiling cannot
  reset the budget. Try a declared separable or pyramid implementation with its own tested error
  profile. Three newly allocated UHD float surfaces also exceed the ordinary 256 MiB allocation
  budget. Reuse a live-compatible scratch surface or explicitly declare and qualify higher needs.
- I enumerated durations 1–64 at every integer sample inside the half-open span. Of 2,080 cases,
  2,016 distinguish quadratic forward progress from its reversed curve. Compare exact rationals
  p² and 1−(1−p)². The first sample of every span is insufficient as the only reversal test.
- I enumerated three samples and three weights independently in {0,1,2}. Of 729 combinations,
  125 have zero total weight or zero weighted signal. The other 604 give 1,812 reciprocal
  match/remove checks for references ½, 1 and 2. All passed exact rational arithmetic.
  Implementations must distinguish an empty region from a valid black signal and handle each
  operation's denominator separately. These checks do not establish floating-point agreement.

### Two placements at a tile boundary

Use the [coverage fixture](../../redesign/pair/README.md#coverage-fixture-v1) twice with
strengths ½ then ¼, full masks and a clear surround. Only the center remains above threshold
after pass one. The second adds (10.5 − 1) / 36 = 19/72 red throughout the clipped 3×3 box.
Expect center red 775/72 and alpha 1. Each in-bounds neighbor has red 55/72 and alpha 91/144.
Outside the box remains clear. Keep the divisor fixed even at an edge.

Put the impulse beside a tile boundary. Omit the second read halo to expose a seam.
Separately send the intact first plane to the writer after both dispatches succeed.
Its neighbor still reads ½ for red and alpha. Reject that plane by
[consumed coverage](../adapter.md#what-reached-the-writer) before publication.
Use the fractions for an independent pixel check on the successful run.

### What survives a restart

Use these controls at the [existing gates](../roadmap.md#first-dependency-graph).
Paths start at `crates/` in the [pinned trees](../../redesign/BASELINES.md).

| Proof | Change one condition | Required observation |
|---|---|---|
| Preserve · two inert PR031 fixtures | Save the same entry at two different digests. Remove one build, edit a title and recover from history. Repeat with an unidentified legacy copy. | Preserve each graph, lane map, pin and unknown bytes with its owner. Keep the unresolved copy inert. Archived kit `68bd8c3e27f5`, `plugin-adapter/src/saved.rs:52–54,89–100`, compares only pairs of present digests and can record installed metadata by plugin ID. That summary cannot restore placements. |
| E1 and E3 · inspection and execution | Inspect an entry with a detectable first call. Later, after separate activation, put a private value in the pure entry’s instance. Revoke while it waits, reopen the same document and regrant. | Require zero calls during inspection. EffectCraft `plugin/src/wasm.rs:129–138` invokes exports to read metadata. Keep that loader out of inspection. The [new authority](../engine.md#62-authority-contexts) must see neither old memory nor the parked reply. Test [resumable Jobs](authoring.md#three-exercises) separately when offered. |
| E7 and F4 · interrupted delivery | Pair each movie with a synthetic sidecar. For a caption route use a [single-stream SRT](https://helpx.adobe.com/premiere/desktop/render-and-export/export-files/export-caption-tracks.html) carrying the same item code. Revoke before broker handoff, immediately after it, then between moves in separate runs. Uninstall and restart. | Before handoff preserve the old pair. After it only the [broker](../permissions.md#8-revocation-and-publication) may settle that set. Replace one file externally with identical bytes and a new object identity. Preserve it and block uncertain recovery. No partial success, guest restart or later item. |
| L2 · retry a range in PR085 | Occupy the old name after a failed export. FilmCraft `engine/src/export_tools.rs:718–734,1143–1158` skips the queued project in serialization and can change the retry path. | Prove the frozen revision independently. Require fresh review for a changed destination and a new run stamp. Reconcile the [host journal](../permissions.md#who-can-observe-a-result) even when the guest sees zero files. |

## Delivery order and stop conditions

1. **Prove the writer first.** Run Base, E0, D-read, R and A before trusting a plugin render.
   Deliberately bypass an enabled operation, swap equal-size source frames and reuse a stale file.
   Require a failing check in each case. Develop kit, format preservation and trusted UI prerequisites
   in parallel with the EffectCraft fixture. No new format writes before prior-reader protection.
2. **Prove the same package.** Follow the [dependency graph](../roadmap.md#first-dependency-graph).
   Kit and A precede E1. Preserve and Trust precede E2. Draft precedes E5 and F1.
   Join E4 and E5 at E6. Freeze at E8 and repeat through F5. Include a CPU host graph and
   separate guest kernel. Use the precise [coverage fixture](../roadmap.md#what-the-video-comparison-must-show)
   with explicit channel arithmetic. The SDK's introductory straight-channel glow has a different
   coverage rule. In the fixture, a neighbor with 0.25 alpha receiving 0.5 light must reach 0.625.
   Freeze package and module digests. No FilmCraft-specific rebuild. Decode and verify every claimed
   output route, including a writer deliberately reading the wrong successful plane.
3. **Extend by bottleneck.** After E8 test the designer with its owning effect in a
   separate package. Preserve the F5 input. [FilmCraft transitions](../roadmap.md#other-work-in-the-first-hosts)
   require F5 and the two-input driver. Prove asymmetric reversal, a typed guide, a bounded
   motion sample, history and capture separately. Repeat rejection, stale cache, cancellation
   and reopen checks for each. Text follows F5 independently of those trials.
4. **Prove specialized tools.** Add the editable graph, flare designer, corrected tracking,
   rigging command, two-range editorial cut, caption export, codec seek, isolated helper and local
   inference in separate deliverables. Each starts with a narrow target and an explicit refused
   workflow from the inventory. Never use a successful effect to qualify arbitrary automation.
5. **Promote only proven routes.** Store app and library revisions, target, offer, active grants,
   dependency fingerprints, test inputs, expected results, actual dispatch, frame coverage, decoded
   artifacts and measurement traces. A failure withdraws the affected candidate and preserves the
   project. A plan, a manual citation or a validator passing cannot substitute for those records.
