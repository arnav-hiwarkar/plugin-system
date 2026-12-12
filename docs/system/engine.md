# The engine: wire, package, modules, instances, calls

12 December 2026 · API 4 specification · Layers L0 to L2 of the [spine](00-spine.md). Nothing in this chapter is
built yet.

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
| **Instance** | `Instance` | One live copy of a module with its own linear memory, in one authority context | Session: the app session. Compute: until idle, failed or retired |
| **Call** | `CallSpec` + request + buffers | One entry into guest code: entry, phase, control message, buffers, budget | Microseconds to seconds |
| **Budget** | `Budget` | The five ceilings of one call: memory, work time, elapsed time, output size, host-call count | One call |

```text
 kind driver (L3)                 engine (L2)                          runtime (L1)          guest
 ────────────────                 ───────────                          ────────────          ─────
 CallSpec, request, buffers ────► admit: budget, memory, failure memo
                                  pick instance: session actor, pool or stream
                                  lend buffers, write the call descriptor ─► craft_call ────► decode, work
                                                                                               │ craft.host_call
                                  check frame, sequence, phase ◄───────────────────────────────┘ (session only)
 gate ◄──── HostCalls::serve ◄─── park the session thread
 reply ─────────────────────────► write reply into guest memory, resume ─────────────────────► continue
                                  validate reply and output buffers ◄── status ◄────────────── encode reply
 Reply, Receipt ◄──────────────── return the instance or drop it
```

The engine does not know:

- **Kinds.** It sees an entry index and a phase number. The kind driver in `craft-plugin-host` picks a session,
  pool or stream (which fixes the context and configuration) and supplies a `CallSpec` with rights and budget.
- **Apps and documents.** It never sees an app id, a node, a layer or a file. An authority context (defined in
  section 6.2) reaches it as an opaque number the host assigns.
- **Permissions.** Host calls leave the engine through one trait, `HostCalls`. The gate behind it decides.
- **UI.** A view tree is a control message like any other.
- **What bytes mean.** It checks a buffer against its declared layout (size, stride, finite values). It never
  interprets a pixel.

What it guarantees: a call ends inside its budget or is stopped; a failed call publishes nothing; an instance never
serves two authority contexts; the app's UI thread never waits on guest code; the same request bytes mean the same
thing on all three runtimes.

## 2. L0: `craft-plugin-wire`

### 2.1 One registry

`craft-plugin-wire` is the single definition of everything that crosses the boundary. It is split out of
`K/crates/plugin-sdk/src/wire.rs`, `manifest.rs`, `doc_core.rs`, `kernels.rs` and `saved.rs`
([migration.md](migration.md) section 2). It holds:

| Table | Element | Keyed by | Stability |
|---|---|---|---|
| `TYPES` | Every message, record, union and enum, each with `#[derive(Wire)]` | Rust path | Layout frozen when its owner (kind, operation) is stable |
| `KINDS` | `KindDef` ([kinds.md](kinds.md) section 1.3): name, version, shape, context, phases, ports, extensions, instances | `family.role@major` | Frozen per major |
| `EXTENSIONS` | `ExtDef` ([kinds.md](kinds.md) section 1.3): the named, versioned additions to kinds (`temporal@1`) | `name@major` | Frozen per major |
| `OPERATIONS` | `OpSpec`: name, version, request, reply, reply cap, span count, phases allowed, effect schema, status | `name@major` | Frozen per major |
| `LAYOUTS` | Buffer layouts and their format codes | `u16` code | Append only. A code is never reused |
| `ERRORS` | `ErrorSpec`: code, name, retry class | `u16` code | Append only |
| `LIMITS` | Framing caps (section 10.1) | name | Change only with the API number |

```rust
pub struct PhaseSpec {
    pub id: u16, pub name: &'static str, pub context: Context, pub config: EngineConfig, pub host_calls: bool,
    pub request: &'static TypeSchema, pub reply: &'static TypeSchema, pub reply_max: u32,
    pub buffers: &'static [BufferRole],
}
pub enum EngineConfig { Fast, Guarded }
pub enum Status { Proposed, Stable, Deprecated { since: Version } }
```

`Context` is the enum of [kinds.md](kinds.md) section 1.3 (`Compute`, `Session`, `JobLane`, `None`); the engine runs
`JobLane` phases as session-context calls on a job lane (section 11.3). `EffectSchema` is owned by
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
| Offers | The `Offer` type. An adapter builds its offer from the kinds and operations it registers; `craft-ext offers` writes `offers/<app>.json` | `check --against`, binding |
| C headers | `emit::c_header`: `craft_abi.h` (call descriptor, spans, layouts, error and format codes) and `craft_wire.h` with `craft_wire.c` (codec) | Other languages ([tooling.md](tooling.md) section 12) |
| Reference docs | `emit::reference`: one page per kind, operation, layout and error | `craft-ext doc` |
| Native shims | The same call descriptor and message types with pointer-width fields ([native.md](native.md) section 3) | `craft-plugin-helper` |

A lock file, `registry.lock`, lists every stable type layout, kind, extension, phase, operation, layout code and error
code with its number. The test `registry_is_frozen` regenerates it and compares. Changing a stable row fails CI.
Appending passes. This is the wire snapshot test that the old goals listed and API 3 never had.

### 2.3 Versions

| Thing | Version | Changes when | Compatibility rule |
|---|---|---|---|
| ABI | `api = 4`, returned by `craft_abi()` | Exports, the import, the call descriptor's meaning or the encoding rules change | A host lists the APIs it loads in its offer. API 4 hosts load exactly 4. No API 3 symbol is ever probed |
| Call descriptor layout | `revision = 1`, a field of `CraftCall` and of `code.wasm` in the manifest | A field is added to `CraftCall` or `CraftSpan` | The host must support the manifest's `(api, revision)` pair exactly |
| Registry | `wire = "4.minor"` | Any append | A newer registry reads everything an older one wrote. `wire_min` in the manifest names the oldest registry that knows every required item |
| Kind | `raster.effect@1` | A required change to its phases, messages or semantics | New major. An app may host several majors side by side. An addition is an **extension** (`temporal@1`), which slots offer and entries require or use (D4, D31; [kinds.md](kinds.md) section 1.4) |
| Extension | `temporal@1` | Its inputs, outputs, phases or operations change incompatibly | New major, as for a kind |
| Operation | `doc.selection@1` | Its request, reply or effects change incompatibly | New major. Old majors stay until deprecated and removed with an API bump |
| Layout | Format code | Never. A new layout is a new code | — |

A message type has no version of its own. It is frozen with the kind or operation that owns it. Two flavours exist
so that frozen does not mean rigid (section 7.5): a **fixed** record can never change; an **open** record or union
may grow at the end, and an older reader skips what it does not know.

### 2.4 Binding: capability negotiation

Binding is a pure function in the wire crate, so the host and `craft-ext check --against` give the same answer. Its
steps and their names follow [kinds.md](kinds.md) section 1.5; this chapter adds the checks only the engine can
make (API, layouts, code variants, the web's blocking worker).

```rust
pub fn bind(entry: &EntryDescriptor, package: &PackageFacts, offer: &Offer) -> Result<Binding, NotHosted>;

pub struct Binding { pub bound: Vec<Bound>, pub variant: Variant, pub operations: Vec<BoundOp>, pub generation: u32 }
pub struct Bound { pub slot: SlotId, pub unavailable_optional: Vec<ExtId> }
pub struct BoundOp { pub op: OpRef, pub available: bool }

pub enum NotHosted {
    Api { loads: Vec<u32> }, AppRange, KindNotOffered, KindVersion { hosts: Vec<Version> }, ExtensionMissing(ExtId),
    OperationMissing(OpRef), PermissionUnavailable(Family), ComputePath(PathKind), Limit(&'static str),
    MissingLayout(u16), NoVariant(Vec<VariantRefusal>), HostCallsUnavailable,
}
```

Rules:

1. The package's `api` must be in `offer.apis`. Else `Api`. The manifest's `apps` range must include the app. Else
   `AppRange`.
2. The steps of [kinds.md](kinds.md) section 1.5, in its order: kind and major (`KindNotOffered`, `KindVersion`);
   every `requires` extension offered (`ExtensionMissing`); every required operation offered at its major
   (`OperationMissing`); every required permission family available (`PermissionUnavailable`); every compute path
   available (`ComputePath`); declared minimum limits within the slot's (`Limit`). An optional operation that is
   missing binds with `available = false`. A `uses` extension that a slot does not offer is listed in that slot's
   `unavailable_optional`.
3. Every layout the entry's phases use must be offered. Else `MissingLayout`.
4. At least one code variant must be runnable: the Wasm profile is `craft-wasm-1` and its `memory_max` fits, or a
   native triple matches and is qualified ([native.md](native.md) section 2). Wasm wins when both are. Else
   `NoVariant`.
5. On the web, an entry whose phases make host calls needs a worker that can block (section 12.3). Where the page
   has none, the web runtime's offer says so and the entry binds as `HostCallsUnavailable`, with the reason shown.
6. Slots: the entry takes every offered slot of its kind unless its `slots` list narrows it.

`Binding::operations` is the entry's **operation table**. Its order is the order in the manifest: required
operations first, then optional ones. A host call names an operation by its index in this table (section 7.4), so
no string is hashed at run time and a guest cannot name an operation its manifest did not declare. An unavailable
optional operation returns `Unavailable` when called. There is no run-time negotiation message: binding reads only
the manifest and the offer, so it runs at install, at app start and in `craft-ext`, never in guest code.

### 2.5 `no_std` rules

- `#![no_std]`, no dependencies with default features. Feature `alloc` adds owned decoding (`Vec`, `String`).
  Feature `json` adds `serde` and the debug mirror. Feature `emit` adds `std` and the generators.
- The default decoder borrows: `&str`, `ListView<'a, T>`, `&[u8]` over the message bytes. It allocates nothing, so
  the audio path can use it.
- Decoding never panics. Every length, offset and sum uses checked arithmetic and returns `WireError`.
- `#![forbid(unsafe_code)]`, except one module, `cast`, that turns an aligned byte slice into a reference to a fixed
  record. Each fixed record has a layout test on every target and a generated C `static_assert`.
- No floating-point formatting, no hashing with a random seed, no clocks, no globals.

## 3. The package

### 3.1 Archive layout

```text
paper.craftplugin                 a ZIP
  plugin.json                     the manifest, written by craft-ext pack
  wasm/paper.wasm                 at most one Wasm module in format 1
  native/<triple>/<library>       optional native variants (native.md)
  shaders/*.wgsl                  plugin shaders
  assets/**                       data the entries read as package resources
  presets/<entry>/*.toml          parameter presets
  locales/<tag>.toml              messages
```

One Wasm module per package in format 1. Reason: a session is one actor per plugin, so one module keeps "the
plugin's own state" one thing. A second module is a second package.

The archive is deterministic and deliberately narrow. The verifier accepts only what `craft-ext pack` writes:

| Rule | Limit or check |
|---|---|
| Archive size | ≤ 512 MiB (`MAX_ARCHIVE_BYTES`, kept from `K/crates/ext-store/src/package.rs`) |
| Members | ≤ 4,096; unpacked total ≤ 512 MiB; one member ≤ 256 MiB. Counted while streaming, never trusted from headers |
| Manifest | `plugin.json` at the root, ≤ 1 MiB |
| Wasm module | ≤ 64 MiB |
| Shaders | ≤ 256 files, each ≤ 1 MiB |
| Methods | Stored (0) and Deflate (8) only. No encryption, no ZIP64, no multi-disk, no data descriptors, no archive comment, no extra fields |
| Structure | First byte is a local header. End-of-central-directory is the last 22 bytes. Local and central headers agree on name, method, sizes and CRC. Member data ranges do not overlap and leave no gaps |
| Order | Members sorted by path bytes. Timestamp 1980-01-01 00:00:00. Fixed attributes |
| Paths | ASCII. Segments match `[A-Za-z0-9][A-Za-z0-9._-]{0,63}`, no trailing dot, none of the Windows device names. Depth ≤ 8. Path ≤ 240 bytes. `/` separators only. No `.` or `..` |
| Collisions | No duplicate path. No two paths equal after ASCII case folding. No path that is both a file and a folder |
| File types | Regular files only. Directory records, links and special files are refused (the old unpacker allowed directories) |
| Index | Every member except `plugin.json` appears in `members[]` with its size and SHA-256, and every `members[]` row has a member |

### 3.2 `plugin.json`

`craft-ext pack` writes it from the package descriptor and `Craft.toml` ([tooling.md](tooling.md) section 2). The
package descriptor is what the module's `craft_descriptor` export returned when `craft-ext build` called it on the
author's machine (section 7.1), or, for a module without that export, the `[[entry]]` rows of `Craft.toml` (D1, D40).
Nobody edits the manifest. A host reads only this file to learn what a package contains. Parsing is strict: UTF-8,
no duplicate keys, depth ≤ 32, no unknown key outside `x-` keys, integers in range, no non-finite numbers.

| Field | Type | Meaning |
|---|---|---|
| `format` | 1 | Package grammar |
| `api` | 4 | The ABI the code speaks. Equal to `craft_abi()` |
| `wire_min` | `"4.0"` | Oldest registry that defines every required kind, operation and layout. This is the minimum API |
| `sdk` | string | SDK version that built it. Informational |
| `id`, `version` | reverse-DNS id, semver | Author's claim. Identity is the digest |
| `name`, `description`, `authors`, `license`, `homepage`, `source`, `help`, `icon`, `categories` | text | Shown in the Plugins window |
| `apps` | map of app id to semver range, optional | Kept from API 3. Narrows where entries may bind |
| `locales` | `{ default, available[] }` | From `locales/` |
| `code.wasm` | `{ path, profile, revision, memory_max }` or absent | `profile` is `craft-wasm-1`. `revision` is the call descriptor revision. `memory_max` is the module's declared maximum in bytes |
| `code.native[]` | variant records | Triple, ABI, CPU features, minimum system, library, load closure ([native.md](native.md) section 2) |
| `entries[]` | see below | One per contribution |
| `members[]` | `{ path, size, sha256 }` | The content index, minus the manifest itself |

Each entry:

| Field | Meaning |
|---|---|
| `id` | Stable within the package. The full id is `<package id>/<id>` |
| `kind` | `family.role@major` |
| `version` | Integer entry version. A document placement pins it |
| `name`, `category`, `icon`, `help` | Display |
| `variants` | Which code variants hold the entry: `"wasm"`, native triples. Empty for Asset kinds |
| `requires[]`, `uses[]` | Extensions, `name@major.minor`: those the entry cannot run without, and those it uses when a slot offers them. Generated from the entry's `Ext` type ([kinds.md](kinds.md) section 1.4) |
| `operations.required[]`, `operations.optional[]` | Operations the entry may call, `name@major`. This is the operation table. An optional operation is one the entry can do without when the app does not offer it |
| `permissions.required[]`, `permissions.optional[]` | `{ family, scope, reason }` rows ([permissions.md](permissions.md) section 3). Reason ≤ 240 scalar values |
| `params[]` | `{ id, type, default, range, unit, animate, name, group, when }` with stable ids; `params_hash` is the layout hash of the packed block (section 8.2) |
| `state` | `{ version, max_bytes }` for a stateful entry |
| `slots[]` | Slots the entry wants, by slot class and preference. Absent means every slot of its kind |
| `shaders[]` | `{ id, path, stage, inputs, targets }` for shaders the entry's plans may name |
| `assets[]`, `presets[]`, `file` | Member paths the entry may read as package resources; presets under `presets/<entry>/`; for an Asset kind, the member that is the asset |
| `fallback` | What a document shows without the plugin |
| `proposed[]` | Proposed operations used. Non-empty means development only |

The verifier never runs code to check the manifest. It checks the manifest against itself and the registry: every
kind, extension, operation and layout it names is known at `wire_min` or later, each `params_hash` matches the hash
computed from `params` (section 8.2), every member path it names exists, and `proposed[]` is empty outside developer
mode. Whether the manifest matches the code is checked where the code is allowed to run: `craft-ext pack` re-runs the
descriptor export and compares ([tooling.md](tooling.md) section 3). A hand-edited manifest gains nothing at run
time, because the manifest is the contract the host enforces: the user consents to what it lists, the gate refuses
every operation, permission and entry it does not list, and a guest names operations only by index into the table
it declares (section 2.4).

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

`Engine::verify(file)` runs these steps. Any failure removes the staging folder and changes nothing else.

1. Open the file without following links. Refuse a non-regular file or one over the size limit.
2. Read the end record and the central directory with bounds checks. Apply every rule in section 3.1.
3. Read `plugin.json` first, parse it strictly and validate it against the schema.
4. Stream each member into `<store>/.tmp/<random>/`, created owner-only, with `create_new`. Hash while writing.
   Stop at the first byte over a limit.
5. Compare each size and hash with `members[]`. Compute the content digest.
6. Validate the code statically: the Wasm module (section 5.2), each shader's size and encoding, each native
   variant's metadata. No guest code runs, `craft_descriptor` included. No module is compiled.
7. Check the manifest against itself and the registry (section 3.2).
8. Mark every file read-only, sync, and return `Staged { digest, manifest, folder }`.

The store then renames the staging folder to `packages/<digest>/` in one step. If that folder exists, the staging
folder is dropped: the content is already there.

### 3.5 Install layout and the local store

The store is `K/crates/ext-store` evolved, and lives in `craft-plugin-host` as the spine says. The engine owns only
the package reader and the lease type. One store per OS user, shared by every Craft app.

```text
<store>/
  store.json            installed packages: digest, id, version, source slot, installed-at; schema 2
  store.lock            short exclusive lock for writes to store.json
  generation            counter, bumped on every change; apps watch it with file events
  packages/<digest>/    immutable, read-only: plugin.json, wasm/, native/, shaders/, assets/, presets/, locales/
  leases/<digest>/<pid>.<nonce>     one locked file per live Package handle
  cache/<compat>/       compiled code (section 5.3), owner-only
  state/<app>/<profile>/            grants and entry state (permissions.md)
  data/<installation>/<entry>/      settings and private cache (permissions.md section 6)
  .tmp/                 staging
```

Kept from `ext-store/src/registry.rs`: staging, atomic replace of `store.json`, digest folders, leases, the
generation counter. Dropped: origins, store updates, rollback, revocation lists, legacy layouts (K§10.4 item 8).
Changed: leases move out of the package folder so that folder is never written after install; the one-second poll
(`K/crates/plugin-host/src/lifecycle.rs:22`) becomes a file-event watch on `generation`.

| Topic | Rule |
|---|---|
| Reading an installed package | `Engine::open(digest)` reads `plugin.json`, checks it is the member the digest names, takes a lease and returns a `Package`. Other members are verified lazily: `Package::member(path)` hashes the file on its first read in this process, compares with `members[]`, and then serves the same open handle. Compiled code is not re-read: the cache entry is bound to the member's hash (section 5.3). Cost follows use, not size |
| Leases | A `Package` holds a `Lease`: an open, exclusively locked file under `leases/<digest>/`. Every `Module`, `Instance`, running job and export holds its `Package`, so a job keeps its exact bytes across updates and removal. A lease protects bytes only: turning an entry off or revoking a grant ends its calls whatever leases exist |
| Removal | The store marks the package removed in `store.json` and bumps the generation. Each running app retires the package's entries (section 4). The folder, its cache entries and its leases are deleted by the first process that can lock every lease file: a file it can lock belongs to a dead process. Documents keep their placements, which show as missing |
| Nothing runs at install | Install is verify, rename, one `store.json` write. No compile, no instance, no guest call, no network. On the web, a package with an audio processor entry also gets its metered module (section 12.3): a static rewrite of the bytes that runs no guest code |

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
                     ┌──────────────► Not hosted (why)
 Installed ──bind────┤
                     └──► Eligible ──turn on, grant──► Active ◄──retry, new grant── Suspended (why)
                              ▲                          │  │                            ▲
                              │                          │  └──failure, revoked grant────┘
                              └── forget decision ── Off ◄── turn off
```

| From → to | Trigger | Who decides | What the engine does |
|---|---|---|---|
| Installed → Not hosted | `bind` returns `NotHosted` at install, app start or offer change | Host lifecycle | Nothing. The reason is stored for the Plugins window |
| Installed → Eligible | `bind` returns a `Binding` | Host lifecycle | Nothing. No code is read |
| Eligible or Off → Active | User turns the entry on and approves what it requires. An entry with no permissions needs no sheet | Host lifecycle | `prepare`: compile the entry's variant for the configurations its phases use, in the background, or load them from the cache. No instance is created |
| Active, first call | A kind driver sends a call | Kind driver | Wait for the module if it is still compiling. Create the instance. Run the call |
| Active → Suspended | The engine reports a quarantine (section 10.6), a module that cannot load, or a lost helper; or the host withdraws a required grant | Engine reports, host records | `retire` the entry's authority context: close admission, cancel queued calls, stop running calls, drop instances |
| Suspended → Active | User presses Retry, grants again, or switches the entry to guarded mode | Host lifecycle | A new generation. Fresh instances |
| Active → Off | User turns the entry off | Host lifecycle | `retire`. The module is dropped when no other entry uses it. The cache entry stays |
| Active → Off, every entry of the package | The engine reports a parked worker: a fast call looped without touching memory (section 10.4) | Engine reports, host records | `retire` the package's authority contexts. The host records the event against the package digest; a second one moves the package to guarded for good (D37) |
| Off → Eligible | User clears the stored decision | Host lifecycle | Nothing |
| Any → gone | Package removed | Host store | `retire`, release the lease |

"Instantiate lazily" is a rule: no state change creates an instance. Opening a document creates none either.
`retire` returns a `Retiring` handle. The host shows "closing worker" until it completes (section 10.5 gives the
time bounds).

### 4.3 Update

An update is the install of a second digest with the same package id. Both stay installed while any placement pins
the older one.

| New digest asks for | With local-source or signer continuity ([permissions.md](permissions.md) section 10) | Result |
|---|---|---|
| The same | Yes | The grant is written for the new digest. The entry is Active on both digests. New uses take the new one. The session moves at its next idle boundary (section 4.4 mechanics) |
| Less | Yes | As above, with the intersection of the old grant and the new declaration |
| More | Any | The new digest's entry is Eligible and waits for review. The old digest stays Active. Nothing switches until the user approves |
| Anything | No | The new digest starts Eligible, as an unrelated package |

The engine keeps one `Module` per digest. Compute pools are per module, so old placements keep rendering on the
old code while new ones use the new code. Results are cached by digest, so neither pollutes the other.

### 4.4 Hot reload in developer mode

`craft-ext dev` stages a new digest through the same `verify` ([tooling.md](tooling.md) section 4). The engine part
of a swap:

1. `prepare` the new module in the background. The old one keeps serving.
2. **Compute.** `Pool::replace(new)` makes new checkouts use the new module. Calls in flight finish on the old one.
   Idle old instances are dropped.
3. **Session.** At a mailbox boundary the actor runs the kind's `save` phase on the old instance, hands the bytes
   to the host for the entry's pure `migrate`, creates the new instance and runs `restore`. The mailbox is kept.
   If `save`, `migrate` or `restore` fails, the old instance stays and the swap is reported as failed.
4. The old module is dropped when its last call ends.

Developer mode changes nothing else: the same gate, budgets, limits and consent.

## 5. Modules

### 5.1 Compilation

A `Module` is one package variant compiled for one runtime and one engine configuration. `Engine::prepare` returns
at once with a `Preparing` handle and does the work on two low-priority `craft-plugin-compile` threads (kept from
`K/crates/plugin-helper/src/wasm_cache.rs`, without its process-wide pool).

| Question | Answer |
|---|---|
| When | When an entry becomes Active, and at app start for Active entries. Never at install, never on a render or UI thread, never on a first frame |
| What | `Engine::precompile_module` on the Wasm member's bytes, once per configuration the package's entries need. A package with only session entries is compiled for guarded only |
| Cost | Measured: 675 ms for a 539 KB module on one thread (P§2.5). Target: 1 s per MB on four cores |
| While compiling | A session call waits in the mailbox. A compute checkout returns `NotReady` and the kind driver shows its pending state. Nothing blocks |
| After a Wasmtime upgrade | Every cache key changes. Active modules recompile in the background, most recently used first, and the Plugins window shows "Preparing plugins (3 of 12)" |

### 5.2 Static validation

Run at `verify` and again before every compile, with `wasmparser` configured for exactly the profile
`craft-wasm-1` (D3, D41; [tooling.md](tooling.md) section 3), followed by one walk of the module's types that
`wasmparser`'s feature flags cannot express (the reference-type rule below). A module that fails is refused whole.

| Check | Rule |
|---|---|
| Binary | A core module, version 1. A component is refused. Size ≤ 64 MiB |
| Features allowed | Exactly the profile `craft-wasm-1`: the MVP, fixed-width SIMD (`simd128`), bulk memory, sign extension, saturating float-to-int, multi-value, mutable globals, and reference types for function tables only |
| Reference types | Allowed: `funcref` tables, more than one table, `call_indirect` on any table, `ref.func`, `ref.null func`, `ref.is_null` and the `table.*` instructions on `funcref` tables. Refused: `externref` anywhere (a function type, local, global, table, element segment or instruction). The one import and every export use numbers only, so no host reference crosses the boundary |
| Features refused | The profile's exclusions: relaxed SIMD, threads and atomics, shared memory, memory64, exceptions, GC. Also refused because the profile does not list them: multi-memory, tail calls, typed function references, custom page sizes, wide arithmetic, extended constants, and every later proposal |
| Imports | None, or exactly one: module `craft`, name `host_call`, type `(i32) -> i32`. No imported memory, table or global |
| Start | No start section |
| Memory | Exactly one, defined, not shared, 32-bit, exported as `memory`, with a declared maximum ≤ 3 GiB (`MEMORY_LIMIT`, kept from `K/crates/plugin-host/src/runtime/wasm.rs:24`) and an initial size ≤ 64 MiB |
| Tables | ≤ 4, each with a maximum ≤ 65,536 elements (kept, `wasm.rs:27-28`) |
| Required exports | `craft_abi: () -> i32`, `craft_alloc: (i32) -> i32`, `craft_free: (i32, i32) -> ()`, `craft_call: (i32) -> i32` |
| Build-time export | `craft_descriptor: () -> i32`, optional. Checked for its type when present. Never called by a host (section 7.1) |
| Optional export | `_initialize: () -> ()`, called once after instantiation, for C and C++ static constructors |
| Other exports | Ignored. The host never calls them |
| Counts | ≤ 100,000 functions; ≤ 1,024 data segments; active data inside the initial memory |
| Custom sections | `name`, `producers`, `target_features` allowed; others ≤ 4 MiB in total and ignored. No custom section carries meaning: there is no descriptor section |

### 5.3 The on-disk code cache

```text
<store>/cache/<compat>/<module-sha256>.<fast|guarded>.cwasm
<store>/cache/<compat>/<module-sha256>.<fast|guarded>.cwasm.mac
<store>/cache/key                       32 random bytes, owner-only
```

| Part | Rule |
|---|---|
| `<compat>` | 16 hex digits of a SHA-256 over `Engine::precompile_compatibility_hash()` and the kit's cache schema number. The hash covers the Wasmtime version, target, CPU features and settings (P§1.4), so an artifact built for another machine or configuration is never offered |
| `<module-sha256>` | The member hash from `members[]`: the artifact is tied to the bytes the user approved |
| `.mac` | HMAC-SHA-256 over the file name and the artifact with the per-install key: the scheme of `wasm_cache.rs:33-57`, kept. A package never ships compiled code, and only the host writes the cache |
| Load | Open the artifact, verify the MAC over the open handle, then `Module::deserialize_open_file` on the same handle. Measured 0.14 ms for the mapped load (P§2.5); the MAC adds one pass over about 1.6 MB. Deserialising is `unsafe` because an artifact is native code; the MAC is what makes it sound |
| Miss or mismatch | Delete the entry, compile from the verified member, write artifact then MAC through temporary names and renames |
| Eviction | Entries of removed packages go with the package. `<compat>` folders other than the current one are deleted at start. Size cap 2 GiB, least recently used first |

The describe cache of API 3 (`wasm_cache.rs:59-72`) goes: a host reads what a package contains from `plugin.json`
only (D1).

### 5.4 Two Wasmtime configurations

One module format, two `wasmtime::Engine` values (P§1.1). Wasmtime is built with `default-features = false,
features = ["runtime", "cranelift", "std", "parallel-compilation"]`, as the old kit did
(`K/crates/plugin-host/Cargo.toml:42`), so the component model, GC, threads, async, Winch, the pooling allocator
and the built-in cache are not in the binary.

```rust
pub fn wasmtime_config(config: EngineConfig) -> wasmtime::Config {
    let guarded = matches!(config, EngineConfig::Guarded);
    let mut c = wasmtime::Config::new();
    c.strategy(Strategy::Cranelift).cranelift_opt_level(OptLevel::Speed);
    c.cranelift_nan_canonicalization(false).compiler_inlining(Inlining::No).parallel_compilation(true);
    c.consume_fuel(false).epoch_interruption(guarded);
    c.wasm_simd(true).wasm_bulk_memory(true).wasm_multi_value(true).wasm_reference_types(true);
    c.wasm_relaxed_simd(false).wasm_threads(false).wasm_function_references(false).wasm_tail_call(false);
    c.wasm_memory64(false).wasm_multi_memory(false);
    c.wasm_gc(false).wasm_custom_page_sizes(false).wasm_wide_arithmetic(false).concurrency_support(false);
    c.memory_reservation(4 << 30).memory_may_move(false).memory_init_cow(true).signals_based_traps(true);
    c.max_wasm_stack(256 << 10).wasm_backtrace(guarded).generate_address_map(guarded).debug_info(false);
    c.allocation_strategy(InstanceAllocationStrategy::OnDemand);
    c
}
```

Each setting and its evidence is in P§1.3, except the explicit feature switches, which follow `craft-wasm-1` and
are not measured. `wasm_reference_types(true)` also admits `externref`; the type walk of section 5.2 refuses it
before compile. Three points matter here:

- `memory_reservation(4 << 30)` with `memory_may_move(false)` fixes the base address of a linear memory for life.
  Host borrows stay valid across `memory.grow`, and a fast call can be stopped by protecting a known range.
- On-demand allocation with one `InstancePre` per module and configuration: 7.3 µs to a first call (P§2.5).
- Backtraces and the address map are on for guarded only (P§1.2 had both off; the artifact size effect is not
  measured). Guarded code is control code, where a trap report with function offsets is worth the size. A trap in
  a fast call can be replayed on guarded for the backtrace.

**Which call runs on which.** The registry's `PhaseSpec.config` decides and the kind driver picks the module compiled
for it; the engine does not look at the kind. **Fast** (D37, D48): the `run` phase of pixel, geometry and value
Processors in preview and export, and offline audio, and only when the call runs on a kit-owned compute worker (section
11.1). **Guarded:** everything else: every call on a thread the kit does not own, every session call, jobs, Processor
`plan` and `prepare`, real-time audio blocks (a stuck device callback cannot be abandoned, P§7), every call under
`craft-ext test`, every call of an entry the user switched to guarded mode, every call of a package moved to guarded for
good (section 10.4), and every call on a platform where the fast stop has not passed its qualification test (benchmark
8). The types enforce the thread rule: an instance comes out of a pool only through `Pool::checkout(&mut Worker)`, and a
`Worker` exists only on a thread the engine created (section 11.2). An app thread never holds one, so it cannot run
guest code on fast.

## 6. Instances

### 6.1 Creation and memory

Creating an instance is `InstancePre::instantiate` into a new `Store`, a check that `craft_abi()` equals the
manifest's `api`, `_initialize` if exported, and one `craft_alloc` for the control block. Measured 7.8 µs for a
small module (P§2.5); a real module adds its own initialisers. Target: 50 µs to a first result.

```text
linear memory: one, 32-bit, not shared, base address fixed, at most budget.memory bytes
  data segments, shadow stack, guest heap
  inside the heap, reserved by the host through craft_alloc and kept for the instance's life:
    control block    1,088 bytes: descriptor (56) + span table (64 × 16)
    request area     grows to the largest request seen, at most 256 KiB
    reply area       the largest reply_max of the phases called, at most 256 KiB
    lent buffers     one reservation per buffer role and size, reused across calls
  inside the heap, owned by the guest:
    its state; one 256 KiB host-reply scratch (session context only)
```

`craft_alloc` returns 16-byte aligned blocks. The host asks for 48 bytes more than it needs and rounds the address
up, so every host-reserved area starts on a 64-byte boundary. All host reservations happen between calls. A
real-time stream makes all of them in `Stream::arm` and none after.

**Memory accounting.** Each store has a `ResourceLimiter` with the per-instance cap, and a share of one
`MemoryTotal` account per `Engine` (both kept from `wasm.rs:35-115`). The unit is linear-memory bytes: lent buffers
live in linear memory, so one number covers the guest's heap and every buffer it was lent. `memory.grow` past the
cap, or past the engine total, returns −1 to the guest. Dropping the store returns its share.

### 6.2 Authority contexts

**Definition (D47).** An **authority context** is one package, in one app session, under one user profile. A
package's session entries in that context share one session instance and its state. The gate checks every call
against the entry that made it: the grants it consults are that entry's, never the package's or another entry's.
The spine states it in section 4; this is the one definition in the chapters, and
[permissions.md](permissions.md) cites it.

In the engine an `Authority` is an opaque 64-bit id the host assigns, one per authority context. The engine
enforces three rules and attaches no other meaning:

1. An instance is created for one authority and serves only that authority for its whole life.
2. Pools, streams and session instances are keyed by `(module, authority)`. Nothing is shared across keys except
   the immutable compiled code.
3. `Engine::retire(authority)` ends every call and drops every instance of that authority.

Per-entry checking needs no second instance. Every call carries its entry index, and `ActiveCall` (section 9.2)
hands the gate the entry of the running call, so a host call from a panel is checked against the panel's grants
even though the panel and a command share memory.

### 6.3 The session instance

One **session actor** per authority context: one per plugin per app session per profile. It is the evolution of
the three lane threads per plugin in `K/crates/plugin-host/src/forward.rs:208-222` into one.

| Aspect | Rule |
|---|---|
| Thread | One kit thread, `craft-plugin-<n>`, created on the first session call, 1 MiB stack. It exits after 60 s with an empty mailbox; the instance stays and the next message starts a thread again |
| Instance | One guarded instance, shared by every session entry of the package in this authority context, created on first use |
| Mailbox | Bounded: 256 messages or 4 MiB of request bytes, whichever comes first |
| Order | One message at a time, in send order. A reply is posted before the next message starts |
| Classes | *Ordered* (commands, clicks, text input, lifecycle) is never dropped or reordered. *Latest* (pointer moves, selection or time changes, redraw requests) carries a key; a queued message with the same key is replaced in place, so a Latest stream holds one slot however fast it is sent |
| Back-pressure | `Session::send` never blocks. With the mailbox full, an Ordered message returns `Busy`. When the oldest queued message is over 5 s old, the host marks the plugin's mounts "not responding" and offers Stop, which retires the actor's instances |
| Replies | Each completion carries the caller's token. The host drops a completion whose plugin generation, document or mount is gone (`forward.rs:157-204`, `Bound`, kept) |
| Life | Until the app session ends, the entry set is retired, a call fails hard (trap, hard stop, protocol fault) or a hot reload swaps it |

Jobs do not run on the actor. A job gets its own guarded instance in the same authority, on a job lane (section
11.3), so a long job never delays a click.

### 6.4 Compute instances

Compute instances come in two forms (D9), matching the `Instances` classes of [kinds.md](kinds.md) section 1.3:
pixel, geometry and value Processors use **pooled** instances (`Instances::Pooled`, a `Pool`); an audio Processor
uses one **pinned** instance per placement (`Instances::PinnedAudio`, a `Stream`).

A **pool** per `(module, configuration, authority)` holds interchangeable instances.

| Rule | Detail |
|---|---|
| Checkout | `Pool::checkout` pops an idle instance or creates one. It never waits for another thread's instance. It prefers the instance this thread used last, so buffer reservations stay warm |
| No reset between calls | A Processor `run` is a pure function of its request and buffers by contract. Reuse without reset keeps a tile call at 30 ns of overhead (measured, P§2.3) instead of 8 µs plus first-touch page faults. The contract is enforced by tests: tile, thread and instance-order invariance (section 17), and in developer mode one call in 64 is re-run on a fresh instance and compared |
| After any failure | Trap, stop, protocol fault or bad output: the instance is dropped, never returned |
| Idle | Dropped after 30 s, and least recently used first under memory pressure (section 11.4) |

For a pooled Processor, state that must outlive one call is owned by the host and reaches the guest as a buffer:

| State | Declared as | Who keeps it | How the guest sees it |
|---|---|---|---|
| **Cached** (a LUT, a kernel table, a decoded model) | The kind's `prepare` phase returns it as a bytes output | The host's content cache, keyed by digest, entry and the hash of the prepare request | A read-only input buffer on every `run`. The engine remembers which blob identity is in each instance's reservation and skips the copy when it is already there |
| **Stream state** (simulation, feedback) | `state.max_bytes` in the manifest; state class Stream ([kinds.md](kinds.md) section 1.6) | The host, per placement: a state buffer it checkpoints every N frames and restores on seek | An in-place buffer on the call that advances it, lent to whichever pooled instance runs that call |

A `Stream` is the pinned form: a pool of one that is never shared, one per audio placement. Its rules differ from a
pool's because the audio thread cannot wait, allocate or call out:

| Rule | Detail |
|---|---|
| Signal state | Lives in the instance's own memory: filter histories, delay lines, voices. The host never copies it on the audio thread and never resets it between blocks |
| Saved state | None in the instance. What must survive a save is placement data, declared and host-owned, written by the package's session entries and read by the stream as an input at block boundaries ([kinds.md](kinds.md) sections 1.6 and 2.5). The instance is never checkpointed and never serialises itself on the audio thread |
| Arming | `Stream::arm` grows memory to the declared need, makes every reservation, touches every page and runs one warm-up call, off the audio thread. After that `memory.grow` is refused until `disarm` (P§7) |
| Budget | A block deadline with an overrun count and the slot's suspend policy (section 10.2) |
| Configuration | Guarded on the app's real-time audio thread. Offline audio runs the same stream on a kit-owned worker and may use fast |

### 6.5 Retirement

`Retiring` is the engine's one teardown path. For each instance of the authority: close admission, cancel queued
calls (completed as `Retired`), signal cancel to running calls, stop a call that does not end in time (section
10.5), drop the store, return the memory share, release the package lease when the last user is gone. Retirement
never calls into the guest. There is no shutdown callback to hang in.

## 7. The ABI

The spine fixes four run-time exports, one build-time export and one import. API 4 keeps API 3's alloc, free and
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
Rust SDK emits all five exports from `craft_plugin::export!(plugin)`, where `plugin` returns the `Plugin` builder
(D2; [tooling.md](tooling.md) section 2).

**The descriptor export (D1, D40).** Only `craft-ext` calls `craft_descriptor`, on the author's machine:

| Rule | Detail |
|---|---|
| Who | `craft-ext build` once per build; `craft-ext pack` twice, each in a fresh instance, and fails with C0430 unless both results equal the descriptor `build` wrote, byte for byte. Hosts, installers, the browser bridge, the native helper and `craft-ext inspect` on a packed file never call it; they read `plugin.json` |
| Where | `craft-ext`'s own `Engine`, guarded configuration, after static validation (section 5.2) and `_initialize`, as the first call into a new instance |
| Host calls | `craft.host_call` is linked to a function that traps. A descriptor that logs, reads a file or asks the app anything fails with C0120 |
| Limits | 1 s of elapsed time and 64 MiB of linear memory ([tooling.md](tooling.md) section 2). Over either fails with C0121 |
| Result | The length and bytes must lie inside linear memory, the length must be at most 1 MiB (the manifest limit, section 3.1), and the bytes must decode with the wire codec. Otherwise C0122 |
| Without it | A module that does not export it supplies its entries as `[[entry]]` rows in `Craft.toml`. A module with both is refused (C0110) |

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
   every phase of each of its entries, hot-reloads it and retires it, on Wasmtime fast and guarded and in the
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
| 32 | 4, 4 | `span_count`, `spans` | 0 to 64, and the offset of that many 16-byte span records |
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
- The log tail is `log_len` bytes of UTF-8 lines, each starting with one level byte, at most 4 KiB per call. It
  lets a Processor log without a host call. A `REALTIME` call writes none.

There is no `describe` phase. A host learns what a module holds from `plugin.json` alone (D1); the descriptor export
of section 7.1 is not a phase and is never reached through `craft_call`. A Processor's `plan` and `prepare` run in
the compute context on guarded; `run` runs on fast on a kit-owned worker (section 5.4). Session kinds define their
own phases in [kinds.md](kinds.md).

### 7.4 Host calls

Allowed only when the call's `PhaseSpec.host_calls` is true, which is never in the compute context. In a compute
instance the import is linked to a function that traps with `HostCallInProcessor`. In a session phase without
host-call rights it returns status 3.

The guest fills a `CraftCall` in its own memory: the same `instance` and `call` as the call being served, a
request, up to 8 spans, and its 256 KiB reply scratch. The request starts with:

```c
typedef struct { uint16_t op; uint16_t flags; uint32_t body_len; uint32_t sequence; uint32_t reserved; } CraftHostRequest;
typedef struct { uint16_t status; uint16_t reserved; uint32_t body_len; } CraftHostReply;
```

| Field or rule | Meaning |
|---|---|
| `op` | Index into the entry's operation table (section 2.4). An index past the table is `Unsupported` |
| `sequence` | Starts at 1 for each call and rises by one. A gap or repeat is a protocol fault. This lets a capture replay a call exactly ([tooling.md](tooling.md) section 7) |
| `flags` bit 0 `BATCH` | The body is a list of up to 64 items `{ op: u16, reserved: u16, body_len: u32, body }` padded to 8 bytes; the reply is a list of `{ status, reserved, body_len, body }` in the same order. Each item is gated on its own and counts against the host-call limit. A batch crosses to the app once (section 9.3) |
| `flags` bit 1 `STOP_ON_ERROR` | Skips the items after the first failure |
| Bulk data | Goes in spans, never in the body. The guest names ranges of its own memory: access 1 for bytes the host reads, access 2 for a range the host fills. The reply reports how many bytes were filled, as `read` does, so no call is repeated to learn a size. On the native helper a span must lie inside a prepared region ([native.md](native.md) section 5); the SDK's `cx.scratch(len)` returns a suitable range on both |
| Return status | **0** a reply was written; **1** invalid descriptor; **2** reply area smaller than the operation's `reply_max`; **3** forbidden. 1 and 2 are SDK bugs and fail the call |

While the import runs the host does not enter the guest: no `craft_alloc`, no other message. API 3 allocated the
reply inside the guest during the import (`wasm.rs:319-366`); API 4 writes into space the guest already owns.

### 7.5 Control message encoding

One binary encoding for every message, generated from the registry. A record made only of fixed-size fields has
the same bytes as the `#[repr(C)]` struct, so hot messages are read by casting and cold ones by a sequential
decode, with one set of rules. This replaces the JSON of API 3 (`K/crates/plugin-sdk/src/wire.rs:23-163`) and
removes the "encoding" switch P§4.1 proposed.

| Type | Encoding | Alignment |
|---|---|---|
| `bool` | One byte, 0 or 1 | 1 |
| `u8` to `u64`, `i8` to `i64` | Little endian | Own size |
| `f32`, `f64` | IEEE 754, little endian. Must be finite unless the field is declared `raw` | Own size |
| `enum` | `u16`. Closed: an unknown value is `BadMessage`. Open: an unknown value decodes as `Unknown(n)` | 2 |
| `handle` | 16 bytes, the 128-bit selector of [permissions.md](permissions.md) section 5 | 1 |
| `buf` | `u32` slot number in the call's span table | 4 |
| `string` | `u32` byte length, then UTF-8 bytes. No terminator. Declared maximum, default 4,096 bytes | 4 |
| `bytes` | `u32` length, then bytes. Declared maximum | 4 |
| `list<T>` | `u32` count, padding to T's alignment, then the elements. Declared maximum count | max(4, T) |
| `option<T>` | One byte, 0 or 1, then padding and T when 1 | max(1, T) |
| Fixed record | Fields in declared order, each at its alignment. Size rounded up to the record's alignment | Largest field, at most 8 |
| Open record | `u32` body size, padding to 8, then the fields. Size is a multiple of 8 | 8 |
| Closed union | `u16` tag, padding, payload. An unknown tag is `BadMessage` | max(2, payload) |
| Open union | `u16` tag, `u16` zero, `u32` payload size, payload padded to 8 | 8 |

| Rule | Detail |
|---|---|
| Offsets | Count from the start of the header. The engine places every header at an address aligned to 16 |
| Padding | Zero, and checked. A body is padded to a multiple of 8, and `body_len` includes it |
| Canonical | Each value has one encoding. Equal values give equal bytes, so a request can be hashed for the failure memo, a cache key or a capture |
| Exact consumption | Bytes left over after the last field of a fixed record, a list or the body are `BadMessage` |
| Bounds | A message is at most 256 KiB, nests at most 32 deep and names at most 64 spans. Every count is checked against its declared maximum before anything is read or allocated |
| Strings and buffers | Strings are validated UTF-8. A `buf` must name a slot present in the span table with the access the field declares |
| Unknown fields | A fixed record has none by construction. An open record may gain fields at the end: an older reader skips bytes past the fields it knows, a newer reader fills missing trailing fields with declared defaults. An open union lets an older reader keep an unknown variant as `Unknown` (the `Widget::Unknown` rule of API 3, `wire.rs:2437-2624`, made general). Fields are never removed, reordered or retyped. Only view trees, display lists, package descriptors and event unions are open; compute requests are always fixed |

**JSON is a host-side mirror, never a transport.** `wire::json` converts any message to and from JSON using its
`TypeSchema`: field names as in Rust, unions as `{ "variant": { … } }`, 64-bit integers as decimal strings,
handles as 32 hex digits, `bytes` as base64, a `buf` as `{ "slot": n }`. Logs, captures, `craft-ext run` and the
developer tools show JSON. A guest only ever receives and sends the binary form, in every build.

### 7.6 Errors, panics and traps

```rust
pub struct Error { pub code: u16, pub message: String, pub fields: Vec<(String, String)> }
pub struct Panic { pub message: String, pub file: String, pub line: u32 }
```

| Outcome | How it comes back | Instance afterwards |
|---|---|---|
| Success | `craft_call` returns 0, reply `status` 0 | Kept |
| Application error | `craft_call` returns 0, reply `status` 1, an `Error` (message ≤ 1,024 bytes, ≤ 8 fields) | Kept |
| Panic | The SDK builds with `panic=abort`. Its panic hook writes reply `status` 2 with a `Panic` record and `reply_len` into the current descriptor, then executes `unreachable`. The host sees a trap, finds the record and reports `Panicked` with the text | Dropped |
| Trap | Wasmtime returns a `Trap`: unreachable, out-of-bounds memory or table, stack overflow, bad indirect call, integer divide by zero or overflow, bad float conversion | Dropped |
| Stop | Trap `Interrupt` (epoch) on guarded, out-of-bounds trap caused by the watchdog on fast, worker termination on web, process kill for the helper | Dropped |
| Protocol fault | `craft_call` returned 1 to 3 or an unknown status, or the reply fails to decode | Dropped |

Engine error codes are 1 to 63 in `ERRORS`. Kinds and operations use 64 and up.

| Code | Name: meaning | Retry | Code | Name: meaning | Retry |
|---:|---|---|---:|---|---|
| 1 | `BadMessage`: a message failed to decode | No | 11 | `OutOfMemory`: instance or engine memory cap | After freeing |
| 2 | `BadBuffer`: a span or layout is out of bounds or inconsistent | No | 12 | `OverBudget`: output size or host-call count exceeded | No |
| 3 | `Unsupported`: unknown entry, phase or operation index | No | 13 | `Trapped`: guest trap, with the trap kind | No |
| 4 | `Forbidden`: host call in a phase that has none | No | 14 | `Panicked`: guest panic, with message and location | No |
| 5 | `Denied`: the gate refused | After a grant | 15 | `BadOutput`: output failed validation (section 8.6) | No |
| 6 | `StaleHandle`: handle missing, expired or not this caller's | With a fresh handle | 16 | `NotReady`: module still compiling | When ready |
| 7 | `Unavailable`: optional operation not offered here | No | 17 | `Retired`: the authority was retired | No |
| 8 | `Busy`: mailbox, lane or app queue full | Later | 18 | `NeedsUserAction`: needs a gesture or a picker and the call has none | From a user action |
| 9 | `Timeout`: a time limit ended the call or the wait | By the user | 19 | `Quarantined`: the entry is suspended after repeated failures | After Retry |
| 10 | `Cancelled`: the caller cancelled | — | 20 | `Internal`: host bug, logged with a report id | No |

### 7.7 ABI negotiation

1. `verify` refuses a manifest whose `(api, code.wasm.revision)` pair the engine does not implement. API 4 engines
   implement `(4, 1)`. `bind` checks `api` against `offer.apis` (section 2.4).
2. At instantiation `craft_abi()` must equal the manifest's `api`. A mismatch is a package fault: the module is
   refused and the entry is Suspended with "manifest and code disagree".
3. The descriptor carries `size` and `revision` on every call. A guest that does not implement them returns 1.

A later revision may only append fields to `CraftCall`. A change to the meaning of a field, to an export or to the
encoding rules is API 5, and a host that loads both keeps both codecs side by side for a stated period.

### 7.8 Byte layout: `raster.effect` run on one tile

The body below is the fixed record the registry holds for the `run` phase of `raster.effect@1`. Its field list is
owned by [kinds.md](kinds.md); it is shown to fix the encoding. Entry 0, phase 3, a 256 × 256 output tile at
(512, 256) with a halo of 8, so the input is 272 × 272 at (504, 248). Format 1 is `rgba32f`, 16 bytes a pixel.

Descriptor at guest offset `0x00100040`: `size` 56, `revision` 1, `flags` `0x0001` (`COMPUTE`), `instance` 7,
`call` 90,412, `request` `0x00100500` with `request_len` 104, `span_count` 3 with `spans` `0x00100080`, `reply`
`0x00101000` with `reply_cap` 256, `reply_len` 0, `reserved` 0.

Span table at `0x00100080`:

| Index | `ptr` | `len` | `slot` | `access` | Holds |
|---:|---|---:|---:|---:|---|
| 0 | `0x00102000` | 8 | 0 | 1 | Packed parameters: `strength: f32 = 0.5`, `radius: f32 = 18.0` |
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

The guest casts the first 68 bytes to a struct, reads one count and casts the planes. It writes 1,048,576 bytes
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
| Audio | 16 | `f32` planar: one plane per channel | 4 bytes a frame per channel |
| Audio | 17 | Events: sorted 24-byte records with a sample offset (P§7) | 24 bytes |
| Text | 32 | UTF-8 text followed by a run table | Bytes, then 16-byte runs |
| Geometry | 48 | Path: verb bytes, then `f32` point pairs | 1 byte, 8 bytes |
| Geometry | 49 | Mesh: vertices of a declared stride, then `u32` indices | Stride, 4 bytes |
| Bytes | 64 | Raw bytes | 1 byte |
| Bytes | 65 | Packed parameter block, checked against `params_hash` | Per manifest |

```c
typedef struct { uint32_t slot; uint16_t format; uint16_t flags; uint32_t width; uint32_t height;
                 uint32_t row_bytes; int32_t origin_x; int32_t origin_y; } CraftPlane;
typedef struct { uint32_t slot; uint16_t format; uint16_t channels; uint32_t frames;
                 uint32_t channel_stride; uint32_t rate; } CraftAudio;
typedef struct { uint32_t slot; uint16_t format; uint16_t reserved; uint32_t count; } CraftEvents;
typedef struct { uint32_t slot; uint16_t format; uint16_t reserved; uint32_t text_bytes; uint32_t run_count; } CraftText;
typedef struct { uint32_t start; uint32_t len; uint16_t kind; uint16_t flags; uint32_t value; } CraftRun;
typedef struct { uint32_t slot; uint16_t format; uint16_t reserved; uint32_t verb_count; uint32_t point_count; } CraftPath;
typedef struct { uint32_t slot; uint16_t format; uint16_t vertex_stride; uint32_t vertex_count; uint32_t index_count; } CraftMesh;
typedef struct { uint32_t slot; uint16_t format; uint16_t reserved; uint32_t len; } CraftBytes;
```

| Layout | Rules |
|---|---|
| Raster | Rows run top to bottom. `row_bytes ≥ width × element` and is a multiple of 16; the span holds `row_bytes × height` bytes. `origin` is in output pixels at the call's scale. `flags` bit 0 `IN_PLACE` marks an output that is also input 0 |
| Audio | Channel `c` starts at `c × channel_stride` bytes; `channel_stride ≥ frames × 4`, a multiple of 64 |
| Text | `text_bytes` of UTF-8, zero padding to 8, then `run_count` runs sorted by `start` then `kind`, each on character boundaries. The meaning of `kind` and `value` belongs to the text family |
| Path, bytes | `verb_count` bytes (0 move, 1 line, 2 quadratic, 3 cubic, 4 close), zero padding to 4, then the points the verbs consume. For a bytes output, `len` is the capacity and the reply carries the used length |

### 8.2 The parameter block

Parameters reach hot calls as bytes, not as a message: format 65. Its layout follows the entry's `params` in
declared order (`f32`, `i32`, `bool` as `u32`, colour as four `f32`, and so on, each at its alignment). The SDK
derive produces the matching `#[repr(C)]` struct and a 64-bit layout hash. The manifest records the hash as
`params_hash`, and the host computes the same hash from `params`. A mismatch is refused at `verify`, so it can
never be a wrong render (P§4.1).

### 8.3 Lending

The host lends; it does not alias or map (P§3). A buffer the guest reads or writes lives in the guest's own linear
memory.

| Rule | Detail |
|---|---|
| Reserve | Between calls the host calls `craft_alloc(len + 48)`, rounds up to a 64-byte boundary and keeps the reservation in the instance's table under `(role, len)` |
| Reuse | The next call with the same role and size uses the same reservation. Tiles of one size never allocate after the first |
| Release | `craft_free` when a reservation was unused for 64 calls, when the instance's reserved bytes pass twice the largest call, or under memory pressure. Dropping the instance releases everything |
| Lifetime | A reservation lives as long as the instance keeps it. Its contents are defined only during one call: the guest must not read an input span or keep a pointer into any span after `craft_call` returns, and the host never reads an output span after the next call starts |
| No clearing | The host does not zero an output span (the old kit did, `wasm.rs:274`). A stale span holds only earlier data of the same authority |
| Limits | At most 64 spans per call. One span is at most 64 MiB by default ([permissions.md](permissions.md) section 13). The sum of output spans is the call's output budget |

### 8.4 Host-side borrow types

The host touches guest memory only through types that the compiler ties to one call.
`Instance::begin(&mut self, spec)` returns a `Staging<'i>`.

```rust
impl<'i> Staging<'i> {
    pub fn request(&mut self, len: usize) -> Result<&mut [u8], CallError>;
    pub fn input(&mut self, role: Role, len: usize) -> Result<Slot, CallError>;
    pub fn input_cached(&mut self, role: Role, blob: &Blob) -> Result<Slot, CallError>;
    pub fn output(&mut self, role: Role, len: usize) -> Result<Slot, CallError>;
    pub fn in_place(&mut self, role: Role, len: usize) -> Result<Slot, CallError>;
    pub fn chain(&mut self, role: Role, from: Chained) -> Result<Slot, CallError>;
    pub fn fill(&mut self, slot: Slot) -> &mut [u8];
    pub fn run(self, cancel: &Cancel) -> Result<Finished<'i>, CallError>;
}

impl<'i> Finished<'i> {
    pub fn reply(&self) -> &[u8];
    pub fn output(&self, slot: Slot) -> &[u8];
    pub fn keep(&mut self, slot: Slot) -> Chained;
    pub fn receipt(&self) -> &Receipt;
}
```

- `Staging` holds the instance mutably, so no second call can start. `fill` borrows `Staging`, so it ends before
  `run` consumes it. A producer (host kernel, decoder, readback) writes its result straight into that slice.
- `Finished` borrows the instance. A consumer (host kernel, encoder, GPU upload) reads `output` in place. The next
  `begin` needs the instance mutably, so holding a view across a call does not compile.
- `keep` and `chain` pass an output to the next call on the same instance without moving it. `input_cached` copies
  a host-owned blob unless the same blob is already in its reservation (section 6.4).
- The slices are plain `&[u8]` and `&mut [u8]` at 64-byte alignment; `memory_may_move(false)` keeps their base fixed.

### 8.5 In-place processing

A kind may let a point-wise Processor take one span as input and output (access 3, `IN_PLACE`). It saves memory,
not a copy: the producer still writes the input into the guest, and the consumer still reads the result there. A
failed in-place call has destroyed its input in the guest only. The host's source is untouched, because the
guest's copy was never the source. The rollback copy of `K/crates/plugin-host/src/plugin.rs:569-607` goes.

### 8.6 Output validation

Before `Finished` exists, the engine checks every output against the layout the host declared. A failure is
`BadOutput`, the outputs are discarded and the instance is dropped.

| Check | Rule | Cost |
|---|---|---|
| Reply | `reply_len ≤ reply_cap`, the header decodes, the body decodes as the phase's reply type, `log_len` fits | Nanoseconds to microseconds |
| Sizes | A bytes output's used length ≤ its capacity. Counts in text, path and mesh outputs agree with their spans | Constant |
| Structure | Text is valid UTF-8 and runs are sorted and in range. Path verbs are known and consume exactly the points. Mesh indices are below the vertex count | One pass |
| Every element written | Before the call the host writes a canary, a signalling NaN with a fixed payload, at 64 seeded positions and the four corners of each float output. After the call none may remain. Under `craft-ext test` and in developer mode the whole span is filled with the canary | 68 writes and reads; one fill in test |
| Finite values | Every `f32` of a float raster or audio output is finite | One read-only pass over the output |
| In-place inputs | Not checked: the guest's copy is not the source | — |

The finite pass is the one validation with a real cost: a read of 1 MiB per 256 × 256 tile. Not measured. Target:
at most 5% of a 2 ms tile call (section 11.2). Where the output is copied anyway the check runs inside the copy.

### 8.7 Copy counts

**Definition of a copy (D7).** This paragraph is the single definition of a copy at a runtime boundary. Every chapter's
budget and copy tables ([compute.md](compute.md), [migration.md](migration.md), [native.md](native.md)) cite it and
count by it; none restates it. A copy is one pass that reads N bytes of a buffer's payload from one place in memory and
writes those N bytes to another, done by the host or its glue because of the plugin boundary. Not copies: a producer
writing its result, a kernel computing its output, a GPU upload or readback that would happen anyway, page zeroing, and
read-only validation. The engine counts copied bytes per edge kind in `Counters` (kept from
`K/crates/plugin-host/src/measure.rs`), and benchmark 7 asserts the exact numbers below, so the contract is a relation,
not a timing.

| Edge around a Wasm compute call | API 3 | Desktop | Web |
|---|---:|---:|---:|
| Host kernel or decoder output → guest input | 1 | 0 | 2 |
| GPU readback → guest input | 1 | 0 | 1 |
| App-owned image or cache entry → guest input | 1 | 1 | 2 |
| Host-cached blob → guest input, first use in this instance | 1 | 1 | 1 |
| Same blob, later calls | 1 | 0 | 0 |
| Guest output → host kernel, encoder or blend | 1 | 0 | 2 |
| Guest output → GPU upload | 1 | 0 | 1 |
| Guest output → cache or app-owned image | 1 | 1 | 2 |
| Guest output → next call on the same instance | 2 | 0 | 0 |
| Guest output → another instance | 2 | 1 | 1 in the same worker, 2 across workers |
| Clear of the output before the call | 1 clear | 0 | 0 |

| Where | Result |
|---|---|
| Desktop | A Wasm node costs 0 added copies inside a GPU or host-kernel pipeline, 1 on a Wasm-to-Wasm or cache edge and at most 2 alone between two app-owned images. API 3 always paid 2 and a clear, measured at 38 ms per 4K `rgba32f` frame (P§3.2) |
| Web | Guest memory lives in a worker and cannot be shared or transferred (section 12.3): one copy each way between a transferable `ArrayBuffer` and guest memory, one more when the other end is the app's own memory. The zero-copy path on the web is the shader path. Web numbers are by design, not measured |
| Session calls | Asynchronous, so the caller cannot lend: 1 copy in, 1 copy out. Their buffers are small or rare |
| Native helper | 0 or 1 per direction ([native.md](native.md) section 5) |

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
pub struct HostRequest<'a> {
    pub op: u16, pub sequence: u32, pub body: &'a [u8], pub reads: &'a [&'a [u8]], pub fills: &'a [u32],
}
pub struct HostReply { pub status: u16, pub body: Vec<u8>, pub filled: Vec<Vec<u8>> }
```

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
| 6 | App | Adapter | At its next frame boundary the app calls `Host::pump(slice)`. The pump takes queued operations in order, runs each against the adapter's ports and fulfils each slot. Default slice 2 ms a frame; at least one operation a frame. The queue is `K/crates/plugin-host/src/forward.rs::AppQueue`, kept, with its 500 µs and 10 ms polls replaced by the `wake` callback from `EngineOptions` |
| 7 | Session | Engine | Wakes, writes the reply header and body into the guest's reply scratch and each `filled` block into its span, sets `reply_len`, returns status 0 from the import |
| 8 | Session | Guest | Decodes and continues |

### 9.3 Batching

One crossing to the app thread costs up to one frame of latency, so a guest that needs ten values asks once. A
`BATCH` host call (section 7.4) carries up to 64 operations. The gate checks each item on its own. The items that
need the app go to the queue as one unit and are served in one pump step, so they see one document revision. The
SDK builds batches for the author; `doc.batch()` in [document-api.md](document-api.md) section 14 is this frame,
not a separate operation. Host calls on hot paths do not exist, so there is nothing else to batch.

### 9.4 Timeouts, cancellation, a busy or modal app

A call has two clocks, work and elapsed (section 10.2). Every park has a deadline; no wait is unbounded.

| Case | Rule |
|---|---|
| Time in `serve` | Charged to elapsed |
| Waiting in the app queue | Not charged: the elapsed clock stops when the request is queued and starts when the pump begins it, so a busy app does not make a plugin fail its budget. The wait is capped at 2 s; then the import returns `Busy`, the request is withdrawn and the guest decides |
| Waiting for the user (picker, form, consent at first use) | A `Later` marked as a user wait. The elapsed clock stops. It expires after 5 minutes with `Timeout` ([permissions.md](permissions.md) section 13) |
| Cancel of a queued call | Removed; completes as `Cancelled` |
| Cancel of a running call | The cancel flag is set. A park ends and the import returns `Cancelled`; every later host call of that call returns `Cancelled` at once. A guest that propagates the error and returns keeps its instance. `progress` stays the cancel point of a job, as in API 3 (`K/crates/plugin-host/src/runtime/tasks.rs`) |
| Cancel ignored for 500 ms | The grace kept from `tasks.rs:11-13`. The engine stops the call (section 10.5) and drops the instance. A session instance loses its state; its mounts remount on a fresh instance and the Plugins window records the stop |
| Operation already begun by the pump | Runs to its end. Its reply is discarded. A committed edit stays committed and undoable |
| App busy (a long frame, a blocking save) | The queue is not pumped. Parked calls wait up to 2 s, then get `Busy`. Views show their last tree |
| Modal loop the app runs | The adapter contract requires `Host::pump` in every event loop the app runs, so host calls keep being served |
| Modal loop the OS runs (some native file dialogs) | No pump. Calls other than the one that opened the dialog get `Busy` after 2 s. The call that opened it is a user wait |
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
| 1 | S waits only on its mailbox and on a `Parked` slot. W waits only on the work queue. K waits only on timers and I/O | These are the only blocking primitives the engine has |
| 2 | The UI thread waits on nothing the engine owns | Every engine function it may call returns at once with a value, `Busy` or `NotReady`. `scope` refuses to run on the thread registered as the UI thread |
| 3 | A `Parked` slot is fulfilled only by the app pump (A), a kit service (K) or the deadline timer (K) | `Fulfil` is handed only to the app queue and kit services, never to S, W or a guest |
| 4 | The wait-for graph has only the edges S → A, S → K and render → W | W waits on no thread: a compute call has no host calls and gets all its inputs up front. A and K never wait on S or W. So no cycle exists |
| 5 | No lock closes a cycle | Engine mutexes are leaf locks, never held across a guest entry, a `serve`, a park or a callback into L3. The gate has the same rule for document locks ([permissions.md](permissions.md) section 8). A test build counts lock depth at those points and fails if it is not zero |
| 6 | Guests do not wait on guests | The third rule above |
| 7 | Every wait ends | Each park has a deadline served by the clock thread, which waits only on time |

API 3 could deadlock because the app thread ran guest code and guest code called back into the app thread
(K§3.3, K§10.3 item 7). Here the app thread never runs session code and never waits for it.

## 10. Budgets and stopping

### 10.1 Fixed framing limits

`LIMITS` in the wire crate. They are part of API 4; no app or user can change them.

| Limit | Value | Limit | Value |
|---|---|---|---|
| Control message (request, reply, host request, host reply) | 256 KiB | Native stack for guest code | 256 KiB (P§1.3) |
| Nesting depth | 32 | Tables; elements per table | 4; 65,536 |
| Spans per call; per host call | 64; 8 | Linear memory ceiling per instance | 3 GiB |
| Items per batch | 64 | Session mailbox | 256 messages or 4 MiB |
| Log tail per call | 4 KiB | Error message; panic message | 1,024 bytes each |

### 10.2 The budget of a call

A budget has exactly five quantities (D48): memory, work time, elapsed time, output size and call count.

```rust
pub struct Budget { pub memory: u64, pub work: Duration, pub elapsed: Duration, pub output: u64, pub host_calls: u32 }
```

| Field | Counts | Enforced by |
|---|---|---|
| `memory` | Linear memory of the instance, lent buffers included | The store's limiter: `memory.grow` returns −1. On the web, the module's declared maximum |
| `work` | CPU time of the calling thread inside the guest | The clock thread samples the thread's CPU clock every 10 ms for calls older than 10 ms |
| `elapsed` | Wall time from admission to validated reply, minus app-queue and user waits | Epoch deadline on guarded; watchdog on fast |
| `output` | Sum of output span lengths plus the reply | Checked at `begin`, before any guest code runs |
| `host_calls` | Host calls made, batch items counted one by one, refused ones included | Counted at the import |

Defaults per shape are those of [permissions.md](permissions.md) section 13, which owns them:

| Shape | `memory` | `work` / `elapsed` | `output` / `host_calls` |
|---|---:|---|---|
| Processor | 128 MiB | Preview 100 ms / 250 ms. Offline 5 s / 15 s. Real-time audio: the block deadline | 64 MiB a span / 0 |
| Command | 128 MiB | 1 s / 5 s | 8 MiB / 128 |
| Provider | 128 MiB | 1 s / 5 s | 8 MiB / 64 |
| View, Tool | 64 MiB | 100 ms / 500 ms | 2 MiB / 64 |
| Job | 256 MiB | 30 s / 60 s per unit | 64 MiB a chunk / 256 per unit |
| Hook | 32 MiB | 50 ms / 250 ms | 256 KiB / 16 |

Outputs over 256 KiB travel as bytes buffers, not in the reply, so a 2 MiB view tree is an output span. Who may
change the numbers: **the app** may lower any default for its slots in its offer (`offer.limits`) and raise `work`
and `elapsed` for offline Processors and Jobs up to the "Larger offline" profile, which doubles them. **The user**
picks Default or Larger offline per entry, can lower memory and can switch an entry to guarded mode; a change
retires the entry's instances first. **The author** declares `memory_max`; the smaller of that and the budget
applies. **The engine total** for all plugin memory in an app is the smaller of 1 GiB and one eighth of RAM, set
in `EngineOptions`. Nobody can raise a framing limit.

**Real-time audio (D9).** For a `Stream` on the audio thread, `work` and `elapsed` are the block deadline. A block
that misses it is not stopped: the stream adds one to its overrun count with one atomic add, and the kind driver
applies the slot's suspend policy from a kit thread (default three overruns in 10 s, or one over twice the
deadline; [kinds.md](kinds.md) section 1.7, [compute.md](compute.md) section 8). Only a runaway call, one still
running at twice the deadline, is interrupted (section 10.3). `memory` is fixed at `arm`, `output` is the block, and
`host_calls` is 0.

### 10.3 The clock thread

One kit thread per `Engine`, `craft-plugin-clock`, replaces the process-static 50 ms clock of `wasm.rs:129-151`.
While a guarded call runs it wakes every 1 ms and calls `Engine::increment_epoch`, one atomic add; otherwise it
sleeps until the next deadline it holds (fast calls' elapsed limits, parks, cancel graces, idle expiry). Every
10 ms it samples the CPU clock of threads whose call is over 10 ms old and flags a call over its `work`.

| Guarded mode | Used for | Setting | Effect |
|---|---|---|---|
| Deadline trap | Real-time audio blocks | `epoch_deadline_trap`, deadline at twice the block deadline rounded up to whole ticks | Only a runaway call traps, at most one tick late. A smaller overrun is counted, not stopped (section 10.2). No callback runs on the audio thread (P§7 measured that a per-tick callback raised p99.9 from 1.0 to 3.3 µs) |
| Poll | Every other guarded call | `epoch_deadline_callback` every 10 ticks | The callback reads the cancel flag, the elapsed deadline and the work flag, then continues or traps. A guarded call is stopped within 10 ms plus one tick of the decision |

### 10.4 Stopping a stuck call on the fast configuration

Fast code has no checks, so the watchdog makes the guest fault instead (P§8.3). Fast calls run only on kit-owned
compute workers (D37), so every thread this section acts on is one the kit created and can replace.

| Step | What happens |
|---:|---|
| 1 | Each compute worker has an atomic state: `Host`, `Guest`, `Poisoned`. The worker swaps `Host` to `Guest` on entry to a fast call and back on return |
| 2 | At the deadline the clock thread swaps `Guest` to `Poisoned`. If the swap fails, the call already returned |
| 3 | It removes access to the instance's linear memory over the fixed range `[base, base + size)`: `mprotect(PROT_NONE)` on Linux and macOS, `VirtualProtect` with `PAGE_NOACCESS` on Windows |
| 4 | The guest's next load or store faults, and Wasmtime reports an out-of-bounds trap. Measured: 57 to 66 µs from protection to return, 4 of 4 runs, on one Linux x86-64 machine |
| 5 | The worker sees `Poisoned`, restores the protection, drops the store without reading a byte of it and reports `Timeout`. This counts as a budget overrun (section 10.6) |

Two limits, stated plainly.

**A loop that touches no memory never faults (D37).** Memory protection cannot stop a register-only loop, so the
failure is bounded instead:

| Step | What happens |
|---:|---|
| 1 | 100 ms after the protection, the worker is still `Poisoned` and has not returned. The clock thread parks it: lowers it to idle priority and abandons it to its loop. It holds no lock and no other plugin's data |
| 2 | The engine starts a replacement worker, so the pool keeps its size, and re-queues the scope's untouched tasks |
| 3 | The engine reports `WorkerParked` for the package. The host turns every entry of the package Off in this app, with the reason, and records the event against the package digest in its store state (section 4.2) |
| 4 | A second parked worker for the same package, in any session, moves the package to the guarded engine for good: the host stores the choice by digest and the kind driver never picks a fast module for it again |
| 5 | The parked thread costs one idle-priority core until the app exits. The Plugins window says so in plain words |

Rust guests keep their stack in linear memory, so such loops are rare, and `craft-ext test` runs every entry on
guarded, which catches them.

**Enabled per platform (D48).** Wasmtime does not document this use. Each platform runs the qualification test
(benchmark 8) in CI. Until it passes there, `EngineConfig::Fast` is treated as `Guarded` on that platform and the
performance contract states the guarded number. Today it has passed nowhere; it was measured on one Linux x86-64
machine only.

### 10.5 The stop ladder and what the user sees

| Where the call is | Step 1 | Step 2 | Bound |
|---|---|---|---|
| Queued | Remove from the queue | — | Immediate |
| Parked in a host call | End the park with `Cancelled` or `Timeout` | If the guest does not return: as "running" | Wake latency |
| Running, guarded | Cancel flag: host calls return `Cancelled` | After 500 ms grace, or at once at a deadline: epoch trap | 10 ms + 1 tick after the decision |
| Running, fast | Not interrupted for cancel; a call is one tile | At the elapsed deadline: memory protection; a loop that touches no memory parks its worker (section 10.4) | 1 ms target, 57 to 66 µs measured on one Linux x86-64 machine, when the loop touches memory |
| Running in a browser worker | Cancel flag as above | `worker.terminate()` | Not measured |
| Running in the audio worklet | — | The metered module traps when its allowance for the quantum runs out (section 12.3) | Not measured |
| Running in the helper | `Cancel` frame | Kill and reap ([native.md](native.md) section 4) | Per OS |

After any step 2 the instance is gone and nothing it wrote is published. The user never sees a frozen app. A
stopped call shows where it was used: the placement's failure badge, the mount's "stopped" state with Reload, the
job's row. The Plugins window shows the entry with the reason in plain words ("Stopped: took longer than 250 ms to
render a tile"), the measured value, and Retry, Run in guarded mode and View log. An export follows the kind's
warn-or-stop rule ([persistence.md](persistence.md)).

### 10.6 Failure memo and quarantine

**Memo.** A call that failed deterministically is not run again with the same inputs. The key is `(module digest,
entry, phase, hash of the request bytes, CallSpec.inputs)`, where `inputs` is a 128-bit identity of the buffers
that the kind driver already has. The engine never hashes pixels; API 3 hashed every pixel before every render
(`K/crates/plugin-host/src/plugin.rs:495-501`). Kept for `Trapped`, `Panicked`, `BadOutput`, `OverBudget` and
instance-cap `OutOfMemory`; not for `Cancelled`, `Timeout`, `Busy`, `NotReady`, `Retired` or engine-wide memory
shortage. 256 keys per entry, least recently used.

**Quarantine.** The engine counts failures per entry and authority and reports `Quarantined`; the host moves the
entry to Suspended. A success resets a run of consecutive failures, not the session total. Retry clears both.

| Failure | Threshold |
|---|---|
| Budget overrun (`Timeout` from a limit, `OverBudget`, instance-cap `OutOfMemory`) | 3 in a row in one session ([permissions.md](permissions.md) section 13) |
| Trap, panic, bad output, protocol fault | 3 within 60 s, or 8 in one session |
| Stop by memory protection on fast | Counted as a budget overrun, above. The offer is "Run in guarded mode" |
| Parked worker on fast (section 10.4) | 1: the package's entries go Off at once. A second moves the package to guarded for good |
| Real-time audio block overrun | Not a quarantine count. The slot's suspend policy applies (section 10.2) |
| Real-time audio trap (a runaway) | 3. A trap where thread CPU time shows the thread was preempted does not count (P§7) |
| Helper failure | 2 ([native.md](native.md) section 4) |

## 11. Scheduling

### 11.1 Threads

| Threads | Count | Runs |
|---|---|---|
| Session actors | One per plugin with session work; exits after 60 s idle | Session calls, one at a time |
| Job lanes | 4 per app; at most 2 jobs per installation | One job call each, in its own instance |
| Compute workers | Physical cores − 1, at least 1, at most 16 | Tasks from `Engine::scope`. The only threads that run fast code (D37) |
| Compile | 2, low priority | `precompile_module` |
| Clock | 1 | Epoch, deadlines, watchdog |
| Helper I/O | Per helper ([native.md](native.md)) | Frames |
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
pub struct Work { pub priority: Priority, pub owner: Owner, pub cancel: Cancel, pub memory: u64 }
pub enum Priority { Interactive, Preview, Background }
```

| Topic | Rule |
|---|---|
| Tasks | The engine schedules tasks; `craft-plugin-compute` decides what a task is. A task is a closure that runs on one worker and may check out instances and call them. The usual task is one tile taken through consecutive CPU stages, host kernels and guest kernels alike, before the next tile starts (P§8.1) |
| `scope` | Returns when every task it spawned has finished. The calling thread waits and runs no task: a task may call fast code, which runs only on kit-owned workers (D37), and only a worker holds the `Worker` a checkout needs (section 5.4). The cost is one idle app thread per active scope |
| Tiles | Default 256 × 256 pixels, then resized per kernel so one call takes 2 to 10 ms. Measured: tiles ran a four-pass glow 2.2 times faster than full-frame passes (P§8.2). A kind declares a tile mode: any (with a halo), bands, or frame. A fast call is never longer than one tile, so compute needs no interruption for cancel |
| Blocks | An offline audio stream is a chain of blocks in order on one worker, on fast where the platform qualifies; different streams run on different workers |
| Priorities | `Interactive`: the frame under the user's hand (a drag, a scrub, the visible frame after an edit). `Preview`: playback ahead and visible thumbnails. `Background`: export, cache warming, analysis. A worker always takes the highest class that has a task. A task that has waited 500 ms is promoted one class, so an export keeps moving under continuous interaction |
| Fairness | Inside a class, owners take turns. An `Owner` is a `(document, plugin)` pair. Deficit round robin on measured task time gives a plugin with 4 ms tiles and one with 0.2 ms tiles equal worker time, and stops one document's export from starving another document's preview |
| Session work | Session actors and job lanes are separate threads and do not compete for workers. A job that needs heavy computation asks the host through an operation, and that work is scheduled as `Background` |
| Cancellation | Every `Work` carries a `Cancel`: a generation counter the app bumps when a frame is no longer wanted. A worker checks it before each task and before each guest call inside a task; queued tasks of a cancelled scope are dropped. Target: workers freed within one tile call, 10 ms at p95. Measured tile calls took 0.05 to 0.9 ms (P§11) |

### 11.3 Audio threads and job lanes

| Thread | Rule |
|---|---|
| Real-time audio | The app's audio thread calls `Stream::process` on an armed stream: one `craft_call` on guarded with no allocation (0 host allocations in 100,000 warm calls, measured, P§2.3), no lock, no host call, no log and no scheduler. The engine sets flush-to-zero and denormals-are-zero around the call and restores them. Measured overhead 30 ns a call. Each audio placement has its own pinned stream (D9), so tracks processed in parallel share no store |
| An overrun on the audio thread | The block's output stands, late. One atomic add to the overrun count. The kind driver reads the count from a kit thread and applies the slot's suspend policy (section 10.2) |
| A runaway trap on the audio thread | Fills the block with the kind's fallback and marks the stream failed with one atomic store. A kit thread replaces the instance. Nothing is freed or logged on the audio thread |
| Native audio processor | A node in the app's audio graph with exactly one block of added latency: block n goes to the helper and its result plays as block n + 1, so the audio callback never waits on another process. A reply that is not back in time plays the fallback and counts as an overrun. The host reports the block in the placement's latency ([native.md](native.md) owns the transport) |
| Job lanes | A job is one session-context call with host calls, on its own instance, on a lane thread. It reports progress through an operation, which is also its cancel point. Its completion is posted like any session completion and also delivered to the plugin's actor as an event, so a panel does not poll (API 3 polled every 100 ms) |

### 11.4 Admission when memory is short

Before a call that needs a new instance or a larger reservation, the engine reserves the bytes from the engine
total. When that fails it does, in order: (1) drop idle pooled instances, least recently used first (idle
instances may hold at most half of the total at any time, kept from `wasm.rs`, `may_stay_idle`); (2) release
unused lent reservations in live instances; (3) lower compute parallelism for the module that asked, so its tasks
wait for one of its own instances; (4) queue `Background` work until memory returns; (5) fail the call with
`OutOfMemory`, naming the bytes asked for and available. That failure is not memoed and counts toward no
quarantine. A real-time stream reserves everything in `arm`: if that fails the stream does not start, and it never
fails for memory while playing.

## 12. Three runtimes behind one trait

### 12.1 The trait

```rust
pub trait Runtime: Send + Sync {
    fn name(&self) -> RuntimeName;
    fn load(&self, package: &Package, variant: &Variant, config: EngineConfig) -> Result<Arc<dyn Code>, LoadError>;
}
pub trait Code: Send + Sync {
    fn instantiate(&self, limits: InstanceLimits) -> Result<Box<dyn Guest>, LoadError>;
}
pub trait Guest: Send {
    fn reserve(&mut self, len: u32) -> Result<Region, CallError>;
    fn release(&mut self, region: Region);
    fn region(&mut self, region: Region) -> &mut [u8];
    fn enter(&mut self, call: &Outgoing<'_>, port: Option<&dyn HostPort>) -> Turn;
    fn resume(&mut self) -> Turn;
    fn stopper(&self) -> Stopper;
    fn memory(&self) -> u64;
}
pub enum Turn { Done(Result<u32, Stopped>), Pending }
pub trait HostPort: Sync { fn host_call(&self, request: HostRequest<'_>) -> HostReply; }
pub enum RuntimeName { Wasmtime, Browser, Helper, Replay }
```

`Outgoing` is the request bytes and the regions with their slots and access. A `Region` is where a buffer's bytes
sit for this runtime: a reservation in linear memory (Wasmtime, replay), a staging buffer the worker glue copies
in (browser), a prepared shared region (helper). `Stopper` lets another thread stop a running call. `enter`
returns `Done` on Wasmtime, the helper and replay, and `Pending` in a browser, where the reply arrives as a
message. Everything above the trait (packages, pools, actors, budgets, validation, the memo, receipts) is shared
code. The four byte strings of section 7 (request, reply, host request, host reply) are identical on every
runtime; only the carrier differs. The gate cannot tell which runtime a request came from, except by `Principal`.

### 12.2 Wasmtime, the native helper and the replay runtime

| | Wasmtime | Native helper ([native.md](native.md) owns it) | Pinned replay |
|---|---|---|---|
| Type | `WasmtimeRuntime`: sections 5 and 6 | `HelperRuntime` | `ReplayRuntime`: wasmi pinned to one exact version (2.0.6 today, with its `simd` and `validate` features, as `docs/run-1129/S-SPIKE.md` found necessary) |
| Used for | Every desktop Wasm call | Native variants | `craft-ext test --replay`, benchmark 16 and the developer tools' "verify this capture". Never a user's render or session path, on desktop or web. It is 9 to 30 times slower than native (measured, P§2.5) and exists as an independent second engine to check determinism |
| `load`, `instantiate` | One `wasmtime::Engine` per configuration per kit `Engine`, with no process static (K§10.3 item 9), so two kit contexts in one process, and tests, are independent. `Code` is an `InstancePre` from the code cache | `load` reserves, launches and confines the process and waits for `Ready` (native.md section 4). `Code` is that process generation; `instantiate` makes a logical instance in it | `Code` is a `wasmi::Module`, compiled eagerly, which S-SPIKE showed fuel needs |
| `reserve`, `region` | Reservations in linear memory. A `Store` is used by one thread at a time and moves between threads with its instance | The prepared shared regions of native.md section 5 | Reservations in linear memory |
| `enter` | Runs `craft_call` on the calling thread | Sends a `Call` frame whose control body is the request of section 7.3 byte for byte, with buffer references in place of the span table, and waits for `Reply`. Inside the helper the library sees the pointer-width `CraftCall` of native.md section 3, generated from the same definition | Runs `craft_call` with the `REPLAY` flag on a capture ([tooling.md](tooling.md) section 7): request, input buffers and every host reply in order |
| Host calls | The import is linked once per `Linker`: to the port for session instances, to a trapping function for compute instances | A `HostCall` frame carries the `CraftHostRequest` of section 7.4; the engine calls the same port and answers with `HostReply`. Inside the helper the host call takes the one call descriptor pointer of section 7.2 (D49) | Answered from the capture. A different host request at any `sequence` is a divergence |
| Stopping | Epoch on guarded; memory protection on fast, and a parked worker for a loop that touches no memory (section 10.4) | Kill and reap. No fast or guarded choice. One process never serves two authority contexts at once | Fuel: 100 billion units a call, a starting value |
| Result check | Section 8.6 | Section 8.6 | Outputs and reply are compared byte for byte with the capture. Validated outputs contain no NaN, so byte equality is the right relation |
| Not verified | Wasmtime's trap handlers beside each app's crash reporter (Mach exception ports on macOS by default; P§1.3). Part of benchmark 8 | See native.md | The version changes only by a deliberate kit commit that re-blesses the determinism corpus |

### 12.3 Browser

Web builds have no Wasmtime. Guest code runs in the browser's own engine, in workers, driven by a kit-owned bridge
(`craft-bridge.js` on the app's thread, `craft-guest.js` in each worker; P§6). A worker's import object is
`{ craft: { host_call } }` and nothing else: no fetch, no DOM, no storage. Nothing here is measured.

| Topic | Design |
|---|---|
| Workers | One session worker per session actor. Compute workers: `hardwareConcurrency − 1`, at most 4, each holding one pool per module it was sent. Audio: the app's `AudioWorkletGlobalScope`, one pinned instance per armed stream |
| Module compile | Static validation (section 5.2) runs first, in Rust. `WebAssembly.compile(bytes)` runs once, asynchronously, when the entry becomes Active, and the module object is posted to each worker that needs it. There is no code cache under the kit's control. `wasm-unsafe-eval` is already required by the app itself (P§6.2). The bridge's export list is the closed `RuntimeExport` set of section 7.1, so it never reaches `craft_descriptor` |
| Lent buffers | A Wasm memory cannot be transferred, and sharing it needs a shared-memory module, which the profile refuses. The engine fills `Region` staging buffers; the bridge posts them as transferable `ArrayBuffer`s, one message per batch of calls (all the tiles of one node for one worker, because a message costs far more than 30 ns). The worker glue keeps the reservation table of section 8.3, calls `craft_alloc` between calls, copies inputs in with `Uint8Array.set`, writes the descriptor, calls `craft_call`, reads `reply_len`, and transfers the reply and outputs back in fresh buffers. It re-creates its views after every guest entry, because `memory.grow` detaches `memory.buffer`. The engine validates reply and outputs exactly as on desktop (section 8.6) |
| Stopping | `worker.terminate()`. Every instance in that worker is lost; in-flight calls of other plugins on a shared compute worker are re-sent to a new worker and are not counted as failures. There is no guarded configuration: the portable promise is "an overrun destroys the instance", never "a trap at a given point" (P§6.2) |
| Budgets | `memory`: the module's declared maximum, which must not exceed the budget (else the entry binds as `Limit`); web ceiling 1 GiB. `elapsed`: a timer on the app side. `work`: not available; `elapsed` is used for both |
| Audio | The stream's instance lives in the worklet scope and is called once per 128-frame quantum, with two copies of a few kilobytes. Events arrive through a lock-free ring when the page is cross-origin isolated, else through the worklet port between quanta. No host calls. A worklet cannot be terminated, so it runs a **metered module** (D9), never the plain one |
| Metered module | Made at install for every package with an audio processor entry, by a static rewrite in Rust (`wasm-encoder`) that runs no guest code: one mutable `i64` global, exported to the bridge, holds the allowance; every function entry and loop header subtracts a fixed cost and traps with `unreachable` when it goes below zero. Before each quantum the worklet sets the allowance for that block deadline. A runaway therefore traps inside the quantum, the worklet catches it, plays the fallback and marks the stream failed, as on desktop (section 11.3). The rewrite is validated against `craft-wasm-1` like any module. Its speed cost is not measured |

**Synchronous host calls.** The guest must get an answer before the import returns, while the app's thread cannot
be blocked. The bridge picks one mechanism per page load:

| Order | Mechanism | Requirement | How |
|---:|---|---|---|
| 1 | `Atomics.wait` | `crossOriginIsolated` is true | The worker posts the host request with a `SharedArrayBuffer` sized for the reply and the fill spans, then blocks in `Atomics.wait` on its first word with the park deadline as timeout. The app thread serves the request through the same `HostCalls::serve`, writes the reply into the shared buffer and calls `Atomics.notify`. Only this control buffer is shared, never guest memory ([MDN: Atomics.wait](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Atomics/wait), [web.dev: cross-origin isolation](https://web.dev/articles/coop-coep)) |
| 2 | JavaScript Promise Integration | `WebAssembly.Suspending` exists | The import is wrapped as suspending and `craft_call` as promising. The import posts the request and awaits the reply message; the engine suspends the Wasm stack meanwhile ([V8: JSPI](https://v8.dev/blog/jspi)). Shipped in Chrome 137; status in Firefox and Safari is not verified |
| 3 | None | — | Entries whose phases make host calls bind as Not hosted (`HostCallsUnavailable`, section 2.4; D48), with the reason "this browser cannot pause a plugin while the app answers". Processors, shaders, Assets and views without host calls still run |

`Atomics.wait` is first because it needs no change to how the module is compiled or entered. On the app side
`serve` runs inside the pump, the only thread; `Later` replies are sent when their slot is fulfilled.

## 13. Determinism and reproducibility

| Path | Promise | Basis |
|---|---|---|
| Wasm on CPU, any runtime | Bit-exact: same module digest, request and inputs give the same bytes on every machine, OS, thread count, tile layout and instance age | Wasm arithmetic is specified exactly; relaxed SIMD and threads are off (profile `craft-wasm-1`). Target until benchmark 16 passes |
| Real-time audio | Bit-exact on desktop. Tolerance on web: peak difference ≤ −120 dBFS | The host sets flush-to-zero on desktop; a browser cannot |
| GPU shader | Tolerance: maximum absolute difference 1e-3, RMS 1e-4 per channel against the CPU reference | Drivers differ. Not measured |
| Native helper | No promise across machines. Same machine and build: the kind's own tolerance | The code is not ours |

| Topic | Rule |
|---|---|
| NaN | Wasm leaves NaN payload bits unspecified. No NaN leaves a call: float outputs must be finite (section 8.6), so payload bits never reach a comparison, a cache key or a file. Hot paths are not canonicalised |
| Differences the engine removes | No clock, random source, thread id or address is visible to a compute call. Buffers have fixed alignment. Tile order does not matter because instances keep nothing between calls (section 6.4), and the invariance tests prove it per plugin |
| What a project records | Every receipt has a `PathId`: runtime name and version, configuration, module digest, variant, and for GPU the adapter name and driver version. The kind stores it in the placement's semantic profile and in export records ([persistence.md](persistence.md)). Reopening on a different path is allowed and shown as "rendered with a different path", never silently equal. The compute cache keys on the class (bit-exact or tolerance), not on the machine |

## 14. Diagnostics

Every call returns a `Receipt`, success or failure: 200 bytes, built without allocation. A receipt is the per-call
record; a capture is a file that contains one (D50).

```rust
pub struct Receipt {
    pub call: CallId, pub path: PathId, pub entry: u16, pub phase: u16, pub instance: u64,
    pub fresh_instance: bool, pub queued: Duration, pub guest: Duration, pub host_calls: u32,
    pub host_time: Duration, pub parked: Duration, pub copied_in: u64, pub copied_out: u64, pub lent: u64,
    pub memory_high: u64, pub outcome: Outcome,
}
```

| Item | Rule |
|---|---|
| Capture | A `.crec` file ([tooling.md](tooling.md) section 7) is a capture: the call's receipt plus the request, input buffers and every host reply in order. The engine writes one when `EngineOptions.capture` names a folder and a filter. The replay runtime (section 12.2) runs from captures |
| Logs | A guest logs by appending to the log tail of its reply (4 KiB a call) or, in session code, through the `log.write` operation. The engine adds its own lines for failures. All lines go to the journal kept from `K/crates/plugin-host/src/journal.rs` (512 lines, 64 KiB, 4 KiB a line), now one journal per entry. Calls on the audio thread do not log; a kit thread reads their receipts |
| Crash capture | On a trap or panic the engine keeps: outcome, trap code, panic message and location, module digest, entry, phase, request bytes (up to 256 KiB), buffer layouts without contents, and on guarded the Wasm backtrace as function indexes and offsets. A trap on fast has no backtrace; under `EngineOptions.dev` the engine re-runs the call once on guarded to get one. Records stay in memory, 16 per entry, and are written to the store's `data/<plugin>/crashes/` only when the user chooses "Save report" |
| Counters | `K/crates/plugin-host/src/measure.rs::Counters`, kept and extended: calls, failures by code, instances created, reused and dropped, bytes copied in and out, bytes lent, compile time, cache hits and misses, queue wait by priority, park time, epoch ticks, memory in use and idle. `Engine::counters()` returns a snapshot. Tests assert on counters, never on timings |

## 15. Public Rust API of `craft-plugin-engine`

Everything L3 sees, plus `Describer`, which only `craft-ext` sees. Shown earlier and not repeated: `Staging`, `Finished`
(section 8.4); `HostCalls`, `Served`, `HostRequest`, `HostReply` (9.2); `Budget` (10.2); `Scope`, `Work`, `Priority`
(11.2); `Receipt` (14).

```rust
impl Engine {
    pub fn new(options: EngineOptions) -> Result<Engine, EngineError>;
    pub fn verify(&self, file: &Path) -> Result<Staged, PackageError>;
    pub fn open(&self, digest: Digest) -> Result<Package, PackageError>;
    pub fn prepare(&self, package: &Package, variant: &Variant, config: EngineConfig) -> Preparing;
    pub fn session(&self, module: &Module, authority: Authority, host: Arc<dyn HostCalls>) -> Session;
    pub fn pool(&self, module: &Module, authority: Authority) -> Pool;
    pub fn stream(&self, module: &Module, authority: Authority) -> Result<Stream, CallError>;
    pub fn job(&self, module: &Module, authority: Authority, host: Arc<dyn HostCalls>, call: SessionCall)
        -> Result<Job, Busy>;
    pub fn scope<'s, R>(&self, work: Work, body: impl FnOnce(&Scope<'s>) -> R) -> R;
    pub fn completions(&self) -> Completions;
    pub fn retire(&self, authority: Authority, reason: Retire) -> Retiring;
    pub fn reports(&self) -> Reports;
    pub fn counters(&self) -> Counters;
}
pub enum Report { Quarantined { authority: Authority, entry: u16 }, WorkerParked { package: Digest } }
pub struct EngineOptions {
    pub store: PathBuf, pub memory_total: u64, pub workers: Option<usize>, pub wake: Arc<dyn Fn() + Send + Sync>,
    pub runtimes: Vec<Arc<dyn Runtime>>, pub capture: Option<Capture>, pub dev: bool,
}
impl Preparing {
    pub fn poll(&self) -> Option<Result<Module, LoadError>>;
}
pub struct CallSpec {
    pub entry: u16, pub phase: u16, pub host_calls: bool, pub budget: Budget, pub inputs: Option<u128>,
    pub realtime: bool,
}
pub struct SessionCall {
    pub spec: CallSpec, pub request: Vec<u8>, pub buffers: Vec<Lend>, pub class: Class, pub token: u64,
}
pub enum Class { Ordered, Latest(u64) }
impl Session {
    pub fn send(&self, call: SessionCall) -> Result<CallId, Busy>;
    pub fn cancel(&self, call: CallId);
    pub fn swap(&self, module: &Module, migrate: Migrate) -> Result<(), CallError>;
}
pub struct Completion { pub token: u64, pub call: CallId, pub result: Result<Reply, CallError>, pub receipt: Receipt }
impl Pool {
    pub fn ready(&self) -> bool;
    pub fn checkout(&self, worker: &mut Worker) -> Result<Instance, CallError>;
    pub fn replace(&self, module: &Module);
}
impl Stream {
    pub fn arm(&mut self, spec: &CallSpec, block: BlockShape) -> Result<(), CallError>;
    pub fn process(&mut self, request: &[u8], input: &[u8], output: &mut [u8]) -> Result<Receipt, CallError>;
    pub fn overruns(&self) -> Overruns;
    pub fn disarm(&mut self);
}
impl Overruns {
    pub fn total(&self) -> u64;
}
impl Job { pub fn cancel(&self); }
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
pub enum DescribeError { Invalid(ValidationError), Trapped(TrapCode), HostCall, OverBudget, BadResult }
```

| Rule | Detail |
|---|---|
| Three ways to run code, one per context | `Session::send` (session, asynchronous, completion posted); `Instance::begin` then `Staging::run` (compute, synchronous on a worker); `Stream::process` (compute, pinned). `Engine::job` is a session call on its own instance. The engine configuration is a property of the `Module` |
| No guest internals | Nothing returns a guest pointer, a Wasmtime type or a raw `Region`. Buffers are borrowed slices with lifetimes |
| No L3 meaning | No function takes a kind, an app name, a document or a permission. `Authority` and `Arc<dyn HostCalls>` are the only things L3 passes down to stand for them. The store (install, remove, `store.json`) is in `craft-plugin-host` |
| Drop retires | Dropping `Session`, `Pool`, `Stream` or `Job` retires what it owns. `Retiring::wait(timeout)` reports when the last instance of an authority is gone |
| Reports | `Engine::reports` carries what the host must record: a quarantine, and a parked worker with the package digest (section 10.4). The host decides what follows |
| Build time only | `Describer` exists only with the `describe` feature, which only `craft-ext` enables (section 7.1). `describe` validates the module, instantiates it on guarded with every host call trapping, calls `craft_descriptor` once and returns the bytes. `craft-ext` maps `HostCall` to C0120, `OverBudget` to C0121 and `BadResult` to C0122; `pack` calls `describe` twice, each on a fresh instance, and compares the bytes |

## 16. Failure modes

In every row nothing the failed call wrote is published, and the failure has a receipt and a journal line.

| Failure | Detected by | Engine action | Instance | User sees | Retry |
|---|---|---|---|---|---|
| Trap or panic | Wasmtime trap, including stack overflow and `unreachable`; reply status 2 | `Trapped` with trap code, or `Panicked` with message and location; memo; count toward quarantine | Dropped | Failure badge where the entry is used; row in the Plugins window | Same inputs: no (memo). New inputs: yes |
| Timeout | Epoch deadline, watchdog, work sample | Stop ladder (section 10.5); `Timeout`; counted as a budget overrun | Dropped | "Stopped: took longer than …" with the limit | Yes; third in a row suspends |
| Out of memory, instance | Limiter refuses `memory.grow`; the guest returns an error or traps | `OutOfMemory` with the cap; memo | Dropped | "Needs more than 128 MiB" and the action to raise it | After a budget change |
| Out of memory, engine total | Admission (section 11.4) | Queue background work, else `OutOfMemory` | None made | "Not enough memory for plugins right now" | Yes, automatic for queued work |
| Bad output | Validation (section 8.6): size, structure, canary, non-finite value | `BadOutput` naming span and offset; memo | Dropped | Failure badge; the kind's fallback is drawn | Same inputs: no |
| Bad message | Decoder on a reply or host request; descriptor checks | `BadMessage` with field path. A bad host request is an `Error` reply to the guest; a bad reply fails the call | Kept for a bad host request, dropped for a bad reply | Row in the Plugins window | Yes |
| Missing module | `open` or `prepare`: member absent or digest mismatch | `Unavailable`; the entry binds as Not hosted; the package is marked damaged | None | "Plugin files are damaged. Reinstall" | After reinstall |
| Cache corruption | MAC mismatch, compatibility hash mismatch, `deserialize` error | Delete the artifact, recompile from the verified module, count `cache_rebuilt` | None affected | Nothing; a short `NotReady` | Automatic |
| Worker loss | A compute worker thread ends | Replace the worker; fail its task with `Internal`; re-queue the scope's untouched tasks | That worker's instance dropped | Nothing | Automatic |
| Parked worker | A fast call that touches no memory outlives its protection by 100 ms (section 10.4) | Park the worker at idle priority, replace it, re-queue untouched tasks, report `WorkerParked` | That worker's instance abandoned | The package turned off, with the reason and the idle core it costs until restart; on a second time, "Runs in guarded mode from now on" | User turns it on again; never fast after the second |
| Helper crash | Channel closed, process exit status ([native.md](native.md) section 4) | Fail in-flight calls with `Trapped`; reap; relaunch once | All in that helper | "Stopped unexpectedly"; second failure suspends | Once, automatic |

## 17. Test plan

All suites live in `craft-plugin-engine/tests` and run on Linux, macOS and Windows in CI. Hostile modules are
built by a Rust generator in the test crate (`wasm-encoder`), not checked in as binaries.

| Suite | Cases | Passes when |
|---|---|---|
| Hostile package | Every row of the archive rules (section 3.1): path escape, case collision, symlink, bomb, undeclared member, digest mismatch, oversize manifest, duplicate names. A crash injected at each step of install and removal; two processes installing the same package | `verify` refuses each with its own code and leaves nothing in the store; the store reopens consistent and no partial package folder is ever visible |
| Hostile module, static | Extra import, WASI import, start function, shared or 64-bit memory, missing or mistyped export, mistyped `craft_descriptor`, too many tables, relaxed SIMD, threads, exceptions, GC, tail calls, multi-memory; `externref` in a function type, a local, a global, a table, an element segment and an instruction | `prepare` refuses each before any code runs. A module using only the profile, `funcref` tables included, passes |
| Descriptor never called by a host | The `descriptor_tripwire` module of section 7.1 through verify, install, open, bind, prepare, instantiate, every phase, hot reload and retire, on Wasmtime fast and guarded and in the browser runtime; `craft-ext inspect` on its packed file; `describe_feature_is_tool_only` over the host, adapter and helper crates | Zero traps and no crate but `craft-ext` resolves the `describe` feature. Under `craft-ext build` the same module fails, which proves the tripwire is armed |
| Descriptor export at build time | A descriptor that makes a host call, loops past 1 s, grows past 64 MiB, returns a length past memory or past 1 MiB, returns bytes that do not decode, returns different bytes on its second run | C0120, C0121, C0121, C0122, C0122, C0122, C0430 in that order; nothing is written |
| Hostile module, dynamic | Overwrites the descriptor, lies in `reply_len`, writes outside its spans, returns an unknown status, `craft_alloc` returns 0 or an unaligned or overlapping block, host call with wrong `instance`, `call` or `sequence`, host call from a compute instance, re-entry attempt, 65th batch item | Each fails with the code in section 7.6, the instance is dropped, and the next call on a new instance succeeds |
| Limits | One case at each limit and one past it for every row of section 10.1 and every `Budget` field per shape. 100 instances growing in turn; idle trim; the admission ladder | At the limit passes; one past fails with the named code. The total never exceeds `memory_total` and the ladder runs in order |
| Decoder | Property tests: encode then decode is identity; every single-byte mutation and every truncation of a valid message is refused or decodes to a valid value; depth and length bombs | No panic, no allocation over the frame cap |
| Stopping | Infinite loop with and without memory access, deep recursion, allocation loop, a host call that never returns; on guarded, fast and helper; a runaway in the web audio worklet's metered module | Stopped inside the bounds of section 10.5; other plugins' calls finish; counters show one dropped instance. The register-only loop on fast parks one worker, the pool keeps its size, the package goes Off, and a second loop leaves it on guarded after a restart |
| Thread rule | A fast pool checked out from a thread the engine did not create | A compile-fail test (`trybuild`) shows it does not compile: `Pool::checkout` needs a `Worker` (section 5.4) |
| Audio budget | A stream that overruns its block by half the deadline three times in 10 s; one that runs past twice the deadline | The first is counted and suspended by policy without a trap; the second traps and plays the fallback |
| Cancellation | Cancel while queued, running, parked on the app, parked on the user; cancel twice; cancel after completion | Exactly one completion per call; no reply delivered after `Cancelled`; no leaked park |
| Deadlock | Model test of section 9.5 with `loom` on mailbox, park and pump; the lock-depth assertion build; an app thread that never pumps | No schedule blocks forever; every park ends by its deadline |
| Pool poisoning | A plugin that keeps a static counter; a plugin that corrupts its heap then traps; failure then immediate reuse attempt | The invariance check flags the first; a failed instance is never checked out again |
| Determinism | The same call across tile sizes 64 to 512, 1 to 16 workers, fresh and aged instances, shuffled order | Byte-equal outputs |
| Cross-runtime parity | The determinism corpus on Wasmtime fast, Wasmtime guarded, wasmi, Chromium, Firefox and WebKit (headless), and the native build of the same reference plugins in the helper | Byte-equal for Wasm paths; within the kind's tolerance for native |

Benchmarks guard the performance contract. They run on a quiet CI runner per OS against a stored baseline for
that runner. A regression of more than 10% fails the build.

| # | Benchmark | Limit | Measured on the research laptop |
|---:|---|---|---|
| 1 | Kernel suite, fast against native Rust | Median ≤ 1.15×, each ≤ 1.3× | 0.96 to 1.14× (P§2) |
| 2 | Kernel suite, guarded against native | ≤ 2.0× | 1.3 to 1.9× (P§2) |
| 3 | Host to guest call, empty | ≤ 100 ns | 30 ns (P§2.3) |
| 4 | Guest to host call, empty | ≤ 50 ns | 3.7 ns (P§2.3) |
| 5 | Load of a cached module | ≤ 1 ms | 0.14 ms (P§2.5) |
| 6 | New instance | ≤ 50 µs | 7.8 µs (P§2.5) |
| 7 | Copy counts for each row of section 8.7 | Exact, from counters | API 3: 2 copies and a clear, 38 ms a 4K frame |
| 8 | Fast stop qualification: 1,000 stuck calls that touch memory, with the app's crash reporter installed; one register-only loop | Every memory-touching call stopped within 1 ms; no crash; memory reusable. The loop parks one worker and the pool keeps its size | 57 to 66 µs, 4 runs, on one Linux x86-64 machine (P§8.3); the loop case not measured |
| 9 | Guarded stop; audio deadline trap | ≤ 11 ms; ≤ 3 ms | Not measured |
| 10 | Cancel of a 4K render on 8 workers | p95 ≤ 10 ms | Not measured |
| 11 | Output validation on a 256 × 256 `rgba32f` tile | ≤ 5% of a 2 ms call | Not measured |
| 12 | Host allocations per warm compute call | 0 | 0 in 100,000 calls (P§2.3) |
| 13 | Session host call answered by the kit; by the app | ≤ 5 µs; ≤ 1 frame + 1 ms | Not measured |
| 14 | Background compile of a 1 MiB module | ≤ 2 s on one thread | 675 ms for 539 KB (P§2.5) |
| 15 | Tiled against full-frame, four-pass glow at 4K | ≥ 1.5× faster | 2.2× (P§8.2) |
| 16 | Replay parity of the determinism corpus | Byte-equal on every Wasm runtime | Not measured |

## Open

| # | Question |
|---:|---|
| 1 | **Fast stop outside Linux.** D48 settles the policy: fast is enabled on a platform only after benchmark 8 passes there. Still unknown is whether macOS and Windows pass. If one fails, compute there runs guarded at 1.3 to 1.9× |
| 2 | **Cost of the finite scan.** Not measured. If it exceeds 5%, the fallback is a sampled scan in release with a full scan in `craft-ext test` |
| 3 | **Which Craft web builds are served cross-origin isolated?** D48 settles what happens without a blocking worker (session entries with host calls bind as not hosted); JSPI is confirmed in Chromium only. Each web app must state whether it is isolated |
| 4 | **Cost of the metered audio module.** D9 settles that web audio runs metered. The speed cost of the counters at function entries and loop headers is not measured |
| 5 | **64 MiB per span.** A 4K `rgba32f` frame is 127 MiB, so frame-mode kernels cannot run at 4K under the default. Raise the Processor span cap for kinds that declare frame mode, or keep those kinds tiled only? |
| 6 | **Wasm stack on the audio thread.** 256 KiB of guest stack runs on a thread the app created: each app's audio thread stack size must be checked |
| 7 | **Signal handlers.** Wasmtime's trap handling beside each app's crash reporter is untested on macOS and Windows |

## Spine change requests

All eight are decided and the spine carries each outcome.

| # | Request | Outcome |
|---:|---|---|
| 1 | Define "authority context" | Decided in D47: a package's session entries under one user profile share one session instance, and the gate checks each call against its entry. Defined once in section 6.2 |
| 2 | Compute instances are pooled or pinned | Decided in D9: pooled for pixel, geometry and value Processors, one pinned instance per audio placement (section 6.4) |
| 3 | `describe` is not a call | Decided in D1 and D40: no `describe` phase and no descriptor section; the `craft_descriptor` export runs only in `craft-ext` at build time (section 7.1) |
| 4 | Section 12, web row: wasmi is replay only | Applied in the spine's runtimes table ("wasmi is kept only for pinned replay checks"); no lead decision row was needed |
| 5 | Budget has five quantities | Decided in D48: memory, work time, elapsed time, output size, call count (section 10.2) |
| 6 | Session host calls on web are conditional | Decided in D48: they need a worker that can block; otherwise they bind as not hosted with a reason (section 12.3) |
| 7 | The fast configuration is per platform | Decided in D48, with D37 for its limits: enabled per platform after the stop qualifies; kit-owned workers only (sections 5.4, 10.4) |
| 8 | "The existing API 3 shape" is inexact | Applied in spine section 4 ("API 4 keeps API 3's alloc, free and call pattern"), with D40 adding the fifth export; no separate decision row |
