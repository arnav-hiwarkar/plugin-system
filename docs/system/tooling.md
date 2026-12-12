# Author toolchain and developer experience

12 December 2026 · Design, not yet built · Chapter of `docs/system/`, under [00-spine.md](00-spine.md)

This chapter specifies what a plugin author touches: the `craft-ext` command, the project layout, the generated
manifest, the test crate `craft-plugin-test`, the validator, the dev loop and the developer tools in every app. It
uses the spine's words and the kind names of spine Appendix A. Nothing here is built yet; command output below is
the specified text, not a captured run. It builds on the archived kit (`archive/pre-redesign-20261212` of
`plugins-craft-extensions`: `crates/cli`, `crates/plugin-host/src/testing*`, `crates/plugin-ui/src/testing.rs`) and
the 17 reference plugins in `plugins-effectcraft/plugins/` at that ref. Section 14 lists what is kept.

Toolchain rules, on top of the spine's six: **one tool** (`craft-ext` is all an author installs besides Rust;
Binaryen and naga are linked in); **the packed file is the truth** (`validate`, `inspect` and in-app tests run on the
`.craftplugin`, and the fake host shares the real gate, view runtime and compute graph); **static first** (nothing
runs guest code to describe a package); **same rules in development** (a dev build passes the same verifier, gate,
budgets and consent; development adds visibility, never authority); **every diagnostic has a code, a place and a
fix**.

## 1. The author's path in one page

From a machine with `rustup` to a plugin running in EffectCraft in under ten minutes, about two of them the first
SDK build. The ten minutes is a release gate for the kit; it has not been measured.

```text
$ cargo install craft-ext --locked --git https://github.com/arnav-hiwarkar/plugins-craft-extensions --rev 1f3c9e0d
  Installed package `craft-ext v4.0.0` (executable `craft-ext`)

$ craft-ext new paper --template raster.effect
created paper/  raster.effect@1, graph path
  Craft.toml           id com.example.paper
  Cargo.toml           craft-plugin 4.0.0 at kit rev 1f3c9e0d, features ["raster"]
  rust-toolchain.toml  kit toolchain, target wasm32-unknown-unknown
  src/lib.rs           entry soft-light
  tests/soft_light.rs  golden test, tile test
next: cd paper && craft-ext test

$ cd paper && craft-ext test
build   wasm  speed  craft-wasm-1  612 KiB, wasm-opt -O3 148 KiB                 97.4 s
native  cargo test  2 passed                                                        2.1 s
wasm    cargo test  2 passed  Wasmtime, packed content 3b9e1c4f                    3.0 s
ok  4 passed, 0 failed, 0 skipped

$ craft-ext dev --app effectcraft
app     EffectCraft 2.4.0  developer mode  socket ~/.craft/dev/effectcraft.sock
staged  com.example.paper 0.1.0  content 3b9e1c4f  1 entry
bind    soft-light  raster.effect@1  slots layer.effects, adjustment.effects  no permissions
app     enabled without a prompt (the entry asks for nothing)
watch   src/ shaders/ assets/ presets/ locales/ Craft.toml   ctrl-c to stop
```

The effect appears under Effects ▸ Light ▸ Soft Light with a "Development build" badge. Edit and save:

```text
change  src/lib.rs
build   wasm  debug  4.6 s
staged  content 77a0d218  same permissions, grant kept
swap    at idle  2 placements kept, 0 parameters dropped, 1 cached frame invalidated
```

When it is ready:

```text
$ craft-ext validate --level 5
level 5  148 checks  148 passed  0 failed  0 skipped                               41.2 s
$ craft-ext pack
packed  paper-0.1.0.craftplugin  151 KiB
content 3b9e1c4f8a0d5e6c...  transport 8d02aa71c94e3b10...
reopen  installer parser ok, descriptor matches manifest, 9 members indexed
```

A user installs the file from the Plugins window of any app whose offer hosts `raster.effect@1`.

## 2. Project layout

```text
paper/
  Craft.toml               package identity, build settings, no-code entries, permission reasons
  Cargo.toml               an ordinary crate, crate-type ["cdylib", "rlib"], depending on craft-plugin
  Cargo.lock               committed; pack refuses a project without it
  rust-toolchain.toml      exact toolchain and the wasm32-unknown-unknown target
  src/                     Rust code; code entries are declared here
  shaders/                 *.wgsl for code entries and asset.shader entries
  assets/                  data the package carries: images, LUTs, models
  presets/                 <entry-id>/<preset-id>.toml, typed against the entry's parameters
  locales/                 <tag>.toml per language; en is the default
  tests/                   tests on craft-plugin-test
    golden/                golden images (.exr) and audio (.wav, f32)
    states/                saved states and packages of earlier versions, for migration tests
```

`target/craft/` holds tool output: the module, its split DWARF, native variants, staged packages, receipts, validator
reports and generated docs. It is never packed.

### `Craft.toml`

```toml
[package]
id = "com.example.paper"
name = "Paper"
description = "Soft light, paper grain and print looks."
license = "MIT"
icon = "assets/icon.svg"

[build]
profile = "speed"
features = ["grain"]
native = ["aarch64-apple-darwin"]

[entry.grain-match.permissions.document-read]
reason = "Read the layer below to match its grain."
scope = "selection"
optional = "Match grain"

[[asset]]
id = "warm-print"
kind = "asset.lut"
file = "assets/warm-print.cube"
name = "Warm Print"

[[shader]]
id = "ripple"
kind = "raster.effect"
file = "shaders/ripple.wgsl"
name = "Ripple"
category = "distort"
reach = 64
params = [
  { id = "amount", type = "float", default = 0.5, range = [0.0, 1.0], name = "Amount" },
  { id = "centre", type = "point", default = [0.5, 0.5], space = "frame", name = "Centre" },
  { id = "tint", type = "colour", default = [1.0, 1.0, 1.0, 1.0], name = "Tint" },
]
```

| Field | Meaning |
|---|---|
| `package.id` (required) | Reverse-DNS id, 3 to 128 bytes of `[a-z0-9.-]`. `org.craft.*` and `com.craft.*` are refused (C0104). |
| `package.name`, `description` (required) | Display text or `@key` for a locale message. Description at most 400 scalar values. |
| `package.license` (required), `authors`, `homepage`, `source`, `help` | Shown in the Plugins window. `license` is an SPDX expression. |
| `package.icon`, `categories`, `default-locale` | SVG or PNG under `assets/` up to 256 KiB; up to 4 registry tags; default `en`. |
| `build.profile`, `wasm-opt`, `features`, `panic-messages` | `speed` (default), `size` or `debug` (section 3); Binaryen after rustc, default true except `debug`; Cargo features for every build; panic text in release builds, default true. |
| `build.native` | Target triples for native variants ([native.md](native.md)). Empty means Wasm only. |
| `entry.<id>.permissions.<family>` | `reason` (at most 240 scalar values), a narrower `scope`, `optional` naming the feature that needs it. Cannot add permissions ([permissions.md](permissions.md)). |
| `[[asset]]` | A no-code entry: `id`, an `asset.*` `kind`, `file`, `name`, optional `category`. |
| `[[shader]]` | An `asset.shader` entry (section 9). |
| `[[entry]]` | A code entry described in TOML, only for modules without a descriptor section (section 12). |
| `test.tolerance`, `test.apps.<app>.tolerance`, `dev.app` | Default golden tolerances, overall and per app; default app for `craft-ext dev`. |

The version is `package.version` in `Cargo.toml`, the only place it is written.

### The descriptor section

Code entries are described in Rust, next to the code. `#[derive(Params)]` and `#[entry(...)]` build each entry's
descriptor as an associated `const` with `const fn` builders from `craft-plugin-wire`. `export!` emits one `#[used]`
static per entry into a custom section named `craft.desc` (an ELF, Mach-O or PE section of that name in native
builds); the linker concatenates them. Each record is `CRD1`, a u32 length and an `EntryDescriptor` in the wire's
binary encoding, with the entry's source location. The operation records come from the entry's typed contexts, as
[permissions.md](permissions.md) section 3 specifies.

Because the descriptor is a `const`, a default that is not a constant expression, a duplicate parameter id or an
unknown kind is a compile error, not a load error. This fixes archived defect SDK-12 (`sdk/plugin.rs:91-100`).

```rust
use craft_plugin::prelude::*;
use craft_plugin::raster::{Graph, Plan, PlanContext, RasterEffect};

#[derive(Params)]
pub struct Settings {
    #[param(name = t!("strength"), default = 0.5, range = 0.0..=1.0)]
    pub strength: f32,
    #[param(name = t!("radius"), default = Length::px(18.0), range = Length::px(0.0)..=Length::px(500.0))]
    pub radius: Length,
}

#[entry(id = "soft-light", kind = raster.effect, name = t!("soft-light"), category = "light")]
pub struct SoftLight;

impl RasterEffect for SoftLight {
    type Params = Settings;

    fn plan(&self, cx: &PlanContext<'_, Settings>) -> Result<Plan> {
        let settings = cx.params();
        let mut graph = Graph::new();
        let source = graph.input();
        let highlights = graph.highlights(source, 0.7);
        let light = graph.blur(highlights, settings.radius);
        let output = graph.add_scaled(source, light, settings.strength);
        Ok(graph.finish(output))
    }
}

craft_plugin::export![SoftLight];
```

`export!` also generates `pub fn plugin() -> craft_plugin::Exported`, which tests load (section 5).

### The manifest, `plugin.json`

`craft-ext pack` writes it; nobody edits it. Its JSON Schema comes from `craft-plugin-wire`
(`craft-ext doc --schema manifest`).

```json
{
  "format": 1, "api": 4, "sdk": "4.0.0",
  "id": "com.example.paper", "version": "0.1.0",
  "name": "Paper", "description": "Soft light, paper grain and print looks.", "license": "MIT",
  "locales": { "default": "en", "available": ["en", "de"] },
  "code": { "wasm": { "path": "wasm/paper.wasm", "profile": "craft-wasm-1", "memory_max": 268435456 }, "native": [] },
  "entries": [
    {
      "id": "soft-light", "kind": "raster.effect@1", "name": "@soft-light", "category": "light", "variants": ["wasm"],
      "params": [
        { "id": "strength", "type": "float", "default": 0.5, "range": [0.0, 1.0], "animate": true, "name": "@strength" },
        { "id": "radius", "type": "length", "unit": "px", "default": 18.0, "range": [0.0, 500.0], "animate": true, "name": "@radius" }
      ],
      "state": { "version": 1 },
      "operations": { "required": ["raster.plan@1", "raster.kernel.blur@1", "raster.kernel.highlights@1"], "optional": [] },
      "permissions": { "required": [], "optional": [] },
      "presets": ["presets/soft-light/warm.toml"], "fallback": "pass-through", "proposed": []
    },
    { "id": "warm-print", "kind": "asset.lut@1", "name": "Warm Print", "file": "assets/warm-print.cube" }
  ],
  "members": [{ "path": "wasm/paper.wasm", "size": 151552, "sha256": "e0a4..." }]
}
```

| Field | Source | Notes |
|---|---|---|
| `format`, `api` | pack | Package grammar 1; ABI 4, equal to the module's `craft_abi()`. |
| `sdk` | section | `craft-plugin` version that built the module. |
| `id`, `name`, `description`, `authors`, `license`, `homepage`, `source`, `help`, `icon`, `categories`; `version` | `Craft.toml`; `Cargo.toml` | The version is semver. |
| `locales` | pack | From `locales/*.toml`. A missing key fails `check` (C0311). |
| `code.wasm` | pack, section | Path is `wasm/<crate>.wasm`; `profile` is the verified feature profile; `memory_max` from the module, at most the engine ceiling. |
| `code.native[]` | pack | Variant records of [native.md](native.md) "One package". |
| `entries[].id`, `kind`, `name`, `category`, `params` | section; `Craft.toml` for assets, shaders and `[[entry]]` | `kind` carries its version. Params: stable ids, types, defaults, ranges, units, animation. |
| `entries[].state`, `operations`, `fallback` | section | State version for migration; required and optional operations; the kind's fallback (spine section 9). |
| `entries[].permissions` | section, narrowed by `Craft.toml` | Derived from operations; reasons and narrower scopes from `Craft.toml`. |
| `entries[].variants`, `presets` | pack | Code variants holding the entry; files under `presets/<entry>/`, each validated against `params`. |
| `entries[].proposed` | section | Proposed operations used (section 11). Non-empty means development only. |
| `members[]` | pack | Every member but `plugin.json`: canonical path, size, SHA-256. |

The package identity is the SHA-256 of the content index (spine section 3); the manifest holds no self-digest.
Source locations stay in the section for `check` and never reach `plugin.json`.

## 3. `craft-ext` command reference

Thirteen commands. Each takes `-C <dir>` (project, default `.`), `--json` (one report on stdout with the same codes),
`--quiet` and `--color auto|always|never`.

Exit codes: **0** success, warnings may have been printed; **1** problems found (a failed check, test, validation
or comparison); **2** usage error; **3** toolchain or environment problem (missing target, wrong toolchain, no GPU
when one was required); **4** the app could not be reached or refused the session; **5** internal error in
`craft-ext`, with a report path.

Diagnostic codes by thousand: C0 package, manifest, archive, descriptor, locales; C1 kinds, offers, slots, versions;
C2 permissions and operations; C3 parameters, presets, state, migration; C4 plans, kernels, shaders, buffers; C5
views, tools, accessibility; C6 traps, panics, budgets, determinism; C7 validator checks, one code each; C8 build and
toolchain; C9 dev link and apps.

### `new`

```text
craft-ext new <name> [--template <kind>|asset-pack|multi] [--path graph|shader|kernel] [--id <package id>]
craft-ext new --list
```

Writes a project with the kit pinned by exact git rev, kept from `cli/new.rs` and `cli/kit.rs` with the refusal of a
rev on no remote branch unless `--allow-unpublished`. It writes `Craft.toml`, `rust-toolchain.toml`, a test file and
the CI workflow of section 13. Templates are named by kind, so the author learns one vocabulary:

| Template | Writes |
|---|---|
| `raster.effect` (default), `raster.generator`, `raster.transition` | `--path graph` (host kernels), `shader` (WGSL) or `kernel` (SIMD Wasm) |
| `color.transform`, `vector.effect`, `material.node`, `paint.brush`, `motion.modifier`; `audio.effect`, `audio.instrument`, `note.effect` | Processor with family features set; audio ones prepared, with block-size and latency tests |
| `command`, `job`, `hook.event`, `hook.check` | Session entry with a fixture document; the job has a fake clock test |
| `ui.panel`, `ui.inspector`, `tool.pointer`; `text.checker`, `doc.checker`, `io.importer`, `io.exporter` | View or tool with a semantic UI test; provider with findings, fixes or staged output |
| `table.function`, `expr.function`, `element.object` | Pure function with property tests; element with fallback |
| `asset-pack`, `asset.shader` | No Rust: `Craft.toml` with `assets/`, `presets/` or `shaders/` |
| `multi` | An effect, a panel that edits its parameters, and a command |

It checks the toolchain first. Exits 0, 2, 3 (with the exact `rustup` line when the target is missing). Output:
section 1.

### `check`

```text
craft-ext check [--offer <app>|<file>]... [--all-offers] [--previous <old.craftplugin>] [--fix]
```

Static: builds the module if stale, reads the descriptor section, merges `Craft.toml`, and binds every entry
against each offer (default `dev.app`, else `--all-offers`). It reports, per entry and app: kind or version not hosted
(C1002), slot missing (C1010), family missing (C1020), operation not offered (C2003, with the optional alternative),
permission needed by an operation but narrowed away in `Craft.toml` (C2011), parameter type the kind refuses
(C3004), preset off schema (C3101), missing locale key (C0311), literal label in an entry with locales (C5104, from
[ui.md](ui.md) 1.4), shader errors (C4xxx). `--previous` adds the capability diff: new permissions, broader scopes,
removed entries, changed parameter types, a state bump without a migration (C3201). `--fix` applies machine fixes
only (locale keys, migration stub, reason placeholder); it never widens a permission. Exits 0, 1, 3.

```text
$ craft-ext check --offer effectcraft --offer photocraft --offer wordcraft
soft-light  raster.effect@1
  effectcraft 2.4  bound  layer.effects, adjustment.effects
  photocraft 1.9   bound  layer.smart-filters
  wordcraft 3.1    not hosted  C1002 no slot hosts raster.effect@1
grain-panel  ui.panel@1
  effectcraft 2.4  bound  dock
  photocraft 1.9   C2003 operation motion.keys.set@1 not offered
                   src/panel.rs:88:21  cx.motion().set_keys(...)
                   help: PhotoCraft offers image.layers@1; make keyframing optional with cx.optional::<MotionKeys>()
1 error, 0 warnings
```

### `build`

```text
craft-ext build [--profile speed|size|debug] [--native [--target <triple>]...] [--features <f,...>] [--no-wasm-opt]

$ craft-ext build --native --target aarch64-apple-darwin
wasm    speed  craft-wasm-1  612 KiB -> 148 KiB  descriptor 1 entry                  31.0 s
shader  shaders/grain.wgsl  ok  2 entry points
native  aarch64-apple-darwin  dylib 402 KiB  load closure: libSystem.B.dylib           44.8 s
```

Exits 0, 1 (compile, shader or profile error), 3 (missing target, linker or SDK).

Runs `cargo build --lib` for `wasm32-unknown-unknown`, then post-processes. Artifact discovery from Cargo's JSON
messages and the single-cdylib rule are kept from `cli/build.rs`.

**Target.** `wasm32-unknown-unknown`, because it keeps `std` and imports nothing by itself; `wasm32v1-none` is
`no_std` only. Since Rust 1.82 the `wasm32` targets enable `multivalue` and `reference-types` by default (LLVM 19).
The profile includes both, so `std` needs no rebuild.

**Craft Wasm profile 1** (`craft-wasm-1`), the only profile of API 4:

| Allowed | Refused (C8012 names the first function using it) |
|---|---|
| MVP, `mutable-globals`, `sign-ext`, `nontrapping-fptoint`, `bulk-memory`, `multivalue`, `reference-types`, `simd128` | `relaxed-simd` (results differ between machines, which breaks content caching, goldens and preview-export parity); `atomics` and shared memory (the host runs pools of instances instead); `memory64`; `multi-memory`; `exception-handling`; `tail-call`; `gc`; the component model; a start function; any import but `craft.host_call` |

`build` passes `-C target-feature=+simd128,+bulk-memory,+nontrapping-fptoint,+sign-ext,+mutable-globals` through
`CARGO_ENCODED_RUSTFLAGS` (kept from `cli/build.rs:11`), so the per-plugin `.cargo/config.toml` of the archived
reference plugins goes. SIMD through `core::arch::wasm32` is always available.

| Profile | rustc | wasm-opt | DWARF |
|---|---|---|---|
| `speed` | `opt-level=3`, `lto=fat`, `codegen-units=1`, `panic=abort` | `-O3` | split to `target/craft/<name>.debug.wasm` |
| `size` | `opt-level=s`, otherwise as `speed` | `-Oz` | split |
| `debug` | `opt-level=1`, `debug=2`, `panic=abort` | none | kept in the module |

`wasm-opt` runs in process through the `wasm-opt` crate with features set to exactly the profile. `build` then
re-reads `craft.desc` and compares it byte for byte (C8021 if Binaryen changed it). Reproducibility:
`--remap-path-prefix` for the project, Cargo home and rustup home; `CARGO_INCREMENTAL=0`; toolchain from
`rust-toolchain.toml`; lock file required. Every `.wgsl` file the descriptor or `[[shader]]` names is validated
(section 9). Native variants follow [native.md](native.md): `--native` builds the host triple, `--target` others,
each in its own target directory; a missing linker or SDK exits 3.

### `test`

```text
craft-ext test [<filter>] [--native-only] [--wasm-only] [--app <app>]... [--bless] [--gpu require|allow|off] [-- <cargo args>]
```

Builds, then runs `cargo test` natively and again with `CRAFT_TEST_RUNTIME=wasm`, where the same tests load the
packed module in the real engine. `--app` adds a run inside the app, headless (section 5). `--bless` rewrites the
goldens that differ and lists them. `--gpu require` fails instead of skipping GPU cases when no adapter exists,
closing the silent skip the EffectCraft audit found. Exits 0, 1, 3, 4. Output: section 1 and section 5.

### `pack`

```text
craft-ext pack [--out <dir>] [--twice] [--no-build]
```

Writes `plugin.json` and the deterministic ZIP: paths sorted by UTF-8 bytes, timestamp 1980-01-01 00:00:00, fixed
attributes, deflate level 9, no directory records, symlinks or extra fields. Reopens the file with the installer's
parser from `craft-plugin-engine` and verifies the content index, every member digest and the descriptor against the
manifest. `--twice` packs again from a fresh copy in another directory and fails (C0420) unless the content
identities match. Prints the content identity and the transport digest (SHA-256 of the file), as in section 1.
Exits 0, 1 (C0xxx), 3.

### `inspect`

```text
craft-ext inspect [<file.craftplugin>|<dir>] [--offer <app>]... [--members] [--wasm] [--symbolize <report.json>]

$ craft-ext inspect paper-0.1.0.craftplugin --offer filmcraft
com.example.paper 0.1.0  api 4  sdk 4.0.0  content 3b9e1c4f  151 KiB
  soft-light   raster.effect@1  2 params  no permissions    filmcraft: bound clip.effects
  warm-print   asset.lut@1      33^3 cube                   filmcraft: bound grade.luts
  wasm/paper.wasm  148 KiB  craft-wasm-1  imports craft.host_call  memory max 256 MiB
```

Static view of any package, enabled or not, never running guest code: identity, entries, kinds, parameters,
permissions with reasons, binding per offer, members and sizes, Wasm imports, exports, features and memory limits,
native variant records. `--symbolize` maps an app's trap report to file and line (section 7). Exits 0, 1 (the file
fails verification), 2.

### `validate`

```text
craft-ext validate [<file.craftplugin>] [--level 1..10] [--offer <app>]... [--app <app>] [--previous <old>]...
                   [--seed <u64>] [--only <C7xxx>,...] [--repeat <n>] [--duration <minutes>] [--self-test]

$ craft-ext validate --level 7 --previous tests/states/paper-0.0.9.craftplugin
fail  C7602 migrate state 1 -> 2 of soft-light: field "tint" missing after migration  src/lib.rs:61
      receipt target/craft/receipts/validate-c7602-0.crec   seed 0x5f21c3a9
level 7  212 checks  211 passed  1 failed  0 skipped                                  1 m 38 s
```

Runs section 6 on the packed file (packing first when given a project). Default level 5. Each case gets a fresh
instance. The receipt `target/craft/validate/<content>.json` records content identity, level, seed, kit rev, host
build and every check with its result and time. Exits 0, 1, 3, 4.

### `dev`

```text
craft-ext dev [--app <app>] [--entry <id>]... [--no-watch] [--debug-info] [--native-wait] [--capture-on-trap]
```

Builds, stages and hot-reloads into a running app in developer mode (section 4; output in section 1). Exits 0 on
ctrl-c, 3, 4 (`C9001 EffectCraft is not in developer mode: Plugins window ▸ Developer`).

### `run`

```text
craft-ext run <entry> [--set <param>=<value>]... [--input <file>|--pattern <name>] [--size WxH] [--time <s>]
                      [--doc <fixture.json>] [--out <file>] [--gpu|--cpu] [--rounds <n>]
craft-ext run --window [<entry>|<file.wgsl>]
craft-ext run --receipt <call.crec> [--rebuild] [--debug]

$ craft-ext run soft-light --pattern ramp --size 1920x1080 --set strength=0.8 --out out.exr
soft-light  plan 0.04 ms  cpu 7.1 ms  wrote out.exr 1920x1080 rgba32f
```

One call on the fake host, outside any app. It replaces `render`: an effect renders to `--out`, a command runs on
`--doc` and writes the result, a provider prints its answer. `--window` is the playground (section 9). `--receipt`
replays a captured call (section 7). Exits 0, 1 (the call failed), 2, 3.

### `bench`

```text
craft-ext bench [<entry>]... [--size WxH]... [--block <frames>]... [--rounds <n>] [--save <file>] [--compare <file>] [--threshold <percent>]
```

Kept from `cli/render.rs` and extended to every processor kind and to sessions. It prints the machine load first
(kept), then, separately as prior-art C12 asks: cold compile, warm instantiate, plan, guest run, host kernels, GPU
passes, bytes copied, peak memory, p50 and p99 per call. `--compare` exits 1 when a p50 regresses beyond
`--threshold` (default 10 %). Exits 0, 1, 3.

```text
$ craft-ext bench soft-light --size 1920x1080 --size 3840x2160 --rounds 50
load 0.21  cpu Apple M3 Pro (11)  gpu Apple M3 Pro
                  compile  instantiate  plan     cpu run   gpu run  copied  peak mem
soft-light 1080p  41 ms    0.18 ms      0.04 ms  6.9 ms    0.8 ms   0 B     36 MiB
soft-light 2160p  -        0.18 ms      0.04 ms  27.6 ms   2.9 ms   0 B     130 MiB
```

### `doc`

```text
craft-ext doc [--open] [--sdk] [--app <app>] [--explain <code>] [--schema manifest|offer|receipt] [--header c|zig|assemblyscript]
```

Bare `doc` writes the package's own reference to `target/craft/doc/`. `--sdk` opens the offline SDK and kind
reference, `--app` the guide generated from an offer, `--explain` one error code's page, `--header` the ABI headers
for other languages (section 12). `craft-ext doc --explain C2003` prints the page: "Operation not offered. An entry
uses an operation the app's offer lacks. Make it optional with `cx.optional::<Op>()`, or split the entry." Exits 0, 2.

### `offers`

```text
craft-ext offers list | show <app> [--kind <kind>] | pull --app <app> | diff <a> <b>
```

An offer is `offers/<app>.json`, generated from each adapter (spine section 3). `craft-ext` carries the offers of every
app release the kit knows, compiled in. `pull` asks a running app in developer mode for its live offer over the dev
link and stores it in `~/.craft/offers/`. There is no network fetch. `list` prints app, version, adapter level, kinds,
slots, families and whether the offer is bundled or pulled. Exits 0, 1 (`diff` found differences), 4.

```text
$ craft-ext offers list
effectcraft  2.4.0  L2  23 kinds  41 slots  motion, timeline  bundled
photocraft   1.9.0  L2  19 kinds  30 slots  image             pulled 2026-12-10
```

### `pin`

`craft-ext pin --check | pin <rev>`, kept unchanged from `cli/pin.rs`. Exit 1 when kit pins in `Cargo.toml` and
`Cargo.lock` disagree or are not full commits (`C8040 Cargo.lock pins 85982bb, Cargo.toml pins 1f3c9e0d`). It goes
away when `craft-plugin` is published as a crate.

## 4. The dev loop

### Connecting

An app enters developer mode from Plugins window ▸ Developer or with `--plugin-dev`. It then switches to the
separate development profile of [permissions.md](permissions.md) section 7, with no production grants; shows the
"Development build" banner in the Plugins window and a badge on each placement of a staged entry; opens
`~/.craft/dev/<app>.sock` (mode 0600; on Windows a named pipe with an owner-only ACL); and writes
`~/.craft/dev/<app>.json` with app id, version, process id, socket path and a 32-byte random token.

`craft-ext dev` reads that file, connects and sends the token. The archived TCP port 9877 (`cli/dev.rs`) goes,
because any local process or web page could reach it. Messages are length-prefixed JSON, since this is a tool
channel and not a hot path.

| Request | Reply |
|---|---|
| `hello { token, tool, kit_rev }` | `app { id, version, offer_digest, level }` |
| `stage { package }` | `staged { content, entries, binding, permission_diff }` |
| `swap { content }` | `swapped { kept_placements, dropped_params, reset_views, state }` or `pending_consent` |
| `subscribe { logs, calls, traps }` | stream of `log`, `call` and `trap` events |
| `capture { entry, next_calls }`, `offer`, `unstage { content }` | `captured { path }`, the live offer, `unstaged` |

The app runs a staged package through the same verifier and installer as a file from disk. The protocol has no
message that skips a check or grants a permission.

### What a reload does

The watcher uses OS file events (the `notify` crate) instead of the one-second polling of `cli/dev.rs:15`. Every
reload is a new digest; nothing is patched in place.

| Change | Rebuild | Reload |
|---|---|---|
| `shaders/*.wgsl` only | No Cargo: validate, repack | Shader passes recompile; that entry's plans and caches invalidate. About 0.2 s |
| `assets/`, `presets/`, `locales/` only | No Cargo: repack | Presets and messages refresh |
| Rust, `Cargo.toml`, `Craft.toml` | `cargo build`, profile `debug` | Full swap |

The host swaps at an idle boundary per context:

- **Compute.** New calls go to a new pool; calls in flight and export jobs finish on the old module. Results cached
  under the old digest are invalidated. A running job also finishes on the old module unless cancelled.
- **Sessions.** The host takes the old session's state (`Session::save`), runs the new entry's pure `migrate` on it,
  and starts the new session from the result; with no state it starts fresh. If `migrate` fails the old build stays.
- **Placements.** Values are kept by stable parameter id. A vanished parameter's value is kept as an orphan (shown in
  the developer tools, saved, never sent to the plugin). A changed type goes through the parameter migration or
  resets to the default and is listed in `dropped_params`. Placement state goes through `migrate`.
- **Views.** Open views stay mounted; host state survives for every node whose key survives ([ui.md](ui.md) section
  1), and so does `ui.memo`.

**Re-grant.** The spine's rule holds: a new digest from the same local source keeps its grant when it asks for the
same or less. A dev build asks again only when an entry adds a permission family or widens a scope (sheet with the
diff), adds `native`, `ui.replace`, `background` or a network host (sheet with the warning), or is a new entry that
needs any permission. Until the user answers, the previous build runs and `dev` prints `waiting for consent in
EffectCraft`. Refusing keeps the old build.

### Errors while developing

The last good build stays active, marked stale.

| Failure | In the app | In the terminal |
|---|---|---|
| Rust compile error | Overlay on the entry's placements and views: "Build failed, showing last good build" and the first error with file:line | Cargo diagnostics |
| Shader error | Overlay with the naga message on the author's line; the last good shader keeps rendering | Same, with a caret |
| Trap or panic | The placement's failure state (spine "Nothing silent") with the message and source frames | Same, and the receipt path with `--capture-on-trap` |
| Budget exceeded | The budget that was hit and the measured value | Same |

Saving a document that holds placements of a dev build records the dev digest, and the app warns once per document:
"This document uses a development build of Paper. Others need the same build to render it."

## 5. Testing

One suite runs three ways. **Native**: `cargo test` links the plugin crate and the fake host calls entries directly;
fast, with a native debugger. **Wasm**: `craft-ext test` sets `CRAFT_TEST_RUNTIME=wasm` and `TestHost::new` loads
the packed module in `craft-plugin-engine`; this proves the shipped bytes, ABI and budgets. **App**: `test --app`
drives the app's headless runner over the dev link; this proves the real adapter, documents and renderer.

The fake host is not a mock. It is `craft-plugin-host` (gate, grants, views, jobs, events) and `craft-plugin-compute`
(graph, CPU host kernels, a software wgpu device for shaders) over a fake app behind the adapter traits. A denial in
a test is the real gate's denial.

### `craft-plugin-test`

Kept from `host/testing.rs` and `ui/testing.rs`, renamed and typed: `TestPlugin` becomes `TestHost`, `Render`
becomes `EffectRun`, `PanelTest` becomes `ViewDriver`, `Picture` becomes `Image`; `Pattern` and `FakeDoc` stay as
`Pattern` and `Doc`. String-keyed parameters give way to the plugin's own `Params` struct.

| Area | API |
|---|---|
| Load | `TestHost::new(plugin)`, `.locale("de")`, `.offer("photocraft")` to bind as that app would, `.grants(Grants::none())` |
| Documents | One builder per family over the common node model, with schemas from the wire registry: `Doc::motion()`, `timeline()`, `image()`, `vector()`, `text(..)`, `table()`, `audio()`, `graph()`, `scene()`, `page()`, `cad()`; `Doc::load(path)`; `host.doc()` for queries, `undo_steps()`, `revision()` |
| Clock | `host.clock().advance(d)`; timers, debounces and deadlines use it; nothing reads wall time |
| Processors | `host.effect(id)`, `generator`, `transition`, `audio`, `function`; then `.input`, `.params`, `.time`, `.region`, `.scale`, `.quality`, `.render()`, `.render_tiled(&tiling)`, `.plan()`, `.process(blocks)` |
| Media | `Image::pattern`, `Image::load`, `assert_golden(path, Tolerance)`, `Audio::sine`, `Audio::impulse`, `assert_golden_audio(path, residual_db)` |
| Sessions | `host.command(id).run(args)`, `host.view(id).mount()`, `host.tool(id).stroke(..)`, `host.job(id).start(args)`, `host.hook(id).fire(event)`, `host.checker(id).check_all()`, `host.accept(&fix)` |
| UI driver | `click(label)`, `type_into(label, text)`, `choose(label, option)`, `toggle(label)`, `drag(label, value)`, `press("Ctrl+Z")`, `expect_text(text)`, `tree()` semantic snapshot, `turns()`, `idle(d)` |
| Failure | `host.denials(entry).each(f)`, `host.revoke(entry, family)`, `host.on_next_host_call(op, f)`, `job.cancel_after(Steps(n))`, `host.budget(entry, budget)`, `host.fail_next(op, error)` |
| Properties | `check(strategy, f)` over proptest; `arb::params::<P>()`, `arb::image(w, h)`, `arb::tilings(w, h)`, `arb::blocks(max)`, `arb::text()`, `arb::doc_edits(&doc)` |

The UI driver finds nodes by accessible name in the test locale, or by message key with `t!("apply")`, so wording
changes do not break tests. A name that matches two nodes is an error. Goldens are OpenEXR float, because the working
format is `rgba32f` premultiplied linear and PNG would quantise it. `Tolerance::cpu()` is (max 1e-4, mean 1e-5) per
channel; `Tolerance::gpu()` (2e-3, 2e-4) compares GPU output with CPU goldens. Property tests use proptest for its
shrinking; `check` prints the seed and the smallest failing input as a Rust literal for a regression test.

### Example: an effect

```rust
use craft_plugin_test::prelude::*;
use paper::Settings;

#[test]
fn soft_light_matches_golden() -> TestResult {
    let host = TestHost::new(paper::plugin);
    let out = host
        .effect("soft-light")
        .input(Image::pattern(Pattern::Ramp, 512, 256))
        .params(Settings { strength: 0.6, radius: Length::px(18.0) })
        .render()?;
    out.assert_golden("tests/golden/soft-light-ramp.exr", Tolerance::cpu())
}

#[test]
fn soft_light_is_tile_invariant() -> TestResult {
    let host = TestHost::new(paper::plugin);
    check((arb::params::<Settings>(), arb::tilings(512, 256)), |(settings, tiling)| {
        let run = host.effect("soft-light").input(Image::pattern(Pattern::Noise(7), 512, 256)).params(settings);
        ensure_same(&run.render_tiled(&tiling)?, &run.render()?, Tolerance::exact())
    })
}
```

### Example: a panel

```rust
use craft_plugin_test::prelude::*;

#[test]
fn presets_panel_applies_in_one_undo_step() -> TestResult {
    let host = TestHost::new(paper::plugin);
    host.set_doc(
        Doc::image()
            .layer("Photo", |layer| layer.effect("com.example.paper/soft-light"))
            .select("Photo")
            .build(),
    );
    let mut view = host.view("presets").mount()?;
    view.type_into("Search", "warm")?;
    view.expect_text("Warm Morning")?;
    view.click("Apply")?;
    assert_eq!(host.doc().undo_steps(), 1);
    assert_eq!(host.doc().param("Photo", "soft-light", "strength")?, Value::Float(0.35));
    view.idle(Duration::from_secs(10))?;
    assert_eq!(view.turns_while_idle(), 0);
    view.tree().assert_snapshot("tests/trees/presets-warm.txt")
}
```

### Example: a command, with denials and a stale handle

```rust
use craft_plugin_test::prelude::*;

fn comp() -> Doc {
    Doc::motion().comp("Main", |comp| comp.layer("Title")).active("Main").build()
}

#[test]
fn add_rig_fails_cleanly_under_every_denial() -> TestResult {
    let host = TestHost::new(cookbook::plugin);
    host.set_doc(comp());
    host.denials("add-rig").each(|host| host.command("add-rig").run(()))?.assert_clean()
}

#[test]
fn add_rig_refuses_a_deleted_composition() -> TestResult {
    let host = TestHost::new(cookbook::plugin);
    host.set_doc(comp());
    host.on_next_host_call("motion.layers.create@1", |host| host.doc_edit(|doc| doc.delete("Main")));
    let error = host.command("add-rig").run(()).unwrap_err();
    assert_eq!(error.code(), ErrorCode::StaleHandle);
    assert_eq!(host.doc().undo_steps(), 0);
    Ok(())
}
```

`denials(entry).each` runs the call once with each required permission denied alone and once with all denied.
`assert_clean` checks that no case trapped or panicked, that the document is unchanged where an edit was denied,
that the error is `Denied` naming the family, and that no host call followed a denied required call.

### Example: a text checker

```rust
use craft_plugin_test::prelude::*;

#[test]
fn repeated_word_is_found_fixed_and_revalidated() -> TestResult {
    let host = TestHost::new(words::plugin);
    host.set_doc(Doc::text("It was the the best of times."));
    let findings = host.checker("repeated-word").check_all()?;
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].text(), " the");
    host.accept(&findings[0].fixes()[0])?;
    assert_eq!(host.doc().text(), "It was the best of times.");
    assert_eq!(host.doc().undo_steps(), 1);
    host.set_doc(Doc::text("the the end"));
    let stale = host.checker("repeated-word").check_all()?;
    host.doc_edit(|doc| doc.text_insert(0, "And "));
    assert_eq!(host.accept(&stale[0].fixes()[0]).unwrap_err().code(), ErrorCode::StaleRevision);
    Ok(())
}
```

### Running the same tests inside an app

`craft-ext test --app photocraft` starts `photocraft --headless --plugin-test`, the app's headless runner, which the
adapter provides from level L1. It uses the development profile; only this test host can provision synthetic
consent ([permissions.md](permissions.md) section 7). Each `TestHost` call becomes a dev-link request:

- `Doc::<family>()` recipes are built by the adapter through its own creation commands. A test that needs a family
  the app does not offer is reported `not hosted`, never passed.
- Processor runs use the app's real render or audio pipeline; goldens compare with `test.apps.<app>` tolerances.
- The UI driver drives the real Craft UI mount by accessible name through the app's automation path. That input is
  marked injected, so it can never answer a consent sheet.

## 6. The validator

`craft-ext validate` follows pluginval (strictness levels 1 to 10) and clap-validator (state and preset round
trips). It tests the packed file with a fresh instance per case and a recorded seed. Levels are cumulative. A failing
check prints what was expected, what was seen and a receipt for `run --receipt`.

| Level | Checks | Time |
|---|---|---|
| 1 Archive and manifest | C7001 ZIP rules (sorted, fixed time, no symlinks, traversal, duplicate or case-colliding paths, unindexed members). C7002 content index and member digests. C7003 manifest schema, unknown fields refused. C7004 descriptor section equals manifest. C7005 Wasm profile: features, the single import, the five exports, no start function, declared maximum memory. C7006 locales complete. C7007 presets valid. C7008 assets parse with their kind's parser. C7009 native variant records. | < 1 s |
| 2 Load and bind | C7101 compile and instantiate within budget. C7102 `craft_abi() == 4`. C7103 bind every entry against each offer; not hosted listed per app. C7104 initial memory within budget. C7105 install and enable run no guest code (call counter stays 0). | 1-3 s |
| 3 Smoke | C7201 every entry runs once with defaults: processors on patterns and silence, commands on a family fixture, views mount, providers answer, hooks fire, jobs complete. C7202 outputs finite, alpha in [0, 1], buffers fully written. C7203 no panic or trap. C7204 views: every interactive node has an accessible name and role, keys unique, idle views make 0 calls over 10 s of fake time. | 2-10 s |
| 4 Determinism | C7301 same input twice in one instance: identical bytes. C7302 fresh instance and reused pool instance: identical bytes, which catches state leaking between calls. C7303 shader output identical across runs on the software device. C7304 plan is pure. | 5-20 s |
| 5 Spatial and temporal (default) | C7401 full frame equals random tilings, odd origins, asymmetric halos. C7402 pixels outside declared reads do not change the output. C7403 scales 0.25 to 2 give consistent geometry. C7404 scrubs and out-of-order times equal in-order results. C7405 audio: blocks of 1, 7, 64, 4096 and uneven splits give identical output; latency and tail as declared. C7406 audio: no allocation and no host call in `process`. | 20-60 s |
| 6 Parameters | C7501 sweep each parameter over min, max, default, soft-range edges and 32 random values. C7502 animated values at keyframe boundaries. C7503 visibility rules acyclic and matching the generated inspector. C7504 presets apply and round trip. C7505 parameter ids stable against `--previous`. | 1-3 min |
| 7 State and migration | C7601 save and restore placement and session state; output unchanged. C7602 migrate every state in `tests/states/` and each `--previous` package's states; the result restores and renders. C7603 unknown future state preserved byte for byte. C7604 `migrate` is pure: identical output twice, no host call. | 1-2 min |
| 8 Failure handling | C7701 denial matrix for every entry. C7702 stale handle at each host-call point. C7703 cancel at each host-call point and mid-kernel: no partial publication, job ends Cancelled within 100 ms of fake time. C7704 revoke during a call. C7705 memory and time budgets lowered to the declared values hold at the largest test size. C7706 `fail_next` on each optional operation: the entry degrades as declared. | 2-5 min |
| 9 Lifecycle and concurrency | C7801 enable, use, disable 20 times: no growth in registrations, timers, subscriptions or memory. C7802 20 reloads with views open: one click gives one action (prior-art B4). C7803 8 parallel pool instances give the results of 1. C7804 teardown leaves no jobs, handles or callbacks. C7805 closing the document during a job: no completion reaches a recycled handle. | 3-8 min |
| 10 Fuzz and soak | C7901 inputs within the schema: empty and 1-pixel images, images at the size limit, NaN and infinity, extreme parameter mixes. C7902 event orders for views and tools: begin without end, cancel mid-drag, events for removed keys. C7903 document shapes from `arb::doc_edits`. C7904 soak for `--duration` (default 10 min); p99 time and memory drift under 10 %. | 10+ min |

With `--app`, levels 2 to 6 also run in the app's headless runner, proving binding, determinism and tiling on the
real adapter.

### Broken plugins the validator must fail

The kit keeps deliberately broken plugins in `crates/craft-plugin-test/broken/`. `validate --self-test` packs each
one and asserts that it fails exactly the listed check and passes every earlier one. A validator that accepts a
broken plugin is itself broken (prior-art C12). Kit CI runs the self-test on every change.

| Broken plugin | Fault | Must fail |
|---|---|---|
| `tampered-manifest` | `plugin.json` widens a range the descriptor declares | C7004 |
| `wasi-import` | Imports `wasi_snapshot_preview1.fd_write` | C7005 |
| `no-labels` | A view with an unlabeled icon button | C7204 |
| `counter` | An effect that mixes a call counter into its output | C7302 |
| `peeks` | Reads beyond its declared reach | C7402 |
| `alloc-audio` | Allocates a `Vec` in `process` | C7406 |
| `max-panic` | Panics at one parameter's maximum | C7501 |
| `drops-field` | Migration from state 1 loses a field | C7602 |
| `partial-edit` | Commits two transactions and fails after the first | C7701 |
| `ignores-cancel` | A job that never checks cancellation | C7703 |
| `slow-4k` | Exceeds its declared time budget at 3840x2160 | C7705 |
| `nan-on-empty` | Writes NaN for a 1-pixel input | C7901 |

## 7. Debugging

**Logs.** `craft_plugin::log!` (kept from `sdk/lib.rs:50-64`) and the `log` crate facade, so library crates log too.
Lines carry entry, call id and session. The journal is bounded: 200 lines per second per entry, then a "suppressed"
marker. `dev` streams them; the Plugins window shows them per entry.

**Panics.** The SDK's panic hook writes the message and location into a 1 KiB buffer, sends it with the `log.panic`
host call and traps. The placement shows `panicked at src/grain.rs:42:9: index out of bounds: the len is 4 but the
index is 4`. `build.panic-messages = false` strips the text and keeps the location.

**Traps mapped to source.** Release modules ship without DWARF. `build` writes it to
`target/craft/<name>.debug.wasm` and copies it to the symbol store `~/.craft/symbols/<code-digest>.wasm`, where the
code digest is the SHA-256 of the module's code section. A trap carries the code digest and Wasm backtrace offsets.
In developer mode the app finds the symbol file and shows function, file and line (with `gimli` and `addr2line`).
Elsewhere the trap report copied from the Plugins window holds offsets only, and the author runs
`craft-ext inspect --symbolize report.json`. Dev builds keep DWARF in the module.

**Attaching a debugger to Wasm.** Wasmtime lets gdb and lldb see guest frames and source through the GDB JIT
interface when a module is compiled with debug info. The recommended path replays the call in `craft-ext` itself,
with debug info and Cranelift `opt-level=0`, so the app is not needed:

```text
$ lldb -- craft-ext run --receipt target/craft/receipts/soft-light-0042.crec --rebuild --debug
(lldb) settings set plugin.jit-loader.gdb.enable on
(lldb) breakpoint set --file soft_light.rs --line 21
(lldb) run
```

For a bug that needs the app, `dev --debug-info` makes the app compile that entry with debug info, and the author
attaches to the app process. For the native helper, `dev --native-wait` makes the helper report its process id over
the dev link and wait up to 60 s before loading the library, for `lldb -p <pid>` or Visual Studio. Containment is
unchanged; only the wait is added, in the development profile only.

**Receipts.** A `.crec` is a ZIP with the package content identity, entry, phase, binary request, input buffers,
every host-call reply in order, budget, clock, seed and offer. The developer tools capture one on request ("Capture
next call") or on each trap with `--capture-on-trap`. Receipts hold document content, so they are written only on an
explicit developer action, into `target/craft/receipts/`, and never sent anywhere. `run --receipt` replays the call
against its digest; `--rebuild` replays it against the current source to confirm a fix. A different host call stops
replay: `diverged at host call 7: expected motion.layers.read@1, got doc.selection@1`.

## 8. Profiling and in-app developer tools

The developer tools are a tab of the Plugins window, present only in developer mode. They read the host's counters;
the plugin cannot see or change them.

| Tool | Shows |
|---|---|
| Calls | Per entry and phase: count, p50, p99, max wall time, guest time, host-call time, peak memory, budget use in percent. Capture next call. |
| Plan | The processor's compute graph for the current frame: host kernels, shader passes, Wasm and native kernels; edges with sizes and formats; fused groups; cache hits; region of interest per node; time per pass; a CPU or GPU badge per pass with the reason for any CPU fallback. |
| Views | The view tree inspector: keys, incarnations, interest flags, host state per node, turns per second, idle calls, reply sizes, the duplicate-occurrence warning of [ui.md](ui.md). Selecting a node highlights it in the app. |
| Host calls | Every host call: operation, argument summary (paths and content redacted), gate decision (allowed, denied with the missing grant, prompted), handle issued, time. |
| Buffers | Bytes copied per call, by direction, buffer and layout. The target for shared buffers is 0; each copy shows its reason (layout conversion, readback, oversize). |
| Frame budget | A viewer overlay: each entry's milliseconds on the current frame against the budget (1000 / fps). For audio, DSP load per entry against the block deadline, and underruns. |
| Profile | Guest samples from Wasmtime's `GuestProfiler` plus host call markers over a chosen span, saved in the Firefox Profiler format `GuestProfiler` already writes. On Linux, a perf map for `perf record`. |

`craft-ext bench` measures the same quantities outside the app, so a slowdown seen there becomes a gate.

## 9. Shader authoring

### The prelude

Plugin WGSL is compiled after the kit prelude (kept from `wgpu/shaders/common.wgsl` and `plugin.wgsl`, extended).
Shaders never declare bindings; the host owns the layout. The prelude gives a compute pass these names:

| Name | Meaning |
|---|---|
| `frame` | Uniform: `size`, `origin`, `time`, `scale`, `seed`, `pixel_aspect` |
| `params` | Uniform `Params`, generated from the entry's parameters |
| `src_load(p)`, `src_sample(uv)`, `aux_load(slot, p)` | Read the input and the plan's extra inputs |
| `store(p, colour)` | Write the output texel |
| `frame_uv(p)`, `hash(p, seed)`, `luma`, `premultiply`, `unpremultiply` | Helpers |

Plan passes that declare mips, feedback, gradients or curves get their bindings and accessors by the declared name.
`craft-ext doc --sdk` prints the full generated prelude.

### Parameters to uniforms

`#[derive(Params)]` puts a WGSL `struct Params` in the descriptor, and `build` writes it to
`target/craft/wgsl/<entry>.params.wgsl` for editor completion. The host fills the uniform from the parameters
evaluated at the frame's time, with WGSL uniform layout (16-byte alignment for `vec3` and `vec4`).

| Parameter | WGSL | Value passed |
|---|---|---|
| `f32`, `Percent`, `Length`, `Angle` | `f32` | Base units: fraction, output pixels at current scale, radians |
| `bool` / integer | `u32` / `i32` | 0 or 1 / the value |
| choice | `u32` | The option's declared `value`, never its position, so reordering keeps shaders right |
| `Point` / `Point3` | `vec2<f32>` / `vec3<f32>` | Output pixels at current scale with origin applied / scene units |
| `Colour` | `vec4<f32>` | Linear, premultiplied, in the plan's working space |
| `Gradient` / `Curve` | texture binding | 256 x 1 `rgba32float` / 1024 x 1 `r32float` lookup |
| layer or input | texture binding | Bound by the plan |

### Validation and live reload

`build`, `check` and `dev` validate every shader with naga: parse, validate, expected entry points and signatures,
workgroup size at most 256 invocations, no author bindings, `Params` matching the descriptor. Errors name the
author's file and line, not the prelude's (renumbering kept from `wgpu/prelude.rs:18-53`):

```text
error[C4012]: shaders/grain.wgsl:17:22: no member `strenght` in struct `Params`
   |
17 |     let k = params.strenght * hash(vec2<u32>(p), frame.seed);
   |                    ^^^^^^^^ did you mean `strength`?
```

The host adds its loop guard at load (kept from `wgpu/guard.rs`), so a runaway loop stops the pass, not the device.
In `dev` a shader-only change skips Cargo and reloads in about 0.2 s; a failing shader leaves the last good one
rendering.

### `asset.shader`: shaders with no Rust

A `[[shader]]` table in `Craft.toml` (section 2) and a WGSL file make a `raster.effect`, `raster.generator` or
`raster.transition` with no compiled code. The file defines one function:

| Kind | Function |
|---|---|
| `raster.effect` | `fn effect(p: vec2<i32>) -> vec4<f32>` |
| `raster.generator` | `fn generate(p: vec2<i32>) -> vec4<f32>` |
| `raster.transition` | `fn transition(p: vec2<i32>, progress: f32) -> vec4<f32>`, with `from_load`, `to_load`, `from_sample`, `to_sample` |

```wgsl
fn effect(p: vec2<i32>) -> vec4<f32> {
    let uv = frame_uv(p);
    let d = uv - params.centre / vec2<f32>(frame.size);
    let wave = sin(length(d) * 60.0 - frame.time * 6.0) * params.amount * 0.01;
    return src_sample(uv + normalize(d + vec2<f32>(1e-6)) * wave) * params.tint;
}
```

Parameter fields: `id` (stable, required), `type` (`float`, `int`, `bool`, `choice`, `angle`, `percent`, `length`,
`point`, `colour`, `gradient`, `curve`), `default`, `range`, `soft-range`, `step`, `unit`, `animate` (default true for
numbers, points and colours), `options` for choices (`{ id, name, value }`), `space` for points (`frame` or
`layer`), `name`, `group`, `visible-if` (the rule syntax of [ui.md](ui.md)). Entry fields: `reach` (neighbourhood in
pixels, default 0), `time-dependent` (default false), `category`. The host wraps the function in its compute pass.

**Playground.** `craft-ext run --window shaders/ripple.wgsl` (or an entry id) shows input, output, the generated
inspector, a time slider, GPU time per pass and errors, reloading on save, on the apps' own compute crate.

## 10. Documentation and discovery

| Doc | Generated from | Where |
|---|---|---|
| Kinds: contract, phases, inputs, outputs, fallback, versions | `craft-plugin-wire` registry | `doc --sdk`, kit site |
| Operations: permission family, scope, legal phases | same | same |
| Types and buffer layouts | same | same |
| SDK API | rustdoc of `craft-plugin` and `craft-plugin-test` | same |
| Manifest, offer and receipt schemas | wire JSON Schemas | `doc --schema` |
| Error codes, one page each: meaning, cause, example, fix | the `ErrorCode` table in the wire crate | `doc --explain`, searchable on the kit site |
| Per-app guide: slots, kinds, families, exposed commands, services, adapter level, limits | the app's offer | `doc --app` |
| The author's package | the descriptor and `Craft.toml` | `doc` |

The site search indexes kinds, operations, types and error codes by name and message text, so a pasted error line
finds its page. Every page links the cookbook examples that use it.

### Cookbook: 30 examples

The cookbook lives in the kit repo under `examples/`, one standalone crate each with tests, run by kit CI at
validator level 8 against the fake host and every bundled offer. The first 17 are ports of the reference plugins
([migration.md](migration.md)). All nine shapes are covered.

| # | Example | Shape | Kinds | From |
|---|---|---|---|---|
| 1 | cookbook | several | `raster.effect`, `ui.panel`, `command`, `job`, `tool.pointer` | cookbook |
| 2 | curves | Processor, View | `color.transform`, `ui.param` | curves |
| 3 | ember | Processor, stateful | `raster.generator` | ember |
| 4 | forge-3d | Processor | `raster.effect` with draw passes | forge-3d |
| 5 | generate | Processor | `raster.generator` | generate |
| 6 | glide | View, Command | `ui.panel`, `command` | glide |
| 7 | halo | Processor, View | `raster.effect`, `ui.overlay` | halo |
| 8 | lumen-glow | Processor | `raster.effect`, graph only | lumen-glow |
| 9 | organiser | View, Command | `ui.panel`, `command` | organiser |
| 10 | palette | View | `ui.panel` | palette |
| 11 | plasma-beam | Processor | `raster.effect` | plasma-beam |
| 12 | presets | View, Asset | `ui.panel`, `asset.preset` | presets |
| 13 | pulse | Job, View | `job`, `ui.panel` | pulse |
| 14 | retro | Processor | `raster.effect` with shaders | retro |
| 15 | stroke | Processor | `vector.effect` | stroke |
| 16 | timewarp | Processor | `raster.effect`, temporal | timewarp |
| 17 | tracker | Job, Processor, View | `job`, `raster.effect`, `ui.panel` | tracker |
| 18 | ripple | Asset | `asset.shader` | new |
| 19 | print-looks | Asset | `asset.lut`, `asset.palette`, `asset.gradient`, `asset.preset` | new |
| 20 | cross-zoom | Processor | `raster.transition` | new |
| 21 | repeated-word | Provider | `text.checker` | new |
| 22 | preflight | Provider, Hook | `doc.checker`, `hook.check` | new |
| 23 | tape | Processor | `audio.effect` | new |
| 24 | wavetable | Processor | `audio.instrument`, `note.effect` | new |
| 25 | colour-mix | Processor | `table.function`, `expr.function` | new |
| 26 | cube-io | Provider | `io.importer`, `io.exporter` | new |
| 27 | charcoal | Processor | `paint.brush` | new |
| 28 | wiggle-glyphs | Processor | `motion.modifier` | new |
| 29 | measure | Tool, View | `tool.pointer`, `ui.status` | new |
| 30 | live-chart | Element | `element.chart` | new |

## 11. Versioning and compatibility for authors

Five numbers move independently, as prior-art C6 recommends:

| Thing | Version | Rule |
|---|---|---|
| Package format | `format` | Changes only with a new installer; old formats stay readable. |
| ABI | `api`, 4 | A new ABI is a new SDK major. Apps load every ABI listed in their offer. |
| SDK `craft-plugin` | semver | Major: ABI or breaking Rust API. Minor: new kinds, operations, helpers. Patch: fixes. |
| Kind | `raster.effect@1` | A new major is a new contract; apps may host both. Additive changes inside a version are optional operations listed per app in the offer, never required. |
| Entry state | integer per entry | Bumped by the author; `migrate` accepts every older version in `tests/states/`. |

**Proposed APIs.** New operations and kinds ship first as proposed, as VS Code does: SDK feature `proposed` plus
one per proposal (`proposed-ui-lane-drag`), versioned `@0`, listed in the descriptor. An app binds such an entry only
in developer mode, else shows "Development only: uses proposed ui.lane.drag@0" (C1301). A proposal becomes `@1` when
two adapters pass the same kind fixture, and may change or vanish in any SDK minor until then.

**Deprecation.** A deprecated operation or kind version names a replacement and has a fixture; the SDK marks it
`#[deprecated]` and `check` reports C1300. It works for at least two SDK minors and 12 months and goes only in a
major. Apps host a kind version for 24 months after its successor ships; documents using a removed version still open
and keep their placements (spine section 9).

| Situation | Code | `check` says |
|---|---|---|
| Offer older than the SDK; entry needs a missing operation | C2003 | `photocraft 1.9 does not offer raster.kernel.flow@1 (SDK 4.2); make it optional or require photocraft >= 2.0` |
| Offer newer; dropped `@1` | C1003 | `effectcraft 4.0 no longer hosts raster.effect@1; port to @2: craft-ext doc --explain C1003` |
| SDK older than every ABI the app loads | C1001 | `effectcraft 5.0 loads api 5 only; upgrade craft-plugin to 5.x` |
| Deprecated operation used | C1300 | `motion.keys.set@1 is deprecated since 4.3; use motion.keys.write@1` |

## 12. Other languages and the script tier

### The ABI contract for non-Rust guests

A plugin is a core Wasm module in profile `craft-wasm-1`. It must:

- export `memory`, `craft_abi() -> i32` returning 4, `craft_alloc(len: i32) -> i32` (16-byte aligned, 0 on
  failure), `craft_free(ptr: i32, len: i32)` and `craft_call(call: i32) -> i32`, where `call` points at the call
  descriptor [native.md](native.md) defines, with 32-bit offsets in place of pointers;
- import exactly `craft.host_call(call: i32) -> i32`;
- decode requests and encode replies in the binary control encoding of `craft-plugin-wire`;
- read and write buffers through the request's span table, and keep no pointer into them after `craft_call`;
- carry a `craft.desc` section, or have its entries described by `[[entry]]` tables in `Craft.toml`, from which
  `pack` writes the manifest. A module with both is refused (C0110). An `[[entry]]` table has the fields of a
  manifest entry plus `module`, the path of the built module.

`craft-ext doc --header c` generates `craft_abi.h` (descriptor structs, span layouts, operation and error ids) and
`craft_wire.h` with `craft_wire.c`, a single-file encoder and decoder for every message. `--header zig` wraps the same
C files; `--header assemblyscript` generates a module with its own codec. All are generated from the registry, and
kit CI round-trips every message through each against the Rust codec. A C, Zig or AssemblyScript author then uses
`check`, `run`, `validate`, `inspect`, `pack` and `dev` like a Rust author; only `build` and the Rust test crate are
Rust-specific.

### The script tier

**What it is.** An ordinary plugin, `org.craft.script`, shipped by the kit and built with this SDK, holding a Rhai
interpreter compiled to Wasm. Rhai, because it is pure Rust, builds into `craft-wasm-1` with no C compiler, and
counts operations, which maps onto the call budget. It contributes a `command` ("Run Script"), a `ui.panel` (console
and editor), and runs `asset.macro` entries: a `.rhai` file with a header (name, permissions used, arguments), or,
with no code, a recorded list of app commands with typed arguments replayed without the interpreter. Scripts call
the SDK API the plugin is built on. The plugin's entries hold the grants; before a macro's first run it shows the
header's permissions and then refuses calls outside them. That check is in the interpreter, not the gate, so a macro
from someone else is always shown for review first.

**What it is not.** Not a second ABI or host API: it reaches nothing a compiled plugin cannot. Not a Processor:
scripts never run on render or audio threads, and `expr.function` stays compiled. Not a UI toolkit: script UI is the
SDK's `Ui`. No network, and files only through the picker.

**When to build it.** After session kinds (adapter level L2) run in two apps, and only if recorded-command macros
and one-file Rust templates leave a gap shown by real requests for loops and conditions. This follows prior-art
decision C8: one execution tier until there is evidence.

## 13. Continuous integration for authors

`craft-ext new` writes this workflow. It needs no secrets and no network after the toolchain install.

```yaml
name: plugin
on: [push, pull_request]
permissions: { contents: read }
jobs:
  plugin:
    strategy: { matrix: { os: [ubuntu-24.04, macos-14, windows-2022] } }
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - run: rustup show
      - run: cargo install craft-ext --locked --git https://github.com/arnav-hiwarkar/plugins-craft-extensions --rev 1f3c9e0d
      - run: craft-ext pin --check
      - run: craft-ext check --all-offers
      - run: craft-ext test --gpu allow
      - run: craft-ext pack --twice
      - run: craft-ext validate --level 8 --previous tests/states/released.craftplugin
```

`pack --twice` proves reproducibility inside each job. A plugin with native variants builds each on its OS with
`--native` and packs them together in a final job, as [native.md](native.md) describes.

## 14. What changes from the existing `craft-ext`

| Archived | Now | Why |
|---|---|---|
| Kept as is | `cli/kit.rs` rev checks, `cli/pin.rs`, `cli/args.rs` argument handling, `ui/testing.rs` for the view runtime's own tests | They work; the SDK is still a git dependency |
| `new`, 6 templates (`cli/new.rs`, `templates/*`) | About 25 templates named by kind, plus no-code ones; writes `Craft.toml`, tests and CI | One vocabulary; every shape has a start |
| `build` (`cli/build.rs`) | Same flags as a named profile `craft-wasm-1`; three build profiles, in-process wasm-opt, split DWARF, native targets | An explicit feature contract |
| `check` loads the module to call `Describe` (`cli/check.rs`) | Static: descriptor section, binding against offers, source locations | Install and inspect never run guest code |
| `check --bless`, fixtures (`cli/fixture.rs`); `render` (`cli/render.rs`) | `test --bless` with Rust goldens; `run` for one call, receipts and the playground | One test system; one command per call |
| `bench`, `pack` | Kept; bench gains cold and warm, copies, memory, sessions, `--compare`; pack gains the generated manifest, reopen and `--twice` | |
| `dev`: polling, TCP 9877 (`cli/dev.rs`) | File events, owner-only socket and token, staged digests through normal consent, migration on swap | Development adds visibility, not authority |
| `store` (`cli/store.rs`): index signing; install, list, enable, disable | Dropped; the Plugins window installs files | Distribution is out of scope; one install path |
| Hand-written `plugin.json`, per-plugin `.cargo/config.toml` | Generated; dropped | One source |
| `TestPlugin`, `Render`, `PanelTest`, `Picture`, `Pattern`, `FakeDoc` (`host/testing.rs`) | `craft-plugin-test` with typed params, family documents, clock, denials, properties | Authors already use it |
| none | `test`, `inspect`, `validate`, `doc`, `offers`, `run`, developer tools, receipts, symbol store | |

## Spine change requests

1. **Drop the `describe` phase.** Spine section 4 lists describe, plan and run, with describe "cached per digest".
   The descriptor is a static `craft.desc` section read without running code, so no entry has a describe call.
2. **The `Plugin` builder becomes `#[entry]` plus `export!`.** A runtime builder cannot produce a static descriptor;
   the attribute and the `export![...]` list can, and they turn builder misuse into compile errors.
   [migration.md](migration.md) section 4 (`Entry::raster_effect(...)` with `fn describe()`) changes to match.
3. **Name the Wasm feature profile in L0.** Spine section 5 says "SIMD allowed". Record `craft-wasm-1`: `simd128`
   yes; `relaxed-simd`, threads and shared memory no.
4. **Additive kind changes.** State that additive changes inside `raster.effect@1` are optional operations named in
   offers, and that a required change is a new version.
5. **Commands and L1.** The `craft-ext` list in spine section 2 becomes the thirteen of section 3 here, and the L1
   row of spine section 13 adds the app's headless test runner that `test --app` and `validate --app` need.

## Open

1. Script tier language: Rhai (chosen) or Luau or JavaScript, which more users know but need a C build without WASI.
2. A `relaxed-simd` variant for entries that declare themselves non-deterministic and give up caching and goldens.
3. Whether packages may carry DWARF (bigger, exposes source paths) so user trap reports map without the symbol store.
4. Guest-only stepping through Wasmtime's gdbstub inside `craft-ext run`, once its embedding API is stable.
5. Publishing `craft-plugin` and `craft-plugin-test` to crates.io: removes `pin`, but is distribution the owner scoped out.
6. A dev loop for web builds (browser worker runtime), with DWARF in browser developer tools.
7. The support windows (two SDK minors and 12 months; 24 months for kind versions) need the owner's word.
8. The cost of the headless runner in each adapter against the 2,500-line adapter target.

## Sources

- Rust Wasm targets and default features (LLVM 19, Rust 1.82):
  [blog](https://blog.rust-lang.org/2024/09/24/webassembly-targets-change-in-default-target-features/),
  [wasm32-unknown-unknown](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html),
  [wasm32v1-none](https://doc.rust-lang.org/rustc/platform-support/wasm32v1-none.html),
  [relaxed SIMD, stable since 1.82](https://doc.rust-lang.org/src/core/stdarch/crates/core_arch/src/wasm32/relaxed_simd.rs.html)
- Binaryen through the [`wasm-opt` crate](https://docs.rs/wasm-opt)
- Wasmtime: [native debuggers](https://docs.wasmtime.dev/examples-debugging-native-debugger.html),
  [guest debugging](https://docs.wasmtime.dev/examples-debugging-guest.html),
  [core dumps](https://docs.wasmtime.dev/examples-debugging-core-dumps.html),
  [profiling](https://docs.wasmtime.dev/examples-profiling.html), [perf](https://docs.wasmtime.dev/examples-profiling-perf.html),
  [`GuestProfiler`](https://docs.wasmtime.dev/api/wasmtime/struct.GuestProfiler.html)
- pluginval and clap-validator: [research/prior-art.md](research/prior-art.md) A25, B12, C12
