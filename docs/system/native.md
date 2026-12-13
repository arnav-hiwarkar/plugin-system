# Native plugins

12 December 2026 · API 4 · [System spine](00-spine.md)

**Revision 2 · 12 December 2026.** Applies D1, D7, D9, D39, D40, D47, D49, D51, D56, D58, D62, D66–D69,
D85–D86, D99, D106 and D108–D110 as amended through D164 in [decisions](decisions.md).
All desktop native offers are withheld. See the [target evidence](research/platform-review.md#native-retirement).
[Limits](limits.md) owns all budgets.

**Wasm is the default. Native runs only in a contained helper on a qualified desktop system.**
The editor never maps package code as executable, even to inspect it, run a test or read a version.
A signature, an administrative policy and a developer switch cannot make an exception.

## 1. Choose the work first

An author chooses a path per pass. Start with the data already in the host.
A blur between two GPU passes should stay there. Compiling the blur for the local CPU adds a readback.
For supported models use the declared host inference route and its verified dependencies.

| Need | Path | Reason to choose it |
|---|---|---|
| Existing operations, including FFT, colour, resampling and inference | Graph | The host can fuse, cache, tile and schedule the plan. |
| A new per-pixel operation or parallel reduction | Shader | The host validates WGSL. Compute reductions need `gpu-compute@1`. |
| New CPU math, shaping a typed buffer, portable DSP | Wasm kernel | SIMD, one build and no native grant. |
| A required library cannot target Wasm, or a measured kernel misses its budget | Native | The same call can use the target CPU and linked machine code. |
| A tool, panel, command or file picker | Wasm session and host services | Native grants no extra document, UI or file access. |

Use native for a codec with a memory API, a solver with a CPU library or an existing DSP kernel.
Pass buffers with checked lengths. A solver can divide a long run into Job units (section 4).
Qualify live and offline DSP separately. Sample libraries can stream on either runtime (section 8).
A dependency must work within the admitted workers and memory. It cannot open a device, start a daemon,
contact a licence server or require a JIT. The host refuses network, local-service and device brokers in the core.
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
its limits. Negotiate per slot. Compare both variants against the same slot and extension set.
An optional Cargo feature selects linked code. A portable implementation can also build unchanged for native.

For example, build a `cdylib` with a `native` feature that selects the optional desktop dependency
`room-sys`. Set the release panic strategy to abort.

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

Run `craft-ext build` for core Wasm without WASI and `craft-ext build --native` for the local Rust host triple.
For another desktop use, for example, `craft-ext build --native --target aarch64-apple-darwin`.
`--target` requires the matching linker, system SDK and dependency artifacts. Fail on a missing toolchain.
`--native` enables the crate's `native` feature when declared. It never activates the result.
Build in separate target directories with a locked dependency graph. Record the target and feature set.
Collect selected artifacts from the same source and descriptor revision. Refuse stale or missing variants.
Run portable and native fixtures through `craft-plugin-test` on qualified targets. Cross-compilation alone
does not satisfy that check. Test decoded state, outputs, latency declarations and failure behavior together.

### One package

A package such as `room.craftplugin` can contain `plugin.json`, `wasm/room.wasm`, `assets/hall.bin` and
`native/aarch64-apple-darwin/libroom.dylib`. Other targets have their own directories.
Each file must fit `package.member` (256 MiB per file).

Where both exist the two variants share one build-time entry descriptor.
Only `craft-ext build` calls the module's `craft_descriptor` export, once on the author's machine in the engine
with no host calls served. Apply `describe.elapsed` (1 s), `describe.memory` (64 MiB) and `wire.descriptor` (1 MiB).
Supply static `[[static_entry]]` rows in `Craft.toml` for native-only entries and descriptor-free
portable modules. The target lists must match [the packed code](tooling.md#the-abi-contract-for-non-rust-guests).
`craft-ext pack` writes the description to `plugin.json` with the final member metadata.
Hosts, installers and `craft-ext inspect` learn the entry contract only from `plugin.json`.
Installation and binding run no package code. The helper never loads a library to describe a package.
The deterministic ZIP and its SHA-256 content index cover all targets. A platform signature changes bytes.
Finish platform signing before indexing. A member digest addresses those final bytes within the package.
No self-digest field in the manifest. No second package identity for native.
The generated `code.native[]` record in `craft-plugin-wire` holds these fields. In `Craft.toml`,
`native.helper_memory` and `native.helper_threads` supply the two fields of `resources`.

| Field | Required value |
|---|---|
| Entries | Sorted stable entry ids, each with the same descriptor and `@major.minor` kind version as its portable variant if present. |
| Triple | Exact Rust target triple, one unambiguous image per entry and triple in this profile. |
| ABI | API 4, native descriptor revision, pointer width 64, little endian and platform C calling convention. |
| CPU features | Sorted minimum ISA extensions above the triple baseline, including OS register-state support. |
| Minimum system | OS version or kernel floor, runtime family and minimum runtime or symbol versions. |
| Library | Canonical regular member under `native/<triple>/`, byte length and SHA-256. |
| Load closure | Every transitive import edge resolved to a named system library in the qualified profile. |
| `code.native[].resources` | `helper_memory` in bytes and `helper_threads` in workers. See section 9 for admission. |
| Compatibility | Entry version, state version and output contract shared with the entry, including audio delay and tail. |

Declare the code generation baseline for every linked archive. Reject a machine-local CPU target at pack time.
Inspect binary metadata and compare it with the declaration. Metadata cannot prove which instructions execute.
Check actual CPU and OS support before launch. Treat an illegal instruction as a helper failure.
Reject mismatched architecture, translation without qualification, absolute package imports, ambiguous aliases,
unindexed executable members, symlinks, unexpected search directories and unresolved dependencies.
Parse ELF dynamic entries, Mach-O load commands and PE imports including delayed imports without loading code.
Include weak dependencies or reject the variant. Reject loader redirection outside the closure.
Use exact identities for approved system images in the OS qualification record. Recheck after OS updates.
Only the confined helper loads the selected Craft library for its exact target. Link all non-system dependencies
into that image. A linked codec, solver or DSP library is part of the verified image and shares its restrictions.
Only approved system images may load beside it. No sibling dynamic libraries, downloaded code or executable assets.
Neither the app nor the helper may host a foreign plugin format, scan for installed plugins or load one through
a wrapper. Reject foreign discovery, import of executable plugins and export as a plugin for
another host (D163). A file grant supplies data only. Reject a package that requires a foreign loader.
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
In a graph, `g.native("denoise").input(src, reach).run_or(fallback)` requires a fallback image.
Validate its layout, grid, dependencies and authority independently. It must be
available without the helper. On absence, refusal or failure it may supply a **marked preview**
under a still-valid binding. Cancellation or revocation discards dependent work. Keep substitutions
out of exact caches, feedback, checkpoints, derived media and final delivery. Only the slot's
[output policy](compute.md#13-failure) can allow a warned final substitution. An entirely native
entry may have no portable variant. Its missing-placement display is host-owned.
Opening a document shows saved or cached results and runs nothing. Only entries already on can run at the next
evaluation. A document cannot enable them. Headless export cannot answer a consent sheet.
Follow [permissions](permissions.md) for continuity across updates. Compare the scope of `native`, including
target, library digest and policy. Approval for old executable bytes cannot cover different executable bytes.
A changed permission or execution scope retires the old helper before dispatch to the new one.
Use the [native warning](permissions.md#native) verbatim. Explain that failure stops all work in that exclusive
process generation. “Keep using Wasm” leaves native execution off.

### Offline licences

The user adds a `.craftlicence` file in the Plugins window. The host verifies its signature against the
package's publisher key and checks the package identity and term offline. For machine binding the user can
copy an opaque installation code to the vendor. The helper receives only the result through the SDK
(`cx.entitlement() -> Entitlement::{Licensed { features, until }, Trial { features, until }, None}`).
Keep the licence file and installation identity in the host. An entitlement grants no additional permissions.
The helper cannot use a licence server, activation daemon, network connection or dongle.

## 3. ABI inside the helper

[Engine section 7.2](engine.md#72-the-call-descriptor) defines the single `CraftCall` descriptor (D49).
Generate the native and Wasm shims from that definition in `craft-plugin-wire`. Entry calls and host calls
each take one pointer to it. Keep the four runtime exports. Only the build tool may call `craft_descriptor`.

Use the target C ABI with unmangled exports and default alignment. In the 64-bit native form, local pointers
replace linear-memory offsets. The helper supplies the local host-call trampoline only where the phase permits.
The trampoline is null for a host call and for a Processor. No editor function address crosses IPC.
Check the ABI and descriptor revision before dispatch. Verify generated sizes, alignment and field offsets on
each triple. Native revision 1 accepts immutable input and private output spans only. Reject in-place access.

For a host call the shim builds a separate descriptor for the active invocation and its `CraftHostRequest`.
Use only prepared regions. The shim checks spans against the typed layout before lending slices.
The host independently checks ids, phase, sequence, permissions and framing (section 5) against private state.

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

Apply the engine's status and length checks in both directions. On a protocol fault discard the output
and retire the helper. Never trust a returned pointer or changed span length. Never retry to discover a size.
Use `extern "C"`, abort on Rust panic and translate C++ exceptions before crossing the wrapper.
No unwinding, long jump, allocator transfer, Rust reference, trait object, `Vec` or C++ object crosses the ABI.
See the [Rust FFI rules](https://doc.rust-lang.org/nomicon/ffi.html).
A fault in any export, constructor, callback or cleanup loses the helper. Host validation always runs again.
Increase the descriptor revision on a local layout change. A change to shared semantics follows API versioning.
Never try an API 3 symbol after a failed API 4 lookup.

## 4. One helper per plugin per document

### Authority and placement

A helper is a 64-bit process. It serves one [authority context](engine.md#62-authority-contexts) for its
entire life (D117). The authority includes the precise entry, document, audience and input scope. Before a slot can
serve any other context, close admission, retire the old process and confirm [disposal](#failure-and-retirement). Start a fresh generation
with new channels, mappings and handles. A change of digest, policy or retained access also requires retirement.

Within a context the host keys document work by installation and live document identity.
`helper.count` (one helper per package per document) includes startup and retirement. Two windows on the same
document share the capacity limit. Reopening creates a new identity. Pin the verified image and generation to the row.
Pool pixel, geometry and value instances only for identical admitted scopes. An armed audio placement
occupies the process exclusively through disposal. Closing the document retires its helper.

Each helper has one launch, control channel and process reservation. Those costs are per helper. Each armed
placement still needs its own signal state and transport latency.

A native session entry occupies the slot for its exact binding. A documentless session uses a separate
app-session slot with no document access. Never use that slot for document work. While a slot is occupied,
queue a different authority only when the current work can finish and the process can be reaped within
budget. If the current instance must remain pinned, report the competing native configuration unavailable
before arm. A separately admitted Wasm alternative can run in its own instance. Do not switch silently.
This limits simultaneous native-only tools from the same package. Show the conflict in the app offer diagnostics.
One package may still provide several Wasm entries and one active native accelerator per document.

A thread, instance id or message tag cannot isolate hostile code inside one process. Assume it can see all
memory and impersonate any outstanding call there. Never place another authority context in that process.
Invalidate pending calls and retire all affected generations when the context is revoked.

### Solver Jobs

Each running Job segment has its own authority and exclusive process lease. It can use a dedicated admitted helper
worker in the document row. This consumes a worker and its stack within the reservation in section 9.
Keep the session actor available for panels. Send progress events and share durable results through the scoped
store. Report `cx.progress` at least once per unit without charging `call.host_calls`. Queue work without a free
worker or beyond `job.concurrent` (2 running Jobs per installation).

A solver can stage a batch of iterations and save where to continue. A segment enters `run` once. Each checkpoint
ends a unit inside that call. The helper worker parks in the host-call trampoline while the gate serves it.
See [engine section 11.5](engine.md#115-jobs-units-checkpoints-pause-and-resume) for the unit and segment rules.

1. Admit a unit under [`job.unit`](limits.md#7-jobs) (the Job row per unit). The defaults are `call.memory`
   (256 MiB), `call.work` (30 s), `call.elapsed` (60 s), `call.output` (64 MiB a chunk) and `call.host_calls`
   (256 calls). Each unit has its own clocks, counters and receipt. Parallel work shares the unit budget.
2. Call `cx.checkpoint(&cursor)`. The cursor fits `job.cursor` (1 MiB). It can name versioned solver state in
   `cx.store(Scope::Project).index()` and record the input stamp and next iteration.
   Require [durable recovery eligibility](permissions.md#job-units-pause-and-resume). Never save process pointers or live handles.
   Send large cursor bytes in a prepared span. The host validates the result and input stamp and commits the
   unit's transaction and cursor together into the run's undo group. A failed commit advances neither.
   Retain the previous solver state until the new checkpoint commits. Discard unreferenced staged state.
3. After saving, `cx.checkpoint` returns `Paused` or `Cancelled` when requested. Pass the result up to exit `run`
   and release the instance. If the worker fails to return within `call.cancel_grace` (500 ms), retire the helper.
   On success the same instance continues with a fresh unit budget.
   `job.calls` (no total cap) and `job.elapsed` (10 minutes of wall time per unit, waits included)
   still apply. A run that keeps checkpointing has no total time cap. The finish forms are
   `JobEnd::{Done, DoneWith(report), Partial(result)}`. On cancel discard unfinished work and offer to keep the
   last checkpoint's result.
4. After pause or interruption offer **Resume** for eligible checkpoints only. Drop uncommitted work even if the helper died
   before acknowledging a commit. The host's last committed cursor decides where to continue. Only the user
   can resume. Reopening a document runs nothing. Recheck the binding, grants, input stamp and referenced
   state, then admit a fresh instance with fresh handles. Read `cx.cursor::<T>() -> Result<Option<T>>` once at the start of
   `run`. A new run gets `Ok(None)`. A decode failure ends the segment. If saved inputs or state no longer match, report the conflict.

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
Start the shape's elapsed clock at admission. Exclude only the [authorized waits](engine.md#94-timeouts-cancellation-a-busy-or-modal-app).
Charge helper queueing, cold launch, load, retry and reply validation to the original deadline. Explicit preparation has its own admitted call and deadline.

1. Recheck the offer, decision, immutable package lease, helper allowlist and qualification record.
2. Resolve the installed helper from the app's protected distribution. Check its digest, architecture,
   platform signature where required and policy revision. Hold the verified image stable through execution. Qualify any platform signing route against its actual offline load check before offering it. Require trusted image verification and hold the route unavailable if certificate expiry alone can disable the installed digest.
3. Construct a fresh environment from fixed runtime essentials. No search path, loader override, proxy,
   credentials, user configuration, debugging variables, inherited console or writable working directory.
4. Create the private channel and only the allowed child handles. Do not pass app, document, account,
   display, network, job-control or broker storage handles. Close duplicate child ends in the parent.
5. Start trusted bootstrap code only. Install all OS controls, verify each setup result and stop on failure.
   Confirm effective policy from the supervisor wherever the OS exposes it. Check the launch generation again.
6. Order release of the load barrier with [revocation](permissions.md#8-revocation-and-publication).
   Revalidate authority, execution scope, policy and the immutable closure under that guard. Constructors and resolver callbacks are guest code.
   Load eagerly with local symbols. Check exports and ABI. Bound all initializers under the same deadline.
7. Match Ready to the outstanding launch, protocol revision and generation. Recheck grants before registration.
   Ready signals protocol progress. Qualification comes from separate, externally observed tests.
8. Prepare state and buffers before first dispatch. Unexpected data, disconnect or stale registration retires the row.

Engine module preparation holds immutable metadata and leases only. It cannot start a
process. Start lazily on authorized work or explicit preparation for playback. Never prewarm on install or document open.
Keep idle ready helpers warm only for the same row and generation. No pool of reusable foreign processes.
Reserve capacity against section 9 before launching. Keep warm helpers charged.
Count starting and retiring processes. Evict idle helpers least recently used before refusing new work.
Only evict restorable state. A live stream stays pinned through playback. Never evict to meet a callback.
Queue bounded offline work in document round-robin order. Return Busy when no slot can meet the deadline.
Show “Waiting for a native helper” with Cancel. Do not present queue pressure as a plugin crash.

### Failure and retirement

Native code runs outside Wasmtime. On a hard stop the supervisor kills
and reaps the whole helper, including every worker. A late audio block follows section 8. The document keeps its records
and last validated checkpoints. Mark every affected placement failed in Health, show the kind's fallback in
preview, stop final and derived output and discard unpublished results.

A hard deadline, malformed frame, abnormal exit, broken channel, revocation or failed resource check closes admission.
Advance the generation and invalidate all pending work, handles, drafts, stream slots and derived results.
Order invalidation with the last publication check. Already committed edits remain undoable.
Send no shutdown callback on abort. Stop through the owned OS process reference and drain the reaper.
Never wait for destruction on the UI, render or device callback. A normal close can use bounded clean shutdown.
Enter Reaped only after an external witness observes the exact process exit, no remaining
members of the containment group, drained I/O and bridge readers, and disposal of generation-local
resources. Keep reservations and leases through that fence. Transfer retained backing to the
consumer's charge before release. Neither an empty channel nor a timeout proves disposal.
Test supervisor loss with a pending launch. Require the same fence before reusing affected slots.
If a child cannot be reaped, show “Access stopped · closing worker”. Block new native starts on that system.
An uncertain external action gets an unknown receipt. Never replay an edit, file write or other side effect.

Restore placements from validated host state with fresh handles. Count a process failure outside live audio once
regardless of its worker count. At `helper.failures` (2 failed processes per variant per app session),
[quarantine the variant](engine.md#106-failure-memo-and-quarantine). Key the count by installation,
digest and target across documents. A successful tile does not clear it. A user retry clears it after
a fresh eligibility check. A containment failure disables the profile. Retry cannot override it.

Allow `helper.retry` (1 automatic retry per idempotent preview) only after confirmed exit,
reaping and disposal, within the original remaining work and elapsed budgets
and while the variant is eligible. Never restart a Job automatically. An intentional stop, cancelled queue item
or unsupported platform incurs no failure. Live audio follows section 8 alone.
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
Only Call carries a scheduling hint, an unsigned little-endian 64-bit remaining duration in
nanoseconds immediately after the reference array and before the generated API 4 message.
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

Validate the header before allocating. For Call and HostCall, limit the reference count
to `wire.spans` (64) and `wire.host_spans` (8) respectively. Other tags carry zero references.
Reply and HostReply use only the reserved slots. Prepare describes the allocation set in
its body. Compute the prefix as 32 times the count plus the Call hint if present. Check
that the declared body covers the prefix and the remainder fits `wire.frame` (256 KiB).
Require exactly 48 plus the declared body length on the channel, using checked arithmetic.
Charge the entire envelope to queue memory. Apply `wire.depth` and the engine's
[complete frame checks](engine.md#completing-a-call) to the inner message. A full legal
API reply still fits. Never enlarge the inner allowance for a smaller reference array.
Apply the calling shape's host-call budget. Preallocate bounded queue space from the reservation, including replies and cancellation.
Reject queue overflow before assigning a buffer. Coalesce superseded previews. Never drop an accepted edit.
An expired queued call releases its reservation. Cancel an executing call by invalidating its output first.
Close publication and wake waiters immediately. Target cooperative return within `cancel.latency`
(100 ms). Terminate on the earlier of the hard deadline and `call.cancel_grace` (500 ms from
cancellation) if no terminal reply. Never restart that interval on progress. A terminal reply
cannot release a retiring slot. Keep the process charged until confirmed reap.
Revoke, protocol failure and a hard deadline kill immediately. A peer that stops reading cannot delay them.

### Region ownership

Allocate region extents in the host with checked page rounding. Use the engine's plane alignment.
Zero padding, unused channels and new output storage. Charge mapped capacity, including alignment.
Use separate objects for input and output. Never share an editor heap page or unrelated suballocation.
A frame, tile, audio block, model or byte buffer uses the same region table.
Declare format, dimensions, row stride, plane offsets, valid rectangle or sample range in the typed layout.
Use `span.bytes` (64 MiB per span, author-declared whole frames up to 1 GiB) against the app pool.
Split larger compatible work along declared tile boundaries. Refuse a required contiguous span that cannot fit.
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
Order the first input exposure with cancellation and retirement. For already mapped pages
that point is the first write, even before a Call frame. For populated private backing it
is the grant of access. Stage privately before this point where a long copy would block
retirement. A later control message cannot retract exposed bytes.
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
externally established. If release cannot be verified, retire the process before another region exceeds the reservation.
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

Count by [engine section 8.7](engine.md#87-copy-counts) (D7).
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

Native and Wasm entries request GPU work through the same plans and host services.
A Processor builds a `Graph` in `plan`. It names host kernels, package WGSL and typed inputs.
It cannot call out while running. Session code uses the same gated `cx.services()` calls as Wasm.
`craft-plugin-compute` checks interfaces, texture sizes, binding ranges, dispatches and pass dependencies.
The host owns the device, queue, command buffers, barriers and transient pool.
The helper receives no adapter handle, surface, driver endpoint, shader compiler service or queue.
The core profile admits only full-screen fragment passes. Compute passes and storage buffers need `gpu-compute@1`.
Draws of host-owned vertex, index and instance buffers with depth need `draw@1`.
No readback occurs between GPU passes. Budget one explicit transfer per CPU/GPU crossing, including a CPU sink.
A CPU run between GPU passes requires explicit readback and upload in the plan's cost.
Charge both transfers and temporary allocations. Never schedule a hidden readback on a device callback.

The host admits work against its device budget. The helper cannot map GPU objects, submit commands or open
a driver. If an offer is missing, use the declared fallback or report why the entry cannot bind.

### Inference

A qualified raster plan adds `inference.infer(g, &model, inputs)` (`Op::Infer`). Only eligible
session entries can submit `cx.services().infer(&model, inputs)`. The [host](compute.md#inference-service)
validates dependencies, schedules CPU or GPU work and tiles only where equivalent. A native variant
cannot override model refusal, read weight members, download a model or load a driver.
Live audio uses `craft::dsp`. Supply prepared results from a separate authorized Job.
No inference service in audio prepare or process, even offline.

## 7. Containment and qualification

### Release rule

Qualify Linux first, Windows second and macOS third. Linux has the most explicit controls over the
process tree, file view and syscall surface. Windows needs LPAC and job proofs together.
macOS also needs proof of independent service lifetime and third-party loading under the shipped signature.
Each target passes independently. A pass on one architecture or packaging channel enables no other.
Qualify CPU first, then live audio. Neither qualification grants direct GPU access.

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

Qualify the admitted memory and worker range, including parallel calls with several GiB committed.
Set limits from the reservation before any package code runs. Apply the same sandbox to the dispatcher,
every worker and all library callbacks. The host accounts for every thread's stack and CPU use.
Allow no guest-created pool or child process. A change beyond the installed controls needs a new admission
and a freshly confined generation. If enforcement cannot be shown for that configuration, refuse it.

### Linux

Use Rust `rustix` or `libc` bindings, `landlock` with hard requirements and `seccompiler` for per-architecture BPF.
Keep the spawner thread alive for the supervisor's lifetime. Start a single-threaded verified bootstrap.
Use a pidfd owned by the supervisor from creation or acquire one before releasing a blocked child.
Prevent premature reaping while acquiring it. Never signal an unchecked numeric PID.

1. Create a dedicated delegated [cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html) leaf.
   Set and read back `memory.max`, `memory.swap.max`, `pids.max` and `cpu.max` before releasing the barrier.
   Live DSP workers also need the separate kernel runtime reservation in section 8.
   Derive the memory ceiling from the admitted charge, including any backing charged to this group.
   Reserve a proven bound for transient memory overshoot within the admitted total or refuse.
   Bound ordinary CPU bandwidth by the share remaining after deadline reservations.
   Set the task count to the dispatcher, admitted workers
   and any required bootstrap threads. Verify membership and controllers. Give the child no delegation handle.
   Set hard [rlimits](https://man7.org/linux/man-pages/man2/getrlimit.2.html) for address space, open fds,
   file size and core size. Size the virtual address range for the admitted heap, stacks, loader and shared
   mappings with checked 64-bit arithmetic. Refuse missing delegation or any unsupported reservation.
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
   after credential changes. Require a fresh generation-bound round trip from the original creating
   thread after arming. Abort if that thread is gone even if another thread still owns the channel.
   Do not allow guest changes to the signal or credentials.
5. Require [Landlock](https://docs.kernel.org/userspace-api/landlock.html) ABI 6 or a reviewed newer ABI.
   Handle the profile's full filesystem rights, allow only required reads in the private tree, and deny TCP
   bind and connect. Scope abstract Unix sockets and signals. Require full enforcement.
   Landlock alone cannot retract inherited fds or mediate every socket family and metadata operation.
6. Precreate the dispatcher and all admitted workers under those restrictions. Install the final
   [seccomp-BPF](https://docs.kernel.org/userspace-api/seccomp_filter.html) policy on every thread with
   synchronized installation. Abort on a failed thread sync. Check architecture and syscall ABI.
   Kill the process by default.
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
   and a [CPU hard cap][cpu]. Set the commit limits from the admitted memory, including worker stacks.
   Convert the total worker CPU share to the job's fraction of machine capacity. Verify both before load.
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
   Prepare workers under the same token, job and mitigations. Verify containment before TLS callbacks
   and `DllMain`. Never give a worker a privileged token or a supervisor handle.
7. Terminate the job on revoke while holding its controlling handle. Observe the process handle
   signalled and query the empty job. Do not depend on a completion notification.
   Drain I/O, close all section and job handles, remove the profile and verify disposal.

LPAC still has OS-defined access. Test profile files, registry, named objects, credential stores, COM,
device APIs, graphics access, network and loopback exemptions. A job process limit does not cap threads,
kernel handles or disk consumption. Require an independent enforceable bound on each. The declared worker
count and a precreated pool alone cannot constrain hostile code. Refuse the profile without that proof.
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
   A second connection proves no process separation. Require a fresh service process per slot.
   Limit concurrency to the independently qualified slot count.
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
   Prepare all workers inside the signed service with the same sandbox. Require an external limit on
   aggregate committed memory, task count and CPU share for the reservation before loading.
   Establish the actual loaded image and dependency identities. Check constructor effects externally.
6. Register [EVFILT_PROC with NOTE_EXIT][exit]
   against the verified service before loading. Recheck peer identity after registration.
   On retirement invalidate the channel. Require externally enforced termination and process-exit evidence
   before reusing a slot. Verify no old process, files, preferences, keychain state or Mach rights remain
   reachable by the next generation. A failed cleanup blocks the slot and disables the profile.

The system owns the service lifecycle. Closing a connection cannot prove that a hung service was killed.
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
for the helper. Reserve the prepared DSP worker for its single admitted placement (section 9).
Pin the instance, scratch and rings to that placement. Process blocks in order within a placement. Never overlap its calls.
Keep the same processor run message and buffer slots. Decode the invariant part once at preparation.
A ring slot carries the varying block fields. The shim invokes `craft_call` on a pre-grown instance.
A block makes no control-channel round trip. A processor has no host calls. Link FFT, resampling and
oversampling from `craft::dsp` when needed.

Admit a fixed sample rate, quantum Q, channel layout, event budget, declared algorithmic delay and tail.
Require one Q-frame submission per device cycle. Coalesce contiguous spans into one call with
rebased event offsets and one shared budget. Refuse live native when conversion, a discontinuity or variable callback
sizes cannot preserve this schedule. A call boundary alone never advances the presentation sequence.
Prepare DSP state, scratch, rings, dry delay and recovery ramps. Enforce `audio.resident` (touch the live instance's
committed memory and armed preload pages before arm and keep them resident). Touch the transport buffers too.
Require proof of residency within the admitted profile. Run a warm block and restore the initial state.
The helper sets flush-to-zero and denormals-are-zero where supported around each DSP call, live and offline.
It restores the worker's previous mode on return. It reports the effective mode at `prepare` through
`cx.flushes_denormals()`. The SDK's `craft::dsp` flushes in software where the engine cannot set the mode.
Apply `audio.agreement` (within −120 dBFS across engines on content with a decaying feedback tail, bit-identical on
the same engine). Recreate signal state on rearm. Saved `State` and placement data survive a save (D108).
A format change tears down and prepares again outside the callback.
Submit input block N for presentation in block N + 1. Count one block per node. Distinct placements need distinct authorities.
Exercise a serial native chain with two separately admitted packages. Sum delays along each path. Preserve the same compensation in an offline bounce.
Align faster parallel paths to the slowest. Report transport and algorithmic latency in samples separately.

### Rings and ownership

```text
device callback → host input queue → host bridge → shared input ring → helper DSP
device callback ← host ready queue ← host bridge ← shared output ring ← helper DSP
```

Use one producer and one consumer per arrow. The host bridge is a scheduled engine worker.
The device callback sees only host memory and immutable prepared configuration.
Size and reserve each ring at preparation. Keep its capacity fixed during playback.
Capacity does not authorize playing a block later than its declared presentation time.
Use a private monotonic block number and a fresh stream generation. Start sequence numbers at one.
Derive the slot from the host's expected sequence modulo capacity. Retire before wrap.
Keep producer and consumer counters on separate cache lines. Never use a guest counter as an array index.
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

The host sets the generation, sample position and maximum counts. Encode the 32-byte records of
[format 17](engine.md#81-layouts) from [SDK §5.9](sdk.md#59-audioeffect-audioinstrument-noteeffect). It carries `NoteId`, `NoteEnd`, `Choke`,
`Midi`, and frame counts on `NoteExpression` and `Modulation` ramps. Bound event storage by `audio.events`
(4,096 per direction across all spans). Consume instrument completions at the host. Reserve separate input spans for audio frames and output spans for stream
commands and page requests when `streaming@1` is offered.
The bridge orders the first shared write of each bounded block with [retirement](permissions.md#8-revocation-and-publication).
Match the live authority, placement, transport and block. If retirement wins, write nothing.
If the write wins, account for exposure of the whole admitted block. Require a new decision for
the next one. Filling the slot then release-storing its sequence schedules processing. The helper
acquire-loads before processing. The sequence cannot hide a partially filled slot from its reader.
Check output independently at device handoff. Keep coordination off the callback and decline
live operation if these boundaries cannot be proved.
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
Retire expired transport slots with a bounded drain. Report stalls to the supervisor outside the callback.
The callback consumes the exact presentation block once. It performs bounded copies, mixing and atomics only.

### Sample pages

The entry declares `AudioLayout::streams(id, StreamSpec { slots, preload, fade })` with `streaming@1`. A session
entry binds files from a granted content root or installed sound pack through `tx.bind_streams` under
`common::OwnData`. The host resolves the files and stamps before arm. At `prepare`, `cx.stream_slots(id)` gives one
`StreamSlot` per bound region. Admit `stream.slots` (1,024 streams per placement) and pin each region's preload head
in `stream.pool` under `stream.preload` (8,192 frames by default, up to 65,536 frames per region). Copy the onset
table into the instance at arm so a start within its prepared frames can sound in the current block. An indexed
`asset.bank` names presets and conveys no file authority.

Use [engine §6.6](engine.md#66-stream-pages-streaming1) for stream calls, admission, offset, phase,
read-ahead, page delivery and cancellation. The bridge revalidates the approved region, cursor and
generation at each boundary. A decoder for another format would need brokered bytes and an
additional non-DSP worker under the **same** placement authority. A distinct Job, extra source
scope or second process cannot share this slot. Require independent bounds for decode work,
verified sample identity and exclusive DSP time attribution. Without that evidence refuse direct
streaming. Instead the user may convert locally before arm, validate and bind the new source
explicitly, then release the conversion process before playback.
The helper receives no source descriptors, paths or pool mappings. Copy scheduled intervals
and random pages into prepared transport storage and then private instance memory. Charge both copies
and enforce `stream.fill` on the payload. Never accept commands for an expired presentation.
Retire and reap the helper on revocation. A live shortage uses the protected fade. The offline stream
waits between blocks while keeping its lease and original deadline. Return the host compute
worker to the ready queue under [engine §11.7](engine.md#117-offline-audio-and-cancellation).

### Wakeups and priority

The callback uses release stores into the private input queue. No syscall, allocation, lock, logging or wait.
The bridge and helper check sequence counters directly while active. Use a bounded spin allowance charged
to the CPU budget. Park a worker only after publishing its sleep intention and rechecking the sequence.
A worker signals a sleeping peer only on transition to work. Wakeups are hints. Recheck the predicate.
A parked bridge uses a timed wake aligned to the next predicted quantum. The callback never wakes it.
Prepare and start workers before the device starts. A missed wake cannot hold up the device.
The worker may wait only until the remaining deadline. No repeated unbounded polling on the device thread.

Real-time admission covers the host bridge and each admitted helper DSP worker. Configure the helper workers behind
the pre-load barrier, under section 7's controls. Keep launch, compilation, control traffic and reaping off the DSP
workers. Validate the effective policy and the CPU bound on the shipped profile before offering live processing.

- **Linux.** Workers start at `SCHED_OTHER`. With the confined helper held at the barrier, a trusted host-side
  supervisor with OS-granted `CAP_SYS_NICE` sets `SCHED_DEADLINE` with `sched_setattr` on the verified DSP worker
  threads only. Use the admitted runtime and device period. Require kernel admission and throttling for the DSP
  reservation. Budget the sum of each runtime divided by its period plus the ordinary
  `cpu.max` quota divided by its period. Include the host bridge in overall admission.
  Keep the capability in the supervisor. The helper has
  no scheduler handles and its syscall filter denies scheduling changes. The supervisor accepts no guest scheduling
  requests. Idle wakeup uses a bounded wait on the dedicated shared futex.
  [Linux scheduling privilege][linux-sched] · [Kernel deadline scheduling][linux-deadline]
- **macOS.** In the signed App Sandbox service, each prepared DSP worker sets its time constraint with
  `thread_policy_set` before joining the device's audio workgroup. The host obtains the workgroup and sends only its
  Mach send right through the authenticated bootstrap. Each worker reconstructs the reference with
  `os_workgroup_create_with_port` and joins with `os_workgroup_join`. This reference allows membership. The host
  retains interval control and all audio device rights. Add no entitlement or service lookup for scheduling. Use a
  precreated Mach semaphore for a bounded idle wait. Qualify the CPU bound and the limited rights separately from
  workgroup membership. [Mach thread policy][mac-thread] · [Workgroup port][mac-port] · [Workgroup join][mac-join]
- **Windows.** In the LPAC bootstrap, each prepared DSP worker calls `AvSetMmThreadCharacteristicsW` for
  `Pro Audio` under its existing token and the existing job CPU hard cap. The registration is for the calling
  thread. Qualify MMCSS using the existing LPAC policy and verify that the job still bounds aggregate CPU use with
  these registrations. Keep device, supervisor and job-control handles in the host. Use unnamed auto-reset events
  with only the required wait or signal rights. [MMCSS][mmcss] · [Job CPU rate control][cpu]

If the OS refuses priority, workgroup membership or residency, or the profile cannot prove the same containment and
resource bounds, fail live admission and state the reason. Reap an incomplete launch. A qualified offline profile
can start a fresh non-real-time generation. Keep the live offer disabled on that system. On a device change or loss
of scheduling during playback, close live dispatch. Rearm only under a qualification that matches the effective
configuration. Keep the same sandbox and privileges through refusal and recovery.

[linux-sched]: https://man7.org/linux/man-pages/man7/sched.7.html
[linux-deadline]: https://docs.kernel.org/scheduler/sched-deadline.html
[mac-thread]: https://developer.apple.com/library/archive/documentation/Darwin/Conceptual/KernelProgramming/scheduler/scheduler.html
[mac-port]: https://developer.apple.com/documentation/os/os_workgroup_create_with_port
[mac-join]: https://developer.apple.com/videos/play/wwdc2020/10224/?time=529
[mmcss]: https://learn.microsoft.com/en-us/windows/win32/procthread/multimedia-class-scheduler-service

### Miss and recovery

Follow [engine section 11.6](engine.md#116-live-audio-timing) and D109. `audio.deadline` is advisory and uses the device period even when the host splits a block. Scheduling can miss a slot on a non-real-time desktop. Keep valid output that finishes late for its own slot. Mark the
overload on `audio.meter` (peak and 99th percentile of the share of the device period).

Prime the first Q frames with silence. Keep the substitute for input N through N + 1, including
algorithmic delay. Never substitute the new input for a lost older result. At presentation take the
complete private validated batch once or close that slot and use its prepared substitute. Count a
`MissedSlot` only when a result was due and no trap was known. A miss leaves the placement enabled.
An expired batch cannot publish samples, note events, controls, feeds or stream requests. Continue CPU
monitoring. Keep storage until consumption and bridge drain both finish. On failure retain
charges through confirmed disposal, including any surviving consumer's share.

If every input was delivered in order, a pure audio effect may retain its continuously advanced signal
state after a lost presentation. For a skipped input or any gap involving note ownership, feedback to
the host or stream cursors, invalidate dependent results and rejoin at a fresh reset boundary. Use the
aligned fallback during recovery. Release the old route's notes before switching and track dry notes
until released or cleared. Otherwise a dry note-on followed by a transformed note-off can stick. Decline
a route that cannot tolerate the delay or prove this recovery. An unresponsive worker can exhaust only
its reserved slots. Report the stall and support cancellation and reaping without charging a CPU trap
for a wall-clock wait. A disk miss remains separate.

Apply `audio.stop` (the longer of 2 device periods and 20 ms of the call's own thread time). Measure worker CPU time
outside the helper for the active call. Preemption can delay presentation without advancing that clock. Require a
trusted per-thread measurement and an independent stop before offering live native audio.
A new Linux deadline period can replenish a reservation. It cannot reset the call's cumulative clock.
Never reset it on a missed presentation or an untrusted progress frame. Withhold live use
without independent call attribution and bounded work outside the DSP interval. If a call reaches the
stop, retire and reap the helper as a trap. `audio.traps` (1 trap bypasses the placement, 3 traps in one session turn
the plugin off) governs bypass and notification. Both late returns and missed slots alone leave the plugin on.

On a transport seek, device rate change, playback stop or revocation, invalidate the transport generation
and flush both host queues.
Recheck generation at device handoff. Reset state that depends on skipped input before rejoining.
Offline [render](engine.md#117-offline-audio-and-cancellation) waits for exact results under the cancellable offline budget, drains the last delayed batch and trims Q once per node as part of graph compensation.
Stop on a failed block. Never publish a live emergency substitute in the final output.

### Ship measurement

For block size B and sample rate R B/R seconds is the planned presentation slot. Measure misses separately from CPU-time stops. One block of transport latency does not guarantee that production reaches the device on time.
At 48 kHz, 64, 128 and 256 frames add 1.333, 2.667 and 5.333 ms per serial node.
Two 128-frame nodes add 256 samples before device and algorithmic delay.
Report the overload meter and disk misses separately. Compare validated arrivals to the scheduled presentations.
Measure dispatch, wake latency, DSP, snapshot, validation, CPU cost and end-to-end loopback separately. Report
bridge and process costs per exclusive helper. Exercise two separately admitted packages. Compare DSP against a
native build that uses the machine's full vector set.
Compare loopback with the same graph bypassed and check the measured shift against reported samples.
Exercise each offered configuration under idle and concurrent render load, then repeat after suspend.
Cover 44.1, 48 and 96 kHz, 64, 128 and 256 frames, multiple placements and serial helpers.
Record device, driver, CPU, OS, policy, build, graph, duration, priorities, queue depths and every miss.
Measure deliberate fault recovery separately. Require bounded bypass, zero callback allocations and no waits.
A direct DSP benchmark cannot qualify IPC. The [engine study](research/engine-perf.md) supplies comparison workloads.
Enable live processing only for configurations that pass. Leave other qualified CPU variants available offline.

## 9. Accounting

### Admission

Use [limits sections 3 and 4](limits.md#4-memory) for each call and process. Check the manifest before
launch and recalculate demand before arming or disarming placements. Show the user the requested sizes and
worker count. A raise above a default needs explicit approval. The `native` grant alone cannot raise a limit.

Reserve the full process commitment under `helper.memory` (512 MiB per helper by default), including code,
allocator, all stacks, scratch and instance state. The author may declare more against `memory.pool` (one quarter of
RAM, at least 1 GiB and at most 16 GiB per app). Charge all helpers, other plugin instances, shared backing, queues,
staging and snapshots to that pool. Retire idle instances before refusing. The user may lower the pool.

Admit `helper.threads` (1 worker by default, author may declare up to half the cores, at most 8 workers) against
the available CPU share. Count all DSP, compute and Job workers together and charge their stacks to memory. Reserve
dispatcher resources separately within the same process limits. The reservation is per helper.

For playback reserve a DSP worker for the one pinned placement. Account for all stacks and the bridge.
The process cannot host another placement or a solver concurrently under D117. A solver in a new generation
may use multiple admitted workers for independent tasks under its single authority. Reserve live capacity
before admitting background work in other helpers. Count reservations across helpers so concurrent documents
cannot each claim the same CPU time.

Prepare any changed worker set off the audio thread. If the current generation cannot enforce the new
allocation, drain at a safe boundary, retire and reap, then prepare a new generation. Never relax a live
sandbox. Until then keep the old reservation charged. If the change cannot be made safely, leave current
playback intact and refuse the new arm. Show the resource, requested and free bytes or worker counts
and a remedy such as disarming another placement or using offline render in the
[trusted host report](limits.md#1-rules).

### Enforcement

Meter memory, CPU work, elapsed time, output size and host calls separately. Enforce each shape's budget
inside the process reservation. Native private allocations may be indistinguishable across calls. Require a
safe external bound or refuse the schedule. Sum CPU use across threads. Where calls overlap and work cannot
be separated, charge the full overlapping process delta to each call. Treat helper counters as untrusted.

Charge physical shared backing once and every private copy separately. Include host-created pages even
when the helper's resident size omits them. Enforce OS limits wherever they also count shared pages.
Charge retained descriptors, kernel objects and outstanding GPU work until external release is certain.
Size the handle and mapping limits from the admitted transport and verified image set. No direct writable
storage or GPU allocation is available to the helper. Use the scoped host store and host device budget.

A hard limit ends the call. Outside live audio apply `call.overruns` (3 consecutive budget overruns
pause the entry). Keep cancelled and retiring work charged until release.
A monitor that notices exhaustion after the fact cannot establish a hard cap. Require a bounded worst case
for handles, threads, disk and kernel objects on each OS before enabling the profile.
The Plugins window shows current use, high-water marks, the limiting resource and affected placements.

## 10. Development and diagnostics

`craft-ext dev` with a native variant uses a disposable profile, an immutable snapshot and the normal consent path.
A changed digest needs fresh authorization and its own helper. Keep independently eligible
old pins on their original bytes. Retire superseded authority only. If the helper limit is
occupied, keep new demand pending or refuse it until confirmed disposal. Never steal a live slot.
Do not point a running helper at mutable build output. Never load a package into the CLI process.

Expose `craft-ext dev --native-wait` only in a developer build. Default off.
Show **“Developer mode · debugger attached to native helper · test data only”** while attached.
Before attachment say “Waiting for native helper debugger”. Show the PID, target, digest and launch generation.
Pause the trusted bootstrap at the confined pre-load barrier for up to `dev.native_wait` (60 s).
Attach GDB on Linux, LLDB on macOS or WinDbg on Windows to the displayed helper process.
Load matching local symbols, set a pending breakpoint on `craft_call`, release the barrier and drive a fixture.
A debugger can inspect and modify helper memory. Use synthetic data and separate development credentials.
If platform policy blocks attachment, report it. Never weaken the distributed editor or production helper.
Use a separate signed development identity where required. Debug runs cannot qualify a release.
The switch grants no files, network, device access, helper path override or exemption from containment.

Keep bounded structured host logs of launch phase, target, digest, policy, call id, elapsed time,
resource peak, termination reason and OS exit status. Allow bounded guest text only in an [isolated synthetic fixture](permissions.md#diagnostics-and-replay).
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
| `plugin-host/src/runtime/helper.rs` · `Helper::new`, `Lease` | Digest lease and checked development snapshot | Move ownership to the engine's process table. Key capacity by package and document. Bind the process to one exact authority for life. |
| `Helper::acquire`, `State::owner` | Single active call per instance | Remove the serial process-wide lease and condition variable. Multiplex prepared compute instances and order the session actor. |
| `Process::exchange`, `answer_host` | HostCall and HostReply through the gate | Remove the four bulk socket copies. Validate shared references and private output before publication. |
| `Timed::attempt`, `Process::ready` | One monotonic deadline | Start at admission, replace cancellation polls with notifications and bound every handshake. |
| `plugin-helper/src/launch.rs` · `Launched` | Dedicated spawning thread and owned kill/reap responsibility | Remove global child state and unbounded receive. Keep responsibility after caller cancellation. |
| `plugin-helper/src/native.rs` · `Guest::load` | Confinement before loading and ABI check | Replace `craft_plugin_init` and old symbols with the shared shim. Replace the macOS parent poll with external exit checks. |
| `plugin-helper/src/abi.rs` · `invoke` | Local trampoline | Replace unbounded returned allocations and pixel-only pointers with checked spans and caller capacity. |
| `plugin-helper/src/wire.rs` · `Kind` | Six message purposes | Replace nine-byte JSON/bulk header with bounded binary framing and buffer references. |
| `sandbox/linux.rs` | Namespaces, Landlock, seccomp and parent-death signal | Require namespaces, isolate the root, use a syscall allowlist and install resource controls. |
| `sandbox/macos.rs`, `sandboxed_command` | Early policy application | Replace fd cleanup plus custom profile with a signed service and external lifecycle proof. |
| `plugin-helper/src/lib.rs`, `Engine::open` | Refusal when unsupported | Add the missing Windows implementation behind LPAC and job qualification. |
| `Lease::drop`, `CRASH_LIMIT` | Count failures and show quarantine | Use the engine failure policy. Count one failure per process exit and apply the live audio rules separately. |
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
- A foreign plugin wrapped as a dependency or hidden in assets → refuse executable loading.
- Valid, expired and wrong-package licences → only the verified entitlement result reaches the helper.
- Request inference from native and Wasm → same host plan and service checks, no device handle.
- A second native placement of one package while the first is pinned → refuse before arm. Check a separate eligible Wasm variant independently.
- Same plugin in two documents → distinct processes, channels, settings leases and staging buffers.
- A panel attempts to reuse a command lease → refuse the operation and verify separate process generations.
- Switch authority context → retirement and confirmed reaping before a new generation can use the slot.
- Solve while a separately bound Wasm panel receives clicks → independent Job, live panel and authorized progress. Refuse a same-package native panel competing for the pinned document slot.
- Interrupt on either side of checkpoint commit → cursor and edits advance together or neither advances.
- Pause at checkpoint → saved unit. Cancel before publication → neither cursor nor edit advances.
  Cancel just after commit → retain the receipt and unit, end the run without Resume. On an uninterrupted run, the next unit uses fresh counters in the same call.
- Reopen after interruption → no work until Resume, then fresh handles and no repeated edits.
- Change solver input before Resume → conflict. Cancel mid-unit → only committed results offered, one undo group.
- Revoke while the spawn reply is blocked → late child reaped and zero registered instances.
- Drop a caller after submitting launch → supervisor retains responsibility through final exit.
- Kill the app during load, execution or an infinite loop → no surviving helper or descendant.
- Crash after writing half a tile → no partial publication and every affected placement marked.
- Hang across host calls or cleanup → kill at the hard deadline and confirm reaping before reuse.
  Mark every affected placement.
- Fail a process with many pending calls → one process failure, with the engine's quarantine policy.
- Crash during an edit or file handoff → no automatic replay and a definite or unknown receipt.
- Arm and disarm across packages → account every stack and keep all leases until confirmed reaping.
- Admit several GiB and several workers → every worker confined, aggregate CPU and memory bounded.
- Request more than the pool can give → precise refusal without displacing live audio.
- Exceed a resource limit → bounded termination, independent app progress and eventual ledger release.

### Transport and audio

- Change an ABI size, alignment, revision or reserved field → rejection before the first author call.
- Pass a full inner frame with the maximum reference array for each tag. Reject an extra byte,
  a short hint, a ninth HostCall reference or any Reply reference before exposing data.
- Fragment a frame at every byte boundary → exactly one valid decode or a bounded truncation error.
- Overflow a length, stride, plane offset or count → rejection before indexing or allocating the claimed extent.
- Replay a generation, epoch, sequence or terminal Reply → no duplicate action or publication to another slot.
- Forge HostCall during processor run → no adapter invocation.
- Retain a writer after Complete → immutable publication fails or a validated private snapshot stays unchanged.
- Leave stale bytes in row padding → no old bytes visible to a later principal.
- Stop draining control traffic → bounded queue and independent deadline retirement.
- Render four bands and a reference frame → identical covered pixels and copy counters matching section 5.
- Send an impulse through two serial nodes in separate admitted helpers → exactly two blocks plus declared algorithmic delays.
- Wrap the audio ring repeatedly → ordered presentation with fixed storage and no callback allocation.
- Return invalid counts, NaN, infinity or stale events → aligned bypass or silence for that quantum.
- Finish after `audio.deadline` with the presentation slot still open → keep the result, mark overload, keep playing.
- Delay one block past presentation → one aligned substitute and one missed slot, with no device wait or bypass.
- Delay a worker by preempting it → no CPU-time stop. Run past `audio.stop` on the worker → retire as a trap.
- Revoke between private queue and first shared write → no input in the ring. Revoke after the
  first write → count one exposed block, no next input and no retired device output.
- Seek or revoke with queued audio → no old generation reaches the next device handoff.
- Trap during `process` → the engine's trap fallback, bypass and notification apply.
- Delay sample loading → report pending with the fade headroom, count a disk miss and leave the placement enabled.
- Preload, seek at a new offset and play at a non-unit rate → read-ahead and bounded copies from the correct frames.
- Try to access a pool page from the helper → only its copied input is reachable. Check residency before live arm.
- Forge a slot or page index → no file read. Revoke during a read → no page delivered to the next generation.
- Render offline slower than the device period with delayed sample loading → complete aligned output without a fade.

### Linux

- Disable user namespaces, a required Landlock right or a cgroup controller → fail before load.
- Inspect root and descriptor table at first guest instruction → only the approved tree and channel set.
- Attempt process creation, policy change or unauthorized socket use from each worker → no external effect.
- Retain a writable memfd mapping or attempt a resize → freeze refused or size preserved without host fault.
- Exit the spawning thread before arming → no load even if its process survives. Exit during DSP → observe exact child exit, reap and verify the empty cgroup.
- Refuse `SCHED_DEADLINE` admission → offline only. On success only admitted DSP threads get reserved CPU time.

### Windows

- Omit LPAC opt-out, change SID or conflict with an outer job → suspended child never resumes.
- Plant an inheritable sentinel handle outside the allowlist → child cannot use it.
- Try a writable DLL search location, loopback exemption or shared registry write → no unapproved effect.
- Request write access through the input section or extend a mapping → no change to protected host bytes.
- Test explicit termination with a missing notification. Separately lose the last job handle under load → an observer holding no duplicate job handle confirms child exit and clean reuse.
- Refuse MMCSS registration inside LPAC → offline only. On success the job still bounds CPU use and the token
  stays restricted.

### macOS

- Use a mismatched XPC peer or stale service process → no bootstrap data delivered.
- Launch two documents and reconnect after a crash → no shared live process or recovered prior generation.
- Leave a marker in the service container or keychain → next generation cannot retrieve it.
- Load a quarantined third-party dylib under the distributed signature → approved closure loads or offer stays off.
- Invalidate a connection during a hang and kill the app → independent observer confirms service exit.
- Modify a shared input through a second mapping → host original unchanged and no trusted mutable alias.
- Refuse thread policy or workgroup join → offline only if containment qualifies. On success the workgroup right
  permits a join but gives no device access or interval control.

## Open

- Which signed macOS distribution can enforce forced service exit and disposable storage for each process slot?
- Which Windows configurations can bound thread, handle and profile storage growth under LPAC and job limits?
- Which CPU and device profiles can prove bounded real-time scheduling, resident memory, independent CPU-time
  stops and delivery by the next presentation boundary?
