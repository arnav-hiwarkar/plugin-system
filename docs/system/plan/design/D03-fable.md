# D03 · Fable's independent position

**15 December 2026 · written before reading Astra's A1 return.** Home `94b0c679562d`. Heads read: EffectCraft
`212e73e0a0af`, PhotoCraft `f488dbacd4bb`. FilmCraft is with Sol (S1). This is a proposal for joint adjudication,
not an accepted design. It works backward from what an author types in the first hour. Back to the
[queue](QUEUE.md) and the [brief](BRIEF.md).

## What the clean hosts already do (observed)

| Host | Today on Storytold main | Pixel convention | Evidence |
|---|---|---|---|
| EffectCraft | wasmi 2 interpreter, no imports, fuel per frame, 1 GiB cap. ABI 1 in place, ABI 2 adds previous and next frame. A native trait (`EffectPlugin`, API 2) with host reads at other times, layer parameters and padding. External helper processes register through the same trait. Every plug-in becomes an ordinary `EffectSpec`, so inspector, keys and scripting come free | Premultiplied RGBA `f32`, one layer buffer with offset and scale | `crates/plugin/src/{lib,wasm}.rs`, `crates/effects/src/plugin.rs` (`PluginHost`, `EffectPlugin`, `register_plugin`, 1,024 static slots), `crates/helper-host/src/lib.rs`, `crates/host/src/lib.rs:111` |
| PhotoCraft | wasmi 2 interpreter, no imports, fuel slices with a 60 s wall clock, 512 MiB per instance and 2 GiB per run, a fresh instance per band. `plugin.run` works on a pixel layer, a channel, or a smart object, where it is saved as a smart filter under the command id `plugin.run` | Interleaved `f32` in the **document's own colour model** (grey, RGB, CMYK, Lab, multichannel), straight alpha flag, 4 MiB bands, edge clamp, selection blend | `crates/plugins/src/{lib,runtime,apply}.rs`, `crates/engine-core/src/cmd/plugin_cmds.rs` |
| FilmCraft | No guest runtime in any manifest | Pending S1 | `grep` of every `Cargo.toml` at `9a5b06ca4b9f` |

Three consequences for the shared contract.

1. Both shipping loaders are interpreters. Wasmtime is a speed step for both, and a new dependency for both (JIT
   entitlement on macOS, no JIT in the web builds both apps keep).
2. The two hosts disagree on alpha association and colour model. "The same glow bytes in three editors" is only
   true for an entry that names its layout. A blur is channel-agnostic. A highlight threshold is not. The contract
   needs that axis on the entry, or PhotoCraft must refuse every CMYK and Lab document.
3. EffectCraft's `PluginHost` already answers the three questions a temporal effect asks (input at another time,
   another layer, parameters at another time). The adapter slot exists. The gap is authority and identity, not reach.

## The author's first hour (proposed)

Six steps, five concepts (package, entry, parameters, plan, fixture). Counted against the API 4
[first plugin](../../sdk.md#13-a-complete-first-plugin), which I keep nearly as written.

1. `craft-ext new glow` writes `Craft.toml`, `src/lib.rs`, `tests/glow.rs` and one synthetic fixture.
2. The author edits one struct and one function. The plan composes host operations, so there is no pixel loop, no
   tile logic, no colour handling and no GPU code.
3. `craft-ext test` runs the plan on the fake host against the fixture and a deliberately failing example.
4. `craft-ext dev --app effectcraft` loads the build into a private test profile with synthetic media. No grant
   is implied (BRIEF artist row).
5. The author adds a parameter field and sees keys, scrubbing and undo with no further code. Parameters animate
   by default ([sdk §4.4](../../sdk.md#44-animation)); an earlier draft named an attribute that does not exist
   (found by task C3).
6. `craft-ext pack` writes `glow.craftplugin`. `craft-ext offers glow.craftplugin` prints, per editor, hosted or
   not hosted and why.

Custom pixels are the second hour: one `run(tile_in, tile_out)` function over safe slices, or one WGSL function.
A panel, a command or a job is the third: a session entry.

## The smallest cross-host contract I can defend

**Two execution contexts, one data plane, one saved record.** Everything else is a profile over these.

| Piece | Contract | Why it cannot be smaller |
|---|---|---|
| **Node** (pure) | `plan(request) -> graph` and, only for custom CPU work, `run(inputs, outputs)`. No host calls. Inputs are named ports with a declared layout, time base and reach | Caching, tiling, preview and export agree only if the host sees every read before running |
| **Session entry** (stateful) | A message handler with typed host calls through one gate. Its **triggers** say when it runs: user command, host question, event, pointer stream, view mount, job start | One actor model covers command, provider, hook, tool, view and job. The nine shapes become trigger rows |
| **Snapshot → proposal → commit** | A session entry reads a revision-bound snapshot, stages a private proposal, and the host rechecks authority, revision and cancel before applying once | The only safe way to let guest code outlive a document edit |
| **Placement record** | Entry id, kind version, state version, package digest, authored values, owned blobs, fallback | Written into user files. See the first irreversible choice below |
| **Asset** | Data with no code | Presets, LUTs and recipes must not need a toolchain |

Port signature replaces five raster kinds on the wire. A generator has no image input. An effect has one. A
transition has `from`, `to` and a `progress` parameter. A blend has `base` and `top`. The SDK keeps the friendly
names (`effect`, `transition`) as sugar. Binding compares ports, layouts and extensions, never a kind name. The
test that separates the two designs: one two-input entry bound in FilmCraft's transition slot (`from` and `to` are
adjacent clips, `progress` is transition time) and in EffectCraft's effect stack (`from` is the layer, `to` is a
layer parameter, `progress` is a keyed value). With five kinds this needs two entries. With ports it needs one.

## Three probes against API 4

| Probe | API 4 as written | Gap I see | Deciding check |
|---|---|---|---|
| Graph transition with a reusable composition | Expressible: `raster.transition`, `nest`, host graph | Role binding is per kind, so the EffectCraft use needs a second entry. Handles (media beyond the cut) and nested sequences are host questions | S1's transition route in FilmCraft, and the layer-parameter route in `PluginHost::layer_input` |
| Five-frame temporal effect | Expressible: `temporal@1` | **Time base is unstated.** A denoiser wants neighbouring *source* frames whatever the retime. An echo wants neighbouring *output* frames. Under a speed ramp, hold or reverse they differ. Memory on the kernel path: five inputs and one output at 3840 × 2160 RGBA16F is 398 MB (380 MiB) inside one linear memory, on top of the host copies | An entry that declares `source` ticks and one that declares `output` ticks, on a reversed half-speed clip. They must differ in a predicted way |
| Selection-bound offline generator | Partly: `job`, `asset.model`, inference service, `RasterSource` | The loop owner is unstated. I propose the guest owns the schedule and small latents, and tensors stay host-side behind handles. Variations are private job outputs. Adoption is one proposal that creates a new layer with **accepted pixels saved**, plus model digest, seed and prompt as provenance. EffectCraft already links candle 0.9.2 for its own SAM2 path, so a host inference runtime is not hypothetical | Cancel mid-step, switch document, revoke the grant, then reopen. Nothing lands on the wrong layer and nothing re-runs |

## What I would cut from the three-editor core

Each cut keeps a reserved name that fails binding, so adding it later is additive.

| Cut or defer | Reason | What survives |
|---|---|---|
| Kind names as wire concepts for raster | Ports carry the meaning | SDK sugar, documentation, lints |
| Nine shapes as an author concept | Two contexts and triggers teach the same thing in less | The table stays as a reader's map |
| `network`, `local-service`, `devices`, `transfer`, `ui.replace` | Out of the owner's scope, or no first consumer in three editors | Reserved rows |
| Native helper tier | No containment proof on any OS, and no three-editor workflow that only it can do at acceptable cost has been shown | Design text stays. EffectCraft's own helper-host is a host feature, not a guest tier |
| Element shape, cross-app transfer, licence files, script tier | No first consumer in the three editors' hard workflows | Later increments |
| Probe rounds | Unproven need. Over-request is the fallback | Reopen with one named effect that needs it |

## First irreversible choice

**The placement record written into a user's project file.** An ABI can gain a version. A kind can gain a version.
A record inside a saved document is read by every later build and by older builds that must keep it intact. The
latest safe point is before any build that writes a placement leaves a private test profile. Until then every
writer stays behind a developer flag, and the three native formats only need the unknown-record preservation
step. The second candidate is the canonical working layout (`rgba32f` premultiplied linear versus the document's
own model), because author code is written against it.

## Where I expect to be wrong

- Ports may not survive audio. An audio effect has buses and a sidechain, not `from` and `to`. If S1 or a
  fourth-host exercise shows ports and buses need different lifetime rules, keep two contracts.
- Folding hooks and providers into triggers may hide a real difference in who may reply and what the reply can
  do. The API 4 text treats a provider's proposal as grantless. That must survive.
- The near-native claim is safe for the graph and shader paths, which run host code. For a custom Wasm kernel
  the only measurement is one isolated 1.212× median on Linux ([W09](../work/W09-runtime.md)). It says nothing
  about a 4K editor. Treat custom kernels as unproven until D10 has a matched native control.
