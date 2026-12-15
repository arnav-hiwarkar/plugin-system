# D13b · Runtime placement, permissions and lifecycle

> **Integrator note (Fable, 15 December 2026).** Task C1, Opus 5.5 High. Recorded as delivered. Fable verified at
> source: FilmCraft `Session::execute` (`crates/engine/src/lib.rs:1098`) has no gate hook; EffectCraft
> `Session::without_gate` (`crates/engine/src/session/dispatch.rs:85`) is public; PhotoCraft
> `authorize_render_command` (`crates/engine-core/src/jobs.rs:74`) returns OK when no gate is installed. Fable also
> confirmed the chapter's correction to every earlier brief: the old-kit checkout at `7c9c70be34e1` is a 40-file clean
> snapshot without the known defects, which live at the legacy commit `68bd8c3e27f5`. Fable did not re-read the public
> runtime sources. The memory model is being recomputed by the independent performance checker (PQ1). Nothing was
> built, signed or measured.

15 December 2026 · task C1 · draft, not reviewed. Inputs: plugins-home `919f5175d62d` (RULES, design
README, BRIEF, PARALLEL, D01, D03-merge, D04, D13a; system spine, sdk, limits, decisions, permissions,
engine, native; work W09, M2, BM1). App pins read-only: EffectCraft (EC) `212e73e0a0af`, FilmCraft (FC)
`9a5b06ca4b9f`, PhotoCraft (PC) `f488dbacd4bb`. Old kit: see §0. Public sources read 15 December 2026
(list in §12). Nothing was built, run, signed or measured for this chapter.

Labels: **obs** observation at a pin or URL · **meas** someone's measurement, cited · **inf** inference ·
**prop** proposal · **unver** a runtime fact with no public citation yet.

## 0. Answer in one page

**The contract.** Guest code runs in one small signed **runner** process per package per editor. The
runner is untrusted: it holds no file, document, device or network authority, and it enforces nothing.
Every permission check happens in the editor process, in the kit's `Gate::check` (permissions.md §4),
before the adapter touches native code, and again at publish. The runner receives only bytes the editor
lent it for one call and returns bytes the editor snapshots, checks and publishes once (D04 §1). A kill of
the runner is a certain stop of guest execution; it is never treated as a revocation of host work already
accepted (A3). Pixel planes travel in editor-owned shared regions; control in ≤ 256 KiB frames; one Call
per frame per worker carrying a tile list. Imports: exactly `craft.host_call`; no WASI; core module, not
the component model. Six permission families stay, seven are reserved and refuse binding.

**Why a runner and not the editors.** obs: all three editors' hardened-runtime entitlement files are empty
of code-generation exceptions and say "needs no JIT" (EC `packaging/macos/entitlements.plist:3-5`; FC same
file `:3-11`, microphone only). obs: Wasmtime upstream does not map code with `MAP_JIT`; with only
`com.apple.security.cs.allow-jit` a hardened Wasmtime binary dies, and a shipping embedder reports needing
`allow-unsigned-executable-memory` (issue 11989, comments of 6 Nov 2025, 5 Dec 2025, 20 Aug 2026; [W10]).
Apple describes that second entitlement as exposing the app "to common vulnerabilities in memory-unsafe
code languages" [A2]. Putting it on a sandboxed runner instead of three editors confines it.

**Old kit evidence.** obs: the named kit pin `7c9c70be34e1` is a 40-file clean snapshot (ext-core and
ext-store only); none of the known defects exist there. They live at the legacy ref `68bd8c3e27f5`
(`origin`, also `backup/plugin-system-legacy-plugins-20261215`): `crates/plugin-adapter/src/access.rs:36`
maps `files.read` to `Class::WriteFiles`; `access.rs:102` ignores `_params`; `crates/plugin-host/src/
lifecycle.rs:844` `load_for_session` starts with `StartSource::Development` and no consent;
`crates/plugin-host/src/files.rs:7` `file_ref` calls `std::fs::read(path)` on any path. Each has a negative
case below that must fail.

## 1. Process model

### 1.1 Granularity: one runner per package installation per editor process (prop)

| Option | Kill scope | Processes (typical) | Escape exposes | Verdict |
|---|---|---|---|---|
| Per editor | all plugin work | 1 | every package's lent inputs | Rejected: one bad package stops all |
| **Per package** | that package | active packages, ~1–6 | that package's lent inputs | **Chosen** |
| Per package per doc | package in one doc | packages × docs | one doc's inputs | Kept for `native` (`helper.count`) |
| Per worker | one worker | workers × packages | one worker's tiles | Rejected: compile and memory × W |

Why per package (inf): disable, remove, quarantine and "the package misbehaves" are package-level events,
so the kill scope matches the user's unit. Authority contexts inside the runner stay separate Wasmtime
instances under D117; no guest heap is shared. A Wasmtime sandbox escape inside the runner reaches only
data lent to that package's calls, across that editor's open documents. The in-process option (a) gives
the same escape the whole editor, so (b) is strictly narrower. Residual: two documents' inputs for the same
package share one process (R13).

Inside one runner: one Wasmtime `Engine`, one compiled `Module` per digest, a worker thread per admitted
slot (`limits.md §4` pool rules), one `Store` per call for compute, one persistent `Store` per session
binding (spine §4 contexts). The runner is a 64-bit process.

### 1.2 Start, warm, reuse, reset

1. **Never at install or launch.** Install runs no code (spine §3). The runner starts on the first dispatch
   that needs guest code for an Active entry, or on document open with Active placements (prewarm, prop).
2. **Handshake.** Editor launches; peer code-signing requirement checked both ways (native.md §7 macOS
   step 3); runner reports `{build_id, wasmtime_version, cpu_features}`; editor refuses a build-id
   mismatch (the two ship in one bundle; an in-place app update while running is the case it catches).
3. **Compile.** Runner compiles the verified module bytes the editor sends (never a path). Compiled-cache
   reuse per D116, keyed per package digest, written only by that package's runner, authenticated by the
   editor's key (prop). inf: a poisoned cache can only affect the same package's later runners.
4. **Reset between calls.** Compute: a fresh instance per Call (no residual state; spine §4 compute row).
   W09 M2 meas on Linux x86: on-demand instance 21.6 µs, pooled 11.1 µs (first call, 4 MiB module). With one
   Call per frame per worker, that is per frame, not per tile, so on-demand allocation is affordable (inf).
   Session: the instance lives for its exact binding; any authority change retires it (D117).
5. **Idle.** Retire a runner with no Active placement for `runner.idle` (prop: 120 s); retire idle runners
   first under memory pressure (`limits.md §4` "retire idle instances before refusal").

### 1.3 Crash, cancel, revoke: what happens, no "host decides"

**Crash** (abnormal exit, broken channel, malformed frame):
1. Editor supervisor observes exit through the owned process reference (`EVFILT_PROC`/`NOTE_EXIT`, native.md
   §7 step 6); advances the runner generation; every in-flight call ends `Failed(WorkerStopped)`.
2. Results not yet published are discarded; region charges are held until exit is witnessed (native §4).
3. Each affected **placement** (not plug-in id) enters `failed` with reason (D04 §1, F1-O3 fix). Viewer keeps
   the last published picture with a stale mark; export preflight stops and names the placement.
4. One automatic retry for an idempotent preview after confirmed reap (`helper.retry`); never for a Job or
   export. Second failed runner per digest per app session quarantines the package (`helper.failures`).
5. Artist sees on the placement: "Stopped · the plug-in's worker quit · Retry · View log". The Plugins window
   shows "1 of 2 failures before this plug-in is paused".

**Cancel** (user, superseded frame, scrub):
1. Editor marks the call `retiring` at once and stops admitting its host calls; it does not wait.
2. Sends `Cancel{call}`. Runner sets the call's flag; `epoch_deadline_callback` [W7] runs at every tick
   (`epoch.tick` 1 ms) and traps when the flag is set. Expected stop ≤ 1 tick plus unwind (unver on Mac).
3. If the guest is blocked in `craft.host_call`, the editor answers that pending host call `Cancelled`
   (epoch checks run only in guest code, inf from [W4]/[W8]); the SDK unwinds.
4. No reply after `call.cancel_grace` (500 ms): kill and reap the runner; other packages unaffected; other
   calls of this package fail and follow the crash path with reason `Stopped(Cancel)`, not counted as failure.
5. Editor host work for the call: staging stops at the next tile; GPU passes not yet submitted are not
   submitted; submitted GPU work runs to its fence, stays charged until then and its output is discarded at
   publish (A3: a kill cannot recall an accepted submission).

**Revoke** (grant withdrawn, entry or package disabled, package removed):
1. Coordinator advances the grant generation and writes it durably (permissions §8 step 1). From that
   instant `Gate::check` refuses the principal; every proof carrying the old generation fails at publish.
2. Calls of affected entries get `Cancel` as above. Unrelated entries of the same package keep running.
3. Disable or remove of the whole package: cancel all, then retire the runner after grace (kill if needed).
4. Host work already past its commit point (a published edit, a written file handed to the broker) stays
   committed, keeps its receipt and stays undoable; it is shown as completed before revoke, never hidden.
5. Bytes already delivered to the guest cannot be retracted (D117). Revocation ends future access only.

### 1.4 Windows and Linux (prop, follows native.md §§5, 7)

- macOS: signed embedded XPC service, App Sandbox, no file or network entitlements, plus the one JIT
  exception. Bulk regions: XPC shared memory. Kill: the owned process reference.
- Linux: `posix_spawn` child, namespaces, seccomp, Landlock, parent-death signal. Regions: sealed `memfd`.
  Kill: pidfd.
- Windows: job object with kill-on-close and a memory limit, LPAC AppContainer. Regions: unnamed
  page-file-backed sections. Kill: job terminate.

Linux and Windows need no entitlement, but use the same runner for one behaviour everywhere (kill is cancel,
editor memory is not guest memory). Two cautions (unver): Linux `RLIMIT_AS` conflicts with Wasmtime's 4 GiB
plus guard reservation per memory ([W4] `memory_reservation`), so use cgroup `memory.max` where delegated;
Windows' dynamic-code mitigation must stay off in the runner because compiled code must become executable.

## 2. Transport

### 2.1 Can a shared mapping back a Wasm linear memory?

- obs [W1][W4]: `Config::with_host_memory(Arc<dyn MemoryCreator>)` supplies host-made linear memories, but
  "for the on-demand instance allocation strategy" only, so no pooling with it.
- obs [W2]: `LinearMemory` safety requires the first `byte_size` bytes to be "allocated, initialized,
  readable, and writeable" and that "nothing other than Wasmtime may read, write, unmap, or otherwise
  modify this region while the memory is in use by Wasmtime"; with guards, a page-aligned base and
  inaccessible bytes up to reservation plus guard.
- obs [W3]: `MemoryRequest` gives `reserved_size_in_bytes` and `guard_size_in_bytes`; code elides bounds
  checks on that guard.
- obs [W4]: on macOS, copy-on-write image init is used only for modules loaded by `Module::deserialize_file`.
- inf: a custom `LinearMemory` can reserve 4 GiB plus guard and map editor regions at fixed offsets inside
  it. Read-only input pages would break the "writeable" invariant, so input must be mapped **private
  copy-on-write** (guest writes stay local), and output **shared writable**. Whether a private CoW map of
  an XPC shared region works on macOS, and what Wasmtime does on a fault in such a page, is unver.
- inf: the editor's own writes are confined to before the Call and its reads to after the reply, which
  meets the "nothing other than Wasmtime" rule for a trusted editor. A compromised runner can still write
  the output after replying, so the editor snapshots output (native.md §5 "snapshot all output" on macOS).

### 2.2 Copies per 4K RGBA32F frame, one input, one output (P = 132,710,400 bytes)

| Route | Input copies | Output copies | Bytes | Status |
|---|---:|---:|---:|---|
| In-process, staged (D04 option a) | 1 | 1 | 2P | W09 M3 meas: copies = 24% of kernel |
| Runner T1: region → copy into memory → copy to region → snapshot | 1 | 2 | 3P | prop, default |
| Runner T2: CoW window in, shared window out, fused snapshot+check | 0 | 1 | 1P | prop, D13b V3 |

The editor's snapshot is fused with D04's **check** state (finiteness, extent, coverage) and the write
into the consumer's destination, so it is one pass, not an extra one (prop). Rust slices are never formed
over memory the runner can still write (native.md §5).

### 2.3 Framing, batching, back-pressure

- Control: length-prefixed frames on a private socket pair bootstrapped through XPC (macOS); frame ≤
  `wire.frame` 256 KiB; header `{build, generation, call, kind}`; regions named `(region, epoch, offset,
  len, layout)` and checked by the runner against its prepared table; the editor checks every reply.
- Batching: one `Call` per frame (or per Job segment) per worker with a tile list; reply carries per-tile
  status. Host calls from session entries batch under `wire.batch` (64).
- Back-pressure lives in the editor's **reserve** state (D04): at most one running and one queued Call per
  runner worker; `Busy` beyond; `session.mailbox` 256 messages or 4 MiB. Memory admission precedes send.

### 2.4 Cancellation in each stage

| Stage | Owner | Cancel effect | Charge released |
|---|---|---|---|
| Plan (guest) | runner | epoch trap | at reply or reap |
| Probe / host service | editor | result withheld; pending host call answered `Cancelled` | at service end |
| Staging into regions | editor | stops at next tile | at region retire |
| Run (guest kernel) | runner | epoch trap ≤ 1 tick (unver) | at reply or reap |
| GPU submission | editor | unsubmitted passes dropped; submitted run to fence | at fence |
| Publish | editor | generation check refuses | immediately |

## 3. Limits

| Limit | Mechanism | Side |
|---|---|---|
| Linear memory per instance | `ResourceLimiter::memory_growing` [W5]; module max ≤ `memory.declared` | runner |
| Tables | `table_growing` [W5]; `module.tables` checked at install | runner, editor |
| Instances, memories, tables per store | `instances()`, `memories()`, `tables()` = 1, 1, 4 [W5] | runner |
| Guest stack | `Config::max_wasm_stack` = `module.stack` 256 KiB [W4] | runner |
| CPU per call | epoch deadline, 1 ms tick, per-call deadline from limits §3 [W7][W8] | runner |
| Wall clock per call | editor watchdog: deadline + `call.cancel_grace`, then kill | editor |
| Cumulative | `call.traps`; per-placement per-frame budget; per-package pool share | editor |
| Plan and probe | charged to the requesting call's budget (A3) | editor |
| Process memory | admission against `memory.pool`; cgroup/job on Linux/Windows | editor |

**Epoch, not fuel**, for every desktop call (D115). obs [W8]: epochs "measured at around a 10% slowdown",
fuel costs more. meas W09 M1 (x86 Linux): epoch over no-checks is 1.03× (LUT) to 1.52× (box) and the
epoch kernel is 1.21× native for glow, 1.62× for box. Fuel stays for capture replay only (W09 M1 hypothesis).
[W4] warns fuel at instantiation differs by platform with CoW on; replay disables CoW.

**What the limiter does not cover** (obs [W5]: "does not limit 100% of memory … only limits resources
allocated by a WebAssembly instance itself"), so the editor must count each of these:
1. Wasmtime's own structures, compiled code and the per-runner `Engine` (one per package).
2. Virtual reservations: 4 GiB plus guard per 32-bit memory [W4]; not RSS, but limits `RLIMIT_AS` (§1.4).
3. Editor-side regions, staging, output snapshots and destinations (§9).
4. GPU memory, readback staging and in-flight submissions until their fences.
5. Decoder frames and temporal windows held for the call.
6. Shared-region pages counted in both processes' footprints (unver for macOS accounting).
7. The old runner's charges during kill-and-restart, held until reap (native §4).
macOS has no public hard per-process memory cap that the design relies on (native.md §7: App Sandbox "no
demonstrated hard cap"); admission accounting plus the limiter is the bound (R3).

## 4. Permission model

### 4.1 One rule for every family

The **single enforcement point** is `craft_plugin_host::Gate::check<O>` in the editor process (prop name
from permissions §4), which returns a sealed `Authorized<O>`. Each adapter's typed port is the only code
that turns `Authorized<O>` into a native call; the runner never sees a scope, a path or a native handle,
only opaque nonces whose rows live in the editor (permissions §5). Processors have no host calls: their
inputs are resolved at **capture** into the ticket (D04), so "own inputs" is enforced by what the editor
lends, not by a check the guest could bypass.

Recorded grant (local install): key `(package digest, entry, app, profile)` plus installation id, scope,
lifetime, decision generation (permissions §1, §4). Stored in the editor profile; no store, no signature
authority. Consent: one sheet at **Enable**, per entry, plain words; picker answers are grants of their own.

### 4.2 Keep or cut the 13 families (plus none)

| Family | Decision | Reason |
|---|---|---|
| none (own inputs, own UI, own settings) | Keep | The default; most effects need nothing else |
| `document.read` | Keep | Panels, commands, Jobs |
| `document.propose` | Keep | Least-privilege path for checkers and assistants |
| `document.edit` | Keep | Commands, keyframe assistants, batch actions |
| `media.read` | Keep | Trackers and analysis over non-input items |
| `files` | Keep | Import/export, LUT and preset files, batch output |
| `clipboard` | Keep, split read/write | Read needs a gesture each time |
| `network` | Reserved, binding refused | Rule 16, D67 |
| `local-service` | Reserved, binding refused | D67 |
| `devices` | Reserved, binding refused | D69; FC's microphone stays host-only |
| `transfer` | Reserved, binding refused (prop) | No consumer in EC/FC/PC; cross-app later |
| `background` | Reserved, binding refused (prop) | No UI-less consumer in the three editors yet |
| `ui.replace` | Reserved, binding refused (prop) | No replaceable-panel consumer yet |
| `native` | Reserved, binding refused (prop) | Helper unqualified on macOS (native §7) |

Superseded clause (prop): spine §8 rows `transfer`, `background`, `ui.replace`, `native` become reserved for
API 4's first supported subset. Cost: Hook-shape and cross-app workflows wait. Downstream: kinds.md Hook,
native.md. Distinguishing test: a manifest declaring any reserved family fails binding with "not offered
here" in all three editors (same refusal path as `network`, D67).

### 4.3 Kept families: object, enforcement, consent, revocation, negative case

Native landing points are where each adapter's port must enter the editor; adapters are not yet written.

**none · own inputs.** Object: the bound input layer/clip/surface, its halo and declared temporal reads.
Check: ticket capture resolves every input before dispatch; plan validation refuses an undeclared read.
- EC landing: replaces `RenderHost::layer_input`, `crates/effects/src/plugin.rs:665`. obs: today it reads
  any layer named by a Layer parameter at any time, with effects unless the source selector says otherwise.
- FC landing: unary slot in `item_layer_ex`, `crates/render/src/lib.rs:598` (D01 S1 proposal).
- PC landing: `plugin_cmds.rs:164` `apply_to_surface`; the render recheck at `jobs.rs:74`.
- Negative N-none: a plan that reads a layer not bound by one of its Layer parameters → `Denied` at plan
  validation; the guest receives no pixels from it. Revocation: n/a (no grant); disable retires the entry.

**document.read.** Object: one open document, a projection (selection or whole document, listed fields).
Check: `Gate::check<ProjectionRead>` → `DocumentPort::read`. Consent at Enable. Revocation: generation bump;
pending projections withheld; delivered pages cannot be retracted.
- EC: adapter reads behind `Session` without calling commands; FC and PC likewise (prop, not traced).
- Negative N-read: an entry granted selection scope requests a node outside the selection by a guessed
  nonce → `StaleHandle`, identical to a stale handle (permissions §4 denial table).

**document.propose.** Object: findings and fixes against one source revision. Check:
`Gate::check<Propose>`; the app applies only what the user accepts. Revocation drops unaccepted proposals.
- Negative N-propose: a proposal whose anchor revision is older than the document → discarded at accept.

**document.edit.** Object: one document, an edit scope (node kinds, fields, creation subtree). Check:
`Gate::check<StageEdit>` per step, `Gate::check<CommitDraft>` at publish; one native undo step.
- EC landing: `Session::execute` with the installed `command_gate`, `crates/engine/src/session/
  dispatch.rs:10-14`. obs: `Session::without_gate` (`dispatch.rs:85`) removes the gate and is `pub`; the
  adapter crate must not be able to reach it (R8).
- FC landing: `Session::execute`, `crates/engine/src/lib.rs:1098`, then `edit_sequence` (`lib.rs:1493`).
  obs: no gate or admit hook exists in that function or in `commands.rs` (grep at pin); one must be added (R6).
- PC landing: `Session::execute` admit hooks, `crates/engine-core/src/session/execute.rs:118`.
- Negative N-edit (old `_params` defect): an entry with an edit scope of "keyframes on its own placement"
  sends `anim.applyPreset` whose params name another layer → resolver computes effects from the typed
  params, finds an out-of-scope write → whole batch `Denied` before any staging.

**media.read.** Object: named project items (footage, clips) other than the entry's inputs, read through
`RasterSource` with revision. Check: `Gate::check<MediaRead>`; reads are leased ranges. Consent at Enable.
- Landings (prop, not traced): EC item render path; FC `render_item` source scope (D01); PC smart-object
  source. Negative N-media: a valid `media.read` grant for clip A, request for clip B → `StaleHandle`.

**files.** Object: a picked file (by range), a picked folder, or a reviewed destination. Check: broker
`open_admitted` in the editor (§4.4) plus `Gate::check<FileRead>`; reads and writes are distinct operations
(fixes `access.rs:36`). Consent: the picker is the grant; a saved location is a separate decision.
- Landings: the editor UI's open panel (trusted), never an app command taking a path.
- Negative N-files-1: an entry holding only a write destination calls `files.read` on it → `Denied`.
- Negative N-files-2: the File-parameter case, §4.4.

**clipboard.** Object: the system pasteboard. Write: an `ActionToken` from a user gesture in the entry's UI.
Read: a fresh gesture each time (prop). Revocation: tokens die with their call.
- EC landing: `crates/ui-egui/src/app/clipboard.rs:7` `copy_image`. FC: `crates/ui-egui/src/framework.rs:77`
  `clipboard` field. PC: not traced (R14).
- Negative N-clip: a Job (no gesture) calls clipboard read → `NeedsUser`, no bytes.

### 4.4 The File parameter, end to end

Old hole (obs, legacy kit): a File parameter saved a path; `file_ref` read it with `std::fs::read(path)`
(`files.rs:7`) and raster reads of declared files were free in the gate. A guest holding only
`document.edit` could set the parameter to any path, so the host read it, hashed it, and blocked forever
opening a FIFO or read without bound from a character device.

New path (prop):
1. **Type.** The wire value of a File parameter is `AssetRef { digest, media_type, byte_len }`. The schema
   has no path field; a guest-sent value with `path` fails schema decode before the gate.
2. **Creation.** Only the trusted picker creates one. The editor's broker opens the picked object with
   `O_RDONLY | O_NONBLOCK | O_CLOEXEC`, then `fstat` **on the descriptor**: refuse unless `S_ISREG`; refuse
   size above `file.snapshot` (512 MiB); read through the descriptor, hash, store as a managed asset of the
   document, then return the `AssetRef`. `O_NONBLOCK` makes a FIFO open return at once; the descriptor
   check closes the stat-then-open race. A symlink is followed only because the user picked it; the type
   check applies to the opened target.
3. **Edit.** When a guest stages a parameter value, `Gate::check<StageEdit>` (step 3, in scope) accepts a
   File value only if its digest is already bound to the same placement or came from a picker answer in this
   invocation. Anything else is `Denied`, whatever the entry's `document.edit` scope.
4. **Render.** Capture resolves the `AssetRef` by digest to immutable bytes in the asset store and lends
   them as an input buffer. No render, export or runner path opens a file.

Negative cases (each must fail closed):
- N-F1 `{"path": "/etc/hosts"}` as a File value → schema refusal; nothing opened.
- N-F2 fabricated digest → `Denied`; the asset table is not probed observably.
- N-F3 the user picks a FIFO → "Not a regular file"; the open returns; no thread blocks.
- N-F4 the user picks a character device → same refusal.
- N-F5 a regular file over 512 MiB → refusal with the size.
- N-F6 the file changes after picking → render uses captured bytes; relink shows `Changed`.
- N-F7 an old document with a legacy `plugin.run` path record (PC) → read as inert data; Relink required.

## 5. Lifecycle of a package

```text
pick file → read bounded → verify → Installed (off) → bind per editor → Eligible | Not hosted here (why)
Eligible → Enable + consent → Active → (runner on demand) → Suspended (why) | Off → Removed
```

**Install** (editor, no code runs): bounded ZIP parse (`package.*` limits), canonical member paths,
content-index SHA-256 = digest, manifest schema, module validation against `craft-wasm-1` and `module.*`
limits, import list exactly `craft.host_call` or empty, shader validation. Stored by digest, immutable.

**Inspect:** entries, kinds, per-editor availability with reasons, requested families in plain words,
signature state ("Unsigned" / "Signed by an unrecognized key" / "Signed by a key you trust", permissions
§10). Author names are shown as claims, not identity.

**Consent:** per entry at Enable, per editor, per profile. Required families are all-or-nothing for that
entry; optional ones can be declined.

**Load and instantiate:** runner on demand (§1.2). Instances per call or per binding.

**Upgrade:** a new digest from the same source slot or same signer carries only the intersection of the old
approved scope and the new request (permissions §10). Broader requests, new entries or lost continuity need
review. Pending work and placement pins never move to the new digest; placements rebind only by an explicit
undoable action.

**Disable / remove:** revoke path (§1.3). Remove keeps documents readable: placements show `missing` and
exports stop or use saved pixels (D04 §2).

**Verified with no store or signature authority:** digest integrity, structure, limits, profile, imports,
manifest-declared families, binding against this editor's offer; optional Ed25519 author signature.

**Developer build may skip:** packing (load from a build directory), the signature, the compiled cache, the
idle timeout, prewarm. **May never skip:** consent and the gate (the `load_for_session` defect), the
runner and its sandbox, epoch deadlines, the limiter, import and profile validation, publish rechecks,
snapshot-and-check of output. A dev load uses the same inspect, bind and activate path with a private test
profile; a source watcher may only stage new bytes, which then go through inspect again.
- Negative N-dev: a dev-loaded package declaring `document.edit` gets no edit until the user enables and
  consents in the dev profile; its first edit attempt returns the same refusal as a release build.

## 6. WASI and imports

- **Imports that exist:** `craft.host_call` only (spine ABI). A module importing anything else fails
  install and also fails instantiation, because the runner's `Linker` defines nothing else.
- **No WASI**, no clock, no randomness, no environment. Time and seeds arrive in the call message.
- **Core module plus the generated wire, not the component model** (keep spine ABI). Reasons (inf): the
  canonical ABI lowers lists by copying into guest memory, which defeats region lending for pixel planes;
  common component toolchains pull WASI imports through the standard library by default, which this
  contract forbids; and the kit already owns a versioned wire. Cost on day one: none for a Rust author (the
  SDK macro hides the ABI); a non-Rust author must implement the documented wire codec, mitigated by
  publishing the schema generated from `craft-plugin-wire`. Revisit if a second first-party language ships.

## 7. D13b experiment, two days, one engineer

Stand-in harness, not the real editors: a signed "editor" app with hardened runtime and **no** exception,
and a signed embedded runner service with App Sandbox and one JIT exception. Same Mac, same build profile.

**Day 1 · build.** Harness renders a 3840×2160 plane into a destination; runner runs Wasmtime with epochs.
Kernels: SIMD glow (compute-bound), 3×3 box (memory-bound), identity copy (transport only). Tiles 256 px,
halo 8, workers W = 4 and 8. Variants:

| Id | Where guest runs | Transport | Entitlement needed |
|---|---|---|---|
| V0 | native Rust in harness | none | none |
| V1 | Wasmtime in harness | staged copy | JIT exception on the harness (measurement only) |
| V2 | runner | T1 (§2.2) | exception on runner only |
| V3 | runner | T2 CoW in, shared out | exception on runner only |
| V4 | Pulley in harness | staged copy | none |

**Day 2 · measure.** Per variant, 30 warm frames after 5 discarded, 5 rounds interleaved: per-frame
end-to-end p50/p95/p99 from ticket to checked destination; first frame including runner launch and compile;
cancel latency (send to reply) and kill-to-ready; peak physical footprint of both processes; bytes copied.

Negative controls (must fail, record exact error):
- NC1 harness without exception running in-process Wasmtime → process killed.
- NC2 runner with `allow-jit` only and stock Wasmtime → killed (reproduces [W10]).
- NC3 runner with `allow-unsigned-executable-memory` → runs (confirms [W10] 20 Aug 2026 report).
- NC4 runner writes its output window after replying → harness's snapshot result unaffected.
- NC5 guest infinite loop → trap within budget; runner survives.

**Decision rule (prop, merges D04 §4):** accept (b) when V2 or V3 warm p95 ≤ 1.05 × V1 p95 for glow and
box at W = 4, cancel p99 ≤ 5 ms, first frame ≤ 300 ms. **Flips the recommendation:** both V2 and V3 above
1.15 × V1 for glow, or NC3 failing on the current OS. Between 1.05 and 1.15: accept (b) for export and
offline, and require V3 work before claiming interactive custom kernels.

**Stretch (half a day if time):** NC6, a `Config::with_custom_code_memory` [W4] publisher that remaps the
text region with `MAP_JIT` so the runner needs only `allow-jit`. Apple says one `MAP_JIT` region per
process [A3]; the maintainer observed two working [W10]. The test decides which entitlement ships.

**Fallback if the runner misses:** (1) graph and shader routes are host code and unaffected; steer
interactive authors there; (2) custom CPU kernels qualify for export and offline only, through the runner;
(3) option (a), the exception in each editor, stays an owner decision under the space signing-audit rule;
(4) Pulley in-process only for correctness previews, with its ~10× cost shown [W9]. Never silently mix.

## 8. Version boundary

- **Guest ↔ host ABI.** The `craft_abi` export gives major.minor; the manifest names profile `craft-wasm-N`.
  Old on new: the host keeps encoders for every minor of each supported major and refuses another major at
  bind, with the reason shown.
- **Kind ↔ slot.** `kind@N` with required and optional extensions (spine §3). Old on new: the old entry
  binds and never sees operations it did not declare.
- **Wire messages.** Only additive optional fields within a major. The guest ignores unknown host fields;
  the host treats unknown guest fields as a protocol fault. Old on new: an old guest never receives a field
  it must understand.
- **Editor ↔ runner.** Exact build id at handshake; a mismatch refuses. Both ship in one bundle.
- **Compiled code.** Wasmtime version and CPU features are in the cache key (D116); recompiled after update.
- **Saved placements.** Package digest and entry pin (M1). A missing digest shows `missing`; an algorithm is
  never substituted.

## 9. Review of D04 §3 memory arithmetic with the runner holding guest planes

D04 counts, for a five-frame 32F window, 6 host planes plus one linear memory with 5 inputs and 1 output:
12P = 1,518.75 MiB (P = 126.5625 MiB). It omits, when the runner holds the guest planes:
1. **Regions.** With T1, inputs are copied into shared regions unless the producer writes there directly:
   +6P. Editor planes 6P + regions 6P + linear memory 6P = 18P = **2,278.1 MiB**.
2. **Best case.** With T2 and producers writing into regions: regions 5P (they are the inputs) + output
   window P + destination P = 7P = **885.9 MiB**, below D04's in-process figure (which also copies).
3. **Workers.** Export runs several frames at once: the whole-frame row is per worker. W = 4 under T1 is
   4 × 12P of runner-side and region memory; D04 gives one linear memory.
4. **Output snapshot.** Fused into the destination in this design; if a consumer cannot take the fused
   write, add P.
5. **CoW duplication.** Any guest write to a CoW input page makes a private copy: up to +5P per worker.
6. **Charges held through reap.** On kill-and-restart, old regions stay charged until exit is witnessed
   (native §4), so a restart peaks at old + new.
7. **Virtual reservation.** 4 GiB plus guard per memory per worker [W4]; harmless for RSS, fatal under a
   tight `RLIMIT_AS`.
8. **Readback.** EC's GPU walk declines whole stacks to CPU when any step needs it (D01, `require_resident`);
   each declined plane needs a readback buffer, P at 32F.
9. **Shared-page accounting** in both processes' footprints may double-count against a system memory
   pressure signal (unver).
10. **Compiled code and Engine** per package runner, not per editor.
Conclusion: D04's tile row (6.64 MiB per worker) survives; its whole-frame row must be quoted per worker and
per transport, and its refusal-by-default for whole-frame 32F stands more firmly under T1.

## 10. Partial and blocked items

Format: claim · first failing step · cause class · remedy · phase · deciding test · remaining loss.

- **R1** Runner needs only `allow-jit` · Wasmtime maps code without `MAP_JIT` [W10] · external dependency ·
  ship `allow-unsigned-executable-memory` on the runner only; try a custom code-memory publisher ·
  Foundation · NC2, NC3, NC6 · a broader exception, confined to the sandboxed runner.
- **R2** Zero-copy input into linear memory · no pooling with a custom memory creator [W4]; CoW of a shared
  region on macOS unknown · SDK operation and missing information · custom `LinearMemory` with windows ·
  First preview · V3 · one extra copy per input under T1.
- **R3** Hard memory cap per runner on macOS · no public per-process cap relied on · hardware/OS ·
  admission accounting plus limiter · Foundation · an over-reserving fixture is refused before it runs ·
  a runtime bug can still overcommit.
- **R4** Near-native custom kernels · epochs cost 3–52% over unchecked code on x86 (W09 M1) · hardware and
  runtime · graph and shader routes for interactive work · Advanced media · D13b V2/V3 against V0 ·
  custom kernels may stay above 1.2× native.
- **R5** Revoke retracts what the guest saw · bytes already delivered · policy · state it, deliver less ·
  n/a · none · permanent, by nature.
- **R6** FC edits pass one gate · `Session::execute` (`crates/engine/src/lib.rs:1098`) has no gate or admit
  hook · host change · add an admit hook like PC's · Foundation · N-edit in FC · none once added.
- **R7** PC render recheck always runs · `authorize_render_command` returns `Ok` with no gate installed
  (`crates/engine-core/src/jobs.rs:74-79`) · host change · make the gate mandatory for plug-in filters ·
  First preview · a placement render with no gate installed fails · none once fixed.
- **R8** EC adapter cannot skip the gate · `Session::without_gate` is `pub` (`dispatch.rs:85`) · host
  change · the adapter gets a port, not a `Session` · Foundation · compile-fail test · none once fixed.
- **R9** Compiled cache safe with an untrusted writer · the runner writes compiled bytes · policy ·
  per-package key and scope · Foundation · cross-package cache read refused · same-package poisoning.
- **R10** A kill stops all work · submitted GPU work runs on · hardware · charge to fence, discard at
  publish · Foundation · cancel during a GPU fixture · wasted GPU time.
- **R11** Fallback is near native · Pulley ~10× [W9] · runtime · correctness previews only · Fallback ·
  V4 · 10× on that path.
- **R12** Same runner on Linux and Windows · `RLIMIT_AS` against the reservation; dynamic-code policy ·
  missing information · cgroup and job limits · Later · Linux and Windows harness runs · unknown until run.
- **R13** Documents isolated by process · a per-package runner spans documents · policy · instances under
  D117; per-document runners if the owner asks · Owner · review only (escape is out of model) ·
  same-package cross-document exposure on a sandbox escape.
- **R14** Clipboard landing in PC · not traced at the pin · missing information · trace `ui-egui` · First
  preview · N-clip in PC · none once traced.

## 11. Exit test check

- Each kept family has one enforcement function (`Gate::check<O>`, editor side) and a named landing per
  editor, except `media.read` (prop, untraced in all three) and PC clipboard (R14). Both are open rows.
- Each kept family has a negative case: N-none, N-read, N-propose, N-edit, N-media, N-files-1/2, N-clip,
  plus N-F1–N-F7 and N-dev.
- Crash, cancel and revoke each have a fixed sequence in §1.3 with no host discretion.
- Runtime facts: cited [W1]–[W10], [A1]–[A3] or marked unver (§2.1 CoW on macOS, Wasmtime fault handling
  in such pages, §1.4 Linux/Windows cautions, §9 item 9, Mac cancel latency).

## 12. Sources (all read 15 December 2026)

Wasmtime documentation tracks the development branch (53.0.0-dev at reading); recheck each fact at the
pinned Wasmtime version before implementation.
- [W1] https://docs.wasmtime.dev/api/wasmtime/trait.MemoryCreator.html
- [W2] https://docs.wasmtime.dev/api/wasmtime/trait.LinearMemory.html
- [W3] https://docs.wasmtime.dev/api/wasmtime/struct.MemoryRequest.html
- [W4] https://docs.wasmtime.dev/api/wasmtime/struct.Config.html (`with_host_memory`,
  `with_custom_code_memory`, `memory_init_cow`, `consume_fuel`, `memory_reservation`, `max_wasm_stack`,
  `macos_use_mach_ports`, `signals_based_traps`)
- [W5] https://docs.wasmtime.dev/api/wasmtime/trait.ResourceLimiter.html
- [W6] https://docs.wasmtime.dev/api/wasmtime/struct.PoolingAllocationConfig.html
- [W7] https://docs.wasmtime.dev/api/wasmtime/struct.Store.html (`epoch_deadline_callback`)
- [W8] https://docs.wasmtime.dev/examples-interrupting-wasm.html
- [W9] https://docs.wasmtime.dev/examples-pulley.html ("~10x order-of-magnitude slowdown")
- [W10] https://github.com/bytecodealliance/wasmtime/issues/11989 (open; comments 2025-11-06, 2025-12-05,
  2026-08-20)
- [A1] https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.cs.allow-jit
- [A2] https://developer.apple.com/documentation/bundleresources/entitlements/
  com.apple.security.cs.allow-unsigned-executable-memory
- [A3] https://developer.apple.com/documentation/apple-silicon/porting-just-in-time-compilers-to-apple-silicon
