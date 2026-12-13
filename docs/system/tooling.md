# Author toolchain and developer experience

12 December 2026 · Design, not yet built · Chapter of `docs/system/`, under [00-spine.md](00-spine.md)

**Revision 2, 12 December 2026.** Aligned the author tools with [decisions.md](decisions.md) D1, D5, D40, D51,
D54, D56, D62, D66, D93, D95, D97, D101, D105, D106, D109, D110, D114 and D123. [sdk.md](sdk.md) defines the author API.
[limits.md](limits.md) defines the limits.

This chapter covers the `craft-ext` command, project layout, generated manifest, `craft-plugin-test`, validator,
dev loop and in-app developer tools. All command output is illustrative. The starting points are the archived kit
(`archive/pre-redesign-20261212` of `plugins-craft-extensions`, `crates/cli`, `crates/plugin-host/src/testing*`,
`crates/plugin-ui/src/testing.rs`) and the 17 reference plugins in `plugins-effectcraft/plugins/` at that ref.
Section 14 lists what is kept. The [Diffusion walkthrough](research/author-workflow.md)
connects the complete manifest, binding, release and failure checks for two entries.

Toolchain rules, on top of the spine's six: **one tool** (`craft-ext` is all an author installs besides Rust;
Binaryen and naga are linked in); **the packed file is the truth** (`validate`, `inspect` and in-app tests run on the
`.craftplugin`, and the fake host shares the real gate, view runtime and compute graph); **describe once, at build**
(the author's own `build` runs the descriptor export once with no host call served; no host, installer or `inspect`
ever runs package code to describe it); **same rules in development** (a dev build passes the same verifier, gate,
budgets and consent; development adds visibility, never authority); **every diagnostic has a code, a place and a
fix**; **check declared needs at build** (check the descriptor and `Craft.toml` against the ceilings before packing).

## 1. The author's path in one page

From a machine with `rustup` to a plugin running in EffectCraft in under ten minutes, about two of them the first
SDK build. The ten minutes is a release gate for the kit; it has not been measured.

```text
$ cargo install craft-ext --locked --git https://github.com/arnav-hiwarkar/plugins-craft-extensions --rev <full-kit-commit>
  Installed package `craft-ext v4.0.0` (executable `craft-ext`)

$ craft-ext new paper --template raster.effect
created paper/  raster.effect@1.0, graph path
  Craft.toml           id com.example.paper
  Cargo.toml           craft-plugin 4.0.0 at kit rev 1f3c9e0d (display prefix)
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
app     EffectCraft 2.4.0  development profile  session 7
build   wasm  debug
staged  com.example.paper 0.1.0  content 24934fd6  1 entry
bind    soft-light  raster.effect@1.0  slots layer.effects, adjustment.effects  no permissions
app     user turned entry on in Plugins (no permission sheet)
watch   src/ shaders/ assets/ presets/ locales/ Craft.toml   ctrl-c to stop
```

The effect appears under Effects ▸ Light ▸ Soft Light with a "Development build" badge. Edit and save:

```text
change  src/lib.rs
build   wasm  debug  4.6 s
staged  content 77a0d218  eligibility rechecked, still no permissions
swap    at idle  new uses take 77a0d218  2 placements still pinned to 24934fd6
```

When it is ready:

```text
$ craft-ext pack --twice
packed  paper-0.1.0.craftplugin  151 KiB
content 55a9c4e18a0d5e6c...  transport 8d02aa71c94e3b10...
reopen  installer parser ok, manifest matches build descriptor, 9 members indexed
$ craft-ext validate paper-0.1.0.craftplugin --level 5
content 55a9c4e1  level 5  148 passed  0 failed  0 skipped
```

Use the same full kit commit for tool and SDK. The example abbreviates display hashes.
The last build uses the project's release profile. Only the final report covers that file.
Install from the Plugins window and check the target's binding separately.

## 2. Project layout

```text
paper/
  Craft.toml               package identity, build settings, declared needs, no-code entries, permission reasons
  Cargo.toml               an ordinary crate, crate-type ["cdylib", "rlib"], depending on craft-plugin
  Cargo.lock               committed and required for Cargo projects
  rust-toolchain.toml      exact toolchain and the wasm32-unknown-unknown target
  src/                     Rust code; code entries are registered here with the Plugin builder
  shaders/                 *.wgsl for code entries and asset.shader entries
  assets/                  data the package carries: images, LUTs, models within package.member
  models/                  model packs built by `craft-ext pack model`; never packed into the plugin
  presets/                 <entry-id>/<preset-id>.toml, typed against the entry's parameters
  macros/                  <macro-id>.toml, asset.macro step lists
  locales/                 <tag>.toml per language; en is the default
  tests/                   tests on craft-plugin-test
    golden/                golden images (.exr) and audio (.wav, f32)
    states/                saved states and packages of earlier versions, for migration tests
    bench/                 saved bench baselines
```

`target/craft/` holds tool output: the module, its descriptor (`descriptor.bin`, with `descriptor.json` beside it for
reading), its split DWARF, native variants, staged packages, captures, validator reports and generated docs. It is
never packed.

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

[native]
helper_memory = "1 GiB"
helper_threads = 4

[store]
index_expected = "300 MiB"
index_schema = "paper"
index_version = 1

[licence]
key = "keys/publisher.pub"
features = ["print-looks"]

[entry.grain-panel.permissions.files]
reason = "Open a grain sample you choose."
optional = "Import sample"

[entry.grain-match.needs]
memory_max = "1 GiB"
device_step_alloc = "512 MiB"
layouts = ["rgba32f", "cmyka32f", "lab32f"]

[[asset]]
id = "warm-print"
kind = "asset.lut"
file = "assets/warm-print.cube"
name = "Warm Print"

[[asset]]
id = "denoise"
kind = "asset.model"
file = "assets/denoise.onnx"
name = "Denoise"
licence = "example-weights-1"

[[asset]]
id = "upscale"
kind = "asset.model"
pack = "models/upscale.craftmodel"
name = "Upscale"

[[shader]]
id = "ripple"
kind = "raster.effect"
file = "shaders/ripple.wgsl"
interface = "image"
time-dependent = true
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
| `package.id` (required) | Reverse-DNS id within `package.id` (3 to 128 bytes) of `[a-z0-9.-]`. `org.craft.*` and `com.craft.*` are refused (C0104). |
| `package.name`, `description` (required) | Display text or `@key` for a locale message. Description within `text.description` (400 scalar values). |
| `package.license` (required), `authors`, `homepage`, `source`, `help` | Shown in the Plugins window. `license` is an SPDX expression. |
| `package.icon`, `categories`, `default-locale` | SVG or PNG under `assets/` within `package.icon` (256 KiB); up to `package.categories` (4) registry tags; default `en`. |
| `build.profile`, `wasm-opt`, `features`, `panic-messages` | `speed` (default), `size` or `debug` (section 3); Binaryen after rustc, default true except `debug`; Cargo features for every build; panic text in release builds, default true. |
| `build.native` | Target triples for native variants ([native.md](native.md)). Empty excludes native members. |
| `native.helper_memory`, `native.helper_threads` | Declared needs of the native helper (D86); see "Declared needs" below. |
| `store.index_expected`, `store.index_schema`, `store.index_version` | Expected size and [retained index contract](persistence.md#plugin-store) (D65). Copy the schema pair unchanged into the manifest. Require both fields for retained access and reject a partial pair. |
| `licence.key`, `licence.features` | The publisher's public key file and the feature names a licence may grant (D68); see below. |
| `entry.<id>.permissions.<family>` | `reason` within `consent.reason` (240 Unicode scalar values), a narrower `scope`, `optional` naming the feature that needs it. Cannot add permissions ([permissions.md](permissions.md)). |
| `entry.<id>.needs` | Declared needs of one entry; see below. |
| `[[entry.<id>.models]]` | Bind `asset` to a local model ID, `required` to a boolean and `inputs` and `outputs` to ordered port names. For image ports declare axes, channels, colour space, alpha handling, output scale and border in `image`. A shared mapping applies to all raster ports. For distinct mappings key `image` by port. See [Soften](sdk-examples.md#local-model-variant). |
| `[[asset]]` | A no-code entry with `id`, an `asset.*` kind, name and optional category. Supply `file` for a member or `pack` for a separate model. An embedded model also requires a licence identity and any bounds the graph cannot supply. |
| `[[shader]]` | An `asset.shader` entry (section 9). |
| `[[static_entry]]` | Static description for a descriptor-free Wasm module or native-only entry (§12). One description per ID. |
| `test.tolerance`, `test.apps.<app>.tolerance`, `dev.app` | Default golden tolerances, overall and per app; default app for `craft-ext dev`. |

Use the resolved Cargo package version for Rust. With no Cargo project (including a data pack
or external module), require `[package].version` in `Craft.toml` instead. Reject competing sources.
Use semver within `package.version` (128 bytes). Write sizes with a binary unit
(`"512 MiB"`) in `Craft.toml`. The manifest stores bytes.

### Declared needs

The keys in [sdk.md section 3.4](sdk.md#34-crafttoml-in-brief) describe each entry and its resource requests.
`check` applies the ceilings in [limits.md](limits.md). The host checks the actual machine at admission. A raise
above a default needs the user's consent. Only the trusted host shows requested and free bytes.

- `entry.<id>.needs.memory_max` becomes `entries[].needs.memory_max` (C6101). Omission uses the shape's
  `call.memory`. Under `memory.declared`, Processors, Jobs and audio may request up to 4 GiB on desktop,
  Commands and Providers 512 MiB, Views and Tools 256 MiB. Hooks have a fixed budget. The module's
  `code.wasm.memory_max` must cover the largest Wasm entry requirement (C6111). It grants no other entry that size.
  For web report `Limit` per entry if the compiled memory can grow beyond that entry's budget.
  A 256 MiB module cannot bind a 64 MiB view on this bridge. Show the conflicting limits and
  check a smaller build. Never raise a sibling's budget automatically.
- The other resource keys stay under `entries[].needs`. `device_step_alloc` uses `device.step.alloc` (256 MiB,
  up to 2 GiB, C6102). `device_array` uses `device.array` (64 MiB, up to 1 GiB, C6103). `span_bytes` uses
  `span.bytes` (64 MiB, up to 1 GiB for whole frames, C6104). `vector_segments` uses `vector.segments`
  (1,000,000 segments, up to 16,000,000, C6105).
- `entry.<id>.needs.layouts` becomes `entries[].layouts` in preference order (D93). The host serves the first
  supported layout or explains why it cannot convert. Omission means `["rgba32f"]`.
  Other choices are `cmyka32f`, `lab32f`, `gray32f` and
  `spot:<n>` for `Layout::Spot(n)` with exactly n named inks. Unknown layouts fail C6110. The validator runs
  each declared layout and checks finite output (C7407).
- `native.helper_memory` and `native.helper_threads` go into `code.native[].resources` under the same field names.
  `helper.threads` defaults to 1 worker and allows up to 8 (C6106), subject to half the cores at admission.
  `helper.memory` defaults to 512 MiB. A request over the minimum `memory.pool` (1 GiB) warns about small
  machines (C6107). Charge resources once per helper under [`helper.count`](native.md#authority-and-placement), including during retirement.
- `store.index_expected` stays in `store`. Above `store.index` (256 MiB per library or project) or
  `store.index.user` (256 MiB per app profile), C6108 warns that the user will see a prompt with the size.
- `licence.key` names a file holding one Ed25519 public key (C0450). `licence.features` lists names matching
  `[a-z][a-z0-9-]*` (C0451).

### Registering entries and the descriptor export

Code entries are registered in Rust, next to the code, with the `Plugin` builder of [sdk.md](sdk.md) section 3.1
(D2, D51). The author writes one function that returns the builder and names it in `export!`. There is one builder
method per kind role, each taking the entry id first (`.effect("soft-light", SoftLight)`), and each type-checked
against its kind trait: `.effect` accepts only a `Raster` with `Inputs = Source`. Every code entry implements `Entry`
(`type Params`, `type Access`, `type Ext`) and one kind trait. Display data comes from builder modifiers (`.name`,
`.category`) or the locale keys `entry.<id>.name` and `param.<id>.name`; parameters from `#[derive(Params)]`;
extensions from `type Ext`; operations from `type Access`, as [permissions.md](permissions.md) section 3 specifies.

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
pub struct Settings {
    #[param(range = 0.0..=1.0, default = 0.5)]
    pub strength: f32,
    #[param(range = 0.0..=500.0, default = 18.0, unit = Unit::Px)]
    pub radius: f32,
}

pub struct SoftLight;

impl Entry for SoftLight {
    type Params = Settings;
    type Access = ();
    type Ext = ();
}

impl Raster for SoftLight {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let settings = cx.params();
        let src = g.read(inputs.source);
        let light = g.blur(g.highlights(src, 1.0 - settings.strength), cx.px(settings.radius));
        g.output(g.add_light(src, light, settings.strength))
    }
}

pub fn plugin() -> Plugin {
    Plugin::new().effect("soft-light", SoftLight).category("light")
}

craft_plugin::export!(plugin);
```

On Wasm `export!` emits the ABI exports of section 12, including the descriptor export `craft_descriptor`. That export runs
`plugin()`, turns the builder into the package descriptor (every entry with its kind and version, display data,
parameter schema, `requires` and `uses` extensions, operations, state version, placement data type and fallback) and
returns it in the wire's binary encoding. Each record carries the source location of the builder call that made it
(the builder methods are `#[track_caller]`), so `check` can point at a line. Tests load the same `plugin` function
(section 5).

A stateless entry takes a value, as above. A stateful one takes a constructor, for example
`.panel("grain-panel", GrainPanel::default)` or `.instrument("keys", Keys::default)`. A session entry that
derives signatures or embeddings from pixels registers `.derives(Derived::People)` immediately after its entry
(D97). The host shows that declaration at consent. The data stays in the scoped store, clears with it and leaves
only through a reviewed action. The declaration grants no access to pixels.

Reserve `[entry.<id>]` for configuration of generated entries. Use `[[static_entry]]` for a
complete static description, including its own needs and permission rows. Reject unresolved
configuration IDs and duplicate descriptions. The separate keys matter in both declaration
orders under [TOML 1.0](https://toml.io/en/v1.0.0#array-of-tables). Use the
[manifest order](engine.md#entry-order-and-references) for dispatch.

**Who runs it.** Only `craft-ext build`, once per build on the author's machine (D1, D40). It loads the module in
`craft-plugin-engine` with no host call served: `craft.host_call` is linked to a function that traps. The call gets
`describe.elapsed` (1 s) of wall time and `describe.memory` (64 MiB) of linear memory, and its result must fit
`wire.descriptor` (1 MiB). Apply [the export checks](engine.md#71-exports-and-the-import) from instantiation through the length-prefixed result.
`build` decodes the result, validates it against the wire registry and writes it under
`target/craft/`; `pack` writes `plugin.json` from it. A host, the installer and `craft-ext inspect` on a packed file
read only `plugin.json` and never run package code. There is no `describe` phase at run time.

| Failure of the descriptor export | Code |
|---|---|
| It attempted `craft.host_call`, including during initialization | C0120 |
| It ran past `describe.elapsed` (1 s) or grew past `describe.memory` (64 MiB) | C0121 |
| Its bytes lie outside linear memory or do not decode with the wire codec | C0122 |
| Other trap or panic. Report the build stage and host code only | C0123 |
| Its result is longer than `wire.descriptor` (1 MiB) | C0124 |

**Determinism.** The descriptor has no clock, randomness or host services. It follows builder order.
Keep the checked descriptor with the digest of the module that produced it. `pack --twice` compares descriptors
from two independent builds of the same source (C0430 on different bytes). Each build calls the export once if present.
Packing and validating reuse the result. A module without the export uses the checked `[[static_entry]]` rows instead.

**Mistakes the types cannot catch.** The builder is ordinary Rust, so these compile: a duplicate entry id (C0105), a
duplicate parameter id (C3001), an unknown kind or kind version (C1004), a default outside its range (C3002), a soft
range outside the hard range (C3003), an extension the kind does not take (C1031), a modifier on a kind it does not
apply to (C1032), a `menu`, `context` or `toolbar` path no bundled offer has (C1011). Each fails `craft-ext check`
with the builder call's file and line. The same checks run during `build`, before it writes the descriptor.
`test`, `dev` and `pack` require that checked result. Check declared kernel names (C4030) and input and output
names (C4031) against the descriptor at build. Validate each returned graph at run time, including names constructed inside a plan.
`test` and `validate` level 3 check the paths exercised and report the entry and operation.

### Saved schema inputs

For each accepted prior digest declare one `[[migration]]` per source profile in `Craft.toml`.
Here is the host-only mapping in [the upgrade example](persistence.md#one-upgrade-plan)
for [Diffusion](research/author-workflow.md).
The local fixture path is a build input. Do not package the path or the old module.

```toml
[[migration]]
entry = "diffusion"
source = "tests/states/diffusion-1.0.0.craftplugin"
profile = "default@1"
state = "keep"
data = "keep"
lanes = [{ from = "size", to = "radius", scale = 0.5, offset = 0.0 }]
```

Read the verified earlier manifest without executing it. Resolve the source entry,
require matching IDs and a declared profile, and emit its exact digest, package version,
kind major, profile, entry version, relevant source schemas and defaults in the target
entry's `migrations[]`. Check against the generated target descriptor. Each channel rule
is `keep` for identical schemas (including two absent channels) or `convert` for a
declared [Wasm phase](engine.md#pure-migration). With absent optional data keep absence.
For changed types require a declared conversion. A `convert` row requires a verified
package Wasm member, its revision and the target phase, even with native-only processing.
Reject ambiguous source versions for that phase. A converter never adds a processing variant.

Encode each row with `source`, `state`, `data` and `lanes`. Inside `source` use
`digest`, `version` (package), `kind` (versioned name), `profile`, `entry_version`,
`params` and the source `state` and `placement_data` schemas if present. Retain
any referenced choice, reference or blob declarations needed to validate old values.
Omission means absence, never a wildcard. IDs come from the enclosing package and
entry. Exclude older migration tables. Sort by digest bytes then profile bytes. Refuse
duplicates and check the final manifest size. Map `convert` to `migrate_state` or
`migrate_data` by channel. Require phase support in the checked module declaration.
Keep the row index local to this target entry. A version mismatch or missing private
schema cannot be cured by guessing a codec. A direct row can keep identical opaque
encoding when only the entry's public lanes changed.

Infer unchanged lanes by stable ID, new defaults and retired IDs from both schemas.
A mapped source is consumed once. Check one-to-one targets, domains, units, clock and
linear scale plus offset on base and keys. Apply only scale to speeds and tangent
offsets. Accept only transformations whose effects on the curve and links the host can
prove. Reject an unknown rule, duplicate match or incompatible `keep`. The editor
may refuse a particular project even when the rule is valid. Missing source rows
mean no upgrade from that digest. Test that refusal explicitly.

### The manifest, `plugin.json`

`craft-ext pack` writes it; nobody edits it. Its JSON Schema comes from `craft-plugin-wire`
(`craft-ext doc --schema manifest`). The fields are [engine.md](engine.md) section 3.2's; this table says where
each comes from. The excerpt omits unrelated fields and members and shortens hashes.

```json
{
  "format": 1, "api": 4, "wire_min": "4.0", "sdk": "4.0.0",
  "id": "com.example.paper", "version": "0.1.0",
  "name": "Paper", "description": "Soft light, paper grain and print looks.", "license": "MIT",
  "locales": { "default": "en", "available": ["en", "de"] },
  "licence": { "key": "ed25519:Hk3vQ0lK2m9yXc4tB8rN1sWfE6uJ5aZd7pG2hT0oVqI=", "features": ["print-looks"] },
  "store": { "index_expected": 314572800, "index_schema": "paper", "index_version": 1 },
  "code": {
    "wasm": { "path": "wasm/paper.wasm", "profile": "craft-wasm-1", "revision": 1, "memory_max": 1073741824 },
    "native": []
  },
  "entries": [
    {
      "id": "soft-light", "kind": "raster.effect@1.0", "version": 1, "name": "@entry.soft-light.name",
      "category": "light", "variants": ["wasm"], "paths": ["graph"],
      "params_hash": "b497c58e3afd5701",
      "params": [
        { "id": "strength", "type": "float", "default": 0.5, "range": [0.0, 1.0], "animate": true, "name": "@param.strength.name" },
        { "id": "radius", "type": "float", "unit": "px", "default": 18.0, "range": [0.0, 500.0], "animate": true, "name": "@param.radius.name" }
      ],
      "requires": [], "uses": [],
      "needs": {}, "layouts": ["rgba32f"],
      "operations": { "required": [], "optional": [] },
      "permissions": { "required": [], "optional": [] },
      "presets": ["presets/soft-light/warm.craftpreset"], "fallback": "marked-source", "proposed": []
    },
    {
      "id": "grain-match", "kind": "raster.effect@1.0", "version": 1, "variants": ["wasm"],
      "requires": ["temporal@1.0"], "uses": [],
      "needs": { "memory_max": 1073741824, "device_step_alloc": 536870912 }, "layouts": ["rgba32f", "cmyka32f", "lab32f"]
    },
    {
      "id": "keys", "kind": "audio.instrument@1.0", "version": 1, "variants": ["wasm"],
      "requires": ["streaming@1.0"], "uses": [],
      "stream": [{ "id": "samples", "slots": 128, "preload": 8192, "fade": 128 }]
    },
    { "id": "warm-print", "kind": "asset.lut@1.0", "version": 1, "variants": [], "name": "Warm Print", "file": "assets/warm-print.cube" },
    {
      "id": "denoise", "kind": "asset.model@1.0", "version": 1, "variants": [], "file": "assets/denoise.onnx",
      "model": { "profile": "craft-nn-1", "operators": 1, "weights": 108, "estimate": 1572972,
        "licence": "example-weights-1",
        "schema": { "inputs": [{"name":"noisy","type":"f32","shape":[1,3,256,256]}],
                    "outputs": [{"name":"clean","type":"f32","shape":[1,3,256,256]}] } }
    },
    {
      "id": "upscale", "kind": "asset.model@1.0", "version": 1, "variants": [],
      "pack": { "id": "com.example.paper.upscale", "version": 1, "content": "c41d07e2...", "profile": "craft-nn-1", "estimate": 1879048192,
        "licence": "example-upscale-2",
        "schema": { "inputs": [{"name":"source","type":"f16","shape":[1,3,256,256]}],
                    "outputs": [{"name":"result","type":"f16","shape":[1,3,512,512]}] } }
    }
  ],
  "members": [{ "path": "wasm/paper.wasm", "size": 151552, "sha256": "e0a4..." }]
}
```

| Field | Source | Notes |
|---|---|---|
| `format`, `api` | pack | Package grammar 1 and ABI 4. Compare `craft_abi()` only at authorized instantiation. |
| `wire_min` | pack, after merging all sources | The oldest registry that defines every kind, extension, operation and layout the package declares, including optional references ([engine.md](engine.md) section 2.3). |
| `sdk` | descriptor | Include the SDK version only when known. |
| `id`, `name`, `description`, `authors`, `license`, `homepage`, `source`, `help`, `icon`, `categories`; `version` | `Craft.toml`; resolved package version | See the single version source above. |
| `locales` | pack | From `locales/*.toml`. A missing key fails `check` (C0311). |
| `licence`, `store` | `Craft.toml` | The publisher key, inlined from the key file, and licence feature names. Expected index size in bytes and the declared index schema pair. |
| `code.wasm` | pack, descriptor | Present for portable execution or a private converter. Path is `wasm/<crate>.wasm`. `profile` is the verified feature profile. `revision` is the call descriptor revision of [engine.md](engine.md) section 7.2; `memory_max` from the module. |
| `code.native[]` | pack, `Craft.toml` | Variant records of [native.md](native.md) "One package", with `resources` from `[native]`. |
| `entries[].id`, `kind`, `version`, `name`, `category`, `icon`, `help`, `params` | descriptor; `Craft.toml` for assets, shaders and `[[static_entry]]` | `kind` carries its version as `@major.minor`. Params: stable ids, types, defaults, ranges, units, animation. |
| `entries[].requires`, `uses` | descriptor | Extensions, `name@major.minor`, from the entry's `Ext` type ([kinds.md](kinds.md) section 1.5). Binding compares them with each slot's offer. |
| `entries[].editor`, `apps`, `paths`, `contract` | builder and kind registry or static row | Validate [local references and typed modifiers](engine.md#entry-order-and-references) after collecting every entry. |
| `entries[].needs.memory_max`, other `needs`, `layouts` | `Craft.toml` | Entry memory in bytes, other resource requests and ordered colour layouts as in “Declared needs”. |
| `entries[].stream` | `AudioLayout::streams(id, StreamSpec { slots, preload, fade })` | One `{ id, slots, preload, fade }` record per declared set under `Req<Streaming>`. Check total `slots` against `stream.slots` (1,024 per placement) and `preload` against `stream.preload` (8,192 frames per region by default, up to 65,536). All counts are positive. `preload` uses source frames and `fade` uses output frames. |
| `entries[].derives` | `.derives(Derived::People)` | The session entry declares derived data about people. The host applies D97 even when the entry requests no sensitive document fields. |
| `entries[].starts_jobs`, `entries[].render_sources` | descriptor | From the [SDK modifiers](sdk.md#31-the-plugin-builder), or equivalent static entry rows for descriptor-free modules. Validate local endpoints and kinds. Require a Job for each start and an enqueue declaration on every named submitter. Inspect each route and include changes in consent comparison. |
| `entries[].children`, `entries[].feedback` | raster descriptor | Check declared child ids, exact built-in revisions and typed recipe field roles. Reject missing package children, recursive expansion, ambiguous remap fields, unsupported stream clocks, zero intervals and invalid lag depth. Recheck each placement against the effective offer. |
| `entries[].params_hash`, `slots`, `shaders`, `assets`, `file` | descriptor and package members | Parameter block layout hash, requested slots, shader records and resource paths. An embedded asset has a member path in `file`. |
| `entries[].state`, `placement_data`, `preset_state`, `migrations[]` | kind codec, `.data::<T>()`, `.preset_state(..)` and [saved schema inputs](#saved-schema-inputs) | Opaque schema and `max_bytes` use the entry version. Typed value ID, version and schema are independent. Check the selected portable channel and direct conversion rows. |
| `entries[].operations`, `fallback` | descriptor | Required and optional operations, `name@major`, and the kind's preview fallback. Final output follows [persistence §4](persistence.md#4-fallbacks-by-kind). |
| `entries[].permissions` | descriptor, narrowed by `Craft.toml` | Derived from `Access` and `Ext`; reasons and narrower scopes from `Craft.toml`. `common::OwnData` and `common::OwnFrames` add no permission row; they add the plain consent line of D60. |
| `records[]` | descriptor | Each session record has a stable ID, schema version, typed schema, binding class, lifetime, writers and readers. Validate entry references, roles, writer membership in the reader set and size bounds. Show the routes in `inspect`. Records carry no grants (D117). |
| `entries[].models[]` | entry configuration checked against descriptor | Require `inference@1` on a supported kind. Each `edges` row names this asset's `output`, target `asset` and `input`. Validate types, axes, bounds and both identities. Check each `helpers` row by local id, operation, version, port schemas and parameters. Treat helper IDs as edge endpoints in the same consumer namespace. |
| `entries[].model`, `pack` | check, pack | Each declares profile, licence identity, ordered input and output schema with bounded dimensions, and memory estimate. An embedded member adds converted compute node count and weight bytes. A separate pack adds its id, version and content identity. |
| `entries[].variants`, `presets` | pack | Code variants holding the entry; presets checked against `params` and packed as `presets/<entry>/*.craftpreset` (D54). |
| `entries[].proposed` | descriptor | Proposed extensions, operations or kinds used (section 11). Non-empty means development only. |
| `members[]` | pack | Every member but `plugin.json`: canonical path, size, SHA-256. |

The content digest covers every file including the manifest ([engine.md section 3.3](engine.md#33-content-digest)).
The manifest omits its own digest.

For design entries preserve the profile on the declaration it qualifies. `craft-ext check`
and the host binder apply the same rules to each build target.

- Keep `public-choice@1` with the widget state schema. Require `shared@1`, the fixed
  `PublicChoice` record and a valid question and option table. A generic shared record
  cannot request the [native tally](kinds.md#elementwidget1).
- Record [`vector-paths@1`](document-api.md#static-vector-transfer) separately on send and
  receive operations. Require the corresponding vector read or creation capability. A package
  with one sender and one receiver cannot pool those operations across entries.
- Record [`document-rows@1`](document-api.md#76-table) on the requested row operations.
  Report an unsatisfied sheet requirement even if the host offers every document row operation.

Source locations stay in `target/craft/descriptor.bin` for `check` and never reach `plugin.json`.

## 3. `craft-ext` command reference

Thirteen commands (D5). New needs are flags or subcommands of these thirteen; there is no fourteenth. Each takes
`-C <dir>` (project, default `.`), `--json` (one report on stdout with the same codes, one per event for `dev`), `--quiet` and
`--color auto|always|never`.

Exit codes: **0** success, warnings may have been printed; **1** problems found (a failed check, test, validation
or comparison); **2** usage error; **3** toolchain or environment problem (missing target, wrong toolchain, no GPU
when one was required); **4** the app could not be reached or refused the session; **5** internal error in
`craft-ext`, with a report path.

Diagnostic codes by thousand: C0 package, manifest, archive, descriptor, locales, licences; C1 kinds, extensions,
offers, slots, versions; C2 permissions and operations; C3 parameters, presets, state, migration, macros; C4 plans,
kernels, shaders, buffers, models; C5 views, tools, accessibility; C6 traps, panics, budgets, determinism, declared
needs; C7 validator checks, one code each; C8 build and toolchain; C9 dev link and apps.

### `new`

```text
craft-ext new <name> [--template <kind>|asset-pack|multi] [--path graph|shader|kernel] [--id <package id>] [--allow-unpublished]
craft-ext new --list
```

Writes a project with the kit pinned by exact git rev, kept from `cli/new.rs` and `cli/kit.rs` with the refusal of a
rev on no remote branch unless `--allow-unpublished`. It writes `Craft.toml`, `rust-toolchain.toml`, a test file and
the CI workflow of section 13. Templates are named by kind, so the author learns one vocabulary:

| Template | Writes |
|---|---|
| `raster.effect` (default), `raster.generator`, `raster.transition` | `--path graph` (host kernels), `shader` (WGSL) or `kernel` (SIMD Wasm) |
| `color.transform`, `vector.effect`, `material.node`, `paint.brush`, `motion.modifier`; `audio.effect`, `audio.instrument`, `note.effect` | Processor with family features set; audio ones prepared, with block-size, late-block and latency tests |
| `command`, `job`, `hook.event`, `hook.check` | Session entry with a fixture document; the job checkpoints a cursor and has a resume test |
| `ui.panel`, `ui.inspector`, `tool.pointer`; `text.checker`, `doc.checker`, `io.importer`, `io.exporter` | View or tool with a semantic UI test; provider with findings, fixes or staged output; the exporter has an all-or-none publication test |
| `table.function`, `expr.function`, `element.object` | Pure function with property tests; element with fallback |
| `asset-pack`, `asset.shader` | No Rust: `Craft.toml` with `assets/`, `presets/`, `macros/` or `shaders/` |
| `multi` | An effect, a panel that edits its parameters, and a command |

It checks the toolchain first. Exits 0, 2, 3 (with the exact `rustup` line when the target is missing). Output:
section 1.

### `check`

```text
craft-ext check [--offer <app>|<file>]... [--all-offers] [--previous <old.craftplugin>]... [--fix]
```

For an author's project, build stale inputs first unless `--no-build` was requested by `pack`.
Read the checked descriptor, merge `Craft.toml` and bind each entry with the adapter's binder
([adapter.md section 6](adapter.md#6-the-offer)). Binding reads only data. Use `dev.app` when set, otherwise
`--all-offers`. A file selects one build target. `inspect` and `validate` resolve `--offer` the same way. An app id selects the installed build's offer or, if absent,
the bundled offers for that app. Show each app and target separately.
Report every matching slot, missing optional features and the reasons for a failed match. A valid unmatched pair is a result. Fail `check` if the package binds nowhere across
the chosen offers. A release with prior support also needs the `--previous` comparison below.
A malformed declaration fails regardless of other successes. Check the following items.

- From the registry, the mistakes of section 2 that the types cannot catch.
- Per entry, app and target, report kind or version not hosted (C1002), required extension not offered
  (C1030, naming the extension), slot missing (C1010), family missing (C1020), operation not offered (C2003),
  permission narrowed away in `Craft.toml` (C2011), refused network, local-service or device operations
  (C2050, D67), parameter type the kind refuses (C3004), preset off schema (C3101), missing
  locale key (C0311), literal label in an entry with locales (C5104, from [ui.md](ui.md) 1.4), shader errors (C4xxx).
- Declared needs over their ceilings (C6101 to C6111, section 2) and the licence key (C0450, C0451).
- Check each `asset.model` and any separate pack with the installer's static reader and shape checker.
  Match the pack digest, licence, profile and tensor schema. A reference alone leaves the dependency unresolved.
  The model checks below apply to both forms.
- Every `asset.macro` step against each offer: the command exists and binds, its arguments match its `Params`
  (C3110), and each recorded answer matches its question (C3111); see section 12.

**Model validation (D123).** Use the conversion and memory rules of
[compute.md section 9](compute.md#9-host-services) and the [model study](needs/models.md#4-operator-set).
Neither check nor install evaluates the model. The Paper manifest excerpt shows asset records only
for the two models. Their presence gives no entry the right to call them. Check the
[Soften binding](sdk-examples.md#local-model-variant) and the [Track binding](sdk-examples.md#using-a-motion-model-in-a-job)
separately. For a descriptor-free `[[static_entry]]` use nested `[[static_entry.models]]` on that table without
an ID segment.

For an embedded graph infer tensor names, order, types and fixed dimensions from the verified member. Bind
dynamic dimensions to author-declared maxima. Refuse a missing bound, contradictory declaration or absent
licence identity. For a separate pack the author supplies the complete local pack at build time. Check its
`model.json` against the graph, copy its schema and licence into the consumer descriptor and pin its content.
The check on an already packed consumer without the pack verifies only the reference. It cannot certify
compatibility. Installation may retain that consumer as unavailable. Before binding, compare the declared
schema and licence as well as the digest and profile with the independently verified pack. Test a wrong
output order and a different licence with unchanged dimensions. Neither can activate the consumer. A licence
label identifies the declared terms and cannot authorize an operation or unlock a paid feature.

1. Apply [portable import](compute.md#inference-service) to each actual graph. Enforce `nn.graph` before
   decoding. Admit only supported source semantics within opsets 7–19. Reject disallowed nodes even when
   unreachable. Count the lowered operations before scheduling against `nn.nodes` (C4103). Count decoded
   constants in initializers, literal nodes and external ranges before and after folding against `nn.weights`
   (C4105). Print both totals, the final weight bytes and the separate archive and expanded totals.
2. Validate each converted operator, attributes and operand types. Cover sampling at computed coordinates,
   indexed gathers and ordered scatters, recurrent cells, convolution with computed weights and constant-k
   top-k selection. Reject unsupported operators, other domains, graph branches, loops and in-graph signal
   transforms (C4100). Direct authors to split graphs, run loops in plugin code and use host transform helpers.
   Check f32, f16 and static or dynamic 8-bit quantisation against each operator's type rules (C4101).
3. Prove shape bounds and validate the declared preprocessing steps for resize, padding to a multiple,
   normalisation and layout. Data-dependent outputs require a declared maximum and a returned count (C4102).
   Bound intermediates too. The host slices attention scores that would exceed `nn.tensor` (1 GiB per tensor).
   Reject remaining oversized tensors (C4104), naming the node, shape and byte count. Use the host or device
   budget for model tensors, independently of the shader storage array limit.
4. Print compute nodes, weight types and bytes, largest logical tensor and the portable estimate at
   the maximum legal step of each declared symbol before backend fusion, tiling or slicing. Add final
   decoded weight bytes to peak live non-weight tensor bytes.
   Use topological order with ties broken by graph order. Count inputs from the start, results from creation
   through their last read and final outputs through return. Count reads and new outputs together and aliases once.
5. Keep that portable figure independent of the offer. For CPU and GPU schedules, show work and peak RAM and device bytes at the maximum declared shape and the
   minimum legal tile. Include simultaneous packed and expanded weights, alignment, padding, overlaps, scratch,
   copies, conversions, validation and pending submissions. Report C4106 for unbounded workspace. Install repeats
   the static checks and reports the same estimates for the same offer.
6. At admission recompute the peaks for actual shapes, backend and concurrency. Charge host tensors to the host
   and device pools. `needs.memory_max` limits the guest's own linear memory. Retained device state counts
   against its owning session or Job across calls. Report an unsupported helper at bind and a missing
   model as a dependency blocking activation. Withhold just the affected feature on an optional miss. Report the first failing asset,
   source node, port and limit. Exclude input values, prompts, tensors and local paths from receipts.

`--previous` is a static comparison. It never adds a route. Compare permissions, scopes, derived data declarations, removed entries, parameter types,
state changes without a migration (C3201) and raised needs. Report withdrawn support explicitly.
Reject a changed authored schema at an unchanged version or a missing promised conversion.
Report a deliberate withdrawal separately from a successful conversion.

Resolve the supported prior-release inventory from the archive independently of
candidate input selection. Require a verified package and paired offers for each
supported prior release. Missing inputs fail the release check. For each `check --previous`
input take every supported **release pair** (entry, app, target, slot) from that inventory.
Include promised optional paths. Bind both
packages against both generations of that target's offer. Compare the old result on the
released offer with the new result on the candidate offer. The two cross-checks identify
losses caused by the package, the adapter or their combination. Never shrink the baseline
to the targets selected for exploration.

List every lost pair and path. Exit 1 for any loss without an exact retirement in
`offers/<app>.breaks.toml` naming the pair, affected path if any, reason and app version
under [adapter §6.3](adapter.md#63-how-ci-fails-on-a-breaking-change). Another entry,
target or surviving slot cannot cover it. Report other optional losses as diagnostics.
A retirement cannot waive the requirement to bind somewhere or restore a withdrawn route.

`--fix` can scaffold missing locale keys and reason text for review.
It cannot invent a route, change a fixture,
widen a permission or raise a need. After a fix, recheck the changed inputs. Exits 0, 1, 3.

```text
$ craft-ext check --offer offers/effectcraft.desktop.json --offer offers/photocraft.desktop.json --offer offers/wordcraft.desktop.json
soft-light  raster.effect@1.0
  effectcraft desktop 2.4  bound  layer.effects, adjustment.effects
  photocraft desktop 1.9   bound  layer.smart-filters
  wordcraft desktop 3.1    not hosted  C1002 no slot hosts raster.effect@1.0
grain-match  raster.effect@1.0  requires temporal@1.0  needs memory_max 1 GiB, device_step_alloc 512 MiB
  effectcraft desktop 2.4  bound  layer.effects  layouts rgba32f
  photocraft desktop 1.9   not hosted  C1030 layer.smart-filters does not offer temporal@1.0
                   src/lib.rs:64:10  .effect("grain-match", GrainMatch)
                   help: if the entry can run on one frame, change Req<Temporal> to Opt<Temporal> in its Ext type
grain-panel  ui.panel@1.0
  effectcraft desktop 2.4  bound  dock
  photocraft desktop 1.9   not hosted  C2003 operation tx.keys_set@1 not offered
                   src/lib.rs:65:10  .panel("grain-panel", GrainPanel::default)
                   help: move keyframing into its own entry, or keep this one out of photocraft with .apps(..)
denoise  asset.model@1.0  craft-nn-1
  1 compute node after conversion  weights f32 108 bytes  largest tensor 786432 bytes
  portable estimate 1572972 bytes = 108 + 2 × 786432 at fixed 256x256
  backend schedules omitted from this excerpt
upscale  asset.model@1.0  negative test with a replacement graph
  C4100 operator Loop is not in craft-nn-1  node 117 "refine/loop"
        help: export the loop body as a separate graph and run the loop in the plugin
excerpt: 1 error, 3 not hosted, 0 warnings
```

The [Soften graph](sdk-examples.md#local-model-variant) has 27 f32 coefficients and two simultaneous
3 × 256 × 256 f32 tensors. This is the logical graph estimate. Include the source, colour conversion,
alpha, tile overlap and backend workspace separately for actual admission. The failing `upscale` input
is a mutation of the example. Never write it as a verified pack.

### `build`

```text
craft-ext build [--profile speed|size|debug] [--native [--target <triple>]...] [--features <f,...>] [--no-wasm-opt]
craft-ext build --module <file.wasm>

$ craft-ext build --native --target aarch64-apple-darwin
wasm    speed  craft-wasm-1  612 KiB -> 148 KiB                                       31.0 s
describe  craft_descriptor  1 entry  no host call  checked  target/craft/descriptor.bin   0.02 s
shader  shaders/grain.wgsl  ok  2 entry points
native  aarch64-apple-darwin  dylib 402 KiB  load closure: libSystem.B.dylib           44.8 s
```

Exits 0, 1 (compile, shader, profile, descriptor or check error), 3 (missing target, linker or SDK).

For a Wasm target run `cargo build --lib` for `wasm32-unknown-unknown`, then apply `wasm-opt`, the profile check, the
descriptor, `check`'s registry rules, shaders and native variants, in that order. Artifact discovery from Cargo's JSON
messages and the single-cdylib rule are kept from `cli/build.rs`. `build --module <file.wasm>` skips Cargo and runs
the same post-processing on a module built by another toolchain (section 12).

**Target.** `wasm32-unknown-unknown`, because it keeps `std` and imports nothing by itself; `wasm32v1-none` is
`no_std` only. Since Rust 1.82 the `wasm32` targets enable `multivalue` and `reference-types` by default (LLVM 19).
The profile includes both, so `std` needs no rebuild.

**Craft Wasm profile 1** (`craft-wasm-1`, D3, D41), the only profile of API 4:

| Allowed | Refused (C8012 names the first function using it) |
|---|---|
| MVP, `mutable-globals`, `sign-ext`, `nontrapping-fptoint`, `bulk-memory`, `multivalue`, `reference-types` for function tables only (no host reference crosses the boundary), `simd128` | `relaxed-simd` (results differ between machines, which breaks content caching, goldens and preview-export parity); `atomics` and shared memory (the host runs pools of instances instead); `memory64`; `multi-memory`; `exception-handling`; `tail-call`; `gc`; the component model; a start function; any import but `craft.host_call` |

`build` passes `-C target-feature=+simd128,+bulk-memory,+nontrapping-fptoint,+sign-ext,+mutable-globals` through
`CARGO_ENCODED_RUSTFLAGS` (kept from `cli/build.rs:11`), so the per-plugin `.cargo/config.toml` of the archived
reference plugins goes. SIMD through `core::arch::wasm32` is always available.

| Profile | rustc | wasm-opt | DWARF |
|---|---|---|---|
| `speed` | `opt-level=3`, `lto=fat`, `codegen-units=1`, `panic=abort` | `-O3` | split to `target/craft/<name>.debug.wasm` |
| `size` | `opt-level=s`, otherwise as `speed` | `-Oz` | split |
| `debug` | `opt-level=1`, `debug=2`, `panic=abort` | none | split before description and staging |

`wasm-opt` runs in process through the `wasm-opt` crate with features set to exactly the profile.

**Descriptor.** For a Wasm module with an export, `build` then instantiates the optimised module, the bytes that will ship, in `craft-plugin-engine`
with no host call served and calls `craft_descriptor` once (section 2). It decodes the reply, validates it against
the wire registry, runs `check`'s registry rules on it and writes `target/craft/descriptor.bin` and
`descriptor.json`. Any failure of section 2's table (C0120 to C0124) or a registry error fails the build and writes
nothing. Native builds use the declared target features. They supply no executable descriptor.
For native-only entries use static [entry rows](#the-abi-contract-for-non-rust-guests). Skip Wasm only if no entry needs portable
execution or private conversion. Require the selected native artifacts.
Missing portable build output for a declared Wasm entry fails packaging. A failed compilation
cannot convert a package into a native-only one.

**Reproducibility.** `--remap-path-prefix` for the project, Cargo home and rustup home; `CARGO_INCREMENTAL=0`; toolchain
from `rust-toolchain.toml`; lock file required for Cargo builds. Enforce `package.shaders` and the per-member `shader.module` size at build, pack and install.
Validate every declared shader under [§9](#9-shader-authoring). Native variants follow [native.md](native.md): `--native` builds the host triple, `--target` others, each
in its own target directory; a missing linker or SDK exits 3.

### `test`

```text
craft-ext test [<filter>] [--native-only] [--wasm-only] [--app <app>]... [--bless] [--gpu require|allow|off] [-- <cargo args>]
```

For Rust projects run `check` and pack once. Run `cargo test` against the builder and again
with `CRAFT_TEST_RUNTIME=wasm` against that package. `--native-only` here selects the local
Rust test pass, never the native helper. `--wasm-only` selects the second. They are mutually
exclusive. For projects without a Rust harness use `validate` and the applicable data or
module fixtures. Report routes that cannot run. `--app` adds a run inside the app, headless (section 5), including a
Job's pause and resume and a Processor's stale-data path. `--bless` rewrites the goldens that differ and lists them.
`--gpu require` fails instead of skipping GPU cases when no adapter exists, closing the silent skip the EffectCraft
audit found. Exits 0, 1, 3, 4. Output: section 1 and section 5.

### `pack`

```text
craft-ext pack [--out <dir>] [--twice] [--no-build]
craft-ext pack model <graph> --id <pack id> --version <n> --license <identity> [--schema <file>] [--data <file>]... [--out <file.craftmodel>]
craft-ext pack licence --key <secret key> --package <id> [--features <f,...>] [--until <date>|--trial <date>]
                       [--install-code <code>] [--out <file.craftlicence>]
craft-ext pack licence --new-key <dir>
```

**A package.** Run `check`, building first if needed. Write `<name>-<version>.craftplugin`
in `--out` or the project root. Use the project slug generated by `new` or the package ID
for a project with no slug. Return the exact output path in the local pack report. `--no-build` refuses stale inputs or a descriptor for a
different module. It never starts a build. Write `plugin.json` from the checked descriptor and `Craft.toml` without calling the export.
Write a deterministic ZIP: paths sorted by UTF-8 bytes, timestamp 1980-01-01 00:00:00, fixed
attributes, deflate level 9, no directory records, symlinks or extra fields. A member larger than `package.member`
(256 MiB) fails (C0440; for a model the help names `pack model`). Model packs under `models/` are never members; the
manifest records each one's id and content identity. Reopen the file with the installer's parser from
`craft-plugin-engine` and verify the content index, every member digest and the manifest against the descriptor.
`--twice` compares two fresh builds in separate directories. Fail on different descriptors (C0430) or content
identities (C0420). Refuse `--no-build` or a code input the tool cannot independently
rebuild twice. Copying an external `--module` or native library twice proves nothing
about its producer. For code-free packages regenerate both packages from source.
Print the content identity and the transport digest (SHA-256 of the file), as in section 1.

Refuse precompiled Wasm artifacts and compiler caches at pack, inspection and install. The Wasm path accepts
only the declared core module under the static profile. Check declared native libraries separately. Assets never supply runtime cache entries (D116).

**A model pack** (D123). Require a positive version and the exact licence identity. Supply `--schema`
for bounds or interface details absent from the graph. Use `--data` once per external member, indexed by
its unique basename. Never follow a path from the graph. Refuse missing or unused members. Generate
[`model.json`](compute.md#inference-service) with the portable count, bytes, schema and estimate.
Write and reopen under [engine §3.1](engine.md#31-archive-layout). Check archive and expanded totals
independently against `model.pack` (C0441), then verify the content digest. A pack holds one graph. The user installs the pack from the Plugins window. Until the pack passes
verification, its consumers show the missing dependency and a local install action. Plugins never download it.

**A licence file for testing** (D68). `pack licence` signs the [versioned bytes](permissions.md#licence-files)
with the publisher's Ed25519 secret key. Include the purpose and format, package id,
features, a term (`--until`, or `--trial` for a trial that ends on that date) and, with
`--install-code`, the per-installation code the host shows the user. Features must be among the manifest's
`licence.features` (C0451). Reject duplicates and sort the explicit list before signing.
Omitting `--features` signs an empty list for either term. The signer, inspector and host
use the shared canonical codec and the [same inclusive UTC date](permissions.md#licence-files).
Compare pack output with the frozen signed fixture at the first licence gate. `--new-key`
writes `publisher.key` (secret, mode 0600) and `publisher.pub` into `<dir>`.
Neither a `--key` nor a `--new-key` directory may lie inside the project, so a secret key can never be packed
(C0452). This is the same file a vendor makes for a customer; `craft-ext` contacts no service. `inspect` verifies one.

Exits 0, 1 (C0xxx, C4xxx), 3.

### `inspect`

```text
craft-ext inspect [<file.craftplugin>|<file.craftmodel>|<dir>] [--offer <app>|<file>]... [--members] [--wasm] [--symbolize <report.json>]
craft-ext inspect <file.craftlicence> --package <file.craftplugin> [--install-code <code>] [--on <date>]

$ craft-ext inspect paper-0.1.0.craftplugin --offer filmcraft
com.example.paper 0.1.0  api 4  wire_min 4.0  revision 1  sdk 4.0.0  content 3b9e1c4f  151 KiB
  soft-light   raster.effect@1.0  2 params  no permissions                 filmcraft: bound clip.effects
  grain-match  raster.effect@1.0  needs memory_max 1 GiB  layouts rgba32f, cmyka32f, lab32f
                                  "Analyses the layers you apply it to"      filmcraft: bound clip.effects
  warm-print   asset.lut@1.0      33^3 cube                                  filmcraft: bound grade.luts
  upscale      asset.model@1.0    needs model pack com.example.paper.upscale c41d07e2  not installed here
  wasm/paper.wasm  148 KiB  craft-wasm-1  imports craft.host_call  memory max 1 GiB
  licence key ed25519:Hk3v...  features print-looks   store index expected 300 MiB

$ craft-ext inspect paper.craftlicence --package paper-0.1.0.craftplugin --on 2027-03-01
signature ok  package com.example.paper  publisher key matches
entitlement  Licensed { features: ["print-looks"], until: 2027-12-31 }
```

Static view of any package, model pack or licence, never running guest code. For a package it reads `plugin.json`
of a packed file, or `target/craft/descriptor.bin` of a project, and shows identity, entries, kinds, extensions,
parameters, permissions with reasons and the plain lines of `OwnData` and `OwnFrames`, declared needs and layouts,
model packs needed, binding per offer, members and sizes, Wasm imports, exports, features and memory limits, native
variant records with their resources. Checking a packed file against an app's offer is `inspect --offer`; for a
project it is `check --offer`. For a licence it runs the host's own verifier and prints the `Entitlement` an entry
would read (`Licensed { features, until }`, `Trial { features, until }` or `None`), with the reason for `None`: bad signature,
wrong purpose, unknown format, another package, another publisher key, term over on the `--on` date, or another installation code. `--symbolize`
requires a verified `.craftplugin` file and matching local symbols (section 7). Exits 0, 1 (the file fails verification or the licence does
not verify), 2.

### `validate`

```text
craft-ext validate [<file.craftplugin>] [--level 1..10] [--offer <app>|<file>]... [--app <app>] [--previous <old>]...
                   [--seed <u64>] [--only <C7xxx>,...] [--repeat <n>] [--duration <minutes>] [--self-test]

$ craft-ext validate --level 7 --previous tests/states/paper-0.0.9.craftplugin
fail  C7602 soft-light state 1 -> 2: target schema mismatch
      fixture tint-v1   seed 0x5f21c3a9   private conversion, capture unavailable
level 7  212 checks  211 passed  1 failed  0 skipped                                  1 m 38 s
```

Without a file, pack the project first. With a file, verify and test those exact bytes.
Never rebuild it or execute a project script in file mode. Read only matching build
evidence and explicitly selected test inputs from the author project. Default level 5.
Start each independent case fresh. Record content, selected scope, level, seed, kit rev,
offer digest, target, engine, host build and each result in a separate report under
`target/craft/validate/<content>/`. Keep failures and incomplete runs.

Distinguish pass, fail, inapplicable and missing evidence. An asset has no ABI call.
An unmatched target has a binding result and no measured execution. A requested app
with no exercised route cannot pass. Use 1 for a failed assertion or missing promised
fixture, 3 for missing required environment or build evidence and 4 for a refused or
unreachable runner. Only a completed requested scope can return 0. `--only` selects
a partial report. Always run verification and the selected cases' prerequisites.
A partial run cannot certify the whole level.

### `dev`

```text
craft-ext dev [--app <app>] [--entry <id>]... [--no-watch] [--debug-info] [--native-wait] [--capture-on-trap]
```

Default to the debug profile. Check against the connected target, pack and stage the
verified file (§4). `--entry` restricts requested new defaults, never the packaged rows.
A failed watch iteration reports its code and keeps watching. `--no-watch` runs once.
Exits 0 on clean stop or successful single stage, 1 on a failed single build or check, 3, 4 (`C9001 EffectCraft is not in developer mode: Plugins window ▸ Developer`).

### `run`

```text
craft-ext run <entry> [--set <param>=<value>]... [--input <file>|--pattern <name>] [--size WxH] [--time <s>]
                      [--doc <fixture.json>] [--out <file>] [--gpu|--cpu] [--rounds <n>] [--layout <layout>]
craft-ext run --window [<entry>|<file.wgsl>]
craft-ext run --capture <call.crec>|<job capture folder> [--from-unit <n>] [--rebuild] [--debug]

$ craft-ext run soft-light --pattern ramp --size 1920x1080 --set strength=0.8 --out out.exr
soft-light  plan 0.04 ms  cpu 7.1 ms  wrote out.exr 1920x1080 rgba32f
```

One invocation on the fake host, outside any app. An invocation can include several calls. Explicit local input and output are confined to the
chosen invocation. Supplying arbitrary files disables raw diagnostics and fixture replay capture. It replaces `render`: an effect renders to `--out` in its default or a
declared `--layout`, a command runs on `--doc` and writes the result, a provider prints its answer, a Job runs unit
by unit and prints each checkpoint's cursor size against `job.cursor` (1 MiB). `--window` is the playground
(section 9). `--capture` replays a captured call, or every unit of a captured Job in order, reporting from
unit `n` with `--from-unit` after reconstructing its segment (section 7). Exits 0, 1 (the call failed), 2, 3.

### `bench`

```text
craft-ext bench [<entry>]... [--size WxH]... [--block <frames>]... [--rounds <n>] [--save <file>] [--compare <file>] [--threshold <percent>]
craft-ext bench --set audio [--save <file>] [--compare <file>]
```

Report cold compile, authenticated load, first instance and first validated output separately
from warm plans, guest calls, host kernels, device completion and presentation. Use the
[fixture receipt](research/performance-review.md#comparison-fixtures), including unexpected
refusals, cancelled work and censored timings. Under `--save` retain the ordered local measurements
and exact baseline identity. Never put executable paths or launch instructions in the receipt.

For `--compare` resolve the matching baseline independently from authorized local fixtures.
Use [compute §14](compute.md#comparison-protocol) for paired reruns. `--rounds` sets measured
pairs per short batch. `--threshold` changes the relative screen (default `bench.regression`)
for local investigation only. A custom threshold cannot qualify a release.
Exit 1 for failed checks, a missed required target or confirmed regression. Exit 3 for an unavailable
baseline, mismatched environment, insufficient data or inconclusive comparison. Preserve any known
failure over incomplete evidence. Exit 0 for successful collection or a completed passing comparison.
A collection alone establishes no qualification.

**`craft-ext bench --set audio`** runs P1 to P21 of the [audio proof set](needs/audio-proof.md#5-the-proof-set).
The case id selects the workload, rate and block schedule, run length and proposed pass line from that study.
Use the corrected timing and streaming rules in [engine.md section 11.6](engine.md#116-live-audio-timing)
and section 6.6 (D109–110, D120–121). P17 keeps valid late output only for an authorized open destination.

| Cases | Workloads |
|---|---|
| P1 to P5 | P1 empty call and chain, P2 channel strip, P3 denormal tail, P4 oversampled saturation, P5 neural amp |
| P6 to P10 | P6 convolution, P7 spectral processing, P8 reverb, P9 analogue voice, P10 wavetable and dense events |
| P11 to P14 | P11 event precision, P12 stream mixing and copies, P13 cold disk and offline playback, P14 preload pressure |
| P15 to P18 | P15 helper round trip, P16 helper scaling, P17 overruns and preemption, P18 session soak |
| P19 to P21 | P19 future worklet trial only, P20 memory at arm, P21 sample agreement |

Compare the same source on guarded Wasm and native with the machine's full vector set. Interleave runs on one
core per CPU family for matched kernel runs only. Use the actual reserved topology for
graphs, contention and devices. Keep production interruption enabled. Record the CPU, browser or disk where relevant,
rate, block sizes, flush mode, ratio to native and median, 99.9th percentile and maximum share of the device
period. Report missing cases and platforms explicitly. A partial run cannot qualify the set.

For P3 and P19, check `cx.flushes_denormals()` in `prepare` and the software flush in `craft::dsp` on the web.
P11 checks exact frames, per-sample interpolation and ramp phase across splits. Exercise note ids,
`NoteEnd`, `Choke`, `Midi` and per-note expression and modulation ramps within `audio.events` (4,096 events
per direction per graph block per placement). Record P12–14 admission failures apart from timing results.
P17 separates elapsed time from the call's own thread time. Preemption alone
must never trigger a bypass. P21 includes the decaying tail and checks `audio.agreement` (−120 dBFS across
engines, identical bits on one engine). Save the results on a quiet machine for a speed claim.

Example collection followed by a matched rerun after changing the candidate build

```text
$ craft-ext bench soft-light --size 1920x1080 --size 3840x2160 --rounds 32 --save base.json
$ craft-ext bench soft-light --size 1920x1080 --size 3840x2160 --rounds 32 --compare base.json
```

### `doc`

```text
craft-ext doc [--open] [--sdk] [--app <app>] [--explain <code>]
              [--schema manifest|offer|model|licence|report|receipt] [--header c|zig|assemblyscript]
```

Bare `doc` writes the package's own reference to `target/craft/doc/`. `--sdk` opens the offline SDK and kind
reference, `--app` the guide generated from an offer, `--explain` one error code's page, `--schema` a JSON Schema
(`report` is the validator report; `receipt` is the per-call record of D50), `--header` the ABI headers for other
languages (section 12). `craft-ext doc --explain C2003` prints the page: "Operation not offered. An entry uses an
operation the app's offer lacks. Move that use into its own entry, or keep the entry out of the app with
`.apps(..)`." Exits 0, 2.

### `offers`

```text
craft-ext offers list | show <app> [--kind <kind>] | pull --app <app> | diff <a> <b> | table [--markdown] [--check <file>]
```

Each build target has its own `offers/<app>.<target>.json`, including the default target (D105).
[The adapter](adapter.md#6-the-offer) generates and embeds it. The CLI bundles released offers. `pull` reads
a running developer build over the local dev link and keeps its target-qualified file under `~/.craft/offers/`.
It never fetches over the network. `list` shows app, target, version, level, kinds, slots, families and origin.
`show` lists slots, extensions, families and limits for each target of the app. `diff` compares two offers.

`craft-ext offers table` generates the host columns of [kinds.md](kinds.md) from the canonical files.
`--markdown` formats them for inclusion in the chapter.
Until files exist, the app plans supply design targets only. Keep withheld rows labelled in
the design matrix. Exclude them from generated offer columns and reject any offer claiming one. Group by kind or extension, app and target. Print the
declared adoption level for each offered route and leave absent cells empty. Never infer a web capability from
desktop or from the app's summary level. Reject conditional rows (C1040, D95).
`craft-ext offers table --check kinds.md` compares the generated columns with the checked-in ones. A test with
a desktop-only extension must fail the comparison if the web column includes it. Exit 0 on success, 1 for a
difference or invalid offer and 4 for a failed dev link.

```text
$ craft-ext offers list
effectcraft  desktop  2.4.0  L2  23 kinds  41 slots  motion, timeline  bundled
effectcraft  web      2.4.0  L1   6 kinds   9 slots  motion            bundled
photocraft   desktop  1.9.0  L2  19 kinds  30 slots  image             pulled 2026-12-10
```

### `pin`

Use `craft-ext pin --check` to verify and `craft-ext pin <rev>` to change manifest pins.
A rewrite alone supplies no lock or build proof. Authors pin a kit revision (O3).

For a clean check require the expected consumer roots from the build and test inventory.
Resolve each owning workspace once, including independent guests, nested checks and fixtures.
Follow aliases, inherited dependencies and transitive paths. Check each target and feature
set used by the candidate. Compare the full requested Git revision, lock query, resolved
fragment and locked Cargo metadata with the reviewed 40-character lowercase commit and
registered kit repository. A workspace member may inherit its root lock. A transitive
consumer needs the correct resolved graph even without a direct declaration. Ignore
unused patches as evidence of resolution. Check the [host type identities](adapter.md#9-shared-changes-made-once-in-craft-libs)
for consuming apps. A local override is separate development evidence.

Exit 1 with C8040, root, dependency and discrepancy for a missing expected consumer or
lock, wrong source, inconsistent revision or duplicate shared source. An unresolved
graph cannot pass. Include the [archived counterexamples](research/delivery-review.md#what-the-archived-checker-missed)
and replace one active kit dependency with a path while leaving a matching pin in a
second root. Require failure in the affected root. Re-resolve and repeat after repair.

## 4. The dev loop

### Connecting

Open a separate development profile from Plugins ▸ Developer or with `--plugin-dev`.
Follow [profile retirement](permissions.md#changing-profiles-and-removing-installations).
Show the Development build banner and badge staged placements. Use an owner-only channel
and discovery record per app, development profile and fresh session. Bind both ends to that
session. Refuse ambiguous selection. Do not print or log connection credentials.

After authenticating the local peer use a fresh single-use handshake token bound to this
session. On disconnect retire outstanding requests and issue fresh discovery for reconnect.
Close the endpoint, invalidate credentials and subscriptions and discard queued responses
on profile change or exit. Use length-prefixed JSON. This channel grants no decision,
user gesture, input access or debugging rights over other sessions.

| Request | Reply |
|---|---|
| `hello { session, token, tool, kit_rev }` | `app { id, session, target, version, offer_digest, level }` |
| `begin { source, entries, revision }` | `build { ticket }` or `stale` |
| `stage { ticket, package }` | `staged { content, entries, binding, permission_diff, needs_diff }` or `stale` |
| `swap { ticket, content }` | Per entry `swapped`, `unchanged`, `pending_consent`, `ineligible` or `stale`, plus counts of retained pins and retired mounts |
| `subscribe { logs, calls, traps, jobs }` | stream of `log`, `call`, `trap` and `job` events |
| `capture { entry, next_calls }`, `offer`, `unstage { ticket, content }` | `captured { path }` for an admitted fixture or `unavailable`, the live offer, `unstaged` |
| `job { run, action: pause \| resume \| capture }` | `job { run, state, unit }` for an authorized observer. Actions request host handling. Resume needs the user and capture needs an isolated fixture |

The app runs a staged package through the same verifier and installer as a file from disk. The protocol has no
message that skips a check, grants a permission or raises a need. Transport package bytes
as a bounded file transfer verified against content, outside the JSON control frame. Scope
`unstage` to the requesting session's unadopted ticket. Never remove a placement pin.

### What a reload does

The user selects the source slot in the development profile. Register each new revision
**before** starting work. The authenticated watcher increments it in observation order,
including changes that fail to build. The host issues a ticket for the session, source,
selection, revision, offer and each selected entry's predecessor digest and decision
generation (including absence). Supersede older tickets immediately. Reject a late
`begin`, mismatched stage, reused swap or disconnected session. Stage immutable bytes
once per ticket. Recheck all of those facts at the idle switch, including after review.
If they changed, discard the stale comparison. Require a fresh one. A delayed build
cannot overwrite a newer selection even if the newer build failed.

File events trigger comparison. Reconcile after event loss. Build from one captured
input set and recheck it before stage. Exclude generated outputs. Reuse a module only
with matching input and artifact hashes, including lockfile, toolchain, target, features,
profile, flags, local dependencies, generated inputs and embedded resources. Rebuild
on uncertain dependencies. A standalone `pack --no-build` refuses uncertainty.
Keep the last good outputs separate from an incomplete build.

| Change | Author tool | App |
|---|---|---|
| Code or any compilation input | Build affected artifacts and describe each new Wasm build once | Verify the entire new package |
| Only a shader, asset, preset, macro, locale or configuration outside compilation | Recheck against the module descriptor and repack, including new member hashes | Rebind the new digest even if only a label changed |
| Identical content | Keep existing bytes | Recheck live eligibility. No remount or approval from a repeated digest |

**Switching builds.** Follow [engine §4.4](engine.md#44-hot-reload-in-developer-mode).
The watcher can stage changes under the verified development source slot. It cannot select
a new source, enable an entry, accept a grant or upgrade a placement. At the idle boundary
switch only authorized new uses, per selected entry. Keep unrelated defaults unchanged.
An editor reference always resolves in its owner's digest even if another digest is the new default.
A fresh mount has no old memo even when every key matches.
Use an explicit undoable upgrade to try the new build on an existing placement. To test a Job
on the new build start a new run. Resume stays pinned to the original build.

**Consent.** Apply [the same comparison](permissions.md#10-identity-and-trust-without-a-marketplace)
to every staged digest. Recheck the exact native library and policy even when the family list
is unchanged. Review increased resource needs separately. Required and optional network, local
service and device declarations fail binding (C2050). While review is pending or refused,
keep the prior build only while its independent approval holds.

**Licences while developing.** In the development profile the Plugins window accepts a test licence from
`pack licence` like any other, and the developer tools offer an entitlement switch (`Licensed`, `Trial`, `None`)
only for staged packages in isolated synthetic fixtures. It changes no real licence or production decision.

### Errors while developing

An independently authorized last good build stays available, marked stale. Keep source paths and build text in the local author tool.

| Failure | In the app | In the terminal |
|---|---|---|
| Rust compile error | Host failure code and last eligible build status | Cargo diagnostics |
| Descriptor or `check` error | The same overlay with the diagnostic code | The `check` report |
| Shader error | Host shader diagnostic code and eligible prior shader | Source diagnostic with a caret |
| Trap or panic | Placement failure badge and redacted host code | Redacted failure. Only an admitted fixture can produce a trap capture |
| Budget exceeded | The budget that was hit, its limits.md name and the measured value | Same |
| Need refused at admission | Requested and available amounts and the limit's name in trusted UI | Code, public limit name and caller-known request size only ([D158](limits.md#1-rules)) |

Saving a document that holds placements of a dev build records the dev digest, and the app warns once per document:
"This document uses a development build of Paper. Others need the same build to render it."

## 5. Testing

One Rust suite runs three ways. Local `cargo test` links the author's crate and calls
entries directly. Under `CRAFT_TEST_RUNTIME=wasm`, load the verified packed module
in the engine. Report the exercised ABI, budget and behavior checks for that digest.
With `test --app`, drive the real headless adapter. Name every skipped or unavailable
route. Restrict debugger use in every mode to [admitted fixtures](#7-debugging).

The fake host is not a mock. It is `craft-plugin-host` (gate, grants, views, jobs, events, the licence verifier, the
publication stager) and `craft-plugin-compute` (graph, CPU host kernels, a software wgpu device for shaders, the
`craft-nn-1` executor) over a fake app behind the adapter traits. A denial in a test is the real gate's denial.

### `craft-plugin-test`

Kept from `host/testing.rs` and `ui/testing.rs`, renamed and typed: `TestPlugin` becomes `TestHost`, `Render`
becomes `EffectRun`, `PanelTest` becomes `ViewDriver`, `Picture` becomes `Image`; `Pattern` and `FakeDoc` stay as
`Pattern` and `Doc`. String-keyed parameters give way to the plugin's own `Params` struct. Values an entry sees
(`DataState`, `Entitlement`, `FileError`, `StreamFrames`, `PageState`, `JobEnd`) are the SDK's own types.

| Area | API |
|---|---|
| Load | `TestHost::new(plugin())`: natively it registers the builder; under Wasm compare the ordered builder declarations before configuration with the checked module descriptor. Verify the merged manifest separately under C7004. `.locale("de")`, `.offer("photocraft")` to bind as that app would, `.grants(Grants::none())`, `.doc(doc)` |
| Documents | One builder per family over the common node model, with schemas from the wire registry: `Doc::motion()`, `timeline()`, `image()`, `vector()`, `text(..)`, `table()`, `audio()`, `graph()`, `scene()`, `page()`, `cad()`, `catalog()`; `Doc::load(path)`; `host.doc()` for queries; `host.undo_steps()`, `host.undo()`, `host.revision()`; `host.doc_edit(f)` for edits the user makes |
| Clock | `host.clock().advance(d)`; timers, debounces, deadlines and licence terms use it; nothing reads wall time |
| Processors | `host.effect(id)`, `generator`, `transition`, `color_transform`, `vector_effect`, `node`, `brush`, `modifier`, `function`, `audio`; then `.on(node)` for a placement, `.input`, `.params`, `.time`, `.region`, `.scale`, `.quality`, `.layout(Layout::Cmyka32f)`, `.render()`, `.render_tiled(&tiling)`, `.plan()`, `.process(blocks)`, `.data_state()` |
| Media | `Image::pattern`, `Image::load`, `Media::frames(pattern, count)`, `assert_golden(path, Tolerance)`, `Audio::sine`, `Audio::impulse`, `assert_golden_audio(path, residual_db)` |
| Questions | `host.command(id).answer(value)` gives the next question its typed answer (`ChoiceKey`, `NodeId`, text, a number; with `prompts@1` a `PointAnswer`, a `Length` or an `Angle`, or a listed keyword as `Answer::Keyword`, D45 and D81); `run.asked()` lists the questions asked; `run.recorded()` returns the answers as recorded; `host.replay(&run)` runs again with them; an unanswered or mistyped question fails the test and names the question |
| Sessions | `host.command(id).run(args)`, `host.view(id).mount()`, `host.tool(id).stroke(..)`, `host.job(id).target(node).start(args)`, `host.hook(id).fire(event)`, `host.checker(id).check_all()`, `host.importer(id)`, `host.connector(id)`, `host.codec(id)`, `host.source(id)`, `host.element(id)`, `host.exporter(id).to(&folder).run(args)`, `host.macro_(id).run()`, `host.accept(&fix)` |
| Jobs and checkpoints (D58) | On a `JobRun`: `run_units(n)`, `pause()`, `resume()`, `interrupt()` (the app closes; resume is a later user action with fresh handles), `cursor::<T>()` (the last checkpoint, `None` before the first), `finish()` (`JobEnd`), `cancel_after(Units(n))` then `kept_result()` (what the host offers to keep). A cursor over `job.cursor` (1 MiB) fails the unit |
| Placement data and blobs (D59) | `Doc` builders take `.placement_data(value)` and `.blob(name, bytes)` on a placement; `host.placement(node, entry)` returns a handle with `data::<T>()`, `blob(name)` (a `Blob` with `len` and `read(range)`) and `usage()` against `data.document` (1 GiB) |
| Stale data (D61) | `host.data_state(state)` sets the placement data state directly. To test real stamp changes, edit through `host.doc_edit` with `split`, `trim`, `slip`, `move_to`, `retime`, `relink`, `change_upstream`; then `.data_state()` on the Processor run gives `Fresh`, `Stale(reason)` or `Missing`, and `host.badges(node)` shows what the host badges |
| Files (D63) | `host.pick_file(TestFile::bytes(name, bytes))` returns a `FileRef`; `host.file_changed(&file)` moves the file under the reader so the next `read(range)` fails with `FileError::Changed`; `host.pick_folder(TestFolder::with(names))`; `host.location(name, folder)` saves a location |
| Licences (D68) | `host.entitlement(Entitlement::Trial { features, until })` sets the state directly; `host.licence_file(path)` adds a real `.craftlicence` through the host's verifier, with `host.install_code()` and the test clock deciding the term |
| Audio timing (D109) | `host.audio(id).late_blocks([n, ..])` delays completion without spending thread time. Compare output with the on-time run and assert that `bypassed()` stays false. Use `trap_at(block)` to test bypass separately. |
| Streams (D110) | `host.audio(id).pages(slot, PagePolicy::Pending { from, blocks })` delays the loader for those blocks. Observe `StreamFrames { samples, advanced, pending }` from `block.read` and `Ok(PageState::Pending)` from random access with `block.request`. `PagePolicy::Ready` supplies the control run with resident pages. |
| Publication (D76) | `host.folder(name, existing)` is a destination with files already in it; `fail_move_at(k)` fails the k-th move; compare identities, content and `receipts()` as well as `names()`. Inject external replacement and missing barrier acknowledgements under [case 66](permissions.md#14-negative-relations-required-in-ci) |
| Failure | `host.denials(entry).each(f)`, `host.revoke(entry, family)`, `host.on_next_host_call(op, f)`, `host.budget(entry, budget)`, `host.fail_next(op, error)` |
| Properties | `check(strategy, f)` over proptest; `arb::params::<P>()`, `arb::image(w, h)`, `arb::tilings(w, h)`, `arb::blocks(max)`, `arb::text()`, `arb::doc_edits(&doc)` |

`macro_` carries the underscore because `macro` is a Rust keyword. The UI driver (`click(label)`, `type_into(label,
text)`, `choose(label, option)`, `toggle(label)`, `drag(label, value)`, `press("Ctrl+Z")`, `expect_text(text)`,
`tree()` semantic snapshot, `turns()`, `idle(d)`) finds nodes by accessible name in the test locale, or by message key
with `t!("apply")`, so wording changes do not break tests. A name that matches two nodes is an error. Goldens are
OpenEXR float, because the working format is `rgba32f` premultiplied linear and PNG would quantise it.
`Tolerance::cpu()` requires exact equality. `Tolerance::gpu()` uses `compute.agreement` (maximum normalised
error 0.001 and RMS 0.0001). Property tests use proptest for shrinking. `check` prints the seed and the smallest
failing input as a Rust literal for a regression test.

### Example: an effect

```rust
use craft_plugin_test::prelude::*;
use paper::Settings;

#[test]
fn soft_light_matches_golden() -> Result<()> {
    let host = TestHost::new(paper::plugin());
    let out = host
        .effect("soft-light")
        .input(Image::pattern(Pattern::Ramp, 512, 256))
        .params(Settings { strength: 0.6, radius: 18.0 })
        .render()?;
    out.assert_golden("tests/golden/soft-light-ramp.exr", Tolerance::cpu())
}

#[test]
fn soft_light_is_tile_invariant() -> Result<()> {
    let host = TestHost::new(paper::plugin());
    check((arb::params::<Settings>(), arb::tilings(512, 256)), |(settings, tiling)| {
        let run = host.effect("soft-light").input(Image::pattern(Pattern::Noise(7), 512, 256)).params(settings);
        Ok(run.render_tiled(&tiling)? == run.render()?)
    })
}
```

### Example: a panel

```rust
use craft_plugin_test::prelude::*;

#[test]
fn presets_panel_applies_in_one_undo_step() -> Result<()> {
    let host = TestHost::new(paper::plugin()).doc(
        Doc::image()
            .layer("Photo", |layer| layer.effect("com.example.paper/soft-light"))
            .select("Photo")
            .build(),
    );
    let mut view = host.view("presets").mount()?;
    view.type_into("Search", "warm")?;
    view.expect_text("Warm Morning")?;
    view.click("Apply")?;
    assert_eq!(host.undo_steps(), 1);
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
fn add_rig_fails_cleanly_under_every_denial() -> Result<()> {
    let host = TestHost::new(cookbook::plugin()).doc(comp());
    host.denials("add-rig").each(|host| host.command("add-rig").run(()))?.assert_clean()
}

#[test]
fn add_rig_refuses_a_deleted_composition() -> Result<()> {
    let host = TestHost::new(cookbook::plugin()).doc(comp());
    host.on_next_host_call("motion.layers.create@1", |host| host.doc_edit(|doc| doc.delete("Main")));
    let error = host.command("add-rig").run(()).unwrap_err();
    assert_eq!(error.code, ErrorCode::StaleHandle);
    assert_eq!(host.undo_steps(), 0);
    Ok(())
}
```

For C7701 run an approved control first and prove the intended effect occurred. Then run
`denials(entry).each` with each required decision withheld and all withheld. Include optional
refusal, dismissed picker, missing gesture, stale selector and withdrawal between check and
delivery. Match the [public outcome](permissions.md#denial-visible-to-the-caller). A missing
required standing grant must prevent entry. Do not call the guest to obtain that refusal.

`assert_clean` compares document, undo, files, store, events, projections and logs to the
appropriate baseline. Fail on a trap, partial draft, unapproved effect, private diagnostic
or any further service on a terminated call. Optional refusal may leave independent
authorized work intact. Repeat with only hidden data changed. Require the same visible
results, including counts and the bytes of a stale-selector reply.

### Example: a command that asks questions

```rust
use craft_plugin_test::prelude::*;

#[test]
fn offset_records_its_answers_and_replays_them() -> Result<()> {
    let line = || Doc::cad().line("a", (0.0, 0.0), (10.0, 0.0)).build();
    let host = TestHost::new(drafting::plugin()).offer("cadcraft").doc(line());
    let a = host.doc().id("a")?;
    let run = host
        .command("offset")
        .answer(a)
        .answer(Length::mm(2.5))
        .answer(ChoiceKey::new("both"))
        .run(())?;
    assert_eq!(run.asked().len(), 3);
    assert_eq!(host.doc().count(NodeKind::Line), 3);
    assert_eq!(host.undo_steps(), 1);
    let again = TestHost::new(drafting::plugin()).offer("cadcraft").doc(line());
    again.replay(&run)?;
    assert_eq!(again.doc().count(NodeKind::Line), 3);
    Ok(())
}
```

A recorded answer is the typed value the host resolved (the node id, the snapped point with its coordinate frame
and snap references), not the raw pointer input, so a replay does not depend on zoom or screen layout. The distance
question needs `prompts@1`, which CADCraft offers (D45).

### Example: a text checker

```rust
use craft_plugin_test::prelude::*;

#[test]
fn repeated_word_is_found_fixed_and_revalidated() -> Result<()> {
    let host = TestHost::new(words::plugin()).doc(Doc::text("It was the the best of times."));
    let findings = host.checker("repeated-word").check_all()?;
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].text(), " the");
    host.accept(&findings[0].fixes()[0])?;
    assert_eq!(host.doc().text(), "It was the best of times.");
    assert_eq!(host.undo_steps(), 1);
    let host = TestHost::new(words::plugin()).doc(Doc::text("the the end"));
    let stale = host.checker("repeated-word").check_all()?;
    host.doc_edit(|doc| doc.text_insert(0, "And "));
    assert_eq!(host.accept(&stale[0].fixes()[0]).unwrap_err().code, ErrorCode::StaleRevision);
    Ok(())
}
```

### Example: a Job that resumes, and data that goes stale

```rust
use craft_plugin_test::prelude::*;
use tracker::{TrackArgs, TrackCursor, TrackData};

fn shot() -> Doc {
    Doc::timeline().clip("Shot", Media::frames(Pattern::Noise(3), 240)).build()
}

#[test]
fn track_resumes_from_its_checkpoint() -> Result<()> {
    let whole = TestHost::new(tracker::plugin()).doc(shot());
    whole.job("track").target("Shot").start(TrackArgs::default())?.finish()?;
    let reference = whole.placement("Shot", "stabilise").data::<TrackData>()?;

    let host = TestHost::new(tracker::plugin()).doc(shot());
    let run = host.job("track").target("Shot").start(TrackArgs::default())?;
    run.run_units(3)?;
    run.interrupt();
    assert!(run.cursor::<TrackCursor>()?.is_some());
    assert!(matches!(run.resume()?.finish()?, JobEnd::Done));
    assert_eq!(host.placement("Shot", "stabilise").data::<TrackData>()?, reference);
    assert_eq!(host.undo_steps(), 1);
    Ok(())
}

#[test]
fn stabilise_keeps_data_through_a_trim_and_marks_it_stale_after_a_relink() -> Result<()> {
    let host = TestHost::new(tracker::plugin()).doc(shot());
    host.job("track").target("Shot").start(TrackArgs::default())?.finish()?;
    let stabilise = host.effect("stabilise").on("Shot");
    host.doc_edit(|doc| doc.trim("Shot", 4..200));
    assert_eq!(stabilise.data_state()?, DataState::Fresh);
    host.doc_edit(|doc| doc.relink("Shot", Media::frames(Pattern::Noise(9), 240)));
    assert!(matches!(stabilise.data_state()?, DataState::Stale(_)));
    stabilise.render()?.assert_golden("tests/golden/stabilise-stale.exr", Tolerance::cpu())
}
```

The first test is the property C7605 checks for every Job: interrupting at a checkpoint and resuming gives the
result of an uninterrupted run, in one undo group. The second shows that ordinary editing keeps placement data
valid and that a relink marks it stale instead of applying it to other footage (D61); the golden records what the
effect draws on stale data.

### Running the same tests inside an app

`craft-ext test --app photocraft` starts `photocraft --headless --plugin-test`, the app's headless runner. The adapter
supplies it at the first level where the app runs plugin code (D29): L1 for an app with Processor slots, L2 for one
whose first plugin code is a session kind, such as WordCraft with `text.checker`. It uses the development profile;
only an isolated test session may provision synthetic consent on host-supplied fixtures ([permissions §12](permissions.md#diagnostics-and-replay)). Each `TestHost`
call becomes a dev-link request:

- `Doc::<family>()` recipes are built by the adapter through its own creation commands. A test that needs a family
  the app does not offer is reported `not hosted`, never passed.
- Processor runs use the app's real render or audio pipeline; goldens compare with `test.apps.<app>` tolerances. In
  an app with no Processor slot they are reported `not hosted`.
- Scripted answers to a command's questions are fed to the app's real prompt path, and the recorded answers come
  back for the same assertions as on the fake host.
- A Job's `pause`, `interrupt` and `resume` go through the app's own job list: pause at the next checkpoint, close
  the document, reopen it (which never resumes the Job, D24), then Resume as the user would. The same assertions
  run on the result.
- Use `doc_edit` through the app's editing commands. A trim keeps data fresh. A retime keeps source-keyed
  data fresh. A relink or upstream change marks it stale. Check the stamp the app writes.
- The UI driver drives the real Craft UI mount by accessible name through the app's automation path. That input is
  marked injected, so it can never answer a consent sheet.

## 6. The validator

`craft-ext validate` takes its shape from prior-art validators (strictness levels 1 to 10; state and preset round
trips; [research/prior-art.md](research/prior-art.md) A25, B12, C12). It tests the packed file with a fresh instance
per case and a recorded seed. Levels are cumulative. Report failures by case, invariant, host code and seed. Only an
explicitly admitted synthetic session can add a capture (§7). Never capture migration.
Validate every returned plan, including during later parameter sweeps and replays. A
passing default case at level 3 cannot establish C7205 for another branch.

| Level | Checks | Time |
|---|---|---|
| 1 Archive and manifest | C7001 ZIP rules (sorted, fixed time, no symlinks, traversal, duplicate or case-colliding paths, unindexed members). C7002 content index and member digests. C7003 manifest schema, unknown fields outside inert `x-` keys refused, `wire_min` and all present ABI revisions known to this engine. C7004 compare the manifest with the checked descriptor and project metadata for these module bytes. Report missing build evidence explicitly. Never count an unavailable comparison as a pass. C7005 for a present Wasm module check features, permitted imports, §12 exports, no start and maximum covering all its Wasm entries. C7006 locales complete. C7007 presets valid. C7008 parse assets and convert and validate each available model against `nn.profile` (`craft-nn-1`). Compare recomputed counts, bytes and memory estimates with declared values. List unresolved packs separately. Exercise [model refusals](needs/checks/model-contract.md#acceptance-tests) in the negative suite. C7009 compare each native record's entry IDs to exactly those listing its triple. Verify build evidence independently. Missing runtime proof stays open. C7010 declared needs within their ceilings, `stream` matches the declared layout and `derives` applies only to session entries. C7011 macros bind against each offer. | < 1 s |
| 2 Load and bind | C7101 compile and instantiate within budget. C7102 `craft_abi() == 4`. C7103 bind every entry against each offer, `requires` and `uses` extensions included; unmatched entries listed per app and target. C7104 initial memory within budget. C7105 install and enable run no guest code (call counter stays 0). | 1-3 s |
| 3 Smoke | C7201 exercise every applicable code entry once with defaults: processors on patterns and silence, commands on a family fixture, views mount, providers answer, hooks fire, jobs complete. C7202 outputs finite, alpha in [0, 1], buffers fully written. C7203 no panic or trap. C7204 views: every interactive node has an accessible name and role, keys unique, idle views make 0 calls over 10 s of fake time. C7205 every kernel name a plan uses is registered and every input and output it names is declared (C4030, C4031). | 2-10 s |
| 4 Determinism | C7301 repeat a pure call with identical inputs and authority. C7302 compare fresh and reused pool results. For stateful calls compare equivalent histories from reset. Use the path’s declared agreement rule. Compare finite exact-class floats bit for bit, test nonfinite refusal, and leave NaN payloads unspecified. C7303 shader output identical across runs on the software device. C7304 plan is pure. C7305 a plan that answers with a probe settles within `probe.rounds` (2) and gives the same plan for the same probe results (D8). | 5-20 s |
| 5 Spatial, temporal and layout (default) | C7401 compares finite exact-class outputs between full-frame and randomly tiled requests with odd origins and host-derived asymmetric halos. An undersized-halo control must fail. C7402 pixels outside declared reads do not change the output. C7403 scales 0.25 to 2 give consistent geometry. C7404 compares finite outputs for scrubs and out-of-order times to in-order results under the path agreement rule. C7405 compares finite audio outputs for blocks of 1, 7, 64, 4096 and uneven splits under audio agreement and checks declared latency and tail. C7406 audio: no allocation or host call in `process`, `reset` matches a fresh instance. C7407 every declared colour layout runs and gives finite output in that layout; an undeclared layout never reaches the entry. | 20-60 s |
| 6 Parameters | C7501 sweep each parameter over min, max, default, soft-range edges and 32 random values. C7502 animated values at keyframe boundaries. C7503 visibility rules acyclic and matching the generated inspector. C7504 presets apply and round trip. C7505 compare stable IDs against `--previous`. Require explicit mapping or accounted retirement on supported routes. Reject reuse for another meaning. | 1-3 min |
| 7 State, migration and resume | C7601 restore saved placements with unchanged output. Verify fresh session state on a digest change. C7602 classify every `tests/states/` fixture and `--previous` source against the declared rows. Accepted conversions must restore and work in the consumer. Require exact unchanged bytes for declared negative fixtures. A refused positive case fails. C7603 unknown future state preserved byte for byte. C7604 `migrate` is pure: identical output twice, no host call. C7605 interrupt every Job after each unit. Eligible resumes match uninterrupted results in one undo group. Reject ineligible recovery before commit and reject cancelled runs on Resume. Every cursor fits `job.cursor` (1 MiB). C7606 placement data and blobs survive save and reopen; a blob read by range equals what was written. | 1-2 min |
| 8 Failure handling | C7701 denial matrix for every entry. C7702 stale handle at each host-call point. C7703 cancel at each host-call point and mid-kernel. Reject unpublished work and reconcile switches already made. Check cooperative return within `cancel.latency` (100 ms) of fake time. For an unresponsive Job require escalation by `call.cancel_grace` and retain charges through retirement. Offer Keep or Undo for the committed group. C7704 revoke during a call. C7705 budgets lowered to the declared values (`memory.declared`, `call.work`, `call.elapsed`) hold at the largest test size. C7706 `fail_next` on each optional operation: the entry degrades as declared. C7707 each `uses` extension withheld in turn: the entry binds and runs without it. C7708 use `host.data_state(state)` to run each Processor that reads placement data with `Missing` and with each `Stale` reason without a trap and check the declared fallback. C7709 call `host.file_changed(&file)` between range reads. Expect `FileError::Changed` without a commit or trap. C7710 exercise `Licensed`, `Trial` and `None`. Compare two trial subsets with the same expiry. An expired trial yields `None`. No trap. C7711 live output and bypass under D109. C7712 stream playback under D110. C7713 fail each move in turn in both modes. Revoke and uninstall between file and sidecar, then recover without guest execution. Require guarded restoration on clean abort, preserve a byte-identical competing object, block unresolved sets after restart and keep completed items. Trap after provisional submission and check that no file escaped. | 2-5 min |
| 9 Lifecycle and concurrency | C7801 enable, use, disable 20 times: no growth in registrations, timers, subscriptions or memory. C7802 20 reloads with views open. One click gives one action. Finish an older build last, change the lock only, disable a sibling and revoke during review. Check selected defaults and old pins separately. C7803 8 parallel pool instances give the results of 1. C7804 teardown leaves no jobs, handles or callbacks. C7805 closing the document during a job: no completion reaches a recycled handle. | 3-8 min |
| 10 Fuzz and soak | C7901 fuzzes empty and 1-pixel images, the span and texel ceilings and extreme parameters. Use NaNs and infinities to check the declared input policy and refusal of nonfinite float outputs. Compare finite outputs under the kind agreement rule and never use NaN payloads as an equality oracle. C7902 event orders for views and tools: begin without end, cancel mid-drag, events for removed keys. C7903 document shapes from `arb::doc_edits`. C7904 soak for `--duration` (default 10 min); compare the first and last equal post-warmup windows. Require p99 time and peak memory drift below 10% and no leaked reservations after drain. Use §3 sample minima and report insufficient data. | 10+ min |

**C7602 and C7604.** Keep a local `tests/states/cases.toml`. Each `[[case]]` declares a
unique `id`, `entry`, verified earlier package `source`, `profile`, framed placement `input`
with its asset closure, and either `expected` (a checked target fixture and consumer
witness) or `refusal` (the expected failing check). Resolve paths relative to the case
file. The expected fixture describes the authored result and pin, excluding fresh local
write IDs. Check those separately. No case data goes into the release. Reject duplicate,
ambiguous or unclassified cases. The list is test metadata and grants no input access.

Join by verified identity, never filename. Run the shared [migration harness](persistence.md#one-upgrade-plan).
Require a working positive for every promised row and each private phase with a present
input. Add a broken control per row, a wrong digest with matching version and an absent
optional value where supported. Check the precise refusal, unchanged bytes, pins, assets,
history and zero calls before authorization. A failed second channel discards the first.
For a withdrawn source passed with `--previous` require an explicit expected refusal for
each formerly saved entry. A missing case in a supplied suite fails. Without the suite,
report missing evidence for these checks on an artifact claiming migration. Do not infer
eligibility or owner continuity from a matching test file. Never run the previous module.

**C7007.** Resolve [bank version 1](persistence.md#bank-index-version-1) without external reads.
Check the same source and packed program identities, pin resolution and preset schemas during install.
Mutate one of the [Bells](sdk-examples.md#l-bells-a-streaming-instrument-with-a-preset-bank) fields at
a time. Reject duplicate IDs, unknown keys, extra or missing sets, wrong lengths, malformed digests,
wrong targets and incompatible presets. Swapped well-formed digests require a **binding** failure
against the original file order. A missing folder leaves the index browsable.

**C7711.** Compare an on-time render with forced late completions, including split blocks and repeated
preemption. `audio.deadline` is the path's device period even for a short call. Keep authorized valid late output
until slot close, mark the overload and keep processing. Retire after close and before handoff in a separate
run. Reject stale output at handoff. Verify the peak and 99th percentile on `audio.meter`. Exercise
`audio.stop` separately by reaching the longer of 2 device periods and 20 ms of the call's own thread time.
A stop counts as a trap. Under `audio.traps`, one trap bypasses the placement and three in a session turn the
plugin off. Test matched substitutes separately from revoked delivery and event overflow.
A missed helper block alone leaves the placement active. Offline renders have no live deadline.

**C7712.** Check `audio.resident` by touching committed memory and pinning each preload head before arm.
Use `block.start(slot, offset, rate)`, `block.seek`, `block.read` and `block.stop`. Check read-ahead in pages of
`stream.page` (4,096 frames), `stream.requests` (64 starts, stops, seeks and new page requests in total) and `stream.fill`
(scheduled intervals and whole requested pages, at most 1 MiB per graph block per placement). Delay the loader. A live read returns
`pending: true` with at least `fade` frames left. Check that the voice fades to silence without waiting, the
disk meter counts the miss and no trap occurs. Offline, the host waits and the result matches a resident run
without a fade. Exercise random page reads separately. A newly requested page returns `PageState::Pending`
in the requesting block. Refuse a 33rd full stereo page. Check a half-rate read that advances
with no new source samples. Force a stop refusal and retry live. Compare a reported preflight loss against a refused
start. Both must fail offline. Cancel while waiting for a due page,
revoke with a filled queue and stop after the final span before publication. Reject late fills,
keep charges until cleanup and verify an independent unit progresses.

With `--app`, levels 2 to 7 also run in the app's headless runner, checking binding, determinism, tiling,
layouts and Job resume on the real adapter. Label other levels as local harness results.
C7802 alone cannot certify the real developer channel.

### Broken plugins the validator must fail

The kit keeps deliberately broken plugins in `crates/craft-plugin-test/broken/`. `validate --self-test`
checks each failure at its first applicable stage. Descriptor failures must stop the build before packing.
For the other cases, supply the packed fixture and its build inputs, and require every earlier check to pass.
Kit CI runs the self-test on every change.

| Broken plugin | Fault | Must fail |
|---|---|---|
| `tampered-manifest` | `plugin.json` widens a range the checked descriptor declares | C7004 |
| `chatty-descriptor` | The descriptor export makes a host call | C0120 |
| `trapping-descriptor` | The descriptor export panics | C0123 |
| `huge-descriptor` | The descriptor exceeds `wire.descriptor` (1 MiB) | C0124 |
| `wasi-import` | Imports `wasi_snapshot_preview1.fd_write` | C7005 |
| `greedy` | Packed by hand; declares `needs.memory_max` of 1 GiB on a `ui.panel` | C7010 |
| `no-labels` | A view with an unlabeled icon button | C7204 |
| `counter` | An effect that mixes a call counter into its output | C7302 |
| `peeks` | Reads beyond its declared reach | C7402 |
| `alloc-audio` | Allocates a `Vec` in `process` | C7406 |
| `cmyk-nan` | Declares `cmyka32f` and writes NaN in the black plane | C7407 |
| `max-panic` | Panics at one parameter's maximum | C7501 |
| `drops-field` | Migration from state 1 loses a field | C7602 |
| `forgets-cursor` | A Job that resumes from unit 0 whatever its cursor says | C7605 |
| `partial-edit` | Commits two transactions and fails after the first | C7701 |
| `ignores-cancel` | A job that never checks cancellation | C7703 |
| `slow-4k` | Exceeds its declared time budget at 3840x2160 | C7705 |
| `unwraps-data` | A Processor that unwraps its placement data and traps when it is `Missing` | C7708 |
| `spins-on-page` | Loops in `process` until a `Pending` page is ready | C7712 |
| `nan-on-empty` | Writes NaN for a 1-pixel input | C7901 |

## 7. Debugging

Apply [diagnostic admission](permissions.md#diagnostics-and-replay) before collecting data
for any tool in §§7–8. In ordinary sessions stream only authorized redacted host events.
A subscription cannot authorize capture or transfer its scope to another session.

**Logs and panics.** The SDK accepts `craft_plugin::log!` and the `log` facade. Apply
`log.rate` (200 lines per second per entry) and `log.journal` (512 lines or 64 KiB per
entry, up to 4 KiB each). Never log on the audio thread. The Plugins window shows the
host journal. Keep raw guest lines in an explicitly admitted fixture session only.

The SDK can supply a [panic record](engine.md#76-errors-panics-and-traps) under
`panic.message` (1 KiB). Treat message and location as untrusted fixture diagnostics.
An ordinary placement shows a host failure code. `build.panic-messages = false` strips
the text at build time.

**Mapping a trap to source.** Split DWARF after optimization and before description
in every build profile. Keep a local symbol map for the **final member bytes**, including
the offset translation after stripping. Record its hash, build inputs and the full Wasm
member digest. A host report can contain the package and member digests and Wasm function
indices and offsets. Exclude source paths, messages and guest panic locations. The user
reviews a redacted report before saving it. Use
`craft-ext inspect paper-0.1.0.craftplugin --symbolize report.json` offline. Verify both
digests, the local map and instruction ranges. Refuse missing, stale or ambiguous maps.
Two builds can produce the same stripped bytes from different source locations. Never
follow a path in the report or fall back to the latest checkout.

**Source debugging.** In a dedicated synthetic session, compare a local rebuild with a
recorded case. For example, on a qualified debug toolchain use a breakpoint like this.

```text
$ lldb -- craft-ext run --capture target/craft/captures/soft-light-0042.crec --rebuild --debug
(lldb) settings set plugin.jit-loader.gdb.enable on
(lldb) breakpoint set --file soft_light.rs --line 21
(lldb) run
```

Use a dedicated synthetic development process for `dev --debug-info` or the
[native debugger wait](native.md#10-development-and-diagnostics). Do not attach to a
process holding real documents or another profile's memory.

**Captures.** In that isolated fixture session, explicitly request a call or arm
`--capture-on-trap` for the selected fixture and entry. A local `.crec` contains the
expected outcome and output witnesses, receipt, package identity, offer, phase, request, input buffers, ordered fixture replies,
budget, clock, seed and pinned replay Wasmtime version, fuel policy and copy-on-write setting. Check all dependencies before recording. Stop on a scope change,
discard incomplete output and close the channel. There is no automatic upload.
`run --capture` requires a complete fixture with verified local admission evidence covering
the trace bytes and their dependencies. A renamed file or edited flag cannot authorize a trace.
Verify the exact original package, module, entry, phase, wire revision, offer, initial conditions and recorded replay profile. Run pinned Wasmtime with `REPLAY`, fuel enabled and the profile’s fixed copy-on-write setting. Refuse a missing or mismatched setting. Recreate stateful history from
reset or an admitted resume boundary. Reject a lone midstream call. Compare ordered requests
before returning recorded replies. Stop at the first missing, changed or extra exchange.
Compare the result and all output spans under the kind’s agreement rule. Compare finite exact-class outputs bit for bit, and test nonfinite refusal independently of NaN payload. Never publish.
Report an unsupported native route, missing prefix or unobservable result as incomplete.

`--rebuild` retains the verified baseline and runs a **comparison** against separately
checked current bytes. Resolve by stable ID again. Refuse incompatible schemas or authority,
require the same fixture contract and report both identities. `--debug` requests a
diagnostic Wasmtime run with local symbols and guards. Neither mode is an exact replay
or timing qualification. Run native fixtures separately under helper containment.

**Job captures (D101, D106).** “Capture this run” or `job { run, action: capture }` writes a folder at
`target/craft/captures/<entry>-<run>/`. Each recorded unit gets one numbered `.crec` with its receipt, budget,
inputs, ordered host replies, starting cursor and end marker. A checkpoint records its saved cursor and whether
the recorded result was retirement, cancellation, pause or continuation, in that priority
order. Preserve whether an acknowledgement arrived. A final return or failure records the outcome. Preserve unit and
call ids so replay can distinguish a checkpoint from a new entry into the guest.

`craft-ext run --capture <folder>` replays recorded units in order. Uninterrupted units share one guest call.
At `cx.checkpoint(&cursor)` compare the saved bytes and reset the unit budget. Apply the recorded winning outcome. A pause needs a saved checkpoint. Cancellation
can win before publication and never yields a resumable cursor. At each recorded resume, use a fresh instance and handles.
Verify the folder, segment boundaries, dependencies and digest before replay. Reject a
missing unit, a changed prefix or a continuation after a stop. Retirement cannot extend
the segment. Resume requires its own recorded admission. An incomplete capture after
scope loss cannot be replayed.

`--from-unit <n>` selects the first reported unit. Reconstruct from the containing
segment's actual entry, reading `cx.cursor::<T>()` once there (`Ok(None)` on a new Job,
`WrongType` on an incompatible cursor). Suppress successful earlier output only.
Meter and compare every required prefix exchange. For example, a Job may read two
endpoints once and interpolate a series across checkpoints. Forcing a fresh instance
mid-loop invents another read. Use a separately interrupted fixture for C7605 to
compare final results and undo grouping even when the resumed request sequence differs.
A divergence names the unit and host call, for example `unit 12, host call 3, expected 418 cursor bytes, got 0`.

## 8. Profiling and in-app developer tools

The developer tools are a tab of the Plugins window, present only in developer mode. They read the host's counters;
the plugin cannot see or change them. The table describes synthetic fixture sessions. On real inputs omit raw inspection, captures, sample exports and any unapproved fields.

| Tool | Shows |
|---|---|
| Calls | Per entry and phase: count, p50, p99, max wall time, guest time, host-call time, peak memory, budget use in percent of the limits.md budget or the declared need. Capture next call. |
| Plan | Read-only view of the processor’s lowered execution graph for the current request. Show passes, typed edges, layouts, fused groups, hits, inferred input regions, timing and fallback diagnostics. Use the host’s editable graph or code-free asset to change authoring data. |
| Views | The view tree inspector: keys, incarnations, interest flags, host state per node, turns per second, idle calls, reply sizes, the duplicate-occurrence warning of [ui.md](ui.md). Selecting a node highlights it in the app. |
| Host calls | Every host call: operation, argument summary (paths and content redacted), gate decision, issued handle kind without identifier, time. |
| Buffers | Count payload copies by route under [engine §8.7](engine.md#87-copy-counts). Separate device crossings, staging, conversion, validation reads and waits. Show only authorized counters |
| Jobs | State, completed units, usage against `job.unit` (256 MiB, 30 s work, 60 s elapsed, 256 host calls), time including waits against `job.elapsed` (10 minutes per unit through checkpoint or final return), cursor against `job.cursor` (1 MiB), undo group. Pause, Resume, Capture this run. |
| Data | Placement data and blobs by type, size and `DataState`. Compare `data.document` (1 GiB per package per document), `store.cache` (1 GiB per package within 5 % of free disk), `store.index` (256 MiB per library or project) and `store.index.user` (256 MiB per app profile). |
| Frame budget | A viewer overlay shows milliseconds per entry against the frame period. For audio, `audio.meter` shows peak and 99th percentile share of `audio.deadline` (the path's device period). Mark overload above one full period of summed placement time. Report traps and stops separately. A disk meter shows stream misses. |
| Profile | Guest samples from Wasmtime's `GuestProfiler` plus host call markers over a chosen span, saved in the Firefox Profiler format `GuestProfiler` already writes. On Linux, a perf map for `perf record`. |

Compare a synthetic case outside the app only when its boundaries match. Prove app scheduling,
placement, presentation and publication in the actual host.

## 9. Shader authoring

### Profile and interfaces

The core shader profile is full-screen fragment passes only: no compute, no storage buffers, no vertex stage and no
depth (D39). Require a qualified adapter for even the core, including on web and software devices. Two
extensions add the rest, and an entry lists them in `requires` or `uses` and binds only where a slot offers them:
`gpu-compute@1` adds compute passes and storage buffers, with the host operations `Op::Sort`, `Op::Bin` and
`Op::Scan` (D83); `draw@1` adds draws of host-owned vertex, index and instance buffers with a depth attachment
(EffectCraft offers both). The validator refuses a compute entry point or a storage buffer in an entry without
`gpu-compute@1` (C4021), and a vertex entry point, a draw pass or a depth binding in an entry without `draw@1`
(C4020). The plugin never holds the device.

Each shader names one interface (D23): `image` for effect, generator and transition passes, `canvas` for a view's
shader canvas ([ui.md](ui.md) section 4.5), `surface` for material and paint shading in a lit viewport (D96). The
`surface` interface belongs to the material and paint kinds, not to `draw@1`, and falls back to a flat material where
a host cannot run it. The interface fixes the prelude, the entry function and what the host binds. One validator and
one runner serve all three; `canvas` shaders also need the non-shader fallback drawing ui.md requires.

The entry functions (`craft_pixel`, `craft_compute`, `craft_surface`), the prelude names and the parameter-to-uniform
layout are [sdk.md](sdk.md) section 6.3's. Named extra outputs are declared as sdk.md section 5.1.7 says (D11).
`craft-ext doc --sdk` prints the full generated prelude for each interface.

### Generated parameters

`#[derive(Params)]` puts a WGSL `struct Params` in the descriptor, and `build` writes it to
`target/craft/wgsl/<entry>.params.wgsl` for editor completion. The host fills the uniform from the parameters
evaluated at the frame's time, with WGSL uniform layout.

### Validation and live reload

`build`, `check` and `dev` validate every shader with naga: parse, validate, the declared interface, expected entry
functions and signatures, the profile rules above, a workgroup of at most `shader.workgroup` (256 invocations) under
`gpu-compute@1`, no author bindings, `Params` matching the descriptor, and the limits sdk.md section 6.3 lists.
Errors name the author's file and line, not the prelude's (renumbering kept from `wgpu/prelude.rs:18-53`):

```text
error[C4012]: shaders/grain.wgsl:17:22: no member `strenght` in struct `Params`
   |
17 |     let k = params.strenght * hash(p.xy, frame.seed);
   |                    ^^^^^^^^ did you mean `strength`?
```

The host adds its loop guard at load (kept from `wgpu/guard.rs`), so a runaway loop stops the pass, not the device.
Use the [same dependency checks and swap](#what-a-reload-does) for shader changes.
No partial override of an earlier digest. A failed build leaves only independently eligible versions usable.

### `asset.shader`: shaders with no Rust

An `image` shader in `[[shader]]` (section 2) and a WGSL file make a `raster.effect`, `raster.generator` or
`raster.transition` with no compiled code. The file defines one function (D54), and the build wraps it in
`craft_pixel`:

| Kind | Function |
|---|---|
| `raster.effect` | `fn effect(p: vec2<i32>) -> vec4<f32>` |
| `raster.generator` | `fn generate(p: vec2<i32>) -> vec4<f32>` |
| `raster.transition` | `fn transition(p: vec2<i32>, progress: f32) -> vec4<f32>`, with `from_load`, `to_load`, `from_sample`, `to_sample` |

```wgsl
fn effect(p: vec2<i32>) -> vec4<f32> {
    let uv = frame_uv(p);
    let d = uv - params.centre / vec2<f32>(frame.size);
    let wave = sin(length(d) * 60.0 - frame.seconds * 6.0) * params.amount * 0.01;
    return src_sample(uv + normalize(d + vec2<f32>(1e-6)) * wave) * params.tint;
}
```

Parameter fields: `id` (stable, required), `type` (`float`, `int`, `bool`, `choice`, `angle`, `percent`, `length`,
`point`, `colour`, `gradient`, `curve`), `default`, `range`, `soft-range`, `step`, `unit`, `animate` (default true for
numbers, points and colours), `options` for choices (`{ id, name, value }`), `space` for points (`frame` or
`layer`), `name`, `group`, `visible-if` (the rule syntax of [ui.md](ui.md)). Entry fields: `interface` (`image`, the
default, `canvas` or `surface`), `reach` (neighbourhood in pixels, default 0), `time-dependent`
(default false: the output changes with `frame.seconds`), `category`. The host wraps the function in a core
full-screen fragment pass; an `asset.shader` cannot use `gpu-compute@1` or `draw@1`.

**Playground.** `craft-ext run --window shaders/ripple.wgsl` (or an entry id) shows input, output, the generated
inspector, a time slider, GPU time per pass and errors, reloading on save, on the apps' own compute crate.

## 10. Documentation and discovery

| Doc | Generated from | Where |
|---|---|---|
| Kinds: contract, phases, inputs, outputs, fallback, versions | `craft-plugin-wire` registry | `doc --sdk`, kit site |
| Extensions: the kinds each applies to, what it adds, which apps offer it | same, and the bundled offers (`offers table`) | same |
| Operations: permission family, scope, legal phases | same | same |
| Types, buffer layouts, colour layouts, the `craft-nn-1` operator list | same | same |
| Limits: every limits.md name with its default, ceiling and who may raise it | the wire crate's limit table | same |
| SDK API | rustdoc of `craft-plugin` and `craft-plugin-test` | same |
| Manifest, offer, model pack, licence, validator report and receipt schemas | wire JSON Schemas | `doc --schema` |
| Error codes, one page each: meaning, cause, example, fix | the `ErrorCode` table in the wire crate | `doc --explain`, searchable on the kit site |
| Per-app guide: slots, kinds, extensions per slot, families, exposed commands, services, adapter level, lowered limits | the app's offer | `doc --app` |
| The author's package | `target/craft/descriptor.bin` and `Craft.toml` | `doc` |

The site search indexes kinds, extensions, operations, types, limits and error codes by name and message text, so a
pasted error line finds its page. Every page links the cookbook examples that use it.

### Cookbook

The cookbook lives in the kit repo under `examples/`, one standalone crate each with tests, run by kit CI at
validator level 8 against the fake host and every bundled offer. The first 17 are ports of the reference plugins
([migration.md](migration.md)). All nine shapes are covered. Register code entries with the `Plugin` builder and
`craft_plugin::export!(plugin)`. List assets and data-only shaders in `Craft.toml` (section 2).

| # | Example | Shape | Kinds | From |
|---|---|---|---|---|
| 1 | cookbook | several | `raster.effect`, `ui.panel`, `command`, `job`, `tool.pointer` | cookbook |
| 2 | curves | Processor, View | `color.transform`, `ui.param` | curves |
| 3 | ember | Processor, stateful | `raster.generator` requiring `feedback@1` | ember |
| 4 | forge-3d | Processor | `raster.effect` requiring `draw@1` | forge-3d |
| 5 | generate | Processor | `raster.generator` | generate |
| 6 | glide | View, Command | `ui.panel`, `command` | glide |
| 7 | halo | Processor | `raster.effect` with on-canvas controls through `interact@1` | halo |
| 8 | lumen-glow | Processor | `raster.effect`, graph only | lumen-glow |
| 9 | organiser | View, Command | `ui.panel`, `command` | organiser |
| 10 | palette | View | `ui.panel` | palette |
| 11 | plasma-beam | Processor | `raster.effect` | plasma-beam |
| 12 | presets | View, Asset | `ui.panel`, `asset.preset` | presets |
| 13 | pulse | Job, View | `job` with checkpoints, `ui.panel` | pulse |
| 14 | retro | Processor | `raster.effect` with shaders | retro |
| 15 | stroke | Processor | `vector.effect` | stroke |
| 16 | timewarp | Processor | `raster.effect` requiring `temporal@1` | timewarp |
| 17 | tracker | Job, Processor, View | `job` with checkpoints writing placement data and a blob under `OwnFrames` and `OwnData`, `raster.effect` reading them with `DataState`, `ui.panel` | tracker |
| 18 | ripple | Asset | `asset.shader` | new |
| 19 | print-looks | Asset | `asset.lut`, `asset.palette`, `asset.gradient`, `asset.preset`, `asset.macro` | new |
| 20 | cross-zoom | Processor | `raster.transition` | new |
| 21 | repeated-word | Provider | `text.checker` | new |
| 22 | preflight | Provider, Hook | `doc.checker`, `hook.check` | new |
| 23 | tape | Processor | `audio.effect`, with a `bench --set audio` baseline | new |
| 24 | wavetable | Processor | `audio.instrument`, `note.effect` | new |
| 25 | colour-mix | Processor | `table.function`, `expr.function` | new |
| 26 | cube-io | Provider | `io.importer` reading by range, `io.exporter` | new |
| 27 | charcoal | Processor | `paint.brush` | new |
| 28 | wiggle-glyphs | Processor | `motion.modifier` | new |
| 29 | measure | Tool, View | `tool.pointer`, `ui.status` | new |
| 30 | live-chart | Element | `element.chart` | new |
| 31 | denoise | Processor, Asset | `raster.effect` using `inference@1`, `asset.model`, a model pack | new |
| 32 | contact-sheets | Provider | `io.exporter` with `Publish::AllOrNone` | new |
| 33 | sampler | Processor | `audio.instrument` with `streaming@1` | new |
| 34 | licensed-looks | View, Processor | `ui.panel` and `raster.effect` reading `cx.entitlement()`, with a test licence | new |
| 35 | press-ready | Processor | `raster.effect` accepting `cmyka32f` and `lab32f` | new |

## 11. Versioning and compatibility for authors

Eight numbers move independently, as prior-art C6 recommends:

| Thing | Version | Rule |
|---|---|---|
| Package format | `format` | Changes only with a new installer; old formats stay readable. |
| ABI | `api`, 4 | A new ABI is a new SDK major. An offered ABI is one prerequisite. Check each [slot and implementation](adapter.md#61-what-an-app-publishes) before loading. |
| Call descriptor | Wasm revision or native ABI revision, 1 | A revision may only append fields to `CraftCall`; the host must support the manifest's `(api, revision)` pair ([engine.md](engine.md) section 7.7). |
| Wire registry | `wire_min`, `"4.0"` | Appends only. `wire_min` names the oldest registry that knows every declared item, including optional references ([engine.md](engine.md) section 2.3). |
| SDK `craft-plugin` | semver | Major: ABI or breaking Rust API. Minor: new kinds, extensions, operations, helpers. Patch: fixes. |
| Kind | `raster.effect@1` | A new major is a new contract. Apps may host both. Only a compatible defaulted append to an open record can raise the minor for a field addition ([kinds §8.1](kinds.md#81-version-rules)). A new capability uses its own extension version. Offering it alone leaves the core minimum unchanged. A change every entry must follow needs a new major (D31). Manifests and offers write `@major.minor`. |
| Extension | `temporal@1` | A named, versioned addition to one or more kinds. A slot offers it; an entry `requires` or `uses` it through its `Ext` type. Even with none, apply the full slot test. A contract one app needs starts as `app.<app>.<name>@1` and is promoted at the second host ([kinds.md](kinds.md) section 1.8). |
| Entry state | integer per entry | `entries[].version` changes with the saved schema. Only explicit [source rows](#saved-schema-inputs) are accepted. Check the independent typed data version too. |

**Proposed APIs.** Resolve [author requests](sdk.md#requesting-a-capability) against
[kinds §1.8](kinds.md#18-adding-a-kind-or-an-extension). Give each accepted experiment an
owner, a fixture and a major-zero identity. Require SDK feature `proposed` plus the
proposal feature, for example `proposed-ui-lane-drag`. Derive each entry's `proposed`
list from every referenced experimental kind, extension and operation, including optional
and transitive uses. Compare that list with the actual declarations at build and install.
An omitted tag cannot hide an experiment. Reject the whole package outside developer
mode (C1301). Exclude experiments from release builds and verify the final archive.

Before assigning major one, require the registry diff, SDK positive and compile-fail
examples, an adapter and target offer diff, and the [host and entry cases](kinds.md#82-conformance-suite).
One adapter can qualify a namespaced contract. Shared promotion requires both hosts
unless a decision records an exception. Freeze stable rows in `registry.lock`, regenerate
bindings, examples, diagnostics and docs, and recheck old packages on the new offer and
new packages on the old reader. Major zero may disappear in a minor release. Never
silently reinterpret a development package or its saved data as a stable one.

**Deprecation.** A deprecated operation, extension or kind version names a replacement and has a fixture; the SDK marks
it `#[deprecated]` and `check` reports C1300. It works for at least two SDK minors and 12 months and goes only in a
major; apps host a kind version for 24 months after its successor ships (O2). Documents using a removed version still
open and keep their placements (spine section 9).

| Situation | Code | `check` says |
|---|---|---|
| Offer lacks an extension the entry requires | C1030 | `photocraft 1.9 layer.smart-filters does not offer temporal@1.0; use Opt<Temporal> or require an app that offers it` |
| Offer older than the SDK; entry needs a missing operation | C2003 | `photocraft 1.9 does not offer raster.kernel.flow@1 (SDK 4.2); move that use into its own entry, or require photocraft >= 2.0` |
| Offer newer; dropped `@1` | C1003 | `effectcraft 4.0 no longer hosts raster.effect@1.0; port to @2: craft-ext doc --explain C1003` |
| SDK older than every ABI the app loads | C1001 | `effectcraft 5.0 loads api 5 only; upgrade craft-plugin to 5.x` |
| Engine lacks the package's descriptor revision or registry | C1005 | `photocraft 1.9 serves api 4 revision 1 and wire 4.2; the package needs wire_min 4.3` |
| Deprecated operation used | C1300 | `<old operation> is deprecated since 4.3, use <replacement>` |
| Experimental dependency outside development | C1301 | `entry ruler depends on proposed-ui-lane-drag through an optional operation. Remove that dependency before release` |

## 12. Other languages, macros and the script tier

### The ABI contract for non-Rust guests

A portable implementation is a core Wasm module in profile `craft-wasm-1`. The ABI is [engine.md](engine.md) section 7; this is what
a non-Rust author must do to meet it. It must:

- export `memory`, `craft_abi() -> i32` returning 4, `craft_alloc(len: i32) -> i32` (16-byte aligned, 0 on
  failure), `craft_free(ptr: i32, len: i32)` and `craft_call(call: i32) -> i32`, where `call` is the offset of the
  call descriptor `CraftCall` that [engine.md](engine.md) section 7.2 defines (D49): the one descriptor for Wasm and
  native, with 32-bit offsets here and pointer-width fields in a native variant ([native.md](native.md) section 3);
- import nothing or only `craft.host_call(call: i32) -> i32` with a guest-filled `CraftCall`.
  Check both [transport and reply status](engine.md#completing-a-call) in each direction
- decode requests and encode replies in the binary control encoding of `craft-plugin-wire`;
- read and write buffers through the request's span table, and keep no pointer into them after `craft_call`;
- either export the same descriptor call a Rust module has, `craft_descriptor() -> i32`, returning the offset of a
  u32 length followed by the package descriptor in the binary encoding, computed without any host call, the same on
  every run and within `wire.descriptor` (1 MiB) (section 2); or supply its entries as `[[static_entry]]` tables in
  `Craft.toml`. An `[[static_entry]]` table has the fields of a manifest entry plus `module`, the path of the built module.
  Refuse both descriptions for the same module (C0110). Either way `build` validates the result against the registry and `pack`
  writes the manifest from it.

For native-only code use a static `[[static_entry]]` with its exact `variants` list, omitting the Wasm
`module` field. Resolve each triple to its built library. For a dual entry keep one description
and join its native targets at pack. Reject duplicate IDs even across description sources.
Check the [variant lists](engine.md#32-pluginjson) in both directions before installation.
The packer never loads a library. An entry list cannot prove runtime behavior.

`craft-ext doc --header c` generates `craft_abi.h` (the `CraftCall` and `CraftSpan` structs, span layouts, operation
and error ids) and `craft_wire.h` with `craft_wire.c`, a single-file encoder and decoder for every message.
`--header zig` wraps the same C files; `--header assemblyscript` generates a module with its own codec. All are
generated from the registry, and kit CI round-trips every message through each against the Rust codec. A C, Zig or
AssemblyScript author then runs `build --module <file.wasm>` (section 3), which skips Cargo but runs the profile
check, the descriptor and `check`, and uses `check`, `run`, `validate`, `inspect`, `pack` and `dev` like a Rust
author; only the Cargo step and the Rust test crate are Rust-specific.

### Macros

A macro is an `asset.macro` ([kinds.md](kinds.md) section 3): a typed list of recorded steps the host replays. A step
is a command with its saved arguments and its recorded answers (D18), a stop, or a condition; stops and conditions
are typed data (D94). A macro has no grants. Apply the [origin and recording rules](permissions.md#commands-and-batches)
to every step and condition. Recorded answers cannot restore access or confer a fresh gesture.

Authors ship macros as `macros/<id>.toml`, listed as `[[asset]]` rows. `check` binds every step against each offer
(C3110, C3111), so a macro that names a command an app lacks is reported per app like any entry. `test` replays one
with `host.macro_(id).run()` on a fixture document and the same assertions as a command. Users record macros in the
app; a recorded macro is the same file.

### The script tier (later, O4)

Script programs are a separate tier, after the core (O4 proposes Rhai). A script is never an
`asset.macro`, and a macro never holds a script.

**What it will be.** An ordinary plugin, `org.craft.script`, shipped by the kit and built with this SDK, holding the
interpreter compiled to Wasm. Before selecting Rhai, prove a Rust-only build within `craft-wasm-1`
and check that host and guest work stay bounded even when an interpreter step is expensive. The plugin contributes a `command` with `scripts@1` ("Run
Script") and a `ui.panel` (console and editor). A user script is an `asset.snippet` or document text with a language
tag ([kinds.md](kinds.md) `scripts@1`). The interpreter entry holds the grants; consent shows the script's source and
those grants, and the script can do only what the entry was granted, checked by the gate.

**What it is not.** Not a second ABI or host API: it reaches nothing a compiled plugin cannot. Not a Processor:
scripts never run on render or audio threads, and `expr.function` stays compiled. Not a UI toolkit: script UI is the
SDK's `Ui`. No network, and files only through the picker.

**When to build it.** After the owner settles O4, after session kinds (adapter level L2) run in two apps, and only if
macros and one-file Rust templates leave a gap shown by real requests for loops and computed logic. This follows
prior-art decision C8: one execution tier until there is evidence.

## 13. Continuous integration for authors

For a Rust project such as Paper, `new` fills in the exact commit and output filename.
Provision the pinned toolchain and dependencies before offline tests.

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
      - run: cargo install craft-ext --locked --git https://github.com/arnav-hiwarkar/plugins-craft-extensions --rev <full-kit-commit>
      - run: craft-ext pin --check
      - run: craft-ext check --all-offers
      - run: craft-ext test --gpu allow
      - run: craft-ext pack --twice
      - run: craft-ext validate paper-0.1.0.craftplugin --level 8
```

Generate the filename from the current pack report on version changes. For releases add
`--previous` to `check` and `validate` for each supported prior release.
`pack --twice` compares the two builds inside each job. A plugin with native variants builds each on its OS with
`--native` and packs them together in a final job, as [native.md](native.md) describes. Model packs are built with
`pack model` in the same job as the package. An audio package keeps its `bench --set audio` baseline in
`tests/bench/` and compares on a quiet machine, not on shared CI runners (section 3).

The **Kit snapshot** is an immutable archive addressed by content digest. Freeze the
first reviewed Kit fixtures before changing their contracts. Add each release separately
by build and target. Include `registry.lock`, canonical offers, supported pairs and paths,
synthetic packages, decisions, documents, refusal cases and expected decoded outputs.
Keep the actual inspector and host readers with their binary digests. Record a fixture
for each stable registry row and released parameter covering default, unit, effect and
failure where applicable. Retain every distinct revision and prior failure.

Resolve the baseline independently of the candidate checkout. Compare the generated
lock and offers to that archive and replay the fixtures against their recorded results.
Check candidate packages with the archived inspector and archived packages with the
candidate inspector. Never substitute today's binary for an absent reader. Leave unsafe
readers inert. Missing, changed or unusable evidence leaves that proof incomplete.
On SDK releases also compile unchanged public examples with the pinned toolchain.
Require deprecated uses to build and undeclared access to fail with its expected diagnostic.
Repeat on [real sinks](adapter.md#7-conformance) when the hosts qualify.

## 14. What changes from the existing `craft-ext`

| Archived | Now | Why |
|---|---|---|
| Argument parsing and UI test helpers | Reuse applicable parts of `cli/args.rs` and `ui/testing.rs` | Keep the view runtime's own tests |
| `cli/kit.rs`, `cli/pin.rs` | [Check every consuming workspace](#pin) | A locally known commit and agreement among found strings cannot establish the built revision |
| `new`, 6 templates (`cli/new.rs`, `templates/*`) | About 25 templates named by kind, plus no-code ones; writes `Craft.toml`, tests and CI | One vocabulary; every shape has a start |
| `build` (`cli/build.rs`) | Same flags as a named profile `craft-wasm-1`; three build profiles, in-process wasm-opt, split DWARF, native targets | An explicit feature contract |
| `check` loads the module to call `Describe` (`cli/check.rs`) | `build` runs the descriptor export once with no host call served; `check` validates it against the registry, binds it against offers with source locations, checks declared needs, models and macros | Install and inspect never run guest code; misuse the types cannot catch fails `check` |
| `Plugin` builder and `export!` (`sdk/plugin.rs`) | Kept: `fn plugin() -> Plugin` and `craft_plugin::export!(plugin)`, one builder method per kind role taking the entry id first, type-checked against the kind trait; `export!` adds the descriptor export | What the 17 plugins use (D2, D51) |
| `check --bless`, fixtures (`cli/fixture.rs`); `render` (`cli/render.rs`) | `test --bless` with Rust goldens; `run` for one call, Job units, captures and the playground | One test system; one command per call |
| `bench`, `pack` | Kept; bench gains cold and warm, copies, memory, sessions, `--compare`, `--set audio`; pack gains the generated manifest, reopen, `--twice`, model packs and test licences | |
| `dev`: polling, TCP 9877 (`cli/dev.rs`) | File events, owner-only socket and token, staged digests through normal consent, fresh mounts, unchanged placement and Job pins | Development adds visibility, not authority |
| `store` (`cli/store.rs`): index signing; install, list, enable, disable | Dropped; the Plugins window installs files | Distribution is out of scope; one install path |
| Hand-written `plugin.json`, per-plugin `.cargo/config.toml` | Generated; dropped | One source |
| `TestPlugin`, `Render`, `PanelTest`, `Picture`, `Pattern`, `FakeDoc` (`host/testing.rs`) | `craft-plugin-test` with typed params, family documents, clock, denials, properties, and fixtures for checkpoints, blobs, `DataState`, range reads, entitlements, late audio blocks, pending pages and publication | Authors already use it |
| none | `test`, `inspect`, `validate`, `doc`, `offers` with `table`, `run`, developer tools, captures and Job captures, symbol store, declared needs | |

## Open

Guest-only stepping, a browser development loop and the measured cost of the headless runner
remain unproved. The core profile excludes relaxed SIMD (D3), including for uncached entries.
Track proposed product defaults in the [owner list](decisions.md#left-for-the-owner).

## Sources

- Rust Wasm targets and default features (LLVM 19, Rust 1.82):
  [blog](https://blog.rust-lang.org/2024/09/24/webassembly-targets-change-in-default-target-features/),
  [wasm32-unknown-unknown](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html),
  [wasm32v1-none](https://doc.rust-lang.org/rustc/platform-support/wasm32v1-none.html),
  [relaxed SIMD](https://doc.rust-lang.org/src/core/stdarch/crates/core_arch/src/wasm32/relaxed_simd.rs.html)
- Binaryen through the [`wasm-opt` crate](https://docs.rs/wasm-opt)
- Wasmtime: [native debuggers](https://docs.wasmtime.dev/examples-debugging-native-debugger.html),
  [guest debugging](https://docs.wasmtime.dev/examples-debugging-guest.html),
  [core dumps](https://docs.wasmtime.dev/examples-debugging-core-dumps.html),
  [profiling](https://docs.wasmtime.dev/examples-profiling.html),
  [perf](https://docs.wasmtime.dev/examples-profiling-perf.html),
  [`GuestProfiler`](https://docs.wasmtime.dev/api/wasmtime/struct.GuestProfiler.html)
- Prior-art validators and versioning: [research/prior-art.md](research/prior-art.md) A25, B12, C6, C8, C12
