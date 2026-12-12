# One effect and its editor, from source to an upgrade

Pass 18 started at `d23fecd`. [D173–177](../decisions.md) apply. A Diffusion author
wants to ship a radius control and a designer in one file. A FilmCraft user should
still be able to render the effect when the designer cannot run. An EffectCraft
user opening an older composition must keep its diameter animation until choosing
an upgrade.

**Evidence boundary.** The commands and host results below are acceptance tests for
API 4. The [byte fixture](#reproducing-the-byte-check) uses a deliberately inert module
to check two archive identities, layout and migration inputs. It cannot produce a
descriptor or render an image. No API 4 compiler, validator or host ran.

## Author the two entries

Start with `craft-ext new diffusion --template raster.effect --id com.example.diffusion`.
Use the pinned dependencies and export convention in [SDK §1](../sdk.md#12-crate-layout).
In the generated project set the Cargo version to `2.0.0`. Replace the template entry
and tests. Use [example (k)](../sdk-examples.md#k-diffusion-filter-with-a-placement-bound-designer)
for the body of `src/lib.rs`, between `use craft_plugin::prelude::*;` and
`craft_plugin::export!(plugin);`. The four look buttons are local alternatives.
They require no preset members.

Use this `Craft.toml` followed by the single [migration table](../tooling.md#saved-schema-inputs).
Keep the verified old file at the indicated project path. A first release omits that
table and makes no upgrade promise.

```toml
[package]
id = "com.example.diffusion"
name = "Diffusion"
description = "Soften a layer."
license = "MIT"

[entry.diffusion.needs]
layouts = ["rgba32f"]
```

Supply `locales/en.toml`. The missing-target and retry labels are required even when
a successful run never displays them.

```toml
entry.diffusion.name = "Diffusion"
entry.diffusion-designer.name = "Diffusion Designer"
param.radius.name = "Radius"
param.radius.help = "Blur radius in pixels"
designer.no-target = "Open a Diffusion effect first."
designer.retry = "The effect changed. Try again."
look.clear = "Clear"
look.soft = "Soft"
look.haze = "Haze"
look.mist = "Mist"
```

| Registration in order | Facts available before execution | What still has to be checked |
|---|---|---|
| 0 · `.effect("diffusion", Diffusion)` | `Source` input, one float in pixels, entry schema 2, graph path. The editor modifier names the next row. | Resolve the forward reference after collecting both IDs. Validate each returned plan. No pixel kernel or host import is needed by the effect. |
| 1 · `.page("diffusion-designer", Designer::default)` | Dialog page, independent entry schema 1, `common::OwnData`, no document or file grants. | Check the page's own binding, installation, exact digest, current placement and pending edit on each turn. The page never receives preview pixels. |

A real build checks the final stripped module, calls the optional descriptor export
once under [the build limits](../engine.md#71-exports-and-the-import) and stores its
digest beside the result. The descriptor supplies the two code rows. Packing resolves
configuration, verifies the older file statically, adds the source projection and
indexes the final members. A Rust build also reports the SDK version. Changing
`plugin.json` by hand would break the build comparison.

## Check the packed form

Here is the complete manifest for the **archive fixture**. It omits optional SDK
provenance because the substitute module was never built by that SDK. The omitted parameter help
uses the default locale key. Actual builds
must derive new member hashes, earlier package pin and content identity. Never
copy fixture hashes into a release.

```json
{
  "format": 1, "api": 4, "wire_min": "4.0",
  "id": "com.example.diffusion", "version": "2.0.0",
  "name": "Diffusion", "description": "Soften a layer.", "license": "MIT",
  "locales": {"default": "en", "available": ["en"]},
  "code": {
    "wasm": {"path": "wasm/diffusion.wasm", "profile": "craft-wasm-1", "revision": 1, "memory_max": 134217728},
    "native": []
  },
  "entries": [
    {
      "id": "diffusion", "kind": "raster.effect@1.0", "version": 2,
      "name": "@entry.diffusion.name", "editor": "diffusion-designer",
      "variants": ["wasm"], "paths": ["graph"], "layouts": ["rgba32f"],
      "requires": [], "uses": [], "fallback": "marked-source",
      "operations": {"required": [], "optional": []},
      "permissions": {"required": [], "optional": []},
      "params_hash": "96dd78903b12b9e2",
      "params": [
        {"id": "radius", "type": "float", "unit": "px", "default": 8, "range": [0, 64],
         "animate": true, "name": "@param.radius.name"}
      ],
      "migrations": [{
        "source": {
          "digest": "67ac900a0e8dc3c9871714c85fb9b2917e663bb095213b6a71cffbda178cb8cc",
          "version": "1.0.0", "kind": "raster.effect@1.0", "profile": "default@1", "entry_version": 1,
          "params": [
            {"id": "size", "type": "float", "unit": "px", "default": 16, "range": [0, 128],
             "animate": true, "name": "@param.size.name"}
          ]
        },
        "state": "keep", "data": "keep",
        "lanes": [{"from": "size", "to": "radius", "scale": 0.5, "offset": 0.0}]
      }]
    },
    {
      "id": "diffusion-designer", "kind": "ui.page@1.0", "version": 1,
      "name": "@entry.diffusion-designer.name", "slots": ["dialog"],
      "variants": ["wasm"], "params": [], "requires": [], "uses": [], "fallback": "unavailable",
      "operations": {"required": ["common.own_data@1"], "optional": []},
      "permissions": {"required": [], "optional": []}
    }
  ],
  "members": [
    {"path": "locales/en.toml", "size": 343,
     "sha256": "2cebadd88c45a371b85efe238d1a6a13b8a051295d818666fb4755502075c1c1"},
    {"path": "wasm/diffusion.wasm", "size": 147,
     "sha256": "cbaf88848adce551e33b180d5fdc9a8ba39a7259a2e3375800e371f6452c9d2d"}
  ]
}
```

A declaration such as `common.own_data@1` occupies its own operation position.
In this page it authorizes no general import. Its presence requires the slot to
support staging own controls. Empty permission lists remove the permission sheet.
They do not turn either entry on. Show the [plain access line](../permissions.md#own-placement-access)
for the page. A developer selecting only the effect cannot turn on the page indirectly.

## Test the actual build

Run from the project root with pinned dependencies, the two named offer fixtures
and the migration cases below. The app commands assume a qualified headless runner
or a separately opened development session. They are distinct tests.

```text
craft-ext pin --check
craft-ext build
craft-ext check --offer offers/effectcraft.desktop.json --offer offers/filmcraft.desktop.json --previous tests/states/diffusion-1.0.0.craftplugin
craft-ext test --wasm-only
craft-ext run diffusion --pattern ramp --size 64x64 --set radius=0 --out clear.exr
craft-ext test --app effectcraft --app filmcraft
craft-ext dev --app effectcraft --entry diffusion --entry diffusion-designer
```

Use the following assertions in the replacement tests. Exercise the file again
after any development edits. Keep results per digest and target.

| Offer under test | Expected binding and behavior |
|---|---|
| [EffectCraft](../apps/effectcraft.md) desktop, layer graph and L2 placement dialog | Both entries eligible if their individual requirements pass. Install leaves both off. Enable the effect, then the page. Host controls work before the page is active. |
| [FilmCraft](../apps/filmcraft.md) desktop, clip graph with the dialog removed from the fixture | Only entry 0. Show the slot refusal for 1. Keep radius editable and check the same pixels on the clip. Restore the dialog as a separate test. No approval crosses apps. |
| Web, both slots and an otherwise qualified worker | The module maximum is 128 MiB. It fits the Processor default. The default 64 MiB View cannot bind this module on that bridge. Report the limit even if the page would barely grow memory. A standalone smaller page build would be a different package and cannot edit this placement. |
| Neither slot, or graph without a compatible colour layout and no dialog | No match. `check` against this offer alone fails. `inspect` can still verify the file and explain both refusals. |

First instrument the host. Install, bind, enable and open must leave the guest call
counter at zero. On evaluation check API 4, then issue [revision 1](../engine.md#72-the-call-descriptor)
with `COMPUTE`, entry 0 and the registry's plan phase. The packed 8 px default is
`00 00 00 41` in format 65. Return a graph, never a fictitious guest tile call.
At 1:1, set radius 1 and put one red 9 impulse on opaque black away from the
boundary. Box blur spreads 1 into each of nine pixels. Mixing halfway with the source
gives red 5 at the centre, 0.5 on its eight neighbours and zero elsewhere. Alpha
stays 1 and total red stays 9. Move the tile cut across the centre. Radius zero
must preserve every input component. A no-op driver would pass only the zero case.

Open Edit from a fresh 8 px placement. Dispatch entry 1 in a separate session
context. Choose Mist, then 12 px. Inspector and draft preview must agree on 12,
Mist stays at 48 and export still sees 8. Cancel leaves zero edits. Repeat and
confirm once for one undo record. Revoke the page or change the placement just
before confirmation. Reject the commit and any delayed preview. Retain the
effect's generated controls. Editing an unrelated layer requires a different
declaration and approval.

These tests cover the binding and host preview needed by [EC002 and EC004](../needs/checks/effectcraft-workflows.md).
Neither the nested graph nor the scene-linked light follows from this check.
Keep the [paired glow proof](../needs/checks/video-contract.md#first-effect) separate.

## Reload, release and upgrade

Select the project in the separate developer profile. Stage A with both entries
available. Turn the page off. Start B, change only the lockfile and start C before B
finishes. Finish C first. The [swap](../tooling.md#what-a-reload-does) must reject B,
even when C fails. If C succeeds with changed bytes and authorization, new effects
use C. The old placement remains on A. No mount from A can be rebound to C.
A fresh mount on A needs A's page to be enabled again. Neither C nor a valid source
row supplies that permission.

Stop watching. Run the release checks against the exact output file.

```text
craft-ext pack --twice
craft-ext inspect diffusion-2.0.0.craftplugin --members --wasm --offer offers/filmcraft.desktop.json
craft-ext validate diffusion-2.0.0.craftplugin --level 9 --previous tests/states/diffusion-1.0.0.craftplugin
craft-ext validate diffusion-2.0.0.craftplugin --level 9 --app effectcraft --previous tests/states/diffusion-1.0.0.craftplugin
craft-ext validate diffusion-2.0.0.craftplugin --level 9 --app filmcraft --previous tests/states/diffusion-1.0.0.craftplugin
```

Require both descriptors and content digests to agree across the two release
builds. Record the final digest, offer and actual variant used on each run.
Installing the release starts a separate decision in the ordinary profile.
Even the release cannot upgrade A unless A's **exact** digest has a direct row.

Keep this case index in `tests/states/cases.toml`. The paths describe the
[required fixture files](../tooling.md#6-the-validator) for future host tests.
Generate the saved frames with the format writer, never by loading old code.
The second negative uses another valid build with only the old label changed.

```toml
[[case]]
id = "diameter"
entry = "diffusion"
source = "diffusion-1.0.0.craftplugin"
profile = "default@1"
input = "keyed.frame"
expected = "radius.frame"

[[case]]
id = "invalid-size"
entry = "diffusion"
source = "diffusion-1.0.0.craftplugin"
profile = "default@1"
input = "outside-domain.frame"
refusal = "source-domain"

[[case]]
id = "different-content"
entry = "diffusion"
source = "relabeled-1.0.0.craftplugin"
profile = "default@1"
input = "relabeled.frame"
refusal = "missing-source-row"
```

- On a slot with animation, give the v1 fixture a 48 px base and keys 32 and
  96 with signed speeds +8 and −4. Confirmed owner continuity and a reviewed
  upgrade yield 24, 16 and 48 with speeds +4 and −2. Keep times, key IDs,
  influences, modes and mute. Check the target pin, restored controls and
  rendered radius against a fresh placement using the converted lane. The two
  absent private channels require zero guest conversions. Commit the reviewed
  batch once. Undo restores the original bytes and pin under a new generation.
  Save, reopen inertly, then evaluate explicitly on each pin.
- A source key of 129 is outside the old domain. The relabeled frame names its
  own verified package. Refuse both before any guest call. Retain the old frame,
  never substitute the new default. Repeat the valid case with no continuity
  evidence, a changed write and an unavailable animated slot. None may commit.
- Test private conversions separately with [the instrument example](../sdk.md#45-state-versions-and-migration).
  Preserve program 7 across `patch` → `program`. For an additional typed channel
  v3 → v4, dispatch `migrate_state` with source version 1 and `migrate_data` with
  source version 3 on separate fresh instances. Fail the second after staging
  the first. Neither channel, pin nor history may change. A missing optional
  value invokes no data converter. Revalidate the current generation at adoption.
  These cases need instrument fixtures. The Diffusion run cannot pass them.

## Diagnose a failure

| Observation | Expected result and next check |
|---|---|
| Broken descriptor or changed module beside cached metadata | An export trap fails the build with C0123. A stale pair fails `pack --no-build`. Missing code cannot silently select another variant. |
| Designer missing from the package | Reject the dangling ID. A valid page missing from an offer instead leaves the effect usable. |
| A graph names an undeclared kernel only at radius 64 | C7501 reaches the upper bound. Apply C7205 to that plan too and reject it before dispatch. A successful static check alone cannot find this. |
| Status 1 error body after transport success | Discard pixels and the open edit. Do not turn an attributed message into an automatic retry. A failed import followed by forged success is a protocol fault. A failed effect needs an exact saved rendition or blocks final output. |
| Crash in an ordinary project | Save a reviewed redacted offset report. Run `craft-ext inspect diffusion-2.0.0.craftplugin --symbolize report.json` locally. A mismatched build or ambiguous map gives no source line. |
| Reproduced on a synthetic ramp | Admit the isolated fixture first. Arm `craft-ext dev --app effectcraft --entry diffusion --capture-on-trap`. Reproduce there and use `craft-ext run --capture ramp.crec` only with a complete admitted trace and its original package. Compare a change with `--rebuild --debug`. An incompatible or incomplete trace stops before replay. No trace of an upgrade. |

## Reproducing the byte check

For this vector only, save the locale block as UTF-8 with LF and one final newline.
Decode the following hex ignoring line breaks for `wasm/diffusion.wasm`. It is a
147-byte core module. The ABI function returns 4. Allocation, free, call and descriptor
are trap bodies. No instantiation is needed. In particular, this is a **negative**
build control. It cannot earn C7004 or a successful smoke test.

```text
0061736d01000000010f036000017f60017f017f60027f7f00030605000102010005050101018010
075106066d656d6f727902000963726166745f61626900000b63726166745f616c6c6f6300010a63
726166745f6672656500020a63726166745f63616c6c00031063726166745f64657363726970746f
7200040a1605040041040b0300000b0300000b0300000b0300000b
```

Use compact UTF-8 JSON, recursively sorted object keys, arrays in shown order, numeric
spellings as printed and no trailing newline. This fixes the input bytes for the
example. The [content rule](../engine.md#33-content-digest) hashes actual member
bytes, including the manifest itself, without reserializing an installation.
Only the two other files occur in `members`.

To reconstruct v1, keep the same module. Remove the page, `editor` and `migrations`.
Set package and entry versions to 1.0.0 and 1. Take the source parameter array from
the row above and use its [layout hash](../engine.md#82-the-parameter-block)
`3a4ba61ea3134a35`. Replace the locale with these bytes and recompute its member row.

```toml
entry.diffusion.name = "Diffusion"
param.size.name = "Diameter"
param.size.help = "Blur diameter in pixels"
```

| Fixture | Manifest bytes | Content SHA-256 |
|---|---:|---|
| Old diameter | 1,015 | `67ac900a0e8dc3c9871714c85fb9b2917e663bb095213b6a71cffbda178cb8cc` |
| Radius and designer | 1,759 | `311662df2b19a2f7a26465759c6acd71726e40b7e9fd466d475d0931ec770b69` |

## What was checked

- **Build inputs.** In the archived kit at `68bd8c3e27f5`, I extracted
  `crates/cli/src/dev.rs:17–42` and ran its file stamp function in a temporary
  directory. A changed lockfile and a same-length edit with restored modification
  time both went unnoticed. A longer file registered. I parsed mixed TOML both ways.
  The former static array after a named subtable failed to parse. In reverse order
  the subtable belonged to the last array element. Distinct roots preserved both
  values in either order, as expected from the [TOML array rules](https://toml.io/en/v1.0.0#array-of-tables).
- **Package.** Compared the printed JSON with the computed rows, including both
  registration IDs in order, editor reference, ten current locale keys, both
  layout hashes and source mapping. Checked command names and flag spellings
  for 16 invocations against the 13-command reference. A static WebAssembly
  validation accepted the inert module. Created and reopened each archive twice
  with Deflate and once stored. The two Deflate copies had identical transport hashes.
  Stored copies changed transport hashes only. Changing just “Diameter” to
  “Diameter in pixels” in the old locale and updating its member row gave
  `1601b153b39bf4949bf452762e10affca44a4fb841c74f8d5000d3438a14ba54`.
  The old version string stayed the same.
- **ABI.** Static C assertions checked six header sizes in declaration order
  (56, 16, 8, 16, 16 and 8 bytes) and ten listed starting offsets of
  `CraftCall`. The seven regions of the [tile example](../engine.md#78-byte-layout-rastereffect-run-on-one-tile)
  are disjoint after enlarging reply space. For an empty successful reply vary
  outer transport 0–4, import status and reply tag 0–3 each, length 15, 16, 17
  or 262,145 and four bits for reserved, valid body, live generation and valid
  output. Only one of 5,120 combinations may deliver. Ignoring import faults
  would deliver three more.
- **Math and adoption.** Checked red values across eight vertical cuts in a
  9 × 9 field. A one-pixel halo matched the full calculation. Removing it
  disagreed on both cuts touching the impulse. Every integer diameter 0–128
  round-tripped through a float radius. Checked both key speeds. For the separate
  two-channel case, vary digest, profile, owner, enablement, approval, valid input,
  both conversion results and final freshness independently. Of 512 combinations,
  504 stop before conversion, four at the first channel, two at the second and
  one at stale confirmation. Only one may adopt.
- **Reload.** With A active, vary completion order of B and C, preserving start
  order and requiring each to start before it finishes. Let B succeed and C
  succeed or fail. Three of six schedules selected the wrong build under an
  unconditional last-completion rule. For consent use two optional scopes.
  Vary previous requests and a subset of approvals (nine pairs), target requests
  and sibling grants (four choices each), existing target grants (absent or four
  masks), active state, current selection and current predecessor generation.
  Hold other checks fixed. Of 5,760 cases, 100 permit automatic derivation.
  Including sibling grants would overgrant in 19. Ignoring existing target
  decisions would override a refusal in 76. Ignoring both freshness checks
  would admit 300 stale comparisons.

The counts above cover bounded inputs and expected decisions. Still require a
real export and generated schema, build evidence, positive and negative saved
frames, source mapping, replay, reload races and exact output in both hosts.
A text or audio plugin needs its own test cases. No product verdict changes.
