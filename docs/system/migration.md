# Migrate the Craft plugin system to API 4

12 December 2026 · Implementation plan

Revision 2 with [delivery dependencies](roadmap.md) and [challenge cases](research/final-challenge.md)
through D196. All steps are proposed. See the [archive and pin recheck](research/delivery-review.md) before using a fixture.

## 1. Starting state

The [spine](00-spine.md) and [decisions](decisions.md) define API 4. Use the old implementation as source material.
Keep its tested mechanisms where the contract still fits. Bring them into the current upstream tree one dependency
at a time.

| Repository | Clean starting point | Archive evidence |
|---|---|---|
| `plugins-craft-extensions` | `7c9c70be34e13d9c14508b7bc746feee00eecd9f`, upstream `ext-core` and `ext-store` | `68bd8c3e27f517fb432c9d9da2d6b9fc75b38d95`, 11 crates, about 32,600 non-test lines. Six runtime and adapter crates account for 24,229. |
| `plugins-effectcraft` | `c365cc90aa69966e73eee78e0e95263078dd5b40`, upstream Wasm loader, Plug-in Library, scripting | `fd39adc293340429a4c176f92d5149ff43e3ce28`, 4,357 adapter Rust lines and 494 policy rows. 498 other changed files outside the adapter and plugin directories, +28,631 / −9,849 against `archive/main-20261212`. |
| `plugins-effectcraft/plugins` | Port the examples from the app archive | 17 Wasm packages, 13,995 Rust lines and 537 standalone WGSL lines. 22 production effects, 10 panels, seven commands, three tasks and a standalone tool in API 3 terms. |
| `plugins-craft-launcher` | `86c8b48510cf2ad6f0aa4aa1aaab93e13fd9cd32` | `2be53f12b606`, old Plugins tab. The in-app Plugins window is the core surface. |
| `craft-plugins`, `plugins-home` | Signed catalogue and design records in their own repositories | Preserve the catalogue and signing history. File installs need neither. |

The archive ref in the kit and app is `archive/pre-redesign-20261212`. The archived app, its examples and the launcher
resolved kit `85982bbafa479eb0733e019fcd71c276dabb961c`. The kit archive adds only CI config above that revision.
FilmCraft starts at `05825bc05f5a007b2925fc7d830aa86eacabacdc` and PhotoCraft at
`6f2c920b2f23cf8875bc81f5ac4932076c304ef0`. Use the recorded refs for every other host.
[Baselines](../redesign/BASELINES.md)

API 3 integrated Wasmtime without WASI, a native helper, a CPU/GPU plan runner, declared reads, digest
leases, retained UI and typed undo batches. The last reported kit and launcher CI runs were green.
EffectCraft's Run gate had no green run at the archived head. The retrospective records zero completed
in-app proofs. The separate Linux experiment exercised a packaged float tile on two engines. The later
scalar benchmark measured component cost and informed the graph-first choice. Real app render quality,
cross-app portability, near-native speed, browser coverage and native containment are qualifications
still to earn. [Status](../../STATUS.md) · [History and evidence](../redesign/history.md)

The clean kit already has staging, bounded unpack, short store locks, atomic state and a generation counter.
Its store reads the upstream manifest and depends on upstream `craft-ext-core` and `craft-atomic`. Use its
tested staging and atomic write behaviour as the model. Preserve that upstream crate and its consumers in
the first round. Implement the API 4 package reader and the local install store behind the API 4 contracts.
The upstream architecture's package-wide grants, activation and catalogue assumptions belong to its own
design. [Upstream kit architecture](../../../plugins-craft-extensions/docs/ARCHITECTURE.md)

## 2. Crate map

Each row assigns one archive source file to one primary destination. Some files provide code to more than
one crate. Those extractions are named in the same row. Counts are physical lines, including inline tests,
blank lines and shader source. The inventory includes Rust under `src`, tests, examples and templates,
crate build scripts, and WGSL. Manifests, lockfiles, binary fixtures and data assets are inputs outside
this source count. Keep means carry the named code unchanged. Port means preserve the named behaviour and
change its boundary. An archived test only carries forward if its API 4 assertion still holds.

### `craft-plugin-wire`

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `plugin-sdk/src/wire.rs` | 3448 | Port by slicing into shape, raster, UI and operation modules. Keep widget data and math contracts. Replace API 3 framing, levels and legacy replies. |
| `plugin-sdk/src/wire/context.rs` | 119 | Keep colour and pixel-aspect math. Port metadata into versioned raster and motion inputs. |
| `plugin-sdk/src/manifest.rs` | 556 | Keep strict parsing and ID checks in the validator. Rewrite manifest, entry metadata and permissions for generated API 4 manifests. |
| `plugin-sdk/src/doc_core.rs` | 465 | Keep schema and operation vocabulary where it fits. Move guest calls to the SDK. Replace raw node refs and positional replies. |
| `plugin-sdk/src/kernels.rs` | 455 | Keep kernel parameters, names and checks. Define versioned plan nodes through the registry. |
| `plugin-sdk/src/saved.rs` | 164 | Keep missing policy. Use placement records keyed by exact digest and version, with typed data and content references to named blobs. |
| `ext-core/src/id.rs` | 195 | Keep namespace validation. Use one PackageId validator for manifest and CLI. |
| `ext-core/src/version.rs` | 192 | Keep tested version parsing where applicable. Route ranges through one validator. |

Add the binary codec, kind and operation registry, offer schema, checked layouts and canonical manifest schema.
The wire limit constants mirror [limits.md](limits.md). Check the two tables for agreement (D56).

### `craft-plugin`

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `plugin-sdk/src/lib.rs` | 109 | Port root exports, prelude, log and export macros. Generate the API 4 symbols. |
| `plugin-sdk/src/abi.rs` | 263 | Port allocator and dispatch. Replace wire encoding and buffer layout checks. |
| `plugin-sdk/src/plugin.rs` | 811 | Keep the builder and export macro. Register one kind trait per `Entry` with an id first and a constructor for stateful entries. |
| `plugin-sdk/src/effect.rs` | 474 | Keep pixel helpers. Port `Cx` and `Layout` to `PlanCx`, `RunCx`, explicit inputs and a `Graph`. |
| `plugin-sdk/src/options.rs` | 58 | Port typed option declarations into Params derive and generated inspectors. |
| `plugin-sdk/src/typed.rs` | 771 | Keep type checking and stable param IDs. Port macro authoring into the derive. |
| `plugin-sdk/src/host.rs` | 171 | Port to typed session calls, broker handles, range reads and staged writers. Move placement data and blob writes into transactions. |
| `plugin-sdk/src/ui.rs` | 1248 | Keep immediate-style Ui and Canvas builders. Port keys, events and image references. |
| `plugin-sdk/src/viewer.rs` | 312 | Keep overlay builders, marks and bindings. Put shared declarations in wire and port ToolEvent. |
| `plugin-sdk/src/doc_core/motion.rs` | 632 | Port typed motion wrappers into `doc-motion`. Add expressions and list key edits over the common model. |
| `plugin-sdk/src/doc_core/motion/lower.rs` | 252 | Port family lowering to typed transactions and move app unit conversion to the adapter. |
| `plugin-sdk/src/curve.rs` | 137 | Keep checked curve math and tests. Route serialized declarations through wire. |
| `plugin-sdk/src/gradient.rs` | 87 | Keep interpolation and tests. Route serialized declarations through wire. |
| `plugin-sdk/src/mask.rs` | 167 | Keep path sampling and plane access. Split shared layout declarations to wire. |
| `plugin-sdk/src/math.rs` | 487 | Keep deterministic f32 functions and tests. |
| `plugin-sdk/src/words.rs` | 251 | Keep key lookup and formatting. Bind dictionaries to Package or Session. |
| `plugin-sdk/tests/prelude.rs` | 7 | Port public imports to the new prelude and family features. |
| `plugin-sdk/tests/scene.rs` | 63 | Port projection tests to the scene feature. |

Add Params derive as an SDK implementation detail, typed entry metadata, phase-specific contexts and Cargo features for
families.

### `craft-plugin-engine`

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `ext-store/src/package.rs` | 117 | Keep name, size and link rejection. Port to canonical ZIP verification and the content index. |
| `plugin-host/src/runtime/mod.rs` | 446 | Keep instance pooling and accounting. Replace the call-kind switch with Call, Budget and authority context. Admit each call using the wire limit table and the offered budget. |
| `plugin-host/src/runtime/wasm.rs` | 494 | Keep epoch interruption and memory accounting. Rewrite copies and host-call routing. |
| `plugin-host/src/runtime/helper.rs` | 485 | Keep crash accounting and teardown policy. Replace stream bulk payloads and global spawner state. |
| `plugin-host/src/runtime/pixels.rs` | 74 | Replace the byte marshaler with checked typed Buffer layouts. |
| `plugin-helper/src/wasm_cache.rs` | 311 | Rebuild cache loading around authenticated private snapshots (D116). Without trusted provenance compile verified Wasm directly. Runtime metadata comes from the verified `plugin.json`. |
| `plugin-host/src/measure.rs` | 122 | Keep per-call accounting. Put plan and GPU counters in compute. |
| `plugin-host/tests/it/failures.rs` | 288 | Port trap, deadline and memory failure assertions to the portable runtime suite. |
| `plugin-host/tests/it/package.rs` | 291 | Port package validation and archive bounds assertions. |

Add immutable Package and content index, runtime trait, Buffer validation, a browser worker and the pinned Wasmtime fuel replay profile.

### `craft-plugin-host`

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `plugin-host/src/lib.rs` | 69 | Replace API 3 crate exports and the external registry alias with kinds and store APIs. |
| `plugin-host/src/app.rs` | 49 | Port offer admission and parameter evaluation. Adapter traits move to craft-plugin-adapter. |
| `plugin-host/src/host.rs` | 379 | Port call routing and session capability definitions. Abstract app bindings and keep no-op hosts in tests. |
| `plugin-host/src/cache.rs` | 164 | Keep bounded byte cache and generation tests. Port durable cache and index to the scoped store. |
| `plugin-host/src/data.rs` | 68 | Keep quota checks. Separate entry settings, placement values, paged blobs and the scoped store. |
| `plugin-host/src/doc_check.rs` | 246 | Keep schema checks. Validate outputs inside the private transaction before publication. |
| `plugin-host/src/files.rs` | 10 | Port protected path rules to the broker. |
| `plugin-host/src/forward.rs` | 381 | Keep reply ownership checks. Port queue and lanes to wake-driven Sessions. |
| `plugin-host/src/idle.rs` | 96 | Keep ordered and coalesced timer scheduling. Drive from a deadline queue. |
| `plugin-host/src/journal.rs` | 155 | Keep bounded log storage. Scope by profile, app and entry. |
| `plugin-host/src/lifecycle.rs` | 939 | Rewrite activation around binding, grants and registration. Engine receives verified Package and Budget. |
| `plugin-host/src/locale.rs` | 51 | Keep locale resolution. Replace the global locale with Session-owned data. |
| `plugin-host/src/runtime/doc.rs` | 71 | Port read and edit routing to the single gate and private draft. |
| `plugin-host/src/runtime/gate.rs` | 152 | Rewrite checks against operation registry, resolved args and entry scope. |
| `plugin-host/src/runtime/serve.rs` | 729 | Keep descriptor-safe opens where supported. Broker every file range read against a live scoped handle and its stamp. |
| `plugin-host/src/runtime/tasks.rs` | 242 | Keep progress and cancellation. Add Job units, committed cursors, explicit Resume and `JobEnd`. |
| `plugin-host/src/tickets.rs` | 67 | Keep exactly-once completion. Replace periodic waits with wake and deadline. |
| `plugin-host/src/unavailable.rs` | 109 | Keep structured reasons. Port to eligibility, suspension and missing placements. |
| `ext-store/src/compat.rs` | 134 | Reuse refusal tests. Replace package-wide compatibility with binding against the offer. |
| `ext-store/src/lib.rs` | 16 | Port the local store exports into a host module. |
| `ext-store/src/location.rs` | 149 | Keep profile-path tests. Scope the store and permissions and keep upstream roots distinct. |
| `ext-store/src/presets.rs` | 172 | Keep bounds and preservation tests. Port to Asset entries and immutable resources. |
| `ext-store/src/registry.rs` | 1869 | Keep stage, atomic replace, digest folders, lease and quarantine behaviour. Extract verified package access to engine. Rebuild consent by entry. |
| `ext-store/src/registry/tests.rs` | 902 | Port crash, concurrent writer, lease and corruption cases. Retire catalogue and legacy migration cases. |
| `plugin-host/tests/it/forward.rs` | 343 | Port cancellation, close and stale reply cases to Session and Job. |
| `plugin-host/tests/it/invoke.rs` | 93 | Port invocation tests to typed scope and selection snapshots. |
| `plugin-host/tests/it/lifecycle.rs` | 880 | Port install, approval, recovery and registration tests. |
| `plugin-host/tests/it/doc_core.rs` | 643 | Port schema and transaction assertions to opaque handles and revisions. |
| `ext-manager/src/store.rs` | 571 | Move local operation execution behind the host store and gate. Drop catalogue jobs. UI owns pending display. |
| `ext-manager/tests/store.rs` | 430 | Port local install, disable and profile scenarios. Retire marketplace scenarios. |

Add checked activation generation, scoped grants, one gate, isolated Session and Job scheduling, local install store,
audit log and typed drivers.

### `craft-plugin-compute`

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `plugin-host/src/plugin.rs` | 1238 | Extract tiling and plan execution. Move load and call mechanics to engine and driver policy to host. Replace `Limits` with named defaults and ceilings from [limits.md](limits.md). Discard whole-pixel hashing and rollback copies. |
| `plugin-host/src/mask.rs` | 105 | Keep coverage arithmetic. Consume explicit mask inputs. |
| `plugin-host/src/kernels/flow.rs` | 211 | Keep flow algorithms and bounds. Port to immutable resolved inputs. |
| `plugin-host/src/kernels/fuse.rs` | 134 | Keep fusion and reach decisions. Confirm intermediate semantics under API 4. |
| `plugin-host/src/kernels/gpu.rs` | 401 | Keep WGSL generation. Scope the cache by device and engine. |
| `plugin-host/src/kernels/mod.rs` | 419 | Keep native kernels. Change scheduling entry points and cancellation. |
| `plugin-host/src/kernels/pointwise.rs` | 256 | Keep scalar math. Share it with parity fixtures. |
| `plugin-host/src/kernels/program.rs` | 177 | Port lowering to checked graph, shader and kernel passes. |
| `plugin-host/src/kernels/tests.rs` | 968 | Keep CPU golden, fusion and boundary assertions where the kernels are unchanged. |
| `plugin-wgpu/src/lib.rs` | 212 | Port executor and recorder seam. Describe capability and device limits. |
| `plugin-wgpu/src/draw.rs` | 548 | Port depth and instancing through the `draw@1` extension. |
| `plugin-wgpu/src/guard.rs` | 282 | Keep loop instrumentation as one validation check. Scope failures by digest and device. |
| `plugin-wgpu/src/prelude.rs` | 145 | Port shader interface and diagnostics. |
| `plugin-wgpu/src/run.rs` | 230 | Keep dispatch, typed uniforms and retained scratch. Use full-screen fragment passes in the core. Put compute and storage buffers behind `gpu-compute@1`. |
| `plugin-wgpu/src/shaders.rs` | 186 | Port pipeline cache and bind layouts. |
| `plugin-wgpu/src/shaders/common.wgsl` | 633 | Keep common math used by the existing kernels, with parity tests. |
| `plugin-wgpu/src/shaders/plugin.wgsl` | 70 | Rewrite the prelude for the declared interface. |
| `plugin-wgpu/src/shaders/plugin_kernels.wgsl` | 473 | Keep kernel bodies. Adapt bindings and dispatch geometry. |
| `plugin-wgpu/tests/it/main.rs` | 330 | Port guard, size and fixture cases. Add CPU/GPU parity where the graph declares both. |
| `plugin-host/tests/it/render_cx.rs` | 296 | Port region and raster-context cases to plan inputs. |
| `plugin-host/tests/it/motion_reads.rs` | 253 | Port temporal read and region cases to resolved inputs. |

Add graph validation, a declared shader interface, shared resource identity and regional caches, and native-speed
services.

### `craft-plugin-ui`

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `plugin-host/src/images.rs` | 106 | Keep bounded image ownership. Replace string uploads with image handles. |
| `plugin-host/src/panel.rs` | 904 | Keep Retained scheduling, gestures and stale-reply checks. Add revisioned diffs and per-view state. |
| `plugin-ui/src/lib.rs` | 143 | Port painter surface to Craft UI. |
| `plugin-ui/src/controls.rs` | 333 | Port keyboard and edit behaviour to Craft UI controls. |
| `plugin-ui/src/form.rs` | 96 | Port host-rendered forms and validation. |
| `plugin-ui/src/images.rs` | 36 | Port texture lifetime and pruning. |
| `plugin-ui/src/list.rs` | 693 | Port selection, disclosure and virtualization to keyed and paged rows. |
| `plugin-ui/src/marks.rs` | 104 | Keep overlay primitives and hit rules. Port draw calls. |
| `plugin-ui/src/panel.rs` | 546 | Replace direct egui painter with the Craft UI binding. |
| `plugin-ui/src/pen.rs` | 176 | Keep sampled pen fields and transport. App owns the platform input hook. |
| `plugin-ui/src/conformance.rs` | 775 | Keep literal event expectations. Port the driver and add replacement and recovery cases. |
| `plugin-ui/src/testing.rs` | 15 | Port painter test helpers. |
| `plugin-ui/src/tests.rs` | 733 | Port real input and retained view assertions. |
| `plugin-ui/tests/bench.rs` | 133 | Port widget and list workloads. Measure call count as well as frame time. |
| `plugin-host/tests/it/panel_test.rs` | 115 | Port panel scheduling and event assertions. |
| `ext-manager/src/backend.rs` | 201 | Port local installed-entry host binding. Remove discover and release fetching. |
| `ext-manager/src/lib.rs` | 26 | Replace exports with one Plugins window surface. |
| `ext-manager/src/model.rs` | 639 | Port installed and pending rows to per-entry eligibility, consent and suspension. |
| `ext-manager/src/runner.rs` | 91 | Port pending, completion and cancel to host Jobs. |
| `ext-manager/src/ui.rs` | 450 | Port installed list, details, consent and logs to Craft UI. |
| `ext-manager/src/words.rs` | 77 | Keep local management labels. Rewrite permission sentences and remove catalogue labels. |
| `ext-manager/src/fake.rs` | 145 | Port fake store and pending replies for window fixtures. |
| `ext-manager/tests/manager.rs` | 322 | Port local entry state and consent flows. |
| `ext-manager/tests/runner.rs` | 69 | Port worker completion and cancellation cases. |
| `ext-manager/tests/view.rs` | 120 | Port input and window rendering assertions. |

Add generated inspector, retained diff and display lists, host slot add/extend/replace, restore and consent.

### `craft-plugin-adapter`

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `plugin-adapter/src/lib.rs` | 15 | Port shared traits and exports. |
| `plugin-adapter/src/access.rs` | 132 | Port coverage and pure-query assertions. Move permission evaluation to the host gate. |
| `plugin-adapter/src/conformance.rs` | 597 | Keep Subject behaviour scenarios. Split app driver from reusable fixtures. |
| `plugin-adapter/src/data.rs` | 119 | Keep quota tests. Replace analysis in `DataBag` with typed placement values and named blobs. Preserve unknown data through the app's format. |
| `plugin-adapter/src/guarded.rs` | 58 | Port save and export outcome routing. |
| `plugin-adapter/src/saved.rs` | 111 | Keep `SavedRefs` round-trip cases. Use one placement record for identity, parameters, typed data and blob references. Keep stale data with its source stamp. |
| `plugin-adapter/src/slots.rs` | 66 | Keep stable identity idea. Port to named slots and workspace placeholders. |
| `plugin-adapter/src/undo.rs` | 8 | Keep single undo grouping contract. Require private draft and checked publication. |
| `plugin-adapter/tests/it/access.rs` | 166 | Port coverage, read/write distinction and rollback assertions. |
| `plugin-adapter/tests/it/conformance.rs` | 647 | Keep opaque fixture behaviour. Port to new Subject. |
| `plugin-adapter/tests/it/data.rs` | 71 | Port data isolation and preservation cases. |
| `plugin-adapter/tests/it/guarded.rs` | 56 | Port save warning and export refusal assertions. |
| `plugin-adapter/tests/it/main.rs` | 7 | Port test-suite entry. |
| `plugin-adapter/tests/it/saved.rs` | 68 | Port missing and exact-version references. |
| `plugin-adapter/tests/it/slots.rs` | 26 | Port slot identity and removal cases. |
| `plugin-adapter/tests/it/undo.rs` | 45 | Port undo and failed edit cases. |

Add functional offer generation, typed host seams and conformance by kind.

### `craft-plugin-helper`

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `plugin-helper/src/abi.rs` | 72 | Port native SDK bridge. Check all offsets and lengths within shared call buffers. |
| `plugin-helper/src/bin/craft-plugin-helper.rs` | 3 | Keep the thin executable entry through the new main. |
| `plugin-helper/src/launch.rs` | 87 | Keep child owner lifetime. Replace process-wide spawner and unbounded launch wait. |
| `plugin-helper/src/lib.rs` | 26 | Port entry points and sandbox setup order. |
| `plugin-helper/src/native.rs` | 154 | Port load, call and cleanup. One contained child per plugin and document. |
| `plugin-helper/src/sandbox/linux.rs` | 127 | Keep mandatory confinement checks. Add isolated launch proof and resource caps before enabling. |
| `plugin-helper/src/sandbox/macos.rs` | 17 | Replace incomplete confinement and parent polling. Qualify packaged app launch. |
| `plugin-helper/src/sandbox/mod.rs` | 9 | Port platform selection. Unsupported platforms fail closed until qualified. |
| `plugin-helper/src/wire.rs` | 81 | Port process framing. Shared binary control and Buffer descriptors live in wire. |
| `plugin-helper/src/testing.rs` | 29 | Port process fixture utilities. |
| `plugin-helper/tests/it/main.rs` | 382 | Port crash and budget cases. Add lifecycle and containment assertions. |
| `plugin-helper/tests/native-probe/src/lib.rs` | 49 | Port authored native fixture to shared ABI. |

Add shared-memory transport and platform-qualified containment, supervision and budgets.

### `craft-plugin-test`

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `plugin-host/src/testing.rs` | 1805 | Keep fake host, Picture, Pattern and fixture behaviour. Rebuild public TestPlugin and PanelTest over API 4. |
| `plugin-host/src/testing/doc.rs` | 1031 | Keep fake schema and tree cases. Require the same gate and private draft as a real adapter. |
| `plugin-host/tests/it/caps.rs` | 608 | Port claimed-offer conformance by kind and family. |
| `plugin-host/tests/it/main.rs` | 4096 | Split into shared fixtures by API 4 behaviour. Register in the owning crate tests. |
| `plugin-host/tests/it/testing.rs` | 742 | Port assertions about the author test harness. |
| `plugin-host/tests/probe/src/lib.rs` | 2204 | Split the probe into API 4 fixtures by shape. |
| `plugin-host/examples/host_calls.rs` | 243 | Port documented calls to typed Session examples. |
| `plugin-host/examples/suite.rs` | 480 | Port example runner to conformance and artifact receipts. |
| `plugin-host/examples/bench.rs` | 352 | Port fixtures and throughput cases. Expose through craft-ext bench. |
| `plugin-host/examples/gen_measure.rs` | 443 | Port reference frame and cost fixture generation. |

Add artifact-level validator harness, deterministic fixtures, denial and output parity receipts.

### `craft-ext`

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `cli/build.rs` | 17 | Keep build-time pin capture semantics. Emit the reviewed kit revision for templates. |
| `cli/src/args.rs` | 51 | Keep compact argument handling. Add test, inspect and validate subcommands. |
| `cli/src/build.rs` | 128 | Keep Cargo artifact discovery. Select the target profile, run the descriptor export once in the engine, and validate the result with `check`. |
| `cli/src/bundle.rs` | 86 | Port staging. Share the package writer and verifier from engine. |
| `cli/src/check.rs` | 333 | Port author diagnostics and smoke render. Use API 4 validators and fake host. |
| `cli/src/dev.rs` | 243 | Replace time polling with watch events and route builds through installed-entry consent. |
| `cli/src/fixture.rs` | 148 | Port fixture read and bless. Share golden data with craft-plugin-test. |
| `cli/src/kit.rs` | 54 | Keep exact Git rev checks. Resolve local dev override separately. |
| `cli/src/main.rs` | 135 | Port author command dispatch. Remove signing and remote store dispatch. |
| `cli/src/new.rs` | 197 | Port scaffolding to Craft.toml and shape templates. |
| `cli/src/pack.rs` | 154 | Port deterministic ZIP generation and generated manifest. Round-trip through engine verifier. |
| `cli/src/pin.rs` | 337 | Port full Git revisions. Replace pooled comparisons with [per-consumer resolution](tooling.md#pin). |
| `cli/src/render.rs` | 234 | Keep render and bench workloads. Expose fixture rendering under test tooling. |
| `cli/src/store.rs` | 496 | Port the local install, list, enable and disable paths to the host store. Remove the index command family. |
| `cli/templates/gpu-effect.rs` | 72 | Port to graph and shader sample passes. |
| `cli/templates/panel.rs` | 72 | Port to a keyed view declared in a slot. |
| `cli/templates/task.rs` | 87 | Port to `Job` with a checkpoint cursor, progress and `JobEnd`. |
| `cli/templates/tool.rs` | 54 | Port to viewport tool and pointer stream. |
| `cli/tests/it/main.rs` | 893 | Port end-to-end author loop and pin assertions. Retire signing and legacy cases. |

Add inspect, test and validate paths and cross-host receipts. Inspect reads the verified manifest without executing
code.

### What the new decisions add to the build

The archive crate paths locate the old code. The API 4 column assigns the primary owner and integration seams.
**No base** marks an operation with no implementation in the old kit, even if it can use supporting code.
Size is a planning estimate for the kit work. Small means a local change, medium crosses a shared boundary, and
large introduces a subsystem or changes both sides of several contracts. Each app still implements its own
document, render and UI semantics.

| Decision and work | API 3 crates | API 4 owner and seams | What carries forward | Size |
|---|---|---|---|---|
| D57 · Projection pages, handle leases, list edits and reviewed Apply All | `plugin-host`, `plugin-sdk`, `plugin-adapter`, `plugin-ui` | `craft-plugin-host`, with wire and SDK types, adapter and UI | Reuse typed queries, undo batches and list widgets. **No base** for leased query pages or reviewed fix unions. | Medium |
| D58 · Job units, cursor, undo group and Resume | `plugin-host`, `plugin-sdk`, `plugin-ui` | `craft-plugin-host`, with engine instance budget, SDK and UI | Reuse task instance isolation, progress, cancellation and tickets. **No base** for checkpoint commits, durable cursors or resume. | Large |
| D59 · Typed placement data and named blobs | `plugin-adapter`, `plugin-host`, `plugin-sdk` | `craft-plugin-host`, with wire records, SDK, compute and adapter | Reuse `DataBag` quota checks and `SavedRefs` preservation. **No base** for content-addressed, paged placement blobs. | Large |
| D60 · Checked own data and bound frame access | `plugin-host`, `plugin-adapter`, `plugin-sdk` | `craft-plugin-host`, with wire registry, SDK and adapter | Reuse operation routing and read/write policy fixtures. Add package, installation and input ownership checks. | Small |
| D61 · Source stamps and stale analysis | `plugin-host`, `plugin-adapter`, `plugin-sdk` | `craft-plugin-host`, with wire, adapter, compute and UI | Reuse archive input identity and keep Tracker's analysis fixtures. **No base** for source-stamp survival rules or commit checks. | Medium |
| D62 · Declared memory and device budgets | `plugin-host`, `plugin-wgpu`, `plugin-sdk` | `craft-plugin-engine`, with wire limits and compute admission | Reuse Wasmtime accounting, tiling and GPU size checks. Add shared pools and host tiling for global kernels. | Medium |
| D63 · Broker ranges, snapshots, content roots and streamed writes | `plugin-host`, `plugin-sdk` | `craft-plugin-host`, with SDK and wire | Reuse safe opens and picked-file pinning. **No base** for the stamped range protocol or streamed publication. | Medium |
| D64 · Saved locations and output ledger | `ext-store`, `plugin-host`, `plugin-sdk`, `ext-manager` | `craft-plugin-host`, with SDK and Plugins window | Reuse profile roots and atomic store writes. **No base** for saved grants or write-ownership ledger. | Large |
| D65 · Scoped cache and durable index | `plugin-host`, `ext-store`, `plugin-sdk`, `ext-manager` | `craft-plugin-host`, with SDK and Plugins window | Reuse cache accounting and store locking. **No base** for a durable per-scope index, sensitivity and quota UI. | Large |
| D66 · `inference@1`, `inference.infer(g, &model, inputs)`, `Op::Infer` and model packs | `plugin-host`, `plugin-wgpu`, `plugin-sdk`, `cli` | `craft-plugin-compute`, with engine validation, SDK, CLI and wire | Reuse graph scheduling, tiling and package verification. **No base** for `craft-nn-1` operators, `asset.model@1` weights or `.craftmodel` admission. | Large |
| D67 · Later network and local-service brokers, refused in core | `plugin-host`, `plugin-sdk` | `craft-plugin-host`, with wire operation registry | Reuse the gate for refusal. **No base** for plugin grants to hosts, streaming bodies or authenticated loopback. Park the later broker. | Small for core refusal |
| D68 · Offline `.craftlicence` and `cx.entitlement()` | `ext-core`, `plugin-host`, `plugin-sdk`, `ext-manager`, `cli` | `craft-plugin-host`, with engine keys and validation, SDK, CLI and UI | Reuse signature validation patterns from archived `ext-core` without importing its catalogue. **No base** for `Entitlement::{Licensed { features, until }, Trial { features, until }, None}` or installation codes. | Medium |
| D69 · Device broker deferred, `device.script` reserved | `plugin-sdk`, `plugin-host` | `craft-plugin-wire`, with host gate | Reuse the operation registry and refusal seam. **No base** for a plugin device broker. | Small for core reservation |
| D70 · Authored, evaluated and sampled expressions and `expr.function@1` | `plugin-adapter`, `plugin-host`, `plugin-sdk` | `craft-plugin-adapter`, with host, wire and SDK | Reuse the EffectCraft expression evaluator and archive motion edits. **No base** in the kit for expression reads, typed binding plans or the function driver. | Large |
| D71 · Motion properties, keys, pins, fragments, relink and deep copy | `plugin-adapter`, `plugin-sdk`, `plugin-host` | `craft-plugin-adapter`, with wire, SDK, host and compute | Reuse motion lowering and app key and undo semantics. Port organiser's remap behaviour. **No base** for a shared fragment/remap contract or zero-cost controls admission. | Large |
| D72 · Render queue snapshots, joined output and `sound@1` | `plugin-host`, `plugin-adapter`, `plugin-sdk` | `craft-plugin-host`, with adapter and compute | Reuse the EffectCraft render queue, old media reads and Job events. **No base** for `tx.enqueue(RenderRequest)`, `RenderEvent`, joined `Streams`, `MuxPlan` or audio windows in a raster graph. | Large |
| D73 · Catalogue items, versions, memberships and vocabulary | `plugin-adapter`, `plugin-sdk`, `plugin-host` | `craft-plugin-adapter`, with wire, SDK and host | Reuse node projections and dictionary lookup. **No base** for the document `catalog` family. | Medium |
| D74 · Exact CAD geometry and generated entity ids | `plugin-adapter`, `plugin-sdk`, `plugin-host` | `craft-plugin-adapter`, with wire, engine and SDK | Reuse checked buffers. **No base** for `curves64`, `entity@1` and the `cad.feature@1` driver. | Large |
| D75 · `FamilyPlan` and staged export filters under `chain@1` | `plugin-host`, `plugin-adapter`, `plugin-sdk` | `craft-plugin-host`, with wire, SDK and adapter | Reuse guarded export handoff only. **No base** for typed imposition, toolpath or placement plans, staged chains or item receipts. | Large |
| D76 · `Publication`, per-file `Receipt` and exporter `const PUBLISH: Publish` | `plugin-host`, `ext-store`, `plugin-adapter`, `plugin-sdk` | `craft-plugin-host`, with adapter and SDK | Reuse atomic store staging and guarded output outcomes. **No base** for all-or-none recovery inside an existing folder. | Medium |
| D77 · `RasterSource` for document writes | `plugin-host`, `plugin-wgpu`, `plugin-adapter`, `plugin-sdk` | `craft-plugin-compute`, with adapter, host and SDK | Reuse tiles, buffers and graph execution. **No base** for `cx.render(graph) -> RasterSource`, `cx.raster_writer(size, layout)` or document edits by reference. | Medium |
| D78 · Draft and placement pages, live preview and `view3d@1` | `plugin-ui`, `plugin-host`, `plugin-wgpu`, `plugin-sdk`, `plugin-adapter` | `craft-plugin-ui`, with SDK, compute and adapter | Reuse retained views, forms, viewer bindings and draw passes. **No base** for binding a page and canvas to one pending draft. | Medium |
| D79 · `cx.pixels` and `cx.stats` on pinned revisions | `plugin-host`, `plugin-sdk`, `plugin-adapter` | `craft-plugin-host`, with compute, SDK and adapter | Reuse frame reads, region rendering and histogram math. **No base** for a common evaluated-node render and statistics contract. | Medium |
| D80 · Selection, native masks, pre-effect source, id mattes and raw | `plugin-host`, `plugin-wgpu`, `plugin-sdk`, `plugin-adapter` | `craft-plugin-compute`, with wire layouts and adapter image ops | Reuse mask and auxiliary planes and path sampling. **No base** for selection epoch inputs or the `raw@1` `mosaic16` layout. Original bytes use a codec and broker. | Medium |
| D81 · Pointer, hit parts, named stroke targets and surface picking | `plugin-ui`, `plugin-host`, `plugin-sdk`, `plugin-adapter` | `craft-plugin-ui`, with host prompt and adapter seams | Reuse pen transport, hits and capture. **No base** for `pick3d@1` and the brush-stage driver. | Medium |
| D82 · Anchors, `Op::LayerAtlas` and retime claims | `plugin-host`, `plugin-sdk`, `plugin-adapter` | `craft-plugin-compute`, with SDK, wire and adapter | Reuse motion reads, flow and region fixtures. **No base** for declared time maps, anchors or a layer atlas. | Large |
| D83 · GPU sort, bin, scan and checkpointed simulation | `plugin-wgpu`, `plugin-host`, `plugin-sdk` | `craft-plugin-compute`, with wire, store and SDK | Reuse GPU dispatch, draw and scratch. Ember supplies simulation fixtures. **No base** for shared `Op::Sort`, `Op::Bin`, `Op::Scan` or `history_array`. Reserve `rays@1`. | Large |
| D84 · Raster nesting and `Published` parameters | `plugin-host`, `plugin-sdk` | `craft-plugin-compute`, with wire, host and SDK | Reuse checked graphs and parameter metadata. **No base** for `Op::Entry`, nested validation or stable published ids. | Large |
| D85 · Live audio call engine, events and DSP | `plugin-host`, `plugin-sdk`, `plugin-adapter` | `craft-plugin-engine`, with wire event layout, SDK DSP, compute and adapter | Reuse interruption, accounting and audio read fixtures. **No base** for the `Audio` placement driver, advisory device-period, CPU stop and dry-substitution rules or DSP suite. | Large |
| D86 · `streaming@1`, `asset.bank@1`, clip editing and helper scaling | `plugin-host`, `plugin-helper`, `plugin-sdk`, `plugin-adapter` | `craft-plugin-host`, with engine, helper, SDK and adapter | Reuse broker opens and helper supervision. **No base** for `StreamSlot` paging, `PageState`, preset-bank indexes or `clip@1`. | Large |
| D87 · Per-author widget records and `show@1` | `plugin-host`, `plugin-ui`, `plugin-adapter`, `plugin-sdk` | `craft-plugin-host`, with wire, UI and adapter | Reuse views, saved record preservation and event delivery. **No base** for per-author merge or `ShowEvent::{Visit, Reveal}`. | Medium |
| D88 · `TextRange`, `DataLink` and `tx.link_range` | `plugin-adapter`, `plugin-host`, `plugin-sdk` | `craft-plugin-adapter`, with wire, SDK and host | Reuse common node changes and transfer plumbing. **No base** for stable text ranges or host refresh of linked values. | Medium |
| D89 · `table.fork`, sheet lifecycle and row moves | `plugin-adapter`, `plugin-host`, `plugin-sdk` | `craft-plugin-adapter`, with SDK and host | Reuse transaction and snapshot patterns. **No base** for the table family and Job-only range forks. | Medium |
| D90 · PDF print facts, structure, marks and signing flow | `plugin-adapter`, `plugin-sdk` | `craft-plugin-adapter`, with wire scope registry and SDK | Reuse projections, typed transactions and checked actions. **No base** for PDF facts, structure operations, native marks or `Flow::Sign`. | Large |
| D91 · Text recognition and font resolution | `plugin-host`, `plugin-sdk`, `plugin-adapter` | `craft-plugin-compute`, with host, SDK and adapter | Reuse raster buffers and asset validation. **No base** for word recognition, font handles or session registration of `asset.font@1`. | Medium |
| D92 · `cx.edit_in(file_type, EditMode)` and host file handoff | `plugin-host`, `plugin-adapter`, `plugin-sdk`, `plugin-ui` | `craft-plugin-host`, with adapter, SDK and UI | Reuse guarded output and file watching patterns. **No base** for a host-managed external edit and reimport cycle. | Large |
| D93 · Colour layouts and ink channels | `plugin-sdk`, `plugin-host`, `plugin-wgpu` | `craft-plugin-wire`, with engine, compute and SDK | Reuse RGBA32F and colour conversions. **No base** for shared Lab, CMYK, gray and named spot layouts or ink paint. | Small |
| D94 · Typed macro stops and conditions, script tier deferred | `cli`, `plugin-sdk`, `plugin-host` | `craft-ext`, with wire and host dispatch | Reuse typed operations and app automation. **No base** in the kit for typed macro control. Keep Rhai after core. | Small |
| D95 · Generated offers and host lists | `cli`, `plugin-adapter`, `plugin-sdk` | `craft-ext`, with wire and adapter conformance | Reuse capability tests. **No base** for generated host lists and offer-file parity. | Small |
| D96 · Material sockets and `surface` shader interface | `plugin-wgpu`, `plugin-host`, `plugin-sdk` | `craft-plugin-compute`, with wire layouts, SDK and engine | Reuse shader validation, named layouts and render fallback patterns. **No base** for the material socket graph, `surface` or its flat fallback. | Medium |
| D97 · Sensitive writes and derived data lifecycle | `plugin-host`, `plugin-sdk`, `ext-manager` | `craft-plugin-host`, with wire scopes, SDK and UI | Reuse gate, consent and quotas. **No base** for sensitivity inheritance, clearing derived data or reviewed release. | Medium |
| D98 · Small family edits, transitions and UI actions | `plugin-adapter`, `plugin-host`, `plugin-sdk`, `plugin-ui` | `craft-plugin-adapter`, with host, compute, wire and UI | Reuse native actions, time conversion and render fixtures. **No base** for the cross-app contracts for protected ranges, aux still items and new-document destinations. | Small per operation |
| D99 · Remaining registry, dispatch, display and persistence fixes | `plugin-sdk`, `plugin-host`, `plugin-adapter`, `plugin-ui` | `craft-plugin-wire`, with host, SDK, adapter and UI | Reuse Hook, Job, Provider and view routing, preset assets and document edits. **No base** for `Connector { schema, pull }`. Generate eligible `batch@1` offers, apply preset and copy modes, and use `Target::{Screen, Print, Plot}` for display lists. | Small per fix, medium for the Connector |

## 3. Drop list

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `ext-core/src/catalogue.rs` | 360 | Park catalogue schemas and revocation feed. |
| `ext-core/src/catalogue/tests.rs` | 137 | Park catalogue tests with their schema. |
| `ext-core/src/lib.rs` | 22 | Leave the archive facade. API 4 has no ext-core facade. |
| `ext-core/src/palette.rs` | 216 | Use Craft UI theme tokens. Park marketplace theme schema. |
| `ext-core/src/palette/tests.rs` | 190 | Park the retired palette tests. |
| `ext-core/src/signature.rs` | 155 | Park Ed25519 catalogue signing and verification. |
| `ext-core/src/text.rs` | 124 | Use the one SDK locale and text path. Leave old listing validators with distribution. |
| `ext-core/src/tier.rs` | 88 | Park catalogue trust tiers. An entry's grant drives authority. |
| `ext-market/src/lib.rs` | 495 | Park fetch, signed snapshot, reporting and release lookup. |
| `ext-market/src/release.rs` | 56 | Park catalogue version choice. |
| `ext-market/src/tests.rs` | 347 | Park marketplace fixtures and tests. |
| `plugin-host/src/lifecycle/migrate.rs` | 174 | Drop pre-release store import and rebind. Use a fresh API 4 state root. |
| `plugin-host/tests/it/fixtures/shared-before-levels.rs` | 47 | Drop legacy shared-instance fixture and adjacent TOML and Wasm. |
| `plugin-host/tests/it/doc.rs` | 517 | Drop duplicate old typed-doc adapter tests. Port still-needed behaviours as common model and motion cases. |
| `plugin-sdk/src/doc.rs` | 600 | Drop the duplicate motion-shaped document API. |
| `plugin-sdk/src/doc/remote.rs` | 255 | Drop the translation wrapper. Motion wraps the common document model directly. |

The local store inside `craft-plugin-host` owns staged installation, activation records and leases.
Take the archive's `Bundle` readers and snapshot checks out of the store model. The engine owns `Package`,
an immutable verified view of the indexed bytes. The store holds an engine package and its lease
independently of management state. The engine receives only the package and its call authority and never
consults the store. Put the upstream store's atomic staging behaviour behind the new store API. Leave the
original upstream crates available to their current consumers.

Cut `plugin-host/src/lifecycle.rs` imports of `craft_ext_market::SNAPSHOT` and
`craft_ext_core::catalogue::{Revocation, Severity}`. Remove catalogue mtime, snapshot refresh,
`catalogue_disables`, report URL lookup and `plugin.report` from the API 4 lifecycle. The local gate still
revokes grants and suspends failing entries. Share package ID and version checks through wire and drop the
`ext-store` registry re-export. Park old management, catalog download and signed release code in the archive.
Use explicit API 4 workspace default members. Assert the dependency closure of each API 4 crate excludes
the two upstream `craft-ext-*` packages, the archive market and the launcher. The retained upstream graph
can still compile on its own.

Remove Discover, release selection, rollback-by-market, pre-release layout migration, consent import,
API 3 decoder branches, `ui_level` and `event_level` gates, bare-list panel replies and shared-instance
compatibility. Preserve the API 4 forward-compatibility rules for unknown records and optional UI items.
A legacy document keeps unavailable plugin state through its format's preservation seam. It never acquires
an API 4 activation automatically. A user can install a rebuilt artifact and explicitly replace a legacy
placement. Distinguish three operations in the [reader checks](research/persistence-review.md#reader-examples).

1. A native format migration upgrades an envelope under its owning library's version gate.
   Capture archived fields by original owner before projecting a typed model. Keep the original
   bytes through the first verified incompatible save. Do not replay legacy relinking.
2. A [placement upgrade](persistence.md#one-upgrade-plan) starts only with API 4 data.
   Replace the old interactive value-map dispatch with a checked host plan and bounded
   private converters. A previous installation or shared ID never suffices to change a pin.
3. An installation update changes eligibility for new uses. Retire the archived store
   importer. A developer reload, recovery scan or grant comparison cannot perform step 2.

For [foreign audio records](research/platform-review.md#foreign-records), prove old-reader refusal,
lossless inert saves, coverage, built-in parity and removal of every discovery and execution
route in the same candidate. Retire the old path without a compatibility switch. Keep the
[excluded workflows](needs/audio.md#4-the-rest-of-the-inventory) visible as capability losses.
Preservation can pass while replacement parity under RULES 2 remains blocked. Do not report
the host migration complete or release a cutover on a preservation receipt alone.

Keep catalogue and signing fixtures with their parked source. Rebuild guest fixture binaries from API 4
sources so pin and ABI checks can account for them. Keep the LUT asset and its attribution for a code-free
Asset test. Explicit in-app download eventually feeds the same verified install path as local files. The
download belongs to the host UI, with a user-selected package identity and expected digest. Leave catalogue
discovery, keys and launcher integration parked.

## 4. API 3 to API 4 for authors

This table uses the public API 3 names, including re-exports and helpers guest code could import. The source is
`crates/plugin-sdk/src` at the kit archive. The [kit audit](research/kit-audit.md) covers the runtime and adapter
types. [sdk.md](sdk.md) owns the author surface. Every code entry implements
`Entry { type Params; type Access; type Ext; }` and its kind trait. Processor contexts are `PlanCx`, `RunCx`,
`PrepareCx` and `Block`. Session entries use `CommandCx`, `ProviderCx`, `ViewCx`, `ToolCx`, `JobCx`, `HookCx`
and `ElementCx` over `SessionCx`.

API 3 used manifest API 3 and C ABI 1. Its `craft_plugin_abi`, `craft_plugin_alloc`,
`craft_plugin_free`, `craft_plugin_call` and native `craft_plugin_init` exports belong to that artifact.
An API 4 package declares its manifest and code contract separately. Validate both during package
verification. Reject a mismatched artifact before activation and direct its author to rebuild.

The author registers entries through the existing `Plugin` builder and `craft_plugin::export!(plugin)`. Builder
methods check the entry against its kind trait. `craft-ext build` runs the module's descriptor export once on the
author's machine, in the engine with no host call served. `craft_descriptor` follows `wire.descriptor` (1 MiB).
A module without that export supplies `[[static_entry]]` rows in `Craft.toml`. The build runs `craft-ext check` to validate
metadata against typed operations, permission ceilings and extension declarations. `craft-ext pack` writes the result to
`plugin.json`. Hosts, installers and `craft-ext inspect` use the packed manifest and never run code to describe it.
There is no runtime description phase.

| API 3 public item | Fate | API 4 author path |
|---|---|---|
| `prelude`, SDK root re-exports | Generalised | Import traits and contexts through `craft_plugin::prelude`. Enable family features such as `doc-motion` and `doc-scene` for typed document views and edits. |
| `Plugin::new` | Unchanged | Start one package builder. |
| `Plugin::effect`, `panel`, `panel_each`, `tool` | Generalised | `effect(id, entry)` takes a `Raster`. `panel(id, make)`, `inspector(id, make)` and `tool(id, make)` take constructors. A dialog uses `page(id, make)` and `.slot(PageSlot::Dialog)`. |
| `Plugin::command`, `command_on` | Generalised | `command(id, entry)` takes a `Command`. `.when(..)` replaces the selection predicate on `command_on`. `Command::run` takes `CommandCx` and `&Self::Params`. |
| `Plugin::on`, `every`, `hook`, `hook_files` | Replaced | Use `on`, `every` and `check` with the entry id first. Use `importer(id, make)` or `exporter(id, make)` for file work in the Job lane. |
| `Plugin::task` | Replaced | `job(id, make)` takes a constructor for a `Job`. `JobCx` handles checkpointed units, progress and cancellation. |
| `Plugin::icon`, `place`, `size`, `keys`, `help` | Replaced | Entry metadata and a typed slot preference on the entry itself. |
| `Plugin::menu`, `context`, `toolbar`, `options`, `shortcut` | Replaced | Entry slot requirements, typed parameter schema and advisory keybindings. |
| `Plugin::{contributions,dispatch}`, `Contributions::{event_level,check,check_settings,localise,warnings}` | Replaced | Build-time descriptor supplies the manifest metadata. The export macro owns dispatch and the descriptor export used by the build. |
| `Error`, `Result` | Generalised | Structured Error with a user-facing message and Result alias. |
| `export!`, `log!`, `LogLevel` | Generalised | Preserve Rust macro calls. Export API 4 ABI. Session logging keeps levels and entry identity. Compute details come from bounded diagnostics. |
| `abi::{HostFn,set_host,alloc_bytes,free_bytes,entry,Buffer}` and `Buffer::{copy_of,bytes,pixels}` | Replaced | SDK-owned shim and typed buffer views. `craft_call` uses `CraftCall` on Wasm and native. [engine.md](engine.md) owns the ABI. |
| `params!`, generated `IDS`, `params`, `read`; `options!`, `Options::{OPTIONS,from_id,id}`, `Param::choice_of` | Replaced | `#[derive(Params)]` and typed choices. Stable IDs and compiled type checks carry over. Context exposes evaluated typed values. |
| `typed::FromParam`, `typed::fits`, `Param::{load,fit,default_value}`, `EffectSpec::{defaults,check,check_bounded}` | Replaced | The derive emits schema and typed conversion. One wire validator checks runtime values and defaults. Legacy string coercions end. |
| `Param`, `ParamKind`, `When`, `Is`, `ChoiceItem`, `Value` | Generalised | Versioned wire parameter schema. Conditional predicates and stable choice IDs feed the host inspector. Custom editors use typed values. |
| `Param::{slider,percent,range,soft,log,integer,number_text,angle,checkbox,choice,int,point,point3,color,text,custom,gradient,curve,channels}` | Replaced | Derive attributes encode units, bounds, defaults, variants and presentation. Dynamic schema generation uses the same typed descriptors. |
| `Param::{layer,mask,file}`, `LayerParam::{image,image_at}`, `FileRef`, `FileKind` | Replaced | Declare typed input references and resolve them before compute. A serialized file value carries identity only. The host resolves a live broker grant before binding an input. |
| `Param::{hidden,button,visible_when,enabled_when,visible,enabled}`, `Is::holds` | Generalised | Derive emits visibility and enabled predicates. An explicit action binding replaces a button-valued parameter. |
| `Effect::{spec,layout,input,render,pass}` | Replaced | `Raster::plan` takes `PlanCx`, typed inputs and `Graph`. Registered kernels take `RunCx`. `Entry` and the builder supply static metadata. |
| `Effect::{controls,overlay,drag,button}`, `Press`, `ControlsReply` | Replaced | Use `ParamEditor` for `ui.param@1`, `interact@1` for editable effect controls and `Tool` for standalone pointer tools. Bind buttons to commands with arguments. |
| `Effect::migrate` | Generalised | The host maps whole lanes. `Migrate` converts one private channel per pure call. Revalidate the complete group before adoption. |
| `EffectSpec::{new,version,param,params,group,preset}`, `Preset` | Generalised | `Entry::Params` and builder metadata. An `asset.preset@1` packs TOML as `.craftpreset`. A payload has parameters, optional state and optional stages. Apply with `PresetMode::{Merge, Replace}`. |
| `EffectSpec::{time_dependent,reads,reads_other_frames,reads_scene,reads_aux,reads_masks,reads_param_history}`, `Read`, `ParamRef`, `GeometryKind`, `Read::profile`, `AppCap` | Replaced | Kind, family and operation requirements in the manifest. Named kind extensions use `type Ext = (Req<A>, Opt<B>)`. The plan carries explicit time and inputs. Binding checks the slot offer. |
| `EffectSpec::{identity_when,is_identity,shader,designer}`, `IdentityRule` | Generalised | Pass-through in `Graph`, declared package shader and a `ui.page@1` with `cx.open_page(page, Bind::Draft(draft.id()))` or `Bind::Placement(id)`. Show host-rendered `Preview` with `ui.preview(..)`. |
| `Cx::{new,f,px,bool,index,list,point,point3,color,gradient,text,curve,curves}` | Replaced | Context exposes derived parameters. Evaluated units come from the host. |
| `Cx::{padded,padded_sides,at,param_history,source_at,layer,layer_at,file,masks,mask_coverage,aux,scene,scene_at,layer_data,placement,placement_at}` | Replaced | Feed explicit resolved inputs into the graph. Declare `Coverage::{Selection, Mask}`, `input::Source::PreEffect` or `IdMatte` where offered. Move document calls to the Session. Bind placement values through `cx.data::<T>()` and blob ranges through `g.blob(name, range)`. |
| `Cx::{recall,remember,cancelled}` | Replaced | Host-owned graph cache and `feedback@1` history. Session code uses the scoped store. The host owns runtime budget and cancellation. |
| `RasterCx`, `TimeCx`, `FrameDesc`, `PixelAspect`, `WorkingSpace`, `Primaries`, `Transfer`, `Shutter` | Generalised | Raster metadata and optional motion time inputs. Preserve `WorkingSpace::of_srgb`. |
| `Pixel`, `PIXEL_BYTES`, `Rect::{of_size,width,height,is_empty,grown,clipped,union,intersection,contains}` | Generalised | Keep rectangle arithmetic. `Layout::Rgba32f` is the default. Accepted layouts may add `Cmyka32f`, `Lab32f`, `Gray32f` and `Spot(n)`. |
| `Frame::{whole,new,drawn,rows_mut,rows_in_place,rows,map,at}`, `Rows::{row,at}`, `Image::{pixels,at,sample}`, `Window::pixels`, `Rendered` | Generalised | Checked input and output views. Keep the row and sampling operations. Coverage is validated separately from extent. |
| `Pass`, `Layout::{whole_frame,pointwise,neighbourhood,padded,padded_sides,maps_input,ignores_input,gpu,passes}`, `applied_padding` | Replaced | Declare dependencies, reach and output layout in `Graph`. A full-screen fragment pass is core. Compute passes and storage buffers require `gpu-compute@1`. |
| `Aux::{plane,at}`, `Channel::{components,unique,read_bytes}`, `AuxDesc`, `Plane::{values,at}`, `PlaneDesc` | Generalised | Versioned auxiliary raster layouts. Preserve plane sampling on checked data. |
| `Plan::{new,scratch,buffer,texture,layer,source_at,pass,size_of,runs_on_cpu,check,validate}`, `PlanData`, `PlanImage`, `GpuTexture` | Generalised | `Graph` owns typed sources, nodes and scratch. Use explicit source times, `temporal.anchor(g, input, time)` and `Op::LayerAtlas` where offered. Dispatch follows checked bindings and the slot offer. |
| `PlanPass::{new,host,blur,box_blur,resample,blend_images,curves,convolve,warp,matrix,to_linear,to_srgb,transfer,brightness_curve,dither,light_alpha,dilate,erode,directional_blur,bilateral,noise,hsl_range,splat,flow}` | Generalised | Name a shader or kernel function explicitly, or a typed host graph node. Preserve the host operation math. |
| `PlanPass::{draw,src,aux,floats,uints,reach,aux_reach}`, `Draw::{vertices,indices,instances,count,depth,blend,cull,clear}`, `Blend`, `Cull` | Generalised | Typed declarations for region, inputs, draw layout and uniform buffers. Draws and depth use `draw@1`. |
| `HostKernel::{name,pointwise,check}`, `Dab::{new,tiles}`, `Measure`, `Encoding`, `Negatives`, `BlurShape`, `Filter`, `BlendMode::ALL`, `Taps`, `histogram`, `flow_levels` | Generalised | Registered graph nodes and deterministic author helpers. Bounds are enforced by the plan validator. |
| `Manifest::{parse,validate,effective_api,supports,is_data_only,has_wasm,native_file,can_choose_unsandboxed,mode,entry_file}`, `ManifestError`, `API`, `MANIFEST_FILE`, `native_target` | Replaced | `craft-ext` generates metadata from code and `Craft.toml`. Validators share the manifest schema, offer matching and target lookup. Keep the manifest filename. |
| Manifest `Entry`, `Contributes::is_empty`, `ContributedPreset`, `RunMode`, `Permission::{ALL,name,summary}` | Replaced | Module locations and versioned entry declarations are separate. Asset entries are first class. The host writes scoped consent text and offers qualified execution profiles. |
| `ABI`, `Call`, `CoreCall`, `RasterCall`, `Outcome`, `HostCall`, `CoreHostCall`, `DocHostCall`, `RasterHostCall`, `TimeReadsHostCall`, `SceneHostCall` | Replaced | Generated binary requests and replies by phase and registered operation. Rust authors call typed methods. |
| `Invoke`, `Trigger`, `KeyTarget`, `CommandSpec`, `Context`, `ICONS`, `is_chord` | Generalised | Invocation carries an origin, target and captured scope. Motion has typed key selection. Slot metadata owns icons and shortcuts. |
| `HookKind`, `HookReply`, `Timer` | Generalised | Typed event and time source, with phase-specific reply. Host owns advisory save warnings and export policy. |
| `Task::{args,progress}`, `TaskSpec`, `TaskStatus`, `TaskState` | Replaced | `Job::run` takes `JobCx` and typed arguments. `cx.checkpoint(&cursor)` commits a unit, and `cx.cursor::<T>()?` gives a resumed run its cursor. Decode failure stops the segment. Return `JobEnd::{Done, DoneWith(report), Partial(result)}`. |
| `doc_core::{Schema,KindSpec,Children,OpKind,PropSpec,Unit,PropType,TimeBase,Time,Seg,PropPath,Filter}` | Generalised | Published common document schema, typed IDs and property paths. Methods move with the schema types. |
| `doc_core::{NodeRef,Ref,DocValue,Key,NodeInfo}` | Generalised | Leased handles, typed properties, `DraftRef` and stable ids. Motion uses `Key { id, time, value, ease_in, ease_out, interpolation, roving, label }`. |
| `doc_core::{DocRead,DocInfo,read,CatalogueKind,CatalogueItem}` | Replaced | On a snapshot, `query.project::<T>()` returns `Page<T>` of plain values. `query.page()` returns leased handles. The offer and scoped action lookup expose entries and actions. |
| `doc_core::{DocOp,DocEdit,DocMade,edit}` | Replaced | Draft through a typed transaction. Use list edits such as `tx.set_many`, `tx.rows_write`, `tx.items_patch` and `tx.move_rows`. Use `cx.fix(label, \|tx\| ..)` for a staged finding fix. |
| `doc::{CompId,LayerId,Made,Ref,PropRef,PropPath,PropSeg,LayerKind,Interp,Ease,Key,DocValue,BezierPath,Marker}` | Removed | Re-express source against common nodes, motion and vector family types. Use typed handles and references. |
| `doc::{DocRead,DocInfo,CompInfo,LayerInfo,PropInfo,PropKeys,KeyRef,Selected,DocOp,DocMade,DocEdit,Edit,Done,edit,read,layers,selection,keys,own_effect}` | Removed | Delete the duplicate API and all its methods. Use snapshot reads and the transaction plus family helpers. |
| `doc_core::motion` kind constants, `family`, `schema`, `effect_props`, `comp_read`, `layer_read`, `comp_info`, `layer_info`, `value`, `motion_value`, `key`, `motion_key`, `KeyInfo`, `key_info`, `with_info` | Generalised | Typed motion feature over the common node/property registry. Generated schema replaces manual positional query assembly. |
| `motion::{new_layer,apply_effect,write_mask,add_mask,add_marker,rename,remove,parent,set_keys}` | Generalised | Typed motion transaction helpers and common node edits. Use `tx.keys_set`, `tx.keys_shift`, `tx.keys_scale`, `tx.keys_remove`, `tx.apply_fragment`, `tx.relink` and `tx.duplicate_tree(roots, CopyMode)` returning `IdMap`. |
| `motion::lower::{Nodes,Makes,Lowered,prop_text,prop_from_text,lower,prop_node}`, `Lowered::raise` | Replaced | Offer-generated codecs and app-specific transaction lowering. |
| `host::{call,log,info,notify,locale,command}` | Generalised | Typed session operations and scoped context. Raw call routing moves behind the SDK. Command access uses generated typed bindings. |
| `host::{read_file,write_file,list_files,pick_file}`, `Root`, `PickFile`, `FileErrorKind`, `FileError`, `ReadFailed::{of,other,from_reply}` | Replaced | Use `FileRef::read(range)`, `FileError::Changed`, explicit `FileRef::snapshot()` and `FolderRef::list(page)`. A saved `Location` resolves through `cx.location(name)` and its user grant. Stream output into a staged publication. |
| `host::{cache_get,cache_put,cache_has,cache_remove,data,set_data,remove_data}`, `Place`, adapter `DataBag` | Replaced | Use `cx.store(Scope::{User, Library, Project})` with `.cache()` or `.index()`. Use `tx.set_placement_data` and `cx.data::<T>()` for typed placement state, and `tx.placement_blob(placement, name)` for content written with `BlobWriter::write_page` then `finish`. `cx.blob(name)` returns a `Blob` with `read(range)` and `len`. |
| `host::{start,task,cancel,frame,audio}`, `FrameRequest`, `AudioRequest`, `AudioDesc`, `Audio`, `ParamsAt` | Generalised | Job progress and cancel events. `cx.pixels(target, RenderSpec { region, scale, isolate, trim })` and `cx.stats(target, StatSpec)` for session reads. Sample expressions through `expr.sample(times)`. Use `sound@1` with `sound.sound(g, source, window)` for audio inputs to pixel processors. The old sample type `Audio` is distinct from the new processor trait `Audio`. |
| `host::{form,show_panel,show_panel_for,close_panel,command_state,upload_image,remove_image,clipboard,set_clipboard}`, `ImageDesc` | Generalised | Typed slot, form, action state and image handles under one session gate. Plugin dialogs are `ui.page` in the `dialog` slot. Clipboard operations require the scoped grant. |
| `Panel::ui`, `Ui::{label,heading,weak,mono,error,caption,strong,title,text,button,button_enabled,checkbox,slider,number,number_in,text_edit,popup,color,separator,space,row,column,group,keyed,canvas,image,scroll,scroll_rows,collapsing,tabs,progress,tooltip,grid,drop_target,drag_source,list,list_with,table,icon_button,icon_button_enabled,toggle,radio,text_area,menu,context_menu,panel_menu,split,curve,gradient,gap,name,focus}` | Generalised | `View::ui(&mut self, ui, cx)` builds widgets through `Ui` and makes session calls through `ViewCx`. Stable keys identify retained widgets. |
| `Ui::{new,finish,reply,available,keys,frame,on,every,after,key,instance,toggled,list_events}`, `Topic`, `AppEvent::topic` | Generalised | Explicit subscriptions, event consumption and wake-driven redraw. Constructors and output framing are internal. |
| `Canvas::{line,bezier,rect,circle,text,polygon,image}`, `Menu::{item,item_enabled,check,separator,submenu}`, `Selection`, `Picked`, `ListOptions` | Generalised | Keyed display list and host widget operations. Selection survives incremental row updates. |
| `PanelSpec`, `PanelPlace`, `PanelSize`, `UiInput`, `View`, `PanelReply`, `PANEL_MENU`, `UI_LEVEL` | Replaced | View and slot schema, viewport geometry and revisioned event and diff messages. Drop level negotiation. |
| `UiEvent`, `UiEventKind`, `ListEvent`, `Key`, `Dropped`, `Drag`, `Pointer`, `Modifiers`, `PointerPhase`, `Widget`, `ListEdit`, `TextStyle`, `Span`, `Column`, `ColumnWidth`, `Item`, `MenuItem`, `Axis`, `Gap`, `Shape`, `Paint` | Generalised | Keyed tree, typed transfer/drop handles, complete pointer sequences and display-list paint. Preserve known widget semantics and unknown optional-item handling. |
| `Form::{new,field,check,defaults,answer,answer_over}` | Generalised | Host-built forms from typed parameter schema. Answers are staged and validated against the pending request. |
| `Tool::{icon,cursor,event}`, `ToolSpec`, `ToolEvent`, `ToolEventKind`, `Pen`, `Cursor`, `Space` | Generalised | A `Tool` uses `ToolCx` and `PointerEvent`, including `Hover` and `Tick`. `Hit { part }` names the part. `StrokeTarget` declares the layer, mask, channel or selection. `pick3d@1` is a host surface query. |
| `Overlay::{new,capped,in_space,space,paint,shape,line,circle,rectangle,text,handle,named,point,angle,radius,rect,custom}`, `Mark`, `Bind::params`, `Handle` | Generalised | Keep bounded display-list operations and typed parameter binding. Space IDs are scoped and transforms supplied by the host. |
| `Masks` via `MaskPath::{polyline,bezier}`, `MaskMode`, `BezierPath` | Generalised | Typed mask/path inputs with stable identity and explicit coverage. |
| `Scene::{NEAR,centred,project,view_projection}`, `Camera`, `Focus`, `Light`, `LightKind`, `LayerPlacement::apply` | Generalised | Scene projection and typed transforms move to the scene feature. |
| `Curve::{identity,new,at,lut}`, `check_points`, `parse_curves`, `curves_text`, `default_curves_text`, `Gradient::{new,sample,check,dropped_stops}` | Generalised | Keep curve and gradient algorithms. Text encoding leaves the author contract in favour of typed values. |
| `math::{exp2,exp,log2,ln,pow,sin,cos,sin_cos,atan2,hypot,smoothstep,lerp,saturate,srgb_to_linear,linear_to_srgb}`, `math::fast::{sin,cos,exp,exp2,ln}` | Unchanged | Keep deterministic math entry points and tests. |
| `Words::{new,get,text}`, `tr`, `ARG`, `localise` methods | Generalised | Keep translation keys and arguments. Bind locale to the Session and localize vendor-facing metadata through the host. |
| `PluginRef::{new,to_saved,parse_saved}`, `Saved::to_saved`, `ItemKind::missing_policy`, `MissingPolicy`, adapter `SavedRefs` | Replaced | Preserve the exact package identity, parameters, data, blob references and kind fallback in the typed payload of one native-slot `StoredPlacement` frame. `cx.data_state()` reports `DataState::{Fresh, Stale(StaleReason), Missing}`. The app preserves unknown records. |
| `typed::fits::{Number,Flag,Index,Int,Pick,Point,Point3,Colour,Text,Layer,Gradient,Curves}` and the lowercase check functions | Replaced | Generated type assertions and derive diagnostics. |
| `doc_core` schema helpers `Schema::{kind,add_props,covers}`, `KindSpec::prop`, `Children::allows`, `PropSpec::{new,writable,animatable}`, `Time::counts`, `DocInfo::answered_by`, `DocEdit::{new,step}` | Generalised | Registry-generated queries and properties, clock conversion and typed staging replace string constructors and positional checking. |
| `doc` helper methods `Made::{step,at}`, `PropPath::join`, `DocInfo::answered_by`, `DocMade::made_by`, `DocEdit::check`, `Edit::{new_layer,apply_effect,set,set_keys,add_keys,remove_keys,set_expression,set_marker,set_mask,rename,remove,parent,command}`, `Done::{layer,effect,command}` | Removed | Use the common model and `doc-motion`. Stage `ExpressionPlan { source, bindings, enabled }` on an existing property or `DraftRef`. Read with `expr.authored()`, `expr.evaluated(time)` or `expr.sample(times)`. |
| `motion` constants `FAMILY`, `PROJECT`, `COMP`, `LAYER`, `EFFECT`, `MASK`, `MARKER`, `EXPRESSION`, `FOLDER`, `FOOTAGE`, `SHAPE_GROUP`, `SHAPE_PATH`, `SHAPE_FILL`, `SHAPE_STROKE` | Generalised | Registry-generated family and node IDs. Only exposed family members enter the offer. |
| `Selection::{rows,set}`, `Item::{new,cells,icon,depth,open,weak,key}`, `ListEdit::is_off`, `Pointer::new` | Generalised | Builders emit keyed retained nodes and validated input state. |
| `UiEventKind::{ui_level,known_to_every_sdk}`, `ToolEventKind::ui_level` | Removed | API 4 validates against the offered widget and event contract. |
| Host `Limits` and SDK resource constants `MAX_*`, `MIN_*`, `LIST_WINDOW`, `DAB_TILE` | Replaced | Use the named defaults and ceilings in [limits.md](limits.md) and their wire constants. Keep fixed layout facts such as `AUX_BACKGROUND_DEPTH` and `CURVE_CHANNELS` with the layout. |

### Budgets and authority at the port boundary

- The engine uses `call.memory`, `call.work`, `call.elapsed`, `call.output` and `call.host_calls` by shape. Apply
  `memory.declared` (the shape default, with a ceiling of 4 GiB for Processors, Jobs and audio) and `memory.pool`
  (one quarter of RAM, at least 1 GiB and at most 16 GiB). GPU admission uses `device.step.alloc` (256 MiB per step by
  default) and `device.array` (64 MiB per storage array by default). [Limits](limits.md)
- A checkpoint commits its draft and eligible `job.cursor` (up to 1 MiB) together. The unit uses `job.unit`
  (256 MiB memory, 30 s work, 60 s elapsed, 64 MiB output per chunk and 256 host calls). All units in one run share one
  undo group. `job.calls` has no total cap. `job.elapsed` bounds every unit to 10 minutes including waits.
  The final unit can finish without a checkpoint. Cancel stops admission immediately and retains earlier
  commits for Keep or Undo. Resume requires a paused or interrupted run with an eligible checkpoint. Reopening starts no Job.
- A projection page uses `query.page.rows` (4,096 rows or 1 MiB). A handle page uses `query.page.handles`
  (512 handles). Fetching the next page releases the previous lease unless pinned. List edits count as one step
  under `draft.steps` (1,000 steps). The host reviews Apply All across finding alternatives.
- A placement value uses `placement.value` (16 MiB). Named blobs use `blob.page` (1 MiB) and `blob.bytes`
  (4 GiB per blob), with `data.document` (1 GiB of blobs per package per document by default, per item in a
  catalogue). The app uses a native mask for painted coverage. The gate checks package and installation for
  `common::OwnData` and `common::OwnFrames` in `type Access`. The latter reaches only bound inputs. The consent
  view describes these operations in plain words. Other placement edits and media reads need the usual grants.
- Read a picked regular file in place with `file.read` (4 MiB per read, with no cap on the file). The broker checks
  size, modification time and file identity against the handle's stamp. A changed source yields
  `FileError::Changed`. An explicit stable copy uses `file.snapshot` (512 MiB). A picked read-only content root uses
  `folder.page` (1,000 entries per page, with no total cap). The user saves or removes a `Location` per package and
  app profile. Recurring work starts by user action in the current session. A mirror can replace or delete only
  outputs in its write ledger.
- A streamed output uses `output.file` (no cap). The host checks `disk.reserve` (the smaller of 5 GiB and 5 % free)
  and shows count and estimated bytes in the review. `Publication` stages on the destination volume. The default
  `Publish::AllOrNone` requires [guarded recovery](permissions.md#output). Restore only verified unchanged
  targets. Block disputed outcomes. `Publish::PerItem` keeps completed whole items. Record each file outcome. A document transaction commits before file publication (D26).
- Network, local-service and device brokers are specified for a later phase. The core gate refuses them (D67, D69).
- Temporal planning uses `temporal.samples` (32 frames per request) in `temporal.window` (±10 s), plus
  `temporal.anchors` (4 frames per step anywhere in the clip). Use `temporal.atlas` (32 times of one layer)
  in `Op::LayerAtlas`. Analysis Jobs can read their own bound clip in order.

### Cookbook Blur

Blur has the shortest effect source in the reference corpus at 21 lines. Preserve its stable
`radius` ID, default, two-axis support and render-scale conversion. The host runs the same separable
blur graph for CPU and GPU. Use the validated kernel footprint for the input region and preserve the
original output extent.

API 3, `plugins/cookbook/src/blur.rs` at the app archive.

```rust
use craft_plugin::prelude::*;

params! {
    struct Settings {
        radius: f64 = slider("Radius", 8.0, 0.0..=200.0),
    }
}

pub struct Blur;

impl Effect for Blur {
    fn spec(&self) -> EffectSpec {
        EffectSpec::new("blur", "Blur", "Cookbook").params(Settings::params()).shader("")
    }

    fn layout(&self, cx: &Cx) -> Layout {
        let radius = (Settings::read(cx).radius * cx.scale) as f32;
        let plan = Plan::new().pass(PlanPass::blur(PlanImage::Source, PlanImage::Output, [radius; 2]));
        Layout::whole_frame().passes(plan)
    }
}
```

API 4, `plugins/cookbook/src/blur.rs`. The radius is in unscaled pixels in the inspector. Convert it
to render pixels once in `plan`. The graph validator checks the footprint against the requested
tile and declares the inputs before execution.

```rust
use craft_plugin::prelude::*;
use craft_plugin::raster::Source;

#[derive(Params)]
pub struct Settings {
    #[param(unit = Unit::Px, range = 0.0..=200.0, default = 8.0)]
    radius: f64,
}

pub struct Blur;

impl Entry for Blur {
    type Params = Settings;
    type Access = ();
    type Ext = ();
}

impl Raster for Blur {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let radius = cx.px(cx.params().radius);
        let input = g.read(inputs.source);
        g.output(g.blur(input, radius))
    }
}
```

### Cookbook Follow

Use one watched selection and a motion playback projection. The adapter takes them from the same
revision. A host without motion can still bind Blur. Follow asks to read the current selection only.

API 3, `plugins/cookbook/src/follow.rs` at the app archive.

```rust
use craft_plugin::doc_core::NodeRef;
use craft_plugin::prelude::*;

#[derive(Default)]
pub struct Follow {
    layers: Vec<NodeRef>,
    time: f64,
}

impl Panel for Follow {
    fn ui(&mut self, ui: &mut Ui) {
        if let Some(AppEvent::Selection { layers, .. }) = ui.on(Topic::Selection) {
            self.layers = layers.clone();
        }
        if let Some(AppEvent::Time { time, .. }) = ui.on(Topic::Time) {
            self.time = *time;
        }
        ui.label(&format!("{} layers selected at {:.2} s", self.layers.len(), self.time));
    }
}
```

In API 4, register a fresh `Follow` per mount. In `View::ui(&mut self, ui, cx)`, use
`cx.watch(Topic::Selection)` and `cx.watch(Topic::Time)` to request turns. Read the authorized selection and
playback projection from the same snapshot on mount and after an invalidation. Redraw from that snapshot.

### Cookbook Add Rig

Use two typed motion creates in one transaction. A reload, a rejected second create or a new document
revision drops the draft. The API 3 Rig panel remains a separate View in the full Cookbook port.

API 3, the command in archived `plugins/cookbook/src/nulls.rs`.

```rust
use craft_plugin::doc::LayerKind;
use craft_plugin::doc_core::{self, DocEdit, DocInfo, DocRead, NodeRef, motion};
use craft_plugin::prelude::*;

pub fn open_comp() -> Result<NodeRef> {
    match doc_core::read(vec![DocRead::Active])?.pop() {
        Some(DocInfo::Node(Some(comp))) => Ok(comp.node),
        _ => Err("open a composition first".into()),
    }
}

pub fn add_rig() -> Result<()> {
    let comp = open_comp()?;
    let mut edit = DocEdit::new("Add Rig");
    for name in ["Rig Root", "Rig Aim"] {
        edit.step(motion::new_layer(comp.into(), &LayerKind::Null, name));
    }
    doc_core::edit(edit)?;
    log!(info, "added a rig of two nulls");
    Ok(())
}
```

API 4, `plugins/cookbook/src/nulls.rs`. The command stages its work in the host transaction.
A successful reply allows publication after the host checks revision, binding and grant.

```rust
use craft_plugin::prelude::*;
use craft::app::effectcraft::layer;
use craft::doc::motion::{CompId, ReadActiveComposition};

pub struct AddRig;

impl Entry for AddRig {
    type Params = ();
    type Access = (ReadActiveComposition, layer::NewNullOp);
    type Ext = ();
}

impl Command for AddRig {
    fn run(&self, cx: &mut CommandCx<'_, Self>, _: &()) -> Result<()> {
        let doc = cx.doc();
        let active = doc.active()?.ok_or_else(|| Error::message("Open a composition first"))?;
        let comp = CompId::try_from(active)?;
        doc.edit("Add Rig", |tx| {
            for name in ["Rig Root", "Rig Aim"] {
                layer::new_null(tx, layer::NewNull { comp, name: name.into() })?;
            }
            Ok(())
        })
    }
}
```

The API 4 fixture `lib.rs` registers these ports together. The full Cookbook adds the other
entries through the same builder.

```rust
mod blur;
mod follow;
mod nulls;

use craft_plugin::prelude::*;

fn plugin() -> Plugin {
    Plugin::new()
        .effect("blur", blur::Blur)
        .panel("follow", follow::Follow::default)
        .command("add-rig", nulls::AddRig)
}

craft_plugin::export!(plugin);
```

Use the archived package id `org.craftkit.cookbook` and a new version in `Craft.toml`. Enable the SDK's `doc-motion`
and `app-effectcraft` features at the exact kit rev. Keep the names and Cookbook category in the entry metadata.
Blur's operation set needs no permission.
Follow's watch metadata requires `document.read` scoped to the selection and carries the motion clock
from the hosted view. Add Rig's typed context contributes `document.read` scoped to the active composition
and `document.edit` scoped to creating its null layers. In `Craft.toml`, set the per-entry reasons and
maximum scopes. Build validates the exported descriptor against those ceilings. Pack writes the manifest from that
validated descriptor.

## 5. Generalise the EffectCraft-shaped parts

| API 3 source | Common API 4 contract | Family contract | EffectCraft owns |
|---|---|---|---|
| `doc_core`, `doc`, `motion` | Typed projections, leased handles, scoped transactions and list edits | `motion` supplies ordered shape children, typed keys, markers, pins, fragments, remaps and relink. `expr.function@1` uses the host evaluator via its registered function contract. `vector` supplies paths and `scene` spatial types. | Keep native node ids, clocks, edit semantics and undo. Map `ExpressionPlan` reads and writes, validate bindings and keep the last baked value if a function is missing. |
| `Topic`, `AppEvent` | Selection, time and revision invalidations, document lifecycle and targeted watches | `motion` playback and key selection, `timeline` playhead/clip events and equivalent typed family projections | Map actual session changes, including same-count selection changes, into one snapshot per revision. |
| `Context` | Invocation source, slot, captured document, scoped target and selection | Typed contextual targets for motion layers, timeline clips, pages, nodes or viewports | Offer and resolve each concrete menu and viewport slot. A clicked target and the selection have distinct fields. |
| `Place`, `DataBag`, `SavedRefs` | Entry settings and a placement record with typed data and blob references | Motion and timeline data keyed by source time use a stamp with rendition, range and time map. | Serialize through native project state and undo. Split shares blobs. Trim, slip and move preserve validity. Source-keyed state can survive retime. Relink or upstream change makes results stale. |
| `RasterCx`, `TimeCx` | Call budget, typed params, target layout and resolved input handles | Raster region, origin, pixel aspect, colour and alpha. Motion and timeline time pairs, sample times and transforms stay optional. | Clock/rate/shutter conversion, input bounds in render space, adjustment semantics and quantization. |
| `ToolEvent`, `Space` | `PointerEvent` with hover, rest ticks, hit parts, named stroke target and revision | Named family coordinate spaces and keyed overlays | Screen/view/node transforms, snapping, tool priority and optional surface picking. |
| `ec.` prefix | Validated reverse-domain package IDs and qualified entry IDs. App-owned action IDs are registered by the offer. | Stable family names within the versioned registry | Preserve `ec.` built-in identifiers in documents and app commands. Remove the hard-coded prefix rule from kit validation. |
| Permission names and text | Per-entry grants in an app profile. `common::OwnData` and `common::OwnFrames` are declared and checked at the gate. | Name the actual read target: selected layers, clips or stories. | Resolve scope and render the host's consent lines. Include a separate scope for sensitive reads and writes. |

## 6. Port the 17 reference packages

Each name denotes `plugins/<name>/` in EffectCraft. Effort is a planning estimate in engineer-days
after the named kind, family or host service exists. Host implementation and app proof time are separate.
The table uses kind names from [spine Appendix A](00-spine.md#appendix-a-kind-names-version-1). Grant scopes describe
the maximum for the named entry, with
read and edit issued separately. UI-only settings, packaged assets and the processor's bound input are free.

| Package and source | API 4 entries and compute | Grants and UI | Effort | Decisions that change the port |
|---|---|---|---|---|
| `cookbook` · 756 Rust lines | Eight `raster.effect@1` entries. Tint, Blur and Glow use graph kernels. Posterize uses a full-screen fragment pass. Matte, Gamma, Edges and Spotlight use kernels. Add Rig `command@1`, Measure Brightness `job@1`, Pin `tool.pointer@1`, Cold `asset.preset@1` and the Rig, Follow and Meter panels. | Matte has a declared input. Measure needs scoped metadata and frames beyond any placement's bound inputs. Rig and Pin use scoped motion creates. Follow watches selection. Spotlight uses `interact@1`. | 4–6 engineer-days | D39 fragment pass, D58 resumable measurement, D71 rig and pins, D81 pointer events, D99 preset payload. |
| `curves` · 916 Rust lines | `raster.effect@1` with graph LUT and per-channel curves, a `ui.param@1` editor and a preset `ui.panel@1`. | The editor uses host-owned drafts. Preset actions use scoped placement reads and edits. | 2–3 engineer-days | D57 list edits for bulk placement applies, D99 Merge and Replace for presets. |
| `ember` · 1,829 Rust lines | `raster.effect@1`. Keep the particle math and sprite deposit. Declare masks, scene and source times. State uses `feedback@1` history with host checkpoints in the store. Use `gpu-compute@1` if the GPU path needs sort, bin or scan. | Bound inputs need no grant. Use `media.read` for other session media reads. Generated inspector. | 4–6 engineer-days | D65 durable checkpoints, D80 mask input, D83 simulation history and GPU primitives. |
| `forge-3d` · 753 Rust + 80 WGSL lines | `raster.effect@1` with `draw@1` for instanced mesh and depth. Ship Gem as `asset.mesh@1`. Composite with a fragment pass. | Packaged mesh needs no grant. Any picked mesh comes through a broker handle. | 3–4 engineer-days | D39 split draw and fragment, D63 picked files if offered, D83 mesh asset. |
| `generate` · 222 Rust lines | Three `raster.generator@1` entries. Field uses noise and matrix graph nodes. Ramp uses a row kernel. Dots uses a coverage and fill kernel. | No grants. Generated inspectors. | 1–2 engineer-days | No package-specific D57–D99 change. |
| `glide` · 1,555 Rust lines | `ui.panel@1` and five commands. Read selected key projections and apply adjacent-pair easing with `tx.motion()?.ease_many(&patches)` in one draft. | Scoped selected-key reads and edits. Keep keyed canvas, shortcuts and presets. | 3–5 engineer-days | D57 page and list edits, D71 stable typed keys and `anim@1`. |
| `halo` · 1,054 Rust + 232 WGSL lines | `raster.effect@1`. Port flare, occlusion and composite to a full-screen fragment pass. Keep the Rust reference renderer. | Assigned occluder is a declared input. Use `interact@1` for point and radius handles. | 2–3 engineer-days | D39 fragment port. |
| `lumen-glow` · 844 Rust lines | `raster.effect@1`. Keep graph transfer, brightness, resample pyramid, convolution, matrix, blend, dither and light alpha. | No grants. Generated keyframeable strength and radius. | 2–3 engineer-days | D62 host-tiled global kernels. Use this port's own artifact for any cross-host Lumen claim. It cannot substitute for E8. |
| `organiser` · 464 Rust lines | `ui.panel@1` with file-organization and duplicate commands. Use `tx.duplicate_tree(roots, CopyMode)` and its `IdMap` for nested copies. | Scoped project node reads and move, copy and remap edits. One undo per action. | 2–3 engineer-days | D57 paged project traversal, D71 deep duplication, D99 `CopyMode`. |
| `palette` · 589 Rust lines | `ui.panel@1` and an open command. Search offered actions and applicable entry and asset metadata. | The host owns recent files and runs the action the user chose under that action's authority. | 2–4 engineer-days | D95 offer-backed lists, D98 buttons can bind commands with arguments. |
| `plasma-beam` · 1,768 Rust lines | `raster.effect@1`. Resolve mask path and region. Keep the kernel for beam, glow and composite. | Bound masks need no grant. The two-point source mode uses `interact@1` handles. | 2–4 engineer-days | D80 explicit mask input, D81 hit parts. |
| `presets` · 471 Rust lines | `ui.panel@1` and `asset.preset@1` files. Use one preset payload and apply the stored animation fragment with a remap. | Scoped target reads and edits. Thumbnails are package resources. Preview and apply from the dock. | 2–3 engineer-days | D71 `tx.apply_fragment`, D99 `PresetMode::{Merge, Replace}`. |
| `pulse` · 445 Rust lines | `ui.panel@1`, analysis `job@1` and a controls `raster.effect@1` whose plan returns `g.passthrough()`. Chunk FFT and envelope reduction, then write keys with `tx.keys_set`. | Scoped audio and metadata reads, plus edit scope for new controls. `common::OwnData` covers later writes to its own controls. Show progress, cancel and resume. | 2–4 engineer-days | D57 list edits, D58 checkpointed analysis, D60 own parameters, D71 controls and keys. |
| `retro` · 1,010 Rust + 225 WGSL lines | Two `raster.effect@1` entries. Use fragment passes for CRT and Neon emission and composite. Use graph convolution where it matches the archived taps. Preserve custom blur reach and use `gpu-compute@1` for any pass that requires compute storage. | No grants. Keep the archived Rust renderers as oracles. | 3–4 engineer-days | D39 fragment core and compute extension. |
| `stroke` · 440 Rust lines | `raster.effect@1`. Pass mask coverage and host path samples into a tapered-stroke kernel and composite. | Bound mask needs no grant. Stable mask selector and generated inspector. | 1–2 engineer-days | D80 explicit mask input. |
| `timewarp` · 193 Rust lines | `raster.effect@1` with `temporal@1` and a declared `time_map`. Use nearest-source selection or matrix/blend, flow, warp and blend. | Time samples come from the bound source. Generated timing controls. | 2–3 engineer-days | D82 source-time map and bounded sampling. Prove reverse, trim and 200 % stretch in EffectCraft before FilmCraft. |
| `tracker` · 686 Rust lines | `raster.effect@1`, `ui.panel@1` and `job@1`. Checkpoint the frame search. Replace the layer data bag with typed track metadata and named, source-time-keyed sample blobs read in `plan`. | Declare `common::OwnFrames` and `common::OwnData` on the Job for bound footage and its own stabilizer. Other targets need scoped grants. Show progress, resume and stale status. The commit compares the starting and current source stamps. | 3–4 engineer-days | D58 checkpoints, D59 placement data and blobs, D60 own access, D61 source stamp, D82 ordered clip reads. |

For each port, rebuild the package at the kit pin and exercise its successful path and refusal path from the
installed app. Retain representative API 3 expected outputs where the semantics still match. Goldens
include meaningful nonidentity input, transparent edges and partial tiles. Check preview and export against
the same declared plan. Mark each eligible backend separately. For cross-app proofs build the package once
and record the identical digest in each app receipt.

## 7. EffectCraft adapter and cutover

This is a rewrite against the refreshed snapshot. The archive names below locate reusable behaviour. Put
shared mechanisms in their kit crate and wire the domain in `crates/plugin-adapter`. Every app uses its
own renderer, command registry, persistence and undo. Measure both adapter-only and total app-owned code.

| Archive source in `crates/plugin/src/` | Lines | Move to the kit | Retain in EffectCraft |
|---|---:|---|---|
| `lib.rs` | 23 | Shared public types come from kit crates. | Small adapter entry point. |
| `manage.rs` | 638 | Lifecycle, leases, activation, recovery, pending states and registration lifetime in host. | Start one registration generation and install owned descriptors. Map system actions to the app. |
| `effects.rs` | 1,148 | Parameter codecs, planning, staged outputs, failure status, coverage checks and dependency collection in host/compute. | Placed effects, map evaluated inputs, snapshot source reads and hand the renderer the plan or validated output. |
| `gate.rs` | 554 | Permission checks, nested typed operations, broker and unit budget policy in host. | Expose exact operations and resolve scope and args. Apply to a private native draft. Route file inputs through live broker grants before decode. |
| `panels.rs` | 1,218 | Queue proxies, tickets, reply ownership, retained views and gesture protocol in host/UI. | Register slots, publish revisioned app projections, bind focus, layout and redraw. |
| `forms.rs` | 58 | Pending form state and response validation in UI. | Own the parent window and modal routing. Host plugin dialogs as `ui.page` in the `dialog` slot. |
| `hooks.rs` | 192 | Hook driver, expiry, result validation and invocation accounting in host. | Map native lifecycle events and commit/export decisions. |
| `viewer.rs` | 236 | Tool state, capture lifecycle and overlay bounds in UI. | Project coordinates, snap, route pointer priority and overlay draw target. |
| `presets.rs` | 75 | Asset lookup, type checks and ownership in host. | Supply effect placement context and host application of a preset. |
| `data_only.rs` | 127 | Resource verification and generic Asset admission in engine/host. | Translate validated LUTs and presets to native registration. |
| `locale.rs` | 44 | Session locale, localized tokens and metadata in host/UI. | Offer current locale and send change events. |
| `stamp.rs` | 44 | Replace with immutable identities and explicit generation changes. | Advertise input revision from native media and render caches. |
| **Rust total** | **4,357** | Transfer responsibilities by seam. Reuse code where the invariant survives. | Count first app's document lowering and renderer integration in the budget. |
| `gate/census.tsv` | 494 rows | Generate coverage from exact registry descriptors. Preserve reviewed case evidence. | Define exposure and argument-specific policy at each app command registration. |

Use the D27 adapter line-count target in the [spine](00-spine.md) for handwritten, non-test Rust. Include document
mapping in that count and record other app changes separately. The estimates are 800 Rust lines for document
projection and lowering, 600 for raster and media, 450 for UI and viewer, 300 for lifecycle and slot bindings,
and 350 for persistence, export and error mapping. Count the old 1,538 document lines in the migration cost even
though they lived outside the adapter. Move schema validation, property codecs and transaction scaffolding to the
kit. Keep native operation semantics in the app. Record the measured count and any overage by seam in each host.

The audit's [498-file ledger](research/effectcraft-audit.md#complete-outside-file-ledger) assigns every
path to one of 36 numbered areas. Use this disposition for those areas. Read each ledger hunk against
the refreshed snapshot before porting. Keep upstream improvements and use archive tests as evidence.

| Areas and count | Disposition on the refreshed tree |
|---|---|
| 1, 3, 33, 36 · 54 files | Skip historical CI, signing and docs edits. Keep current upstream build and release controls. Move recurring plugin bench and validator cases from `xtask/src/bench/plugins.rs` and related fixtures into `craft-ext` and `craft-plugin-test`. |
| 2, 9, 11 · 34 files | Keep application entry points, native menus/settings, dialogs, clipboard and tablet boundary. Replace startup plug-in loading with one adapter registration path. Kit owns install/enable and current-generation state. |
| 4, 7, 8, 12, 25 · 75 files | Keep interchange policy, automation/script caller enforcement, native undo and domain edit lowering. In `crates/engine/src/docs{.rs,/edit.rs}`, move schema checks, reference/shape validation and staging plumbing to host/adapter. Keep node lookup, effect and keyframe semantics in EffectCraft. Port native end-to-end assertions. |
| 5, 6, 14, 19, 22, 23, 24 · 119 files | Keep built-ins, renderer, expressions, jobs, source dependencies, raster and colour pipeline. Port owned dynamic descriptors and layer/cache identity seams where missing. Move common plugin param/plan/coverage work and execution to kit. Keep fixture assertions for offset, feather and stretched time. |
| 10, 13, 21 · 25 files | Move reference encoding, missing-entry report policy and guarded hook outcomes into kit or craft-libs. Keep native project format edges, expression integration and all export destination/worker call sites. Preserve unsupported records losslessly. |
| 15, 16, 17 · 35 files | Move plugin-specific execution/warm/counter logic from `crates/gpu/src/fx_plugin.rs` and related files to compute. Keep EffectCraft device, encoder, textures, built-in effect scheduling and resident paths. Move generic parity tests, keep mixed-stack and actual device tests. |
| 18, 20, 34, 35 · 48 files | Remove superseded application effect helper/executable and API 3 examples at cutover. Use shared helper packaging after OS proof. Keep video/hardware helpers and current upstream signing. Port crash recovery and launch outcomes, skip archived deployment changes. |
| 26–32 · 108 files | Move shared view scheduling, painter, bindings, gesture handling and installed window into host/UI and shared Craft UI. Keep dock placement, workspace persistence, tool arbitration, modal hooks and viewer transforms. Use the existing UI fixtures to verify slot identity, keyboard/focus, missing panels and actual rendered widgets. |

The old archive added `crates/ui-egui/src/panels/plugin_view.rs` (1,045 lines), `plugin_store.rs`
(242) and `plugin_tools.rs` (199). Their generic view body, manager and capture logic belongs in
`craft-plugin-ui`. Their native dock anchor, theme/device hooks and input priority are host bindings.
`crates/engine/src/plugin_refs.rs` (264) supplies preserved-record and missing reports. Move generic
encoding into the kit and craft-libs bridge. Keep native project tree enumeration and document serialization.

| Upstream path and user capability | API 4 replacement and cutover proof |
|---|---|
| `crates/plugin/src/wasm.rs`, `crates/effects/src/plugin.rs`, and `effect.plugins.{list,load,install}` in `crates/engine/src/cmd/effect.rs` | Replace Wasm/WAT directory scanning, leaked global slots and loader routes with package verification, installed and eligible rows, and owned registration. Port scalar/point inputs, padding, temporal neighbors, layer inputs, parameter samples/key times, preview and error reporting to kinds and families. Prove adjacent-frame and fractional/stretched-time cases, typed inputs, and accurate failed output status. Remove the old execution path as one cutover. |
| `crates/engine/src/system/library.rs`, library settings and app startup scans | Replace local package list, preview, missing lookup, version selection and remove with the Plugins window and pinned installed metadata. Explicit user download passes verified bytes to the same install action. Preserve the installed list offline. Separate inert inspection from enabled sample rendering. Key results by exact digest, binding, input and live authority. Test the [24-frame pre-install case](research/delivery-review.md#which-old-behavior-needs-a-new-test). Neither an enabled preview nor file install proves parity with pre-install execution or discovery. Keep these gaps open. Updates and removal need no restart. Catalogue work stays parked. |
| `crates/helper-host` effect-specific paths and CLI helper discovery | Replace plugin loading with the qualified native helper. Keep diagnostics, bounded output, crash recovery and explicit retry. Preserve hardware video helpers under their own capability and packaging. |
| `crates/script`, `crates/engine/src/cmd/scripts.rs` and `crates/ui-egui/src/panels/scriptui_view.rs` | Capture installed script panels, lifecycle and slot identity in the prior binary. Require equivalent entries, hooks and forms before retiring these roles. Keep unattended scripts out of the candidate. Preserve user-run scripts, modal palettes, drawing and CLI automation as host features with their own authority. Prove a plugin cannot widen its scope through those routes. |
| `crates/expr`, `crates/automation`, `apps/effectcraft-cli` and desktop control | Use the native evaluator for authored and evaluated expression reads, sampled values and diagnostics. Bind `expr.function@1` through the host. Include evaluated dependency identities in the plan. Drive the same registration in desktop, headless, preview and export. Apply each caller's policy before invoking a typed command. |

Legacy binaries and installed extension folders produce a missing-placement reason. Before removing an
upstream route, exercise its replacement against applicable behaviour. Defer UI-dependent removals until
the proper proof exists. In local development isolate the API 4 profile and use a test registration on the
real render seam. The production cutover exposes a single execution path.

## 8. Regressions to write first

Use controlled fixtures and deterministic events. Start with the smallest test exercising the affected
public boundary. The table names the test to add or port before repairing that boundary. Verify allowed
cases in the same suite.

Use [engine.md](engine.md) as the single definition for all runtime-boundary copy counts in these proofs and budgets.

| API 3 defect and source | Test first | Fix and decisive assertion |
|---|---|---|
| Confirmed file parameter hole at the render boundary. See [kit audit §10.3](research/kit-audit.md#103-fifteen-defects-and-limits-to-fix). | `saved_file_value_cannot_authorize_media_read` in app `tests/it/gate.rs`. | A saved value carries no authority. Assert denial before open or decode and leave the downstream input unchanged. An authorized `FileRef::read(range)` succeeds on a picked regular file. A changed stamp fails with `FileError::Changed`. A revoked handle fails before I/O. |
| Dev-load grants manifest permissions. `plugin-host/src/lifecycle.rs:844–862`. | `dev_and_installed_entry_require_the_same_grant` in `host/tests/lifecycle.rs`. | Route both to the same staged install and enable transitions. Until approval no entry code runs. A widened rebuilt entry waits for a matching grant. |
| Permission union across a package. `ext-store/src/registry.rs:329–345,1138–1188`. | `sibling_entry_grants_never_combine` in `host/tests/gate.rs`. | Install one package with pure Blur and an editing Command. Blur activates with no prompt. The command's grant never reaches Blur or another View, app or profile. Revoke the command with work in flight and discard its draft. |
| Command params ignored. `plugin-adapter/src/access.rs:102`. | `resolved_command_args_control_access` in `host/tests/gate.rs`. | Compare the same action within and outside authorized scope. Authorize resolved typed inputs for each nested step, including draft-dependent refs. Assert unchanged document, history and events on denial. |
| `files.read` maps to write. `plugin-adapter/src/access.rs:36,106`. | `file_read_and_publication_use_distinct_handles` in `host/tests/files.rs`. | Admit a picked read with a read grant. Refuse writes and wrong-entry handles before I/O. Exercise separately granted destination publication. |
| Timed polling of tickets, queues, store, jobs and helper death. `tickets.rs`, `forward.rs`, `lifecycle.rs`, helper `native.rs`, CLI `dev.rs`. | `cancel_wakes_pending_call_without_a_poll`, `one_store_commit_wakes_each_subscriber` and `job_completion_wakes_view_once`. | Use deterministic barriers, manual deadlines and wake counts. Drive a reply, revoke, close and crash through events. Use store commit notifications with cross-process watching and generation reconciliation. |
| Process statics share authority or lifecycle. `locale.rs`, `kernels/gpu.rs`, `runtime/wasm.rs`, helper `launch.rs`. | `two_hosts_isolate_locale_device_and_shutdown`. | Mount two kit contexts with different locales and devices. Shut one down while the other works. Assert independent locale, cache state, budgets and helper ownership. |
| JSON per band and copied pixel staging. `runtime/wasm.rs:260–298`, helper stream, frame replies. | `buffer_bytes_do_not_enter_the_control_codec` and `invalid_tile_never_becomes_output` in `engine/tests/buffers.rs`. | API 3 already uses a byte payload for the main render. Replace JSON control and temp packing with bounded binary descriptors and typed buffers. Assert control byte count independent of pixel count and qualified copy counters. Reject malformed extents and partial replies before publication. |
| Whole pixels hashed per render. `plugin-host/src/plugin.rs:495–501`, app `stamp.rs`. | `render_cache_keys_resolve_without_scanning_pixels` in `compute/tests/cache.rs`. | Key by immutable input identities and generations plus digest, entry, time, region, quality and params. Vary returned content identity with the same size and verify a miss. Assert a cache lookup has no buffer read. |
| Invalid edit reply checked after mutation. `plugin-host/src/runtime/doc.rs:65–70`, app `docs/edit.rs:776–789`. | `invalid_second_create_keeps_history_and_events` in app `tests/it/docs.rs`. | Validate the entire draft and reply inside the transaction. Require the original revision at publish and exactly one native undo record after success. |
| Tasks lack checkpoint commits and run-wide undo. | Interrupt a resumed analysis and compare its output and undo with an uninterrupted run. | Each completed unit's draft and cursor agree. Explicit Resume gets fresh handles. Cancel offers the last checkpoint's result. Reopen executes nothing. |
| Tracker attaches results to a layer without a source stamp. | Split, trim, slip, move, retime and relink while a tracking Job runs. | Edits preserve or stale the record according to D61. A stale source stamp cannot publish. A split shares the blob. An unrelated edit does not invalidate a matching result. |
| The legacy draw and compute runner has no separate fragment offer. | Bind a fragment-only package and decline one requiring `gpu-compute@1` on a fragment-only host. | Fragment runs through the checked graph. Compute storage buffers and depth draws bind only with their respective extensions. |
| Silent pass-through on failure. App `effects.rs:838–851`, upstream `effects/src/plugin.rs`. | `failed_plugin_frame_blocks_final_output`. | Preview explains a missing or failed placement. Apply the kind's fallback policy. Final export surfaces a named reason and publishes no partial artifact on a blocking failure. |

## 9. Repository and branch mechanics

Use the current projectash worktrees and `plugin-system` project branches. Check exact tips against
[BASELINES.md](../redesign/BASELINES.md) before starting. The clean upstream commits and all archive refs
stay untouched. Read individual files with
`git -C plugins-craft-extensions show archive/pre-redesign-20261212:crates/plugin-sdk/src/lib.rs`.
Use `ls-tree` to enumerate files and `git diff archive/main-20261212...archive/pre-redesign-20261212` to
identify old app changes. Compare each hunk to its clean baseline and reimplement through current seams.
Avoid merging the archive or automatic projectash update against the historical `origin/plugins`.

Keep the ten API 4 crates in the existing kit repo. The baseline's old extension and store code stays
parked as upstream-owned code. Each app owns its adapter. Place the generic record, parameter/keyframe
and slot integration in the registered craft-libs worktree and keep craft-libs free of kit dependencies.
Use owned native views for adaptation. Verify one reviewed kit revision across the app, CLI,
helper, fixtures and every independently built guest and nested check. Inventory consumers before
reading pins. The [archived directories](research/delivery-review.md#what-the-archived-checker-missed)
show why a scan for direct declarations alone misses tests. Never point a project change at Storytold upstream as a write target.

For prepublication testing, first commit the kit step on its project branch and resolve its full local
object ID in an isolated consuming checkout. Use a scratch local Git origin or Cargo source override
outside the tracked repository. Confirm the tested resolved source and object in Cargo metadata. Label this local override evidence. Keep
tracked consumer kit dependencies with the project fork URL and the exact reviewed commit revision.
After authorized kit publication, resolve the lockfiles from the fork, remove overrides, [check all pins](tooling.md#pin)
and repeat targeted integration on that exact graph. Coordinate the shared
craft-libs pin first where required, then kit and consumers in dependency order. Publish only with the
owner's authorization, only to the registered forks. The launcher and catalogue can stay parked while
the apps prove local install and activation.

Bring code back in dependency order. Start with deterministic math, IDs, wire schema and validators.
Follow with SDK metadata, Package and Buffer, Wasmtime, activation and the gate. Introduce compute,
adapters, UI, other shapes and runtimes through proven app slices. Each numbered step leaves its touched
targets compiling and its named tests passing. No shape is offered to a user until the kit and real
adapter tests for it pass.

## 10. Ordered migration steps

Path keys below are `K` for the kit checkout, `EC` for EffectCraft, `FC` for FilmCraft,
`PC` for PhotoCraft and `L` for the shared library worktree. Proposed kit files live under
`K/crates/<target-crate>/`. Tests in this table are delivery gates. Names are new where the API 3
assertion needs a different boundary. Follow the [roadmap](roadmap.md) for prerequisites. Step numbers identify
the original port list. Run reader work in step 15 and trusted UI qualification in parallel with early kit work.
Bring the install and consent actions of step 23 forward before enabling an app entry. Complete the broader
panel binding after step 22. Begin the step 39 text proof after FilmCraft, independent of the remaining ports.

Start the pin, build and verification subset of step 33 with steps 1–8. Provide the runner
before the first code proof. After EC packages 1–4 and E8, carry the frozen file straight
to FilmCraft. Motion and expression work can proceed independently. After F5, prove the
[text pair](roadmap.md#the-text-pair) before further host rollout, including PhotoCraft.
Network, local-service and device access stay refused in the core.

| # | Goal | Files touched | Proof | Unblocks |
|---:|---|---|---|---|
| 1 | Establish active kit membership and exact baselines | K `Cargo.toml`, `Cargo.lock`, `crates/craft-plugin-wire/src/lib.rs` | `api4_dependency_closure_has_no_distribution`; targeted upstream core/store checks still pass. | Independent API 4 changes. |
| 2 | Bring over pure values, validators and math | K wire `src/{id,version,layout}.rs`, SDK `src/{math,curve,gradient}.rs` | `scalar_reference_vectors_match`; reject invalid IDs, overflowing layouts and nonfinite values. | Stable value types. |
| 3 | Register the nine shapes, first versioned kinds and operations, and limit constants | K wire `src/{kind,operation,offer}.rs`, [limits.md](limits.md) as reference | `generated_ids_and_schema_fingerprints_are_unique`; all bindings come from that registry. Check wire constants against the limits table. | Manifests, typed calls, budgets and offers. |
| 4 | Frame a bounded binary Call and Reply | K wire `src/{call,codec}.rs` | `call_codec_rejects_unknown_phase_and_bad_length`; round-trip golden vectors. | Same control protocol on each runtime. |
| 5 | Type-check builder registration and generate the descriptor export | K SDK `src/{lib,plugin,params}.rs`, derive implementation, test fixtures for Blur | `blur_radius_id_default_and_scale_match_archive`; compile-fail mismatch and wrong shape modifier cases. | Typed entries and a descriptor export for the engine to run in step 8. |
| 6 | Verify and write deterministic packages from validated manifest data | K engine `src/package.rs`, CLI `src/{pack,inspect}.rs` | `package_verifies_without_guest_execution`; reject duplicate/unsafe names, oversized entry data and digest mismatch. Pack the same fixture manifest twice and compare bytes. | One install input for apps and tools. Step 8 supplies code descriptors. |
| 7 | Check Buffer views before exposing memory | K engine `src/buffer.rs`, SDK `src/abi.rs` | `buffer_bytes_do_not_enter_the_control_codec`, `invalid_tile_never_becomes_output`; fixed layout spans and untouched out-of-region input. | First Wasm pixel pass. |
| 8 | Run, cancel and account for a desktop guest. Add build-time descriptor extraction. | K engine `src/{runtime,wasmtime,budget,cache}.rs`, CLI `src/{build,check,pack}.rs` | `same_digest_compiles_once_and_traps_are_isolated`; budget stop and isolated two-host ownership. Build runs the export once with no host call served. Invalid descriptors fail the build. Pack and inspect execute no code. Verify cancellation through unwind, recovered pool capacity, authenticated snapshots and compilation without a trusted disk cache (D115–116). | Measurable Processor calls and a packed fixture for install. |
| 9 | Stage and lease installed packages | K host `src/store.rs`, `tests/store.rs` | `install_is_atomic_off_and_preserves_live_lease`; crash/restart, concurrent readers and data-only install. | Installed rows and activation. |
| 10 | Bind entries against slot versions and extensions, then create per-entry grants | K host `src/{binding,grants,lifecycle}.rs` | `sibling_entry_grants_never_combine` checks both calls and retained memory. Repeat across documents, projections, narrower scopes and stale deliveries (D117). Test binding order and a missing required extension. Only verified continuity can carry the approved intersection. Preserve Off, suspension and refusals. | Mixed packages with independent entries. |
| 11 | Enforce typed scope, own data and own frames, and brokered range reads | K host `src/{gate,files}.rs`, adapter `src/access.rs` | `resolved_command_args_control_access`, `file_read_and_publication_use_distinct_handles`. Exercise identity change, revoked read and a lease used outside its scope. | Safe document and media input seams. |
| 12 | Use wake-driven Session and Job ownership | K host `src/{session,job,tickets,journal}.rs` | `cancel_wakes_pending_call_without_a_poll`, `one_store_commit_wakes_each_subscriber`, `late_reply_drops_after_close_or_revoke`. Exercise a Job checkpoint and explicit Resume. | Pending UI, cancellable Jobs and safe reload. |
| 13 | Draw an in-memory Rust probe through the real compositor | EC `crates/render/src/pipeline.rs`, FC `crates/render/src/lib.rs` clip and adjustment, K adapter `tests/raster.rs` | `incomplete_raster_driver_fails_app_proof`; asymmetric changed pixels, tile coverage, transform and actual export. | A driver test that detects pass-through. |
| 14 | Resolve raster inputs and graph at the real seam | K compute `src/{graph,kernels,cache}.rs` and EC raster adapter | `render_cache_keys_resolve_without_scanning_pixels` includes the authority-generation key, revoked fill and revoked warm delivery. For graph and custom entry paths test derived halos, matched fused work and transparent tiled parity. | Blur and Glow through the native CPU route. |
| 15 | Preserve unknown records before offering any level and round-trip an exact placement | L existing document/project preservation types; EC `crates/project/src/lib.rs`, adapter `src/persistence.rs`; K host data store | `unknown_disabled_and_wrong_digest_roundtrip` plus the [acceptance matrix](research/persistence-review.md#acceptance-matrix). Require the shared bounded slot-value codec and fallible owner inventory. Exercise reorder, copy, undo, autosave and recovery, independently reopen the staged writer result and refuse unsafe prior readers or ambiguous owners. | Install, apply, save and reopen safely. |
| 16 | Exercise the local lifecycle and positive render in EffectCraft | EC `crates/plugin-adapter/src/lib.rs`, engine `src/cmd/plugin.rs`, desktop and CLI startup; K CLI `src/dev.rs` | `unapproved_and_revoked_entries_never_render`, `dev_and_installed_entry_require_the_same_grant`, `saved_file_value_cannot_authorize_media_read`; Blur renders, undoes and reopens. | A complete first host slice at a pinned artifact. |
| 17 | Connect all output paths and the L1 headless runner | EC `crates/engine/src/{render_queue,output_guard}.rs`, `crates/export/src/pipeline.rs`, adapter `src/raster.rs` | `failed_plugin_frame_blocks_final_output`; GUI, headless, export worker and preview use the same driver, generation and digest. Drive `test --app` and `validate --app`. Reject a swapped plane after successful dispatch. Recover a sidecar after interrupted handoff. | Candidate L1 evidence. Require E8, paired promotion and [target qualification](roadmap.md#evidence-required-to-advance) for a public shared offer. |
| 18 | Port GPU graph execution and device admission | K compute `src/{gpu,program,fuse}.rs`, built-in shader files; EC `crates/gpu/src/{context,fx_plugin}.rs` | `graph_cpu_and_gpu_agree_on_odd_tiles`; hardware required on the device lane. Check declared pools, copy counters and mixed stacks. | GPU execution in EffectCraft. |
| 19 | Prove paired coverage, then the separate Lumen Glow port | K paired graph and kernel fixtures, EC render tests, then EC `plugins/lumen-glow/src/{lib,gpu}.rs`, `Craft.toml` | Compare each E8 entry against coverage controls. For the separate port use `lumen_glow_installed_preview_matches_export` with an independent pyramid, alpha, halo and edge reference. | Freeze only the [paired coverage entries](roadmap.md#what-the-video-comparison-must-show) after E8. The port has its own digest and oracle. |
| 20 | Bring over common node reads, the motion family and expression reads | K wire `src/document.rs`, SDK `src/motion.rs`, host `src/document.rs`; EC adapter `src/document.rs` and evaluator | `selection_snapshot_carries_actual_ids_and_time`; same-count changes, paged read scope, typed keys, and authored/evaluated/sampled expressions. | Early D57, D70 and D71 reads for EffectCraft. |
| 21 | Stage a native transaction, then port Add Rig and prove expression edits | K adapter `src/undo.rs`, host `src/transaction.rs`; EC native batch, adapter, Cookbook Rig and expression evaluator | `invalid_second_create_keeps_history_and_events`; list key edits, expressions on a `DraftRef`, baked fallback and diagnostics for missing functions, and one undo after success. | EffectCraft motion and expressions, including `expr.function@1`. |
| 22 | Bind retained views to Craft UI and port Follow | K UI `src/{view,painter,slots}.rs`; L Craft UI slots; EC dock and `plugins/cookbook/src/follow.rs` | `idle_view_has_zero_calls_and_stale_reply_cannot_remount`; keyed pointer, keyboard and restored pane with replacement recovery. Exercise a `ui.page` bound to a draft. Restage a panel and reject Apply for the old revision. | Other panels and editor bindings. |
| 23 | Land the Plugins window and consent actions | K UI `src/{plugins_window,consent}.rs`; EC window and file install binding | `install_and_enable_are_distinct_window_actions`; mixed-kind app offer, live revoke and disabled startup. Withhold candidates with disjoint sink proofs. | EffectCraft's local install and consent flow. |
| 24 | Bind the frozen E8 coverage artifact in FilmCraft and later PhotoCraft | FC and PC `crates/plugin-adapter/src/{lib,raster,persistence}.rs`, current clip/smart-filter pipeline tests | F5 compares EC and FC. After step 39 add `same_glow_digest_changed_expected_pixels_in_three_hosts`. Check origins, unavailable digest, reopen and export per host. | Paired spatial contract and second-host adapter count independent of the third proof. |
| 25 | Connect core fragment shaders, `gpu-compute@1` and `draw@1` | K compute `src/{shader,guard,draw}.rs`; EC `crates/gpu/src/fx_plugin.rs`, Cookbook Posterize | `same_shader_matches_oracle_on_hardware_and_software`; bind a fragment-only offer and exercise refusal for compute or draw when absent. | Forge, Halo, Retro. |
| 26 | Qualify tools and animated raster inputs | K UI `src/{canvas,tools}.rs`, wire raster/motion layouts; EC viewer and render host reads | `capture_cancels_on_revision_change`; `planned_temporal_and_mask_inputs_match_native` with 200% stretch, half scale and feathers. | Beam, Stroke, Ember and Time Warp. |
| 27 | Port the remaining Cookbook entries | EC `plugins/cookbook/src`, `Craft.toml` | `cookbook_binds_and_grants_each_entry`; exercise each role and a refused matte dependency. | Full mixed package. |
| 28 | Port the three Generate entries | EC `plugins/generate/src`, `Craft.toml` | `generators_cover_requested_regions_without_source`; preserve alpha, bounds and odd-tile origins. | No-input graph and kernel dispatch. |
| 29 | Port one advanced raster package per change | EC `plugins/{ember,forge-3d,halo,plasma-beam,retro,stroke,timewarp}/src` | `reference_raster_matrix` per artifact; seek, masks, occlusion, padding and backend oracles. | Temporal and shader cross-app proofs. |
| 30 | Port one panel package per change | EC `plugins/{curves,glide,presets}/src`; K UI parameter binding and Asset registration | `curves_and_glide_keep_key_targets_and_undo`, `animated_preset_reopens_at_original_offset`. | Bidirectional editing and code-free assets. |
| 31 | Port one document utility per change | EC `plugins/{organiser,palette}/src`, adapter action registry | `copy_remaps_nested_refs_without_touching_originals`, `palette_activates_only_authorized_action`. | Deep edits and native action discovery. |
| 32 | Port one media Job package per change | K host Job driver, placement store and compute audio service; EC `plugins/{pulse,tracker}/src` | `cancelled_analysis_never_commits_late_keys`; known audio band, tracked shift, interruption at a checkpoint, explicit Resume and stale stamp refusal. | Planned coverage of all 17 reference packages. |
| 33 | Finish author fixtures and CLI conformance | K test `src/{host,fixture,validator}.rs`, CLI `src/{new,check,build,dev,run,pin}.rs` | `new_build_test_pack_inspect_dev_at_one_rev`; compare the packed `plugin.json` with the checked build descriptor, deny API 3 artifacts, exercise Asset packaging and bench known digest. Compare a mid-segment replay and a real resume separately. Check trial feature subsets if O13 proceeds. | Supported author loop and reproducible receipts. |
| 34 | Qualify the browser runtime and pinned Wasmtime fuel replay | K engine browser worker and Wasmtime replay profiles, host scheduler tests and worker transport | `same_package_browser_and_replay_match_frame_oracle` compares finite outputs and verifies recorded fuel and copy-on-write identity. Exercise worker loss, quota, offline and tab cases. Reject unsupported binding features and prevent replay from becoming a live fallback. | Browser offer and deterministic replay. |
| 35 | Qualify the native helper one OS at a time | K helper `src/{native,launch,wire,sandbox}.rs` and platform modules; engine `src/helper.rs` | `native_helper_capability_and_budget_matrix`; crash teardown, stale shared buffer and containment fixtures from the packaged app. | Optional native bindings on qualified OSes. |
| 36 | Add host-directed download to verified install | K UI Plugins window, host `src/store.rs`, engine verifier; EC download action binding | `download_and_file_install_share_digest_and_consent`; cancel and mismatch leave no installed entry. | Library install replacement. |
| 37 | Preserve host script features and close plugin routes to them | EC script entry routes, UI script dock, typed host action and macro dispatch | Exercise explicit user-run scripts and typed macro conditions. Prove plugin calls cannot acquire script authority. The script tier stays after core. | Safe core cutover with native automation. |
| 38 | Remove the superseded EffectCraft execution paths | EC `crates/plugin`, old renderer registry, startup scans, library/settings routes and effect-only helper hooks | `app_registers_one_plugin_system`; old documents preserve unavailable data, all replacement capability receipts pass, video helper remains available. | Clean EffectCraft release candidate. |
| 39 | Prove the `text.checker` rollout | WordCraft and DesignCraft read and proposal adapter paths; K test Provider fixtures | `same_text_checker_digest_proposes_and_accepts_in_two_hosts`; dismiss leaves unchanged, accept uses one undo. Reject a clipped word and a stale lazy fix. Prove record preservation before levels and the headless runner at the first code-running level. Use registered writable forks when authorized. | Reused non-raster shape and gate. |
| 40 | Qualify offers and purge prior systems host by host | Host `crates/plugin-adapter`, `offers/<app>.<target>.json`, affected native seams and shared conformance | `offer_matches_real_host_and_removed_routes_have_receipts` per app. Repeat for each kind in that app's rollout. | Suite coverage without a flag day. |

Steps 29–32 are repeatable units. Within each row, use the listed package order. Each change carries one
package, its directly required adapter wiring and its named proof. In step 24, qualify FilmCraft first, then
PhotoCraft against the same existing file. In step 40, each host first proves it keeps unknown records. Qualify file
install and Assets, then the bindings its offer supports. A host may reach L2 without L1. It supplies the headless
runner at its first code-running level. At L1 every output path uses the same driver.

Run targeted `cargo check -p <crate> --all-targets`, Clippy with warnings denied, relevant
`cargo nextest run -p <crate> <filter>` and formatting on each merged step. Run actual app proofs where
required by the step. An archive CI result or a test fixture that silently skips a backend earns no receipt.
Keep the known cryptomatte failures and EXR contention race visible in the same baseline comparison.
Qualify against fixed tests and actual hardware. Each stage uses the [proof record](roadmap.md#evidence-required-to-advance)
and its [caller tests](roadmap.md#cases-the-caller-must-exercise) in the owning evidence log. Update `STATUS.md` when a unit lands.

## 11. Risks and containment

| Risk | Containment |
|---|---|
| API 4 accumulates a second protocol or permission source | Generate schema and lookup from wire. Deny wrong ABI at package verification. Test Cargo dependency and operation coverage. |
| Feature or output disappears during purge | Assign each retired entry point a replacement receipt. Exercise preview, export, recovery and old-document read/write before removing that route. Keep the previous binary separate until every displaced script role has replacement evidence. |
| A package passes in one host because that adapter supplied extra privileges | Keep one package digest, per-app entry grants and distinct offers. Test unsupported entries, device and grant differences in each real host. |
| The new environment regresses raster quality or CPU/GPU latency | Test mathematical and image invariants before speed. Measure copy counts as defined in [engine.md](engine.md), p50/p95, memory and cache reuse for cold and warm, clipped and full-frame, preview and export. Record backend and costs separately. |
| App-thread stalls and stale work survive the new Session | Use wake and deadline outcomes, immutable snapshots, revocable leases and typed checked publication. Test cancellation, document switch and restart under in-flight work. |
| Same-media identity differs across hosts or an old generation publishes output | Use explicit producer generation and region identity. Specify quality, colour and source times in the plan. Partition by authority generation and reject a stale generation at cache lookup, fill and ordered sink handoff. |
| Native enablement gets ahead of platform containment | Gate it by a packaged OS receipt. Session, graph and Wasm work can ship while an OS remains ineligible. |
| Catalogue, storefront or signing work re-enters core through local install | Verify dependency closure and offline install. The download passes verified bytes into install and has no activation or grant authority. |
| A small adapter conceals large duplicate glue in the host | Count handwritten native seams and app-specific changes across all app crates. Move a common mechanism once its contract passes in two apps. |
| Branch divergence unpins an app or rebuilds the proof artifact | Test the full resolved Git IDs and exact artifact digest. Verify the archived and clean refs before landing. Use one coordinated kit/app cutover. |

## Open

1. Which representative browser workloads fit `package.member` (256 MiB per file) and `memory.pool.web` (1 GiB) on
   each supported engine?
2. Which macOS and Windows containment mechanism passes the packaged-app proof for the native helper?
3. Which EffectCraft library catalog sources and installed script extension behaviours have active users and need
   acceptance fixtures for removal?
4. Which FilmCraft and PhotoCraft placement colour and coverage differences must be represented explicitly in their
   first raster offers?

## Spine change requests

None open. D2 and spine §2 keep the derive implementation private to the SDK. Spine §12 gives the permission count.
D7 assigns the copy count definition to [engine.md](engine.md).
