# D04 · One request from capture to publish

**15 December 2026 · r2, agreed direction, not frozen, not independently reviewed.** Fable wrote r1. Astra read it
at home `2b97b3d2d23e` in task A3 and voted *revise* on the life cycle, memory, runtime placement and checkpoint,
and *withhold* on the consumer table. This revision takes every A3 change. Objections A3-O1, A3-O2 and A3-O3 stay
open until the observations in [section 6](#6-open-objections) exist. The consumer table is **a positive list, not
a finished census**: the three host designers (tasks H1, H2, H3 in the [queue](QUEUE.md)) own its completion.
Evidence is the [source map](D01-source-map.md). Votes are in the [merge record](D03-merge.md). The performance and
evidence standard is in [D10](D10-evidence.md). No code ran for anything on this page.

## 1. Two kinds of request, one life cycle

A **render request** asks a pure node for pixels or samples. It never touches undo. A **change request** lets a
session entry propose an edit. Both pass through the same states and the same final recheck.

```text
capture ─► declare ─► resolve ─► admit ─► run ─► check ─► publish once
   │          │          │         │        │       │          │
   └──────────┴──────────┴─────────┴────────┴───────┴──► discard
                         (stale · denied · cancelled · failed · over budget)
```

| State | Who acts | What is fixed there | Can fail with |
|---|---|---|---|
| Capture | Editor, on its own thread | The **ticket**: an immutable document snapshot, root authority (package digest, grant generation), request generation, placement occurrence, the one consumer it is for, and the output demand (region, scale, quality, layout). Parameter values are read from the snapshot at effect time | Not hosted here, off, denied |
| Declare | Kit runs guest `plan`, or reads a cached plan | The graph and every read the guest asks for, each with a temporal basis, stage and edge rule ([D13a](D13a-temporal.md)). **No input is resolved before this** | Undeclared read, bad plan |
| Resolve | Editor, through the temporal host | The actual input for each declared read: which picture, from which decode, at which stage. A plan that needs to see data before it can declare more gets **bounded probe rounds**, each with its own admission and checked leases | Unsupported basis, missing input, probe limit |
| Admit | Kit, with the editor's memory and device limits | The **sealed request**: expanded graph, transitive dependencies, actual sample identities, peak live bytes on CPU and device, cumulative device work, worker count | Over budget: wait, shrink tiles, or refuse. Never a silent lower quality |
| Run | Kit workers. Host kernels and shaders run host code. Custom kernels run guest code over lent tiles | A private result nobody else can see | Trap, timeout, device loss, cancel |
| Check | Kit | Result layout, extent, finiteness, coverage of every requested tile | Invalid output |
| Publish | Editor, on its commit path | Recheck grant generation, occurrence still present with the same pin, the ticket's snapshot still the one the consumer wants, not cancelled, consumer still open. Then hand over once | Stale, revoked, cancelled |

**Rules that came from A3.**

- A changed decode invalidates every piece of work that depends on it. The sealed request names actual sample
  identities, so "the same timestamp" is not enough ([A2-O2](D03-merge.md#open-objections-after-r2)).
- Eligibility is rechecked at four points, not one: cache lookup, cache insertion, device submission and
  publication.
- A **live document revision** and an **immutable queued export snapshot** are different things. Editing the live
  document does not cancel an export the user deliberately queued. The queued item revalidates its own dependency
  closure and current authority when it runs.
- One execution may serve several tickets. Each ticket settles separately. A revoked waiter cannot cancel another
  authorised consumer.
- A writer's final commit is the guarded hand-over of the whole durable output set, sidecars included.
- A private Job choice has its own review generation and is revalidated at adoption.
- Cancellation closes publication at once. Resources are reclaimed when the work actually retires, which can be
  later. Killing a process does not undo a host submission that was already accepted.

A discarded request leaves the previous result in place only where the consumer allows a marked stale preview. It
can never supply fresh analysis, an adoption or a delivery. A published render goes to exactly the consumer on its
ticket. A published change is one host transaction and one undo step. A render tile never enters undo.

**Placement states.** Ready, pending, failed (with reason), missing, off, denied, stale. A state belongs to
**occurrence × evaluation generation × route**, not to the plug-in id and not to the placement as a whole. Two
placements of one plug-in can differ, and one placement can be ready on the viewer route and failed on an export
route. This replaces the quiet failures both shipping hosts have today ([D01](D01-source-map.md)).

## 2. Every consumer of pixels, per editor

A consumer is any code path that shows, samples or writes a picture. Expressions, derived edits, cached surfaces
and writer intermediates are consumers too. Each row takes one of four dispositions: **driver** (runs through the
ticket path), **frozen** (uses pixels saved at adoption, or is explicitly historical), **refuse** (marked preview,
or the operation stops in preflight with the placement named), **source scope** (works on the source by definition
and never shows occurrence effects). An unlisted consumer is a design defect. Each row needs a fixture that
substitutes a stale or bypassed result at its real hand-off; none exists yet.

Rows marked *A3* were added or corrected by Astra. Paths are relative to each editor's repository at its pin.

| Editor | Consumer | Today | Disposition |
|---|---|---|---|
| EffectCraft | Viewer, CPU walk and GPU walk | Two independent layer walks | Driver, both |
| | Frame served from disk cache before render (`crates/ui-egui/src/frames.rs:2152`) | Key has no grant or package generation | Driver. Add generations to the key, check the grant on hit |
| | Thumbnails (`crates/engine/src/session/render.rs:87` `thumbnail_job`) · *A3* | One job serves compositions and raw footage | Split: composition thumbnails are driver at draft quality or show the state badge; raw footage is source scope |
| | Scopes (`cmd/panels_cmds.rs:166` `scope_frame`), snapshots (`cmd/viewer_cmds.rs:157` `take_snapshot`), locked panes · *A3* | Capture a frame outside the viewer walk | Driver for captures. A retained snapshot is frozen and labelled historical |
| | Background frame replies (`background/remote.rs:456`) · *A3* | Remote execution of a frame | Refuse until remote execution is qualified |
| | Expression sampling (`crates/expr/src/sample.rs:65` `render`, `sample_image`) · *A3* | Own cache, with a pre-effect and a post-effect branch | Post-effect sampling is a driver dependency with failure propagation: a synthetic transparent answer would change another layer. Pre-effect sampling is source scope |
| | Tracking and auto-trace (`cmd/autotrace.rs:110`) · *A3* | Read the layer before effects | Source scope for the outer layer. Driver for any nested composition they consume |
| | PNG frame, clipboard (`crates/engine/src/cmd/comp_more.rs:273`) | Direct `Session::render` | Driver |
| | Create Proxy (`cmd/proxy.rs:172`, attached at `render_queue.rs:952`) · *A3* | Queues a composition and attaches the result | Driver, plus an explicit bake identity and attachment meaning |
| | Render queue: sequences, GIF, WebM, movies | `FileExporter`, with a direct GPU YUV420 hand-off | Driver. The receipt follows the plane the encoder accepted |
| | Sequence skipping (`crates/export/src/lib.rs:388`) · *A3* | Skips a frame whose file exists | Off for affected outputs unless the earlier bytes and full provenance verify |
| | Layered PSD and EXR (`cmd/frame_export.rs:50` layer isolation) · *A3* | Excludes adjustments, changes solo, opacity and blend | One-input arity does **not** establish that a layer can be delivered alone. Needs independent recomposition and editable meaning for the claimed format, else bake or refuse (D13d, task GR1) |
| | Structural vector export | Not a raster route | Refuse with the placement named |
| FilmCraft | Program viewer, CPU and GPU plan | Shortcuts can skip the stack | Driver. Detect bindings before native filtering and shortcuts |
| | Sequence items (`crates/render/src/lib.rs:878` `render_item` calls `render_seq`) · *A3* | A nested sequence renders through its own stack | Driver for the sequence's internal placements, without applying the enclosing clip twice. D01's blanket "item target is source scope" was wrong |
| | Source monitor, trim, bin and timeline thumbnails, source stills · *A3* | Item target | Source scope **for raw media only** |
| | Multicam grid and angle thumbnails (`crates/render/src/multicam.rs:73`) · *A3* | Separate renders | Driver |
| | Colour match (`crates/engine/src/color.rs:517` `apply_match`) · *A3* | Current clip excludes the grade being solved; the reference is a sequence render | Driver on both, with distinct stage identities, before the edit is made. Raw mask tracking stays source scope |
| | Render previews (`crates/ui-egui/src/frames.rs:1620`) | Served by content hash before live planning | Driver when written. The hash gains package and grant generation. A hit rechecks authority and dependencies on read |
| | Proxies | Made from the source item, substituted upstream | Source scope |
| | Scopes (`crates/ui-egui/src/panels/scopes.rs:82`) · *A3* | SDR reads the cached Program picture. PQ renders working pixels on its own | Split. Both are drivers. Check the signal cache as well as the picture |
| | Export: CPU, GPU float, **direct GPU RGBA8 bytes** (`crates/export/src/pipeline.rs:288`) | The direct branch skips `finish` | Driver on all three. Keep the direct-byte refusal for a sequence with any bound placement until it is independently qualified |
| | Stills, GIF, numbered pictures | Separate routes | Driver |
| | XML, EDL, OTIO interchange | Translate the edit | Refuse silently lossy writes: preflight names each placement that will be dropped, or bakes on request |
| | Selection project | Native subset | Carries the placement records and their blobs. Preservation is a separate structural duty (task A4) |
| PhotoCraft | Canvas composition (`crates/compose/src/content.rs:286`) · *A3* | Reads the smart object's **cached surface** (`crates/doc/src/lib.rs:882`). It does not re-run the stack | Driver for the stack render. Provenance must travel through materialised surfaces, stack stages, composition prefixes and GPU textures |
| | Smart-filter stack render (`smart_cmds/rendering.rs:587`, key at `smart_cmds/stack_cache.rs:51` `filter_key`) · *A3* | Checks command authority before stage reuse. The key has no package or grant generation | Driver. Add both generations to the key |
| | Copy Merged (`cmd/edit_cmds.rs:335`), Stamp Visible and Stamp Down (`engine-paint/src/cmd/stamp_cmds.rs:47`), sampling, channel calculations, analysis, brush sampling (`brush_cmds/mixer_live.rs:104`), filter dialogs · *A3* | Read the composite to make a new edit | Driver on live inputs, or refuse the derived edit. Adopted pixels are frozen |
| | History thumbnails (`crates/ui-egui/src/app/thumbs.rs:33`) · *A3* | Small renders of past states | Frozen, explicitly historical |
| | Native save (`crates/io/src/lib.rs:1378`) · *A3* | Writes a thumbnail, a composite preview and an optional full composite | Keeps unavailable live records safely. Makes current previews only from qualified inputs, else omits or marks them. **An editable save must stay possible without the guest** |
| | Layered PSD and PSB, TIFF, ORA, PDF, flat export, layer export, video frames, batch | Each its own writer | Frozen pixels always exist for a destructive apply. A live filter renders through the driver or the export stops |

**The rule this table enforces.** PhotoCraft's destructive apply and generative fill save accepted pixels, so
their documents stay correct with the plug-in gone. A live filter and every EffectCraft and FilmCraft placement
depend on the plug-in at render time, so their exports stop rather than write a plausible frame without it.

## 3. Memory, with numbers

One 3840 × 2160 frame is 66,355,200 bytes (63.28 MiB) at RGBA16F and 132,710,400 bytes (126.56 MiB) at RGBA32F.
The figures below leave out padding, heap, decoders, intermediates, history and retained work. They are
**subtotals of named planes, not peaks**. A peak needs the schedule: which allocations are distinct, what each
instance reserves at most, and when each one retires.

| UHD working set | MiB | Derivation |
|---|---:|---|
| Six RGBA16F planes | 379.69 | 6 × 63.28 |
| Six RGBA32F planes | 759.38 | 6 × 126.56 |
| Five host inputs plus six guest planes, 32F | 1,392.19 | 11 × 126.56. This was r1's "1.36 GiB" |
| The same plus a distinct assembled host output | 1,518.75 | 12 × 126.56 (1.48 GiB) |
| Five 272² inputs plus one 256² output, 32F | 6.64 per worker | (5 × 272² + 256²) × 16 bytes |
| Six host planes plus four such tile sets | 785.95 | 759.375 + 4 × 6.6445 |
| The same plus four staging sets in a runner | 812.53 | adds 4 × 6.6445 |

The 135 tiles of a UHD frame describe work, not 135 resident instances.

**Admission rules (from [limits](../../limits.md) sections 3 to 6, applied independently).** A Processor defaults
to 128 MiB. A span is at most 64 MiB. A whole-frame exception must be declared. The app pool, each device
allocation and cumulative device visits are each counted. Six newly allocated 16F planes (379.69 MiB) exceed the
256 MiB default device allocation, so the five-frame device route needs resident inputs or a declared exception,
and resident inputs still count toward peak. Cumulative device work has its own cap: a direct five-frame 3 × 3
neighbourhood at UHD is 5 × 9 × 8,294,400 = 373,248,000 input visits, above the `device.texels` cap of
268,435,456, and smaller tiles do not reset that cap. Whether such a filter fits at all is question D13f (task C2).

**Release points.** An input lease ends at its last reader or device fence, not mechanically at publish. On an
export the window slides, so frame *t−2* is released when its last reader retires. Back-pressure is at admit: a
request that does not fit waits for a release, and a request that can never fit is refused with the number it
needed. Global work (optical flow, attention) cannot tile; it is admitted only as an exact multi-pass or
checkpointed plan, else refused. Wasmtime's own limiter counts linear memory and tables only and excludes some
allocations. Host frames, device memory, decoder storage and model weights are the kit's to count.

## 4. Where guest code runs on macOS (F1-O2)

Observed: none of the three editors' hardened-runtime entitlement files carries a code-generation exception.
EffectCraft's and PhotoCraft's are empty. FilmCraft's allows microphone input
(`plugins-filmcraft/packaging/macos/entitlements.plist:10`). These are packaging inputs; no signed artifact was
inspected. Public evidence read 15 December 2026, not tested on a signed build: an embedder reports needing a
code-generation entitlement for the compiling runtime; the portable interpreter is documented as about an order of
magnitude slower.

| Option | Editors change | Custom kernel speed | Isolation | Cost |
|---|---|---|---|---|
| (a) Entitlement in each editor | Signing configuration in three apps, held for audit by the space rules | Compiled | In process: a guest that exhausts memory pressures the editor | Weakens the hardened runtime of the whole editor |
| (b) One small signed **runner** process that alone has the entitlement | None to editor signing. Editors talk to the runner over a local channel with shared-memory buffers | Compiled | Process boundary. Kill ends guest work. It does **not** revoke host work already accepted | A second executable to package, sign and qualify. Staging copies. Unmeasured |
| (c) Interpreter in process | None | Interpreter, as both shipping hosts are today | In process | Custom kernels stay slower than compiled. Outside guidance suggests about ten times. No editor measurement exists, so the ratio is withdrawn as a claim ([register](LIMITS.md#claims-withdrawn)) |

Graph and shader routes run host code for pixels, but their **planning is guest code** and is charged to this
choice too, as are session entries and Job orchestration. **Both leads recommend (b)**, with one call per frame per
worker carrying a tile list, so message cost does not scale with tile count. The experiment, its arms and the
decision rule are in [D10](D10-evidence.md#d13b--signed-hardened-macos-experiment). The complete runtime,
permission and lifecycle contract is task C1. Until measured this is a proposal. It is also an owner decision,
because (a) changes signing.

## 5. Checkpoint

- **An author can express, on paper:** a pure node with named inputs, a temporal basis, stage and edge rule per
  read, a declared layout, and a session entry that proposes one change. Nothing in r2 adds author-facing surface.
- **Each editor must change:** route every consumer in section 2 through the driver or give it one of the three
  other dispositions; add package and grant generation to its cache keys; hold a state per occurrence, evaluation
  generation and route; resolve inputs after the guest declares them.
- **The user sees:** a state on the placement itself, a named placement when an export stops, and a stale preview
  only where it is marked as stale.
- **What can still go wrong:** a consumer missing from section 2 (the census is not finished); a cache hit that
  predates a revocation; the runner measurement failing, which would force (a) or (c); device work that exceeds a
  cumulative cap no tile size can lower.

## 6. Open objections

| ID | Raised by | Objection | Withdrawn when |
|---|---|---|---|
| A3-O1 | Astra | Inputs were fixed before declared needs; consumer identity was incomplete | The revised ticket exists and independent checks reject a stale expression result, a stale sequence thumbnail and a stale materialised smart surface |
| A3-O2 | Astra | Memory subtotals omit overlapping ownership and cumulative work | A schedule with checked peak, transfers and retirement admits or refuses each worked case correctly (task C2) |
| A3-O3 | Astra | One custom-kernel comparison cannot settle runtime placement | Signed D13b results cover planning, sessions, kernels, failure and reclamation under agreed thresholds |

r2 answers A3-O1 in text only. Text does not withdraw it.
