# The engine: wire, package, modules, instances, calls

12 December 2026 · API 4 specification · Layers L0 to L2 of the [spine](00-spine.md). Nothing in this chapter is
built yet.

**Revision 2, 12 December 2026.** Brought in line with [decisions.md](decisions.md) D56 to D99 and
[limits.md](limits.md). Applied here: D56 (limits are cited by name, section 10), D58 (Job units, section 11.5; one
instance per running Job, sections 6.2 and 6.3), D59 and D61 (blob ranges as buffer inputs, section 8.8), D62 (memory
admission, sections 10.2 and 11.4), D66 (where inference sits, section 12.4), D74 and D96 (f64 paths, `curves64` and
`r32uint`, section 8.1), D83 (feedback history, section 6.4), D85 (live audio timing, section 11.6) and D86 (stream
pages, section 6.6). Contradiction rows fixed: X-012, X-026, X-079, X-081, X-090, X-091, X-092, X-095. Sections 6.6,
8.8, 11.5, 11.6 and 12.4 are new and are appended to their parents, so no earlier section number changed.

**Revision 2 alignment, 13 December 2026.** D101 and D106 define Job seams. D194 requires the segment prefix
during replay. D120 and D121 refine the audio cycle and stream limits.
D105 qualifies offers by build target. D109 and D110 govern live audio, events and sample streaming.
D123 refines D114 inference and model verification. Sections 7.1, 15 and 17 follow the descriptor diagnostics
in [tooling.md](tooling.md) section 2.
Section numbers are unchanged.

This chapter specifies `craft-plugin-wire` (L0), the three runtimes (L1) and `craft-plugin-engine` (L2). Inputs:
[engine and performance research](research/engine-perf.md) (cited as P§n), the [kit audit](research/kit-audit.md)
(K§n), [permissions.md](permissions.md), [native.md](native.md), [tooling.md](tooling.md) and
[migration.md](migration.md). `K/` means `plugins-craft-extensions` at `archive/pre-redesign-20261212`. "Measured"
means measured on one Linux x86-64 laptop in P§2. Everything else is a target until the benchmark in section 17
passes on Linux x86-64, macOS aarch64 and Windows x86-64.

## 1. The engine in one page

The engine runs calls. It knows five things and nothing else.

| Concept | Rust type | What it is | Lives |
|---|---|---|---|
| **Package** | `Package` | A verified `.craftplugin`, unpacked into an immutable folder named by its content digest | Until removed and unleased |
| **Module** | `Module` | The compiled code of one package variant for one runtime and one engine configuration | In memory while an entry is Active; on disk in the code cache |
| **Instance** | `Instance` | One live copy of a module with its own linear memory, in one authority context | Session: until its exact binding ends. Job: one segment of a run (section 11.5). Compute: until idle, failed or retired |
| **Call** | `CallSpec` + request + buffers | One entry into guest code: entry, phase, control message, buffers, budget | Microseconds to seconds |
| **Budget** | `Budget` | The five ceilings of one call: memory, work time, elapsed time, output size, host-call count | One call |

```text
 kind driver (L3)                 engine (L2)                          runtime (L1)          guest
 ────────────────                 ───────────                          ────────────          ─────
 CallSpec, request, buffers ────► admit: budget, memory, failure memo
                                  pick instance: session actor, job lane, pool or stream
                                  lend buffers, write the call descriptor ─► craft_call ────► decode, work
                                                                                               │ craft.host_call
                                  check frame, sequence, phase ◄───────────────────────────────┘ (session only)
 gate ◄──── HostCalls::serve ◄─── park the session thread
 reply ─────────────────────────► write reply into guest memory, resume ─────────────────────► continue
                                  validate reply and output buffers ◄── status ◄────────────── encode reply
 Reply, Receipt ◄──────────────── return the instance or drop it
```

The engine does not know:

- **Kinds.** It sees an entry index and a phase number. The kind driver in `craft-plugin-host` picks a session, a
  Job, a pool or a stream (which fixes the context and configuration) and supplies a `CallSpec` with rights and budget.
- **Apps and documents.** It never sees an app id, a node, a layer or a file. An authority context (defined in
  section 6.2) reaches it as an opaque number the host assigns.
- **Permissions.** Host calls leave the engine through one trait, `HostCalls`. The gate behind it decides.
- **UI.** A view tree is a control message like any other.
- **What bytes mean.** It checks a buffer against its declared layout (size, stride, finite values). It never
  interprets a pixel.
- **Models and devices.** A trained model never runs in an instance, and no GPU is reached through the engine.
  Shader passes and `inference@1` are host work beside the engine (section 12.4).

The engine enforces call budgets and withholds failed results. The live device period is advisory.
Keep valid late output for an open slot. A trap, CPU stop or missed helper slot uses the aligned substitute
(section 11.6). An instance serves one authority context. The app's UI thread never waits on guest code.
The same request bytes mean the same thing on all three runtimes.

## 2. L0: `craft-plugin-wire`

### 2.1 One registry

`craft-plugin-wire` is the single definition of everything that crosses the boundary. It is split out of
`K/crates/plugin-sdk/src/wire.rs`, `manifest.rs`, `doc_core.rs`, `kernels.rs` and `saved.rs`
([migration.md](migration.md) section 2). It holds:

| Table | Element | Keyed by | Stability |
|---|---|---|---|
| `TYPES` | Every message, record, union and enum, each with `#[derive(Wire)]` | Rust path | Every fixed layout and every published prefix of an open layout is frozen when its owner (kind, operation) is stable |
| `KINDS` | `KindDef` ([kinds.md](kinds.md) section 1.3): name, version, shape, context, phases, ports, extensions, instances | `family.role@major` | Frozen per major |
| `EXTENSIONS` | `ExtDef` ([kinds.md](kinds.md) section 1.3): the named, versioned additions to kinds (`temporal@1`) | `name@major` | Frozen per major |
| `OPERATIONS` | `OpSpec`: name, version, request, reply, reply cap, span count, phases allowed, effect schema, status | `name@major` | Frozen per major |
| `LAYOUTS` | Buffer layouts and their format codes | `u16` code | Append only. A code is never reused |
| `ERRORS` | `ErrorSpec`: code, name, retry class | `u16` code | Append only |
| `LIMITS` | Every limit of [limits.md](limits.md) as a named constant (D56). The test `limits_match_the_table` reads limits.md and compares | name | Framing limits change only with the API number. The others follow limits.md |

```rust
pub struct PhaseSpec {
    pub id: u16, pub name: &'static str, pub context: Context, pub host_calls: bool,
    pub request: &'static TypeSchema, pub reply: &'static TypeSchema, pub reply_max: u32,
    pub buffers: &'static [BufferRole],
}
pub enum Status { Proposed, Stable, Deprecated { since: Version } }
```

`Context` is the enum of [kinds.md](kinds.md) section 1.3 (`Compute`, `Session`, `JobLane`, `None`); the engine runs
`JobLane` phases as session-context calls on a job lane (section 11.5). `EffectSchema` is owned by
[permissions.md](permissions.md) section 3. The kinds, their extensions and their phases are owned by
[kinds.md](kinds.md). This chapter owns the encoding, the registry mechanics and the engine-level errors.

### 2.2 Everything is generated from it

`#[derive(Wire)]` (a private proc-macro crate that `craft-plugin-wire` re-exports) produces three things per type:
`encode`, a checked `decode`, and `const SCHEMA: TypeSchema`, a constant description of the layout. Every other
product reads the constants. Nothing is written twice.

| Product | How it is produced | Consumer |
|---|---|---|
| SDK bindings | The wire types themselves, plus one zero-sized marker type per phase and operation that implements `Phase` or `Operation` with associated `Request` and `Reply` types | `craft-plugin` |
| Host validators | `decode` is the validator: bounds, UTF-8, finite floats, zero padding, canonical form | Engine, gate, drivers |
| Manifest schema | `emit::json_schema(Manifest::SCHEMA)` | `craft-ext doc --schema manifest`, `pack`, `inspect` |
| Offers | The `Offer` type, one per app per build target (D105). An adapter builds its offer from the kinds and operations it registers; `craft-ext offers` writes `offers/<app>.<target>.json` (`desktop`, `web`), the default target included | `check --offer`, binding |
| C headers | `emit::c_header`: `craft_abi.h` (call descriptor, spans, layouts, error and format codes) and `craft_wire.h` with `craft_wire.c` (codec) | Other languages ([tooling.md](tooling.md) section 12) |
| Reference docs | `emit::reference`: one page per kind, operation, layout and error | `craft-ext doc` |
| Native shims | The same call descriptor and message types with pointer-width fields ([native.md](native.md) section 3) | `craft-plugin-helper` |

A lock file, `registry.lock`, lists every stable type layout, kind, extension, phase, operation, layout code and error
code with its number. The test `registry_is_frozen` first checks that generation reproduces the
committed file. It then compares against the independent [Kit snapshot](tooling.md#13-continuous-integration-for-authors).
Allow compatible appends only. Replay each frozen row's behaviour even if its number is unchanged.

### 2.3 Versions

| Thing | Version | Changes when | Compatibility rule |
|---|---|---|---|
| ABI | `api = 4`, returned by `craft_abi()` | Exports, the import, the call descriptor's meaning or the encoding rules change | A host lists the APIs it loads in its offer. API 4 hosts load exactly 4. No API 3 symbol is ever probed |
| Call descriptor layout | `revision = 1` in `CraftCall` and each present module's ABI declaration | Only an append to `CraftCall` (§7.7) | The host must support the manifest's `(api, revision)` pair exactly |
| Registry | `wire = "4.minor"` | Any append | A newer registry reads everything an older one wrote. `wire_min` in the manifest names the oldest registry that knows all declared items, including optional ones |
| Kind | `raster.effect@1` | A required change to its phases, messages or semantics | New major. An app may host several majors side by side. An addition is an **extension** (`temporal@1`), which slots offer and entries require or use (D4, D31; [kinds.md](kinds.md) section 1.4) |
| Extension | `temporal@1` | Its inputs, outputs, phases or operations change incompatibly | New major, as for a kind |
| Operation | `doc.selection@1` | Its request, reply or effects change incompatibly | New major. Old majors stay until deprecated and removed with an API bump |
| Layout | Format code | Never. A new layout is a new code | — |

A message type has no version of its own. It is frozen with the kind or operation that owns it. Two flavours exist
so that frozen does not mean rigid (section 7.5): a **fixed** record can never change; an **open** record or union
may grow at the end, and an older reader skips what it does not know.

### 2.4 Binding: capability negotiation

Binding is a pure function in the wire crate. The host and CLI agree for identical offer inputs. Its
steps and their names follow [kinds.md](kinds.md) section 1.5; this chapter adds the checks only the engine can
make (API, layouts, code variants, the web's synchronous import route).

```rust
pub fn bind(entry: &EntryDescriptor, package: &PackageFacts, offer: &Offer) -> Result<Binding, NotHosted>;

pub enum Candidates { Asset, Code { first: Candidate, others: Vec<Candidate> } }
pub struct Candidate {
    pub variant: Variant,
    pub operations: Vec<BoundOp>,
    pub unavailable_optional: Vec<ExtId>,
}
pub struct Binding {
    pub first: Bound,
    pub others: Vec<Bound>,
    pub refused: Vec<SlotRefusal>,
    pub generation: u32,
}
pub struct Bound {
    pub slot: SlotId,
    pub candidates: Candidates,
    pub excluded: Vec<VariantRefusal>,
}
pub struct BoundOp { pub op: OpRef, pub available: bool }

pub enum NotHosted {
    Api { loads: Vec<u32> }, AppRange, KindNotOffered,
    NoMatch { first: SlotRefusal, others: Vec<SlotRefusal> },
}
pub struct SlotRefusal { pub slot: SlotId, pub reason: SlotReason }
pub enum SlotReason {
    KindVersion { hosts: Vec<Version> }, ExtensionMissing(ExtId),
    OperationMissing(OpRef), PermissionUnavailable(Family), ComputePath(PathKind), Limit(&'static str),
    MissingLayout(u16), NoVariant(Vec<VariantRefusal>), HostCallsUnavailable,
}
```

Verify package integrity, internal declarations and `wire_min` before binding. The pure
binder checks the target offer first. Check API, package format, wire floor, each present
module's ABI revision and each required validation profile. Return a typed reader refusal
before comparing slots. A data-only package passes the module check without a revision.
Static readability and candidate qualification are separate. Reject an undeclared version
or a reserved name without a definition. Only known operations and extensions can be
absent from a slot as optional features.

1. The package's `api` must be in `offer.apis`. Else `Api`. The manifest's `apps` range must include the app. Else
   `AppRange`.
2. The steps of [kinds.md](kinds.md) section 1.5, in its order: kind and major (`KindNotOffered`, `KindVersion`);
   every `requires` extension offered (`ExtensionMissing`); every required operation offered at its major
   (`OperationMissing`); every required permission family available (`PermissionUnavailable`), each mandatory path
   available for the candidate under test (`ComputePath`), declared minimum limits within the slot's (`Limit`). An optional operation that is
   missing binds with `available = false`. A `uses` extension absent for a candidate is listed in that candidate's
   `unavailable_optional`.
3. Require every mandatory phase layout. For colour alternatives take the first supported
   choice in entry order. An empty intersection fails `MissingLayout`.
4. For an Asset, bind data only with no executable variant. For code, check paths and
   variant-specific permission availability independently per candidate.
   A native member alone adds no requirement to a portable binding. If a plan needs
   native processing for exact output, declare that path as required even with a Wasm planner.
   For Wasm the profile is `craft-wasm-1` and the entry's `needs.memory_max` is
   within the `memory.declared` ceiling of its shape. For native require a matching qualified triple
   ([native.md](native.md) section 2). For new uses prefer eligible Wasm. Respect saved semantic pins.
   If no candidate qualifies for this slot record `NoVariant` and continue with the next slot.
   Reject a requirement beyond the target ceiling. A temporary shortage fails admission (§11.4).
5. On the web, an entry whose phases make host calls needs a tested wait or suspension route (section 12.3). Where the page
   has none, refuse the affected slot as `HostCallsUnavailable` and show the reason.
6. Keep every matching slot allowed by `slots`. Return `NotHosted` only if none match.
   Report `KindNotOffered` for an empty set of eligible slot IDs. Otherwise keep the first
   failure for each rejected slot and the excluded variants of each successful slot in offer order.
   `NoMatch` carries all slot failures when none succeeds.

Use only [jointly qualified routes](adapter.md#61-what-an-app-publishes) for each
candidate. Never combine optional availability across candidates. If no implementation
of one saved profile can reach every required sink, refuse that profile. A missing
alternative does not disqualify an independent complete candidate. Keep the ordered,
duplicate-free candidate set per slot (D164). Static binding stops here.
At use intersect that slot's candidates with the placement profile, explicit variant selection,
live qualification and current authority. Default to portable for a new use. A saved native-only
profile with an eligible portable sibling still needs its exact implementation. Require fresh
approval for a new execution scope. Seal one choice and its generation into the call. Neither
another slot nor the remaining candidates form a retry list.

`Candidate::operations` is the entry's **operation table** for this implementation in this slot. Its order is the order in the manifest: required
operations first, then optional ones. A host call names an operation by its index in this table (section 7.4), so
no string is hashed at run time and a guest cannot name an operation its manifest did not declare. An unavailable
optional operation returns `Unavailable` when called. There is no run-time negotiation message: binding reads only
the manifest, verified package facts and the offer. It runs at install, at app start and in `craft-ext`, never in guest code.

For D123, compare the requested profile, ports and helpers with the slot at static binding.
Keep dependency readiness separate. A matching slot cannot execute until every required asset is
enabled and each external pin resolves in this installation. An optional miss hides that feature.
Report missing, disabled and invalid dependencies separately from an unsupported slot. No guest call
or implicit enablement to check readiness. Re-evaluate on store generation changes and at use.

### 2.5 `no_std` rules

- `#![no_std]`, no dependencies with default features. Feature `alloc` adds owned decoding (`Vec`, `String`).
  Feature `json` adds `serde` and the debug mirror. Feature `emit` adds `std` and the generators.
- The default decoder borrows: `&str`, `ListView<'a, T>`, `&[u8]` over the message bytes. It allocates nothing, so
  the audio path can use it.
- Decoding never panics. Every length, offset and sum uses checked arithmetic and returns `WireError`.
- `#![forbid(unsafe_code)]`. Decode fixed fields from checked byte ranges without an unsafe
  `cast` path. Each fixed record has a layout test on every target and a generated C `static_assert`.
- No floating-point formatting, no hashing with a random seed, no clocks, no globals.

## 3. The package

### 3.1 Archive layout

```text
paper.craftplugin                 a ZIP
  plugin.json                     the manifest, written by craft-ext pack
  wasm/paper.wasm                 at most one Wasm module in format 1
  native/<triple>/<library>       optional native variants (native.md)
  shaders/*.wgsl                  plugin shaders
  assets/**                       declared resources, with model assets reserved for host inference
  presets/<entry>/*.craftpreset   checked parameter presets
  locales/<tag>.toml              messages
```

Format 1 has at most one Wasm module per package. When present compile it once. Instantiate it independently for each
authority under section 6.2. A second module is a second package.

The archive is deterministic and deliberately narrow. The verifier accepts only what `craft-ext pack` writes:

| Rule | Limit or check |
|---|---|
| Archive size | ≤ `package.archive` (512 MiB; `MAX_ARCHIVE_BYTES`, kept from `K/crates/ext-store/src/package.rs`) |
| Members | ≤ `package.members` (4,096); unpacked total ≤ `package.archive` (512 MiB); one member ≤ `package.member` (256 MiB). Counted while streaming, never trusted from headers |
| Manifest | `plugin.json` at the root, ≤ `package.manifest` (1 MiB) |
| Wasm module | ≤ `package.module` (64 MiB). Require an ordinary validated core module. Reject `.cwasm`, compiler cache members and precompiled payloads as code. No resource member can be deserialized as code. |
| Shaders | ≤ `package.shaders` (256 files). Check `shader.module` (256 KiB decoded per member) before parsing any shader, including an unused variant |
| Methods | Stored (0) and Deflate (8) only. No encryption, no ZIP64, no multi-disk, no data descriptors, no archive comment, no extra fields |
| Structure | First byte is a local header. End-of-central-directory is the last 22 bytes. Local and central headers agree on name, method, sizes and CRC. Member data ranges do not overlap and leave no gaps |
| Order | Members sorted by path bytes. Timestamp 1980-01-01 00:00:00. Fixed attributes |
| Paths | ASCII. Segments match `[A-Za-z0-9][A-Za-z0-9._-]{0,63}`, no trailing dot, none of the Windows device names. Depth and length within `package.path` (8 levels, 240 bytes). `/` separators only. No `.` or `..` |
| Collisions | No duplicate path. No two paths equal after ASCII case folding. No path that is both a file and a folder |
| File types | Regular files only. Directory records, links and special files are refused (the old unpacker allowed directories) |
| Index | Every member except `plugin.json` appears in `members[]` with its size and SHA-256, and every `members[]` row has a member |

**Model packs (D123).** An embedded model is one self-contained member under `assets/`. Count it
against both `package.member` and the package totals. For one separate graph use a data-only
`.craftmodel` with the same verifier and these substitutions.

- Replace `plugin.json` with `model.json` throughout indexing, §3.4 and open. Keep `package.manifest`,
  `package.members`, path, ordering and method rules. Allow only that manifest, its single graph and
  indexed external tensor data. Use §3.3 with domain `craftmodel/1`, including the manifest itself.
- Replace `package.archive` and the per-file package cap by the two aggregate `model.pack` checks.
  Count header and directory bytes in the archive, every emitted byte in the expanded total. Use checked
  wide sums. Refuse ZIP64 and its sentinel sizes and offsets. A single 4 GiB member cannot be encoded.
  Use smaller data members split **between** tensors. See [ZIP §§4.4–4.5](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT).
- Validate each member and the graph under [compute §9](compute.md#inference-service). During verification
  and execution read only private immutable snapshots verified against the pinned index. The ordinary
  lazy member handle in §3.5 cannot prevent changes to a weight range after hashing. Seal or copy before
  checking, charge the snapshot and retain its lease through the last read. Fail if stability cannot be proved.

### 3.2 `plugin.json`

`craft-ext pack` writes it from the package descriptor and `Craft.toml` ([tooling.md](tooling.md) section 2). For Wasm
use the module's build-time export (§7.1) or static `[[static_entry]]` rows for that module.
Merge distinct native-only rows and asset metadata. Check unique IDs across all sources (D164).
Nobody edits the manifest. A host reads only this file to learn what a package contains. Parsing is strict: UTF-8,
no duplicate keys, depth within `wire.depth` (32), no unknown key outside `x-` keys, integers in range, no non-finite
numbers.

| Field | Type | Meaning |
|---|---|---|
| `format` | 1 | Package grammar |
| `api` | 4 | Package ABI. Check `craft_abi()` on executing code |
| `wire_min` | `"4.0"` | Oldest registry that defines every declared kind, extension, operation and layout, including optional references. This is independent of the ABI revision |
| `sdk` | optional string | SDK version that built it. Informational |
| `id`, `version` | reverse-DNS id, semver | Author's claim. Identity is the digest |
| `name`, `description`, `authors`, `license`, `homepage`, `source`, `help`, `icon`, `categories` | text | Shown in the Plugins window |
| `apps` | map of app id to semver range, optional | Kept from API 3. Narrows where entries may bind |
| `locales` | `{ default, available[] }` | From `locales/` |
| `licence` | `{ key, features[] }`, optional | The publisher's Ed25519 public key and the feature names a licence file may grant (D68). The host verifies a `.craftlicence` against it offline |
| `store` | `{ index_expected, index_schema, index_version }`, optional | Expected index bytes (D65) and the [schema pair for retained data](persistence.md#plugin-store). Check `store.index` (256 MiB per package per library or project) or `store.index.user` (256 MiB per package per app profile). Above the default, warn about the size prompt (C6108) |
| `code.wasm` | `{ path, profile, revision, memory_max }` or absent | `profile` is `craft-wasm-1`. `revision` is the call descriptor revision. `memory_max` is the declared maximum of the module's memory in bytes, at least the largest `needs.memory_max` of its entries |
| `code.native[]` | variant records | Sorted entry IDs, triple, ABI with descriptor revision, CPU features, minimum system, library, load closure, and `resources { helper_memory, helper_threads }`, the helper's declared needs against `helper.memory` (512 MiB) and `helper.threads` (1 worker) ([native.md](native.md) section 2) |
| `entries[]` | see below | One per contribution |
| `records[]` | optional | Named session routes (D117) with id, schema, version, binding, lifetime and explicit writer and reader entry IDs. Reject duplicate, undeclared or incompatible endpoints. Every writer must also be a reader. |
| `members[]` | `{ path, size, sha256 }` | The content index, minus the manifest itself |

Each entry:

| Field | Meaning |
|---|---|
| `id` | Stable within the package. The full id is `<package id>/<id>` |
| `kind` | One registered name at `@major.minor`, including single-word names such as `command@1.0` |
| `version` | Nonzero u32 entry state version, saved as `entry_state_version` even for a parameter-only placement |
| `name`, `category`, `icon`, `help` | Display |
| `variants` | Exactly the shipped implementations for this entry. Require a nonempty set of `"wasm"` or exact native triples for code, empty for Assets. Each triple's reverse entry list must agree. No duplicate or unresolved member |
| `requires[]`, `uses[]` | Extensions, `name@major.minor`: those the entry cannot run without, and those it uses when a slot offers them. Generated from the entry's `Ext` type ([kinds.md](kinds.md) section 1.4) |
| `operations.required[]`, `operations.optional[]` | Operations the entry may call, `name@major`. This is the operation table. An optional operation is one the entry can do without when the app does not offer it |
| `permissions.required[]`, `permissions.optional[]` | `{ family, scope, reason }` rows ([permissions.md](permissions.md) section 3). Reason within `consent.reason` (240 Unicode scalar values) |
| `editor`, `apps[]` | Optional local page ID and optional nonempty set of allowed app IDs. Apply both package and entry app filters |
| `paths[]` | Required compute paths, such as `graph` or `kernel`. Require each on the chosen implementation. Variant availability is separate |
| `contract` | Kind-specific record generated from the registry for additional declarations such as ports, function signature, command predicate and triggers. Reject unknown fields and modifiers for the wrong kind |
| `starts_jobs[]`, `render_sources[]` | Optional sets of local entry IDs. Only Commands and Views may name Jobs. Only a Render hook may name queue submitters. Reject duplicates, unknown targets and incompatible kinds. Missing means no such route. Resolve the exact entry and schema in this digest. |
| `children[]` | For `nest@1`, distinct same-package effect ids or host built-in ids with exact revision digests. Generate the `Compound` field locator from the placement data schema. Validate dynamic lanes separately from the static parameter block (D129). |
| `feedback` | For image streams, origin, step, positive depth within `feedback.history` and checkpoint interval. The plan names the initial value and single next image (D130). |
| `params[]` | `{ id, type, default, range, unit, animate, name, help, group, when }` with stable IDs. Omit `help` for the default `@param.<id>.help` lookup. `params_hash` is the layout hash of the packed block (section 8.2) |
| `state` | Opaque channel schema and `max_bytes` under `placement.state`. Uses the entry version. Omit when absent |
| `placement_data`, `preset_state` | Optional typed channel with stable ID, version and schema under `placement.value`. Name the portable preset channel, `opaque` or `data`, when both exist and a preset can carry state |
| `migrations[]` | Direct [source rows](tooling.md#saved-schema-inputs) and host rules, including any private conversion phases. Empty or absent permits no other digest |
| `needs` | Optional. Declared needs above a default, in bytes or counts, each up to its ceiling in [limits.md](limits.md): `memory_max` (the most linear memory the entry needs, up to the `memory.declared` ceiling of its shape, D62), `span_bytes`, `device_step_alloc`, `device_array`, `vector_segments`. Absent means the defaults; for memory, the shape's `call.memory`. A value above a default is shown at consent with its size and applies once the user grants it. The table is in [tooling.md](tooling.md) section 2 |
| `layouts` | From `entry.<id>.needs.layouts` in `Craft.toml`. The colour layouts the entry accepts, in order of preference: `rgba32f`, `cmyka32f`, `lab32f`, `gray32f`, `spot:<n>` (D93). Absent means `["rgba32f"]`. The host converts the document's layout to one the entry accepts, or refuses with the reason and an offer to convert; each layout has a format code (section 8.1) |
| `derives` | Optional. The kinds of data derived from pixels about people that a session entry declares (D97). Shown at consent |
| `models[]` | Per consumer, distinct same-package `asset.model` entry IDs with required or optional status and named input/output mappings. Record allowed retained edges as source ID and port → destination ID and port, and helper descriptors. Check both endpoints at build and bind. Reject dangling IDs, undeclared calls and inconsistent requirements. No global pack lookup. |
| `model` | An embedded `asset.model` declares `{ profile, schema, licence, operators, weights, estimate }`. The author supplies the ordered input and output tensor schema with types and dimension bounds and the exact licence identity. Check the graph against this declaration. Record `craft-nn-1`, the compute node count after conversion, weight bytes and memory estimate from `craft-ext check` ([compute.md](compute.md) section 9) |
| `pack` | An external `asset.model` declares `{ id, version, content, profile, schema, licence, estimate }` in place of a member. Copy the interface and licence from the checked pack at build. Its content digest covers the manifest and all indexed members. The referring package declares the expected interface even when the pack is absent (section 12.4) |
| `stream` | For an entry that requires `streaming@1`: one record per stream set the entry declares with `AudioLayout::streams`, `{ id, slots, preload, fade }`. Positive `slots` across sets sum to at most `stream.slots` (1,024). `preload` counts positive source frames per region under `stream.preload` (8,192 default, up to 65,536). `fade` counts positive output frames (section 6.6) |
| `slots[]` | Slots the entry wants, by slot class and preference. Absent means every slot of its kind |
| `shaders[]` | `{ id, path, stage, inputs, targets }` for shaders the entry's plans may name |
| `assets[]`, `presets[]`, `file` | Member paths the entry may read as package resources, excluding model members and aliases; presets under `presets/<entry>/`; for an Asset kind, the member that is the asset |
| `fallback` | What a document shows without the plugin |
| `proposed[]` | All [experimental references](tooling.md#11-versioning-and-compatibility-for-authors) used. Non-empty means development only |

Check any saved source projection against the [migration grammar](tooling.md#saved-schema-inputs).
Historic labels in that projection are inert and require no keys in the current locale.
The verifier checks the manifest against itself and the registry without execution.
Compute `wire_min` over all declared kinds, extensions, operations and layouts, including
optional references and their schema dependencies. Reject an understated floor or an unknown
schema before binding. An unsupported floor fails package verification (C1005). A known
optional item absent from a slot only disables that branch. Verify proposed membership too. Recompute each `params_hash`
and verify every referenced package member. A package containing a proposed API requires
developer mode (C1301). The author tool compares the manifest with the checked build
descriptor. `craft-ext pack --twice` compares independent build results (C0430,
[tooling.md](tooling.md) section 3). A hand-edited manifest gains nothing at run
time, because the manifest is the contract the host enforces: the user consents to what it lists, the gate refuses
every operation, permission and entry it does not list, and a guest names operations only by index into the table
it declares (section 2.4).

### Entry order and references

Resolve all local IDs before checking edges. In format 1 emit the Wasm module's dispatch
rows first, in builder order or in static module declaration order. Include an entry with
only a Wasm **converter** here, once, without adding Wasm to its ordinary `variants`.
Append remaining native-only entries and then data entries, each group sorted by ID bytes.
An exported descriptor and static rows for the same module conflict. Static rows solely
for other code are legal. No reordering by offer, enabled state or native membership.
Generate each native dispatch map against the final package order before linking and
check that map in build evidence. Sorted IDs in the native record prove membership only.

`CraftRequest.entry` is the zero-based index in this array for this digest alone.
Freeze operation order too (§2.4). Reject duplicate IDs, repeated operations across or
within lists and indices that cannot fit `u16`. Keep unavailable optional positions.
Route from the host-selected entry and phase. An operation representing a plan requirement
or marker does not become callable through the import. Check the registry's phase and
direction before decoding a call. Resolve saved uses by stable ID and exact pin.

For `.editor(id)` require an editable owner kind and a same-package `ui.page` declaring a
compatible placement slot. Reject a missing or wrong-kind target at build and verification.
If the page is valid but unavailable here, keep the effect and its generated controls.
Resolve the page within the placement's installation and digest. Check both live entries,
the exact placement generation and [own-placement scope](permissions.md#own-placement-access)
before handing over values and again at commit. Never follow a new default across digests.

### 3.3 Content digest

The package identity is defined once, here, and is the one in `docs/redesign/SDK.md`:

```text
digest = SHA-256(
    "craftplugin/1" 0x00
    count: u32 LE                       number of regular files, plugin.json included
    for each file, sorted by path bytes:
        path_len: u32 LE
        path: UTF-8 bytes
        size: u64 LE
        sha256: 32 bytes                of the uncompressed file
)
```

Two archives that differ only in compression have the same digest. The SHA-256 of the ZIP file itself is the
**transport digest**. It is shown for diagnosis and carries no identity or permission.

### 3.4 Verification and unpacking

The **decoder registry** covers every host reader of package members, plugin replies and
plugin-named files (X61). Route bytes through it before format detection, metadata reads,
thumbnails or previews. Include the archive and manifest, wire and preset codecs, fonts,
images, model packs and [media workers](compute.md#9-host-services). Register each reader
by format and implementation with input, output and work bounds and one execution class.

| Class | Required evidence |
|---|---|
| `SafeRust` | The kit decoder crate and its non-stdlib decoding dependencies forbid unsafe. For strict manifest and preset JSON only, internal unsafe behind safe Rust slice APIs is approved in a pinned pure-Rust closure: record versions, features, targets and the checks that bound each reachable unsafe operation; exclude FFI, system codecs and native fallbacks. A changed closure fails CI until reviewed. Run its bounded fuzz target and positive tests in CI. |
| `Confined` | Host-shipped Wasm under the existing guarded runtime (§5.4, §12.3 on web), with memory and execution stops, no external actions and only a bounded, validated, inert typed result. |

Withhold any other reader. A worker thread or user grant cannot qualify it. Never retry
through an unchecked backend. Apply the same rule wherever the original bytes are parsed
again. Reject faults, overrun and invalid output before exposing a result. Only host code
may decode during inspection and install. No package module runs.

`Engine::verify(file)` runs these steps. Any failure removes the staging folder and changes nothing else.

1. Open the file without following links. Refuse a non-regular file or one over the size limit.
2. Read the end record and the central directory with bounds checks. Apply every rule in section 3.1.
3. Read `plugin.json` first, parse it strictly and validate it against the schema.
4. Stream each member into `<store>/.tmp/<random>/`, created owner-only, with `create_new`. Hash while writing.
   Stop at the first byte over a limit.
5. Compare each size and hash with `members[]`. Compute the content digest.
6. Validate code and models statically. Check any Wasm module (§5.2), each shader's size and encoding, each
   native variant's metadata, and each `asset.model` member against the profile `craft-nn-1`
   ([compute.md](compute.md) section 9). No guest code runs, `craft_descriptor` included. No package module is compiled and no
   model is evaluated.
7. Check the manifest against itself and the registry (section 3.2). Validate bundled preset pins and
   [bank indexes](persistence.md#bank-index-version-1) against those exact members.
8. Mark every file read-only, sync, and return `Staged { digest, manifest, folder }`.

The store then renames the staging folder to `packages/<digest>/` in one step. If that folder exists, the staging
folder is dropped: the content is already there.

### 3.5 Install layout and the local store

The store is `K/crates/ext-store` evolved, and lives in `craft-plugin-host` as the spine says. The engine owns only
the package reader and the lease type. One store per OS user, shared by every Craft app.

```text
<store>/
  store.json            installed packages: digest, id, version, source slot, installed-at; schema 2
  blocked.json          local content digests withdrawn by this OS user, independent of installations
  store.lock            short exclusive lock for writes to store.json and blocked.json
  generation            counter, bumped on every change; apps watch it with file events
  packages/<digest>/    immutable, read-only: plugin.json, wasm/, native/, shaders/, assets/, presets/, locales/
  models/<digest>/      immutable, read-only: one installed model pack (section 3.1)
  leases/<digest>/<pid>.<nonce>     one locked file per live Package handle
  cache/<compat>/       compiled code (section 5.3), owner-only
  state/<app>/<profile>/            grants and entry state (permissions.md)
  data/<app>/<profile>/<installation>/    settings, private store partitions and local recovery (§6 of permissions.md)
  .tmp/                 staging
```

Kept from `ext-store/src/registry.rs`: staging, atomic replace of `store.json`, digest folders, leases, the
generation counter. Dropped: origins, store updates, rollback, distributed revocation lists, legacy layouts (K§10.4 item 8).
Changed: leases move out of the package folder so that folder is never written after install; the one-second poll
(`K/crates/plugin-host/src/lifecycle.rs:22`) becomes a file-event watch on `generation`.

| Topic | Rule |
|---|---|
| Reading an installed package | `Engine::open(digest)` reads `plugin.json`, checks it is the member the digest names, takes a lease and returns a `Package`. Other members are verified lazily: `Package::member(path)` hashes the file on its first read in this process, compares with `members[]`, and then serves the same open handle. Compiled code is not re-read: the cache entry is bound to the member's hash (section 5.3). Cost follows use, not size |
| Leases | A `Package` holds a `Lease`: an open, exclusively locked file under `leases/<digest>/`. Every `Module`, `Instance`, running Job and export holds its `Package`, so a Job keeps its exact bytes across updates and removal. A lease protects bytes only: turning an entry off or revoking a grant ends its calls whatever leases exist |
| Removal | Follow the [shared removal protocol](permissions.md#changing-profiles-and-removing-installations). File events only wake observers. Retire every affected binding before confirming removal. Reclaim unreferenced bytes under the store lock after confirming all process leases have ended. Documents keep their placements. Show missing unless the digest is Blocked |
| No package code runs at install | Install is verify, rename, one `store.json` write. No package compilation, package instance, guest call or network. A model is checked against its profile by reading it, never by running it. Only a web build qualifying live audio prepares a metered module at install (§12.3). The static rewrite executes no guest code |

## 4. Lifecycle

### 4.1 Package

```text
file ──verify──► Staged ──rename──► Installed ──remove──► Removed ──last lease gone──► deleted
        │                                │
        └─ refused (reason), nothing changed   └─ same digest installed again: no-op
```

The host store drives every step. The engine's work is `verify` (section 3.4) on the way in, and on removal:
retire the package's modules and instances in this process, then delete the folder and cache entries once no
lease is live.

### 4.2 Entry, per app and profile

```text
 Any installed state ──local digest block──► Blocked (takes precedence)
                     ┌──────────────► Not hosted (why)
 Installed ──bind────┤
                     └──► Eligible ──turn on, grant──► Active ◄──rechecked── Suspended (why)
                              ▲                          │  │                            ▲
                              │                          │  └──failure, revoked grant────┘
                              └── forget decision ── Off ◄── turn off
```

| From → to | Trigger | Who decides | What the engine does |
|---|---|---|---|
| Installed or any entry state → Blocked | [Local withdrawal](permissions.md#changing-profiles-and-removing-installations) of this digest, including a prior block at reinstall | Host lifecycle | Check before accepting a static binding. Retire existing contexts, withdraw assets and refuse new work. Show the blocked pin. Only removal can take this entry out of the table while the block stands |
| Installed → Not hosted | `bind` returns `NotHosted` at install, app start or offer change | Host lifecycle | Nothing. The reason is stored for the Plugins window |
| Installed → Eligible | `bind` returns a `Binding` | Host lifecycle | Nothing. No code is read |
| Eligible or Off → Active | Dependencies ready. User turns the entry on and approves what it requires. An entry with no permissions needs no sheet | Host lifecycle | Assets become available as verified data only. Prepare Wasm by background compilation or authenticated cache. Native preparation here holds metadata and leases only. No instance or process is created |
| Active, first call | A kind driver sends a call | Kind driver | Wait for the module if it is still compiling. Create the instance. Run the call |
| Active → Suspended | A required model dependency is withdrawn or the engine reports a quarantine (section 10.6), a required module that cannot load, or loss of the last eligible variant under section 10.6. The host may also withdraw a required grant | Engine reports, host records | `retire` the entry's authority context: close admission, cancel queued calls, stop running calls, drop instances |
| Active → Active, native process lost outside live audio | First failed helper generation | Supervisor | Invalidate all leases on that process. Count it once, wait for reaping and apply the preview-only retry rule of section 10.6. Never switch variants implicitly. |
| Suspended → Eligible → Active | Retry clears the applicable failure only. Rebind and verify current enablement and all required decisions. Stay inactive on refusal | Host lifecycle | A new generation. Fresh instances |
| Active → Off | User turns the entry off | Host lifecycle | `retire`. The module is dropped when no other entry uses it. The cache entry stays |
| Active → Off, every entry of this installation in the current app profile | The engine reports the package's third live-audio trap in one app session (section 11.6) | Engine reports, host records | `retire` the package's authority contexts. The user may turn the entries on again |
| Off → Eligible | User clears the stored decision | Host lifecycle | Nothing |
| Any → gone | Package removed | Host store | `retire`, release the lease. Keep the independent digest block |

"Instantiate lazily" is a rule: no state change creates an instance. Opening a document creates none either.
`retire` returns a `Retiring` handle. The host shows "closing worker" until it completes (section 10.5 gives the
time bounds).

### 4.3 Update

An update is the install of a second digest with the same package id. Both stay installed while any placement pins
the older one.

Follow [permissions §10](permissions.md#10-identity-and-trust-without-a-marketplace) per entry.
A verified continuous update can carry a narrower standing decision forward only from its
exact predecessor. Rebind before activation. New or wider requests wait for review. Preserve
Off, suspended and denied choices. Existing decisions on the target digest still govern it.

Each digest and variant has its own prepared module. Keep separately authorized old pins
available. Selecting a default for new uses neither migrates placements nor terminates
independently admitted old work. Revoking that older authority stops its work even if
a package lease still exists.

### 4.4 Hot reload in developer mode

`craft-ext dev` uses the same verifier, consent and activation rules in its separate
[development session](tooling.md#connecting). Stage a changed digest beside the active one.

1. Bind the [current build ticket](tooling.md#what-a-reload-does) to the staged digest.
   Prepare only authorized variants. On failure leave the last eligible binding available.
2. At an idle boundary recheck the latest source revision, selection, offer and predecessor
   decisions. Route new uses to fresh sessions, streams and
   pools for the new module and authority. Never retarget an existing sender or pool.
3. Retire superseded mounts and drop their pending events. Recreate them on demand with
   only trusted host layout preferences. No session snapshot, guest memo, selected text,
   private draft or UI incarnation crosses the boundary.
4. Keep Job cursors, exports and saved placements on their original pin. Recheck them
   independently. A [placement upgrade](persistence.md#7-pins-updates-and-replay) is a
   separately approved edit. Release old modules after the last dependent use.

## 5. Modules

### 5.1 Compilation

A `Module` is one package variant compiled for one runtime and one engine configuration. `Engine::prepare` returns
at once with a `Preparing` handle and does the work on two low-priority `craft-plugin-compile` threads (kept from
`K/crates/plugin-helper/src/wasm_cache.rs`, without its process-wide pool).

| Question | Answer |
|---|---|
| When | When an entry becomes Active, and at app start for Active entries. Never at install, never on a render or UI thread, never on a first frame |
| What | `Engine::precompile_module` on the verified Wasm member once per digest and compatible guarded configuration (D115) |
| Cost | Measured: 675 ms for a 539 KB module on one thread (P§2.5). See `bench.start` for the separate four-core goal |
| While compiling | A session call waits in the mailbox. A compute checkout returns `NotReady` and the kind driver shows its pending state. Nothing blocks |
| After a Wasmtime upgrade | Every cache key changes. Active modules recompile in the background, most recently used first, and the Plugins window shows "Preparing plugins (3 of 12)" |

### 5.2 Static validation

Run at `verify` and again before every compile, with `wasmparser` configured for exactly the profile
`craft-wasm-1` (D3, D41; [tooling.md](tooling.md) section 3), followed by one walk of the module's types that
`wasmparser`'s feature flags cannot express (the reference-type rule below). A module that fails is refused whole.

| Check | Rule |
|---|---|
| Binary | A core module, version 1. A component is refused. Size ≤ `package.module` (64 MiB) |
| Features allowed | Exactly the profile `craft-wasm-1`: the MVP, fixed-width SIMD (`simd128`), bulk memory, sign extension, saturating float-to-int, multi-value, mutable globals, and reference types for function tables only |
| Reference types | Allowed: `funcref` tables, more than one table, `call_indirect` on any table, `ref.func`, `ref.null func`, `ref.is_null` and the `table.*` instructions on `funcref` tables. Refused: `externref` anywhere (a function type, local, global, table, element segment or instruction). The one import and every export use numbers only, so no host reference crosses the boundary |
| Features refused | The profile's exclusions: relaxed SIMD, threads and atomics, shared memory, memory64, exceptions, GC. Also refused because the profile does not list them: multi-memory, tail calls, typed function references, custom page sizes, wide arithmetic, extended constants, and every later proposal |
| Imports | None, or exactly one: module `craft`, name `host_call`, type `(i32) -> i32`. No imported memory, table or global |
| Start | No start section |
| Memory | Exactly one, defined, not shared, 32-bit, exported as `memory`, with a declared maximum. The maximum may be as large as 32-bit Wasm allows, 4 GiB, which is the ceiling of `memory.declared` (D62; the old kit stopped at 3 GiB, `K/crates/plugin-host/src/runtime/wasm.rs:24`). The initial size is ≤ `module.initial` (64 MiB) |
| Tables | Within `module.tables` (4 tables, each with a maximum ≤ 65,536 elements; kept, `wasm.rs:27-28`) |
| Required exports | `craft_abi: () -> i32`, `craft_alloc: (i32) -> i32`, `craft_free: (i32, i32) -> ()`, `craft_call: (i32) -> i32` |
| Build-time export | `craft_descriptor: () -> i32`, optional. Checked for its type when present. Never called by a host (section 7.1) |
| Optional export | `_initialize: () -> ()`, called once after instantiation, for C and C++ static constructors |
| Other exports | Ignored. The host never calls them |
| Counts | Functions within `module.functions` (100,000); data segments within `module.data` (1,024); active data inside the initial memory |
| Custom sections | `name`, `producers`, `target_features` allowed; others within `module.custom` (4 MiB in total) and ignored. No custom section carries meaning: there is no descriptor section |

### 5.3 The on-disk code cache

```text
<store>/cache/<compat>/<module-sha256>.guarded.cwasm
<store>/cache/<compat>/<module-sha256>.guarded.cwasm.mac
```

| Part | Rule |
|---|---|
| `<compat>` | Full SHA-256 over the engine compatibility identity, kit cache schema, target, relevant CPU features, interruption mode and build flags. Exclude earlier cache generations. |
| `<module-sha256>` | The member hash from `members[]`: the artifact is tied to the bytes the user approved |
| `.mac` | Use a per-install host secret outside the cache and outside all plugin scopes. Authenticate a domain tag, full compatibility identity, verified module digest, artifact length and artifact bytes using HMAC-SHA-256 with canonical framing. Only the trusted compiler writes entries. |
| Load | Read the bounded artifact into a private owned snapshot. Verify the tag on that exact snapshot before deserializing the same bytes. Never map a user-mutable file as compiled code. If the key, trusted origin or immutable snapshot is unavailable, compile the verified Wasm bytes and skip disk reuse. |
| Miss or mismatch | Delete the entry, compile from the verified member, write artifact then MAC through temporary names and renames |
| Eviction | Entries of removed packages go with the package. `<compat>` folders other than the current one are deleted at start. Size cap 2 GiB, least recently used first |

[Wasmtime's module safety contract](https://docs.rs/wasmtime/latest/wasmtime/struct.Module.html#method.deserialize_open_file)
requires mapped artifact files to remain unchanged through module lifetime. An open handle and an earlier
digest check cannot guarantee that. Keep deserialization behind one private constructor for authenticated
local compiler output. Cap read size before allocation and charge the private copy through load. A cache
hit carries no proof of activation, grant or available resources. Recheck those separately. Benchmarks
must include snapshot and authentication costs. P§2.5 measured a different load path.

Test replacement before read, modification during read, modification after verification, mismatched
compatibility, key loss and an artifact supplied as an ordinary package member. Only the authenticated
snapshot can reach deserialization. On any failure use the verified source or report unavailable.

The describe cache of API 3 (`wasm_cache.rs:59-72`) goes: a host reads what a package contains from `plugin.json`
only (D1).

### 5.4 Guarded Wasmtime

Use the guarded epoch configuration for ordinary desktop execution and the separately pinned fuel configuration for replay (D115). Build Wasmtime with default features disabled and enable runtime, Cranelift, std and parallel compilation. Enable the pooling-allocator feature only for qualified fresh-per-tile execution. Leave the remaining optional features off.

```rust
fn wasmtime_config(allocation: InstanceAllocationStrategy) -> wasmtime::Config {
    let mut c = wasmtime::Config::new();
    c.strategy(Strategy::Cranelift).cranelift_opt_level(OptLevel::Speed);
    c.cranelift_nan_canonicalization(false).compiler_inlining(Inlining::No).parallel_compilation(true);
    c.consume_fuel(false).epoch_interruption(true);
    c.wasm_simd(true).wasm_bulk_memory(true).wasm_multi_value(true).wasm_reference_types(true);
    c.wasm_relaxed_simd(false).wasm_threads(false).wasm_function_references(false).wasm_tail_call(false);
    c.wasm_memory64(false).wasm_multi_memory(false);
    c.wasm_gc(false).wasm_custom_page_sizes(false).wasm_wide_arithmetic(false).concurrency_support(false);
    c.memory_reservation(4 << 30).memory_may_move(false).memory_init_cow(true).signals_based_traps(true);
    c.max_wasm_stack(256 << 10).wasm_backtrace(true).generate_address_map(true).debug_info(false);
    c.allocation_strategy(allocation);
    c
}
```

P§1.3 documents the engine settings. The explicit feature switches follow `craft-wasm-1`. Keep `cranelift_nan_canonicalization(false)`. Finite outputs are the bit-equality contract and NaN payloads are unspecified. Section 8.6 still rejects nonfinite float outputs. `wasm_reference_types(true)` also admits `externref`; the type walk of section 5.2 refuses it
before compile. Four points matter here:

- `memory_reservation(4 << 30)` with `memory_may_move(false)` fixes the base address of a linear memory for life.
  The reservation is address space, not memory, and covers the largest memory a module may declare (4 GiB). Host
  slices remain scoped to one borrow. Revalidate every range after guest execution or memory growth.
- `max_wasm_stack` is `module.stack` (256 KiB).
- On-demand allocation with one `InstancePre` per module and configuration took 7.3 µs through an empty first call in P§2.5. The internal engine uses OnDemand for ordinary execution. It selects Pooling with bounded slots only for a clean-memory fresh-per-tile path qualified under §6.4. W09 M2 exceeded its per-tile overhead gate with on-demand allocation, and dirty-memory cases exceeded it with either allocator.
- Backtraces and the address map are enabled. Measure their artifact size and cost with the production flags.

**Execution policy (D115).** Use guarded execution for every guest entry including descriptor extraction,
initializers, allocation, cleanup, pixel kernels and offline audio. Arm the store before instantiation or any
other executable step. Never expose a configuration switch to a package, application, user or developer tool.
Ordinary desktop scheduling domains use the same guarded epoch policy. Replay uses the separate fuel profile in §12.2.

A compute instance comes out of a pool only through `Pool::checkout(worker, spec)`. The kit issues a
`Worker` on its own compute threads. The app cannot drain the queue on a UI thread. Keep per-call ownership
and worker scheduling independent from compilation. A trap never retries the same guest to obtain a trace.

## 6. Instances

### 6.1 Creation and memory

Creating an instance is `InstancePre::instantiate` into a new `Store`, a check that `craft_abi()` equals the
manifest's `api`, `_initialize` if exported, and one `craft_alloc` for the control block.
P§2.5 timed a small no-op through the linker (7.8 µs) and `InstancePre` (7.3 µs).
Neither includes this full sequence. Measure readiness and the first validated result separately.

```text
linear memory: one, 32-bit, not shared, base address fixed, at most budget.memory bytes
  data segments, shadow stack, guest heap
  inside the heap, reserved by the host through craft_alloc and kept for the instance's life:
    control block    1,088 bytes: descriptor (56) + span table (64 × 16)
    request area     grows to the largest request seen, at most wire.frame (256 KiB)
    reply area       the largest reply_max of the phases called, at most wire.frame
    lent buffers     one reservation per buffer role and size, reused across calls
    stream areas     streaming@1 only: the onset table and the staging area (section 6.6)
  inside the heap, owned by the guest:
    its state; one host-reply scratch of wire.frame bytes (session context only)
```

`craft_alloc` returns 16-byte aligned blocks. The host asks for 48 bytes more than it needs and rounds the address
up, so every host-reserved area starts on a 64-byte boundary. All host reservations happen between calls. A
live stream makes all of them in `Stream::arm` and none after.

**Ordinary desktop Wasm memory (D62).** For web and armed audio use the upfront reservations in §10.2.
Each desktop store has a `ResourceLimiter` with the instance's cap, and draws on one account per
`Engine`, the plugin memory pool `memory.pool` (both mechanisms kept from `wasm.rs:35-115`). The unit is linear-memory
bytes: lent buffers live in linear memory, so one number covers the guest's heap and every buffer it was lent. The cap
is the `memory` of the instance's budget (section 10.2). The pool is charged for the bytes an instance has grown to,
plus any pre-reserved growth, counted once. A `memory.grow` beyond the cap or available credit
returns −1 without parking inside the guest. Keep independent copies charged after store disposal.

### 6.2 Authority contexts

**Definition (D117).** The host mints an opaque `Authority` for an exact execution scope. Start with installation,
approved digest, variant, entry, app session and user profile. Include the live document instance or an explicit
documentless binding, audience, grant and scope generations, invocation origin and the effective input and
Include narrower bindings such as an individual placement, a selected region, a temporary pick, a private view or a bound draft. A tile rectangle, time sample or channel within that admitted scope is request work. A genuine change of grant or binding still requires separate authority. Compare host identities and generations. Window titles, labels and
equal content digests do not establish equal authority.

1. A guest cannot choose its authority. No mutable memory, table, global, pending call, handle, retained UI
   state or unchecked result crosses this boundary. Only immutable validated code can be shared directly.
   Issue new IDs on close and reopen, scope changes and revocation. An unknown comparison requires a fresh
   instance. Preserve the app's own stable object references separately.
2. Contexts are fixed for their lifetime. A session action that can receive a one-shot input uses a disposable
   invocation instance from the start. Bind each scoped response to that call and record it as a restriction
   on all subsequent deliveries. A reusable instance cannot accept a wider pick in place. The host can instead
   stage a new action in a disposable instance with reviewed inputs. Never widen an existing grant.
3. `Engine::retire(authority)` closes admission and publication, invalidates pending replies, views, watches and
   derived partitions, then stops all its guest work under section 10. The host indexes affected contexts by
   source, so closing a document or revoking a grant also retires dependent Jobs and streams. A package-wide
   disable sweeps every context. Unrelated entries retain their grants.
4. Session records, Job updates, cached data, placement state and document changes cross the boundary only
   through the [gate](permissions.md). No grant or handle follows a value. A generation change between
   validating and delivering the value discards it. Apply this to browser message ports and native process
   leases too. See [isolation cases](research/entry-isolation.md).

### 6.3 The session instance

Use one serial **session actor** per package installation, app session and profile. Each `Session` is a
scoped sender into that mailbox. Dispatch on the host-issued authority before consulting mutable state.
Key coalescing and completion by authority, mount and generation. One actor controls order and back-pressure.
It grants no cross-entry access.

| Aspect | Rule |
|---|---|
| Thread | One kit thread, `craft-plugin-<n>`, created on the first session call, 1 MiB stack. It exits after 60 s with an empty mailbox; the instance stays and the next message starts a thread again |
| Instance | Lazy guarded instance per live authority. Charge every instance separately. Reuse only on exact identity, retire on scope loss. |
| Mailbox | Bounded by `session.mailbox`: 256 messages or 4 MiB of request bytes, whichever comes first |
| Order | One message at a time, in send order. A reply is posted before the next message starts |
| Classes | *Ordered* (commands, clicks, text input, lifecycle) is never dropped or reordered. *Latest* (pointer moves, selection or time changes, redraw requests) carries a key; replace only the contiguous tail with the same authority, mount, generation, target, gesture and revision. Never move an update ahead of an intervening message or replace ordered brush samples ([UI §1](ui.md)) |
| Back-pressure | `Session::send` never blocks. With the mailbox full, an Ordered message returns `Busy`. When the oldest queued message is older than `session.stalled` (5 s), the host marks the plugin's mounts "not responding" and offers Stop, which retires the actor's instances |
| Replies | Each completion carries the caller's token. The host drops a completion whose plugin generation, document or mount is gone (`forward.rs:157-204`, `Bound`, kept) |
| Life | Until the app session ends, the entry set is retired, a call fails hard (trap, hard stop, protocol fault) or a hot reload swaps it |

Jobs run outside the actor. Each uninterrupted segment has its own guarded instance and scoped authority
(section 11.5). A checkpoint can commit a unit without replacing that instance. Pause, stop, failure or final
completion ends the segment. Resume creates a fresh authority from checked inputs. Authorized observers
receive bounded progress events through the actor. Persist durable results through the scoped store. A
panel can stay responsive without retaining any of the Job's private memory.

### 6.4 Compute instances

Compute instances come in two forms (D9), matching the `Instances` classes of [kinds.md](kinds.md) section 1.3:
pixel, geometry and value Processors use **pooled** instances (`Instances::Pooled`, a `Pool`); an audio Processor
uses one **pinned** instance per placement (`Instances::PinnedAudio`, a `Stream`).

A **pool** per `(module, configuration, authority)` holds interchangeable instances.

| Rule | Detail |
|---|---|
| Checkout | `Pool::checkout` pops an idle instance or creates one. It never waits for another thread's instance. It prefers the instance this thread used last, so buffer reservations stay warm |
| Reuse | Require the same authority and identical admitted input scope. Pass tile, time and channel as checked work coordinates within that scope. Reuse requires verified reset of mutable guest state and rejection of stale bindings and pending work. Fresh-per-tile execution is eligible only with pooling allocation and a qualified workload that does not dirty guest memory. Measure first touch, warm calls and peak memory, and test tile, thread and instance-order invariance. |
| After any failure | Trap, stop, protocol fault or bad output: the instance is dropped, never returned |
| Idle | Dropped after 30 s, and least recently used first under memory pressure (section 11.4) |

For a pooled Processor, state that must outlive one call is owned by the host and reaches the guest as a buffer:

| State | Declared as | Who keeps it | How the guest sees it |
|---|---|---|---|
| **Cached** (a LUT, a kernel table, a resampled impulse response) | The kind’s `prepare` phase returns it as bytes | Host content cache keyed by digest, entry, prepare request and effective authority generation. Check that generation at private fill and at every consumption | A read-only input buffer on each `run`. Refill from the trusted host under §8.4 |
| **Feedback history** (simulation, feedback; D83) | In the plan, under `feedback@1`: an array of previous outputs with a declared layout, at most `feedback.history` (8) deep. The contract is `history_array` in [compute.md](compute.md) section 7; the state class is Stream ([kinds.md](kinds.md) section 1.6) | The host, per placement. Keep up to `replay.interactive` (32) recent steps or `replay.offline` (4,096) offline, subject to admission. Older checkpoints may use the host-only index. Replay on miss (D130) | Read-only input spans for the previous states and an output span for the next one, lent to whichever pooled instance runs the step. Nothing is advanced in place, so a failed step leaves the history as it was. On the GPU path the history stays on the device and never enters an instance |
| **Plugin data on the placement** (D32, D59) | `cx.data::<T>()` for the typed value; `g.blob(name, range)` in `plan` for a range of a named blob | The document's managed store. Only session code of the same package writes it | A read-only input buffer (section 8.8) |

A `Stream` is the pinned form: a pool of one that is never shared, one per audio placement. Its rules differ from a
pool's because the audio thread cannot wait, allocate or call out:

| Rule | Detail |
|---|---|
| Signal state | Lives in the instance's own memory: filter histories, delay lines, voices. The host never copies it on the audio thread and preserves it across contiguous blocks. Reset at a discontinuity |
| Saved state | None in the instance. The host supplies `Audio::State` from `opaque_state` and typed placement data separately at preparation or approved block boundaries ([kinds.md](kinds.md) sections 1.6 and 2.5). The instance is never checkpointed and never serialises itself on the audio thread |
| Arming | Off the audio thread, reserve the declared memory, touch the committed pages and preload heads and keep them resident under `audio.resident`. Check scheduling and stop support, warm up and restore the initial signal state before enabling playback. Refuse live arm with a reason if qualification or reservation fails. Disallow `memory.grow` until disarm |
| Timing | Live: the deadline, the stop and the trap rule of section 11.6. Keep valid late output for an open destination. Offline uses §11.7. `memory` is fixed at `arm`, `output` is the block and `host_calls` is 0 |
| Sample streams | Under `streaming@1` the instance holds an onset table and a staging area; the sample frames come from a host pool outside it (section 6.6) |
| Configuration | Guarded live on the audio thread, guarded offline on a kit-owned worker |

### 6.5 Retirement

`Retiring` is the engine's one teardown path. For each instance of the authority: close admission, cancel queued
calls (completed as `Retired`), signal cancel to running calls, stop a call that does not end in time (section
10.5), drop the store, return its bytes to the pool, release the package lease when the last user is gone.
Retirement never calls into the guest. There is no shutdown callback to hang in.

### 6.6 Stream pages (`streaming@1`)

D110 and D121 apply to the [SDK stream calls](sdk.md#59-audioeffect-audioinstrument-noteeffect).
The processor never waits, imports a service or maps a page. All operations below use storage reserved
before arm. The same limits apply to a native variant and to offline playback.

**Binding.** A set names exactly `slots` ordered regions. Resolve the whole [program](persistence.md#bank-index-version-1)
under [verified authority](permissions.md#audio-source-verification). Require nonempty sources, positive
channel counts and finite positive sample rates. Validate format, lengths, seek bounds, decoder workspace
and finite decoded samples. Tag every request and completion with the binding, source content and
authority generations plus cursor generation and requested interval. Match again before use. A digest
alone grants nothing. The loader sees gated `SampleSource` objects. The guest sees opaque slots.

| Reservation | Admission and charge |
|---|---|
| Regions and cursors | `stream.slots` (1,024) bounds the sum of declared regions and separately the active playback cursors per placement. Several cursors can read one region. Count waiting and fading voices too. Reserve cursor records and both bounded single-producer/single-consumer rings before arm |
| Host pages | Interleaved f32 in source channel order. Charge whole `stream.page` pages (4,096 frames), including the zero-padded last page. Share only identical authorized content, decode profile, channel order and page number under the same effective authority. Evict only unprotected pages |
| Preload | Pin `ceil(min(preload, length) / stream.page)` pages per region under `stream.preload` (8,192 source frames by default, up to 65,536). Padding never extends playable length. Keep heads and live instance memory resident under `audio.resident` |
| Pool | Charge distinct pinned pages plus reserved read-ahead, random pages and protected fades to `stream.pool`. On desktop reserve one quarter of RAM by default beside `memory.pool`. A user increase must keep both pools together within three quarters of RAM. On web charge inside `memory.pool.web` (1 GiB ceiling). Refuse an insufficient pool before arm. Show free bytes only in trusted host UI |
| Onset table | Copy the first `min(preload, 2 × M, length)` frames per region into private instance memory once, where M is the prepared maximum call size. At M = 1,024, 1,024 stereo regions require at most 16 MiB. This enables an immediate start without touching the loader |
| Staging | Reserve up to `stream.fill` (1 MiB) per graph block per placement for scheduled source intervals plus whole random pages. Charge both onset and staging to `needs.memory_max`. Count transport copies separately. Reusing the onset table costs no new copy |
| Commands | `stream.requests` (64 per graph block) shared by starts, seeks, stops and new random requests across all spans. Mirror remaining credits in the SDK. Refusal returns a typed error without changing the cursor. Latch a capacity flag separately from the list on refusal or an author-reported preflight loss. Report it live and fail the block offline. A refused stop leaves the token live for retry |

**Positions and admission.** Use checked arithmetic throughout. Convert a finite positive rate in source
frames per output frame once to unsigned Q32.32, nearest with ties to even. Refuse overflow or rounding
to zero. Keep a u64 whole position plus fractional phase, using widened products. From position p a read
of n output frames covers source indices `[ceil(p), ceil(p + n × rate))`, clipped at EOF. Advance by
the exact fixed-point product. At half speed the first two one-frame reads supply sample zero then no
new sample. Both advance. Keep causal interpolation history in the guest and include any filter delay
in reported latency. At EOF report only the output frames up to the end, then retire the cursor. Stopping a cursor that
reached EOF or completed its fade in this call succeeds locally without spending a command.

1. Before each call, copy only the scheduled source frames and any due random page into staging once.
   Give the guest a table of tokens, positions, availability, source spans and remaining credits.
   Bound cumulative reads of each cursor by the span's output length. A stop can leave a staged suffix unused.
   Report copied bytes and cursor advances separately. Use adjacent span endpoints without rounding twice.
2. Admit a start only when `ceil(M × rate) × channels × 4` bytes fit alongside existing reservations
   and accepted random pages. Reserve pool credit for the worst page alignment of two maximum spans plus
   the declared fade at this rate. Preserve existing voices first. Retain block charges already spent on
   a stopped voice. Reuse only freed future credits. Admit a seek only after securing its replacement
   schedule. Refuse invalid offsets, rates, unavailable slots and capacity before changing anything.
3. During a call the SDK reads only the supplied tables and accumulates an ordered request list. Validate
   identities, capacities, lengths and cursor advances independently on return. Commit once with the
   validated output. A malformed list traps. Keep accepted work due if the loader ring is temporarily full.
   Coalesce superseded reads by cursor. A seek takes effect at the next graph block boundary. Stop ends access
   immediately. Retire old cursor generations on seek, stop or reset and ignore delayed replies.
4. The host loader reads ahead from each active cursor. Prioritize the least remaining playable time.
   Issue bounded cancellable broker reads independently of render workers. A slow source cannot monopolize
   the loader. Drop old generations on return. Hold charges for blocked I/O through disposal. Refuse admission
   when isolation of other sources or timely cancellation of the waiter cannot be demonstrated.

| Case | Required outcome |
|---|---|
| Immediate start | Require onset coverage from the requested offset for the first call and contiguous protected supply for two maximum spans plus `fade` output frames, clipped at true EOF. Otherwise queue the accepted start for a later graph block. Before onset, live reads advance zero frames. No invented attack |
| Live shortage | Before each span test supply for this span plus **M** plus `fade` at the carried phase, or the whole remainder to EOF. On shortage latch `pending` before consuming the protected fade. Keep that reserve until the entry finishes fading over exactly `fade` output frames, even across calls. Then end the cursor. Never restart from a late page. Natural EOF needs no fade. Show one miss per episode on the [disk meter](ui.md#97-audio-meter-and-bypass). A miss alone never traps |
| Random access | Validate the page number against real length. Reserve its entire payload and a command before accepting. First request returns `Pending` through this graph block even if cached. Stage for the next block, or keep pending live until ready. Repeated requests for an outstanding page share the reservation. A `Ready` borrow ends at the next mutable block operation. Release staged page credits after the delivery block. Cancel outstanding pages on reset or retirement. |
| Offline | Under [§11.7](#117-offline-audio-and-cancellation) wait between blocks for every due interval and page. The first random request still returns `Pending`, with delivery due next block. A start outside onset may be scheduled for that next block. An early read, refused command or stale cursor fails the render even if guest code ignores the error. No silent shift, retry of advanced DSP, capacity loss, pending sequential read or disk fade. Choose a smaller graph block **before** preparing if necessary and record its control schedule. Splitting an admitted block cannot refill credits |
| Changed | On a changed file close new starts and reads from that source. Retire outstanding fills. Live voices may only drain already protected verified samples into a fade. Notify the session with `FileError::Changed` and require rebind. Abort offline. Revocation instead closes all delivery immediately, including onset copies, queued output and fades. Retire every dependent instance |
| Formats | The host loader decodes these lossless formats, and only these: WAV, as RIFF or RF64 and including Broadcast Wave and the extensible header, with integer PCM of 8, 16, 24 or 32 bits or IEEE float of 32 or 64 bits; AIFF and AIFF-C, uncompressed integer PCM or `fl32` and `fl64` float; and native FLAC. `tx.bind_streams` refuses any other format for a Wasm entry with `Unsupported`. Other direct decoders require [separate qualification](native.md#sample-pages) within the native placement. Otherwise refuse or explicitly rebind a preconverted source |
| Native helper | Copy the same scheduled intervals and admitted random pages into the exclusive helper's prepared region. Apply [native §8](native.md#8-real-time-audio) for transport, scheduling and admission |
| Web | Keep the pool and loader on the app side. Transfer verified pages to the offline worker under §12.3. For a future worklet test ring and port delivery independently under load. Isolation alone cannot prove delivery by the required cycle. Withhold live streaming |

## 7. The ABI

The spine fixes four run-time functions, an optional Wasm descriptor export and at most one import. API 4 keeps API 3's alloc, free and
call pattern with a new call descriptor. P§4.1 proposed five exports named `craft_reserve`, `craft_release` and
`craft_dispatch` and no import. This chapter uses the spine's names and import, as [native.md](native.md) and
[tooling.md](tooling.md) do, and takes from the research the lending rules and the fixed-struct hot path.

### 7.1 Exports and the import

```c
uint32_t craft_abi(void);
uint32_t craft_alloc(uint32_t len);
void     craft_free(uint32_t ptr, uint32_t len);
uint32_t craft_call(uint32_t call);

uint32_t craft_descriptor(void);

__attribute__((import_module("craft"), import_name("host_call")))
uint32_t craft_host_call(uint32_t call);
```

| Symbol | Contract |
|---|---|
| `memory` | The module's one linear memory |
| `craft_abi` | Returns 4 |
| `craft_alloc` | Returns the offset of `len` bytes aligned to 16, or 0 for failure or `len == 0`. Called by the host only between calls |
| `craft_free` | Returns a block with its original length. `(0, 0)` is a no-op |
| `craft_call` | `call` is the offset of a `CraftCall`. Runs one call. Returns a status |
| `craft_descriptor` | Build time only, optional. Returns the offset of a `u32` little-endian length followed by that many bytes: the package descriptor in the wire's binary encoding ([tooling.md](tooling.md) sections 2 and 12). Computed with no host call, and the same bytes on every run |
| `craft.host_call` | `call` is the offset of a `CraftCall` the guest filled in. Performs one host call. Returns a status |

Both directions of a run-time call use the same call descriptor. One struct is generated, laid out and tested. The
Rust SDK for Wasm emits all five exports from `craft_plugin::export!(plugin)`, where `plugin` returns the `Plugin` builder
(D2; [tooling.md](tooling.md) section 2).

**The descriptor export (D1, D40).** Only `craft-ext` calls `craft_descriptor`, on the author's machine:

| Rule | Detail |
|---|---|
| Who | `craft-ext build`, once per build: use that result for the Wasm entries in `plugin.json` (D1, D40, D164). `craft-ext pack --twice` checks two independent build descriptors byte for byte (C0430). Packing itself never calls the export. Rows with no Wasm code use checked static descriptions. Hosts, installers, the browser bridge, the native helper and `craft-ext inspect` on a packed file never call it; they read `plugin.json` |
| Where | `craft-ext`'s own `Engine`, guarded configuration, after static validation (§5.2). In a fresh instance under the same limits, check `craft_abi() == 4`, run optional `_initialize` once and then call `craft_descriptor` once. No `craft_call` or host-side guest allocation |
| Host calls | `craft.host_call` is linked to a function that traps. Any attempt to call the import, including in `craft_abi` or `_initialize`, fails with C0120 |
| Limits | `describe.elapsed` (1 s) and `describe.memory` (64 MiB of linear memory) ([tooling.md](tooling.md) section 2). Over either fails with C0121 |
| Traps | Another trap, including an abort, fails with C0123. This export has no reply envelope or panic channel |
| Result | Check four readable bytes first (C0122), then the unsigned payload length against `wire.descriptor` (1 MiB, C0124), then the complete range and exact decode (C0122). Widen before adding. Copy once and discard the instance |
| Without it | A module that does not export it supplies its entries as `[[static_entry]]` rows in `Craft.toml`. A module described both ways is refused (C0110) |

**How a host is kept from calling it.** Two mechanisms, each tested:

1. **The call path cannot name it.** The engine finds exports through a closed enum, `RuntimeExport { Abi, Alloc,
   Free, Call, Initialize }`, never by a string a caller supplies. The function that calls the descriptor export
   lives in a separate type, `Describer` (section 15), compiled only with the engine's `describe` feature.
   `craft-plugin-host`, the adapters and the native helper depend on the engine without that feature; only
   `craft-ext` enables it. The kit's dependency test (`describe_feature_is_tool_only`) reads `cargo metadata` for
   `craft-plugin-host`, `craft-plugin-adapter`, `craft-plugin-helper` and the EffectCraft adapter crate and fails if
   any resolves `craft-plugin-engine` with `describe`. The browser bridge's export list is generated from the same
   enum.
2. **A behavioural test proves it.** The test module `descriptor_tripwire` exports a `craft_descriptor` that
   executes `unreachable`. The engine suite verifies, installs, opens, binds, prepares and instantiates it, runs
   every phase of each of its entries, hot-reloads it and retires it, on guarded Wasmtime and in the
   browser runtime, and `craft-ext inspect` reads its packed file. Each run asserts that the trap counter is zero.
   The same module under `craft-ext build` must trap, which proves the tripwire is armed.

### 7.2 The call descriptor

```c
typedef struct {
    uint32_t size; uint16_t revision; uint16_t flags; uint64_t instance; uint64_t call;
    uint32_t request; uint32_t request_len; uint32_t span_count; uint32_t spans;
    uint32_t reply; uint32_t reply_cap; uint32_t reply_len; uint32_t reserved;
} CraftCall;

typedef struct { uint32_t ptr; uint32_t len; uint32_t slot; uint32_t access; } CraftSpan;
```

| Offset | Bytes | Field | Meaning |
|---:|---:|---|---|
| 0 | 4 | `size` | 56 |
| 4 | 2 | `revision` | 1 |
| 6 | 2 | `flags` | Bit 0 `COMPUTE`: host calls are forbidden. Bit 1 `REALTIME`: the guest must not allocate or log. Bit 2 `REPLAY`: the call is a determinism replay. Others zero |
| 8 | 8 | `instance` | Non-zero id of this instance, chosen by the engine |
| 16 | 8 | `call` | Non-zero id of this call. Unique in the engine's life |
| 24 | 4, 4 | `request`, `request_len` | Offset of the request, aligned to 16, and its length in bytes |
| 32 | 4, 4 | `span_count`, `spans` | 0 to `wire.spans` (64), and the offset of that many 16-byte span records |
| 40 | 4, 4 | `reply`, `reply_cap` | Offset of the writable reply area, aligned to 16, and its capacity |
| 48 | 4 | `reply_len` | Written by the callee. Zero on entry |
| 52 | 4 | `reserved` | Zero |

A span is `ptr` (0), `len` (4), `slot` (8), `access` (12). `access` is 1 for input (the callee reads), 2 for
output (the callee writes every byte it is told to), 3 for in place. Slots are unique and ascending. A zero-length
span has `ptr == 0`. The control message says what each slot holds (section 8); the span says only where it is.
This is the one call descriptor of the system (D49). Wasm and native share it: [native.md](native.md) section 3
follows it with pointer-width fields in place of the 32-bit offsets and adds the helper's trampoline field, and
[tooling.md](tooling.md) section 12 gives it to non-Rust guests. Native revision 1 does not offer access 3.

Statuses of `craft_call`: **0** a complete reply was written (it may be an application error); **1** invalid
descriptor; **2** reply area too small; **3** the guest attempted a forbidden host call. Anything but 0 is a
protocol fault: outputs are discarded and the instance is dropped. The host never calls again to discover a size,
because every phase has a `reply_max` in the registry. After the call the host reads exactly one word from the
descriptor, `reply_len`, and checks it against its own copy of the capacity. It never re-reads an offset or a
length from guest memory.

### 7.3 Request, reply and phases

A request is an 8-byte header and a body. A reply is a 16-byte header, a body and an optional log tail.

```c
typedef struct { uint16_t entry; uint16_t phase; uint32_t body_len; } CraftRequest;
typedef struct { uint16_t status; uint16_t reserved; uint32_t body_len; uint32_t log_len; uint32_t reserved2; } CraftReply;
```

- `entry` is the index in the manifest's `entries` array. `phase` is a `PhaseSpec.id` of the entry's kind; the
  engine reserves none. An unknown pair is answered by the SDK with error `Unsupported`.
- `status`: 0 `Ok` with the phase's reply type as body; 1 `Error` with an `Error` record; 2 `Panic` with a `Panic`
  record (section 7.6).
- The log tail is `log_len` bytes of UTF-8 lines, each starting with one level byte, at most `wire.log` (4 KiB) per
  call. It lets a Processor log without a host call. A `REALTIME` call writes none.

#### Completing a call

First honor host stops and recorded protocol faults. A trap or nonzero transport status
can never deliver a result. On transport success require zero reserved fields and exactly
`reply_len = 16 + body_len + log_len` within the original capacity. Use checked wide sums
and §7.5 padding. Decode only the body selected by status. Reject unknown tags, bad padding,
forbidden tails and trailing bytes. Only `Ok` proceeds to output checks (§8.6), followed
by the host's final generation and authority check. Discard all staged outputs on error,
including in-place copies. Keep earlier confirmed Job units and handoffs separate.

Generate `reply_max` for the entire frame. Cover the largest permitted padded success,
error or panic body plus header and allowed tail. Reserve it before entry. Refuse registry
rows that exceed `wire.frame`. Size host replies similarly with an 8-byte header and no log.
For a batch check the combined worst case with item framing **before** serving any item.
Reduce the batch if necessary. Never repeat a call for lack of space.

There is no `describe` phase. A host learns what a module holds from `plugin.json` alone (D1); the descriptor export
of section 7.1 is not a phase and is never reached through `craft_call`. A Processor's `plan` and `prepare` run in
the compute context. Its `run` uses a kit-owned worker (section 5.4). Session kinds define their
own phases in [kinds.md](kinds.md).

#### Pure migration

For each declared Wasm converter generate a kind phase `migrate_state` or `migrate_data`
with host calls disabled. The host dispatches it only from the [reviewed upgrade](persistence.md#one-upgrade-plan).
It is unavailable to ordinary invocations, replay requests from guests and the open path.
For bounded pure migration, use fresh pinned wasmi per channel with `COMPUTE` alone, a trapping host import and no capture, session, clock, random source, native fallback or previous instance. This converter has its own finite fuel allowance and is independent of the Wasmtime capture replay profile. A helper entry without a
declared compatible Wasm converter can use only host rules. Never infer a Wasm implementation
of the ordinary kind from a conversion phase.

Bind the target entry, row index and channel versions in the generated request. Use format
64 (raw bytes) spans for a copied input and disjoint output capacity. Write the
entire output span, zeroing unused capacity. Return the used length in the reply. Bound each control frame by `wire.frame` (256 KiB). Verify the length, declared
schema, zero tail and complete decoding of the used prefix before staging. Reject a log tail. No placement
frame, blob pages or handle enters the instance. Apply `migration.memory` (64 MiB including
both capacities, heap and scratch), `migration.fuel` (10 million units) and
`migration.elapsed` (1 s) for each conversion, including allocation and cleanup. Meter the
entire instance lifetime without resetting fuel. Charge host validation, copies, retained
results and simultaneous stages separately. Retire cancelled calls and reject late replies.
Replay capture rules do not authorize migration inputs.

### 7.4 Host calls

Allowed only when the call's `PhaseSpec.host_calls` is true, which is never in the compute context. In a compute
instance the import is linked to a function that traps with `HostCallInProcessor`. In a session phase without
host-call rights it returns status 3. Latch a fatal import fault in the enclosing call on
any nonzero import status, even if the guest ignores it and returns a well-formed success.
Serve no further requests after a fatal fault.

The guest fills a `CraftCall` in its own memory: the same `instance` and `call` as the call being served, a
request, up to `wire.host_spans` (8) spans, and its reply scratch of `wire.frame` (256 KiB). The request starts with:

```c
typedef struct { uint16_t op; uint16_t flags; uint32_t body_len; uint32_t sequence; uint32_t reserved; } CraftHostRequest;
typedef struct { uint16_t status; uint16_t reserved; uint32_t body_len; } CraftHostReply;
```

| Field or rule | Meaning |
|---|---|
| `op` | For an ordinary request, index into the entry's operation table (section 2.4). An index past the table is `Unsupported` |
| `sequence` | Starts at 1 and increases by one for every request. Reject a gap or repeat. A saved checkpoint ends the unit and resets the sequence to 1 for the next unit in the same `craft_call`. Identify each request by segment call id, unit index and sequence in captures and helper traffic (D101, section 11.5) |
| `flags` | Zero for one operation. Bit 0 alone selects `BATCH`, with outer `op` zero and one sequence number. Reject any other flags. The outer zero never selects a table row in this form. |
| `BATCH` | Concatenate 1 to `wire.batch` (64) records `{ op: u16, reserved: u16, body_len: u32, body }`, each padded to 8 bytes. Use the actual operation index per item. On outer success return one padded `CraftHostReply` and body per item in order, including typed errors. An outer error yields no item list (§9.3). |
| Bulk data | Goes in spans, never in the body. The guest names ranges of its own memory: access 1 for bytes the host reads, access 2 for a range the host fills. The reply reports how many bytes were filled, as `read` does, so no call is repeated to learn a size. On the native helper a span must lie inside a prepared region ([native.md](native.md) section 5); the SDK's `cx.scratch(len)` returns a suitable range on both |
| Return status | **0** a reply was written; **1** invalid descriptor; **2** reply area smaller than the operation's `reply_max`; **3** forbidden phase. All nonzero statuses fail the call |

For transport 0 require `reply_len = 8 + body_len`, zero reserved fields and status 0
for the typed result or 1 for a bounded `Error`. An ordinary refusal such as `Denied`
is a typed error. It never requires a second request. A malformed body with intact
framing may receive `BadMessage`. A broken envelope, call identity or sequence is fatal.

While the import runs the host does not enter the guest: no `craft_alloc`, no other message. API 3 allocated the
reply inside the guest during the import (`wasm.rs:319-366`); API 4 writes into space the guest already owns.

### 7.5 Control message encoding

One binary encoding for every message, generated from the registry. A fixed record made only of fixed-size fields has
the same layout as the `#[repr(C)]` struct. Use checked offsets for fixed fields and sequential
decoding for variable ones. This replaces the JSON of API 3 (`K/crates/plugin-sdk/src/wire.rs:23-163`) and
removes the "encoding" switch P§4.1 proposed.

| Type | Encoding | Alignment |
|---|---|---|
| `bool` | One byte, 0 or 1 | 1 |
| `u8` to `u64`, `i8` to `i64` | Little endian | Own size |
| `f32`, `f64` | IEEE 754, little endian. Must be finite unless the field is declared `raw` | Own size |
| `enum` | `u16`. Closed: an unknown value is `BadMessage`. Open: an unknown value decodes as `Unknown(n)` | 2 |
| `handle` | 16 bytes, the 128-bit selector of [permissions.md](permissions.md) section 5 | 1 |
| `buf` | `u32` slot number in the call's span table | 4 |
| `string` | `u32` byte length, then UTF-8 bytes. No terminator. Declared maximum; without one, `wire.string` (4,096 bytes) | 4 |
| `bytes` | `u32` length, then bytes. Declared maximum | 4 |
| `list<T>` | `u32` count, padding to T's alignment, then the elements. Declared maximum count | max(4, T) |
| `option<T>` | One byte, 0 or 1, then padding and T when 1 | max(1, T) |
| Fixed record | Fields in declared order, each at its alignment. Size rounded up to the record's alignment | Largest field, at most 8 |
| Open record | `u32` padded body size in bytes, 4 zero bytes, then the body. Exclude the 8-byte prefix from that size | 8 |
| Closed union | `u16` tag, padding, payload. An unknown tag is `BadMessage` | max(2, payload) |
| Open union | `u16` tag, `u16` zero, `u32` payload size, payload padded to 8 | 8 |

| Rule | Detail |
|---|---|
| Offsets | Count from the start of the header. The engine places every header at an address aligned to 16 |
| Padding | Zero, and checked. A body is padded to a multiple of 8, and `body_len` includes it |
| Canonical | Output has one encoding for the selected schema minor. Equal normalized values give equal bytes, so a request can be hashed for the failure memo, a cache key or a capture |
| Exact consumption | Bytes left over after the last field of a fixed record, a list or the body are `BadMessage` |
| Bounds | A control message is at most `wire.frame` (256 KiB). The separate build descriptor uses `wire.descriptor` (1 MiB). Each message nests at most `wire.depth` (32) deep and names at most `wire.spans` (64) spans. Every count is checked against its declared maximum before anything is read or allocated |
| Strings and buffers | Strings are validated UTF-8. A `buf` must name a slot present in the span table with the access the field declares |
| Unknown fields | A fixed record has none by construction. An open record may gain fields at the end: an older reader skips bytes past the fields it knows, a newer reader fills missing trailing fields with declared defaults. An open union lets an older reader keep an unknown variant as `Unknown` (the `Widget::Unknown` rule of API 3, `wire.rs:2437-2624`, made general). Fields are never removed, reordered or retyped. Only view trees, display lists, package descriptors and event unions are open; compute requests are always fixed |

Mark eligible open records in the registry from their first release. For an open record,
start each revision's suffix **after the preceding padded body**. Compute that boundary
from the actual encoded fields, including variable lengths. Check the zero padding at every
known boundary. Only a complete boundary permits omission of later suffixes. Fill those
fields with frozen defaults. Reject a partial known suffix. An older reader skips an
unknown tail within the declared, aligned size. A minor addition must be ignorable by
that reader. Normalize a decoded value under the selected schema for semantic keys.

**JSON is a host-side mirror, never a transport.** `wire::json` converts any message to and from JSON using its
`TypeSchema`: field names as in Rust, unions as `{ "variant": { … } }`, 64-bit integers as decimal strings,
handles as 32 hex digits, `bytes` as base64, a `buf` as `{ "slot": n }`. Use this lossless form only inside the host or in synthetic replay. Apply
[diagnostic filtering](permissions.md#diagnostics-and-replay) before any other JSON output. A guest only ever receives and sends the binary form, in every build.

### 7.6 Errors, panics and traps

```rust
pub struct Error { pub code: u16, pub message: String, pub fields: Vec<(String, String)> }
pub struct Panic { pub message: String, pub file: String, pub line: u32 }
```

| Outcome | How it comes back | Instance afterwards |
|---|---|---|
| Success | `craft_call` returns 0, reply `status` 0 and outputs validated | Eligible for reuse only under §6 |
| Application error | `craft_call` returns 0, reply `status` 1, an `Error` within `wire.error` (message ≤ 1,024 bytes, ≤ 8 fields) | Only if §6 and the kind permit reuse after failure |
| Panic | A valid status 2 means guest-reported panic. Rust aborts trap. A bounded status 2 diagnostic written before an explicit abort can label that trap `Panicked` only as an untrusted hint. Without a readable record keep `Trapped`. Never recover output or inspect a terminated worker. Raw detail only under §14 | Dropped |
| Trap | Wasmtime returns a `Trap`: unreachable, out-of-bounds memory or table, stack overflow, bad indirect call, integer divide by zero or overflow, bad float conversion | Dropped |
| Stop | Trap `Interrupt` (epoch) on desktop Wasm, worker termination on web, process kill for the helper | Dropped |
| Protocol fault | `craft_call` returned 1 to 3 or an unknown status, or the reply fails to decode | Dropped |

Record origin separately from the numeric code. A guest can propagate a typed failure or
supply the same bytes itself. Only host evidence determines a stop, consent, suspension,
checkpoint, publication or retry. In particular a returned `Paused` cannot create a saved
cursor. A late success cannot overturn retirement. Use the [public mapping](sdk.md#81-errors-reports-and-logging).

Engine error codes are 1 to 63 in `ERRORS`. Kinds and operations use 64 and up.

| Code | Name: meaning | Retry | Code | Name: meaning | Retry |
|---:|---|---|---:|---|---|
| 1 | `BadMessage`: a message failed to decode | No | 11 | `OutOfMemory` from the instance cap or plugin pool. Keep free bytes in the host (§10.2) | After freeing, or after a raise |
| 2 | `BadBuffer`: a span or layout is out of bounds or inconsistent | No | 12 | `OverBudget`: output size or host-call count exceeded | No |
| 3 | `Unsupported`: unknown entry, phase or operation index | No | 13 | `Trapped`: guest trap, with the trap kind | No |
| 4 | `Forbidden`: host call in a phase that has none | No | 14 | `Panicked`: guest panic, host code only outside fixtures | No |
| 5 | `Denied`: the gate refused | After a grant | 15 | `BadOutput`: output failed validation (section 8.6) | No |
| 6 | `StaleHandle`: handle missing, expired or not this caller's | With a fresh handle | 16 | `NotReady`: module still compiling | When ready |
| 7 | `Unavailable`: optional operation not offered here | No | 17 | `Retired`: the authority was retired | No |
| 8 | `Busy`: mailbox, lane or app queue full | Later | 18 | `NeedsUserAction`: needs a gesture or a picker and the call has none | From a user action |
| 9 | `Timeout`: a time limit ended the call or the wait | By the user | 19 | `Quarantined`: the entry is suspended after repeated failures | After Retry |
| 10 | `Cancelled`: the caller cancelled | — | 20 | `Internal`: host bug, logged with a report id | No |
| 21 | `Paused`: the user paused the Job; returned by a checkpoint that was saved (section 11.5) | On Resume | | | |

### 7.7 ABI negotiation

1. Check the package API in every case. For each present module verify its descriptor revision
   (`code.wasm.revision` or the native ABI record). API 4 implements revision 1. Reject unknown
   revisions. A valid but unqualified triple remains unavailable without disabling another valid
   implementation. Asset-only packages need no module. `bind` checks `offer.apis` (§2.4).
2. At instantiation `craft_abi()` must equal the manifest's `api`. A mismatch is a package fault: the module is
   refused and the entry is Suspended with "manifest and code disagree".
3. The descriptor carries `size` and `revision` on every call. A guest that does not implement them returns 1.

A later revision may only append fields to `CraftCall`. Changing `CraftSpan` changes the array stride or layout
and requires API 5. A change to the meaning of a field, to an export or to the
encoding rules is API 5, and a host that loads both keeps both codecs side by side for a stated period.

### 7.8 Byte layout: `raster.effect` run on one tile

The body below is the fixed record the registry holds for the `run` phase of `raster.effect@1`. Its field list is
owned by [kinds.md](kinds.md); it is shown to fix the encoding. Entry 0, phase 3, a 256 × 256 output tile at
(512, 256) with host-derived reach of 8 samples per side, so the input is 272 × 272 at (504, 248). Format 1 is `rgba32f`, 16 bytes a pixel.

Descriptor at guest offset `0x00100040`: `size` 56, `revision` 1, `flags` `0x0001` (`COMPUTE`), `instance` 7,
`call` 90,412, `request` `0x00100500` with `request_len` 104, `span_count` 3 with `spans` `0x00100080`, `reply`
`0x00101000` with `reply_cap` 262,144, `reply_len` 0, `reserved` 0.

Span table at `0x00100080`:

| Index | `ptr` | `len` | `slot` | `access` | Holds |
|---:|---|---:|---:|---:|---|
| 0 | `0x00141000` | 8 | 0 | 1 | Packed parameters: `strength: f32 = 0.5`, `radius: f32 = 18.0` |
| 1 | `0x00200000` | 1,183,744 | 1 | 1 | Input plane, 272 × 272 × 16 |
| 2 | `0x00340000` | 1,048,576 | 2 | 2 | Output plane, 256 × 256 × 16 |

Request at `0x00100500`, 104 bytes:

| Offset | Bytes | Field | Value |
|---:|---:|---|---|
| 0 | 2, 2, 4 | `entry`, `phase`, `body_len` | 0, 3 (`run`), 96 |
| 8 | 8, 4 | `time.num: i64`, `time.den: u32` | 48,048, 24,000 |
| 20 | 4 | `scale: f32` | 1.0 |
| 24 | 8 | `seed: u64` | `0x000000005F21C3A9` |
| 32 | 2, 2 | `pass: u16`, `quality: u16` | 0, 2 |
| 36 | 4 | `params: buf` | slot 0 |
| 40 | 28 | `output: Plane` | slot 2, format 1, flags 0, width 256, height 256, row bytes 4,096, origin (512, 256) |
| 68 | 4 | `inputs: list<Plane>` count | 1 |
| 72 | 28 | `inputs[0]` | slot 1, format 1, flags 0, width 272, height 272, row bytes 4,352, origin (504, 248) |
| 100 | 4 | padding | 0 |

The guest reads the fixed offsets, list count and plane fields through the checked wire codec. It writes 1,048,576 bytes
at `0x00340000` and a 16-byte reply `{ status 0, 0, body_len 0, log_len 0, 0 }`, sets `reply_len = 16` and
returns 0. No allocation, no host call, no decoding loop.

### 7.9 Byte layout: a command that reads the selection

Entry 2 is a `command`. Phase 1 is `invoke`. The operation `doc.selection@1` is index 0 in the entry's operation
table. Field lists are owned by [kinds.md](kinds.md) and [document-api.md](document-api.md).

| Message | Offset | Bytes | Field | Value |
|---|---:|---:|---|---|
| **1. Host to guest**: `craft_call`, flags 0, request of 32 bytes | 0 | 2, 2, 4 | `entry`, `phase`, `body_len` | 2, 1, 24 |
| | 8 | 2, 2 | `trigger: enum`, `modifiers: u16` | 1 (menu), 0 |
| | 12 | 16, 4 | `gesture: handle`, padding | 16 bytes, 0 |
| **2. Guest to host**: `craft.host_call`. The guest's descriptor repeats `instance` and `call`, has no spans, and points at this 24-byte request and at its reply scratch | 0 | 2, 2, 4 | `op`, `flags`, `body_len` | 0 (`doc.selection@1`), 0, 8 |
| | 8 | 4, 4 | `sequence`, `reserved` | 1, 0 |
| | 16 | 4, 4 | `limit: u32`, padding | 256, 0 |
| **3. Host to guest**: written into the reply scratch, 56 bytes; the import returns 0 | 0 | 2, 2, 4 | `status`, `reserved`, `body_len` | 0, 0, 48 |
| | 8 | 8 | `revision: u64` | 1,042 |
| | 16 | 4, 32, 4 | `nodes: list<handle>` count, two handles, padding | 2, 2 × 16 bytes, 0 |
| **4. Guest to host**: the final reply, `reply_len = 16`; `craft_call` returns 0 | 0 | 2, 2, 4, 4, 4 | `status`, `reserved`, `body_len`, `log_len`, `reserved2` | 0, 0, 0, 0, 0 |

Between 2 and 3 the session thread is parked and the app thread serves the read at its next frame boundary
(section 9).

## 8. Buffers

### 8.1 Layouts

A buffer is bytes in a span plus a layout record in the control message. Layout records are fixed records in the
registry. Format codes are never reused.

| Family | Code | Layout | Element |
|---|---:|---|---|
| Raster | 1 | `rgba32f`: premultiplied alpha, linear light, working primaries of the document | 16 bytes |
| Raster | 2 | `r32f`: one channel (mask, depth, coverage) | 4 bytes |
| Raster | 3 | `rg32f`: two channels (motion, displacement) | 8 bytes |
| Raster | 4 | `rgba8`: straight alpha, encoded. For codecs and thumbnails | 4 bytes |
| Raster | 5 | `rgba16`: straight alpha, unsigned normalised. For codecs | 8 bytes |
| Raster | 6 | `r32uint`: one unsigned 32-bit value a pixel, for labels and object ids (D96). Never filtered or blended; every bit is kept | 4 bytes |
| Raster | 7 | `xyz32f` for signed Vector3 data. Three finite f32 values and four zero padding bytes. No alpha or colour interpretation | 16 bytes |
| Audio | 16 | `f32` planar: one plane per channel | 4 bytes a frame per channel |
| Audio | 17 | Events: `CraftEvent` records, the one event layout (D85, D109, X-081), sorted by sample offset and kind | 32 bytes |
| Text | 32 | UTF-8 text followed by a run table | Bytes, then 16-byte runs |
| Geometry | 48 | `path segments`: paths, contours and f64 cubic anchors (D22, D54) | 24-byte paths, 16-byte contours, 56-byte anchors |
| Geometry | 49 | Mesh: vertices of a declared stride, then `u32` indices | Stride, 4 bytes |
| Geometry | 50 | `curves64`: exact curves and trimmed spline faces in f64 (D74) | 32-byte curves, 40-byte faces, 8-byte loops, 8-byte values |
| Geometry | 51 | Vector placements referencing source pieces in the same reply (D124) | 56-byte records |
| Bytes | 64 | Raw bytes | 1 byte |
| Bytes | 65 | Packed parameter block, checked against `params_hash` | Per manifest |

Layouts that another chapter defines take the next free code of their family when they are registered: the colour
layouts of D93 (`cmyka32f`, `lab32f`, `gray32f`, spot planes), `mosaic16` under `raw@1`, the coverage layouts and
colour values with a space tag ([compute.md](compute.md) section 2, [kinds.md](kinds.md) section 2.1). The registry's
`LAYOUTS` table, not this page, is the complete list. The path layout of revision 1 (verb bytes and `f32` point pairs)
is withdrawn: a path that crosses the boundary is f64. A flattened `f32` form for display is reserved in compute.md and
has no code.

```c
typedef struct { uint32_t slot; uint16_t format; uint16_t flags; uint32_t width; uint32_t height;
                 uint32_t row_bytes; int32_t origin_x; int32_t origin_y; } CraftPlane;
typedef struct { uint32_t slot; uint16_t format; uint16_t channels; uint32_t frames;
                 uint32_t channel_stride; uint32_t rate; } CraftAudio;
typedef struct { uint32_t slot; uint16_t format; uint16_t reserved; uint32_t count; } CraftEvents;
typedef struct { uint32_t offset; uint16_t kind; uint16_t small; uint32_t note; uint32_t id; float value;
                 uint32_t frames; double wide; } CraftEvent;
typedef struct { uint32_t slot; uint16_t format; uint16_t reserved; uint32_t text_bytes; uint32_t run_count; } CraftText;
typedef struct { uint32_t start; uint32_t len; uint16_t kind; uint16_t flags; uint32_t value; } CraftRun;
typedef struct { uint32_t slot; uint16_t format; uint16_t reserved; uint32_t path_count; uint32_t contour_count;
                 uint32_t anchor_count; uint32_t reserved2; uint64_t topology; } CraftPaths;
typedef struct { uint64_t id; uint32_t first_contour; uint32_t contour_count; uint16_t fill_rule; uint16_t space;
                 uint32_t reserved; } CraftPath;
typedef struct { uint32_t first_anchor; uint32_t anchor_count; uint16_t closed; uint16_t reserved;
                 uint32_t reserved2; } CraftContour;
typedef struct { double x; double y; double in_x; double in_y; double out_x; double out_y;
                 uint16_t kind; uint16_t reserved; uint32_t reserved2; } CraftAnchor;
typedef struct { uint32_t slot; uint16_t format; uint16_t reserved; uint32_t count; } CraftInstances;
typedef struct { uint32_t piece; uint32_t reserved; double a, b, c, d, tx, ty; } CraftInstance;
typedef struct { uint32_t slot; uint16_t format; uint16_t reserved; uint32_t curve_count; uint32_t face_count;
                 uint32_t loop_count; uint32_t value_count; } CraftCurves;
typedef struct { uint64_t entity; uint32_t generation; uint16_t kind; uint16_t degree; uint16_t dimension;
                 uint16_t flags; uint32_t first_value; uint32_t point_count; uint32_t knot_count; } CraftCurve;
typedef struct { uint64_t entity; uint32_t generation; uint16_t degree_u; uint16_t degree_v; uint32_t count_u;
                 uint32_t count_v; uint32_t first_value; uint32_t first_loop; uint32_t loop_count;
                 uint32_t flags; } CraftFace;
typedef struct { uint32_t first_curve; uint32_t curve_count; } CraftLoop;
typedef struct { uint32_t slot; uint16_t format; uint16_t vertex_stride; uint32_t vertex_count; uint32_t index_count; } CraftMesh;
typedef struct { uint32_t slot; uint16_t format; uint16_t reserved; uint32_t len; } CraftBytes;
```

| Layout | Rules |
|---|---|
| Raster | Rows run top to bottom. `row_bytes ≥ width × element` and is a multiple of 16; the span holds `row_bytes × height` bytes. `origin` is in output pixels at the call's scale. `flags` bit 0 `IN_PLACE` marks an output that is also input 0 |
| `r32uint` | Laid out as any raster, with a 4-byte element. Sampled nearest only. Every bit pattern is a valid id, so it is exempt from the finite check and the canary of section 8.6 |
| Audio | Channel `c` starts at `c × channel_stride` bytes; `channel_stride ≥ frames × 4`, a multiple of 64 |
| Events | Up to `audio.events` (4,096) records per direction per graph block per placement. Each `offset` is inside the block. Sort by offset then kind, preserving send order within a kind. Generate the [SDK event enum](sdk.md) and both codecs from the table below |
| Text | `text_bytes` of UTF-8, zero padding to 8, then `run_count` runs sorted by `start` then `kind`, each on character boundaries. The meaning of `kind` and `value` belongs to the text family |
| `path segments` | The span holds `path_count` path records, then `contour_count` contour records, then `anchor_count` anchors, each table on an 8-byte boundary. A path owns a run of contours and a contour a run of anchors; the runs are in order, do not overlap and cover their tables. An anchor is a point with its in and out handles, in the document space the path names; `kind` is 0 corner, 1 smooth, 2 symmetric. `closed` is 0 or 1. `fill_rule` is 0 non-zero, 1 even-odd. `id` is the stable path id and `topology` the topology revision of the handle the paths were read from. The host converts lines and quadratics to cubics before it lends. What `space` means belongs to [kinds.md](kinds.md) section 2.1 |
| Mesh | Use the code 49 indexed triangles with finite local positions and a declared f64 origin. Require an index count divisible by three. The layout descriptor binds each attribute by semantic, numeric type, arity, domain and span range. Check element count against vertices, indices for corners or triangles for faces. Preserve UV seams and tangent sign. Reject layout overlap, a missing required attribute or invalid remap. Charge every associated span |
| Painted paths | Keep `CraftPath` unchanged. When the slot offers painted pieces, pair its path output with one bounded bytes output (64) in the same reply. The wire codec encodes a list of (zero-based output path index, D22 fill and stroke paint) sorted by strictly increasing index. An absent row means inherited paint. Every instanced source requires an explicit row. Reject a missing required row, out-of-range index, unresolved paint reference or unsupported colour or ink before accepting any of the spans. Count the paint bytes once per source, including names. |
| Vector placements | One counted span in draw order. `piece` indexes a painted source path in this output, never another instance. Zero reserved bits. The affine image is `(a*x + c*y + tx, b*x + d*y + ty)`. Reject nonfinite, singular or out-of-range transforms. A source referenced at least once is instanced. Its paint belongs to that path and is immutable. Draw ordinary pieces once in path order before the instance list. For interleaved output use explicit identities in the list. Check `vector.instances`, span length and expanded work before drawing |
| `curves64` | The span holds the curve records, the face records, the loop records, then `value_count` f64 values. A curve's `kind` is 0 line (two points), 1 circular arc (centre, radius, start angle and sweep in radians; in three dimensions also a unit normal and a reference direction), 2 conic (three control points and one weight), 3 rational spline (`point_count` control points, each followed by its weight, then `knot_count` knots, where `knot_count = point_count + degree + 1`). `dimension` is 2 or 3. A face is a rational spline surface: a net of `count_u × count_v` weighted control points, then its two knot vectors, trimmed by `loop_count` loops of two-dimensional curves in the face's parameter space; the first loop is the outer boundary. `entity` and `generation` are the `entity@1` id of the source ([document-api.md](document-api.md) section 7.11). Tessellation is a separate host operation. For D125 imports set source entity and generation to zero. The import operation associates face and trim indices with its own local topology tables. Reject out-of-range or unused records and any attempt to mint host identity. Never infer edge sharing from equal coordinates |
| Bytes, and geometry outputs | For a bytes output `len` is the capacity and the reply carries the used length. Geometry requests give capacities and replies give counts used. Check span sizes, `vector.segments` for cubic output, `vector.instances` for placements, `mesh.vertices` and `mesh.uv` for meshes. Exact import uses the complete draft budget |

**Event payloads (D109).** Format 17 uses the 32-byte `CraftEvent` above. In this table `note` is a nonzero
note identifier unless marked optional, where zero means none. Parameter indices use `id`. Write unused fields
and bits as zero and reject unknown values, non-finite numbers, invalid indices or noncanonical padding.
Use little-endian fields at byte offsets 0, 4, 6, 8, 12, 16, 20 and 24. A packed pair puts its first
element in the low byte. Check count against remaining capacity before computing the exact payload length
`32 × count`. Keep the 12-byte `CraftEvents` descriptor separate from the aligned records. Never copy the
Rust enum representation. The registry assigns these codes in delivery order.

| Kind | SDK event | Payload |
|---:|---|---|
| 1 | `Transport` | `small` selects tempo (1, positive `wide`), signature (2, numerator and denominator in the low two bytes of `id`), playing (3, `id` is 0 or 1) or jump (4) |
| 2 | `Tuning` | Optional `note`, cents in `value`, ramp length in `frames` |
| 3 | `Param` | `id`, `value` |
| 4 | `ParamRamp` | `id`, target in `value`, length in `frames` |
| 5 | `Modulation` | `id`, optional `note`, amount in `value`, length in `frames` |
| 6 | `Choke` | `note` |
| 7 | `NoteOff` | `note`, velocity in `value` |
| 8 | `NoteOn` | `note`, key and channel in `small`, velocity in `value` |
| 9 | `Pressure` | Optional `note`, channel in low byte of `small`, `value` |
| 10 | `NoteExpression` | `note`, expression in `small` (1 volume, 2 pan, 3 brightness, 4 vibrato, 5 timbre, 6 pitch in cents), `value` and `frames` |
| 11 | `Midi` | Status and up to two data bytes in bits 0–7, 8–15 and 16–23 of `id`. Use the SDK's short message subset |
| 12 | `NoteEnd` | `note`. Instrument output only, when the voice finishes |

[SDK §5.9](sdk.md#59-audioeffect-audioinstrument-noteeffect) fixes ranges, directions, note ownership
and ramp evaluation. Validate each group at one offset as a unit. An ID attached to initial tuning or
modulation can refer forward to its unique `NoteOn` in that group. Never reorder two senders by worker
completion. Merge by prepared route order then source order within an offset and kind. Unsorted guest
output, unknown IDs, wrong directions or forged counts are invalid output.

Input and output each have a separate fixed area. Share the output count with instrument completions.
Reserve release capacity before adding strikes. On host input overflow or an SDK writer reporting
`Full`, reject the affected batch, clear owned notes out of band and reset the affected path before
resuming. Report `Overflow` with the authorized aligned fallback live and fail offline. This capacity
case adds no trap. A malformed guest buffer still traps. Never enqueue recovery in the full queue.

### 8.2 The parameter block

Parameters reach hot calls as bytes, not as a message: format 65. Its layout follows the entry's `params` in
declared order (`f32`, `i32`, `bool` as `u32`, colour as four `f32`, and so on, each at its alignment). The SDK
derive produces the matching `#[repr(C)]` struct and a 64-bit layout hash. The manifest records the hash as
`params_hash` when the entry has a packed block. Recompute at verification and reject a
mismatch. This checks agreement about layout. It cannot prove how a module interprets bytes.

For format 65 hash the ASCII domain `craftparams/1` followed by one zero byte,
block byte size and field count. For each stored field append its stable ID and
registry layout name as length-prefixed UTF-8 strings, then byte offset, byte
size and alignment. Use little-endian u32 for all numbers including byte lengths.
The layout name identifies the complete physical representation, including any
array shape. Use the first eight bytes of SHA-256 in digest order as sixteen lowercase
hex digits. For a single float the layout name is `f32`, offset 0, size and alignment 4.
Do not use this value for schema compatibility, content identity or authorization.

### 8.3 Lending

The host lends; it does not alias or map (P§3). A buffer the guest reads or writes lives in the guest's own linear
memory.

| Rule | Detail |
|---|---|
| Reserve | Between calls the host calls `craft_alloc(len + 48)`, rounds up to a 64-byte boundary and keeps the reservation in the instance's table under `(role, len)` |
| Reuse | Reuse storage for the same role and size while retained in this instance. A fresh authority needs its own storage |
| Release | `craft_free` when a reservation was unused for 64 calls, when the instance's reserved bytes pass twice the largest call, or under memory pressure. Dropping the instance releases everything |
| Lifetime | A reservation lives as long as the instance keeps it. Its contents are defined only during one call: the guest must not read an input span or keep a pointer into any span after `craft_call` returns, and the host never reads an output span after the next call starts |
| No clearing | The host does not zero an output span (the old kit did, `wasm.rs:274`). A stale span holds only earlier data of the same authority |
| Limits | At most `wire.spans` (64) spans per call. One span is at most `span.bytes` (64 MiB) unless the entry declares whole-frame spans, which go up to that limit's ceiling and are admitted against `memory.pool` like any growth (D62). For Processor outputs form the aggregate under [limits §3](limits.md#3-one-call-by-shape) |

### 8.4 Host-side borrow types

The host touches guest memory only through types that the compiler ties to one call.
Seal the request length, generated `reply_max` and ordered slot layout in `CallSpec` before
checkout. Bind each slot's ordinal, role, access, format, dimensions and byte capacity. Check
[aggregate output](limits.md#3-one-call-by-shape), memory and alignment before any guest
allocation. Session requests and Job starts must match that same layout. A sealed spec
carries the generation, cancellation source, budget and clock policy. Its lifetime covers staging,
execution, validation and cleanup. Only the engine mints `Execution` from that admission. Initializers and built-in
allocator calls use the same or a narrower lease. Trap, cancellation or failed release discards the store.
A finished output remains private until validation, successful cleanup of required guest work and publication.

```rust
impl Checkout<'_> {
    pub fn begin(&mut self) -> Result<Staging<'_>, CallError>;
}
impl<'i> Staging<'i> {
    pub fn request(&mut self, len: usize) -> Result<&mut [u8], CallError>;
    pub fn input(&mut self, role: Role, len: usize) -> Result<Slot, CallError>;
    pub fn input_held(&mut self, role: Role, held: &Held<'_>) -> Result<Slot, CallError>;
    pub fn output(&mut self, role: Role, len: usize) -> Result<Slot, CallError>;
    pub fn in_place(&mut self, role: Role, len: usize) -> Result<Slot, CallError>;
    pub fn chain(&mut self, role: Role, from: Chained) -> Result<Slot, CallError>;
    pub fn fill(&mut self, slot: Slot) -> Result<&mut [u8], CallError>;
    pub fn run(self) -> Result<Finished<'i>, CallError>;
}

impl<'i> Finished<'i> {
    pub fn reply(&self) -> &[u8];
    pub fn output(&self, slot: Slot) -> &[u8];
    pub fn keep(&mut self, slot: Slot) -> Chained;
    pub fn receipt(&self) -> &Receipt;
}
```

- `begin` uses the exact spec retained at checkout. Finish all guest allocator work, then
  validate the entire disjoint layout, including control and scratch, before lending any
  slice. Never enter a guest allocator again before dispatch. A changed requirement needs
  fresh admission. No growing or replacing the layout during staging.
- Claim each preallocated slot once in order with the matching method, role and length.
  Bind slot tokens to this call. Reject mismatched, repeated or missing claims, foreign
  tokens and fills of anything except an unfilled input or in-place slot. Initialize
  writable input slices before lending. Require one complete request and all inputs at `run`.
- `Staging` holds the instance mutably, so no second call can start. `fill` borrows `Staging`, so it ends before
  `run` consumes it. A producer able to write synchronously can fill that slice directly.
- `Finished` borrows the instance. A synchronous consumer reads `output` in place. The next
  `begin` needs the instance mutably, so holding a view across a call does not compile.
- `keep` yields a single-use token tied to the validated output, instance, authority, layout and
  guest execution generation. `chain` consumes it only for an authorized, immediately adjacent run.
  Prepare all reservations first. An intervening guest entry, even `craft_alloc` or `craft_free`,
  invalidates the token. If another entry is needed first, take a validated host copy before that entry.
  Never let cleanup change a result between validation and consumption.
- `input_held` takes trusted host bytes with an identity. For a pooled run refill cached state,
  history, placement data and blob inputs after the last allocator entry. A previous call can
  modify its own linear memory even when the SDK presented a read-only slice. Verify non-overlap
  and recheck all ranges before filling. Test a same-ID input overwritten by the previous guest.
  Armed audio uses its own preparation rules (§§6.4–6.6).
- The slices are plain `&[u8]` and `&mut [u8]` at 64-byte alignment; `memory_may_move(false)` keeps their base fixed.

### 8.5 In-place processing

A kind may let a point-wise Processor take one span as input and output (access 3, `IN_PLACE`). It saves memory,
not a copy: the producer still writes the input into the guest, and the consumer still reads the result there. A
failed in-place call has destroyed its input in the guest only. The host's source is untouched, because the
guest's copy was never the source. The rollback copy of `K/crates/plugin-host/src/plugin.rs:569-607` goes.

### 8.6 Output validation

After [envelope validation](#completing-a-call), check outputs of successful replies against
the host-declared layouts. A layout failure is `BadOutput`. Discard outputs and drop the instance.

| Check | Rule | Cost |
|---|---|---|
| Reply | Exact success frame and phase type. A malformed reply is a protocol fault (`BadMessage`) | Nanoseconds to microseconds |
| Sizes | A bytes output's used length ≤ its capacity. Counts in text, path, curves and mesh outputs agree with their spans and stay within the capacities the request gave | Constant |
| Structure | Text is valid UTF-8 and runs are sorted and in range. In a path output the contour and anchor runs are in order, do not overlap and cover their tables, and every `kind`, `closed` and `fill_rule` is a known value. In a curves output every `kind` and `dimension` is known, each record's values lie inside the value table, knots do not decrease, weights are positive and a loop names only two-dimensional curves. Events are sorted and inside the block. Mesh indices are below the vertex count | One pass |
| Sampled write detection | Before the call the host writes a canary, a signalling NaN with a fixed payload, at 64 seeded positions and the four corners of each separate float output. After the call none may remain. Under `craft-ext test` and in developer mode the whole separate span is filled with the canary. An `r32uint` output has no canary: no bit pattern is free | 68 writes and reads; one fill in test |
| Finite values | Every `f32` of a float raster or audio output, and every `f64` of a path or curves output, is finite | One read-only pass over the output |
| In-place inputs | Not checked: the guest's copy is not the source | — |

Canaries cannot prove complete coverage. Never poison a live in-place input. Compare those results
with an independent reference. The finite pass reads 1 MiB per 256² RGBA32F tile. Where a copy is
needed, validate while copying into private staging. Always reject a nonfinite value, including
one at an unsampled position. See [scan measurements](research/performance-review.md#which-measurements-survive).

### 8.7 Copy counts

**Definition of a copy (D7).** This paragraph is the single definition of a copy at a runtime boundary. Every chapter's
budget and copy tables ([compute.md](compute.md), [migration.md](migration.md), [native.md](native.md)) cite it and
count by it; none restates it. A copy is one pass that reads N bytes of a buffer's payload from one place in memory and
writes those N bytes to another, done by the host or its glue because of the plugin boundary. Not copies: a producer
writing its result, a kernel computing its output, a device transfer reported in the transfer ledger, page zeroing, and
read-only validation. The engine counts copied bytes per edge kind in `Counters` (kept from
`K/crates/plugin-host/src/measure.rs`), and benchmark 7 asserts the exact numbers below, so the contract is a relation,
not a timing.

| Edge around a Wasm compute call | API 3 | Desktop | Web |
|---|---:|---:|---:|
| Host kernel or decoder output → guest input | 1 | 0 | 2 |
| Mapped GPU readback staging → guest input | 1 | 1 | 1 with worker-local mapping |
| App-owned image or cache entry → guest input | 1 | 1 | 2 |
| Host-cached state → pooled guest input, each run | 1 | 1 | 2 from app memory |
| Placement data or a blob range → pooled guest input, each run (§8.8) | — | 1 | 2 from app memory |
| Stream payload from pool → onset once at arm, or → staging for one block (section 6.6) | — | 1 | 2 |
| Guest output → host kernel, encoder or blend | 1 | 0 | 2 |
| Guest output → separate GPU upload staging | 1 | 1 | 1 with worker-local staging |
| Guest output → cache or app-owned image | 1 | 1 | 2 |
| Guest output → next call on the same instance, valid §8.4 chain | 2 | 0 | 0 |
| Guest output → another instance | 2 | 1 | 1 in the same worker, 2 across workers |
| Clear of the output before the call | 1 clear | 0 | 0 |

| Where | Result |
|---|---|
| Desktop | Count actual host copies. Only a proven direct producer or consumer can omit staging. P§2.5 measured two CPU copies at 4K, excluding clear and GPU work |
| Web | One copy per direction between worker staging and guest, one more to or from separate app memory. Charge the actual bridge, including additional staging if the device lives elsewhere. Ownership transfer alone adds no payload copy. Live web audio remains withheld |
| Session calls | For separate desktop caller buffers count one copy in and one out. Include web bridge and native snapshot costs on those routes |
| Native helper | Use the [band and snapshot routes](native.md#copy-accounting). Include a final assembly copy if required |

For a path that includes more edges, sum the rows that actually occur. Keep a separate
ledger of useful device transfer bytes, padded reservations, commands, validation reads,
initialization and waits. Count a host staging copy once even if it is fused with validation.
No zero-copy inference follows from shared hardware or from a matched baseline.

### 8.8 Placement data and blob ranges as inputs

A Processor makes no host call, so plugin data that the document holds reaches it as buffers the host binds before the
call (D32, D59). Session code of the same package wrote that data earlier, in a transaction.

| Input | Bound by | Reaches `run` as |
|---|---|---|
| The placement's typed value | `cx.data::<T>()` | One bytes input (format 64) holding the value's canonical bytes, at most `placement.value` (16 MiB) |
| A range of a named blob | `g.blob(name, range)` in `plan` | One bytes input per bound range, at most `span.bytes` long. A plan binds only the needed ranges. At preparation admit each declared preparation input as a complete preloaded span or refuse before arm. No processor import |

| Rule | Detail |
|---|---|
| Read only | Access 1. A Processor never writes plugin data. Session code writes a blob by page with `tx.placement_blob` |
| Identity | A blob is content-addressed, so the identity of a range is the blob's digest and the range. The kind driver puts it in `CallSpec.inputs`, where the failure memo reads it, and the compute cache keys on it. A blob that a Job rewrote has a new digest, so no earlier copy can be taken for it |
| Copy | For each pooled run use `Staging::input_held` under §8.4. A range forms one contiguous span. Store pages remain private to the host |
| State (D61) | Whether the data is `Fresh`, `Stale(reason)` or `Missing` is decided by the host from the source stamp before `plan` runs, and `plan` reads it with `cx.data_state()`. The engine takes no part. A missing blob is not bound, and a plan that names a range outside a blob is refused at admission, before any guest code runs |
| Audio | A pinned stream receives its placement data and bound ranges at `arm`, off the audio thread. Changed data reaches it when the kind driver arms a new generation and swaps it in at a block boundary ([compute.md](compute.md) section 8) |

## 9. Host calls from session code

### 9.1 What the author sees

The author sees a plain function call that returns a value: `let selection = doc.selection()?;`. The SDK encodes
the request, calls the one import and decodes the reply. The guest's thread is blocked meanwhile. The author
writes no callback, future or state machine. P§4.2 proposed no imports and a turn protocol; the spine chose the
import. Sections 12.2 and 12.3 carry the same byte strings over a browser worker boundary and the helper channel.

### 9.2 The path of one host call

```rust
pub trait HostCalls: Send + Sync {
    fn serve(&self, call: &ActiveCall<'_>, request: HostRequest<'_>) -> Served;
}
pub enum Served { Now(HostReply), Later(Parked<HostReply>) }
pub enum RequestBody<'a> {
    Single { op: u16, body: &'a [u8] },
    Reads(&'a [ReadItem<'a>]),
}
pub struct ReadItem<'a> { pub op: u16, pub body: &'a [u8] }
pub struct HostRequest<'a> {
    pub sequence: u32, pub body: RequestBody<'a>, pub reads: &'a [&'a [u8]], pub fills: &'a [u32],
}
pub struct HostReply { pub status: u16, pub body: Vec<u8>, pub filled: Vec<Vec<u8>>, pub seam: bool }
```

`seam` is set by the gate on the reply to a Job's checkpoint that was saved. It tells the engine that one unit ends
here (section 11.5). On any instance that is not a Job's it is an `Internal` error.

`serve` never blocks. Waiting is the engine's job, done in one place. `Parked<T>` is a one-shot slot that any
thread fulfils exactly once; it replaces `K/crates/plugin-host/src/tickets.rs` and its 10 ms recheck with a wake.
`ActiveCall` names the call: its id, authority, package, entry, phase and cancel flag.

| Step | Thread | Who | What |
|---:|---|---|---|
| 1 | Session | Guest | Calls `craft.host_call(descriptor)` |
| 2 | Session | Engine | Checks the descriptor against the running call: `instance`, `call`, bounds of request, spans and reply area, `sequence`, the phase's host-call right, the call's host-call count. Builds a `HostRequest` that borrows guest memory |
| 3 | Session | Gate (`craft-plugin-host`) | `serve`: looks up the operation by index, decodes, runs the six checks of [permissions.md](permissions.md) section 4. A refusal, or an operation the kit can answer itself (settings, package resources, services, logs), returns `Now` |
| 4 | Session | Gate | For an operation that needs the app: copies what it needs out of guest memory, pushes an `Authorized<T>` onto the app queue, calls the engine's `wake`, returns `Later` |
| 5 | Session | Engine | Parks the session thread on the slot, with the deadline of section 9.4 |
| 6 | App | Adapter | On wake, call `Plugins::pump` at the next eligible boundary. Admit only bounded operations that fit the remaining `ui.pump` and applicable [mount share](ui.md#1-model-in-one-page). Rotate ready packages and preserve dependent order. Defer a batch whole within its original queue deadline. Return `Busy` if it can never fit. Do not wait on compute |
| 7 | Session | Engine | For both immediate and queued replies, order the first guest-visible write with [revocation](permissions.md#8-revocation-and-publication). Match authority, sequence and live dependencies there. Discard stale replies. Otherwise fill the spans and reply, set `reply_len` and return status 0 |
| 8 | Session | Guest | Decodes and continues |

### 9.3 Batching

[Document reads](document-api.md#14-wire-and-negotiation) share a crossing only when independent
and valid at one snapshot. Decode the full envelope first. Charge the number of items against
`call.host_calls` in one step, before any service. Exhaustion ends the call with `OverBudget`.
Never execute a prefix or reset the counter on refusal. For a per-keystroke Provider with
16 calls left, two groups of eight fit. A single group of seventeen fails before any read or wakeup.

A registered list operation such as `expr.sample(times)` is one operation with its own
size and work bounds. It does not wrap independent imports. Check the smaller of `query.batch` and `wire.batch`, all indices and read classifications,
the two complete frames, disjoint destinations and the combined `wire.host_spans` limit.
Forbid edits, checkpoints, nested batches, prompts and dependencies between items.
Reject an invalid group as a unit. Gate each valid read independently, including optional
operations. Dispatch once through the app pump. Return `Busy` for the whole group if it
cannot fit. Preserve every position on an ordinary item refusal. Recheck authority before
delivery. On cancellation or loss of the snapshot discard the whole staged answer.

### 9.4 Timeouts, cancellation, a busy or modal app

A call has two clocks, work and elapsed (section 10.2). Every park has a deadline; no wait is unbounded.

| Case | Rule |
|---|---|
| Time in `serve` | Charged to elapsed |
| Waiting in the app queue | Not charged: the elapsed clock stops when the request is queued and starts when the pump begins it, so a busy app does not make a plugin fail its budget. An earlier enclosing deadline always wins. Otherwise the wait is capped at `call.queue_wait` (2 s); then the import returns `Busy`, the request is withdrawn and the guest decides |
| Waiting for the user (picker, form, consent at first use) | A `Later` marked as a user wait. The elapsed clock stops. It expires after `job.parked` (5 minutes) with `Timeout` |
| Cancel of a queued call | Removed; completes as `Cancelled` |
| Cancel of a running call | Set the cancel flag and end pending waits. Imports return `Cancelled` until the guest unwinds. A cooperative session can retain its instance. A Job always drops its instance at the end of the segment. Order cancellation against checkpoint commit as in section 11.5 |
| Cancel still pending at `call.cancel_grace` (500 ms) | Escalate an outstanding stop under section 10.5. Do not detach, release loans, remount, or reuse the instance until unwind or confirmed termination. Report the reason in the Plugins window. |
| Operation already begun by the pump | Serialize publication and cancellation at the same commit guard. If cancellation wins, discard the candidate. If an edit or checkpoint already committed, retain it and its undo record. Discard stale replies in both cases |
| App busy (a long frame, a blocking save) | The queue is not pumped. Parked calls wait up to `call.queue_wait`, then get `Busy`. Views show their last tree |
| Modal loop the app runs | The adapter contract requires `Plugins::pump` in every event loop the app runs, so host calls keep being served |
| Modal loop the OS runs (some native file dialogs) | No pump. Calls other than the one that opened the dialog get `Busy` after `call.queue_wait`. The call that opened it is a user wait |
| Plugin waiting on the user | It holds only its own actor. Latest messages coalesce; Ordered ones fill the mailbox until `Busy`. Other plugins and the app are unaffected |

### 9.5 No re-entrancy, and why this cannot deadlock

| Rule | Detail |
|---|---|
| One call per instance | While a guest is inside `craft_call`, the engine does not enter that instance again for any reason. Borrowing makes this structural: the running call holds the instance mutably |
| No export during an import | While a guest is inside `craft.host_call`, the host calls no export. Reply space belongs to the guest already |
| No guest-to-guest call | A host call cannot cause a synchronous call into any guest. An operation that invokes another entry or another plugin posts a message to the target's mailbox and returns; the result comes back as an event |
| Events wait | An event the app raises during a host call (the selection changed because of the plugin's own edit) is queued as a mailbox message and delivered after the current call returns |

Threads: **A** the app's (UI, render, audio); **S** session actors and job lanes; **W** compute workers; **K** kit
service threads (clock, compile, helper I/O).

| # | Fact | Why it holds |
|---:|---|---|
| 1 | S waits on its mailbox or a `Parked` slot. W takes ready work only. K waits on timers and I/O. The audio thread waits on nothing | A pending page or fence suspends a dependency between tasks. It occupies no compute worker |
| 2 | The UI thread waits on nothing the engine owns | Every engine function it may call returns at once with a value, `Busy` or `NotReady`. `scope` refuses to run on the thread registered as the UI thread |
| 3 | A `Parked` slot is fulfilled only by the app pump (A), a kit service (K) or the deadline timer (K) | `Fulfil` is handed only to the app queue and kit services, never to S, W or a guest |
| 4 | S can wait on A or K. Only the render caller can wait on a compute scope | W runs with resolved inputs and makes no host calls. A pump request for a render posts work and returns. No worker recursively joins a child scope |
| 5 | No lock closes a cycle | Engine mutexes are leaf locks, never held across a guest entry, a `serve`, a park or a callback into L3. The gate has the same rule for document locks ([permissions.md](permissions.md) section 8). A test build counts lock depth at those points and fails if it is not zero |
| 6 | Guests do not wait on guests | The third rule above |
| 7 | Pending dependencies have deadlines | Wake on cancel or expiry independently of loader progress. A missing due page at the offline block deadline fails that render with `Timeout`. A stalled worker still owns any borrowed state through unwind (§10.5) |

API 3 could deadlock because the app thread ran guest code and guest code called back into the app thread
(K§3.3, K§10.3 item 7). Here the app thread never runs session code and never waits for it.

## 10. Budgets and stopping

### 10.1 Framing limits

Every numeric limit lives in [limits.md](limits.md) (D56). The wire crate's `LIMITS` table carries the same names as
constants and a kit test compares the two. This chapter cites a limit by its name and prints the value beside it.

The framing limits are part of API 4, and no app, author or user can change them: `wire.frame` (256 KiB for one
control message: request, reply, host request or host reply), `wire.depth` (32 levels of nesting), `wire.spans` (64
spans per message), `wire.descriptor` (1 MiB) and `wire.key` (128 bytes).

The limits this chapter adds are in limits.md section 18: the rest of the framing family (`wire.host_spans`,
`wire.batch`, `wire.log`, `wire.error`, `wire.string`), the archive and module bounds (`package.*`, `module.*`), the
session and call bounds (`session.*`, `call.queue_wait`, `call.cancel_grace`, `call.traps`), `job.lanes` and
`log.journal`. Section 12 of [limits.md](limits.md#12-audio) defines the audio and stream bounds.

Scheduling constants are not limits and stay in the sections that use them: the clock tick, poll periods, idle times,
tile sizes, cache sizes and thread counts. Nothing is refused, stopped or dropped because of one of them, and the
benchmarks of section 17 may retune them.

### 10.2 The budget of a call

A budget has exactly five quantities (D48): memory, work time, elapsed time, output size and call count. This section
says what each one counts and what enforces it. The values are in [limits.md](limits.md) section 3, one row per shape,
and are not repeated here (D56, X-095).

```rust
pub struct Budget { pub memory: u64, pub work: Duration, pub elapsed: Duration, pub output: u64, pub host_calls: u32 }
```

| Field | Limit | Counts | Enforced by |
|---|---|---|---|
| `memory` | `call.memory`, or the entry's declared `needs.memory_max` up to `memory.declared` | Linear memory of the instance, lent buffers included | The store limiter refuses growth past the cap or pool reservation. On the web check the module's declared maximum |
| `work` | `call.work` | CPU time of the calling thread inside the guest | Desktop Wasm uses §10.3 with a final check. For web apply §12.3. For the helper apply [native accounting](native.md#enforcement) |
| `elapsed` | `call.elapsed` | Wall time from admission to validated reply, minus app-queue and user waits | Epoch checks and cancellable host work |
| `output` | `call.output` | Output capacities plus the complete `reply_max` | Seal before checkout (§8.4). Consume only the validated reply prefix |
| `host_calls` | `call.host_calls` | Count each batch item and each refused call. Job progress updates are free | Counted at the import |

The engine holds no table of budgets. The kind driver works out the five numbers for a call and passes them in its
`CallSpec`; the engine enforces what it is given. The driver starts from the shape's row in limits.md and applies, in
this order, the rules of limits.md section 1:

1. **The author** declares `needs.memory_max` per entry up to the shape's `memory.declared` ceiling. A
   value above the default applies once the user has granted it at consent, where its size is shown.
2. **The app** supplies absolute slot caps in `offer.limits` where permitted. Apply them to
   declared needs and [offline choices](limits.md#3-one-call-by-shape). No app multiplier applies.
3. **The user** selects Default or Larger offline per entry and can lower memory. Recompute
   from the shape row, enforcing all narrower caps. Retire affected instances before a change applies.

Nobody raises a framing limit.

| Case | How the budget is formed |
|---|---|
| Output larger than a frame | An output over `wire.frame` travels as a bytes buffer, not in the reply, so a large view tree is an output span and counts in `output` |
| Hook checks (X-012) | Run checks in order under the [wall deadlines](limits.md#3-one-call-by-shape). Do not dispatch after expiry. Withdraw queued work, discard late replies and report missing evidence. A notify hook has its own row |
| Provider, per keystroke | Its own row in limits.md (X-108) |
| Job | The budget is per unit, `job.unit`. A run has no total (section 11.5) |
| Live audio | Section 11.6 replaces ordinary time limits with an advisory device deadline and a separate CPU-time stop. `memory` is fixed at arm, `output` is the block and `host_calls` is 0 |

**Memory (D62).** Three numbers bound plugin memory, and each has one job.

| Number | Limit | Meaning |
|---|---|---|
| Instance cap | `call.memory`, or a granted `memory_max` up to `memory.declared` | The most one instance may grow to. Charge each live instance separately under its own entry's cap. No sibling or previous document can increase that ceiling |
| Span | `span.bytes` (64 MiB by default, up to 1 GiB for declared whole frames) | Admit each buffer against the pool |
| Pool | `memory.pool` (one quarter of RAM, minimum 1 GiB, maximum 16 GiB) or `memory.pool.web` (1 GiB ceiling). The user can lower the desktop pool and the host can lower the web pool | Instance reservations, simultaneous staging and pending retirement, helper commitments and CPU tensors of `inference@1` (§12.4). Include the stream pool on web |

Binding allocates nothing. For ordinary desktop Wasm reserve initial memory and charge each
growth before it happens. On web reserve the full validated module maximum per instance
before creation (§12.3). For native reserve the entire helper before launch. For live audio
reserve the complete armed footprint. A reservation remains charged through retirement.

Keep the full `OutOfMemory` record inside the host. The user sees "Needs 396 MiB, 210 MiB free
in the plugin pool" with an action such as closing a document. Raising an instance cap
cannot free pool capacity. Apply the [public refusal rules](limits.md#1-rules) before encoding a
guest reply or sending a tool event.

Account separately for device memory ([compute §5](compute.md)), host-owned images such as
`RasterSource` and, on desktop only, the stream page pool (§6.6).

### 10.3 The clock thread

One kit thread per `Engine`, `craft-plugin-clock`, replaces the process-static 50 ms clock of `wasm.rs:129-151`.
While a guarded call runs it wakes at `epoch.tick` (1 ms target) and calls `Engine::increment_epoch`, one atomic add; otherwise it
sleeps until the next deadline it holds (cancel graces, idle expiry). Every
10 ms it samples the CPU clock of threads whose call is over 10 ms old and flags a call over its `work`.
For ordinary desktop Wasm also settle CPU time at guest exit before accepting the result.
Accumulate only the owning thread's guest intervals across parks. A delayed monitor cannot
make the last interval free. Live DSP requires the separately qualified monitor in §11.6.

| Guarded mode | Used for | Setting | Effect |
|---|---|---|---|
| Audio stop | Live Wasm audio | A guarded epoch callback checks an atomic stop flag for this call generation. Only the trusted CPU-time monitor may set it (section 11.6) | Continue across ordinary ticks and elapsed deadlines. Trap at the next check after the flag is set. Qualify monitoring cost and overshoot under load. See the [earlier latency comparison](research/performance-review.md#which-measurements-survive) |
| Poll | Every other guarded call | `epoch_deadline_callback` at each tick while active | Read the cancellation flag, elapsed deadline and work flag. Trap when due. Re-arm at the next tick otherwise. Measure detection delay separately from unwind and cleanup. |

### 10.4 Interruption and retirement

D115 supersedes the memory-protection experiment in P§8.3. A store can execute for a long time without
accessing any of its data pages. Lowering a busy thread's priority leaves the thread, store and borrowed
resources live. No process-wide resource bound follows from a counter keyed by package digest.

1. Arm one active generation with a deadline before entering the guest. On cancel or revoke, close the
   publication gate immediately. Wake any waiting broker with a typed cancellation result. Never hold an
   application lock across a guest call. Host functions must be bounded, checkpointable or submit cancellable
   work and wait through the broker. Apply resource admission before allocation, decode and bulk operations.
2. Sample the applicable clock and order the stop against completion. Recheck the generation before accepting
   a result, even when a timely completion is delivered late. Expiry records a failure once. A late computation
   cannot replace a previously published result or complete a different request.
3. Trap during Wasm at an epoch check, or return from bounded host code to the engine on cancellation. A
   stopped instance is discarded. Do not invoke guest cleanup on a trapped store. Release loans and reservations
   only on unwind or confirmed termination of their separate owner. A queued reply cannot keep a cancelled edit
   alive. Native helpers and browser workers retain the stop paths in section 12. Live audio uses section 11.6.
4. Treat an unreturned worker as occupied. Stop admitting work at the pool bound and report the stalled
   execution domain. Do not abandon it, create an unbounded replacement pool or report successful teardown.
   Fail qualification on the affected target if the stop suite cannot demonstrate recovery.

[Wasmtime interruption](https://docs.wasmtime.dev/examples-interrupting-wasm.html) is cooperative at
instrumented checks. Tick timing varies with scheduling and work between checks.
Measure request to stop, stop to unwind and unwind to last resource release separately. Include scheduler
delay and an in-progress bulk operation. The [interruption audit](research/interrupt-audit.md) gives the
counterexamples and the production benchmark criteria.

### 10.5 The stop ladder and what the user sees

| Where the call is | Step 1 | Step 2 | Bound |
|---|---|---|---|
| Queued | Remove from the queue | — | Immediate |
| Parked in a host call | End the park with `Cancelled` or `Timeout` | If the guest does not return: as "running" | Wake latency |
| Running, guarded | Mark cancellation and wake broker requests | Trap on cancellation or expired budget at the next check | `bench.stop` measures detection and unwind. `call.cancel_grace` limits escalation waits, with no new work admitted to a stalled worker. |
| Running in a browser worker | Cancel flag as above | `worker.terminate()` | No join. Retain uncertain charges (§12.3) |
| Running live on the audio thread | Retire delivery immediately. Monitor the running call until it exits | Trap on the `audio.stop` CPU-time signal | Qualify detection and trap latency on each target |
| Future worklet trial only | Withhold the live route | Test independent stop and retirement | Work metering alone cannot prove the CPU-time rule |
| Running in the helper | `Cancel` frame | Confirm exit, reap and disposal ([native.md](native.md) section 4) | Per OS |

Cancel or expiry closes publication immediately. Escalation only governs teardown. The instance retires after confirmed unwind or termination (section 10.4). A
stopped call shows where it was used: the placement's failure badge, the mount's "stopped" state with Reload, the
Job's row with Resume only for an eligible checkpoint. The Plugins window shows the entry with the reason in plain words ("Stopped: took too long to
render a tile"), the limit and the measured value, and Retry and View log. An export follows
the kind's warn-or-stop rule ([persistence.md](persistence.md)).

### 10.6 Failure memo and quarantine

**Memo.** Reuse a deterministic failure only in the same live authority, variant, configuration
and budget generation. Drop entries on retirement, Retry or a limit change. Without a complete
dependency identity do not memoize. Within this partition the key is `(module digest,
entry, phase, hash of the request bytes, CallSpec.inputs)`, where `inputs` is a 128-bit identity of the buffers
that the kind driver already has. The engine never hashes pixels; API 3 hashed every pixel before every render
(`K/crates/plugin-host/src/plugin.rs:495-501`). Kept for `Trapped`, `Panicked`, `BadOutput`, `OverBudget` and
instance-cap `OutOfMemory`; not for `Cancelled`, `Paused`, `Timeout`, `Busy`, `NotReady`, `Retired` or a shortage in
the pool. Not for a Job unit either: a resumed unit runs because the user asked. 256 keys per entry, least recently
used.

Before applying a report such as `AudioOff`, resolve its opaque authority to the originating
installation, app profile and session. Record the failure there. A delayed report cannot
disable a replacement generation or another profile sharing the same code.

**Quarantine.** The engine counts failures per entry and authority and reports `Quarantined`; the host moves the
entry to Suspended. A success resets consecutive failures. Retry clears both counts. Count an overrun only
when the entry exceeded its own budget. An expired event before service, an unserved host
queue and refusal for lack of shared capacity do not charge the entry.

| Failure | Threshold |
|---|---|
| Budget overrun (`Timeout` from a limit, `OverBudget`, instance-cap `OutOfMemory`) | `call.overruns`: 3 in a row in one session |
| Trap, panic, bad output, protocol fault | `call.traps`: 3 within 60 s, or 8 in one session |
| Live audio | Apply `audio.traps` separately under section 11.6. Neither overloads nor missed helper slots nor disk misses count toward quarantine |
| Helper failure outside live audio | Under `helper.failures`, 2 failed processes for one variant in the app session disable that variant. Count once per process across documents by installation, digest and target. Success never clears the count. Recheck eligibility. `helper.retry` allows one automatic retry for an idempotent preview only, after confirmed exit and disposal within the remaining budget ([native §4](native.md)) |

## 11. Scheduling

### 11.1 Threads

| Threads | Count | Runs |
|---|---|---|
| Session actors | One per plugin with session work; exits after 60 s idle | Session calls, one at a time |
| Job lanes | `job.lanes` (4) per app; at most `job.concurrent` (2) running Jobs per installation | One segment of one Job each, on the Job's own instance (section 11.5). User-started imports and exports too |
| Compute workers | Physical cores − 1, at least 1, at most 16 | Tasks from `Engine::scope`. Only these workers check out pooled instances |
| Compile | 2, low priority | `precompile_module` |
| Clock | 1 | Epoch ticks, deadlines and work accounting |
| Helper I/O | Per helper ([native.md](native.md)). The helper's own workers are threads of its process, declared and admitted under `helper.threads` (D86) | Frames |
| Stream loader | 1 per app while a `streaming@1` stream is armed | Page reads for the stream pool (section 6.6). No guest code |
| The app's UI, render and audio threads | The app's | The pump; `scope` callers, which wait; `Stream::process` on guarded |

All but the last row are kit-owned. Every guest call on a thread the kit does not own runs on guarded. No thread is
created per call. API 3 had three lane threads per plugin, a thread per blocking call and up to four task threads
(K§10.3 item 14).

### 11.2 Compute dispatch

```rust
impl Engine {
    pub fn scope<'s, R>(&self, work: Work, body: impl FnOnce(&Scope<'s>) -> R) -> R;
}
impl<'s> Scope<'s> {
    pub fn spawn(&self, task: impl FnOnce(&mut Worker) + Send + 's);
}
pub struct Work {
    pub priority: Priority,
    pub owner: Owner,
    pub cancel: Cancel,
    pub memory: u64,
    pub deadline: Instant,
}
pub enum Priority { Interactive, Preview, Background }
```

| Topic | Rule |
|---|---|
| Tasks | Dispatch only after dependencies are ready and the next bounded batch fits. Use one worker for consecutive CPU stages of a tile where legal. Split at asynchronous waits. Keep owned state outside the scope across a resubmission |
| `scope` | The caller waits and runs no tasks (D108). Only the kit supplies the worker token that permits checkout. The scope returns after every spawned task has finished. Exclude the UI thread. |
| Tiles | Start at 256² for tileable work. Adapt to measured complete task time, reach, memory and remaining deadline. Limit the whole batch between cancellation points. Respect band ordering and indivisible frames. Test real seams and stitched coverage |
| Blocks | Order offline blocks on the stream's owning worker. While its pages are pending the same worker can run other ready tasks. Keep the stream exclusive. Requeue only the next unstarted work under §11.7 |
| Priorities | Interactive for direct edits and scrubbing, Preview for playback ahead and thumbnails, Background for export and analysis. Select the highest ready class. Promote one class for **each** `compute.age` of accrued ready wait. Preserve age across memory retries. Cancel obsolete work before ranking |
| Fairness | Within a class use deficit round robin by (document, plugin), debiting actual worker time. Oldest ready task first per owner. New arrivals cannot reset an owner's debit or jump an aged task. Reserve the next feasible batch on release before admitting more speculative work. Live audio capacity is separate |
| Session work | Session actors and job lanes are separate threads and do not compete for workers. A Job that needs heavy computation asks the host through an operation, and that work is scheduled as `Background` |
| Cancellation | Check the generation and absolute deadline on enqueue, wake, dispatch, before guest entry, between stages and at publication. Withdraw cancelled waiters immediately. Join running scoped work before releasing borrows. Measure worker release separately from late fences and disposal |

### 11.3 Audio threads and job lanes

| Thread | Rule |
|---|---|
| Live audio | Call `Stream::process` on a pinned guarded stream per placement, with no allocation, lock, host call, logging or compute dispatch. A cycle can include several calls. P§2.3 measured a bare boundary and warm allocator counts only. Qualify staging, clocks, validation and interruption under §11.6 |
| Native audio processor | One block of additional latency per node. Block n is scheduled for n + 1. The callback never waits. A missed presentation slot uses the prepared substitute once and leaves the placement active (section 11.6). [native.md](native.md) owns transport |
| Stream loader | One kit thread per app while a `streaming@1` stream is armed. It reads pages into the pool (section 6.6) and never runs guest code |
| Job lanes | A lane thread runs one segment of one Job on the Job's own instance, guarded, with host calls. User-started imports and exports run on the same lanes (D99, X-017). Units, checkpoints, pause and resume are in section 11.5 |

### 11.4 Admission when memory is short

The host sets `EngineOptions.memory_pool` under [§10.2](#102-the-budget-of-a-call) (D62). On desktop it
accounts for sample pages separately in `EngineOptions.stream_pool`. On web the same pages count inside
the app pool. Apply the combined reservation check in [§6.6](#66-stream-pages-streaming1) before arm.

The engine reserves bytes from the pool before an instance is created, before it grows, before it takes a larger
reservation, before a native helper is launched (`helper.memory`) and before `inference@1` allocates a tensor on the
CPU. When the pool cannot give the bytes the engine does, in order:

1. Drop idle pooled instances, least recently used first. Idle instances may hold at most half of the pool at any
   time (kept from `wasm.rs`, `may_stay_idle`).
2. Release unused reservations where memory can actually be returned. Reusing a freed span
   within an unchanged linear memory gives no credit back to the pool.
3. Reduce parallelism and use legal smaller tiles. Reserve the complete next batch atomically
   before worker checkout, including simultaneous staging, retained inputs and output space.
4. Queue feasible background demand only against an identifiable independent release within the
   remaining deadline. Hold no worker, partial new reservation or borrowed instance while waiting.
   Retain and charge all existing live state. Recheck on release, revoke, cancellation or expiry.
5. Refuse an impossible fit with `OutOfMemory`. Unconfirmed web retirement and a helper without
   disposal evidence provide no credit. Expiry and cancellation keep their own outcomes (§10.5).

The private refusal states the bytes asked, the bytes free and the size of the pool. The host shows them with the action
that would help (section 10.2). It is not memoed and counts toward no quarantine: the plugin did nothing wrong.

A refusal at the instance's own cap is a different failure with the same code. It names the cap ("Needs more than its
512 MiB limit"). Offer a size-specific raise only if the declared need, slot and shape allow it.
Memoize the instance-cap failure and count it as a budget overrun (section 10.6).

A live stream reserves everything in `arm`: if that fails the stream does not start, and it never fails for memory
while playing. A Job keeps its runtime's reservation across all units of one segment.

### 11.5 Jobs: units, checkpoints, pause and resume

A Job is a sequence of units (D58). This section fixes what a unit is to the engine and what happens to the Job's
instance between units (X-079). The author's side (`cx.checkpoint(&cursor)`, `cx.cursor::<T>()`, `JobEnd`) is in
[sdk.md](sdk.md) section 5.14, the kind in [kinds.md](kinds.md) section 2.10, and what a unit may commit in
[permissions.md](permissions.md) section 13.

| Term | Meaning |
|---|---|
| **Run** | One user action that starts a Job, through to its `JobEnd`, a cancel or a failure. A run may be paused and resumed many times. The units it commits form one undo group |
| **Segment** | One uninterrupted stretch of a run: one new instance and one entry into the guest's `run` phase. A run that is never paused or interrupted has one segment |
| **Seam** | The start of a segment, a `cx.checkpoint` that was saved, or the return of `run` |
| **Unit** | The work between two seams |
| **Cursor** | The bytes the guest gave to its last saved checkpoint, at most `job.cursor` (1 MiB). The host keeps it with the run |

**The mapping.** A unit is one budgeted call: it has its own `Budget` (`job.unit`), its own clocks and counters, its
own admission and its own `Receipt`. A segment is one entry into `craft_call`. The two differ because a Wasm guest
keeps its stack only while it stays inside the export: it cannot return to the host and later continue the loop it
was in. So the units of a segment are carried by one entry into `craft_call`, and the checkpoint host call is where
one unit ends and the next begins. While that host call is served the guest is parked inside the import, as in any
host call (section 9.2). On the wire every unit of a segment carries the segment's `call` id; the engine tells them
apart by a unit index, which the receipt records.

What happens at a checkpoint:

| Step | Who | What |
|---:|---|---|
| 1 | Guest | `cx.checkpoint(&cursor)`: one host call. The cursor travels as an input span |
| 2 | Gate | Check [recovery eligibility](permissions.md#job-units-pause-and-resume), source stamp and `job.cursor`. Serialize with cancel and retirement. Commit edits in the run's undo group and the local cursor atomically only if publication wins. Set `seam` and release unit leases on success. A refusal saves neither, returns an error and leaves the current counters in force |
| 3 | Engine | Close the unit and stop its clocks |
| 4 | Engine | After saving, check retirement first, then cancellation, then pause. Record `Retired`, `Cancelled`, `Paused` or continuation with the saved cursor. Write the unit's receipt and post one `UnitDone` |
| 5 | Engine, continue | Admit the next unit in the same guest invocation. Advance the unit index, reset the host request sequence to 1 and give the unit fresh clocks and counters. Return success from the import. Existing memory still counts toward admission |
| 5 | Engine, stop | Return the recorded status from the checkpoint. Every later import returns the same status without service. No new unit begins. Propagate the status out of `run` and drop the instance. Enforce `call.cancel_grace` (500 ms) if the guest ignores the signal |

| Topic | Rule |
|---|---|
| Budget of a unit | `job.unit`, the Job row of limits.md section 3: `call.memory`, `call.work`, `call.elapsed`, `call.output` per chunk and `call.host_calls`. Apply [Larger offline](limits.md#3-one-call-by-shape) within the slot caps. App-queue and user waits stop the elapsed clock, as for any session call (section 9.4) |
| No total | A run that keeps checkpointing has no total time and no total call count (`job.calls`). `job.elapsed` (10 minutes) bounds the wall time from one seam to the next, waits included. A Job that never checkpoints is one unit, so it ends inside its unit budget and inside `job.elapsed` |
| A unit over its budget | Stopped like any guarded call (section 10.5). The open unit's transaction is dropped and the instance with it. Units already committed stay. List the run as interrupted. Offer Resume only at an eligible checkpoint. It counts toward `call.overruns` |
| Between two units of one segment | Keep the same instance, stack and heap. Release leased handles at each successful checkpoint. Durable state must also suffice for a fresh resume. A device tensor retained by a Job belongs to that running owner (section 12.4) |
| Between two segments | No instance. It was dropped when the segment ended, and its lane and memory were freed. Nothing in guest memory survives. What the Job needs afterwards must be in the cursor, in placement data or blobs it committed, or in the package store |
| Panel observers | Report `cx.progress` at least once per unit without charging `call.host_calls`. [Filter](permissions.md#who-can-observe-a-result) by observer before coalescing by run in the actor. Recheck each progress update and completion on delivery |
| Pause | Show Pausing until the next successful checkpoint. Save first and return `Paused`. The paused run releases its lane and instance, leaves `job.concurrent` and offers Resume |
| Cancel | Cancel first drops the open unit. Commit first keeps that unit even if `Cancelled` replaces the acknowledgement. End recovery. `JobEnd::Partial(result)` can identify only prior committed results. Offer to keep the last committed result or undo the entire group |
| Interrupted | A trap, stop, retirement, close or crash discards uncommitted work. The last still-authorized durable cursor determines Resume even if the guest never received the commit acknowledgement. Without a cursor only an explicit restart is possible |
| Resume | A user action starts a fresh segment with a new instance, binding and handles. Recheck grants, input stamps and dependencies. Read `cx.cursor::<T>()` once at entry from the saved input span. Only a new run gets `Ok(None)`. Stop the segment on `WrongType` before allowing work. Keep the same undo group. Opening a document resumes nothing (D24) |
| Lanes | `job.lanes` (4) threads per app. At most `job.concurrent` (2) Jobs run per installation; more wait in the queue, and a resumed run queues like a new one |
| Captures | For admitted synthetic fixtures only, one folder per run, one numbered `.crec` per unit, including the last return or failure. Preserve segment boundaries. Select any unit for reporting. Replay from its actual segment entry, including all earlier units in that segment (D101, D194, section 14) |

### 11.6 Live audio timing

D109 supersedes the late rules in D85 and D107. The values come from [limits.md](limits.md) section 12.
The following contract governs `Stream::process`, the adapter and the helper (D120).

Distinguish three boundaries. The device requests a **cycle** with a trusted sequence, positive device frame
count and rate. Its period P is their ratio in seconds. The graph schedules **blocks** of at most the armed
maximum in session frames. Each block may issue several **calls** for contiguous spans. Keep the block ID,
absolute span offset and remaining budgets across splits. The mixer supplies the cycle on every live call,
even if conversion, looping or buffering causes several blocks to run in one callback. Never infer P from
session rate, speed, guest frames or a browser quantum. Reject unsupported device bounds before dispatch.

| Term | Rule |
|---|---|
| Live | The path supplies a device as it runs. Bounce, freeze, export and analysis use the offline Processor budget and never substitute a live fallback |
| Deadline | `audio.deadline` is an advisory wall-clock threshold equal to the device period, the device block size divided by sample rate. A non-real-time desktop offers no hard deadline or glitch-free guarantee. Splitting a block at a loop or seek preserves the full period for each call |
| Late | Measure elapsed time from call entry through validated completion. Late means strictly greater than P. Keep a valid late result for its still-open destination. Count and show an overload, even if preemption caused it |
| Stop | Stop a live call at or above `audio.stop`, the longer of two device periods and 20 ms of the call's own thread CPU time. Check again on return. A stop counts as a trap |
| Trap | A guest trap, panic, stop, invalid output or lost helper leaves no valid result. Never expose a partial buffer |
| Substitute | Prepare the effect input delayed by reported latency, silence for an instrument or the unchanged events for a note effect. The driver supplies this as `dry`. Validate shape and reserve storage before arm |

| Outcome | Output | State |
|---|---|---|
| `OnTime` or `Late` | Complete validated output | Continue with the same instance. Lateness never bypasses |
| `Retired` | No delivery from the old generation | Invalidate dependent work and retire off-thread |
| `Overflow` | Authorized substitute or silence on the affected path | Clear affected note ownership and reset per §8.1. Report capacity separately |
| `MissedSlot` | Substitute for the missed helper slot only | Keep enabled. Discard any result for the closed slot. Never move it to a later block |
| `Trapped` | Substitute | Under `audio.traps`, one trap bypasses the placement. Mark the stream failed and release the instance off the callback. The package's third trap in one session turns it off and reports `AudioOff` |
| `Bypassed` | Substitute without invoking the guest | Resume only after user action and successful rearm with fresh state |

The helper schedules block n for presentation at n + 1. At the boundary take any validated result ready for
that slot, even if its call was late. Otherwise report a missed slot unless a trap is already known.
Take one private batch of samples, events, controls, meter feeds and stream changes or none. Close the
presentation slot once. An expired result cannot advance the host's cursors or trigger a page load.
A subsequently detected trap counts once against its originating call. A miss adds no fault.
Recheck transport generation on handoff and discard stale completions as [native.md](native.md) section 8
requires. A disk miss follows section 6.6 independently.

**Retirement.** Match installation, authority, placement, transport and call generations through the final
device handoff. Order that handoff with revocation using [permissions §8](permissions.md). A superseded call
returns `Retired` even if valid and late. Drop the whole batch, invalidate dependent buffered mixes and use
only a still-authorized aligned substitute, otherwise silence. Release affected notes through the host's
ownership table. Never reset, reuse or free a running instance. Close delivery immediately, retain charges
and monitoring through actual unwind or confirmed termination, then reclaim off-thread (D115–117).
Cancellation itself adds no trap. A missed helper slot closes presentation alone. [Native §8](native.md#8-real-time-audio)
defines when a gap also requires a fresh stream.

**Stop enforcement.** Before arming, register the processing thread with a trusted monitor and verify a
bounded way to obtain the call's starting thread CPU time. Publish the baseline and identity of each active
call in preallocated storage. The monitor checks the thread clock against that baseline and signals only the matching active
generation. Completion and stop compete for that call once. Check CPU again on return so a call that
reached the bound between polls cannot publish. Charge no time in another call or while descheduled.
One guarded dispatch covers pending reset, committed restate, process and voice count in that order,
with one stop and validation outcome. Bypass and retirement run no guest.
A guarded Wasm epoch callback checks the matching signal. An elapsed
tick alone cannot end the call. For native audio the host monitors the helper worker from outside the process
and retires and reaps it on a stop. A live profile must independently prove interruption of a spinning guest, safe generation changes and real-time-safe callback operations on its admitted target. Record missed slots and wall-clock jitter under load. Keep the first qualification offline. Require real-time target measurements before any hard live promise.

**Meter and residency.** Touch committed memory and armed preload pages before playback and keep them
resident (`audio.resident`). The audio thread makes no system call, allocation or blocking wait. Use
preallocated counters and a histogram. For `audio.meter`, sum each placement’s elapsed call durations in a cycle and
divide by that cycle's P before recording a sample. Count a helper's work against its submission cycle.
Use completed cycles with work since the last drain, report peak and nearest-rank p99 of those shares
(with histogram resolution), and identify empty or incomplete windows. Mark overload above 1 even when
two 0.7 P calls individually finish on time. Also measure total callback time directly, since parallel
paths overlap. Keep late calls, device underruns, helper misses and disk misses separate. A kit thread drains reports, releases failed instances and notifies the host outside the callback.

**Denormals and agreement.** At `prepare`, `cx.flushes_denormals()` reports the actual processing mode.
On qualified desktop Wasm paths the engine sets flush-to-zero and denormals-are-zero around live and
offline processing and restores the caller's mode on exit, including a trap. The native helper sets the
mode around its own calls where supported. Where hardware flushing is unavailable, including browser
and pinned replay, report false and use software flushing in `craft::dsp`.

For identical inputs, settings, signal state and sample availability, successful live and offline calls on
the same engine agree byte for byte. This includes late completions with the same input supply.
Across engines `audio.agreement` bounds the largest sample difference to −120 dBFS, one millionth of full
scale. Include a decaying feedback tail in the comparison.

**Web qualification.** Withhold live audio on the web (D160). For a future worklet, the install-time
rewrite in §12.3 (D108) cannot establish elapsed or thread CPU time. Function and loop debits alone
leave variable-cost instructions and straight-line work unpriced. Require evidence for usable clocks,
the relation of metered work to the CPU stop, residency, page delivery and the cost of the bridge.
Report unavailable measurements explicitly. Keep valid late results for open slots.

### 11.7 Offline audio and cancellation

Use a fresh pinned instance and immutable inputs per render. A concurrent bounce needs its own memory
and authority. A busy exclusive native lease cannot be borrowed from playback. Queue outside the render
or refuse it. Pin the graph schedule, rate, quality, seed, source stamps and grants. Run in order from
reset, including the history needed before a selected range. A seek into a stateful effect cannot recreate
the prefix. Prepare latency before the first call, align parallel branches, trim the compensated head once
and drain the delay plus tails with silent input. Serial tails add, parallel tails take the longest aligned
path. Require a finite end for an infinite tail or feedback path. Refuse an unplanned latency change.

`Stream::render` uses the offline Processor row of [limits §3](limits.md) on a guarded worker. Start one
budget per admitted graph block. Charge loader waits, all splits, helper waits and validation to the same
elapsed allowance and accumulate guest CPU across calls. A split, wake or retry cannot renew either limit.
Represent a pending page as a dependency with a registered wake and a readiness recheck before
yielding the worker. On wake match stream generation, next block and remaining time. Resolve once
even if cancellation races readiness. Keep the pinned store charged and inaccessible to other tasks.
Never impose a device deadline, reuse live signal memory, checkpoint DSP or retry a partially advanced
block. Never print a substitute, a capacity refusal or a disk fade. Abort on an incomplete block.

Propagate the render's `Cancel` and absolute deadline to every dependent wait and page read. Wake the
waiter on cancel, revoke, change or expiry. Check again before dispatch, after validation and at the
[publication boundary](permissions.md). Interrupt outstanding work under §10.5, retire the render and
drop its staged audio, stems and receipts for unpublished output. Keep the failure receipt. If publication
already won, return its committed receipt. Keep charges until cleanup even after a waiting client returns.
An offline failure never increments the live trap count.

## 12. Three runtimes behind one trait

### 12.1 The trait

The module and authority are a fixed pair. Reject a mismatched digest, entry or variant
before allocating a guest or acquiring a helper. A native process is never shareable `Code`.
Recheck authorization before load release, registration, dispatch, first input exposure and
final handoff. Keep transport mappings behind the backend. Validate only frozen bytes or a
private snapshot. No mutable guest mapping can implement `Guest::region`.

Production backends are sealed inside the engine. Resolve backend and timing from the admitted target, phase
and path, including live versus offline, before preparing a call. No caller supplies a runtime or realtime flag.
`Checkout` is a mutable borrow tied to one worker, pool and admitted generation. It cannot cross threads or
escape its scope. Its `begin` takes no replacement spec and rejects a retired generation. Keep the worker borrowed through
unwind. Refuse new work in a stalled domain until the corresponding recovery report confirms retirement.

```rust
pub(crate) trait Runtime: sealed::Runtime + Send + Sync {
    fn name(&self) -> RuntimeName;
    fn load(&self, package: &Package, variant: &Variant) -> Result<Arc<dyn Code>, LoadError>;
}
pub trait Code: Send + Sync {
    fn instantiate(&self, limits: InstanceLimits, execution: &Execution) -> Result<Box<dyn Guest>, LoadError>;
}
pub trait Guest: Send {
    fn reserve(&mut self, execution: &Execution, len: u32) -> Result<Region, CallError>;
    fn release(&mut self, execution: &Execution, region: Region) -> Result<(), CallError>;
    fn region(&mut self, region: Region) -> &mut [u8];
    fn enter(&mut self, execution: &Execution, call: &Outgoing<'_>, port: Option<&dyn HostPort>) -> Turn;
    fn resume(&mut self, execution: &Execution) -> Turn;
    fn stopper(&self) -> Stopper;
    fn memory(&self) -> u64;
}
pub enum Turn { Done(Result<u32, Stopped>), Pending }
pub trait HostPort: Sync { fn host_call(&self, request: HostRequest<'_>) -> HostReply; }
pub enum RuntimeName { Wasmtime, Browser, Helper, Replay }
```

`Outgoing` is the request bytes and the regions with their slots and access. A `Region` is where a buffer's bytes
sit for this runtime: a reservation in linear memory (Wasmtime, replay), a staging buffer the worker glue copies
in (browser), or private host staging (helper). `Stopper` lets another thread stop a running call. `enter`
returns `Done` on Wasmtime, the helper and replay, and `Pending` in a browser, where the reply arrives as a
message. Everything above the trait (packages, pools, actors, budgets, validation, the memo, receipts) is shared
code. The four byte strings of section 7 (request, reply, host request, host reply) are identical on every
runtime; only the carrier differs. The gate cannot tell which runtime a request came from, except by `Principal`.

### 12.2 Wasmtime, the native helper and the replay runtime

Test the installed desktop executable under its actual execution policy with a trusted
fixture before enabling the runtime. Require guarded compilation, interruption, recovery
and trap handling alongside the app's crash reporter on the actual architecture.
Cache authentication failure permits compilation from verified Wasm only if policy permits.
No unguarded execution, automatic native escalation or replay engine substitution.
See the [desktop checks](research/platform-review.md#desktop-execution).

| | Wasmtime | Native helper ([native.md](native.md) owns it) | Pinned replay |
|---|---|---|---|
| Type | `WasmtimeRuntime`: sections 5 and 6 | `HelperRuntime` | `ReplayRuntime`: the exact pinned Wasmtime release with fuel enabled and `memory_init_cow(false)` recorded in the replay profile |
| Used for | Ordinary guarded desktop Wasm execution | Native variants | Offline `craft-ext run --capture`, benchmark 16 and the developer tool’s verify action. §7.3 separately specifies bounded pure conversion. |
| `load`, `instantiate` | One `wasmtime::Engine` per configuration per kit `Engine`, without a process static. `Code` is an `InstancePre` from the code cache | Prepare verified immutable image metadata and leases. Instantiate only under admitted `Execution` and a supervised exclusive process generation | Compile or admit the verified module under the replay configuration with a distinct cache identity. Refuse a missing or mismatched Wasmtime version, fuel profile or copy-on-write setting. |
| `reserve`, `region` | Reservations in linear memory. A `Store` is used by one thread at a time and moves between threads with its instance | Return slices only over private staging. Charge transfers. Use [region ownership](native.md#region-ownership) for transport behind this boundary | Reservations in linear memory |
| `enter` | Runs `craft_call` on the calling thread | Sends the unchanged §7.3 request after the [reference array and scheduling hint](native.md#control), then waits for `Reply`. Inside the helper the library sees the pointer-width `CraftCall` of native.md section 3, generated from the same definition | Replay runs `craft_call` with the `REPLAY` flag on a capture ([tooling.md](tooling.md) section 7): request, input buffers and every host reply in order |
| Host calls | The import is linked once per `Linker`: to the port for session instances, to a trapping function for compute instances | A `HostCall` frame carries the `CraftHostRequest` of section 7.4; the engine calls the same port and answers with `HostReply`. Inside the helper the host call takes the one call descriptor pointer of section 7.2 (D49) | Replay answers from the capture. A different host request at any `sequence` is a divergence |
| Stopping | Section 10.3 on guarded, including live CPU-time stops. Section 10.4 governs resource retirement | Require confirmed exit and disposal before slot reuse. A process serves one authority context in its lifetime | Arm finite replay fuel before instantiation, account for initialization and renew the allowance only at the recorded Job unit boundaries |
| Result check | Section 8.6 | Section 8.6 | Check the captured outcome and ordered host exchanges. Compare exact encoded results and finite float outputs under the kind agreement rule. NaN payloads are unspecified and §8.6 still rejects nonfinite float outputs. Compare audio samples under `audio.agreement` (§11.6) |
| Not verified | Wasmtime's trap handlers beside each app's crash reporter (Mach exception ports on macOS by default; P§1.3). Part of benchmark 8 | See native.md | A replay engine or profile change requires a deliberate kit commit and requalification against the recorded determinism and fuel-exhaustion corpus |

### 12.3 Browser

Use the browser's WebAssembly engine in dedicated workers. Only the trusted bridge has web
APIs. The guest gets at most `craft.host_call`. Reject other imports, guest scripts and shared
guest memory. No UI-thread execution or general wasmi fallback. Qualify on the deployed page,
including its worker policy, in a fresh host fixture without running package code (D159–160).

| Topic | Design |
|---|---|
| Workers | Serialize the package mailbox. Keep separate instances per §6.2 and one executing call per worker. For compute try `max(1, min(4, hardwareConcurrency − 1))` lanes, reducing for actual availability and reservations. A reported one permits trying one. If none start, omit worker execution. Keep a worker available for an admitted blocking session or refuse it |
| Module compile | Test worker creation, compile, module delivery and entry on trusted bytes under current policy. Never relax policy. After static validation and activation compile the verified module asynchronously and send only to admitted workers. Use the closed runtime exports (§7.1). No descriptor invocation, executable package cache or network dependency |
| Lent buffers | A Wasm memory cannot be transferred, and sharing it needs a shared-memory module, which the profile refuses. The engine fills `Region` staging buffers; the bridge posts them as transferable `ArrayBuffer`s, one message per authorized batch. The worker glue keeps the reservation table of section 8.3, calls `craft_alloc` between calls, copies inputs in with `Uint8Array.set`, writes the descriptor, calls `craft_call`, reads `reply_len`, and transfers the reply and outputs back in fresh buffers. It re-creates its views after every guest entry, because `memory.grow` detaches `memory.buffer`. The engine validates reply and outputs exactly as on desktop (section 8.6) |
| Budgets | Verify the module's actual memory maximum against `code.wasm.memory_max`. Absent or above the entry's effective limit means `Limit` on web, even if a sibling needs that much. Reserve that maximum before instantiation because the bridge cannot intercept each growth. Count simultaneous staging, transferred buffers, idle instances, streaming and unreleased generations inside `memory.pool.web`. Keep accounting across ownership transfer. Reduce parallelism or refuse before allocation |
| Time | For ordinary single-thread guest execution debit active wall time conservatively against `work` where thread time is absent. Charge the whole guest interval including descheduling. Pause this debit only in trusted host waits. Keep the separate elapsed deadline and its authorized exclusions (§10). Reject on expiry at every dispatch, import, reply and commit even if the timer has not fired. Withhold routes requiring unavailable clock accuracy or a bounded physical stop |
| Audio | Offline uses §11.7 on a qualified worker. No live offer today. A future worklet needs a pinned instance per stream, proven page delivery, install-time validation of a metered derivative, independent stop and §11.6 evidence. A rewrite charging function entries and loop headers misses bulk work. No regular worker on the callback |

**Synchronous host calls.** Probe the exact transport with a bounded request, reply, cancelled wait
and a delayed reply to a reused slot number. Use the first qualified route for the binding generation.
Keep the page responsive. Never change mechanisms mid-call.

| Order | Mechanism | Required evidence |
|---:|---|---|
| 1 | Dedicated worker wait | Cross-origin isolation, successful shared control-buffer exchange and a permitted `Atomics.wait` on the worker. The host pump writes bounded reply bytes, publishes completion and notifies. The worker checks the state before waiting and after wake or timeout. No guest mapping of shared control storage |
| 2 | Stack suspension | Exercise a suspending import and promising export together through the deployed bridge. Demonstrate return, cancellation and exception settlement. A property check alone is insufficient |
| 3 | Neither | Return `HostCallsUnavailable` for any entry with a host-calling phase, including Jobs. Only independently eligible routes such as pure processors or data assets remain |

Test a single module containing a pure processor and a designer requiring imports. With
neither transport, bind the processor and omit the designer. Link the processor's unused
import to the §7.4 trap. Force a call and verify zero broker requests and no output.
Decide from the entry's phases, never from a module-wide import count or a successful
run that happened to skip the call.

**Delivery and loss.** Bind each transfer, batch member and parked slot to the owner, authority,
worker generation, call and deadline. Serialize the first transfer or shared write with
[revocation](permissions.md#8-revocation-and-publication). Never pre-send later calls' inputs
on the strength of the first call's approval. Batch only when the guard covers every member at
handoff. Validate again before guest delivery, on return and before each external effect.
An already delivered byte cannot be withdrawn. Retire the entire affected context.

On timeout, lost ownership, closing page, message failure or cancellation, close publication
first and invalidate pending slots. Terminate an unresponsive worker. Every resident instance
on a lost worker is gone. Fail unfinished calls once without blaming unrelated entries. No
cleanup message is required. Keep uncertain reservations charged. A termination request supplies
no join or evidence of reclaimed memory. Use spare independently reserved capacity only. When
exhausted stop admitting until proven release or a verified fresh environment. Never clear charges
by changing profile, reloading a tab or expiring a timer. A deployment unable to bound retained work
must withhold that execution path.

Retry only independent pure compute with known non-publication, fresh inputs and admission
inside the remaining budget. Reconcile effects by host receipt. Never automatically replay a Job,
host action or uncertain handoff. Use [eligible recovery](permissions.md#job-units-pause-and-resume).
See the [platform evidence](research/platform-review.md) for transport and timer limits.

### 12.4 Beside the runtimes: host kernels, shaders and `inference@1`

Not everything a plan runs is guest code. Host kernels, shader passes and trained models are host work, and none of
them is a runtime of this chapter (D66).

| Work | Runs in | The engine's part |
|---|---|---|
| Host kernel | Host code, as a task on a compute worker | Schedules the task in `Engine::scope`. No instance |
| Shader pass | The app's GPU device, driven by `craft-plugin-compute` | None. A buffer that crosses to or from a guest is lent (section 8.3) |
| `inference@1` | The kit's compute service on a qualified GPU or its CPU fallback | Reserve host memory, gate session access and lend only the inputs and results that cross the guest boundary |

**Calling the service (D123).** A supported raster Processor declares `inference.infer(g, &model, inputs)` in the graph.
The host schedules `Op::Infer` outside the guest. Processor calls cannot make host calls. Only the [listed session kinds](kinds.md#32-additions-and-the-extension-list)
may use `cx.services().infer(&model, inputs)` through the gate, subject to the entry's offer, input authority
and budget. Park a long service operation through section 9.2. No inference service in audio prepare, process or offline block rendering. Use an independently bound analysis Job.
Use the same scheduler, preprocessing rules and validated tensor interface on both paths.

**Verification.** Before any model is available, validate the referring declaration in section 3.2 against
the profile and the consumer's interface. An absent pack leaves the dependency unresolved. The host offers
local installation. At install, independently validate the actual graph, indexed weights and `model.json`
against [compute.md section 9](compute.md#9-host-services). Compare pack id, version and content digest, ordered
tensor schema including bounds, licence identity, profile and estimate to the reference. Recompute the
converted node count, weight bytes and estimate. Check embedded declarations against the same rules.
Reject mismatches before execution. Expose no raw model member to guests. Recheck the consumer, enabled
asset, pinned pack, bound inputs and permitted edge at dispatch and delivery. Missing required dependencies block only
their consumers. Omit missing optional capabilities. On removal invalidate outstanding work for that
dependency, discard provisional data and retire the lease after completion. Preserve saved pins.

**Memory and lifetime.** Charge CPU tensors to `memory.pool` through `Engine::reserve` and GPU tensors
to the device budget. Apply `nn.tensor` (1 GiB) to each tensor after planning attention slices. Charge
retained device state across calls to its owning session or Job. Recheck authority, owner, declared source and destination, schema and
backend generation on reuse. Release on owner retirement, revocation or device loss. A failed operation
cannot replace committed state. A resumed Job reconstructs required state from authorised durable inputs.
A tensor passed to a guest kernel follows section 8.7. Host preprocessing, helpers, scoped vector search,
tiling, `nn.time` and the sixteen model classes are specified in [compute.md](compute.md) sections 9 and 10.

## 13. Determinism and reproducibility

| Path | Promise | Basis |
|---|---|---|
| Wasm on CPU, any qualified runtime, audio Processors excepted | Bit-exact for finite outputs: the same module digest, request and inputs give the same finite output bits across qualified machines, OSes, thread counts, tile layouts and instance ages. NaN payloads are unspecified | Relaxed SIMD and threads are off under `craft-wasm-1`. Benchmark 16 must qualify each advertised path. Across machines and OSes this is a target until kinds.md's two-machine conformance test passes; B2 measured one machine |
| Audio Processor, same engine | Bit-identical finite samples for equivalent successful live and offline processing | Same denormal mode and inputs under section 11.6 |
| Audio Processor, different engines | Within `audio.agreement` (−120 dBFS) | Check software flushing and the host's reported mode on every path |
| GPU shader | Apply [compute §12](compute.md#12-preview-and-final) to each plane and frame, including alpha. Require exact discrete outputs | Check normalized maximum and RMS errors on every advertised route |
| Native helper | No promise across machines. Same machine and build: the kind's own tolerance | The code is not ours |

| Topic | Rule |
|---|---|
| NaN | NaN payloads are unspecified, including in intermediate values. An exact kernel must never use a payload to choose a finite result. Section 8.6 still rejects nonfinite float outputs before result publication. Hot paths do not canonicalize NaNs |
| Instance age | Pooled memory can retain earlier same-authority data. Compare fresh and aged runs, dirty inputs, globals, shuffled order, allocation patterns and tile boundaries. Refuse observed divergence. Finite outputs alone cannot prove determinism |
| What a project records | Every receipt has a `PathId`: runtime name and version, configuration, module digest, variant, and for GPU the adapter name and driver version. The kind stores it in the placement's semantic profile and in export records ([persistence.md](persistence.md)). Preserve the recorded implementation and check compatible profiles under [compute §§10–12](compute.md#10-caching-and-invalidation). An agreement class alone cannot authorize a cache hit or a path switch |

## 14. Diagnostics

Build a `Receipt` on success or failure without allocating (about 200 bytes). A single-call capture is one
`.crec` file (D50). A Job capture is a folder with one file and receipt per unit (D101, section 11.5).

```rust
pub struct Receipt {
    pub call: CallId, pub unit: u32, pub path: PathId, pub entry: u16, pub phase: u16, pub instance: u64,
    pub fresh_instance: bool, pub queued: Duration, pub guest: Duration, pub host_calls: u32,
    pub host_time: Duration, pub parked: Duration, pub copied_in: u64, pub copied_out: u64, pub lent: u64,
    pub memory_high: u64, pub outcome: Outcome,
}
```

| Item | Rule |
|---|---|
| Capture | Only for an explicitly admitted [synthetic fixture](permissions.md#diagnostics-and-replay), write a local `.crec` with receipt, package identity, offer, budget, pinned replay Wasmtime version, fuel policy and fixed copy-on-write setting, request, input buffers and ordered host exchanges. Never send document content. A Job uses the folder format below ([tooling.md](tooling.md) section 7) |
| Logs | A guest logs by appending to the log tail of its reply (`wire.log`, 4 KiB a call) or, in session code, through the `log.write` operation. The engine adds its own lines for failures. Discard guest lines before queueing outside fixture mode. Write only redacted host fields to the journal kept from `K/crates/plugin-host/src/journal.rs`, bounded by `log.journal` (512 lines, 64 KiB, 4 KiB a line), partitioned by profile, session and entry authority. Calls on the audio thread do not log; a kit thread reads their receipts and the stream's late and trap counts |
| Audio replay | Reconstruct the ordered authorized input prefix from reset, including splits and stream supply. A midstream receipt alone is diagnostic only. Report incomplete replay if any required input is unavailable. Never checkpoint instance memory or capture on the callback. |
| Crash capture | Capture a redacted outcome, trap code, entry, phase, package and final module digests, buffer layout classes and Wasm function offsets. Exclude request bytes, contents, credentials and guest-supplied panic text. Retain bounded records in memory. Save only a user-reviewed report. Never re-enter the guest for diagnostics. |
| Counters | `K/crates/plugin-host/src/measure.rs::Counters`, kept and extended: calls, failures by code, instances created, reused and dropped, bytes copied in and out, bytes lent, compile time, cache hits and misses, queue wait by priority, park time, epoch ticks, memory in use and idle. `Engine::counters()` returns a snapshot. Tests assert on counters, never on timings |

**Job capture and replay (D101, D106, D194).** Write one numbered `.crec` per recorded unit under
`target/craft/captures/<entry>-<run>/`. Record the starting cursor, call and unit identities, and an end
marker for checkpoint, final return or failure. At a saved checkpoint record the exact cursor and whether
the winning result was retirement, cancellation, pause or continuation, in that priority order.
Distinguish a committed checkpoint from its acknowledgement. A failed checkpoint creates no boundary.

`craft-ext run --capture <folder>` verifies the package digest and unit continuity before executing.
Replay consecutive units of a segment in one guest invocation. Compare the saved bytes at each checkpoint,
reset clocks, counters and sequence and apply recorded outcomes. At each resume use a fresh instance and
fresh replay handles. `--from-unit <n>` starts reporting at that unit. First reconstruct
its containing guest invocation from the recorded start or actual admitted resume,
including every earlier unit in that segment. Read the cursor once at entry. Use `None`
only for the start of the run. Reject an unavailable prefix or a fabricated resume.
Budget and compare all prefix work. Never skip a prefix divergence. Resolve recorded handles against the replay environment and
serve recorded replies without publishing edits. On divergence report the unit and host request number.
Use [tooling §7](tooling.md#7-debugging) for admission, ordered comparisons and debugging.
The separate `--rebuild` mode tests a source change explicitly.

## 15. Public Rust API of `craft-plugin-engine`

Everything L3 sees, plus `Describer`, which only `craft-ext` sees. Shown earlier and not repeated: `Staging`, `Finished`
(section 8.4); `HostCalls`, `Served`, `HostRequest`, `HostReply` (9.2); `Budget` (10.2); `Scope`, `Work`, `Priority`
(11.2); `Receipt` (14).

```rust
impl Engine {
    pub fn new(options: EngineOptions) -> Result<Engine, EngineError>;
    pub fn verify(&self, file: &Path) -> Result<Staged, PackageError>;
    pub fn open(&self, digest: Digest) -> Result<Package, PackageError>;
    pub fn prepare(&self, package: &Package, variant: &Variant) -> Preparing;
    pub fn session(&self, module: &Module, authority: Authority, host: Arc<dyn HostCalls>) -> Session;
    pub fn pool(&self, module: &Module, authority: Authority) -> Pool;
    pub fn stream(&self, module: &Module, authority: Authority) -> Result<Stream, CallError>;
    pub fn job(&self, module: &Module, authority: Authority, host: Arc<dyn HostCalls>, start: JobStart)
        -> Result<Job, Busy>;
    pub fn scope<'s, R>(&self, work: Work, body: impl FnOnce(&Scope<'s>) -> R) -> R;
    pub fn reserve(&self, bytes: u64) -> Result<Reserved, CallError>;
    pub fn completions(&self) -> Completions;
    pub fn retire(&self, authority: Authority, reason: Retire) -> Retiring;
    pub fn reports(&self) -> Reports;
    pub fn counters(&self) -> Counters;
}
pub enum Report {
    Quarantined { authority: Authority, entry: u16 },
    Stalled { domain: DomainId, generation: u64, retained_bytes: u64 },
    Recovered { domain: DomainId, generation: u64 },
    Bypassed { stream: StreamId, cause: Bypass }, AudioOff { authority: Authority },
}
pub enum Bypass { Trap, Stop }
pub struct EngineOptions {
    pub store: PathBuf, pub memory_pool: u64, pub stream_pool: u64, pub workers: Option<usize>,
    pub wake: Arc<dyn Fn() + Send + Sync>, pub capture: Option<Capture>,
    pub dev: bool,
}
impl Preparing {
    pub fn poll(&self) -> Option<Result<Module, LoadError>>;
}
pub struct CallSpec {
    entry: u16, phase: u16, admission: Admission, inputs: Option<u128>, layout: CallLayout,
}
pub struct SessionCall {
    pub spec: CallSpec, pub request: Vec<u8>, pub buffers: Vec<Lend>, pub class: Class, pub token: u64,
}
pub enum Class { Ordered, Latest(u64) }
pub struct JobStart {
    pub spec: CallSpec, pub request: Vec<u8>, pub buffers: Vec<Lend>, pub cursor: Option<Vec<u8>>, pub token: u64,
}
impl Session {
    pub fn send(&self, call: SessionCall) -> Result<CallId, Busy>;
    pub fn cancel(&self, call: CallId);
}
pub struct Completion { pub token: u64, pub call: CallId, pub result: Result<Reply, CallError>, pub receipt: Receipt }
pub struct UnitDone { pub token: u64, pub call: CallId, pub unit: u32, pub receipt: Receipt }
pub enum Posted { Call(Completion), Unit(UnitDone) }
impl Pool {
    pub fn ready(&self) -> bool;
    pub fn checkout<'w>(&'w self, worker: &'w mut Worker, spec: &CallSpec) -> Result<Checkout<'w>, CallError>;
}
impl Stream {
    pub fn id(&self) -> StreamId;
    pub fn arm(&mut self, spec: &CallSpec, block: BlockShape, streams: &[StreamSet]) -> Result<(), CallError>;
    pub fn process(&mut self, cycle: DeviceCycle, request: &[u8], input: &[u8], dry: &[u8], output: &mut [u8]) -> Block;
    pub fn render(&mut self, cancel: &Cancel, request: &[u8], input: &[u8], output: &mut [u8]) -> Result<(), CallError>;
    pub fn meter(&self) -> Meter;
    pub fn disarm(&mut self);
}
pub struct DeviceCycle { pub sequence: u64, pub frames: u32, pub rate: u32 }
pub enum Block { OnTime, Late, MissedSlot, Trapped, Bypassed, Overflow, Retired }
impl Meter {
    pub fn late(&self) -> u64;
    pub fn missed_slots(&self) -> u64;
    pub fn disk_misses(&self) -> u64;
    pub fn capacity_misses(&self) -> u64;
    pub fn traps(&self) -> u32;
    pub fn bypassed(&self) -> Option<Bypass>;
    pub fn take_load(&self) -> Load;
}
impl Load {
    pub fn peak(&self) -> Option<f64>;
    pub fn percentile(&self, fraction: f32) -> Option<f64>;
    pub fn incomplete(&self) -> bool;
}
pub struct StreamSet {
    pub id: String, pub slots: Vec<Arc<dyn SampleSource>>, pub preload: u32, pub fade: u32,
}
pub trait SampleSource: Send + Sync {
    fn frames(&self) -> u64;
    fn channels(&self) -> u8;
    fn rate(&self) -> f64;
    fn read(&self, first_frame: u64, interleaved: &mut [f32], cancel: &Cancel, deadline: Instant) -> Result<(), SampleError>;
}
pub enum SampleError { Changed, Revoked, Unavailable, Cancelled, Timeout }
impl Job {
    pub fn pause(&self);
    pub fn cancel(&self);
}
impl<T> Parked<T> {
    pub fn new() -> (Parked<T>, Fulfil<T>);
    pub fn user_wait(self) -> Parked<T>;
}
impl<T> Fulfil<T> { pub fn send(self, value: T); }
pub struct CallError { pub code: ErrorCode, pub detail: ErrorDetail, pub receipt: Receipt }

#[cfg(feature = "describe")]
pub struct Describer { engine: Engine, limits: DescribeLimits }
#[cfg(feature = "describe")]
impl Describer {
    pub fn new(limits: DescribeLimits) -> Result<Describer, EngineError>;
    pub fn describe(&self, module: &[u8]) -> Result<Vec<u8>, DescribeError>;
}
#[cfg(feature = "describe")]
pub struct DescribeLimits { pub elapsed: Duration, pub memory: u64 }
#[cfg(feature = "describe")]
pub enum DescribeError { Invalid(ValidationError), Trapped(TrapCode), HostCall, OverBudget, BadResult, TooLong }
```

| Rule | Detail |
|---|---|
| Three ways to run code, one per context | `Session::send` (session, asynchronous, completion posted); `Checkout::begin` then `Staging::run` (compute, synchronous on a worker); `Stream::process` (compute, pinned). `Engine::job` starts one segment of a Job on its own instance and posts a `UnitDone` at each seam and a `Completion` at the end (section 11.5). The engine configuration is a property of the `Module` |
| No guest internals | Nothing returns a guest pointer, a Wasmtime type or a raw `Region`. Buffers are borrowed slices with lifetimes |
| No L3 meaning | No function takes a kind, an app name, a document or a permission. `Authority` and `Arc<dyn HostCalls>` are the only things L3 passes down to stand for them. The store (install, remove, `store.json`) is in `craft-plugin-host` |
| Completions | `Engine::completions` yields `Posted`: a `Completion` for each finished call and a `UnitDone` for each Job seam |
| Packs | `verify` and `open` read a model pack as they read a package. A pack has no `Module` and nothing to `prepare` |
| Drop retires | Dropping `Session`, `Pool`, `Stream` or `Job` retires what it owns. `Retiring::wait(timeout)` reports when the last instance of an authority is gone |
| Reports | `Engine::reports` carries stalls and confirmed recovery by domain and generation, quarantine, a bypassed stream with its cause, and a package's third live-audio trap (section 11.6). The host decides what follows |
| Live audio | `Stream::process` commits validated output on `OnTime` and `Late`. `MissedSlot`, `Trapped`, `Overflow` and `Bypassed` deliver `dry`. `Retired` closes delivery. Offline `Stream::render` has no dry argument. Section 11.6 fixes the substitute by kind |
| One memory account | `Engine::reserve` charges `memory.pool` for memory that is not an instance's: a helper's, or a CPU tensor of `inference@1`. Dropping the `Reserved` returns the bytes. A refusal is `OutOfMemory`. Only the trusted report includes free bytes |
| Sample streams | At arm match each `StreamSet` to the manifest's id, slot count, preload and fade. The driver supplies gated `SampleSource` objects. The loader reads whole interleaved frames off the callback and fills the pool under section 6.6 |
| Build time only | Only `craft-ext` enables the `describe` feature. Build calls the guarded `Describer` once. Map `HostCall`, `OverBudget`, `BadResult`, `Trapped` and `TooLong` to C0120 through C0124 respectively. Check length against `wire.descriptor` before decoding. Compare two independent builds for C0430. No descriptor calls on native images |

## 16. Failure modes

Each failure discards open work and yields a receipt and a redacted journal line. Earlier committed units and completed sink handoffs keep their own outcomes.

| Failure | Detected by | Engine action | Instance | User sees | Retry |
|---|---|---|---|---|---|
| Trap or panic | Wasmtime trap, including stack overflow and `unreachable`; reply status 2 | `Trapped` with trap code, or `Panicked` under §14; memo; count toward quarantine | Dropped | Failure badge where the entry is used; row in the Plugins window | Same inputs: no (memo). New inputs: yes |
| Timeout | Epoch deadline or work sample | Stop ladder (section 10.5); `Timeout`; counted as a budget overrun | Dropped | "Stopped: took longer than …" with the limit | Yes; third in a row suspends |
| Out of memory, instance cap | Limiter refuses `memory.grow`; the guest returns an error or traps | `OutOfMemory` naming the cap; memo; counts as a budget overrun | Dropped | "Needs more than its 512 MiB limit" and a size prompt only for an eligible raise | After a permitted raise or a smaller request |
| Out of memory, pool | Admission (section 11.4) | The five steps in order; then `OutOfMemory`. Keep available bytes and pool size private to the host. No memo, no quarantine count | None made | "Needs 396 MiB, 210 MiB free in the plugin pool" and the action that would help | Yes, automatic for queued work |
| Late live call | Elapsed time beyond the device period | Keep valid output for an open slot and count overload | Kept | Meter shows peak, p99 and overload | Continue |
| Missed helper slot | No valid output at presentation | Substitute for this slot and reject stale delivery | Kept unless trapped | Miss counter | Continue |
| Live audio trap | Guest trap, the stop at `audio.stop`, bad output, lost helper | Use the aligned §11.6 substitute for this kind, bypass the placement, report it; the package's third in a session reports `AudioOff` | Dropped by a kit thread | "Bypassed: stopped while playing"; on the third, the plugin turned off with the reason | The user turns it on |
| Stream miss | Supply reaches the fade reserve | `pending` while the voice can still fade. A new random request returns `PageState::Pending` independently | Kept | Disk meter | Loader continues |
| Job unit over budget or trapped | As for any guarded call | Stop; drop the open unit's transaction; keep committed units and only an eligible checkpoint | Dropped | Interrupted | Offer Resume only for eligible recovery |
| Bad output | Validation (section 8.6): size, structure, canary, non-finite value | `BadOutput` naming span and offset; memo | Dropped | Failure badge; the kind's fallback is drawn | Same inputs: no |
| Bad message | Decoder on a reply or host request; descriptor checks | `BadMessage` with field path. Only a recoverable request body error returns a typed reply (§7.4) | Dropped on protocol fault | Row in the Plugins window | Yes |
| Missing module | `open` or `prepare`: member absent or digest mismatch | `Unavailable`; the entry binds as Not hosted; the package is marked damaged | None | "Plugin files are damaged. Reinstall" | After reinstall |
| Cache corruption | MAC mismatch, compatibility hash mismatch, `deserialize` error | Delete the artifact, recompile from the verified module, count `cache_rebuilt` | None affected | Nothing; a short `NotReady` | Automatic |
| Worker loss | A desktop compute thread ends | Fail its task once. Confirm exit and reclaim borrows before replacement. Requeue only eligible untouched work inside the original deadline | Keep uncertain charges. Browser loss follows §12.3 | Report failure | No automatic replay of effects |
| Helper crash outside live audio | Process exit or broken channel | Invalidate outstanding work and reap. Apply `helper.failures` as in section 10.6 | Drop all instances in that generation | Show affected placements and last failure | `helper.retry` permits one automatic retry only of an idempotent preview after confirmed exit and disposal, within budget and while eligible. Never repeat a Job or side effect |

## 17. Test plan

All suites live in `craft-plugin-engine/tests` and run on Linux, macOS and Windows in CI. Hostile modules are
built by a Rust generator in the test crate (`wasm-encoder`), not checked in as binaries.

| Suite | Cases | Passes when |
|---|---|---|
| Layout admission | Fit a View exactly, then add one output byte with the same complete reply bound. Change a slot after checkout. Make a later allocator overwrite earlier bytes | Refuse excess before allocation. Reject the changed slot. Fill only after the last allocator call and check the exact input |
| Read groups | A per-keystroke Provider asks for 16 then 17 independent reads on fresh calls. Mix in an optional refusal, an edit, a checkpoint and an overfull reply separately | Only valid groups reach service. Count each item, preserve refusal positions, keep the unit index and reject excess without dispatch |
| Deadlines | Hold a check in the mailbox past its own cutoff and again past the event cutoff. Return a late Allow | Enforce the missing-result policy once. No permission, delivery or fault charge for an unserved check |
| Hostile package | Every row of the archive rules (section 3.1): path escape, case collision, symlink, bomb, undeclared member, digest mismatch, oversize manifest, duplicate names. A crash injected at each step of install and removal; two processes installing the same package | `verify` refuses each with its own code and leaves nothing in the store; the store reopens consistent and no partial package folder is ever visible |
| Hostile module, static | Extra import, WASI import, start function, shared or 64-bit memory, missing or mistyped export, mistyped `craft_descriptor`, too many tables, relaxed SIMD, threads, exceptions, GC, tail calls, multi-memory; `externref` in a function type, a local, a global, a table, an element segment and an instruction | `prepare` refuses each before any code runs. A module using only the profile, `funcref` tables included, passes |
| Descriptor never called by a host | The `descriptor_tripwire` module of section 7.1 through verify, install, open, bind, prepare, instantiate, every phase, hot reload and retire, on guarded Wasmtime and in the browser runtime; `craft-ext inspect` on its packed file; `describe_feature_is_tool_only` over the host, adapter and helper crates | Zero traps and no crate but `craft-ext` resolves the `describe` feature. Under `craft-ext build` the same module fails, which proves the tripwire is armed |
| Completion | Return an empty success after ignoring each nonzero import status. Send a typed refusal with untouched output and a valid preview followed by retirement | No accepted output in any case. Drop the faulty instance. Distinguish refusal from unwritten success and preserve earlier committed units |
| Descriptor export at build time | Attempt host access, exceed either time or memory, return an invalid span or malformed bytes, trap or panic, and exceed `wire.descriptor` by one byte. Return differing bytes across the two builds under `pack --twice` | C0120 for host access, C0121 for either budget, C0122 for span or decoding, C0123 for trap or panic, C0124 for excess length, C0430 for a mismatch. Nothing written |
| Hostile module, dynamic | Overwrites the descriptor, lies in `reply_len`, writes outside its spans, returns an unknown status, `craft_alloc` returns 0 or an unaligned or overlapping block, host call with wrong `instance`, `call` or `sequence`, host call from a compute instance, re-entry attempt, 65th batch item | Each fails with the code in section 7.6, the instance is dropped, and the next call on a new instance succeeds |
| Limits | `limits_match_the_table`: the wire crate's constants against limits.md. One case at each limit and one past it for every framing limit, every row of section 10.1 and every `Budget` field per shape. A module that declares 4 GiB. 100 instances growing in turn; idle trim; the five admission steps | The table and the constants agree. Respect each inclusive or exclusive boundary, including equality at expiry. Plugin memory never exceeds `memory_pool`, the steps run in order, and only trusted host reports include free capacity |
| Job units | A Job that checkpoints 10,000 times; pause asked in the middle of a unit; cancel in the middle of a unit and at a seam; a trap in the third unit; a unit one host call past `call.host_calls`; a cursor one byte past `job.cursor`; request Resume after each, refusing cancelled or ineligible runs; a second Job of the same package while a panel is open | Each unit has its own receipt and its counters start at zero. Pause ends the segment only at a checkpoint and the instance is gone afterwards. A resumed segment runs on a new instance, reads the last saved cursor and holds no handle of the earlier one. Committed units survive every failure. The panel's calls complete while the Job runs |
| Job replay | Capture multiple uninterrupted units then pause, resume and fail. Cancel on each side of publication. Select each unit with `run --capture <folder> --from-unit <n>`. Corrupt the digest, remove a required prefix unit and alter an earlier reply in separate runs | One receipt and file per unit. Cursor and edit commit together. A saved pause or cancel grants no further service. Replay the segment prefix without a new resume or duplicate edits. Reject digest or numbering errors before execution. Report an earlier divergence by unit and request even when reporting was to start later |
| Sample streaming | Exercise onset, offset, fractional rate, seek, stop, first random request, out-of-range page, request cap, cold loader, change and revoke. Test a short preload and admission of 129 independent stereo streams at rate 1 with 1,024 frames per block beyond the onset table | Check exact frame positions and copy counts. The first 128 streams fill 1 MiB. Refuse the excess reservation before sounding it. Preserve active voices. Pin heads and signal a disk miss with at least one fade remaining. No wait on callback. Offline matches resident playback or reports a source or admission failure |
| Helper failure | Crash a process serving several workers twice across documents. Delay reaping, then delay disposal. Crash a Job just after a commit. Repeat with a preview and an export | Count one failure per process. Disable the variant after two. Never restart the Job or export. Only an eligible idempotent preview may retry once after confirmed disposal within remaining time. Resume preserves the prior committed unit |
| Inference | Bind an embedded model and a missing then installed pack. Vary digest, schema bounds, licence and estimate independently. Exercise graph and session routes and retained state across grants, owners, resume and device loss | Unresolved until actual verification. Reject each mismatch. Charge live state once across calls and release on invalidation. No cross-owner reuse, model bytes in the guest or live audio inference. Run profile fixtures and record explicit gaps for missing class fixtures under compute §9 |
| Blob ranges | A plan that binds two ranges of a 1 GiB blob; the same range on later calls; a blob rewritten between calls; a range past the end | Refill every pooled use per §8.7 even when a previous call altered the reservation. Check bytes and new identity on rewrite. Refuse an invalid range before delivery |
| Resource contention | [Pending pages and aged exports](research/performance-review.md#contention-and-deadlines), two deadlines on a shared result, loss of a worker and pressure with unresolved charges | A ready task progresses. Wake and cancel settle once. No expired output, renewed allowance or premature refund |
| Output lifetime | Follow a validated `keep` with allocator re-entry or a new authority. Insert a nonfinite lane outside every canary position. Test the same case in-place | Reject the stale chain and both invalid outputs. Preserve the original in-place input before execution |
| Decoder | Property tests: encode then decode is identity; every single-byte mutation and every truncation of a valid message is refused or decodes to a valid value; depth and length bombs | No panic, no allocation over the frame cap |
| Stopping | Exercise compute with and without data traffic, bounded bulk work, host wait, helper termination and web worklet metering. Cancel repeatedly across different package digests. | Terminal failure is delivered once. No post-stop publication. Reconcile all charges. Prove recovery after release or safe refusal while disposal remains uncertain. Verify progress in a separately reserved lane. |
| Preparation and cleanup | Cancel separately during initialization, reservation, execution and release. Race a queued commit with cancellation. | No stale commit, unguarded call, duplicated terminal result or reusable trapped instance. Confirm earlier committed units survive. |
| Thread rule | A compute pool checked out from a thread the engine did not create | A compile-fail test (`trybuild`) shows it does not compile: `Pool::checkout` needs a `Worker` (section 5.4) |
| Live audio timing | Independently advance elapsed and CPU clocks through a split device block, repeated preemption, a CPU spin, a missed helper slot, a stale completion and three traps. Test just below, exactly at and above `audio.stop` (the longer of two device periods and 20 ms of thread CPU time), then render offline | Keep every valid late output for an open destination. Report peak, p99 and overload. A missed slot substitutes once without bypass. Only the CPU stop or trap bypasses. The third trap reports `AudioOff`. Verify latency-aligned input, unchanged events and instrument silence. Count zero allocations, locks and system calls on the callback |
| Event ABI | Encode and decode each SDK variant, same-offset retriggers, simultaneous notes on one key, multi-block ramps, MIDI and NoteEnd. Mutate padding, order, offsets, counts and parameter indices | Check independent 32-byte fixtures and stable ordering. Accept `audio.events` (4,096 events per direction per placement per graph block) across split spans. Reject one more. Invalid output never reaches the next node |
| Audio agreement | Run a decaying feedback tail on guarded offline, pinned Wasmtime fuel replay, the helper and each qualified browser. Run live only on a separately qualified target. Check denormal handling and restore caller mode after traps | Compare finite samples bit for bit on the same engine with identical supply, including eligible late completion. Compare across engines under `audio.agreement` and verify software flushing where required |
| Cancellation | Cancel while queued, running, parked on the app, parked on the user; cancel twice; cancel after completion | Exactly one completion per call; no reply delivered after `Cancelled`; no leaked park |
| Deadlock | Model test of section 9.5 with `loom` on mailbox, park and pump; the lock-depth assertion build; an app thread that never pumps | No schedule blocks forever; every park ends by its deadline |
| Pool poisoning | A plugin that keeps a static counter; a plugin that corrupts its heap then traps; failure then immediate reuse attempt | The invariance check flags the first; a failed instance is never checked out again |
| Determinism | Compare 64–512 tiles, 1–16 workers, fresh and aged instances and shuffled order under one authority. Exercise fresh-per-tile only in the qualified clean-memory pooling configuration. Separately poison reused state and vary NaN payloads | Finite outputs bit-equal; nonfinite output refused independently of payload; no cross-call dependence |
| Cross-runtime parity | Run the determinism corpus on ordinary guarded Wasmtime, the pinned Wasmtime fuel replay profile, each qualified browser worker, and the native helper reference. Use the separate audio suite. Test the fuel-exhaustion boundary with copy-on-write fixed | Finite outputs bit-equal on Wasm paths. Compare discrete results exactly, use kind tolerance for native outputs, and assert nonfinite refusal without comparing NaN payloads |

Use [compute §14](compute.md#comparison-protocol) for reference qualification and paired regressions.
The [probe audit](research/performance-review.md) distinguishes earlier observations from
production work. Apply startup thresholds to the pinned fixture only. Keep all semantic,
allocation and retirement checks even where a tuning goal is missed.
Apply latency gates on their specified reference workloads only.

| # | Benchmark | Check or tuning goal | Earlier component evidence |
|---:|---|---|---|
| 1 | Production SIMD kernels against native Rust | `bench.simd` optimization target, with identical interruption and verification policy to release | Earlier unguarded results in P§2 qualify no release |
| 2 | Matched in-cache SIMD and biquad kernels | `bench.guarded` | P§2 uses baseline x86-64 and different guards |
| 3 | Host to guest call, empty | `bench.start` | 30 ns (P§2.3) |
| 4 | Empty guest import in an eligible host-calling phase | Goal ≤50 ns | 4.8 ns with epochs, 3.7 ns unguarded (P§2.3). No gate or pump work measured |
| 5 | Authenticated load from a private snapshot | `bench.start` | Pending, P§2.5 timed a mapped file |
| 6 | New instance ready under §6.1 | `bench.start` | Full preparation pending |
| 7 | Copy counts for each route in §8.7 | `bench.copies` | P§2.5 timed CPU copies only |
| 8 | Stop suite under the actual app crash reporter | Stop repeated generation changes, with and without data accesses. Charge all resources through unwind, then show idle worker and memory counts recover. | Pending on every OS |
| 9 | Guarded stop and live CPU-time stop | `bench.stop` outside audio. Measure live detection and trap overshoot separately, with no false stop on preemption | Pending |
| 10 | Cancel of a 4K render on 8 workers | `bench.stop` | Not measured |
| 11 | Full validation on a 256 × 256 `rgba32f` tile | Diagnostic goal 100 µs, originally 5% of 2 ms | [Earlier finite checks](research/performance-review.md#which-measurements-survive) exceeded it. Production path pending |
| 12 | Host allocations per fixed-size warm compute call after preparation | 0 | 0 in 100,000 warm 64-frame biquad calls (P§2.3) |
| 13 | Idle session request answered by kit or app | Goals of 5 µs locally and one display frame plus 1 ms via pump. Test contention separately under §9.4 | Not measured |
| 14 | Background compile of a 1 MiB module | `bench.start`, plus single-thread control | 675 ms for 539 KB on one thread (P§2.5) |
| 15 | Stitched 4K glow versus identical untiled result | Require agreement and report the ratio by path | P§8.2 reused one tile. No matched frame evidence |
| 16 | Replay parity of the determinism corpus | Replay under pinned Wasmtime with fuel and the fixed recorded copy-on-write setting. Compare finite output bits against each qualified Wasm runtime, audio within `audio.agreement`. Refuse mismatched replay profiles and compare fuel-exhaustion boundaries. Never require a particular NaN payload | Component probes measured; production corpus pending |
| 17 | Guarded empty audio call with timing and late check | Diagnostic goal 150 ns. Measure [P1](needs/audio-proof.md#5-the-proof-set) separately with events and a chain | Not measured |
| 18 | Stage `stream.fill` of admitted sample data before one block | Diagnostic goal ≤5% of a 128-frame block at 48 kHz | Not measured |

## Open

| # | Question |
|---:|---|
| 1 | **Stop qualification.** Verify app crash reporter interaction and cancellation through host waits on every supported platform. Reject a failing backend (D115). |
| 2 | **Cost of the finite scan.** Measure full validation separately and fused into an existing copy. A missed target never authorizes sampling instead |
| 3 | **Which deployed pages pass §12.3?** Record worker, storage, clock and synchronous transport trials per build and page policy. No browser brand selects a route |
| 4 | **Web audio qualification.** Demonstrate clock availability, metered stop accuracy, callback cost and residency per browser before offering live audio |
| 5 | **Wasm stack on the audio thread.** `module.stack` (256 KiB) of guest stack runs on a thread the app created: each app's audio thread stack size must be checked |
| 6 | **Signal handlers.** Wasmtime's trap handling beside each app's crash reporter is untested on macOS and Windows |
| 9 | **Playback costs.** Measure sample staging (benchmark 18), CPU-clock baselines, monitor accuracy and interruption latency under preemption on each platform. Preserve the single writer and full validation requirements |

## Spine change requests

None open. The eight requests of revision 1 were decided (D1, D9, D37, D40, D47, D48) and the spine carries each
outcome as amended by D115–117. Section 6.2 defines execution authority.
