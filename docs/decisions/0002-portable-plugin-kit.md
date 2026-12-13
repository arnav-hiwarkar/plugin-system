# 0002 · A portable Craft plugin kit

12 December 2026 · Proposed for implementation · All suite hosts

**Superseded in part (13 December 2026).** The [spine §12](../system/00-spine.md#12-what-changes-from-the-existing-kit-and-from-adr-0002) replaces this record's starting point: API 4 is built in `plugins-craft-extensions` on the clean baseline `7c9c70be34e1`, not in a new `craft-plugin-kit` repository. Kinds, host calls and pixels also follow the spine where the two differ. The rest of this record stands as history.

**One package can offer several things. The host binds each one separately.** An effect, a designer panel and an analysis command can ship together. A still-image editor can use the effect without pretending to have a composition timeline. A word processor can accept a spelling suggestion without giving the checker write access. A disabled or missing plugin leaves an editable document with an honest account of what is missing.

This proposal specifies a new kit. It governs the design if a research note proposes a conflicting spelling, cap, backend, policy or rollout. [History](../redesign/history.md), [original architecture](https://github.com/storytold/craft-extensions/blob/7c9c70be34e13d9c14508b7bc746feee00eecd9f/docs/ARCHITECTURE.md), [PR trail](../redesign/PR-TRAIL.md) and [independent challenge](../redesign/challenge.md) establish the alternatives. No change to the public contract is approved or shipped by this record.

## From jobs to boundaries

| Evidence | Design consequence |
|---|---|
| [EC002–009](../redesign/apps/effectcraft.tsv) and [FC063–065](../redesign/apps/filmcraft.tsv) need compound effects, parameters, on-image input, temporal state and two-input transitions. | Separate pure pixel evaluation from the panel, planning, analysis and transaction that set its parameters. A filter callback alone loses the designer. |
| [WC001–005](../redesign/apps/wordcraft.tsv) and text preflight in [DesignCraft](../redesign/apps/designcraft.md) can point at a mistake without permission to edit. | Introduce anchored findings and host-reviewed proposals. Keep real replacement, review history, language and layout in the host. |
| [FigCraft](../redesign/apps/figcraft.md) widgets, [CADCraft](../redesign/apps/cadcraft.md) entities and [GridCraft](../redesign/apps/gridcraft.md) functions outlive their authors' code. | Version the stored value independently, preserve a fallback, send committed changes to peers, and run replayable computations on a defined deterministic profile. |
| [SoundCraft](../redesign/apps/soundcraft.md) and [LoopCraft](../redesign/apps/loopcraft.md) have deadlines measured in samples. [MaterialCraft](../redesign/apps/materialcraft.md) has a dependency graph and potentially enormous outputs. | The host owns scheduling, memory, dependency tracking, persistence and latency compensation. A plugin receives bounded work. |
| A cut, a mail delivery, a redaction and a file publication cannot share ordinary undo. See the [extended scope review](../redesign/coverage.md). | Results are values, proposals, or staged outputs with receipts. Irreversible user actions stay in trusted host UI. There is no general execute-as-user escape hatch. |

## Code ownership

Use a **dedicated new Rust repository**, working name `craft-plugin-kit`, alongside the app forks. Keep `plugins-craft-extensions` an upstream mirror and historical reference, `craft-plugins` the catalog and `plugins-home` the decision record. This is a proposed repository boundary. No remote was created. The shared runtime needs its own revision because apps pin different library, UI and GPU versions. A kit release pins all its internal crates together. Generic editor infrastructure stays in craft-libs. Depend on it through app-side bridges. Never introduce an app dependency into the kit.

```text
author → craft-plugin SDK ← generated types and operation descriptors → host validators
                            ↑
                     versioned contracts
                            ↓
.craftplugin → inspect → immutable package → per-entry binding → admitted invocation
                                                        ↓
                      shared host policy, leases, scheduler, events and receipts
                       ↙               ↓                      ↘
           Wasmtime / wasmi     contained native worker     host kernel graph
                       ↘               ↓                      ↙
                            checked result or request
                                       ↓
                app adapter → app's transaction, renderer and trusted UI
```

| Repository surface | Owns | Cannot see |
|---|---|---|
| `contracts/` and `crates/protocol` | Versioned Rust records, operation descriptors, units, errors, limits and generated schemas. Pure validators usable in browser and CLI. | Runtime state, app internals, paths, UI toolkit |
| `crates/sdk`, public `craft-plugin` | Derives, typed builders, common parameter types, entry templates, test fixtures. Family modules opt in. | Host implementation, auth decisions, driver objects |
| `crates/host` | Bundle intake, immutable release leases, policy, resolution, session state, queue, staged edits and replay checks. Start as modules. | Marketplace, launcher, signing, app model |
| `crates/wasm`, `workers/native`, `crates/media` | Runtime-specific setup, containment, block and tile execution, validation of graph and resource use. Keep heavy dependencies optional and target-specific. | Unchecked authority, document mutators, UI thread |
| `crates/ui` and `crates/conformance` | Semantic controls, plugin window state, accessibility, fixtures and generated adapter checks. | App theme implementation, registry globals |
| `integrations/craft-ui` | Optional trusted renderer built from one source against the host's qualified Craft UI pin. Generic framework primitives remain in craft-libs. | Guest execution, authority decisions, duplicate UI runtime |
| `crates/cli`, binary `craft-ext` | New, check, build, test, pack, inspect, local dev, compatibility and proof reports. | Ability to enable by packaging or bypass host consent |
| Each app's `crates/plugin-adapter` and existing subsystems | Translate typed operations, edit, render, history, project records, menus, focus and job integration. | Archive parsing, guest runtimes, approval persistence, duplicate policy |

These are ownership boundaries. Begin with modules in the same crate where feature isolation permits. App wiring should be small. Track handwritten adapter size and **all** extra engine/UI code separately. The earlier 2,500-line second-adapter target is a review signal. Moving work into unrelated engine modules cannot satisfy it.

## The author model

An entry declares four independent properties. The SDK chooses safe defaults and generates metadata. A package can contain multiple entries pointing to the same code bytes.

| Axis | Vocabulary | Why it matters |
|---|---|---|
| Interaction | data, transform, observer, interactive action, background job | Determines available messages, side effects and user interaction |
| Family | common operations plus versioned image, text, motion, vector, timeline, audio, table, geometry, graph, paint, layout or other contracts | Determines what a host must implement and prove |
| Scheduling | interactive, preview, offline, real-time block, deterministic replay | Determines admission, timing, resource use and failure handling |
| Persistence | transient, host-materialized change, live instance, owned object with fallback | Determines what opens without the plugin and what can export |

A preset can be code-free. A full-featured plugin composes entries. An observer emits findings, never mutations. A host can turn a specific finding into an ordinary user edit after reviewing the exact text or object delta. Unattended application needs an explicitly authorized action. Background work may stream progress and proposals. Interactive state uses a reducer over input events. Pure computation consumes resolved resources without calls back into the host. The [SDK and package contract](../redesign/SDK.md) specifies the calls.

## Shared mechanics, local meaning

Generate the host offer from registered, typed operations. Each descriptor carries a stable key, version, input and output types, valid phases, argument-dependent effects, units and conformance cases. Every app command is classified `Exposed(binding)`, `HostOnly(reason)` or `Unsupported(reason)`. CI reports missing classifications. A plugin cannot invoke a raw command string, send synthetic input, reach a script engine, issue shell commands, call an automation port, or consent for itself. UI, CLI, replay and MCP paths preserve their principal through nested operations. A plugin-originated call never gains the outer caller's rights.

```rust
trait Adapter {
    type Draft<'a>: Draft where Self: 'a;
    fn offer(&self) -> HostOffer;
    fn read(&self, query: Authorized<Query>) -> Result<Page>;
    fn begin(&mut self, edit: Authorized<EditPlan>) -> Result<Self::Draft<'_>>;
    fn schedule(&self, work: Authorized<Work>) -> Result<JobTicket>;
}

trait Draft {
    fn stage(&mut self, step: CheckedStep) -> Result<StepResult>;
    fn publish(self, receipt: ReservedReceipt, permit: CommitPermit) -> Result<Outcome>;
}
```

Signatures specify ownership, not a claim that the API compiles today. The kit alone constructs the authorized wrappers, binds them to a plan digest, session, principal and generation, and issues a single-use commit permit inside the serialized commit boundary. The adapter cannot expose its draft to the guest. A dropped draft has no visible effect. An adapter that cannot guarantee rollback or receipt reservation cannot advertise atomic edits. A durable publication with unknown acknowledgement yields `Outcome::Unknown(id)` and reconciliation. Never ask the guest to retry a potentially committed edit blindly.

Share identity, paging, coordinate and clock descriptors, legal cursors, scoped leases, transaction order and receipts. Domain invariants stay local. A motion keyframe has interpolation and a property clock. A spreadsheet cell has spill and recalculation semantics. A tracked word replacement has story boundaries. Forcing all three through `set(path, value)` would erase the semantics needed to validate the change. Promote an app-specific operation into a family only after a second host passes the same observable fixture. A session plugin can be portable if it uses only those common operations. Everything else declares app-specific entries.

See [contracts and adversarial fixtures](../redesign/contracts.md) for handle lifetimes, same-digest compatibility, undo, transfer, collaboration, retry and deterministic replay.

## Engine choice

1. **Desktop.** Use Wasmtime for ordinary Wasm work off the UI thread. Compile once per module digest, engine version, target, feature set and policy. Only the trusted host may create compiled caches. Start with bounded fresh stores and measure [pre-instantiation and pooling](https://docs.wasmtime.dev/examples-fast-instantiation.html) before adopting them. Pool immutable code freely. Never pool live mutable state across authority domains. Count linear memory, tables, scratch, stacks, compiler allocations, host copies and GPU residency separately.
2. **Web.** Use a lazily loaded wasmi worker with validation, eager compilation and fuel. Test the same portable module bytes on desktop and browser. Web storage and transfer use origin-scoped byte handles and [transferable buffers](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Transferable_objects). No direct browser imports into guest modules. Schedule rendering asynchronously and repaint on validated completion. No blocking interpreter calls on the page thread. Check the refreshed sources individually. [FigCraft](../redesign/apps/figcraft.md) currently disables its web interpreter. Browser support there is an addition.
3. **Replay.** Prefer recording host-applied changes. For a value a document must recompute, use a pinned wasmi profile everywhere with a deterministic instruction subset, numeric policy, eager compilation, fixed metering and versioned seeds. A watchdog failure aborts evaluation. It cannot select another valid result. Wasmtime and wasmi fuel counts are not interchangeable. See [the previous SIMD and fuel experiment](../run-1129/S-SPIKE.md).
4. **Native.** Opt-in helper only after per-platform proof. A process boundary alone contains crashes, not ambient access. No in-app library loading by this kit. No silent native fallback. Preserve foreign audio or effect sessions as opaque state. Existing industry hosts require a separately contained bridge and parity tests before replacement. A Craft package cannot use them to escape its capabilities. Web has no native path.
5. **Host acceleration.** Let plugins submit validated typed graph operations and bounded custom CPU work. Keep texture allocation, GPU submission and scheduling with the host. Defer unbounded third-party shaders. Negotiate a constrained shader profile only after independent validation and device-loss tests. Preserve an exact or explicitly tolerance-bounded CPU path for final output. No late switch that changes the saved semantics.

[Wasmtime's security model](https://docs.wasmtime.dev/security.html) makes imports a critical boundary. [Epochs and fuel](https://docs.wasmtime.dev/examples-interrupting-wasm) limit guest computation. [Blocking host code](https://docs.wasmtime.dev/api/wasmtime/struct.Config.html#method.epoch_interruption) needs separate cancellation and accounting. The [local two-engine probe](../redesign/PROBE.md) supports one portable subset. It establishes no performance advantage. [WIT](https://component-model.bytecodealliance.org/design/wit.html) offers typed interfaces and resources. Defer a mandatory component transport until equivalent browser, replay, memory and tooling proofs exist. Keep schema translation possible. The alternative of interpreter-only execution remains the baseline benchmark. Native-first would exclude browsers and make containment the critical path for every plugin.

## Decision tests

Adopt the [sequence and stop conditions](../redesign/DELIVERY.md) refined by the [pair decisions](../redesign/pair/README.md), [panel contract](../redesign/pair/panels.md) and [work queue](../redesign/pair/queue.md). First prove an installed effect in EffectCraft and the **same bytes** in FilmCraft. In parallel with the second host, prove an offline writing assistant in WordCraft and a second text projection. A pixel-only pass cannot establish the document architecture. A contract fails if the second host requires an app-name conditional in shared policy, a plugin-specific branch in the engine, or an undisclosed permission. Split the operation or revise its semantics. Keep the proof negative cases as fixtures.

No old ABI compatibility, implicit project execution, marketplace, distribution service, plugin network, or public API freeze is part of this proposal. The previous kit is source evidence. Its host kernels, conformance examples and UI semantics are candidates to port after review. Its unproved behaviors are tests to write.
