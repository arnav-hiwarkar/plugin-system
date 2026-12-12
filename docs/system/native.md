# Native plugins

12 December 2026 · API 4 · [System spine](00-spine.md)

This is a specification. The proposed tier has not been built or measured. All limits and performance
figures are qualification targets unless they describe the archive or follow from arithmetic.

**Wasm is the default. Native runs only in a contained helper on a qualified desktop system.**
The editor never maps package code as executable, even to inspect it, run a test or read a version.
A signature, an administrative policy and a developer switch cannot make an exception.

## 1. Choose the work first

An author chooses a path per pass. Start with the data already in the host.
A blur between two GPU passes should stay there. Compiling the blur for the local CPU adds a readback.
A model supported by the inference service needs only a model asset and a plan.

| Need | Path | Reason to choose it |
|---|---|---|
| Existing operations, including FFT, colour, resampling and inference | Graph | The host can fuse, cache, tile and schedule the plan. |
| A new per-pixel operation or parallel reduction | Shader | The host validates WGSL and keeps textures on its device. |
| New CPU math, shaping a typed buffer, portable DSP | Wasm kernel | SIMD, one build and no native grant. |
| A required library cannot target Wasm, or a measured kernel misses its budget | Native | The same call can use the target CPU and linked machine code. |
| A tool, panel, command or file picker | Wasm session and host services | Native grants no extra document, UI or file access. |

Four workloads justify the extra build and qualification work.

- ML inference with a custom CPU runtime or operator that the host cannot run. Supply weights as buffers.
- A codec or vendor library with a memory API. Supply input bytes and a bounded destination.
- Large existing C or C++ DSP, including tuned vector routines. Qualify offline and live use separately.
- A hardware SDK's CPU library that can consume brokered data. Direct driver access remains unavailable.

A dependency that opens a device, calls a licence server, starts a daemon, creates a thread pool or needs
a JIT fails the first profile. A future `devices` grant still routes through the host.
Measure the entire pass, including startup, copies, scheduling and any GPU transfer.
Use identical inputs, quality, precision, output checks and warm state for each candidate.
Report cold time, steady throughput, tail latency, peak memory and missed deadlines separately.
Keep the portable path when it meets the budget and supports the workload.

## 2. Author and package

### Build from one crate

The author implements a kind once with `craft-plugin`. The SDK selects its shim by compilation target.
The family features, entry ids, parameter ids, extensions, operations and saved state schema stay the same.
Register entries with the `Plugin` builder and `craft_plugin::export!(plugin)`. Declare extensions through
`type Ext = (Req<A>, Opt<B>)`. A slot must offer each required extension at a compatible version and within
its limits. Both variants see the same negotiated set.
An optional Cargo feature selects linked code. A portable implementation can also build unchanged for native.

```toml
[lib]
crate-type = ["cdylib"]

[features]
default = []
native = ["dep:room-sys"]

[dependencies]
craft-plugin = { version = "4", features = ["audio"] }

[target.'cfg(not(target_family = "wasm"))'.dependencies]
room-sys = { path = "room-sys", optional = true }

[profile.release]
panic = "abort"
```

```rust
#[cfg(all(feature = "native", not(target_family = "wasm")))]
use room_sys::process;

#[cfg(not(feature = "native"))]
use portable::process;

#[cfg(all(feature = "native", target_family = "wasm"))]
compile_error!("Build the native variant for a desktop target");

fn render(input: &[f32], output: &mut [f32]) -> Result<(), RoomError> {
    process(input, output)
}
```

`room-sys` is the author's safe wrapper. Build target objects in its Cargo build script with a target
compiler, fixed flags and a pinned source revision. Link a position-independent static archive into the
`cdylib` where supported. Hide its symbols. Use a C wrapper for C++ and catch exceptions inside it.
Use caller-owned buffers, explicit sizes and status codes. Free any library allocation in that library.
Disable runtime downloads, CPU auto-tuning that writes files and implicit worker threads.
Keep build scripts, compiler plugins and vendor tools on the author's machine. Installation runs none.

```text
craft-ext build
craft-ext build --native
craft-ext build --native --target aarch64-apple-darwin
craft-ext test
craft-ext pack
craft-ext inspect room.craftplugin
```

The first build targets core Wasm without WASI. The second targets the local Rust host triple.
`--target` requires the matching linker, system SDK and dependency artifacts. Fail on a missing toolchain.
`--native` enables the crate's `native` feature when declared. It never activates the result.
Build in separate target directories with a locked dependency graph. Record the target and feature set.
Collect selected artifacts from the same source and descriptor revision. Refuse stale or missing variants.
Run portable and native fixtures through `craft-plugin-test` on qualified targets. Cross-compilation alone
does not satisfy that check. Test decoded state, outputs, latency declarations and failure behavior together.

### One package

```text
room.craftplugin
  plugin.json
  wasm/room.wasm
  native/x86_64-unknown-linux-gnu/libroom.so
  native/aarch64-apple-darwin/libroom.dylib
  native/x86_64-pc-windows-msvc/room.dll
  assets/hall.bin
```

Every native variant uses the same build-time entry descriptor as its portable counterpart.
Only `craft-ext build` calls the module's `craft_descriptor` export, once on the author's machine in the engine
with no host calls served. Without that export, supply `[[entry]]` rows in `Craft.toml`, including native-only entries.
`craft-ext pack` writes the description to `plugin.json` with the final member metadata.
Hosts, installers and `craft-ext inspect` learn the entry contract only from `plugin.json`.
Installation and binding run no package code. The helper never loads a library to describe a package.
The deterministic ZIP and its SHA-256 content index cover all targets. A platform signature changes bytes.
Finish platform signing before indexing. A member digest addresses those final bytes within the package.
No self-digest field in the manifest. No second package identity for native.
The following fields are the native part of the generated variant record in `craft-plugin-wire`.

| Field | Required value |
|---|---|
| Entries | Sorted stable entry ids, each with the same kind version and descriptor as its portable variant if present. |
| Triple | Exact Rust target triple, one unambiguous image per entry and triple in this profile. |
| ABI | API 4, native descriptor revision, pointer width 64, little endian and platform C calling convention. |
| CPU features | Sorted minimum ISA extensions above the triple baseline, including OS register-state support. |
| Minimum system | OS version or kernel floor, runtime family and minimum runtime or symbol versions. |
| Library | Canonical regular member under `native/<triple>/`, byte length and SHA-256. |
| Load closure | Every transitive import edge, resolved to a pinned member or a named system library in the qualified profile. |
| Members | Canonical path, size, target, image type and SHA-256 for every packaged dependency. |
| Compatibility | Entry version, state version and output contract shared with the entry, including audio delay and tail. |

Declare the code generation baseline for every linked archive. Reject a machine-local CPU target at pack time.
Inspect binary metadata and compare it with the declaration. Metadata cannot prove which instructions execute.
Check actual CPU and OS support before launch. Treat an illegal instruction as a helper failure.
Reject mismatched architecture, translation without qualification, absolute package imports, ambiguous aliases,
unindexed executable members, symlinks, unexpected search directories and unresolved dependencies.
Parse ELF dynamic entries, Mach-O load commands and PE imports including delayed imports without loading code.
Include weak dependencies or reject the variant. Reject loader redirection outside the closure.
Use exact identities for approved system images in the OS qualification record. Recheck after OS updates.
Prefer one package library per target. Admit sibling libraries only in a profile with locked private resolution.
The first profile requires all non-system dependencies linked into that one library.
A loader inspection cannot discover every dynamic action of arbitrary code. Confinement applies to all of it.
Verify actual executable mappings against the permitted image set from outside during qualification.
Never treat a guest's list of loaded names as evidence.

### Selection and saved work

Match the entry to the app's offer first. Check the package, target, ABI, CPU, OS, helper and policy.
Record the reason for every ineligible variant. Do this without executing a constructor.
The Plugins window shows the target, publisher status, digest, permissions and the choice of runtime.

| Situation | Result |
|---|---|
| New use, both eligible | Select Wasm. Offer “Enable native code” separately. |
| Native only, qualified | Leave off until the user grants `native` and all other required permissions. |
| Native declined or unavailable, new use | Leave Wasm available under its own eligibility and grants. |
| Existing placement with a native-specific semantic profile | Require its pinned implementation. Show the saved fallback if it cannot run. |
| Native execution fails during a call | Discard the call. Never retry it in Wasm as a side effect of failure. |
| User chooses “Use Wasm” for saved work | Check state and output compatibility, preview, then commit an undoable rebind. |
| No eligible variant | Preserve the placement and state. Tell the user why the entry cannot run. |

Use the [placement's semantic profile](persistence.md) when implementations can differ in authored output.
The profile and package digest must identify the required implementation. Reject an ambiguous binding.
Interchangeable variants can share a profile only after passing the kind's equivalence tests.
Keep the chosen runtime, target and helper identity local. Include the variant in result and checkpoint keys.
On another device select among equivalent variants as for new use. Never infer permission from the profile.
Changing variants invalidates plans, rendered results and stream state. Re-plan preview and export together.
Do not silently substitute even a numerically close implementation. Conversion may change the artwork.
Opening a document shows saved or cached results and runs nothing. Only entries already on can run at the next
evaluation. A document cannot enable them. Headless export cannot answer a consent sheet.
Follow [permissions](permissions.md) for continuity across updates. Compare the scope of `native`, including
target, library digest and policy. Approval for old executable bytes cannot cover different executable bytes.
A changed permission or execution scope retires the old helper before dispatch to the new one.
Use the [native warning](permissions.md#native) verbatim. Explain that all placements of this entry
in the document stop together if its helper fails. “Keep using Wasm” leaves native execution off.

## 3. ABI inside the helper

Use the four runtime exports and one host call from the spine. Generate both shims from `craft-plugin-wire`.
The fifth export, `craft_descriptor`, is for the build tool alone. The helper never calls it.
The local call descriptor below describes one invocation and carries no entry registration data.
Wasm uses linear-memory offsets and imports `craft.host_call`. Native uses local pointers and receives
the helper's one trampoline in its call descriptor. No editor function address crosses IPC.
The call message, buffer layouts, entry, phase, errors and gate behavior are identical.
Only the local representation of addresses and the binding of the host call differ.

```c
#include <stdint.h>

typedef struct {
    uint8_t *ptr;
    uint64_t len;
    uint32_t slot;
    uint32_t access;
} CraftSpan;

typedef struct CraftCall CraftCall;
typedef uint32_t (*CraftHostCall)(CraftCall *call);

struct CraftCall {
    uint32_t size;
    uint16_t revision;
    uint16_t flags;
    uint64_t instance;
    uint64_t call;
    const uint8_t *request;
    uint32_t request_len;
    uint32_t span_count;
    const CraftSpan *spans;
    uint8_t *reply;
    uint32_t reply_cap;
    uint32_t reply_len;
    CraftHostCall host_call;
    uint64_t reserved;
};

uint32_t craft_abi(void);
uint8_t *craft_alloc(uint32_t len);
void craft_free(uint8_t *data, uint32_t len);
uint32_t craft_call(CraftCall *call);
```

Use the target's C ABI, unmangled exports and default alignment. No packed structures.
`craft_abi()` returns 4. The descriptor revision starts at 1. Require an exact supported tuple at load.
Check size, alignment and offsets in generated C assertions and Rust `#[repr(C)]` layout tests on every triple.

| Offset | Width in bytes | Meaning |
|---|---:|---|
| 0 | 4 | Descriptor size 80. |
| 4, 6 | 2 each | Revision 1. Flag bits 0, 1 and 2 are `COMPUTE`, `REALTIME` and `REPLAY`. Other bits are zero. |
| 8, 16 | 8 each | Nonzero local instance and call selectors assigned by the engine. |
| 24 | 8 | Borrowed, 16-byte-aligned request. Entry and phase for an entry call, operation and sequence for a host call. |
| 32, 36 | 4 each | Request byte length and span count. |
| 40 | 8 | Borrowed array of 24-byte spans, alignment 8. |
| 48 | 8 | Borrowed, 16-byte-aligned writable reply area. |
| 56, 60 | 4 each | Reply capacity and returned length, initially zero. |
| 64 | 8 | Trampoline for an entry call. Null for a host call or when host calls are forbidden. |
| 72 | 8 | Reserved zero. |

Both directions take one pointer to `CraftCall` ([engine section 7](engine.md#72-the-call-descriptor), D49).
The native form widens offsets to pointers and adds the local trampoline. An entry call has up to 64 spans.
For a host call the shim fills a separate descriptor with the active instance and call ids, a `CraftHostRequest`,
up to eight spans in prepared regions and 256 KiB of reply scratch. A `COMPUTE` call cannot call out.
Check the phase, ids, sequence, permissions and limits against private engine state on every call.

Slots are unique and ascending. A span stores `ptr` at 0, `len` at 8, `slot` at 16 and `access` at 20.
Access 1 means immutable input and 2 means private output. No in-place alias in this revision.
Use null exactly for an empty range. The typed layout and plane description live in the common message.
The shim checks the span table against that description before handing out slices.
The SDK uses an instance table local to this library. Allocate, restore and drop state through lifecycle
messages on `craft_call`. No extra exported factory, destructor or process-wide initialization hook.
One instance executes one call at a time. A second instance must have separate mutable state.
The SDK enforces borrowing for safe authors. Arbitrary machine code can access the entire helper.

The helper owns the descriptor, mappings, span table and scratch storage through return.
`craft_alloc` supplies 16-byte-aligned guest scratch. Zero length or failure returns null.
Only the allocating library frees a non-null block, once, with the original length. Freeing null with zero is a no-op.
Reserve the control areas during preparation. Reuse them within one instance after all borrows end.
A guest writes only output spans, reply bytes and `reply_len`. It retains no pointer after return.
The trampoline borrows the opposite caller's scratch for its dynamic extent. It cannot retain a pointer either.
A host call requesting bulk data names declared slots. No pointer, descriptor or callback travels to the app.

Return 0 for a complete encoded reply, including a typed application error. Return 1 for an invalid descriptor,
2 for insufficient space and 3 for a forbidden host call. Any other status is a protocol fault.
On a nonzero status require zero reply length and discard output. Never rerun to discover the required size.
Read only `reply_len` back from the descriptor. Validate it against the original private capacity.
Discard the instance on a protocol fault. Never trust a returned pointer or changed span length.
Use `extern "C"`, abort on Rust panic and translate C++ exceptions before crossing the wrapper.
No unwinding, long jump, allocator transfer, Rust reference, trait object, `Vec` or C++ object crosses the ABI.
See the [Rust FFI rules](https://doc.rust-lang.org/nomicon/ffi.html).
A fault in any export, constructor, callback or cleanup loses the helper. Host validation always runs again.
Increase the descriptor revision on a local layout change. A change to shared semantics follows API versioning.
Never try an API 3 symbol after a failed API 4 lookup.

## 4. One helper per plugin per document

### Authority and placement

The host owns a process table per app and profile. Key it by installation and live document identity.
A reopened document gets a fresh identity. Two windows on the same live document share the row.
A documentless command uses an app-session row with no document access. It cannot acquire a document
by sending an id. Route a document-bound invocation to its own row before delivering any input.

There is at most one live helper in a row, including startup and retirement.
Pin the package digest, module, entry grant context, policy revision and generation for its lifetime.
Create one logical instance per placement. Pool interchangeable pixel, geometry and value instances as scheduled.
Pin exactly one audio instance to each audio placement. Its signal state stays in its own memory.
Twenty placements of the same effect in one document use one process. Closing one placement drops its
instance. Closing the document retires the process. A crash affects all twenty.

**There is no authority boundary between placements in this process.**
All share the same grants. Never combine different entries' grants into one process grant.
A local instance selector, a thread and a message tag cannot isolate mutually hostile code.
A helper serves one entry's authority at a time. This also separates private settings,
even when two entries list the same permission names. Other entries can run in Wasm if selected.
To switch native entries, drain, checkpoint, retire, reap and start a new generation in the same row.
If the current entry must remain live, return Busy for the other entry. Never start a second helper.
Offer offline sequencing where the graph can stage intermediate results. Show incompatible live combinations.
A change that narrows the data this process may retain also requires retirement.
The package's session entries under one profile share one session instance. Its actor orders calls across
documents. The gate checks each call against the invoking entry. A native helper never inherits the other
entries' authority. The process table does not add actors.
Compute uses separate prepared instances. The gate resolves every invocation from a host-owned outstanding call.
The process can forge messages for any current call. It cannot create a call for an unissued permission or scope.
Keep only one outstanding session call per actor. Never overlap different authority contexts in one helper.

### Supervisor

```text
Eligible → Reserved → Starting → Confined → Loading → Ready
Ready ⇄ Running
Ready ⇄ Warm
Reserved → Released                         no launch submitted
Starting | Confined | Loading | Ready | Running | Warm → Retiring → Reaped
Reaped → Released | Retryable | Quarantined
Retryable → Reserved                        fresh generation
```

The engine holds the process table. The host supplies the checked binding and the gate.
The following signatures describe the internal ownership transitions.

```rust
trait HelperSupervisor {
    fn reserve(&self, key: HelperKey, budget: Budget) -> Result<Reservation, Refusal>;
    async fn launch(&self, slot: Reservation, image: VerifiedImage) -> Result<Ready, Failure>;
    fn submit(&self, ready: &Ready, call: Call) -> Result<Pending, Refusal>;
    fn retire(&self, generation: LiveGeneration, reason: StopReason) -> Reaping;
    async fn wait(&self, ticket: Reaping) -> Result<ExitReport, StillRetiring>;
}
```

The host assigns a fresh channel and generation, reserves the child slot, and registers cancellation
before submitting a launch. A lost caller cannot lose ownership of a late child.
Compare both row and generation on every transition. A delayed stop cannot kill a replacement process.
Before the OS parent-death mechanism is armed, the trusted bootstrap aborts on loss of the start channel.
Keep the process reference and reaper in the supervisor. A dropped waiter only cancels admission.
Use a monotonic absolute deadline from submission through queueing, launch, load and reply validation.
A prepared helper has its own bounded launch budget. A cold call pays launch time from its remaining budget.

1. Recheck the offer, decision, immutable package lease, helper allowlist and qualification record.
2. Resolve the installed helper from the app's protected distribution. Check its digest, architecture,
   platform signature where required and policy revision. Hold the verified image stable through execution.
3. Construct a fresh environment from fixed runtime essentials. No search path, loader override, proxy,
   credentials, user configuration, debugging variables, inherited console or writable working directory.
4. Create the private channel and only the allowed child handles. Do not pass app, document, account,
   display, network, job-control or broker storage handles. Close duplicate child ends in the parent.
5. Start trusted bootstrap code only. Install all OS controls, verify each setup result and stop on failure.
   Confirm effective policy from the supervisor wherever the OS exposes it. Check the launch generation again.
6. Release the load barrier for the immutable closure only. Constructors and resolver callbacks are guest code.
   Load eagerly with local symbols. Check exports and ABI. Bound all initializers under the same deadline.
7. Match Ready to the outstanding launch, protocol revision and generation. Recheck grants before registration.
   Ready signals protocol progress. Qualification comes from separate, externally observed tests.
8. Prepare state and buffers before first dispatch. Unexpected data, disconnect or stale registration retires the row.

Start lazily on authorized work or explicit preparation for playback. Never prewarm on install or document open.
Keep idle ready helpers warm only for the same row and generation. No pool of reusable foreign processes.
Target eight total slots per app, four per document and two idle warm helpers per app.
Count starting and retiring processes. Evict idle helpers least recently used before refusing new work.
Only evict restorable state. A live stream stays pinned through playback. Never evict to meet a callback.
Queue bounded offline work in document round-robin order. Return Busy when no slot can meet the deadline.
Show “Waiting for a native helper” with Cancel. Do not present queue pressure as a plugin crash.

### Failure and retirement

The Wasmtime fast and guarded engines do not apply to native code. At a hard deadline the supervisor kills
and reaps the whole helper, even for a stuck call that never touches memory. The document keeps its records
and last validated checkpoints. Mark every affected placement failed in Health, show the kind's fallback in
preview, stop final and derived output and discard unpublished results. Audio follows section 8.

A hard deadline, malformed frame, abnormal exit, broken channel, revocation or failed resource check closes admission.
Advance the generation and invalidate all pending work, handles, drafts, stream slots and derived results.
Order invalidation with the last publication check. Already committed edits remain undoable.
Send no shutdown callback on abort. Stop through the owned OS process reference and drain the reaper.
Never wait for destruction on the UI, render or device callback. A normal close can use bounded clean shutdown.
Keep the reservation, mappings and lease until exit and all outstanding OS work are accounted for.
If a child cannot be reaped, show “Access stopped · closing worker”. Block new native starts on that system.
An uncertain external action gets an unknown receipt. Never replay an edit, file write or other side effect.

Recover from the last validated host checkpoint. Recreate placement instances with fresh handles.
Allow one automatic retry of an idempotent preview with remaining budget after reaping.
Count traps, hangs, protocol faults and resource terminations once per failed process, across documents.
Two failures for the same installation, digest, entry and target in this app session quarantine that variant.
An intentional stop, cancelled queue item or unsupported platform does not consume a strike.
Do not clear the count on a successful tile. A user retry clears it after rechecking eligibility.
A containment failure disables the profile independently of the strike counter. Retry cannot override it.
Show every affected placement, last failure phase, “View log”, “Retry” where safe and “Use Wasm” where eligible.
Use the kind's visible fallback. A final export cannot silently embed a degraded preview.

## 5. Transport and buffers

### Control

| OS | Private channel | Bulk object delivery |
|---|---|---|
| Linux | Nonblocking Unix stream socket pair for frames | Separate Unix sequenced-packet pair, host sends one region fd per record. |
| macOS | Signed embedded [XPC service](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/CreatingXPCServices.html) for bootstrap, private socket pair for framed control | Host-created XPC shared memory at preparation. |
| Windows | Two host-created [anonymous pipes](https://learn.microsoft.com/en-us/windows/desktop/ipc/anonymous-pipe-operations), one child end each | Unnamed sections duplicated into the child with reduced rights. |

Use bounded asynchronous reads and writes. On Windows keep blocking pipe operations on dedicated cancellable
I/O workers, separate from the deadline supervisor. Close endpoints and cancel pending I/O on retirement.
The channel created for the launch identifies the peer. Never open a guest-supplied endpoint.
Use a single writer per direction. Multiplex calls by call id. Preserve order within each call.
The helper dispatcher routes work to prepared instances. A waiting session call parks only its worker.
Never hold an editor or document lock across IPC. Reject recursive entry into the same session.

Each frame starts with 48 bytes in little endian. Decode fields individually before allocating the body.

| Offset | Type | Value |
|---|---|---|
| 0 | 4 bytes | ASCII `CRFT` |
| 4 | u16 | Framing revision 1 |
| 6 | u16 | Message tag |
| 8 | u64 | Generation |
| 16 | u64 | Engine instance selector, zero for connection traffic |
| 24 | u64 | Invocation id, zero for connection traffic |
| 32 | u64 | Direction sequence starting at 1, strictly increasing across the channel |
| 40 | u32 | Control body bytes, including buffer references |
| 44 | u16 | Buffer reference count |
| 46 | u16 | Reserved zero |

Tags 1 through 6 retain Ready, LoadError, Call, Reply, HostCall and HostReply.
Tags 7 through 10 are Prepare, Prepared, Cancel and Close. Prepare describes a fixed allocation set.
The platform bootstrap barrier precedes framed traffic. Exactly one Ready or LoadError comes first.
Prepare lists region ids, epochs, extents, directions and the expected attachment count.
Only a matching Prepared permits Call to reference that set. Conflicting ids retire the connection.
Discard an unused allocation on timeout. Keep its charge until no remote mapping can remain.
A Call carries the generated API 4 message and the remaining time as a scheduling hint.
Only the host clock can expire or complete the call. Reply ends it once.
HostCall requires a live invocation, a permitted phase and no unanswered HostCall for that invocation.
Route the operation through the same gate as Wasm. Match HostReply before another request.
A processor cannot issue a host call even by constructing the bytes itself.
No allocation, attachment or ownership transfer can originate in a Reply.

Prefix the binary message with the counted array of 32-byte references.
Each holds `region:u32, slot:u32, epoch:u64, offset:u64, len:u64` in that order.
The epoch changes on reuse. The host's private table holds capacity, direction, layout, owner and lifetime.
Accept only references issued for that invocation with the expected direction and bounds.
Validate checked products and sums for array length, offset, byte extent, plane stride, last row, halo,
alignment, channel count, valid sample count, overlap and total reservation. Reject noncanonical encodings.
Require exact consumption. Never cast a shared header into a trusted Rust structure.
Reject invalid tags, duplicate replies, gaps, wrap, unsolicited handles, truncation and out-of-state messages.
Retire on framing failure. Stop before allocating the claimed body of an oversized frame.

Target 256 KiB per frame body, 64 references and 32 nesting levels. Apply the shape's host-call limit.
Bound queued control to 1 MiB and 32 calls per helper. Reserve capacity for replies and cancellation.
Reject queue overflow before assigning a buffer. Coalesce superseded previews. Never drop an accepted edit.
An expired queued call releases its reservation. Cancel an executing call by invalidating its output first.
Cancel is advisory. Require acknowledgement by terminal Reply within the remaining budget or kill the helper.
Revoke, protocol failure and a hard deadline kill immediately. A peer that stops reading cannot delay them.

### Region ownership

Allocate region extents in the host with checked page rounding. Align plane starts to at least 64 bytes.
Zero padding, unused channels and new output storage. Charge mapped capacity, including alignment.
Use separate objects for input and output. Never share an editor heap page or unrelated suballocation.
A frame, tile, audio block, model or byte buffer uses the same region table.
Declare format, dimensions, row stride, plane offsets, valid rectangle or sample range in the typed layout.
Use 64 MiB as the initial per-region target. Split larger compatible work on declared tile boundaries.
If a kernel requires one contiguous larger region, refuse it until a larger profile qualifies.
A generation owns its arenas through reaping. Dropping a local handle cannot retract a remote mapping.

```text
Fresh → Filled → ExposedReadOnly → Retired
Fresh → ExposedWritable → Complete → Frozen → Validated → Published
                                   → Snapshot → Validated → Published
Any unpublished state → Discarded
```

Complete means a reply arrived. It proves nothing about outstanding writers.
Frozen requires an OS-enforced immutable extent. Snapshot means bytes copied into private host memory.
Validate only frozen bytes or the private snapshot. Check generation and destination again at commit.
Never create a Rust slice over memory that hostile code can concurrently modify.
Use the fixed-word access in section 8 for every concurrently writable snapshot. Round the local copy
to aligned words within the padded allocation and discard padding. Treat every torn value as untrusted.
If the platform cannot supply safe access, omit that transport from its offer.
A successful call cannot prove the helper forgot an old address. Reuse only within the same authority.
Keep immutable host metadata outside all regions. Clear reusable slots before issuing the next epoch.
Never write another principal's data into pages still mapped by a previous helper.

### Linux

Use [memfd_create](https://man7.org/linux/man-pages/man2/memfd_create.2.html) with `MFD_CLOEXEC` and
`MFD_ALLOW_SEALING`. Size once, reserve backing, touch pages and check failures before exposure.
For one-shot input, fill the mapping, remove writable shared mappings and add `F_SEAL_GROW`,
`F_SEAL_SHRINK`, `F_SEAL_WRITE` and `F_SEAL_SEAL`. Verify with `F_GET_SEALS`.
For output, seal growth and shrink first. The guest maps shared writable and unmaps before Reply.
The host adds and verifies write and final seals before reading. Failure discards the output.
A retained writer can make the operation fail. Never wait for it to cooperate.
[`F_SEAL_FUTURE_WRITE`](https://man7.org/linux/man-pages/man2/F_ADD_SEALS.2const.html) leaves old writers.
A frozen output can transfer to a host consumer as an immutable mapping. It cannot return to a writable pool.
Retaining a descriptor still consumes kernel resources. Charge a one-shot region until final release is
externally established. If release cannot be verified, drain and recycle the process at the region cap.
For reusable input rings, retain the host writer, block future writers and send a read-only fd.
For reusable output rings seal extent and further seals. Always snapshot. Never promote those pages.
Pass [SCM_RIGHTS](https://man7.org/linux/man-pages/man7/unix.7.html) only from host to helper.
Match each record to a prepared region and epoch. Require exactly one fd and close-on-exec on receipt.
Reject ancillary truncation. Disable the reverse direction and never admit a guest fd to the host table.

### macOS and Windows

On macOS allocate page-aligned anonymous VM regions dedicated to this generation.
Send [XPC shared memory](https://developer.apple.com/documentation/xpc/xpc_shmem_create%28_%3A_%3A%29)
at preparation and check actual mapped size. [Receiver mapping protections][map]
set voluntarily by the helper provide no host guarantee. Treat input as a disposable copy if maximum
write protection cannot be enforced. Preserve the original privately. Snapshot all output.
Constrain inbound XPC objects to bootstrap and require proof of bounded decoding before qualification.

On Windows create [unnamed page-file-backed mappings][mapping]
with fixed maximum size, committed pages and no execute permission.
Use [DuplicateHandle](https://learn.microsoft.com/en-us/windows/win32/api/handleapi/nf-handleapi-duplicatehandle)
from the supervisor into the target. Allow section map-read for input and map-read/write for output.
Omit extend-size, execute, security modification and process duplication rights. No globally named object.
Send the target-local handle value only in trusted preparation traffic. Never accept one in return.
Closing the source handle leaves the other mapping alive. Take a private output snapshot.

### Copy accounting

One 3,840 × 2,160 RGBA32F frame has 8,294,400 pixels × 16 bytes = 132,710,400 bytes.
Count one input and one equal output, tight rows, no halo, CPU resident. Exclude computation and page zeroing.
Four horizontal bands of 540 rows use 33,177,600 bytes each. Sum the copies over all bands.

| Route | Input copies | Output copies | Bytes copied per frame |
|---|---:|---:|---:|
| Archived socket crossings alone | 2 | 2 | 530,841,600 |
| Private input copied to shared storage, output snapshot | 1 | 1 | 265,420,800 |
| Upstream writes directly to protected input, output snapshot | 0 | 1 | 132,710,400 |
| Direct input plus verified frozen output consumed in place | 0 | 0 | 0 |

The archive also stages accepted pixels before copying into the caller's destination.
A contiguous downstream destination adds one copy if it cannot take ownership of the bands.
Zero-copy describes transport only. CPU work, validation reads, GPU readback and upload still cost time.

## 6. GPU work

### Default path

A native entry returns the same plan as Wasm. It names validated host kernels, package WGSL and typed inputs.
`craft-plugin-compute` checks interfaces, texture sizes, binding ranges, dispatches and pass dependencies.
The host owns the device, queue, command buffers, barriers and transient pool.
The helper receives no adapter handle, surface, driver endpoint, shader compiler service or queue.
The core profile admits only full-screen fragment passes. Compute passes and storage buffers need `gpu-compute@1`.
Draws of host-owned vertex, index and instance buffers with depth need `draw@1`.
No readback occurs between GPU passes. Budget one explicit transfer per CPU/GPU crossing, including a CPU sink.
A CPU run between GPU passes requires explicit readback and upload in the plan's cost.
Charge both transfers and temporary allocations. Never schedule a hidden readback on a device callback.

### Optional shared textures

Keep this offer **off** in the initial profiles. Direct GPU code in a helper needs a different qualification.
A shared texture alone cannot submit work. The helper would need its own compatible device and driver access.
That adds kernel and driver interfaces, device-wide denial of service and cross-process synchronization risks.
A normal `native` grant cannot opt into a broader device policy.

| Platform | Export and import for a separate experiment | Additional authority and blocking test |
|---|---|---|
| Linux | Host exports a dedicated [dma-buf](https://docs.kernel.org/driver-api/dma-buf.html) per image, with plane fds, offsets, strides, format and modifier. Use an explicit fence for each transfer. | Import and submit need a compatible render node and driver operations blocked by the CPU profile. Prove isolation of other buffers and reset behavior. |
| macOS | Send an [IOSurface Mach right](https://developer.apple.com/documentation/iosurface/iosurfacecreatemachport%28_%3A%29) and construct a [Metal texture per plane](https://developer.apple.com/documentation/metal/mtldevice/maketexture%28descriptor%3Aiosurface%3Aplane%3A%29). Synchronize with a [shared event](https://developer.apple.com/documentation/metal/mtlsharedevent). | Prove the signed service can use only the intended surface and cannot reach unrelated display or capture services. |
| Windows | Create a dedicated shareable D3D11 texture with NT sharing and a [keyed mutex](https://learn.microsoft.com/en-us/windows/desktop/api/dxgi/nf-dxgi-idxgikeyedmutex-acquiresync). Pass a reduced [DXGI shared handle](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/nf-dxgi1_2-idxgiresource1-createsharedhandle) to the same adapter. | Prove device creation under the selected LPAC and mitigation set, bounded mutex acquisition and cleanup after device removal. |

The host allocates all objects and synchronization primitives. Never import helper-created memory.
Bind adapter identity, format, dimensions, plane extents, usages, byte charge, generation and expected signal
to a private job record. Reject unsupported format conversions, implicit layout guesses and stale signals.
Use dedicated zeroed allocations. No pooled editor texture, window surface or adjacent resource is exposed.
Allow one producer at a time. Wait off critical threads until the absolute job deadline.
A signal orders submitted work. It cannot prevent a malicious producer from writing again.
Require externally proved retirement of producer access and in-flight writes before publication or reuse.
Copy to a private texture and validate there when the consumer cannot take exclusive ownership.
On timeout, revoke, late write, missing signal or device loss discard and keep resources charged until safe.
If device access, driver faults, memory ceilings or retirement cannot be isolated, keep the experiment closed.
Prefer adding a missing host service or shader operation. It preserves the existing containment profile.

## 7. Containment and qualification

### Release rule

Qualify Linux first, Windows second and macOS third. Linux has the most explicit controls over the
process tree, file view and syscall surface. Windows needs LPAC and job proofs together.
macOS also needs proof of independent service lifetime and third-party loading under the shipped signature.
Each target passes independently. A pass on one architecture or packaging channel enables no other.
Qualify CPU first, then live audio. A CPU pass never enables shared textures.

Bind a qualification record to OS build, architecture, runtime and loader, distribution channel,
helper digest, entitlement or token policy, filter digest, resource profile and transport revision.
Ship an allowlist in the trusted app. Recheck required facilities on every launch.
Unknown tuple, changed image, missing control or a failed proof means no native launch.
The Plugins window shows **“Native unavailable on this system”** and the failed requirement.
Leave “Use Wasm” available when eligible. Preserve other entries, user choices and saved placements.
A native-only entry stays visible with its switch disabled. Never suggest disabling OS protection.

Assume hostile code controls the entire helper from the first loader callback.
Trust the editor, kit, OS, qualified driver stack and signed bootstrap up to that point.
No package signature changes this model. Kernel compromise, administrator tampering and complete timing
channel resistance are outside the guarantee. Test observable effects with external witnesses.
A cooperative self-test, a returning error code or a disconnected channel cannot prove isolation.
For every denied operation run a matched permitted control against the same synthetic fixture.
Inspect constructor, normal call, nested callback, cancellation and crash paths in the actual distributed app.

### Linux

Use Rust `rustix` or `libc` bindings, `landlock` with hard requirements and `seccompiler` for per-architecture BPF.
Keep the spawner thread alive for the supervisor's lifetime. Start a single-threaded verified bootstrap.
Use a pidfd owned by the supervisor from creation or acquire one before releasing a blocked child.
Prevent premature reaping while acquiring it. Never signal an unchecked numeric PID.

1. Create a dedicated delegated [cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html) leaf.
   Set and read back `memory.max`, `memory.swap.max`, `pids.max` and `cpu.max` before releasing the barrier.
   Verify membership and effective controllers. The child gets no delegation handle or cgroup filesystem.
   Set hard [rlimits](https://man7.org/linux/man-pages/man2/getrlimit.2.html) for address space, open fds,
   file size and core size. These complement the memory controller. Refuse missing delegation.
2. Create a [user namespace](https://man7.org/linux/man-pages/man7/user_namespaces.7.html) with one mapped
   unprivileged identity, deny `setgroups` before the group map and verify the maps.
   Create private [mount](https://man7.org/linux/man-pages/man7/mount_namespaces.7.html) and
   [network](https://man7.org/linux/man-pages/man7/network_namespaces.7.html) namespaces. Leave interfaces down.
   Make mount propagation recursively private. Refuse failure even when a second control covers a similar risk.
3. Build a minimal root with the verified read-only library and exact qualified loader dependencies.
   Mount from held immutable objects. Check identity before use. No user home, host tmp, procfs, sysfs,
   device nodes, registry tree or writable data folder. Avoid broad library directory binds.
   [Switch root](https://man7.org/linux/man-pages/man2/pivot_root.2.html), change cwd to the new root,
   detach the old tree and close every bootstrap fd except the private transport allowlist.
4. Drop effective, permitted, inheritable, ambient and bounding capabilities in an order that retains
   permission to finish the drop. Check final sets. Set [no_new_privs][privs].
   Arm [PR_SET_PDEATHSIG](https://man7.org/linux/man-pages/man2/PR_SET_PDEATHSIG.2const.html) with SIGKILL
   after credential changes. Recheck the original parent and channel immediately. A prior death aborts load.
   The creating thread matters. Do not allow guest changes to the signal or credentials.
5. Require [Landlock](https://docs.kernel.org/userspace-api/landlock.html) ABI 6 or a reviewed newer ABI.
   Handle the profile's full filesystem rights, allow only required reads in the private tree, and deny TCP
   bind and connect. Scope abstract Unix sockets and signals. Require full enforcement.
   Landlock alone cannot retract inherited fds or mediate every socket family and metadata operation.
6. Precreate the dispatcher and fixed workers under those restrictions. Install the final
   [seccomp-BPF](https://docs.kernel.org/userspace-api/seccomp_filter.html) policy on every thread with
   synchronized installation. Check the architecture and syscall ABI. Kill the process by default.
   Permit only the qualified loader's read-only opens in the minimal root, memory and synchronization
   operations, clock reads, bounded transport operations on designated fds and exit.
   Limit scalar flags, protection modes and descriptor numbers. BPF cannot validate a pointed-to path.
   Restrict descriptor receipt to the host-only resource channel. Block descriptor sending and replacement.
   Deny new sockets, exec, child and thread creation, tracing, cross-process memory, io_uring, mounts,
   namespace changes, scheduling changes, device control and further policy changes.
7. Only now load with eager binding and local visibility. Reject unsupported loader operations.
   On termination [signal through the pidfd](https://man7.org/linux/man-pages/man2/pidfd_send_signal.2.html),
   wait for exit, reap and verify an empty cgroup. Release the leaf last.

Test exact loader and allocator calls for each libc and CPU. Never expand a filter after a guest fault.
Prove no inherited directory, old root, socket, remote writer or unfiltered worker survives setup.
Kernel waits can delay exit. Keep the row retiring and the resources charged until confirmed empty.

### Windows

Use the Rust `windows` bindings. Require a fresh less privileged AppContainer (LPAC) per launch.
A [restricted token](https://learn.microsoft.com/en-us/windows/win32/secauthz/restricted-tokens)
can remove privileges and disable unnecessary groups. Require a non-elevated restricted primary token.
Check compatibility with LPAC creation. A restricted desktop token alone fails this profile.

1. Create a unique disposable AppContainer profile and SID. Give that SID read/execute on the verified
   helper and private library tree only where required. Use restrictive ACLs and hold files against
   replacement, write and deletion throughout load. Exclude writable search directories and reparse points.
2. Create one unnamed, non-inheritable [job object][job].
   Keep its sole controlling handle in the supervisor. Set
   [kill-on-close and active process limit one][kill].
   Disable breakaway. Apply [job and process memory limits][mem]
   and a [CPU hard cap][cpu].
3. Build `STARTUPINFOEXW` using [process attributes][attrs].
   Supply `SECURITY_CAPABILITIES` with the fresh SID and zero capabilities. Require
   [All Application Packages opt-out][lpac]
   for LPAC. Never retry in an ordinary AppContainer.
   Set the job list at creation. List only inheritable child pipe ends and required event handles.
   Enable handle inheritance with that explicit list. Avoid concurrent unrestricted inheritance by other launches.
4. Apply child-process restrictions, DEP, ASLR, compatible control-flow protections, Win32k lockdown,
   remote and low-integrity image restrictions and [dynamic-code prohibition][code].
   A Microsoft-only image policy cannot express the Craft library allowlist. Keep it out of this recipe.
5. Create suspended with the restricted token, fixed application path, clean Unicode environment and
   extended startup attributes. Inspect the effective token, LPAC flag, SID, privileges, capabilities, job,
   inherited objects and mitigations before resume. A conflicting outer job or policy closes admission.
6. In trusted bootstrap constrain DLL lookup to approved system images and use an absolute verified
   [LoadLibraryExW](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw)
   path with `LOAD_LIBRARY_SEARCH_SYSTEM32` for dependencies. Check eager and delay-load resolution.
   The policy must hold before TLS callbacks and `DllMain`.
7. Terminate the job on revoke. Observe the process handle signalled and the job empty.
   Drain I/O, close all section and job handles, remove the profile and verify disposal.

LPAC still has OS-defined access. Test profile files, registry, named objects, credential stores, COM,
device APIs, graphics access, network and loopback exemptions. A job process limit does not cap threads,
kernel handles or disk consumption. Require separate evidence that these remain bounded under hostile load.
A distinct SID alone cannot prove absence of communication through shared writable resources.

### macOS

Use a signed embedded [XPC service](https://developer.apple.com/documentation/xpc) built around Rust bindings
to libxpc, Security and Mach. Choose the service's own [App Sandbox][sandbox]
profile, applied at launch through signed entitlements. Keep the editor's entitlements separate.
Apple describes [custom profile language as unsupported](https://developer.apple.com/forums/thread/777509).
Remove the archived `sandbox-exec` invocation. Do not use private sandbox interfaces in a release.

1. Sign the service with `com.apple.security.app-sandbox` enabled. Omit inheritance, network client and
   server, app groups, user-selected files, device access, automation, keychain sharing and temporary exceptions.
   Pass no bookmark, document URL, sandbox extension or user directory. Verify the effective launch environment.
2. Give each concurrent process slot a distinct embedded service identity. Reserve it before connecting.
   XPC normally gives an app one service process per client per service. A second connection to the same
   service cannot stand for a new document. Limit concurrency to the independently qualified slot count.
3. Enforce [peer code requirements][peer]
   on both ends before accepting traffic. Verify signed identity, fresh process identity and launch generation.
   Bind one private socket pair and the prepared regions to that launch. Reject a second client.
   Treat interruption and invalidation as failure. Never let transparent relaunch resume an old call.
4. Keep Hardened Runtime and library validation on the editor. Start with a same-team signed fixture.
   [Library validation][lib]
   normally permits Apple or matching Team ID code. A third-party dylib requires a separate profile review
   for the helper alone with the disable-library-validation entitlement. Never grant it to the editor.
   Require signed, verified images and the distributed [notarization and Gatekeeper checks][sign].
   Preserve quarantine. Reject an unsupported image. Never direct users to weaken system policy.
5. Test loading from a locked read-only location allowed by the signed profile. If it requires a writable
   shared container or an unbounded filesystem exception, refuse the variant.
   Establish the actual loaded image and dependency identities. Check constructor effects externally.
6. Register [EVFILT_PROC with NOTE_EXIT][exit]
   against the verified service before loading. Recheck peer identity after registration.
   On retirement invalidate the channel. Require externally enforced termination and process-exit evidence
   before reusing a slot. Verify no old process, files, preferences, keychain state or Mach rights remain
   reachable by the next generation. A failed cleanup blocks the slot and disables the profile.

The service lifecycle
belongs to the system. Connection invalidation alone does not prove that a hung service was killed.
The service's own persistent container can outlive the process. An in-helper watcher cannot constrain it.
App Sandbox alone supplies no demonstrated hard cap for this workload or guarantee of zero GPU access.
Require external proof of parent-death cleanup, forced retirement, bounded resources and storage separation.
Keep macOS Wasm-only if any of these controls is missing, including for a same-team library.

[map]:
https://developer.apple.com/documentation/xpc/xpc_shmem_map%28_%3A_%3A%29
[mapping]:
https://learn.microsoft.com/en-us/windows/win32/memory/sharing-files-and-memory
[privs]:
https://man7.org/linux/man-pages/man2/PR_SET_NO_NEW_PRIVS.2const.html
[job]:
https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects
[kill]:
https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information
[mem]:
https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_extended_limit_information
[cpu]:
https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_cpu_rate_control_information
[attrs]:
https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute
[lpac]:
https://learn.microsoft.com/en-us/windows/win32/secauthz/implementing-an-appcontainer
[code]:
https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-process_mitigation_dynamic_code_policy
[sandbox]:
https://developer.apple.com/documentation/security/app-sandbox
[peer]:
https://developer.apple.com/documentation/xpc/xpc_connection_set_peer_code_signing_requirement%28_%3A_%3A%29
[lib]:
https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.cs.disable-library-validation
[sign]:
https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution
[exit]:
https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/kqueue.2.html

## 8. Real-time audio

### Prepare before playback

A native audio processor is a node with exactly one block of added latency. The audio callback never waits
for the helper. Run DSP on a dedicated prepared helper worker.
Keep the same processor run message and buffer slots. Decode the invariant part once at preparation.
A ring slot carries the varying block fields. The shim invokes `craft_call` on a pre-grown instance.
A block makes no control-channel round trip. A processor has no host calls. Link FFT, resampling and
oversampling from `craft::dsp` when needed.

Admit a fixed sample rate, quantum, channel layout, event budget, declared algorithmic delay and tail.
Prepare DSP state, scratch, rings, dry delay and recovery ramps. Touch every page and run a warm block.
Restore the initial state after warming. Configure the qualified floating-point mode on the worker.
Bound denormal handling consistently with offline output. Check the mode across library calls.
A format change tears down and prepares again outside the callback.
Submit input block N for presentation in block N + 1. Count one block per node even for two placements in
the same helper. Sum delays along each path. Preserve the same compensation in an offline bounce.
Align faster parallel paths to the slowest. Report transport and algorithmic latency in samples separately.

### Rings and ownership

```text
device callback → host input queue → host bridge → shared input ring → helper DSP
device callback ← host ready queue ← host bridge ← shared output ring ← helper DSP
```

Use one producer and one consumer per arrow. The host bridge is a scheduled engine worker.
The device callback sees only host memory and immutable prepared configuration.
Each shared direction has four fixed slots initially. Capacity absorbs scheduling variation.
Capacity does not authorize playing a block later than its declared presentation time.
Use a private monotonic block number and a fresh stream generation. Start sequence numbers at one.
Derive the slot from the host's expected sequence modulo capacity. Retire before wrap.
Separate producer and consumer counters on 128-byte boundaries. Never use a guest counter as an array index.
Put acknowledgements in reverse-direction control pages. The bridge owns the list of outstanding sequences.
Accept a consumption acknowledgement only for the oldest outstanding slot in that generation.
Use a release store on consumption and an acquire load before reuse. Never overwrite an outstanding slot.
An early guest acknowledgement can spoil its own input. It cannot release a host reservation or publish output.

| Bytes within slot | Meaning |
|---|---|
| 0–7 | Aligned atomic publication sequence. Zero means unpublished. |
| 8–15 | Stream generation. |
| 16–23 | Source sample position. |
| 24–27, 28–31 | Frame and event counts. |
| 32–63 | Reserved zero. |
| 64 onward | Fixed event area followed by aligned planar f32 samples. |

The host sets the generation, sample position and maximum counts. Events include sample offsets within the block.
Publish input by filling the slot then release-storing its sequence. The helper acquire-loads before processing.
Publish output in the same order. The bridge accepts only its exact expected tuple.
Read a bounded private snapshot, recheck sequence and validate counts, events, sample offsets and all samples.
A second sequence read detects ordinary races. It cannot prove a hostile producer stopped writing.
Use a platform-reviewed shared-memory primitive for aligned lock-free 32-bit payload loads and 64-bit counters.
Keep raw mapping access in the engine's OS layer. Expose only a bounded copy into a supplied host buffer.
Check the target's atomic support and alignment before preparation. Reject mappings that can shrink or fault
through peer-controlled decommit, backing removal or protection changes.
Copy raw words into initialized private storage. Convert sample bits there. Never borrow a mutable shared
payload as `&[f32]`. A malicious or torn snapshot must be safe for any bit pattern.
Prove cross-process ordering, alignment and mapping stability on each architecture or omit live audio.
Reject NaN and infinity. Apply the host's output safety policy before pushing to the private ready queue.
A full queue refuses the block without waiting. A stale sequence cannot free an unrelated slot.
Discard late output with a bounded drain. A stalled consumer triggers the supervisor's stream deadline.
The callback consumes the exact presentation block once. It performs bounded copies, mixing and atomics only.

### Wakeups and priority

The callback uses release stores into the private input queue. No syscall, allocation, lock, logging or wait.
The bridge and helper check sequence counters directly while active. Use a bounded spin allowance charged
to the CPU budget. Park a worker only after publishing its sleep intention and rechecking the sequence.
A worker signals a sleeping peer only on transition to work. Wakeups are hints. Recheck the predicate.
A parked bridge uses a timed wake aligned to the next predicted quantum. The callback never wakes it.
Prepare and start workers before the device starts. A missed wake cannot hold up the device.
The worker may wait only until the remaining deadline. No repeated unbounded polling on the device thread.

| OS | Worker policy | Idle wakeup |
|---|---|---|
| Linux | Start with [SCHED_OTHER](https://man7.org/linux/man-pages/man7/sched.7.html) and reserved CPU headroom. No guest right to set FIFO or deadline policy. | Shared [futex](https://man7.org/linux/man-pages/man7/futex.7.html) on a dedicated aligned 32-bit sequence word, with bounded wait. |
| macOS | Schedule the trusted bridge with the device's [audio workgroup](https://developer.apple.com/documentation/audiotoolbox/understanding-audio-workgroups). Require separate proof before admitting a helper worker to it. | Precreated Mach semaphore with timed wait and a restricted send right. |
| Windows | Register the trusted bridge with [MMCSS Pro Audio](https://learn.microsoft.com/en-us/windows/win32/procthread/multimedia-class-scheduler-service). Keep the helper within its job CPU cap. | Unnamed auto-reset events with only wait or signal rights as needed. |

Any priority adjustment belongs to trusted preparation. A helper cannot request arbitrary priority.
Keep timers, compilation, control traffic and the reaper away from the callback's execution budget.
Measure the actual scheduler configuration. A profile missing its deadline stays offline-only.

### Miss and recovery

At the presentation boundary, consume the expected validated block or emit latency-matched dry bypass
for an effect and silence for an instrument. Apply a short precomputed ramp to reduce discontinuities.
A plugin with state that depends on a skipped input needs reset and preparation before rejoining.
Never insert a late block into a later quantum. Record the miss through a bounded host counter.
On seek, rate change, stop or revocation invalidate the stream generation and flush both host queues.
Recheck generation at device handoff. Already played audio cannot be recalled.
Separate the presentation deadline from the hard stream deadline, set two quanta from dispatch.
Apply the slot's overrun and suspension policy as well as the transport limit. After two consecutive misses
or a hard timeout suspend the stream, retire the helper and show a live processing failure.
Only a runaway call is interrupted for time. A single late block alone does not trigger a kill.
Offer a larger block or offline processing. Resume only after preparation and crossfade from the aligned bypass.
Offline export stops on a failed block. It never writes the live emergency substitute as approved output.

### Ship measurement

For block size B and sample rate R the one-block transport budget is B/R seconds.
At 48 kHz, 64, 128 and 256 frames add 1.333, 2.667 and 5.333 ms per serial node.
Two 128-frame nodes add 256 samples before device and algorithmic delay.
Target p99.9 from callback enqueue to validated ready block below 75% of B/R.
Reserve the remaining quarter for scheduling variation. Require maximum below B/R and zero missed blocks.
Measure dispatch, wake latency, DSP, snapshot, validation, CPU cost and end-to-end loopback separately.
Compare loopback with the same graph bypassed and check the measured shift against reported samples.
Test one hour per offered configuration under idle and concurrent render load, then repeat after suspend.
Cover 44.1, 48 and 96 kHz, 64, 128 and 256 frames, multiple placements and serial helpers.
Record device, driver, CPU, OS, policy, build, graph, duration, priorities, queue depths and every miss.
Measure deliberate fault recovery separately. Require bounded bypass, zero callback allocations and no waits.
A direct DSP benchmark cannot qualify IPC. The [engine study](research/engine-perf.md) supplies comparison workloads.
Enable live processing only for configurations that pass. Leave other qualified CPU variants available offline.

## 9. Accounting

Use the tighter of the [shape budget](permissions.md), the native profile and available app capacity.
Meter memory, work time, elapsed time, output size and call count separately.
These initial process targets bound a small CPU plugin. Larger ML models need a separately qualified profile.
Charge the sum of reservations before dispatch. Sharing one process never multiplies its allowance.

| Resource | Initial target per helper | Meter and enforcement |
|---|---|---|
| Committed memory | 512 MiB | External process or group meter and hard OS limit. Include code, stacks, allocator and private state. |
| Virtual space | 2 GiB on Linux | `RLIMIT_AS` with headroom for loader and mappings. Separate from committed memory. |
| Shared regions | 256 MiB live, 64 MiB each | Reserve rounded extent, staging and snapshots with the engine. Include host-created backing. |
| CPU | One logical CPU equivalent averaged over a 100 ms interval | Linux `cpu.max` of 100000/100000. Convert to the job's share of machine capacity on Windows. |
| Tasks | One process, one dispatcher and two precreated workers | Linux `pids.max=3` and no guest creation. Reserve one worker for live audio when admitted. |
| Descriptors | 64 open fds or the qualified equivalent handle budget | Linux `RLIMIT_NOFILE`, private handle ledger and external observations. |
| Writable persistent storage | Zero direct bytes | No writable package tree. Settings use the host's per-entry quota. |
| GPU memory | Zero directly owned by helper | Reserve host textures and temporary surfaces against the plan before submission. |
| Cold preparation | 2 s elapsed maximum | Supervisor deadline including launch, containment, load and Ready. A shorter call deadline wins. |

Use the app-wide outstanding-work ceiling from permissions. Charge physical shared backing once to that ledger,
and charge every private copy separately. Respect OS limits even when they also account for shared pages.
Account for mapped pages that belong to the host's cgroup. A helper's RSS alone misses those costs.
Sample CPU outside the helper and charge bounded host work to the initiating invocation.
If concurrent calls cannot be attributed reliably, charge the full overlapping process delta to each call.
Never use guest counters to release capacity. Keep queued, cancelled, retiring and GPU work charged until freed.
A hard limit ends the call. Count audio presentation misses separately under section 8.
Apply the entry budget policy and count a killed helper under section 4.
A monitor that notices exhaustion after the fact cannot establish a hard cap. Require a bounded worst case
for handles, threads, disk and kernel objects on each OS before enabling the profile.
The Plugins window shows current use, high-water marks, the limiting resource and affected placements.

## 10. Development and diagnostics

`craft-ext dev --native` uses a disposable profile, an immutable snapshot and the normal consent path.
Reload is a digest change. Revoke old handles, drain the helper, recheck the new scope and prepare again.
Do not point a running helper at mutable build output. Never load a package into the CLI process.

Expose `craft-ext dev --native --debug-helper` only in a developer build. Default off.
Show **“Developer mode · debugger attached to native helper · test data only”** while attached.
Before attachment say “Waiting for native helper debugger”. Show the PID, target, digest and launch generation.
Pause the trusted bootstrap at the confined pre-load barrier under a finite developer deadline.
Attach GDB on Linux, LLDB on macOS or WinDbg on Windows to the displayed helper process.
Load matching local symbols, set a pending breakpoint on `craft_call`, release the barrier and drive a fixture.
A debugger can inspect and modify helper memory. Use synthetic data and separate development credentials.
If platform policy blocks attachment, report it. Never weaken the distributed editor or production helper.
Use a separate signed development identity where required. Debug runs cannot qualify a release.
The switch grants no files, network, device access, helper path override or exemption from containment.

Keep bounded structured host logs of launch phase, target, digest, policy, call id, elapsed time,
resource peak, termination reason and OS exit status. Escape and cap guest diagnostics separately.
Keep guest text out of the trusted activity log. No document contents, paths, handles or tokens.
Default crash records exclude memory dumps. Store module build ids and module-relative offsets when available.
Match ELF build id and DWARF, Mach-O UUID and dSYM, or PE CodeView GUID plus age and PDB.
Symbolicate offline against locally supplied matching files. Refuse mismatches and never fetch symbols automatically.
Offer a previewed redacted report. No automatic upload. Logging and symbolication never run on audio threads.

## 11. Web

A web build offers no native runtime, helper discovery, desktop bridge or local execution service.
Inspect the index as data. Never extract executable members for use by a worker or forward them to another app.
A dual entry can use its eligible Wasm variant under the same saved-work rules as desktop.
Show a native-only entry as **“Not hosted here · requires native code on a supported desktop”**.
Keep its description, placement, parameters, state and fallback. Disable Enable and show the export consequence.
Opening the file cannot create a native grant. Saving preserves the unsupported record for desktop.

## 12. Migration from API 3

Reference tree is `plugins-craft-extensions` at `archive/pre-redesign-20261212`, commit `68bd8c3`.
Paths below are relative to `crates/`. See the [kit audit](research/kit-audit.md) and [migration](migration.md).
Port the useful implementation pieces. Do not retain an API 3 loader or compatibility switch.

| Existing piece | Keep | Change |
|---|---|---|
| `plugin-host/src/runtime/helper.rs` · `Helper::new`, `Lease` | Digest lease and checked development snapshot | Move ownership to the engine's process table. Key by plugin and document. |
| `Helper::acquire`, `State::owner` | Single active call per instance | Remove the serial process-wide lease and condition variable. Multiplex prepared compute instances and order the session actor. |
| `Process::exchange`, `answer_host` | HostCall and HostReply through the gate | Remove the four bulk socket copies. Validate shared references and private output before publication. |
| `Timed::attempt`, `Process::ready` | One monotonic deadline | Include spawner wait, replace 50 ms cancellation polls with notifications and bound every handshake. |
| `plugin-helper/src/launch.rs` · `Launched` | Dedicated spawning thread and owned kill/reap responsibility | Remove global child state and unbounded receive. Keep responsibility after caller cancellation. |
| `plugin-helper/src/native.rs` · `Guest::load` | Confinement before loading and ABI check | Replace `craft_plugin_init` and old symbols with the shared shim. Remove the 250 ms parent poll used on macOS. |
| `plugin-helper/src/abi.rs` · `invoke` | Local trampoline | Replace unbounded returned allocations and pixel-only pointers with checked spans and caller capacity. |
| `plugin-helper/src/wire.rs` · `Kind` | Six message purposes | Replace nine-byte JSON/bulk header with bounded binary framing and buffer references. |
| `sandbox/linux.rs` | Namespaces, Landlock, seccomp and parent-death signal | Require namespaces, isolate the root, use a syscall allowlist and install resource controls. |
| `sandbox/macos.rs`, `sandboxed_command` | Early policy application | Replace fd cleanup plus custom profile with a signed service and external lifecycle proof. |
| `plugin-helper/src/lib.rs`, `Engine::open` | Refusal when unsupported | Add the missing Windows implementation behind LPAC and job qualification. |
| `Lease::drop`, `CRASH_LIMIT` | Count failures and show quarantine | Replace four crashes with the two-failure policy, scoped by variant and session. |
| `plugin-sdk/src/manifest.rs` · `Unsandboxed` | Explicit choice of execution class | Remove the misleading name. Display “Native · restricted helper” only after qualification. |

## 13. Proof tests

Use `plugin-helper/tests/native-probe` and `tests/it/main.rs` as the fixture and driver starting points.
Run each common relation on Linux, Windows and macOS against the shipped helper and an actual app adapter.
Use synthetic private files, listeners, devices and documents. Check state from a separate trusted observer.
Drive races with barriers, injected deadlines and process notifications. Keep timing trials in section 8 separate.
An absent offer passes only its refusal test. Record the unrun positive qualification as outstanding.

### Common containment and lifecycle

- Install, inspect, bind and open a native-only package → no helper launch, constructor or descriptor call.
- Replace the verified image between inspection and launch → no substituted constructor executes.
- Deny a mandatory bootstrap step → no library load and a visible unavailable reason.
- Constructor reads a sentinel file or inherited credential → no sentinel delivery and no credential use.
- Constructor contacts a listener, device, sibling or OS broker → no unauthorized observable effect.
- Twenty placements in one document → one process and distinct placement state.
- Same plugin in two documents → distinct processes, channels, settings leases and staging buffers.
- Different entry authority in a live row → Busy or retirement and confirmed reaping before new admission.
- Revoke while the spawn reply is blocked → late child reaped and zero registered instances.
- Drop a caller after submitting launch → supervisor retains responsibility through final exit.
- Kill the app during load, execution or an infinite loop → no surviving helper or descendant.
- Crash after writing half a tile → no partial publication and every affected placement marked.
- Hang across host calls or cleanup → kill at the hard deadline and confirm reaping before reuse.
  Mark every affected placement.
- Two failing processes with many pending calls → exactly two strikes and one quarantined variant.
- Crash during an edit or file handoff → no automatic replay and a definite or unknown receipt.
- Exhaust process slots with pinned streams → bounded refusal without displacing live audio.
- Exceed a resource limit → bounded termination, independent app progress and eventual ledger release.

### Transport and audio

- Change an ABI size, alignment, revision or reserved field → rejection before the first author call.
- Fragment a frame at every byte boundary → exactly one valid decode or a bounded truncation error.
- Overflow a length, stride, plane offset or count → rejection before indexing or allocating the claimed extent.
- Replay a generation, epoch, sequence or terminal Reply → no duplicate action or accepted late output.
- Forge HostCall during processor run → no adapter invocation.
- Retain a writer after Complete → immutable publication fails or a validated private snapshot stays unchanged.
- Leave stale bytes in row padding → no old bytes visible to a later principal.
- Stop draining control traffic → bounded queue and independent deadline retirement.
- Render four bands and a reference frame → identical covered pixels and copy counters matching section 5.
- Send an impulse through two serial nodes in one helper → exactly two blocks plus declared algorithmic delays.
- Wrap the audio ring repeatedly → ordered presentation with fixed storage and no callback allocation.
- Return invalid counts, NaN, infinity or stale events → aligned bypass or silence for that quantum.
- Delay one block beyond presentation → no device wait, no late replay and one recorded miss.
- Seek or revoke with queued audio → no old generation reaches the next device handoff.
- Miss twice in sequence → stream detached and recovery requires fresh preparation.
- Signal a GPU fence late or write again after signalling → no unsafe publication or resource reuse.

### Linux

- Disable user namespaces, a required Landlock right or a cgroup controller → fail before load.
- Inspect root and descriptor table at first guest instruction → only the approved tree and channel set.
- Attempt process creation, policy change or unauthorized socket use from each worker → no external effect.
- Retain a writable memfd mapping or attempt a resize → freeze refused or size preserved without host fault.
- Exit the spawning thread while DSP loops → pidfd reports death and the cgroup becomes empty.

### Windows

- Omit LPAC opt-out, change SID or conflict with an outer job → suspended child never resumes.
- Plant an inheritable sentinel handle outside the allowlist → child cannot use it.
- Try a writable DLL search location, loopback exemption or shared registry write → no unapproved effect.
- Request write access through the input section or extend a mapping → no change to protected host bytes.
- Close the last supervisor job handle under load → job empties and the next profile sees no residue.

### macOS

- Use a mismatched XPC peer or stale service process → no bootstrap data delivered.
- Launch two documents and reconnect after a crash → no shared live process or recovered prior generation.
- Leave a marker in the service container or keychain → next generation cannot retrieve it.
- Load a quarantined third-party dylib under the distributed signature → approved closure loads or offer stays off.
- Invalidate a connection during a hang and kill the app → independent observer confirms service exit.
- Modify a shared input through a second mapping → host original unchanged and no trusted mutable alias.

## Open

- Which signed macOS distribution can enforce forced service exit and disposable storage for each process slot?
- Which Windows configurations can bound thread, handle and profile storage growth under LPAC and job limits?
- Which measured CPU and device profiles meet the live audio threshold at one block of delay?

## Spine change requests

Settled in [spine section 4](00-spine.md#4-the-engine). One helper per plugin per document serves one entry's
authority at a time. Retire and reap it before switching entries. There is no in-process native tier.
No requests remain.
