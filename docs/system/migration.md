# Migrate the Craft plugin system to API 4

12 December 2026 · Implementation plan

## 1. Starting state

The [spine](00-spine.md) defines API 4. Use the old implementation as source material. Keep its tested
mechanisms where the contract still fits. Bring them into the current upstream tree one dependency at a time.

| Repository | Clean starting point | Archive evidence |
|---|---|---|
| `plugins-craft-extensions` | `7c9c70be34e13d9c14508b7bc746feee00eecd9f`, upstream `ext-core` and `ext-store` | `68bd8c3e27f517fb432c9d9da2d6b9fc75b38d95`, 11 crates, about 32,600 non-test lines. Six runtime and adapter crates account for 24,229. |
| `plugins-effectcraft` | `c365cc90aa69966e73eee78e0e95263078dd5b40`, upstream Wasm loader, Plug-in Library, scripting | `fd39adc293340429a4c176f92d5149ff43e3ce28`, 4,357 adapter Rust lines and 494 policy rows. 498 other changed files outside the adapter and plugin directories, +28,631 / −9,849 against `archive/main-20261212`. |
| `plugins-effectcraft/plugins` | Port the examples from the app archive | 17 Wasm packages, 13,995 Rust lines and 537 standalone WGSL lines. 22 production effects, 10 panels, seven commands, three jobs and a standalone tool in API 3 terms. |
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
| `plugin-sdk/src/saved.rs` | 164 | Keep missing policy. Replace legacy parsing with placement records keyed by exact digest and version. |
| `ext-core/src/id.rs` | 195 | Keep namespace validation. Use one PackageId validator for manifest and CLI. |
| `ext-core/src/version.rs` | 192 | Keep tested version parsing where applicable. Route ranges through one validator. |

Add binary message codec, shapes and kinds, operation registry, offer schema, checked layouts and canonical manifest
schema.

### `craft-plugin`

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `plugin-sdk/src/lib.rs` | 109 | Port root exports, prelude, log and export macros. Generate the API 4 symbols. |
| `plugin-sdk/src/abi.rs` | 263 | Port allocator and dispatch. Replace wire encoding and buffer layout checks. |
| `plugin-sdk/src/plugin.rs` | 811 | Keep builder composition. Rewrite as typed entry registration and phase dispatch. |
| `plugin-sdk/src/effect.rs` | 474 | Keep pixel helpers and raster ergonomics. Replace Cx, Layout and implicit render reads. |
| `plugin-sdk/src/options.rs` | 58 | Port typed option declarations into Params derive and generated inspectors. |
| `plugin-sdk/src/typed.rs` | 771 | Keep type checking and stable param IDs. Port macro authoring into the derive. |
| `plugin-sdk/src/host.rs` | 171 | Keep session call ergonomics. Replace paths and ambient authority with typed calls and handles. |
| `plugin-sdk/src/ui.rs` | 1248 | Keep immediate-style Ui and Canvas builders. Port keys, events and image references. |
| `plugin-sdk/src/viewer.rs` | 312 | Keep overlay builders, marks and bindings. Put shared declarations in wire and port ToolEvent. |
| `plugin-sdk/src/doc_core/motion.rs` | 632 | Port typed motion wrappers into the motion feature. Derive them from the common model. |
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
| `plugin-host/src/runtime/mod.rs` | 446 | Keep instance pooling and accounting. Replace the call-kind switch with Call, Budget and authority context. |
| `plugin-host/src/runtime/wasm.rs` | 494 | Keep epoch interruption and memory accounting. Rewrite copies and host-call routing. |
| `plugin-host/src/runtime/helper.rs` | 485 | Keep crash accounting and teardown policy. Replace stream bulk payloads and global spawner state. |
| `plugin-host/src/runtime/pixels.rs` | 74 | Replace the byte marshaler with checked typed Buffer layouts. |
| `plugin-helper/src/wasm_cache.rs` | 311 | Keep integrity checks for compiled code. Key by engine, target and digest. Runtime metadata comes from the verified `plugin.json`. |
| `plugin-host/src/measure.rs` | 122 | Keep per-call accounting. Put plan and GPU counters in compute. |
| `plugin-host/tests/it/failures.rs` | 288 | Port trap, deadline and memory failure assertions to the portable runtime suite. |
| `plugin-host/tests/it/package.rs` | 291 | Port package validation and archive bounds assertions. |

Add immutable Package and content index, runtime trait, Buffer validation, browser worker and wasmi replay.

### `craft-plugin-host`

| Archive path under `crates/` | Lines | Disposition |
|---|---:|---|
| `plugin-host/src/lib.rs` | 69 | Replace API 3 crate exports and the external registry alias with kinds and store APIs. |
| `plugin-host/src/app.rs` | 49 | Port offer admission and parameter evaluation. Adapter traits move to craft-plugin-adapter. |
| `plugin-host/src/host.rs` | 379 | Port call routing and session capability definitions. Abstract app bindings and keep no-op hosts in tests. |
| `plugin-host/src/cache.rs` | 164 | Keep bounded byte cache and generation tests. Scope to authority context. |
| `plugin-host/src/data.rs` | 68 | Keep quota checks. Scope settings and document data by entry. |
| `plugin-host/src/doc_check.rs` | 246 | Keep schema checks. Validate outputs inside the private transaction before publication. |
| `plugin-host/src/files.rs` | 10 | Port protected path rules to the broker. |
| `plugin-host/src/forward.rs` | 381 | Keep reply ownership checks. Port queue and lanes to wake-driven Sessions. |
| `plugin-host/src/idle.rs` | 96 | Keep ordered and coalesced timer scheduling. Drive from a deadline queue. |
| `plugin-host/src/journal.rs` | 155 | Keep bounded log storage. Scope by profile, app and entry. |
| `plugin-host/src/lifecycle.rs` | 939 | Rewrite activation around binding, grants and registration. Engine receives verified Package and Budget. |
| `plugin-host/src/locale.rs` | 51 | Keep locale resolution. Replace the global locale with Session-owned data. |
| `plugin-host/src/runtime/doc.rs` | 71 | Port read and edit routing to the single gate and private draft. |
| `plugin-host/src/runtime/gate.rs` | 152 | Rewrite checks against operation registry, resolved args and entry scope. |
| `plugin-host/src/runtime/serve.rs` | 729 | Keep descriptor-safe opens where supported. Split broker, gate and driver dispatch. |
| `plugin-host/src/runtime/tasks.rs` | 242 | Keep bounded progress and cancellation semantics. Port to Job lanes and completion events. |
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
| `plugin-host/src/plugin.rs` | 1238 | Extract tiling and plan execution. Move load and call mechanics to engine and driver policy to host. Discard whole-pixel hashing and rollback copies. |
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
| `plugin-wgpu/src/run.rs` | 230 | Port dispatch, typed uniforms and retained scratch. |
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
| `plugin-adapter/src/data.rs` | 119 | Keep quota tests. Replace duplicate document codecs with the common record schema. |
| `plugin-adapter/src/guarded.rs` | 58 | Port save and export outcome routing. |
| `plugin-adapter/src/saved.rs` | 111 | Keep missing-reference round-trip cases. Adopt the one placement record. |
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
| `cli/src/pin.rs` | 337 | Keep full Git revisions and workspace/lockfile consistency checks. |
| `cli/src/render.rs` | 234 | Keep render and bench workloads. Expose fixture rendering under test tooling. |
| `cli/src/store.rs` | 496 | Port the local install, list, enable and disable paths to the host store. Remove the index command family. |
| `cli/templates/gpu-effect.rs` | 72 | Port to graph and shader sample passes. |
| `cli/templates/panel.rs` | 72 | Port to a keyed view declared in a slot. |
| `cli/templates/task.rs` | 87 | Port to a Job with progress and completion. |
| `cli/templates/tool.rs` | 54 | Port to viewport tool and pointer stream. |
| `cli/tests/it/main.rs` | 893 | Port end-to-end author loop and pin assertions. Retire signing and legacy cases. |

Add inspect, test and validate paths and cross-host receipts. Inspect reads the verified manifest without executing
code.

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
placement. The entry's own versioned state migration is a pure API 4 operation.

Keep catalogue and signing fixtures with their parked source. Rebuild guest fixture binaries from API 4
sources so pin and ABI checks can account for them. Keep the LUT asset and its attribution for a code-free
Asset test. Explicit in-app download eventually feeds the same verified install path as local files. The
download belongs to the host UI, with a user-selected package identity and expected digest. Leave catalogue
discovery, keys and launcher integration parked.

## 4. API 3 to API 4 for authors

This table uses the public API 3 names, including re-exports and helpers guest code could import. The source is
`crates/plugin-sdk/src` at the kit archive. Methods on the same type share a row where they move together. Rust names in
the examples are the proposed spelling for this migration. The spine fixes the architectural contract. Lock the
signatures with the author fixtures before porting the examples.

API 3 used manifest API 3 and C ABI 1. Its `craft_plugin_abi`, `craft_plugin_alloc`,
`craft_plugin_free`, `craft_plugin_call` and native `craft_plugin_init` exports belong to that artifact.
An API 4 package declares its manifest and code contract separately. Validate both during package
verification. Reject a mismatched artifact before activation and direct its author to rebuild.

The author registers entries through the existing `Plugin` builder and `craft_plugin::export!(plugin)`. Builder
methods check the entry against its kind trait. `craft-ext build` runs the module's descriptor export once on the
author's machine, in the engine with no host call served. The build runs `craft-ext check` to validate the descriptor
against its typed operations, permission ceilings and extension declarations. `craft-ext pack` writes the result to
`plugin.json`. Hosts, installers and `craft-ext inspect` use the packed manifest and never run code to describe it.
There is no runtime description phase.

| API 3 public item | Fate | API 4 author path |
|---|---|---|
| `prelude`, SDK root re-exports | Generalised | Common imports, with separate `raster`, `motion`, `scene` and other family features. Generated wire access sits under `wire` for tools. |
| `Plugin::new` | Unchanged | Start one package builder. |
| `Plugin::effect`, `panel`, `panel_each`, `tool` | Generalised | Register with `Plugin::effect`, `Plugin::panel` or `Plugin::tool`. View registration owns per-mount state. A dialog uses `Plugin::page` for `ui.page` in the `dialog` slot. |
| `Plugin::command`, `command_on` | Generalised | `Plugin::command` takes typed arguments and results. A unit argument and result support the simple case. |
| `Plugin::on`, `every`, `hook`, `hook_files` | Replaced | Hook entries register events or a schedule. File resources arrive as handles. |
| `Plugin::task` | Renamed | Job entry with typed arguments, progress, cancellation and completion. |
| `Plugin::icon`, `place`, `size`, `keys`, `help` | Replaced | Entry metadata and a typed slot preference on the entry itself. |
| `Plugin::menu`, `context`, `toolbar`, `options`, `shortcut` | Replaced | Entry slot requirements, typed parameter schema and advisory keybindings. |
| `Plugin::{contributions,dispatch}`, `Contributions::{event_level,check,check_settings,localise,warnings}` | Replaced | Build-time descriptor supplies the manifest metadata. The export macro owns dispatch and the descriptor export used by the build. |
| `Error`, `Result` | Generalised | Structured Error with a user-facing message and Result alias. |
| `export!`, `log!`, `LogLevel` | Generalised | Preserve Rust macro calls. Export API 4 ABI. Session logging keeps levels and entry identity. Compute details come from bounded diagnostics. |
| `abi::{HostFn,set_host,alloc_bytes,free_bytes,entry,Buffer}` and `Buffer::{copy_of,bytes,pixels}` | Replaced | SDK-owned shim and typed Buffer views. The ABI exports `craft_abi`, `craft_alloc`, `craft_free`, `craft_call` and imports `craft.host_call`. |
| `params!`, generated `IDS`, `params`, `read`; `options!`, `Options::{OPTIONS,from_id,id}`, `Param::choice_of` | Replaced | `#[derive(Params)]` and typed choices. Stable IDs and compiled type checks carry over. Context exposes evaluated typed values. |
| `typed::FromParam`, `typed::fits`, `Param::{load,fit,default_value}`, `EffectSpec::{defaults,check,check_bounded}` | Replaced | The derive emits schema and typed conversion. One wire validator checks runtime values and defaults. Legacy string coercions end. |
| `Param`, `ParamKind`, `When`, `Is`, `ChoiceItem`, `Value` | Generalised | Versioned wire parameter schema. Conditional predicates and stable choice IDs feed the host inspector. Custom editors use typed values. |
| `Param::{slider,percent,range,soft,log,integer,number_text,angle,checkbox,choice,int,point,point3,color,text,custom,gradient,curve,channels}` | Replaced | Derive attributes encode units, bounds, defaults, variants and presentation. Dynamic schema generation uses the same typed descriptors. |
| `Param::{layer,mask,file}`, `LayerParam::{image,image_at}`, `FileRef`, `FileKind` | Replaced | Typed input references resolve before compute. File values hold a broker-managed resource reference. |
| `Param::{hidden,button,visible_when,enabled_when,visible,enabled}`, `Is::holds` | Generalised | Derive emits visibility and enabled predicates. An explicit action binding replaces a button-valued parameter. |
| `Effect::{spec,layout,input,render,pass}` | Replaced | The `Raster` trait supplies `plan` and any registered kernels. The builder and entry types supply static metadata at build. The plan declares reach and inputs. |
| `Effect::{controls,overlay,drag,button}`, `Press`, `ControlsReply` | Replaced | `ui.param`, viewport tool or overlay, and typed action. Session handles UI and edits. |
| `Effect::migrate` | Generalised | Pure versioned placement state migration, revalidated before explicit adoption. |
| `EffectSpec::{new,version,param,params,group,preset}`, `Preset` | Generalised | Typed entry description and parameter schema. Presets are typed parameter sets and Asset entries where packaged separately. |
| `EffectSpec::{time_dependent,reads,reads_other_frames,reads_scene,reads_aux,reads_masks,reads_param_history}`, `Read`, `ParamRef`, `GeometryKind`, `Read::profile`, `AppCap` | Replaced | Kind, family and operation requirements in the manifest. Named kind extensions use `type Ext = (Req<A>, Opt<B>)`. The plan carries explicit time and inputs. Binding checks the slot offer. |
| `EffectSpec::{identity_when,is_identity,shader,designer}`, `IdentityRule` | Generalised | Identity predicate on evaluated params. Declared package shader and independent compatible View slot. |
| `Cx::{new,f,px,bool,index,list,point,point3,color,gradient,text,curve,curves}` | Replaced | Context exposes derived parameters. Evaluated units come from the host. |
| `Cx::{padded,padded_sides,at,param_history,source_at,layer,layer_at,file,masks,mask_coverage,aux,scene,scene_at,layer_data,placement,placement_at}` | Replaced | Feed explicit resolved inputs or plan inputs. Move document reads to Session. Move bounds and colour data to raster. Move time or scene values to offered families. |
| `Cx::{recall,remember,cancelled}` | Replaced | Host-owned stream and cache state. Runtime budget and cancellation terminate work. |
| `RasterCx`, `TimeCx`, `FrameDesc`, `PixelAspect`, `WorkingSpace`, `Primaries`, `Transfer`, `Shutter` | Generalised | Raster metadata and optional motion time inputs. Preserve `WorkingSpace::of_srgb`. |
| `Pixel`, `PIXEL_BYTES`, `Rect::{of_size,width,height,is_empty,grown,clipped,union,intersection,contains}` | Unchanged | Keep RGBA32F pixel type and raster rectangle arithmetic. The wire defines the layout. |
| `Frame::{whole,new,drawn,rows_mut,rows_in_place,rows,map,at}`, `Rows::{row,at}`, `Image::{pixels,at,sample}`, `Window::pixels`, `Rendered` | Generalised | Checked input and output views. Keep the row and sampling operations. Coverage is validated separately from extent. |
| `Pass`, `Layout::{whole_frame,pointwise,neighbourhood,padded,padded_sides,maps_input,ignores_input,gpu,passes}`, `applied_padding` | Replaced | Per-pass dependencies, footprint, output layout and graph/shader/kernel dispatch in Plan. |
| `Aux::{plane,at}`, `Channel::{components,unique,read_bytes}`, `AuxDesc`, `Plane::{values,at}`, `PlaneDesc` | Generalised | Versioned auxiliary raster layouts. Preserve plane sampling on checked data. |
| `Plan::{new,scratch,buffer,texture,layer,source_at,pass,size_of,runs_on_cpu,check,validate}`, `PlanData`, `PlanImage`, `GpuTexture` | Generalised | Typed graph sources and scratch, separate shader bindings, runtime feature selection from checked plan. |
| `PlanPass::{new,host,blur,box_blur,resample,blend_images,curves,convolve,warp,matrix,to_linear,to_srgb,transfer,brightness_curve,dither,light_alpha,dilate,erode,directional_blur,bilateral,noise,hsl_range,splat,flow}` | Generalised | Name a shader or kernel function explicitly, or a typed host graph node. Preserve the host operation math. |
| `PlanPass::{draw,src,aux,floats,uints,reach,aux_reach}`, `Draw::{vertices,indices,instances,count,depth,blend,cull,clear}`, `Blend`, `Cull` | Generalised | Typed declarations for region, inputs, draw layout and uniform buffers. Draws and depth use `draw@1`. |
| `HostKernel::{name,pointwise,check}`, `Dab::{new,tiles}`, `Measure`, `Encoding`, `Negatives`, `BlurShape`, `Filter`, `BlendMode::ALL`, `Taps`, `histogram`, `flow_levels` | Generalised | Registered graph nodes and deterministic author helpers. Bounds are enforced by the plan validator. |
| `Manifest::{parse,validate,effective_api,supports,is_data_only,has_wasm,native_file,can_choose_unsandboxed,mode,entry_file}`, `ManifestError`, `API`, `MANIFEST_FILE`, `native_target` | Replaced | `craft-ext` generates metadata from code and `Craft.toml`. Validators share the manifest schema, offer matching and target lookup. Keep the manifest filename. |
| Manifest `Entry`, `Contributes::is_empty`, `ContributedPreset`, `RunMode`, `Permission::{ALL,name,summary}` | Replaced | Module locations and versioned entry declarations are separate. Asset entries are first class. The host writes scoped consent text and offers qualified execution profiles. |
| `ABI`, `Call`, `CoreCall`, `RasterCall`, `Outcome`, `HostCall`, `CoreHostCall`, `DocHostCall`, `RasterHostCall`, `TimeReadsHostCall`, `SceneHostCall` | Replaced | Generated binary requests and replies by phase and registered operation. Rust authors call typed methods. |
| `Invoke`, `Trigger`, `KeyTarget`, `CommandSpec`, `Context`, `ICONS`, `is_chord` | Generalised | Invocation carries an origin, target and captured scope. Motion has typed key selection. Slot metadata owns icons and shortcuts. |
| `HookKind`, `HookReply`, `Timer` | Generalised | Typed event and time source, with phase-specific reply. Host owns advisory save warnings and export policy. |
| `Task::{args,progress}`, `TaskSpec`, `TaskStatus`, `TaskState` | Renamed | Job entry, typed input/output and host-published progress and completion. |
| `doc_core::{Schema,KindSpec,Children,OpKind,PropSpec,Unit,PropType,TimeBase,Time,Seg,PropPath,Filter}` | Generalised | Published common document schema, typed IDs and property paths. Methods move with the schema types. |
| `doc_core::{NodeRef,Ref,DocValue,Key,NodeInfo}` | Generalised | Opaque node handles, typed property values and staged references. Stable IDs are preserved by the app. |
| `doc_core::{DocRead,DocInfo,read,CatalogueKind,CatalogueItem}` | Replaced | Typed snapshot queries. Host publishes runnable action and entry metadata through an offer and authorization-filtered lookup. |
| `doc_core::{DocOp,DocEdit,DocMade,edit}` | Replaced | A typed transaction holds all staged changes. Verify the reply before publishing one undo step. |
| `doc::{CompId,LayerId,Made,Ref,PropRef,PropPath,PropSeg,LayerKind,Interp,Ease,Key,DocValue,BezierPath,Marker}` | Removed | Re-express source against common nodes, motion and vector family types. Use typed handles and references. |
| `doc::{DocRead,DocInfo,CompInfo,LayerInfo,PropInfo,PropKeys,KeyRef,Selected,DocOp,DocMade,DocEdit,Edit,Done,edit,read,layers,selection,keys,own_effect}` | Removed | Delete the duplicate API and all its methods. Use snapshot reads and the transaction plus family helpers. |
| `doc_core::motion` kind constants, `family`, `schema`, `effect_props`, `comp_read`, `layer_read`, `comp_info`, `layer_info`, `value`, `motion_value`, `key`, `motion_key`, `KeyInfo`, `key_info`, `with_info` | Generalised | Typed motion feature over the common node/property registry. Generated schema replaces manual positional query assembly. |
| `motion::{new_layer,apply_effect,write_mask,add_mask,add_marker,rename,remove,parent,set_keys}` | Generalised | Typed motion transaction helpers. Shared node edits go through the common transaction. |
| `motion::lower::{Nodes,Makes,Lowered,prop_text,prop_from_text,lower,prop_node}`, `Lowered::raise` | Replaced | Offer-generated codecs and app-specific transaction lowering. |
| `host::{call,log,info,notify,locale,command}` | Generalised | Typed session operations and scoped context. Raw call routing moves behind the SDK. Command access uses generated typed bindings. |
| `host::{read_file,write_file,list_files,pick_file}`, `Root`, `PickFile`, `FileErrorKind`, `FileError`, `ReadFailed::{of,other,from_reply}` | Replaced | Managed package resources, quota-limited entry storage and broker-approved file handles. Typed refusal reasons remain. |
| `host::{cache_get,cache_put,cache_has,cache_remove,data,set_data,remove_data}`, `Place` | Replaced | Host-owned compute cache, entry settings, and scoped document attachment data. |
| `host::{start,task,cancel,frame,audio}`, `FrameRequest`, `AudioRequest`, `AudioDesc`, `Audio`, `ParamsAt` | Generalised | Job handle and events. Resolved media and sampled properties have typed requests and layouts. |
| `host::{form,show_panel,show_panel_for,close_panel,command_state,upload_image,remove_image,clipboard,set_clipboard}`, `ImageDesc` | Generalised | Typed slot, form, action state and image handles under one session gate. Plugin dialogs are `ui.page` in the `dialog` slot. Clipboard operations require the scoped grant. |
| `Panel::ui`, `Ui::{label,heading,weak,mono,error,caption,strong,title,text,button,button_enabled,checkbox,slider,number,number_in,text_edit,popup,color,separator,space,row,column,group,keyed,canvas,image,scroll,scroll_rows,collapsing,tabs,progress,tooltip,grid,drop_target,drag_source,list,list_with,table,icon_button,icon_button_enabled,toggle,radio,text_area,menu,context_menu,panel_menu,split,curve,gradient,gap,name,focus}` | Generalised | Keep immediate-style view building. Stable keys, event routes and resource handles identify retained host widgets. |
| `Ui::{new,finish,reply,available,keys,frame,on,every,after,key,instance,toggled,list_events}`, `Topic`, `AppEvent::topic` | Generalised | Explicit subscriptions, event consumption and wake-driven redraw. Constructors and output framing are internal. |
| `Canvas::{line,bezier,rect,circle,text,polygon,image}`, `Menu::{item,item_enabled,check,separator,submenu}`, `Selection`, `Picked`, `ListOptions` | Generalised | Keyed display list and host widget operations. Selection survives incremental row updates. |
| `PanelSpec`, `PanelPlace`, `PanelSize`, `UiInput`, `View`, `PanelReply`, `PANEL_MENU`, `UI_LEVEL` | Replaced | View and slot schema, viewport geometry and revisioned event and diff messages. Drop level negotiation. |
| `UiEvent`, `UiEventKind`, `ListEvent`, `Key`, `Dropped`, `Drag`, `Pointer`, `Modifiers`, `PointerPhase`, `Widget`, `ListEdit`, `TextStyle`, `Span`, `Column`, `ColumnWidth`, `Item`, `MenuItem`, `Axis`, `Gap`, `Shape`, `Paint` | Generalised | Keyed tree, typed transfer/drop handles, complete pointer sequences and display-list paint. Preserve known widget semantics and unknown optional-item handling. |
| `Form::{new,field,check,defaults,answer,answer_over}` | Generalised | Host-built forms from typed parameter schema. Answers are staged and validated against the pending request. |
| `Tool::{icon,cursor,event}`, `ToolSpec`, `ToolEvent`, `ToolEventKind`, `Pen`, `Cursor`, `Space` | Generalised | Tool entry consumes a scoped pointer stream, returns overlays and stages edits. Family coordinate meanings come from the offered view. |
| `Overlay::{new,capped,in_space,space,paint,shape,line,circle,rectangle,text,handle,named,point,angle,radius,rect,custom}`, `Mark`, `Bind::params`, `Handle` | Generalised | Keep bounded display-list operations and typed parameter binding. Space IDs are scoped and transforms supplied by the host. |
| `Masks` via `MaskPath::{polyline,bezier}`, `MaskMode`, `BezierPath` | Generalised | Typed mask/path inputs with stable identity and explicit coverage. |
| `Scene::{NEAR,centred,project,view_projection}`, `Camera`, `Focus`, `Light`, `LightKind`, `LayerPlacement::apply` | Generalised | Scene projection and typed transforms move to the scene feature. |
| `Curve::{identity,new,at,lut}`, `check_points`, `parse_curves`, `curves_text`, `default_curves_text`, `Gradient::{new,sample,check,dropped_stops}` | Generalised | Keep curve and gradient algorithms. Text encoding leaves the author contract in favour of typed values. |
| `math::{exp2,exp,log2,ln,pow,sin,cos,sin_cos,atan2,hypot,smoothstep,lerp,saturate,srgb_to_linear,linear_to_srgb}`, `math::fast::{sin,cos,exp,exp2,ln}` | Unchanged | Keep deterministic math entry points and tests. |
| `Words::{new,get,text}`, `tr`, `ARG`, `localise` methods | Generalised | Keep translation keys and arguments. Bind locale to the Session and localize vendor-facing metadata through the host. |
| `PluginRef::{new,to_saved,parse_saved}`, `Saved::to_saved`, `ItemKind::missing_policy`, `MissingPolicy` | Replaced | Wire placement record and kind fallback policy. Legacy ID decoders leave the SDK. |
| `typed::fits::{Number,Flag,Index,Int,Pick,Point,Point3,Colour,Text,Layer,Gradient,Curves}` and the lowercase check functions | Replaced | Generated type assertions and derive diagnostics. |
| `doc_core` schema helpers `Schema::{kind,add_props,covers}`, `KindSpec::prop`, `Children::allows`, `PropSpec::{new,writable,animatable}`, `Time::counts`, `DocInfo::answered_by`, `DocEdit::{new,step}` | Generalised | Registry-generated queries and properties, clock conversion and typed staging replace string constructors and positional checking. |
| `doc` helper methods `Made::{step,at}`, `PropPath::join`, `DocInfo::answered_by`, `DocMade::made_by`, `DocEdit::check`, `Edit::{new_layer,apply_effect,set,set_keys,add_keys,remove_keys,set_expression,set_marker,set_mask,rename,remove,parent,command}`, `Done::{layer,effect,command}` | Removed | Use the common model and the motion feature over that model. |
| `motion` constants `FAMILY`, `PROJECT`, `COMP`, `LAYER`, `EFFECT`, `MASK`, `MARKER`, `EXPRESSION`, `FOLDER`, `FOOTAGE`, `SHAPE_GROUP`, `SHAPE_PATH`, `SHAPE_FILL`, `SHAPE_STROKE` | Generalised | Registry-generated family and node IDs. Only exposed family members enter the offer. |
| `Selection::{rows,set}`, `Item::{new,cells,icon,depth,open,weak,key}`, `ListEdit::is_off`, `Pointer::new` | Generalised | Builders emit keyed retained nodes and validated input state. |
| `UiEventKind::{ui_level,known_to_every_sdk}`, `ToolEventKind::ui_level` | Removed | API 4 validates against the offered widget and event contract. |
| SDK validation and resource constants `MAX_*`, `MIN_*`, `AUX_BACKGROUND_DEPTH`, `CURVE_CHANNELS`, `LIST_WINDOW`, `DAB_TILE` | Generalised | Expose fixed interchange constants with layout. Negotiated budgets and validator caps come from the offer and wire registry. |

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
use craft_plugin::raster::{host, Plan, PlanCx, PlanReply, Raster, Reach, Source};

#[derive(Params)]
pub struct Settings {
    #[param(unit = Unit::Px, range = 0.0..=200.0, default = 8.0)]
    radius: f64,
}

pub struct Blur;

impl Raster for Blur {
    type Params = Settings;
    type Inputs = Source;
    type Ext = ();

    fn plan(&self, cx: &PlanCx<'_, Self>, plan: &mut Plan<'_>) -> Result<PlanReply> {
        let radius = cx.px(cx.params().radius);
        let input = plan.input(cx.inputs().source, Reach::uniform(radius));
        let output = plan.node(host::blur(input, radius));
        plan.output(output)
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

API 4. Watching selects the projection for the next turn. The summary comes from its authorized
read. The display uses the host's last complete snapshot, including at mount.

```rust
use craft_plugin::motion;
use craft_plugin::prelude::*;

#[derive(Default)]
pub struct Follow;

impl View for Follow {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let count = ui.watch(Topic::Selection).map(motion::selected_layer_count);
        let seconds = ui.watch(Topic::Time).map(motion::playback_seconds);

        if let (Some(count), Some(seconds)) = (count, seconds) {
            ui.label(format!("{count} layers selected at {seconds:.2} s").as_str());
        } else {
            ui.label("Open a composition to follow its selection");
        }
    }
}
```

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
use craft_plugin::motion::{self, CompId, LayerInit};
use craft_plugin::prelude::*;

type RigOperations = (motion::ReadActiveComposition, motion::CreateNullLayer);

pub fn add_rig(cx: &mut CommandContext<'_, RigOperations>, (): ()) -> Result<()> {
    let doc = cx.doc();
    let active = doc.active()?.ok_or_else(|| Error::message("Open a composition first"))?;
    let comp = CompId::try_from(active)?;

    doc.edit("Add Rig", |tx| {
        let mut motion = tx.motion()?;
        motion.layer(comp, LayerInit::null("Rig Root"))?;
        motion.layer(comp, LayerInit::null("Rig Aim"))?;
        Ok(())
    })
}
```

API 4 fixture `lib.rs` registers the three complete examples together. The full Cookbook adds the other
entries through the same builder.

```rust
mod blur;
mod follow;
mod nulls;

use craft_plugin::prelude::*;

fn plugin() -> Plugin {
    Plugin::new()
        .effect("blur", blur::Blur)
        .panel("follow", follow::Follow::default())
        .watches(Topic::Selection)
        .watches(Topic::Time)
        .command("add-rig", nulls::add_rig)
}

craft_plugin::export!(plugin);
```

Use the archived package id `org.craftkit.cookbook` and a new version in `Craft.toml`. Enable the SDK's
`raster` and `motion` features at the exact kit rev. Keep the names and Cookbook category in entry metadata.
Blur's operation set asks for no permissions.
Follow's watch metadata requires `document.read` scoped to the selection and carries the motion clock
from the hosted view. Add Rig's typed context contributes `document.read` scoped to the active composition
and `document.edit` scoped to creating its null layers. In `Craft.toml`, set the per-entry reasons and
maximum scopes. Build validates the exported descriptor against those ceilings. Pack writes the manifest from that
validated descriptor.

## 5. Generalise the EffectCraft-shaped parts

| API 3 source | Common API 4 contract | Family contract | EffectCraft owns |
|---|---|---|---|
| `doc_core`, `doc`, `motion` | Typed nodes and properties, handles, selection, revision, transaction, schema | `motion` supplies comps, layers, markers, keys and effect placement. `vector` supplies paths and `scene` supplies spatial types. | Node and property identity mapping, composition/layer time conversion, exact meaning of edits and undo. |
| `Topic`, `AppEvent` | Selection, time and revision invalidations, document lifecycle and targeted watches | `motion` playback and key selection, `timeline` playhead/clip events and equivalent typed family projections | Map actual session changes, including same-count selection changes, into one snapshot per revision. |
| `Context` | Invocation source, slot, captured document, scoped target and selection | Typed contextual targets for motion layers, timeline clips, pages, nodes or viewports | Offer and resolve each concrete menu and viewport slot. A clicked target and the selection have distinct fields. |
| `Place` | Entry settings and document data attached to a scoped node or placement | Typed helpers for an owning motion layer, timeline clip, story or other domain node | Serialize the generic envelope through project state and use native undo for document attachments. |
| `RasterCx`, `TimeCx` | Call budget, typed params, target layout and resolved input handles | Raster region, origin, pixel aspect, colour and alpha. Motion and timeline time pairs, sample times and transforms stay optional. | Clock/rate/shutter conversion, input bounds in render space, adjustment semantics and quantization. |
| `ToolEvent`, `Space` | Pointer sequence, modifiers, capture, pressure, tilt, target and revision | Named family coordinate spaces and keyed overlays | Screen/view/node transforms, snapping and tool priority. |
| `ec.` prefix | Validated reverse-domain package IDs and qualified entry IDs. App-owned action IDs are registered by the offer. | Stable family names within the versioned registry | Preserve `ec.` built-in identifiers in documents and app commands. Remove the hard-coded prefix rule from kit validation. |
| Permission names and text | Host-written, scoped language. A grant belongs to one entry and app. No permission for its own compute inputs. | The actual read target is expressed with family nouns, such as selected layers, clips or stories. | Choose labels from its schema; render the audited scope and localized action. A description never grants permission. |

## 6. Port the 17 reference packages

Each name denotes `plugins/<name>/` in EffectCraft. Effort is a planning estimate in engineer-days
after the named kind, family or host service exists. Host implementation and app proof time are separate.
The table uses kind names from [spine Appendix A](00-spine.md#appendix-a-kind-names-version-1). Grant scopes describe
the maximum for the named entry, with
read and edit issued separately. UI-only settings, packaged assets and the processor's bound input are free.

| Package and source | API 4 entries and per-pass compute | Grants and UI | Effort and gain |
|---|---|---|---|
| `cookbook` · 756 Rust | Eight `raster.effect` entries. Tint matrix, Blur separable, and Glow resample/blur/resample/screen as graph. Posterize shader. Matte luma weighting, Gamma nearest LUT, Edges neighborhood and Spotlight falloff as kernels. Add Rig `command`, Measure Brightness `job`, Pin `tool.pointer`, Cold `asset.preset`. | Tint/Blur/Glow/Posterize/Edges/Gamma/Spotlight have no grant. Matte asks `media.read` for its bound matte. Measure asks scoped metadata and frame reads. Rig and Pin declare scoped motion creates. Follow reads/watches selection. Three views, registered actions and Spotlight handles. | 4–6 d. One package proves partial binding and separate grants. Blur is the first EffectCraft installed proof and a reusable graph fixture. |
| `curves` · 916 Rust | `raster.effect` with graph LUT and per-channel curves. `ui.param` editor and preset `ui.panel`. | Effect free. Editor uses host-owned parameter drafts. Preset action has selected-placement `document.read` and `document.edit`. | 2–3 d. Typed curve data and independent editor state per projection. |
| `ember` · 1,829 Rust | `raster.effect`. Kernel simulates particles from bounded replay input, then deposits sprites. Resolve mask/alpha, scene and history inputs in the plan. Use host-owned checkpoints keyed by inputs. | Free for own input, masks and time window. `media.read` only when requesting additional media or a wider range. Generated inspector. | 4–6 d. Random seek/preview/export reproducibility and bounded replay. |
| `forge-3d` · 753 Rust + 80 WGSL | `raster.effect` with `draw@1`. Validate and decode packaged mesh, use declared instanced shader draw with depth, then graph composite. | No grant for packaged Gem. A user-picked extra mesh uses a read handle. Generated inspector and named choices. | 3–4 d. Same shader on hardware and software wgpu, with reason when no qualified device exists. |
| `generate` · 222 Rust | Three `raster.generator` entries. Field noise and matrix graph. Ramp row kernel. Dots coverage and fill kernel. Each declares bounds and empty source. | No grant. Generated inspectors. | 1–2 d. Native placement as a generator and explicit coverage. |
| `glide` · 1,555 Rust | `ui.panel` and five Commands. No compute pass. Selection invalidates the view. Read selected motion key identity and apply adjacent-pair easing in one transaction. | `document.read` on selected keys and their paths. Each edit action requests `document.edit` on those keys. Keyed canvas, shortcuts and quota-limited presets. | 3–5 d. Correct same-count selection, atomic easing and stable dock restore. Cross-app motion proof where the second host offers the same key contract. |
| `halo` · 1,054 Rust + 232 WGSL | `raster.effect`. Flare, occlusion and composite in one shader pass. Keep Rust parity oracle in tests. | `media.read` for assigned occluding media. No extra grant for the base effect. Look presets, point and radius viewport handles. | 2–3 d. One production shader and typed uniform layout. |
| `lumen-glow` · 844 Rust | `raster.effect`. Graph transfer, brightness, resample pyramid, separable convolution, matrix, blend, dither and light alpha. | No grant. Generated keyframeable strength/radius inspector. | 2–3 d. **Primary same-package cross-app proof** in EffectCraft, FilmCraft and PhotoCraft, CPU, GPU, preview and export. |
| `organiser` · 464 Rust | `ui.panel` with file-assets and duplicate actions. No compute pass. Traverse and remap copies in a private draft. | `document.read` for relevant project nodes and `document.edit` for move/copy/remap. Dock view and one undo per action. | 2–3 d. Deep copy remaps aliases and leaves originals intact. |
| `palette` · 589 Rust | `ui.panel` and open Command. No compute pass. Search offer-backed actions and applicable entry/preset metadata. | Scope metadata and edits to target. Host runs a chosen action with its own approval; the View receives no other entry's grant. Host-owned recent file rows, keyboard navigation and shortcuts. | 2–4 d. Search exposes only executable actions, with explicit user dispatch for another entry. |
| `plasma-beam` · 1,768 Rust | `raster.effect`. Resolve mask path inputs and region before run. Kernel rasterizes path, beam glow and composite. | Own mask/inputs free. Extra bound media needs `media.read` if offered. Two-point overlay only in that source mode. | 2–4 d. Stable mask IDs, tile coverage and single-handle drag across scales. |
| `presets` · 471 Rust | `ui.panel` plus `asset.preset` entries with animation. No compute pass. Stage effect placements, params and keys as one transaction. | Selection read and edit on intended targets. Packaged thumbnails via handles. Preview/apply grid in a dock. | 2–3 d. A data-only pack is visible and keeps key offsets across hosts. |
| `pulse` · 445 Rust | `ui.panel` and analysis Job. FFT/windowing through the host audio service and custom envelope reduction in the Job. Emit keys through motion. | `media.read` for selected audio range, metadata `document.read`, `document.edit` for the new control and keys. Completion events and cancel in the panel. | 2–4 d. No polling and no dependency on `ec.control.slider`. Audio service proof before the SoundCraft port. |
| `retro` · 1,010 Rust + 225 WGSL | Two `raster.effect` entries. CRT emit/display shader, separable convolution graph where equal to the archived CRT taps. Neon emit, both blur axes and composite shader using their authored semantics. | No grant. Generated controls. Archived CRT and Neon Rust renderers serve as reference oracles. | 3–4 d. One production implementation per shader pass and checked reach. Shader cross-app proof after Glow. |
| `stroke` · 440 Rust | `raster.effect`. Host path samples and explicit mask input. Kernel rasterizes tapered coverage and composites. | Own mask free. Stable mask selector and generated controls. | 1–2 d. Named mask eligibility and curved-mask region proof. |
| `timewarp` · 193 Rust | `raster.effect` with the required `temporal@1` extension. Graph nearest-source selection or matrix/blend, bidirectional flow, warp and blend. Speed integration is pure plan preparation. | Free within the bound input's time window. `media.read` for authorized expansion. Generated timing controls. | 2–3 d. Declare source times and handle reverse, trim and 200% stretch consistently. Cross-app temporal proof in EffectCraft and FilmCraft. |
| `tracker` · 686 Rust | `raster.effect`, `ui.panel` and tracking Job. Matching kernel runs per bounded frame region in the Job. Stabilization kernel resamples using committed track data. | Job needs scoped metadata and selected-frame `media.read`. Commit requires `document.edit` on the target track attachment/keys. Effect gets approved attachment in its plan. Point overlay, progress and cancel. | 3–4 d. Track results publish atomically and late completion cannot edit a different target. |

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
| `gate.rs` | 554 | Permission checks, nested typed operation checks, broker, budgets and retry policy in host. | Expose exact operations and resolve scope and args through the engine. Apply to a private native draft. |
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

Target **at most 2,500 handwritten production lines in `crates/plugin-adapter`**, including its
document mapping. Budget 800 for document projection and lowering, 600 for raster and media,
450 for UI/viewer, 300 for lifecycle and slot bindings, and 350 for persistence, export and error mapping.
Count app changes in core seams separately. The old 1,538 document lines are part of the app migration
cost even though they lived outside the adapter. First reduce them by moving schema validation, property
codecs and transaction scaffolding to the kit. The native operation semantics stay in the app.
Measure each second app against the spine's under-2,500 target. Record any overage by retained seam.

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
| `crates/engine/src/system/library.rs`, library settings and app startup scans | Replace local package list, preview, missing lookup, version selection and remove with the Plugins window and pinned installed metadata. Explicit user download passes verified bytes to the same install action. Preserve offline installed list and previews. Updates and removal work at a safe point without restart. Marketplace-wide discovery and signed catalogue refresh remain parked per spine. |
| `crates/helper-host` effect-specific paths and CLI helper discovery | Replace plugin loading with the qualified native helper. Keep diagnostics, bounded output, crash recovery and explicit retry. Preserve hardware video helpers under their own capability and packaging. |
| `crates/script`, `crates/engine/src/cmd/scripts.rs` and `crates/ui-egui/src/panels/scriptui_view.rs` | Port installed script panels, auto-start/stop hooks and saved extension slot identities to View/Hook/Job entries. An interpreter can be an ordinary sandboxed plugin over registered operations when this capability ships. Preserve explicit user-run scripts, expressions, modal palettes, drawing and CLI automation as application features with their own authority. Prove plugin-origin requests cannot use script execution or management to widen access. |
| `crates/expr`, `crates/automation`, `apps/effectcraft-cli` and desktop control | Keep expressions and host operations as application services. Pass evaluated dependencies to plan identities. Drive the same installed registration in desktop, headless, preview and export. Apply each caller's policy before invoking a typed command. |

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
| File parameter can reach raw filesystem reads. `plugin-host/src/runtime/gate.rs`, `P/effects.rs:615–622` in the app audit. | `saved_file_value_cannot_authorize_media_read` in app `tests/it/gate.rs`. | Use a synthetic unapproved resource reference. Assert no file open or decode and an unchanged downstream input. A picked regular file succeeds. A revoked, replaced or unsupported resource is denied before compute. |
| Dev-load grants manifest permissions. `plugin-host/src/lifecycle.rs:844–862`. | `dev_and_installed_entry_require_the_same_grant` in `host/tests/lifecycle.rs`. | Route both to the same staged install and enable transitions. Until approval no entry code runs. A widened rebuilt entry waits for a matching grant. |
| Permission union across a package. `ext-store/src/registry.rs:329–345,1138–1188`. | `sibling_entry_grants_never_combine` in `host/tests/gate.rs`. | Install one package with pure Blur and an editing Command. Blur activates with no prompt. The command's grant never reaches Blur or another View, app or profile. Revoke the command with work in flight and discard its draft. |
| Command params ignored. `plugin-adapter/src/access.rs:102`. | `resolved_command_args_control_access` in `host/tests/gate.rs`. | Compare the same action within and outside authorized scope. Authorize resolved typed inputs for each nested step, including draft-dependent refs. Assert unchanged document, history and events on denial. |
| `files.read` maps to write. `plugin-adapter/src/access.rs:36,106`. | `file_read_and_publication_use_distinct_handles` in `host/tests/files.rs`. | Admit a picked read with a read grant. Refuse writes and wrong-entry handles before I/O. Exercise separately granted destination publication. |
| Timed polling of tickets, queues, store, jobs and helper death. `tickets.rs`, `forward.rs`, `lifecycle.rs`, helper `native.rs`, CLI `dev.rs`. | `cancel_wakes_pending_call_without_a_poll`, `one_store_commit_wakes_each_subscriber` and `job_completion_wakes_view_once`. | Use deterministic barriers, manual deadlines and wake counts. Drive a reply, revoke, close and crash through events. Use store commit notifications with cross-process watching and generation reconciliation. |
| Process statics share authority or lifecycle. `locale.rs`, `kernels/gpu.rs`, `runtime/wasm.rs`, helper `launch.rs`. | `two_hosts_isolate_locale_device_and_shutdown`. | Mount two kit contexts with different locales and devices. Shut one down while the other works. Assert independent locale, cache state, budgets and helper ownership. |
| JSON per band and copied pixel staging. `runtime/wasm.rs:260–298`, helper stream, frame replies. | `buffer_bytes_do_not_enter_the_control_codec` and `invalid_tile_never_becomes_output` in `engine/tests/buffers.rs`. | API 3 already uses a byte payload for the main render. Replace JSON control and temp packing with bounded binary descriptors and typed buffers. Assert control byte count independent of pixel count and qualified copy counters. Reject malformed extents and partial replies before publication. |
| Whole pixels hashed per render. `plugin-host/src/plugin.rs:495–501`, app `stamp.rs`. | `render_cache_keys_resolve_without_scanning_pixels` in `compute/tests/cache.rs`. | Key by immutable input identities and generations plus digest, entry, time, region, quality and params. Vary returned content identity with the same size and verify a miss. Assert a cache lookup has no buffer read. |
| Invalid edit reply checked after mutation. `plugin-host/src/runtime/doc.rs:65–70`, app `docs/edit.rs:776–789`. | `invalid_second_create_keeps_history_and_events` in app `tests/it/docs.rs`. | Validate the entire draft and reply inside the transaction. Require the original revision at publish and exactly one native undo record after success. |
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
Use owned native views for adaptation and one kit revision for each app workspace and all 17 guest
workspaces once they are carried over. Never point a project change at Storytold upstream as a write target.

For prepublication testing, first commit the kit step on its project branch and resolve its full local
object ID in an isolated consuming checkout. Use a scratch local Git origin or Cargo source override
outside the tracked repository. Confirm the tested resolved source and object in Cargo metadata. Keep
tracked consumer kit dependencies with the project fork URL and the exact reviewed commit revision.
After authorized kit publication, resolve the lockfiles from the fork, run `craft-ext pin --check` across
the app and guest workspaces and repeat targeted integration on that exact graph. Coordinate the shared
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
assertion needs a different boundary. Work through the order with small commits in each repository.

| # | Goal | Files touched | Proof | Unblocks |
|---:|---|---|---|---|
| 1 | Establish active kit membership and exact baselines | K `Cargo.toml`, `Cargo.lock`, `crates/craft-plugin-wire/src/lib.rs` | `api4_dependency_closure_has_no_distribution`; targeted upstream core/store checks still pass. | Independent API 4 changes. |
| 2 | Bring over pure values, validators and math | K wire `src/{id,version,layout}.rs`, SDK `src/{math,curve,gradient}.rs` | `scalar_reference_vectors_match`; reject invalid IDs, overflowing layouts and nonfinite values. | Stable value types. |
| 3 | Register the nine shapes and first versioned kinds and operations | K wire `src/{kind,operation,offer}.rs` | `generated_ids_and_schema_fingerprints_are_unique`; all bindings come from that registry. | Manifests, typed calls and offers. |
| 4 | Frame a bounded binary Call and Reply | K wire `src/{call,codec}.rs` | `call_codec_rejects_unknown_phase_and_bad_length`; round-trip golden vectors. | Same control protocol on each runtime. |
| 5 | Type-check builder registration and generate the descriptor export | K SDK `src/{lib,plugin,params}.rs`, derive implementation, test fixtures for Blur | `blur_radius_id_default_and_scale_match_archive`; compile-fail mismatch and wrong shape modifier cases. | Typed entries and a descriptor export for the engine to run in step 8. |
| 6 | Verify and write deterministic packages from validated manifest data | K engine `src/package.rs`, CLI `src/{pack,inspect}.rs` | `package_verifies_without_guest_execution`; reject duplicate/unsafe names, oversized entry data and digest mismatch. Pack the same fixture manifest twice and compare bytes. | One install input for apps and tools. Step 8 supplies code descriptors. |
| 7 | Check Buffer views before exposing memory | K engine `src/buffer.rs`, SDK `src/abi.rs` | `buffer_bytes_do_not_enter_the_control_codec`, `invalid_tile_never_becomes_output`; fixed layout spans and untouched out-of-region input. | First Wasm pixel pass. |
| 8 | Run, cancel and account for a desktop guest. Add build-time descriptor extraction. | K engine `src/{runtime,wasmtime,budget,cache}.rs`, CLI `src/{build,check,pack}.rs` | `same_digest_compiles_once_and_traps_are_isolated`; budget stop and isolated two-host ownership. Build runs the export once with no host call served. Invalid descriptors fail the build. Pack and inspect execute no code. | Measurable Processor calls and a packed fixture for install. |
| 9 | Stage and lease installed packages | K host `src/store.rs`, `tests/store.rs` | `install_is_atomic_off_and_preserves_live_lease`; crash/restart, concurrent readers and data-only install. | Installed rows and activation. |
| 10 | Bind entries against slot versions and extensions, then create per-entry grants | K host `src/{binding,grants,lifecycle}.rs` | `sibling_entry_grants_never_combine`; test binding order and a missing required extension. Same local source and equal/narrower permission set keeps a grant, widening asks. | Mixed packages with independent entries. |
| 11 | Enforce typed entry scope and file directions | K host `src/{gate,files}.rs`, adapter `src/access.rs` | `resolved_command_args_control_access`, `file_read_and_publication_use_distinct_handles`. | Safe document and media input seams. |
| 12 | Use wake-driven Session and Job ownership | K host `src/{session,job,tickets,journal}.rs` | `cancel_wakes_pending_call_without_a_poll`, `one_store_commit_wakes_each_subscriber`, `late_reply_drops_after_close_or_revoke`. | Pending UI, cancellable jobs and safe reload. |
| 13 | Draw and persist a Rust probe through the real compositor | EC `crates/render/src/pipeline.rs`, `crates/effects/src/dynamic.rs`; K adapter `tests/raster.rs` | `incomplete_raster_driver_fails_app_proof`; asymmetric changed pixels, tile coverage, transform and actual export. | A driver test that detects pass-through. |
| 14 | Resolve raster inputs and graph at the real seam | K compute `src/{graph,kernels,cache}.rs`; EC adapter `src/raster.rs` | `render_cache_keys_resolve_without_scanning_pixels`; archive matrix and blur fixtures and transparent tiled parity. | Blur and Glow on the native CPU graph. |
| 15 | Preserve unknown records before offering any level and round-trip an exact placement | L existing document/project preservation types; EC `crates/project/src/lib.rs`, adapter `src/persistence.rs` | `unknown_disabled_and_wrong_digest_roundtrip`; preserve values, keys, opaque state, fallback and file integrity. | Install, apply, save and reopen safely. |
| 16 | Exercise the local lifecycle and positive render in EffectCraft | EC `crates/plugin-adapter/src/lib.rs`, engine `src/cmd/plugin.rs`, desktop and CLI startup; K CLI `src/dev.rs` | `unapproved_and_revoked_entries_never_render`, `dev_and_installed_entry_require_the_same_grant`, `saved_file_value_cannot_authorize_media_read`; Blur renders, undoes and reopens. | A complete first host slice at a pinned artifact. |
| 17 | Connect all output paths and the L1 headless runner | EC `crates/engine/src/{render_queue,output_guard}.rs`, `crates/export/src/pipeline.rs`, adapter `src/raster.rs` | `failed_plugin_frame_blocks_final_output`; GUI, headless, export worker and preview use the same driver, generation and digest. Drive `test --app` and `validate --app`. | Credible Glow and missing-plugin proof and an L1 offer. |
| 18 | Port GPU Graph execution | K compute `src/{gpu,program,fuse}.rs`, built-in shader files; EC `crates/gpu/src/{context,fx_plugin}.rs` | `graph_cpu_and_gpu_agree_on_odd_tiles`; hardware required on the device lane; qualified copy counters and mixed stacks. | GPU cross-app comparison. |
| 19 | Port and prove Lumen Glow | EC `plugins/lumen-glow/src/{lib,gpu}.rs`, `Craft.toml`, app render fixtures | `lumen_glow_installed_preview_matches_export`; input-independent oracle distinguishes blur radius, alpha, halo and edge effects. | Cross-app proof artifact. |
| 20 | Bind the same raster artifact in FilmCraft and PhotoCraft | FC and PC `crates/plugin-adapter/src/{lib,raster,persistence}.rs`, current clip/smart-filter pipeline tests | `same_glow_digest_changed_expected_pixels_in_three_hosts`; test fit, origins, unavailable digest, reopen and export in each. | Proved reusable raster kind and adapter limit. |
| 21 | Bring over common node reads and motion projections | K wire `src/document.rs`, SDK `src/motion.rs`, host `src/document.rs`; EC adapter `src/document.rs` | `selection_snapshot_carries_actual_ids_and_time`; same-count changes and out-of-scope handles refused. | Follow and document reads. |
| 22 | Stage a native transaction, then port Add Rig | K adapter `src/undo.rs`, host `src/transaction.rs`; EC `crates/engine/src/cmd/batch.rs`, adapter `src/document.rs`, `plugins/cookbook/src/nulls.rs` | `invalid_second_create_keeps_history_and_events`; stale base, lost grant and one undo after success. | Typed edit and action proofs. |
| 23 | Bind retained views to Craft UI and port Follow | K UI `src/{view,painter,slots}.rs`; L Craft UI slots; EC dock and `plugins/cookbook/src/follow.rs` | `idle_view_has_zero_calls_and_stale_reply_cannot_remount`; keyed pointer, keyboard and restored pane with replacement recovery. Exercise a `ui.page` in the `dialog` slot. | Other panels and editor bindings. |
| 24 | Land the Plugins window and consent actions | K UI `src/{plugins_window,consent}.rs`; EC window and file install binding | `install_and_enable_are_distinct_window_actions`; mixed-kind app offer, live revoke and disabled startup. | The actual user-facing local flow. |
| 25 | Connect validated core shaders and the `draw@1` extension | K compute `src/{shader,guard,draw}.rs`; EC `crates/gpu/src/fx_plugin.rs`, Cookbook Posterize | `same_shader_matches_oracle_on_hardware_and_software`; explicit device failure, bounded loops and invalid layout refusal. | Forge, Halo, Retro. |
| 26 | Qualify tools and animated raster inputs | K UI `src/{canvas,tools}.rs`, wire raster/motion layouts; EC viewer and render host reads | `capture_cancels_on_revision_change`; `planned_temporal_and_mask_inputs_match_native` with 200% stretch, half scale and feathers. | Beam, Stroke, Ember and Time Warp. |
| 27 | Port the remaining Cookbook entries | EC `plugins/cookbook/src`, `Craft.toml` | `cookbook_binds_and_grants_each_entry`; exercise each role and a refused matte dependency. | Full mixed package. |
| 28 | Port the three Generate entries | EC `plugins/generate/src`, `Craft.toml` | `generators_cover_requested_regions_without_source`; preserve alpha, bounds and odd-tile origins. | No-input graph and kernel dispatch. |
| 29 | Port one advanced raster package per change | EC `plugins/{ember,forge-3d,halo,plasma-beam,retro,stroke,timewarp}/src` | `reference_raster_matrix` per artifact; seek, masks, occlusion, padding and backend oracles. | Temporal and shader cross-app proofs. |
| 30 | Port one panel package per change | EC `plugins/{curves,glide,presets}/src`; K UI parameter binding and Asset registration | `curves_and_glide_keep_key_targets_and_undo`, `animated_preset_reopens_at_original_offset`. | Bidirectional editing and code-free assets. |
| 31 | Port one document utility per change | EC `plugins/{organiser,palette}/src`, adapter action registry | `copy_remaps_nested_refs_without_touching_originals`, `palette_activates_only_authorized_action`. | Deep edits and native action discovery. |
| 32 | Port one media Job package per change | K host Job driver and compute audio service; EC `plugins/{pulse,tracker}/src` | `cancelled_analysis_never_commits_late_keys`; known audio band and measured tracked shift. | All 17 API 4 packages exercised. |
| 33 | Finish author fixtures and CLI conformance | K test `src/{host,fixture,validator}.rs`; CLI `src/{new,check,build,dev,render,pin}.rs` | `new_build_test_pack_inspect_dev_at_one_rev`; compare the packed `plugin.json` with the checked build descriptor, deny API 3 artifacts, exercise Asset packaging and bench known digest. | Supported author loop and reproducible receipts. |
| 34 | Qualify the browser runtime and wasmi replay | K engine `src/{browser,wasmi}.rs`, host scheduler tests; browser worker transport | `same_package_browser_and_replay_match_frame_oracle`; terminate stuck worker and reject unsupported target features at binding. | Browser offer and deterministic replay. |
| 35 | Qualify the native helper one OS at a time | K helper `src/{native,launch,wire,sandbox}.rs` and platform modules; engine `src/helper.rs` | `native_helper_capability_and_budget_matrix`; crash teardown, stale shared buffer and containment fixtures from the packaged app. | Optional native bindings on qualified OSes. |
| 36 | Add host-directed download to verified install | K UI Plugins window, host `src/store.rs`, engine verifier; EC download action binding | `download_and_file_install_share_digest_and_consent`; cancel and mismatch leave no installed entry. | Library install replacement. |
| 37 | Route script extension capabilities through the kit | EC script extension entry routes, UI script extension dock, kit Hook/View/Job drivers and sandboxed script example | `script_extension_panel_and_lifecycle_use_entry_grants`; interactive script run and existing document expressions still work. | Script extension cutover. |
| 38 | Remove the superseded EffectCraft execution paths | EC `crates/plugin`, old renderer registry, startup scans, library/settings routes and effect-only helper hooks | `app_registers_one_plugin_system`; old documents preserve unavailable data, all replacement capability receipts pass, video helper remains available. | Clean EffectCraft release candidate. |
| 39 | Prove the `text.checker` rollout | WordCraft and DesignCraft read and proposal adapter paths; K test Provider fixtures | `same_text_checker_digest_proposes_and_accepts_in_two_hosts`; dismiss leaves unchanged, accept uses one undo. Prove record preservation before levels and the headless runner at the first code-running level. Use registered writable forks when authorized. | Reused non-raster shape and gate. |
| 40 | Qualify offers and purge prior systems host by host | Host `crates/plugin-adapter`, `offers/<app>.json`, affected native seams and shared conformance | `offer_matches_real_host_and_removed_routes_have_receipts` per app. Repeat for each kind in that app's rollout. | Suite coverage without a flag day. |

Steps 29–32 are repeatable units. Within each row, use the listed package order. Each change carries one
package, its directly required adapter wiring and its named proof. In step 20, qualify FilmCraft first, then
PhotoCraft against the same existing file. In step 40, each host first proves it keeps unknown records. Qualify file
install and Assets, then the bindings its offer supports. A host may reach L2 without L1. It supplies the headless
runner at its first code-running level. At L1 every output path uses the same driver.

Run targeted `cargo check -p <crate> --all-targets`, Clippy with warnings denied, relevant
`cargo nextest run -p <crate> <filter>` and formatting on each merged step. Run actual app proofs where
required by the step. An archive CI result or a test fixture that silently skips a backend earns no receipt.
Keep the known cryptomatte failures and EXR contention race visible in the same baseline comparison.
Qualify against fixed tests and actual hardware. Each stage records app SHA, kit SHA, digest, offer,
platform, runtime and observed outcomes in the owning evidence log. Update `STATUS.md` when a unit lands.

## 11. Risks and containment

| Risk | Containment |
|---|---|
| API 4 accumulates a second protocol or permission source | Generate schema and lookup from wire. Deny wrong ABI at package verification. Test Cargo dependency and operation coverage. |
| Feature or output disappears during purge | Assign each retired entry point a replacement receipt. Exercise preview, export, script extension use, recovery and old-document read/write before removing that route. |
| A package passes in one host because that adapter supplied extra privileges | Keep one package digest, per-app entry grants and distinct offers. Test unsupported entries, device and grant differences in each real host. |
| The new environment regresses raster quality or CPU/GPU latency | Test mathematical and image invariants before speed. Measure copy counts as defined in [engine.md](engine.md), p50/p95, memory and cache reuse for cold and warm, clipped and full-frame, preview and export. Record backend and costs separately. |
| App-thread stalls and stale work survive the new Session | Use wake and deadline outcomes, immutable snapshots, revocable leases and typed checked publication. Test cancellation, document switch and restart under in-flight work. |
| Same-media identity differs across hosts or an old generation publishes output | Use explicit producer generation and region identity. Specify quality, colour and source times in the plan. A stale generation is rejected at publication and cache use. |
| Native enablement gets ahead of platform containment | Gate it by a packaged OS receipt. Session, graph and Wasm work can ship while an OS remains ineligible. |
| Catalogue, storefront or signing work re-enters core through local install | Verify dependency closure and offline install. The download passes verified bytes into install and has no activation or grant authority. |
| A small adapter conceals large duplicate glue in the host | Count handwritten native seams and app-specific changes across all app crates. Move a common mechanism once its contract passes in two apps. |
| Branch divergence unpins an app or rebuilds the proof artifact | Test the full resolved Git IDs and exact artifact digest. Verify the archived and clean refs before landing. Use one coordinated kit/app cutover. |

## Open

1. Which package size, worker heap and target-feature limits survive representative browser workloads on each supported
   engine?
2. Which macOS and Windows containment mechanism passes the packaged-app proof for the native helper?
3. Which EffectCraft library catalog sources and installed script extension behaviours have active users and need
   acceptance fixtures for removal?
4. Which FilmCraft and PhotoCraft placement colour and coverage differences must be represented explicitly in their
   first raster offers?

## Spine change requests

None open. D2 and spine §2 keep the derive implementation private to the SDK. Spine §12 gives the permission count.
D7 assigns the copy count definition to [engine.md](engine.md).
