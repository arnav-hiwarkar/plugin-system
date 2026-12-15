# D04 · One request from capture to publish

**15 December 2026 · Fable draft r1, not frozen, not yet read by Astra.** It turns the BRIEF's
[execution proposal](BRIEF.md#candidate-contract-to-simplify-or-replace) into states, a per-editor consumer
table, memory arithmetic and the runtime placement choice. Evidence is the [source map](D01-source-map.md).
Agreements and open differences are in the [merge record](D03-merge.md). Back to the [queue](QUEUE.md).

## 1. Two kinds of request, one life cycle

A **render request** asks a pure node for pixels or samples. It never touches undo. A **change request** lets a
session entry propose an edit. Both pass through the same six states and the same final recheck.

```text
capture ─► plan ─► reserve ─► run ─► check ─► publish once
   │         │        │        │       │          │
   └─────────┴────────┴────────┴───────┴──► discard (stale · denied · cancelled · failed · over budget)
```

| State | Who acts | What is fixed there | Can fail with |
|---|---|---|---|
| Capture | Editor, on its own thread | The **ticket**: package digest, entry, placement occurrence, grant generation, document revision, parameter values at effect time, resolved input identities, requested region, scale and quality, and the one consumer it is for | Not hosted here, off, denied |
| Plan | Kit runs guest `plan`, or reads a cached plan | The graph, every read with its temporal basis, the output layout | Undeclared read, bad plan |
| Reserve | Kit, with the editor's memory and device limits | Peak live bytes on CPU and device, worker count | Over budget: wait, shrink tiles, or refuse. Never a silent lower quality |
| Run | Kit workers. Host kernels and shaders run host code. Custom kernels run guest code over lent tiles | A private result nobody else can see | Trap, timeout, device loss, cancel |
| Check | Kit | Result layout, extent, finiteness, coverage of every requested tile | Invalid output |
| Publish | Editor, on its commit path | Recheck grant generation, occurrence still present with the same pin, revision still the captured one, not cancelled, consumer still open. Then hand over once | Stale, revoked, cancelled |

A discarded request leaves the previous result in place and sets a **placement state** the user can see. A
published render goes to exactly the consumer on its ticket. A published change is one host transaction and one
undo step. A render tile never enters undo.

**Placement states.** Ready, pending, failed (with reason), missing, off, denied, stale. The state belongs to the
placement, not to the plug-in id. This is the fix for the quiet failures both shipping hosts have today
([D01](D01-source-map.md)).

## 2. Every consumer of pixels, per editor

A consumer is any code path that shows or writes a picture. Each row must take one of four dispositions:
**driver** (runs through the ticket path), **frozen** (uses pixels saved at adoption), **refuse** (marked
preview, export stops in preflight with the placement named), **source scope** (works on the source by
definition and never shows occurrence effects). An unlisted consumer is a design defect.

| Editor | Consumer | Today | Disposition |
|---|---|---|---|
| EffectCraft | Viewer, CPU walk and GPU walk | Two independent layer walks | Driver, both |
| | Frame served from disk cache before render (`crates/ui-egui/src/frames.rs:2152`) | Key has no grant or package generation | Driver. Add generations to the key, check the grant on hit |
| | Thumbnails | RGBA8 over a background | Driver at draft quality, or the placement state badge |
| | PNG frame, clipboard (`crates/engine/src/cmd/comp_more.rs:273`) | Direct `Session::render` | Driver |
| | Render queue: sequences, GIF, WebM, movies | `FileExporter`, with a direct GPU YUV420 handoff and `skip_existing` | Driver. The receipt follows the plane the encoder accepted |
| | Layered PSD and EXR (`frame_export.rs:50` `isolate`) | Solos each layer | Driver per layer for one-input effects. Two-input results: refuse or bake, decided by D13d |
| | Structural vector export | Not a raster route | Refuse with the placement named |
| FilmCraft | Program viewer, CPU and GPU plan | Shortcuts can skip the stack | Driver. Detect bindings before native filtering and shortcuts |
| | Render previews | Served by content hash before live planning | Driver when written. Hash gains package and grant generation |
| | Proxies | Made from the source item, substituted upstream | Source scope |
| | Source monitor, bin and timeline thumbnails | Source item | Source scope |
| | Scopes | Cached Program picture, or a separate render for PQ | Driver through the Program picture |
| | Export: CPU, GPU float, **direct GPU RGBA8 bytes** | The direct branch skips `finish` | Driver on all three. The direct branch is closed to a sequence with any bound placement until it is qualified |
| | Stills, GIF, numbered pictures | Separate routes | Driver |
| | XML, EDL, OTIO interchange | Translate the edit | Refuse silently-lossy writes: preflight names each placement that will be dropped, or bakes on request |
| | Selection project | Native subset | Carries the placement records and their blobs |
| PhotoCraft | Canvas, GPU composition and CPU `render_cached` with prefix reuse | Smart-filter stack re-run | Driver for live filters. Frozen for applied pixels |
| | Save: native document and its previews | Atomic write | Frozen pixels plus the placement record |
| | Layered PSD and PSB, TIFF, ORA, PDF, flat export, layer export, video frames, batch | Each its own writer | Frozen pixels always exist for a destructive apply. A live filter renders through the driver or the export stops |

**The rule this table enforces.** PhotoCraft's destructive apply and generative fill save accepted pixels, so
their documents stay correct with the plug-in gone. A live filter and every EffectCraft and FilmCraft placement
depend on the plug-in at render time, so their exports stop rather than write a plausible frame without it.

## 3. Memory, with numbers

One 3840 × 2160 frame is 66,355,200 bytes (63.3 MiB) at RGBA16F and 132,710,400 bytes (126.6 MiB) at RGBA32F.

| Route for a five-frame window | Peak live set | Note |
|---|---|---|
| Graph or shader, device resident | 5 inputs + 1 output + intermediates on the device: 380 MiB at 16F before intermediates | No CPU copy. Device limits are cumulative across placements |
| Custom kernel, whole frame, 32F | 6 host planes (759 MiB) + one linear memory holding 5 inputs and 1 output (759 MiB) = **1.48 GiB** (1,518.75 MiB) | Over PhotoCraft's present 512 MiB per-instance cap. Refuse by default |
| Custom kernel, 256 px tiles with an 8 px halo, 32F | (5 × 272² + 256²) × 16 bytes = **6.64 MiB per worker**, 135 tiles per frame | Only for bounded reach. A global operation (optical flow, attention) cannot tile and must use a host service or the shader route |

Release points: an input lease ends at the last reader in the plan; the output lease passes to the consumer at
publish; on an export the window slides, so frame *t−2* is released when frame *t* publishes. Backpressure is at
reserve: a request that does not fit waits for a release, and a request that can never fit is refused with the
number it needed. Wasmtime's own limiter counts linear memory and tables only. Host frames, device memory,
decoder storage and model weights are the kit's to count.

## 4. Where guest code runs on macOS (F1-O2)

Observed: none of the three editors' hardened-runtime entitlement files carries a code-generation exception (EffectCraft and PhotoCraft are empty, FilmCraft allows microphone input). Public evidence (15 December 2026,
not tested on a signed build): an embedder needs a code-generation entitlement for the compiling runtime; the
portable interpreter is documented at about ten times slower.

| Option | Editors change | Custom kernel speed | Isolation | Cost |
|---|---|---|---|---|
| (a) Entitlement in each editor | Signing configuration in three apps, held for audit by the space rules | Compiled | In process: a guest that exhausts memory pressures the editor | Weakens the hardened runtime of the whole editor |
| (b) One small signed **runner** process that alone has the entitlement | None to signing. Editors talk to the runner over a local channel with shared-memory buffers | Compiled | Process boundary: kill is a certain cancel, guest memory is not editor memory | A second executable to ship and qualify. One message per call. Unmeasured |
| (c) Interpreter in process | None | Interpreter, as both shipping hosts are today | In process | Custom kernels stay about ten times slower than compiled |

Graph and shader routes run host code and are unaffected by this choice. Only `plan`, custom kernels and session
entries are guest code. **Both leads recommend (b)** (Astra in task A2), **with one call per frame per worker carrying a tile list,
so message cost does not scale with tile count.** The deciding measurement is one custom kernel on a 4K frame,
in process against the runner, on signed hardened builds on the same Mac, with epoch checks on. Fable's proposed
rule: accept (b) if warm p95 is within 5% of in process. Astra's rule: the shared-kernel route must hold p95 at or
under 1.10 times native and the preview deadline, with custom kernels qualified separately. D10 settles the rule.
Until measured this is a proposal. It is also an owner decision, because (a) changes signing.

## 5. Checkpoint

- **An author can express:** a pure node with named inputs, a temporal basis per read, a declared layout, and a
  session entry that proposes one change. Nothing in this draft adds author-facing surface.
- **Each editor must change:** route every consumer in section 2 through the driver or give it one of the three
  other dispositions; add package and grant generation to its cache keys; hold a per-placement state.
- **The user sees:** a state on the placement itself, a named placement when an export stops, and the previous
  result kept on any discard.
- **What can still go wrong:** a consumer missing from section 2; a cache hit that predates a revocation; the
  runner measurement failing, which would force (a) or (c); device memory that no reservation can see.
