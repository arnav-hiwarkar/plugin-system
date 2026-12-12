# Isolation, installation and permissions for Craft plugins (independent design)

12 December 2026. [SDK](SDK.md) takes precedence for wire details. The capability names below illustrate policy. The selected ABI has no guest imports. For the selected ABI apply the same gate to every typed request and before publication. This is a design only; no repository was changed. It covers local `.craftplugin` validation and
installation, the Wasmtime permission model, native process isolation and platform limits, budgets, revocation,
race conformance, and safe test cases for 22 creative and productivity apps.

Inputs read: `plugins-home` RULES.md, STATUS.md (incl. the 2026-12-03 local-core decision), docs/NEXT-WORK.md,
LESSONS.md, docs/goals.md, docs/architecture.md, docs/BUGS.md, studies `runtime.md` and `distribution.md`,
D-SUITE §2 (profiles, web backend). For the earlier kit I read the `archive/pre-redesign-20261212` branch of
`plugins-craft-extensions`: `ext-store/src/package.rs`, `plugin-helper/src/sandbox/{linux,macos}.rs`,
`plugin-host/src/runtime/{wasm,helper,gate}.rs`, `plugin-host/src/lifecycle.rs`, `plugin-adapter/src/access.rs`,
`plugin-sdk/src/manifest.rs`. External facts come only from public official documentation (§15). I read no
proprietary SDKs or GPL code and did no vulnerability hunting. Every adversarial test below uses a synthetic
fixture built by our own Rust test builder.

---

## 0. Decisions at a glance

| # | Decision |
|---|---|
| D1 | A `.craftplugin` file becomes a **`VerifiedPackage`** through one pipeline: open, parse a strict ZIP subset, check names, stream with caps, digest, validate the manifest and modules, then commit to an immutable, content-addressed store. There is no other way to make a `VerifiedPackage`. |
| D2 | **Authority is per entry.** Each contribution (effect, panel, command, tool, task, hook, importer, exporter) declares its own capabilities and runs in **its own Wasmtime `Store` instance** with a message gate scoped to those capabilities. Never share mutable instance state across documents, profiles or grant generations. |
| D3 | **Consent is summarised per package per app.** One sheet per (app, package digest) lists the union of capabilities in that app's own words, grouped by capability with the entries that use each. Each entry's grant is its individually consented set intersected with its declaration. |
| D4 | **No plugin network, ever, in this design.** No network host function exists. Native helpers cannot create sockets. A **host** download happens only from an explicit user gesture (a non-cloneable `UserGesture` token) and feeds the same pipeline as a local file. No catalogue, no polling, no auto-update. |
| D5 | **Files only through handles.** Plugins never receive or create paths. A `FileHandle` is minted by the host from a picker gesture or from an explicitly authorized immutable asset snapshot. This closes S1–S3 (a File param planted with `document.write` can read any file; a FIFO hangs the render). |
| D6 | **Wasmtime as the sandbox:** epoch interruption with **one deadline per call across all phases**, a `ResourceLimiter` per store plus a global memory total, a bounded `max_wasm_stack`, no WASI, no threads, a static check at install that no imports or start section, and reply sizes bounded before copying. |
| D7 | **Native is `Unavailable` unless containment is proven on that machine.** The only constructor for a native runner is `ContainedHelper::prove()`, which runs a forbidden-operation self-probe inside the sandbox. The user cannot turn this off: no "unsandboxed" toggle, no helper-path environment override. No platform has passed. Linux is the first candidate. macOS and Windows stay `Unavailable` until §9.3/§9.4 are built and proven. |
| D8 | **Budgets are explicit typed values** (CPU deadline, memory, host-call bytes, edits, disk, tasks, instances), set by the app profile and scaled by call origin. Every budget failure is a typed error, never a hang or a silent pass. |
| D9 | **Revocation is a linearisation point.** Each grant binding has an `Authority` with a generation. After `revoke()` returns, no host call under the old generation succeeds, no document edit from it commits, and no frame it rendered enters a cache. Wasm stores trap at the next epoch check; native helpers are killed through their OS handle. |
| D10 | **Conformance is shared and deterministic.** One kit suite (package, wasm, native, budgets, revocation, races) runs against every app adapter. Tests drive epochs and clocks by hand and inject filesystem faults, so they check relations rather than timings (RULES 17). |

---

## 1. Constraints this design honours

- RULES 1–3: one kit, shared first; an app adapter holds only wiring. Everything below lives in the kit, except
  the per-app **profile tables** (capability wording, budget defaults, command classes), which are data in the
  adapter.
- RULES 11, 13, 14: Rust only; model the data first; wrong states unrepresentable; no comments (code sketches below
  carry none).
- RULES 16 and the owner decision of 2026-12-03: no plugin network; local `.craftplugin` install with capabilities;
  no distribution or management system. The trusted host download (D4) is the smallest addition that keeps this
  true: it is a file fetch the user starts, and its result is treated exactly like a file on disk.
- goals.md trade-off order: correct (every permission enforced as declared) before proven, capable, simple, fast.
  Past that, ease of use wins over extra restriction, and warnings handle third-party risk.
- RULES 15: our own names only. "Entry", "capability", "authority", "handle", "budget" and "containment" are
  generic terms.

### Out of scope, stated so nobody assumes it

- Defending against **same-user malware** that can already write the user's files (BUGS ST-22). The store is a
  consistency mechanism against that actor, not a security boundary. This design does tie verification to the
  bytes actually loaded (§4.6), so a tampered store file is refused at load time.
- Publisher identity or signing. Distribution is out of scope; a package's identity is its digest plus the name
  the user saw on the consent sheet.
- GPU-driver-level isolation. The WGSL path keeps the kit's loop guard and per-dispatch limits; a driver fault is
  a host-process risk listed in §10.

---

## 2. Threat model and trust boundaries

```
 user gesture ──► Host UI ──► Installer (untrusted bytes) ──► Store (immutable, by digest)
                                                    │
          App adapter (profile, document) ◄── Gate (per-entry authority, budgets, generation)
                                                    │
                     ┌──────────────────────────────┼──────────────────────────────┐
              Wasmtime Store per entry      Wasmtime Store per entry        Native helper process per entry
              (in process)                  (in process)                    (only if ContainedHelper::prove())
```

| Asset | Threat from a hostile or buggy plugin | Boundary that stops it |
|---|---|---|
| User files | Read or write outside what the user chose (S1–S3) | No path API; `FileHandle` minted by the host only; native Landlock read-only bundle, private data dir |
| The open document | Edits without consent; edits after revocation; half-applied batches | `DocEdit` capability per entry; edits commit only under the document lock after a generation check (§10) |
| Other plugins | Reading another entry's memory or grant | A separate `Store` per entry; native process per entry; no shared mutable host state across packages |
| The app process | Hang, OOM, stack overflow, crash | Epoch deadline, `ResourceLimiter`, global memory total, stack cap, traps poison only that instance; native out of process |
| The machine and network | Exfiltration, process spawn, IPC to other apps | No network or process host functions; native: seccomp allow-list, Landlock, no sockets, no exec |
| The install itself | Path traversal, zip bombs, parser differentials, symlinks, name collisions | Strict ZIP subset and name rules (§4), streaming caps, `create_new` under a directory handle |
| Consent integrity | A sheet approved for bytes A that installs bytes B; widened permissions on update | Consent bound to (app, digest, capability set); widening requires a new sheet (§6) |

---

## 3. Lessons from the archived kit and what each one changes

| Archived behaviour (`archive/pre-redesign-20261212`) | Lesson | This design |
|---|---|---|
| A File param path written with only `document.write` is read with `std::fs::read`, and a FIFO blocks the render (architecture.md, S1–S3) | Paths as plain data defeat any permission | D5: `FileHandle` only; regular-file, `O_NONBLOCK`, `O_NOFOLLOW` opens; size cap; one identity per handle |
| `AccessTable::access` ignores command params; `files.read` maps to `WriteFiles` | A permission table keyed only on command names is too coarse | Command classes are typed per parameter (§5.4); `FilesRead` and `FilesWrite` are separate classes |
| `Lifecycle::load_for_session` grants every requested permission with no consent | A dev path that skips consent becomes the real path | Dev loads use the same consent record, scoped to a dev profile with its own data dir (§6.4) |
| `RunMode::Unsandboxed` and `set_sandboxed` exist; `CRAFT_PLUGIN_HELPER` is honoured behind a feature (HLP-1) | Any off-switch for containment will be used | No off-switch (D7). The helper path is fixed next to the app executable and checked by digest |
| Linux seccomp is a **deny-list** with default `Allow`; the network namespace is optional (a warning) | Deny-lists miss new syscalls (e.g. `io_uring` was added by hand) | Default-deny **allow-list** with `KILL_PROCESS`; sockets are denied regardless of namespaces (§9.2) |
| macOS `apply` only closes descriptors; the profile is fed to `sandbox-exec` | The macOS profile language is not a supported public API (§9.3) | macOS native is `Unavailable` until a supported mechanism is proven |
| Parent death on macOS is a 250 ms poll inside the helper (RT-7) | A watchdog inside the fault domain is cooperative | Lifetime is enforced from outside: Linux `PR_SET_PDEATHSIG` set from the long-lived spawner thread plus a pidfd; Windows job kill-on-close |
| Each band/pass got a fresh deadline (RT-4, fixed); host callbacks and helper start are outside the deadline (RT-3, RT-5) | Deadlines must cover every phase | One `CallBudget` created at dispatch, threaded through queue, start, guest, host callbacks and I/O (§8) |
| Unbounded native CPU, memory, threads and disk (RT-6); wasm 3 GiB per instance with only a later global cap (RT-8) | Every resource needs an owner and a cap | A budget table with an enforcement point for each row (§8.2) |
| Linux shared memory without fixed extent (RT-10) | Shared mappings must be immutable in size | Start with bounded copy IPC. For shared output, seal extent first, then writes after removing writable mappings, then seal the seal set (§9.2) |
| The digest walker ignores symlinks instead of rejecting them; consumers reopen by path after verification (ST-10) | Verification must cover the bytes actually used | Reject non-regular entries at unpack; wasm bytes are hashed while read into memory; native libraries load from a sealed memfd of hashed bytes (§4.6) |
| Mutable plugin folders raced in three reviews (LESSONS) | Immutability by digest | Kept: the store is content-addressed; metadata is one atomically replaced file under one lock |
| CLI `enable` approved native-only bundles without a full-access decision (ST-9) | Several approval paths drift apart | One `Consent::approve` function; the CLI and the UI call it |
| Revocation and quarantine were cache-driven and could fail open (distribution study) | A failure to read policy must fail closed | Local revocation lives in the consent file; an unreadable file means "nothing enabled", shown as an error, never as an empty grant |

The archive's good parts carry over: ZIP caps and the `create_new` extraction (`package.rs`), the shared wasm
memory total and idle eviction (`wasm.rs`), Landlock with a hard requirement and `close_range`
(`sandbox/linux.rs`), the dedicated spawner thread (`launch.rs`), and digest-bound consent with installation IDs.

---

## 4. Package format and the validation pipeline

### 4.1 Types: the state machine of an install

```rust
pub struct UntrustedFile { path: PathBuf, origin: Origin }
pub enum Origin { LocalFile, HostDownload { url: Url, fetched_at: SystemTime } }

pub struct ParsedArchive { entries: Vec<ArchiveEntry>, source: UntrustedFile }
pub struct StagedTree { dir: OwnedDirFd, index: ContentIndex }
pub struct VerifiedPackage { digest: PackageDigest, manifest: Manifest, index: ContentIndex, origin: Origin }
pub struct InstalledPackage { digest: PackageDigest, root: StoreDir }

impl UntrustedFile { pub fn parse(self, limits: &PackageLimits) -> Result<ParsedArchive, PackageError>; }
impl ParsedArchive { pub fn stage(self, into: &StagingArea) -> Result<StagedTree, PackageError>; }
impl StagedTree { pub fn verify(self, kit: &KitVersion) -> Result<VerifiedPackage, PackageError>; }
impl Store { pub fn commit(&self, package: VerifiedPackage) -> Result<InstalledPackage, StoreError>; }
```

Each constructor is private to its module, so `VerifiedPackage` cannot be built except by `verify`, and
`InstalledPackage` only by `commit`. `PackageError` is one enum with one variant per rule below, so tests assert the
exact reason.

### 4.2 Container: a strict ZIP subset

The container stays ZIP because the archive kit and authors already use it, but readers accept only a subset that
has one interpretation:

- The central directory is authoritative. Every local header must agree with its central record on name, sizes,
  method and CRC. A mismatch is a parser differential and is refused.
- No bytes before the first local header and no trailing data past the end record. The archive comment is at most
  1 KiB. Single disk only. No encryption. Methods are `stored` or `deflate` only.
- ZIP64 is accepted only when the sizes need it and still fall within the limits.
- The UTF-8 name flag must be set, or the name must be pure ASCII.
- Unix external attributes, when present, must mark a regular file or a directory. Executable bits are ignored;
  extracted files are created read-only for the owner.
- Directory entries are optional and are never needed for extraction.

The PKWARE specification requires forward slashes and forbids drive letters and leading slashes in stored names
[APPNOTE §4.4.17.1]. We enforce that and the stricter rules in §4.3.

### 4.3 Entry names: portable, unique, boring

A name is split on `/` into components. Each component must:

- be valid UTF-8 in NFC form, 1–255 bytes, with no control characters;
- not be `.` or `..`, and not start with `/`;
- contain none of `\ : * ? " < > |` (`:` also blocks Windows alternate data streams [MS naming]);
- not end in a space or a period [MS naming];
- not be a Windows reserved device name in any case and with any extension (`CON`, `PRN`, `AUX`, `NUL`,
  `COM1`–`COM9`, `LPT1`–`LPT9` and their superscript-digit variants; `NUL.txt` counts as `NUL`) [MS naming].

Paths have a depth of at most 16. After Unicode case folding and NFC, every full path must be unique in the
archive. This blocks `A.wasm` against `a.wasm` and NFC against NFD collisions, which would silently overwrite
each other on case-insensitive or normalising filesystems. Duplicate raw names are refused.

### 4.4 Limits while streaming

| Limit | Default | Reason |
|---|---|---|
| Archive size | 512 MiB | Kept from the archive kit |
| Entries | 4,096 | Kept |
| Unpacked total | 1 GiB | LUT and asset packs; the profile may lower it |
| Single entry | 256 MiB | |
| Compression ratio per entry | ≤ 200:1 once past 1 MiB unpacked | Zip-bomb shape, counted while streaming, not from headers |
| Manifest | 64 KiB | |
| Wasm module | 64 MiB | |

Decompressed bytes are counted as they stream. Declared sizes are never trusted: an entry that inflates past its
declared size, or past a cap, aborts the stage.

### 4.5 Staging and commit

1. `StagingArea` is a host-private directory. Each install gets a fresh randomly named directory, opened once as an
   `OwnedDirFd`.
2. Every file is created relative to that directory handle, with `create_new`, no symlink following and beneath-only
   resolution. On Linux this is `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS` [openat2]; elsewhere it
   uses component-wise `openat` with `O_NOFOLLOW` [open(2)]. Nothing is ever joined into an absolute path
   string. This is the class of race that CVE-2022-21658 showed in `remove_dir_all` [Rust CVE].
3. While writing, compute SHA-256 per file and build `ContentIndex = sorted [(path, len, sha256)]`.
   `PackageDigest = SHA-256("craftplugin/1\0" || canonical(ContentIndex))`. The host computes the digest; the
   package does not declare it.
4. `verify` (manifest and modules, §4.7) runs on the staged tree, reading through the same directory handle.
5. `Store::commit` takes the store's exclusive lock, fsyncs, renames the staged directory to `store/<digest>/`
   (a no-op success if it already exists with an identical index), fsyncs the parent, then rewrites the single
   metadata file (temp, fsync, rename, directory fsync). A crash at any step leaves either the old state or the new
   state plus a reclaimable orphan (tested by fault injection, §12.6).
6. The original `.craftplugin` is never modified or moved.

### 4.6 Tie verification to the bytes actually used

- **Wasm:** the loader reads the module once into memory through the store directory handle, hashes it while
  reading, compares the hash with the index, and compiles from that buffer. A precompiled-module cache (Wasmtime
  `Module::deserialize` trusts its input) stays in a host-private directory, keyed by (module sha256, Wasmtime
  version, engine config hash). A cache miss or mismatch recompiles from the verified bytes.
- **Data files** (LUTs, presets, fonts): served through the gate as bytes from a verified read, never as paths.
- **Native libraries (Linux):** the host copies the verified bytes into a memfd, seals it (`F_SEAL_WRITE`,
  `F_SEAL_SHRINK`, `F_SEAL_GROW`, `F_SEAL_SEAL`) [memfd_create], passes the descriptor to the helper, and the
  helper loads it through its `/proc/self/fd/N` name. The loaded bytes are exactly the hashed bytes. Whether that
  path resolves under the Landlock ruleset without granting wider `/proc` access is not yet proven. The `prove()`
  probe (§9.1) must load through it. If it cannot, the fallback is a read-only Landlock rule on the single verified
  store file. The library must never load before the sandbox is applied, because loading runs plugin
  constructors.

### 4.7 Manifest and module validation

- Use the exact [static manifest](SDK.md). Bound sizes and nesting, reject duplicate keys and unknown critical formats. Verify every referenced regular file. Validate all code statically against the format's allowed feature set. Reject any import, start section, thread, shared memory or invalid interface, even for a disabled entry. Validate the single bounded memory32, declared table limits and exact exported signatures. Do not instantiate at install.
- Bind required operations and runtime features per entry. Valid code using an allowed feature missing on this machine is unavailable here. Compatible siblings stay eligible.
- **Native static checks:** the file is a shared library for the declared target; on Linux, an ELF with no
  `PT_INTERP`. Nothing deeper is claimed. Containment (§9) is the control, not inspection.
- **Profile fit per app** (D-SUITE R3): computed when the app opens the package, not at install. A package can be
  installed once and fit some apps and not others.

### 4.8 Trusted host download (explicit gesture only)

```rust
pub struct UserGesture { _private: (), at: Instant }
impl HostDownloader {
    pub fn fetch(&self, url: Url, gesture: UserGesture) -> Result<UntrustedFile, DownloadError>;
}
```

- `UserGesture` is minted only by the app's UI layer, in the handler for a real click or key on a host-drawn
  "Download plugin" control, after the user typed, pasted or dropped the URL. It is neither `Clone` nor `Send`
  across a plugin boundary; no plugin host call can produce one.
- `https` only; no cookies or credentials; validate every destination and resolved address, including redirects, against the public HTTPS policy, with a maximum of five redirects. Reject credentials, local or private endpoints, rebinding and ambient authentication at connection time. If enforcement is unavailable, offer file import only. For approved destinations; the 512 MiB cap is enforced while
  streaming; written to a fresh file in the staging area.
- The result is an `UntrustedFile { origin: HostDownload }` and goes through §4.1 unchanged. The origin is shown on
  the consent sheet ("Downloaded from example.org on 12 Dec") but grants no trust.
- No retries in the background, no update checks, no index or catalogue. Plugins have no way to reach this code.

---

## 5. Authority model: least authority per entry

### 5.1 Why per entry

A package such as "Tracker" ships an effect (renders on worker threads), a panel (interactive), and a command
that writes keyframes. Under a package-wide grant the render path could edit the document, and the panel could
read any layer pixels. Per-entry authority keeps each part to what it needs, and a separate instance keeps them
from sharing memory to launder authority.

### 5.2 Capability vocabulary (kit, typed)

```rust
pub enum Capability {
    ReadDocument(ReadScope),
    EditDocument,
    ReadPixels(PixelScope),
    OpenFiles,
    SaveFiles,
    Clipboard(ClipboardUse),
    Gpu,
    Panels,
    ViewerTools,
    BackgroundTasks,
    LargeMemory,
}
pub enum ReadScope { Selection, ActiveDocument }
pub enum PixelScope { OwnInputs, OtherLayers, OtherFrames }
pub enum ClipboardUse { ReadOnGesture, WriteOnGesture }
```

Entries receive declared inputs. Pure transforms get immutable resources, parameters, seed and clock as explicit values. Interactive entries may use separately authorized quota-bound private storage.

**Absent by construction:** network, processes, environment variables, wall-clock time in render, raw paths, IPC,
and other plugins' data. There is no `Capability` variant for them, so no manifest can ask for them.

### 5.3 Effective grant

```
effective(entry, app) = entry.declared
                      ∩ consent(profile, app, installation, digest, entry, execution_class).granted
                      ∩ invocation.resources_and_scope
                      ∩ profile(app).offers
                      ∩ origin_rules(entry.kind)
```

`origin_rules` is fixed in the kit:

| Entry kind | Origin | Allowed at most |
|---|---|---|
| effect, transition, generator | render (worker thread, pure) | `ReadPixels`, `Gpu`, read-only data files, `LargeMemory`. Never edits, clipboard, panels or file handles opened at render time (handles come only as File params bound before render) |
| command, viewer tool, panel | interactive (gesture-bound) | everything in §5.2 |
| task | background | `ReadDocument`, `EditDocument` through a commit (§10.3), `OpenFiles` / `SaveFiles` from handles passed in at start |
| hook (before save or export) | hook | `ReadDocument`, veto with a reason, no edits. Own instance (K3), so a save never waits behind a parked form |
| importer, exporter | io | the one handle the host passes; `ReadDocument` for exporters, an edit commit for importers |

The gate holds an `EntryAuthority { entry, effective: CapSet, authority: Arc<Authority> }`. The message gate checks resolved effects under that exact binding (§7.3).

### 5.4 Commands the plugin may invoke in the app

This replaces `AccessTable`'s name-only rows. Each app command a plugin may call is registered with a typed
parameter schema, and each parameter that names something outside the document is a typed handle, never text:

```rust
pub struct AppCommand { name: &'static str, class: CommandClass, params: &'static [ParamSpec] }
pub enum CommandClass { Query, EditDocument, OpenFiles, SaveFiles, Refused }
pub enum ParamSpec { Value(ValueKind), File(FileUse), Node(NodeKind) }
```

The needed capability is the join of the class and the parameter uses: a `File(FileUse::Read)` parameter needs
`OpenFiles` even inside an `EditDocument` command. Unknown commands are refused. `RunsCode` and `OpensApps` from
the archive become `Refused`, with no path to enable them.

### 5.5 Files and saved assets

A host gesture or an existing authorized asset lease can mint a new read handle. A project list, locator, filename, preset, digest or document edit cannot grant access. Resolve the approved input beneath its authorized root through an OS-specific broker. Open nonblocking and no-follow, validate the actual object as a regular file, and reject device or stream inputs. Copy bounded bytes under cancellation into immutable storage while hashing those exact bytes. Do not hash one open and render another. Reject inconsistent reads when the original changes during capture.

The content digest is mandatory. Reimport, refresh or relink creates a new verified snapshot, even for identical size and timestamp. Existing jobs finish against the earlier snapshot unless revoked. A project saves logical asset identity and a relink hint. On reopen, use authorized managed content or ask to relink. The renderer sees the already bound bytes only. No disk I/O in parameter evaluation.

For output use a destination-specific, write-only staging handle. The host verifies the chosen destination and replacement policy and publishes under the commit protocol. Keep each staged output separate. Unknown durability is a distinct outcome. No arbitrary deletion or rollback of another process's files. A handle expires on generation change, job completion or scope loss.

## 6. Consent: summarised per package per app

### 6.1 The sheet

One sheet per (app, package digest), shown when the user enables the package in that app:

- the plugin's name, version and origin line (local file, or host download from a URL);
- capabilities grouped and worded **by the app's profile**: "Read your messages" in MailCraft and "Read the open
  composition" in EffectCraft both map to `ReadDocument(ActiveDocument)`. Mail, notes and documents get stronger
  wording than pixels;
- under each capability, the entries that use it ("3 effects, 1 panel"), with the author's reason if one was given;
- a list of entries the app cannot run (missing profile, or native `Unavailable` here) and why;
- selectable compatible entries, required rights for each, optional scopes off by default and explicit cancel. Disabling a required right disables just that entry. A sibling sharing the same right gets no grant by implication.

### 6.2 Record

One installation can have many approvals. Key each by profile, app, installation, package digest, entry and execution class. Store its allowed scopes and generation. A host sheet token binds all displayed choices, the resolved operation set and active policy revision. Consume it once under the store lock after verifying that none changed. A changed sheet is stale. An unselected or incompatible entry stays disabled.

### 6.3 Updates, downgrades, entry toggles

A new digest starts disabled even with fewer permissions. Stage it beside the old version. Recheck all bindings on any profile change. An update never rewrites pins on existing instances. A user may choose a previously approved digest only under current policy. Disabling an entry revokes its grants and all dependent work, leaving unrelated bindings untouched.

### 6.4 Development loads

Use a separate development profile with identical enforcement. No auto-approval or execution flag grants permission. Automated proofs can supply only fixture-specific grants in a private, disposable test host.

## 7. Wasm runtime (Wasmtime)

### 7.1 Engine configuration (one engine per process)

| Setting | Value | Why |
|---|---|---|
| `epoch_interruption(true)` | on | Wasmtime describes it as faster than fuel (up to 2–3×) and suited to deadlines [Config] |
| `consume_fuel` | off in production; on in the conformance "determinism" job only | Fuel is for deterministic interruption [Config] |
| `max_wasm_stack` | 1 MiB; host worker threads get 8 MiB | The wasm stack cap does not protect the host thread's own stack [Config] |
| `wasm_threads` | off | No shared memory between instances |
| SIMD, relaxed SIMD | negotiate SIMD, disable relaxed SIMD for the portable profile | Avoid target-specific differences |
| WASI | not linked | No ambient file, clock or environment access |
| Allocator | fresh bounded instances first. Trial pooling with global instance, memory and size limits after measurement | Caps total slots and per-memory size in one place [Pooling] |

The epoch clock thread increments at 10 ms (5× finer than the archive's 50 ms). It is the only timer; tests use a
manual `Clock` that calls `increment_epoch` directly (§12).

### 7.2 One store per entry instance

- `Store<EntryState>` holds the `EntryAuthority`, a `Limiter` (per-store memory and table caps, plus a reservation
  against the global total, as in the archive), the current `CallBudget`, and the generation it was created under.
- Render entries may have up to the admitted worker count in fresh instances. Interactive, task and hook entries have one instance
  each. Instances are never shared across entries, packages or apps.
- A trap, budget failure or host-call violation **poisons** the instance: it is dropped, never reused, and the
  failure is recorded in the per-entry failure memo. Three poisonings in a run quarantine the entry for that app
  session.

### 7.3 No guest imports

One binding per entry instance. Let a guest yield a typed request by returning from dispatch. The host validates entry identity from its own invocation record, never from a field asserted by the guest. Reject requests outside the entry's admitted operation set, privileges, generation and phase. Render and audio runs cannot yield service requests. Separate mutable storage and memory even when the same module implements several entries.

### 7.4 Host service discipline

Bounds-check all offsets and lengths against current memory and budget before copying. Keep no borrow over guest execution. Charge input, output, turns and host work. Perform blocking work off the guest and UI threads under separate cancellable accounting. Resume only a live invocation with its matching ticket. After timeout or cancellation, isolate and discard late results and keep resource reservations charged until reclamation. Cap abandoned jobs to prevent worker exhaustion.

### 7.5 Interrupting a guest

`set_epoch_deadline` sets the next check point, and `epoch_deadline_callback` decides at each check [Store]:

```rust
fn on_epoch(state: &mut EntryState) -> Result<UpdateDeadline, Trap> {
    match (state.authority.live(), state.budget.remaining()) {
        (false, _) => Err(Trap::Revoked),
        (true, Remaining::None) => Err(Trap::OutOfTime),
        (true, Remaining::Some(ticks)) => Ok(UpdateDeadline::Continue(ticks.min(MAX_SLICE))),
    }
}
```

Cancellation (the user scrubbed away, export cancelled) uses the same path through a cancel flag in
`CallBudget`.

---

## 8. Budgets

### 8.1 One budget per call, across every phase

```rust
pub struct CallBudget { deadline: Deadline, bytes: ByteMeter, host_calls: Counter, edits: Counter, cancel: CancelFlag }
```

A `CallBudget` is created at dispatch and passed by reference through the queue wait (counted), helper start
(native), guest execution, host callbacks and host I/O. No phase creates a fresh deadline. This closes RT-3, RT-4
and RT-5 by construction: there is no constructor except at dispatch.

### 8.2 Budget table

Profile defaults are scaled by origin. "Interactive" means preview, panels and commands; "export" means final
render and file export.

| Resource | Scope | Interactive | Export | Enforced by | On breach |
|---|---|---|---|---|---|
| Wall time per call | call | 250 ms render, 2 s command | 60 s | epoch callback; host I/O deadline; native kill | `OutOfTime`; render shows the placeholder frame |
| Linear memory | instance | 1 GiB (3 GiB with `LargeMemory`) | same | `ResourceLimiter::memory_growing` [Limiter] | `memory.grow` returns −1; guest handles it or traps |
| Wasm memory total | process | min(4 GiB, 25 % of RAM) | same | shared `MemoryTotal`; idle instances kept only while ≤ half | grow refused; idle instances evicted first |
| Tables | instance | 4 tables, 65,536 elements | same | limiter | trap |
| Host-call bytes | call | 256 MiB in plus out | 1 GiB | `ByteMeter` before copy | `BudgetExceeded::Bytes` |
| Host calls | call | 100,000 | 1,000,000 | `Counter` | `BudgetExceeded::Calls` |
| Document edits | batch | 10,000 ops, 64 MiB | n/a | edit batch builder | batch refused whole |
| Plugin data stored | package per app | 1 GiB, 10,000 files | same | data-handle writes count bytes | `QuotaExceeded` |
| Project data | value / plugin | 16 MiB / 256 MiB (kit today) | same | gate | refused |
| Concurrent tasks | package | 2 | 2 | task slots | queued |
| Instances | entry | ≤ worker threads | same | pool | queued |
| Native memory | helper | 1 GiB | 3 GiB | `RLIMIT_AS`; cgroup `memory.max` when delegated; job memory limit on Windows | process killed, entry poisoned |
| Native threads | helper | 32 | 32 | cgroup `pids.max` when delegated; otherwise a host-side thread-count watchdog | killed |
| Native files | helper | 64 descriptors, 1 GiB file size | same | `RLIMIT_NOFILE`, `RLIMIT_FSIZE`, `RLIMIT_CORE = 0` [setrlimit] | `EMFILE`, `EFBIG` / killed |

Budgets are a typed `Budgets` value in the app profile. Authors cannot raise them; `LargeMemory` is the one
consented escalation.

---

## 9. Native plugins: process isolation and platform limits

### 9.1 Availability is a proof, not a flag

```rust
pub enum NativeSupport { Unavailable(Unavailable), Contained(ContainedHelper) }
pub enum Unavailable { PlatformNotBuilt, KernelFeatureMissing(&'static str), ProbeFailed(ProbeReport), HelperDigestMismatch }

impl ContainedHelper {
    pub fn prove(helper: &HelperBinary, platform: &PlatformSandbox) -> NativeSupport;
}
```

- `prove()` starts the helper with the full sandbox and loads the **containment probe**, a native library built
  by the kit and shipped beside the helper (digest-pinned). The probe attempts every forbidden operation in §12.3
  and reports each result. Only "all denied, budgets enforced, parent-death works" yields `Contained`.
- The result is cached per (helper digest, kernel or OS build) for the app session and re-proven at the next start.
- Entries whose only module is native show "Unavailable on this computer: <reason>". If a wasm fallback exists, it
  runs instead. There is no override.
- One helper process per native entry instance. Entries never share a process, so per-entry authority holds at the
  OS level too.
- The helper binary path is fixed next to the app executable, and its SHA-256 is compiled into the host.
  `CRAFT_PLUGIN_HELPER` and the `helper-override` feature are deleted (HLP-1).

### 9.2 Linux (the first platform that can be `Contained`)

Applied in the helper before any plugin byte is loaded, in this order:

1. `close_range(3, ~0)`; an empty environment; working directory set to the private data directory.
2. `prctl(PR_SET_NO_NEW_PRIVS, 1)`, which seccomp and unprivileged Landlock require [seccomp, Landlock].
3. `setrlimit` for `AS`, `NOFILE`, `FSIZE` and `CORE = 0` [setrlimit]. If the app runs in a delegated cgroup v2
   subtree, the host also places the helper in a child cgroup with `memory.max` and `pids.max` [cgroup-v2].
4. **Landlock**, a hard requirement: the read-only package directory (or no filesystem access when the library
   comes from a sealed memfd), read-write private data without `Execute`, `Make*` or `IoctlDev`, and read-only
   `/lib*` and `/usr/lib*` plus `ld.so.cache`. Handle the newest ABI the kernel offers and require at least ABI 3
   (truncate). Where ABI ≥ 4, deny all TCP bind and connect; where ABI ≥ 6, scope abstract Unix sockets and
   signals [Landlock]. Landlock's own guidance is best-effort; we choose hard failure, because a weaker ruleset
   means `Unavailable`, not a warning.
5. **seccomp, default deny:** an allow-list of the syscalls the probe and reference plugins need (memory, futex,
   `read`/`write`/`pread`/`pwrite` on held fds, `openat` within Landlock, clock, thread `clone` with
   `CLONE_THREAD` only, `exit`, signals to own threads). Everything else returns `KILL_PROCESS` [seccomp].
   `socket`, `socketpair`, `io_uring_*`, `execve*`, `ptrace`, `process_vm_*`, `bpf`, `perf_event_open`,
   `userfaultfd`, `mount`, `unshare` and `setns` are thereby absent. An unprivileged user namespace with a fresh
   network namespace is added when available, as extra defence, never as a requirement.
6. Lifetime: the host spawns helpers from one long-lived spawner thread, because `PR_SET_PDEATHSIG` fires when the
   creating **thread** exits, not the process [PDEATHSIG]. The host also holds a pidfd and kills through it on
   revoke or drop.
7. Begin with length-bounded copies over broker IPC. For a future shared output, fix the extent first. Relinquish every writable mapping, apply and verify the write seal, then prohibit further seals. Failure discards the output. Inputs are immutable before handoff. Never publish an externally mutable mapping.
8. Concurrency: native ABI entry is serial per instance unless the library exports the concurrent-render marker
   (RT-12).
9. A crash or kill discards the call's output in full; the target buffer is host-owned and committed only on
   success (RT-6).

### 9.3 macOS: `Unavailable` until a supported mechanism is proven

- The archive used `sandbox-exec` with an SBPL profile. Apple engineers state that `<sandbox.h>` is deprecated and
  that, with no supported SBPL, the API is effectively unusable for third parties [Apple forums 777509]. We do not
  build product containment on it.
- The supported route is **App Sandbox**: a helper tool signed with `com.apple.security.app-sandbox` and
  `com.apple.security.inherit` runs inside its parent's sandbox [Apple helper tool]. That requires the parent app
  to be sandboxed, and the helper then gets no less authority than the app. Neither gives per-plugin least
  authority, and both depend on signing, which the owner has deferred.
- The candidate to evaluate: a separately signed helper with only `com.apple.security.app-sandbox` (its own
  container, no file entitlements), launched by a non-sandboxed app, talking over inherited descriptors. It must
  pass the same probe. Search results also mention an Endpoint Security mechanism in macOS 27 for sandboxing child
  processes. I could not confirm it from official documentation, so it is listed as a question, not a plan.
- Lifetime: the helper must die with the app without an in-process poll. The host holds the helper's stdin pipe;
  EOF is observed by a kqueue `EVFILT_PROC`/`NOTE_EXIT` watch on the parent **plus** a host-side kill on revoke.
  This still runs inside the helper, so the probe must show that an abruptly killed parent leaves no running helper
  within a bound measured on CI (a relation: "no helper after the parent's exit is observed", not a sleep).
- Until all of this passes: `NativeSupport::Unavailable(PlatformNotBuilt)` on macOS.

### 9.4 Windows: buildable from documented APIs, `Unavailable` until proven

- **AppContainer** (preferably less-privileged AppContainer) gives credential, device, file, network, process and
  window isolation, and has file access only to granted objects [AppContainer]. Grant the package directory
  read-only and the data directory read-write by ACL for the container SID; grant no network capabilities.
- **Job object** per helper: `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` (lifetime tied to the host's handle),
  `JOB_OBJECT_LIMIT_PROCESS_MEMORY` and `JOB_OBJECT_LIMIT_JOB_MEMORY`, and `JOB_OBJECT_LIMIT_ACTIVE_PROCESS = 1`
  so the helper cannot start children [Job objects].
- Process mitigation policies (no child processes, block non-Microsoft-signed DLLs except the plugin) are to be
  evaluated during the build, and must pass the same probe.
- Until then: `Unavailable(PlatformNotBuilt)`.

### 9.5 Web builds

Check web support at each pinned app revision. The older D-SUITE count predates the FigCraft change. The proposed kit uses the interpreter backend in a Web
Worker, and the browser is the isolation boundary. Native is always `Unavailable`. The authority model, budgets
(fuel slices instead of epochs) and revocation contract are the same, and the conformance suite runs on the
interpreter backend too.

### 9.6 Platform limit summary

| Guarantee | Linux | macOS | Windows | Web |
|---|---|---|---|---|
| Wasm in-process sandbox | yes | yes | yes | interpreter in a Worker |
| Native file confinement | Landlock (hard) | not yet | AppContainer (to build) | n/a |
| Native no network | seccomp + Landlock ≥ 4 | not yet | AppContainer, no capability | n/a |
| Native no exec or children | seccomp | not yet | job active-process = 1 | n/a |
| Native memory cap | `RLIMIT_AS` (+ cgroup) | not yet | job memory | n/a |
| Native thread cap | cgroup `pids.max` if delegated, else watchdog | not yet | job (processes only); threads by watchdog | n/a |
| Lifetime tied to the app | PDEATHSIG from the spawner thread + pidfd | not yet | kill-on-job-close | Worker terminate |
| Native available at first release | **no** | **no** | **no** | **no** |

---

## 10. Revocation

### 10.1 Events

The user disables the package or an entry; uninstall from this app; consent withdrawn; update rebinding (old
digest retired); quarantine after repeated poisoning; profile change on app update; native containment re-proof
failing.

### 10.2 Authority and generation

One coordinator orders revocation against accepted effects. The grant generation lives in the same serial ordering domain as the final authorization check and publication. A cheap atomic read can cancel work early. It never authorizes a commit by itself.

1. Precompute output, reserve a bounded receipt and stage mutations without any external visibility. Serialize the final generation check and the publication decision together. Include document, cache, delivered output and staged sink commitments. In a multi-process profile use an authoritative shared coordinator or OS-backed transaction. Notifications alone cannot enforce the order.
2. Revocation enters the same coordinator, changes the generation, blocks new admissions, detaches handles and invalidates visibility of old cache roots. **That transition is the cut-off.** Either the entire accepted change precedes it, or the old proposal fails. The UI shows Stopping.
3. Outside the critical section cancel jobs, interrupt stores, retire panels and streams, invalidate the old lookup generation, and terminate and reap helpers. Audio adopts a prepared replacement at a safe block boundary. Drop any late results, including GPU completions. Already authorized external effects retain their receipts, including unknown outcomes. Never retry or describe an uncertain publication as undone.
4. Report Disabled only when retirement is confirmed. A helper that cannot be reaped leaves a visible containment failure. No waits for guest code, long file work or worker shutdown while holding the publication lock.

### 10.3 Contract (tested as properties in §12.5)

- **P1:** after `revoke()` returns, no host call carrying the old generation returns `Ok`.
- **P2:** an edit batch from a revoked entry is either wholly committed before the generation transition or not at all.
- **P3:** no frame rendered under a revoked generation is in any cache after `revoke()` returns.
- **P4:** after `revoke()` returns, no native helper of that authority is running.
- **P5:** revoking one entry or package never changes another package's results.

---

## 11. Per-app profiles for 22 apps

Use the [22 catalog entries](coverage.md). Each app supplies one `Profile` value.

```rust
pub struct Profile {
    app: AppId,
    offers: CapSet,
    wording: fn(Capability) -> ConsentText,
    budgets: Budgets,
    commands: &'static [AppCommand],
    sensitivity: Sensitivity,
}
pub enum Sensitivity { Media, Documents, Personal }
```

| Family | Apps | Notable capabilities | Sensitivity |
|---|---|---|---|
| Motion and video | effectcraft, filmcraft, anicraft | `ReadPixels(OtherFrames)`, `Gpu`, tasks, export hooks | Media |
| Raster and materials | photocraft, lightcraft, texturecraft, materialcraft | `ReadPixels`, `Gpu`, `LargeMemory` | Media |
| Vector and layout | vectorcraft, designcraft, figcraft, stencilcraft, deckcraft, pdfcraft | `EditDocument`, importers and exporters | Documents |
| Audio | soundcraft, loopcraft | real-time audio profile, strict per-buffer deadline | Media |
| 3D and CAD | cadcraft, solidcraft | geometry profile, `LargeMemory` | Documents |
| Productivity and text | wordcraft, notecraft, gridcraft | `ReadDocument`, `EditDocument` | Documents |
| Authoring | craft-anything | Read an approved evidence projection, propose files | Documents |
| Personal data | mailcraft | `ReadDocument` worded as "read your mail"; `SaveFiles` disabled by default | Personal |

`Sensitivity::Personal` adds a second line to the consent sheet. It also forbids combining `ReadDocument` with
`SaveFiles` in one entry, so a single entry cannot read mail and write it out; the read and the write must be
separate entries, each visible on the sheet. This is a small rule that makes exfiltration through a picked file
visible to the user, without a network to exfiltrate over.

---

## 12. Conformance suite and safe test cases

All fixtures are produced by a kit test builder (`craft_plugin_testkit::package::Builder`) that writes ZIP bytes
directly, so malformed shapes exist only as tests. The suite is one generic harness,
`conformance::run::<A: AppAdapter>()`, so every app adapter runs the same cases. Tests assert typed errors and
relations. Time comes from a manual `Clock` and manual epoch increments; filesystem faults come from a
`FaultyFs` with failpoints. No test sleeps.

### 12.1 Package validation (each yields one named `PackageError`)

| Case | Fixture | Expected |
|---|---|---|
| Parent traversal | entry `../x` and `a/../../x` | `UnsafeName(ParentComponent)` |
| Absolute or drive path | `/etc/x`, `C:/x`, `\\server\x` | `UnsafeName(Absolute)` |
| Backslash | `a\b.wasm` | `UnsafeName(Backslash)` |
| Reserved device name | `NUL.txt`, `com1`, `LPT9.lut`, superscript `COM¹` | `UnsafeName(Reserved)` |
| Trailing dot or space | `a.`, `b ` | `UnsafeName(Trailing)` |
| Stream colon | `a.wasm:x` | `UnsafeName(Colon)` |
| Case collision | `A.wasm` and `a.wasm` | `Collision` |
| Normalisation collision | NFC `é` and NFD `e◌́` | `Collision` |
| Duplicate raw name | `x` twice | `Duplicate` |
| Symlink entry | Unix mode `S_IFLNK` | `NotRegular` |
| Device or FIFO mode | `S_IFIFO`, `S_IFCHR` | `NotRegular` |
| Local and central disagree | name or size differs | `HeaderMismatch` |
| Prefix or trailing bytes | bytes before the first header, after the end record | `Framing` |
| Encrypted entry | flag bit 0 | `Unsupported(Encryption)` |
| Unknown method | method 12 | `Unsupported(Method)` |
| Inflates past declared size | small header, large stream | `SizeLie` |
| Ratio bomb | 1 GiB of zeros in 1 MiB | `Ratio` |
| Too many entries | 4,097 | `TooManyEntries` |
| Over the total | sum > 1 GiB | `TooLarge` |
| Manifest unknown field | `"netwrk": true` | `Manifest(UnknownField)` |
| Manifest asks for network | `"capabilities": ["network"]` | `Manifest(UnknownCapability)` |
| Missing module | entry references absent `x.wasm` | `MissingFile` |
| Undeclared import | module imports `craft.clipboard_read`, no entry declares `Clipboard` | `UndeclaredImport` |
| Threads feature | module uses shared memory | `Module(Feature)` |
| Newer API | `api: "craft.turn/99"` | `Manifest(Newer)` |
| Same bytes twice | install twice | same digest, one store directory, second install is `AlreadyInstalled` |
| Equivalent property | random valid trees (proptest) | digest is independent of ZIP entry order and compression method |

### 12.2 Wasm runtime

| Case | Expected |
|---|---|
| Infinite loop | after N manual epoch ticks, `OutOfTime`; instance poisoned; the next call gets a fresh instance |
| `memory.grow` past the instance cap | grow returns −1; past the global total, another plugin's idle instance is evicted first |
| Deep recursion | stack-overflow trap; host thread unaffected |
| Host call with an out-of-bounds pointer | `Denied(Bounds)`; no host read |
| Reply larger than the byte budget | `BudgetExceeded::Bytes`, checked before allocation |
| Two entries request the same right, only one selected | the other has no binding and cannot run |
| Render entry tries `EditDocument` | `Denied` before any mutation |
| File param planted as a path by `EditDocument` (S1) | refused: not a held handle |
| File handle to a FIFO (S2/S3) | `NotRegular` with no blocking (the test holds the FIFO's writer closed) |
| Same-size, same-mtime file change | cache key changes (content digest) |
| Host I/O stalls (a `FaultyFs` that never returns) | the call returns `OutOfTime` at the deadline; the guest thread is free |
| Determinism job | the same inputs with fuel on give bit-identical outputs and equal fuel used |

### 12.3 Native containment probe (run by `prove()` and in CI per OS)

Each attempt must be denied, and the probe reports the errno or the kill. These are benign checks of our own
sandbox: open `/etc/hostname` and `$HOME` (denied); create a file outside the data dir (denied); create a socket
(killed or denied); `connect` on an inherited fd that is not ours (no such fd); exec `/bin/true` (denied);
`fork` or `clone` without `CLONE_THREAD` (denied); signal the parent's pid (denied); `ptrace` self or parent
(denied); `mknod` a FIFO in the data dir (denied); grow a file past `RLIMIT_FSIZE` (`EFBIG`); allocate past
`RLIMIT_AS` (`ENOMEM`); spawn threads past the cap (killed by the watchdog or `EAGAIN`); shrink the sealed memfd
(`EPERM`); after the host's spawner drops the child handle, the helper is gone (observed through the pidfd).

### 12.4 Budgets

Relations, not timings: "a call that charges more than B bytes fails, and one that charges B succeeds"; "the
deadline is shared: queue plus start plus guest equals one budget" (assert with a manual clock that advancing it
during the queue wait reduces guest ticks); "an export budget is larger than a preview budget for the same entry".

### 12.5 Revocation and races (deterministic interleavings plus property tests)

The harness runs host operations as steps on a scheduler that explores interleavings (bounded, seeded; `loom`
for the `Authority` atomics). Properties P1–P5 from §10.3 are checked after every schedule.

| Id | Race | Expected |
|---|---|---|
| R1 | Two installs of the same file at once | one digest directory, one metadata record, both callers succeed |
| R2 | Install of v2 while the app loads v1 | the load sees v1 or v2 whole, never mixed entries |
| R3 | Sheet shown for digest A; the store changes to B before Allow | `approve` fails with `StaleSheet` |
| R4 | Revoke during render | output discarded; no cache entry (P3) |
| R5 | Revoke during an edit batch commit | P2 holds in every schedule |
| R6 | Revoke while a host file read is stalled | revoke returns; the read result is dropped; the handle is dead |
| R7 | Update rebind while instances run | old calls finish or trap under the old generation; new calls use the new digest |
| R8 | Uninstall in app A while app B runs the same digest | B keeps running (lease); GC waits for the lease |
| R9 | Two apps approve at once | both records present after both commits |
| R10 | Crash at each install step (failpoints) | the store is old or new plus an orphan; a restart reclaims the orphan |
| R11 | Helper killed mid-call | `HelperDied`; target untouched; poisoning counted |
| R12 | Host spawner thread respawn | PDEATHSIG still tied to a living thread (the probe checks after a respawn) |
| R13 | Revoke during native start | the helper is killed or never started; no `Contained` runner leaks |
| R14 | `UserGesture` or clipboard gesture reused | does not compile (moved value); a runtime gesture older than 5 s → refused |
| R15 | Consent file unreadable at start | nothing enabled; an error is shown; no empty grant |

### 12.6 Where each suite runs

Proposed checks cover Linux and macOS for core behaviors, all supported browser builds, and each target platform for the native probe. Assert unavailability until a platform qualifies. Run the conformance tests through each adapter. In a windowed app, install, consent, render, revoke and observe the missing-plugin placeholder. No native platform or CI job is certified here.

---

## 13. Build order (fits goals.md steps 2–3 and the local-core decision)

1. `package` module: §4 types, rules and §12.1 tests. Replaces `ext-store::package` and the digest walker.
2. `FileHandle` and typed `AppCommand` in the gate: §5.4–5.5 plus S1–S3 tests (goals step 2).
3. Per-entry manifest, `Capability`, `effective()`, per-entry stores and message gates, the install-time import check.
4. `CallBudget` threaded through all phases; the budget table as a `Budgets` value in the profile.
5. `Authority`, `revoke()`, P1–P5, and the race harness (§12.5).
6. One consent path; delete `load_for_session`'s grant-all and the CLI's separate approve.
7. Delete `RunMode::Unsandboxed`, `set_sandboxed`, `helper-override` and `CRAFT_PLUGIN_HELPER`. Linux helper:
   allow-list seccomp, Landlock hard, rlimits, sealed memfd load, `prove()` with the probe. Native stays
   `Unavailable` elsewhere.
8. Host download behind `UserGesture` (small, last; optional for the first release).
9. In-app proof in EffectCraft; then FilmCraft's adapter runs `conformance::run` (second-app check, about 2,500
   lines or fewer).

Each step deletes the code it replaces (RULES 12) and lands with its tests.

---

## 14. Resolution in the suite design

Use per-entry switches and separate execution contexts. Treat community integrations as optional. Ship Wasm first, then qualify native on each OS separately. Linux is the first experiment. Defer any signed macOS deployment to its own review. Measure budgets before freezing them. A host-only download follows the local install tests.

## 15. Sources (public, official)

- [Config] Wasmtime `Config` (epoch interruption vs fuel, `max_wasm_stack`, features):
  https://docs.wasmtime.dev/api/wasmtime/struct.Config.html
- [Limiter] Wasmtime `ResourceLimiter`: https://docs.wasmtime.dev/api/wasmtime/trait.ResourceLimiter.html
- [Store] Wasmtime `Store` (`set_epoch_deadline`, `epoch_deadline_callback`):
  https://docs.wasmtime.dev/api/wasmtime/struct.Store.html
- [Pooling] Wasmtime `PoolingAllocationConfig`:
  https://docs.wasmtime.dev/api/wasmtime/struct.PoolingAllocationConfig.html
- [Wasmtime security] Defence in depth (guard regions, zeroing, Spectre mitigations):
  https://docs.wasmtime.dev/security.html
- [Landlock] Landlock ABI versions (truncate v3, TCP v4, ioctl-dev v5, IPC scoping v6) and no_new_privs:
  https://docs.kernel.org/userspace-api/landlock.html
- [seccomp] Seccomp BPF return actions and the no_new_privs requirement:
  https://docs.kernel.org/userspace-api/seccomp_filter.html
- [PDEATHSIG] Parent-death signal is tied to the creating thread:
  https://man7.org/linux/man-pages/man2/PR_SET_PDEATHSIG.2const.html
- [memfd_create] Sealing with `MFD_ALLOW_SEALING`: https://man7.org/linux/man-pages/man2/memfd_create.2.html
- [openat2] `RESOLVE_BENEATH`, `RESOLVE_NO_SYMLINKS`: https://man7.org/linux/man-pages/man2/openat2.2.html
- [open(2)] `O_NOFOLLOW`, `O_NONBLOCK`: https://man7.org/linux/man-pages/man2/open.2.html ;
  [fifo(7)] https://man7.org/linux/man-pages/man7/fifo.7.html
- [setrlimit] `RLIMIT_AS`, `NOFILE`, `FSIZE`, `CORE`, `NPROC` semantics:
  https://man7.org/linux/man-pages/man2/setrlimit.2.html
- [cgroup-v2] `memory.max`, `pids.max`, `cpu.max`: https://docs.kernel.org/admin-guide/cgroup-v2.html
- [Apple helper tool] Embedding a command-line tool in a sandboxed app (`app-sandbox` + `inherit`):
  https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app
- [Apple forums 777509] Apple engineer on `<sandbox.h>`/SBPL being deprecated and unsupported:
  https://developer.apple.com/forums/thread/777509
- [AppContainer] AppContainer isolation: https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation
- [Job objects] https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects ;
  https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information
- [MS naming] Naming files, paths and namespaces: https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file
- [APPNOTE] PKWARE ZIP specification 6.3.9, §4.4.17.1:
  https://pkwaredownloads.blob.core.windows.net/pkware-general/Documentation/APPNOTE-6.3.9.TXT
- [Rust CVE] CVE-2022-21658, `remove_dir_all` symlink race: https://blog.rust-lang.org/2022/01/20/cve-2022-21658/

Verification note: I fetched and checked every URL above on 2026-12-12. The Apple documentation pages render with
JavaScript, so their entitlement facts were confirmed through Apple's own search summary and developer forum
answers, not from the page body. The APPNOTE §4.4.17.1 wording was confirmed from a summary and should be checked
against the text before anyone quotes it. The macOS 27 Endpoint Security child-sandbox mechanism appeared only in
search results and is not relied on.
