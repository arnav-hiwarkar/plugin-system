# R06 · Independent second-writer trace of D06

> **Integrator note (Fable, 15 December 2026).** Task RH1, a fresh Fable 5.2 High, last written about 07:16 UTC. An
> independent trace of the EffectCraft chapter; nothing was built or run. It opened 155 citations: none points at a
> wrong file, seven anchors are a few lines off, and five claims are corrected. It lists seven paths the chapter's
> inventory misses, confirms both failing verdicts (peer stage fidelity and decoded identity) with worked numbers, and
> rules the cutover unsafe as written. D06 revision 2 is the next task for this chapter.

**15 December 2026 · task RH1 · independent review, not a lead position.** Source pin: `plugins-effectcraft` at
`212e73e0a0af` (HEAD verified, tree clean). Chapter read: the private D06 draft of task H1 (599 lines). Contract read at
`plugins-home` commit `7c1762d`: D04-contract, D13a-temporal, D03-merge, QUALITY. Source reading and arithmetic only.
Nothing was built or run. The traces in sections 2 to 4 were made from the source, not from the chapter's trace. Paths
in tables are relative to `plugins-effectcraft/`.

## 0. Result in brief
- **Citations.** All 155 citation occurrences were opened. None points at a wrong file or a missing line. Seven anchors
  (nine occurrences) land near the claim, not on it. Five claims need a correction (section 1).
- **Both failing verdicts hold.** A2-O1 is confirmed with two additions: the collapse runs both ways, and at this pin
  only helper effects can reach the peer read. D13e is confirmed as written.
- **No cache carries plug-in identity.** Every key is built from the project, the source files and a renderer version
  string. A failed plug-in returns its input, and that buffer is stored as a normal result.
- **Paths missing from R1 to R18:** the idle-time disk writer and the disk re-key, the control-channel frame writer and
  screenshot, the proxy read side, the offloaded queue render, and the disk-backed layer cache behind Save Frame
  (section 3.8).
- **The cutover is not safe as written** (section 5.9). The disk caches survive it under an unchanged key, and from P3
  to P7 both systems can claim one effect group by id.
- **Weakest acceptance check:** P8. It passes on a build that silently drops every legacy effect group and exports the
  frame without it.

## 1. Citation check
Method: every `plugins-effectcraft/<path>:<line>` in the chapter (155 occurrences, all nine sections) was opened with
two lines of context each side. For about 90 the surrounding function was read too.

**Imprecise anchors.** The claim is true; the line is nearby.

| D06 line | Cited | Correct location |
|---|---|---|
| 21 | `crates/render/src/pipeline.rs:907` (a comment) | Unresolved ids are dropped at `:913` to `:914` |
| 19 | `apps/effectcraft/src/main.rs:572` (session made) | Wasm scan `:583`, library `:586`, helpers `:590` |
| 185, 301 | `crates/export/src/encode.rs:386` (a flag) | Packed wrap `:396`, hand-off to the encoder `:400` |
| 300, 457 | `crates/gpu/src/yuv.rs:142` (end of `record`) | `record` is `:80`; the readback is `convert`, `:147` |
| 193 | `crates/engine/src/home/templates.rs:900` | Poster render is `:902` |
| 195 | `crates/engine/src/cmd/puppet.rs:38` (doc comment) | `PuppetSource` is `:41` |
| 80 | `crates/engine/src/lib.rs:220` (script runner field) | Start-up `main.rs:599`, shutdown `main.rs:867` |

**Claims that need a correction.**

1. *R7, "thread-local cache".* The key is (project address, comp, layer, time bits, post flag, a hash of the sampled
   layer's debug text): `plugins-effectcraft/crates/expr/src/sample.rs:34`, `:70`. The only eviction is a full clear at
   32 entries (`:114`). An entry outlives the frame and belongs to one worker thread.
2. *R10, "separate synchronous render".* Save Frame, Copy Frame, scopes, snapshots, posters and the layered exports go
   through `Session::renderer`, which attaches the session layer cache
   (`plugins-effectcraft/crates/engine/src/session/render.rs:15`). That cache has the disk cache behind it
   (`plugins-effectcraft/crates/engine/src/settings/session_settings.rs:260`). These writers are not cold.
3. *Section 3.* A WebAssembly plug-in cannot reach `RenderHost::layer_input` at this pin. The loader refuses a manifest
   with a layer parameter (`plugins-effectcraft/crates/plugin/src/wasm.rs:141`), and the ABI 2 bridge calls only
   `input_at` for the previous and next time (`:343`). Only helper effects use the peer read
   (`plugins-effectcraft/crates/helper-host/src/client.rs:582`). The chapter's section 3 should say so.
4. *Section 5, "snapshots project work".* The queue snapshot is the project only
   (`plugins-effectcraft/crates/engine/src/render_queue.rs:768`). Effect ids resolve against the live process-wide
   registry on every frame (`plugins-effectcraft/crates/render/src/pipeline.rs:914`). The footage pool and the
   accelerator are shared with the live session (`render_queue.rs:769`, `:771`).
5. *Section 1, registry.* 1,024 slots confirmed (`plugins-effectcraft/crates/effects/src/plugin.rs:591`). Nothing
   unregisters. So "disabled", "revoked" and "replaced by another build" cannot happen inside one run of the old path.
   Only "failed" and "registered late" can. A replacement needs a restart, which is why the disk caches matter most.

The arithmetic in sections 4 and 7 was recomputed and is right: 7,776,000 and 12,441,600 bytes; 379.6875, 759.375,
1,392.1875 and 1,518.75 MiB; 6,967,296 bytes per worker; 785.953125 and 812.53125 MiB; 373,248,000 texel visits.

## 2. Two writers traced end to end
**Fixture for both.** A 1920 × 1080, 25 fps, 8 bpc composition. One layer: a PNG still with one WebAssembly plug-in
effect. The effect group's only link to the plug-in is its match id string
(`plugins-effectcraft/crates/project/src/props.rs:258`).

### 2a. Movie export through the render queue, direct GPU plane hand-off

| Step | Where | Holds the pixels | Key or identity |
|---|---|---|---|
| 1 Start | `crates/engine/src/render_queue.rs:705` | Nothing. Path checks only | none |
| 2 Snapshot | `render_queue.rs:767` | `Work`: project, footage pool, GPU | Project pointer |
| 3 Run caches | `render_queue.rs:435`, `:58` | Two new memory-only layer caches | Per run (`:490`) |
| 4 Encode loop | `crates/export/src/encode.rs:386` to `:400` | A batch of rendered frames | Position in batch |
| 5 Plane request | `crates/export/src/pipeline.rs:928`, `:889` | Packed plane bytes | Length (`:911`) |
| 6 Renderer | `crates/export/src/pipeline.rs:552` | Snapshot plus run cache (`:580`) | none |
| 7 GPU frame | `crates/gpu/src/lib.rs:415` | Canvas texture from a pool | Width, height |
| 8 Layer content | `crates/render/src/pipeline.rs:1651` | Layer cache entry | Layer key |
| 9 Stack | `crates/render/src/pipeline.rs:913` | none | Effect id, global table |
| 10 Plug-in run | `crates/effects/src/plugin.rs:706` | Pooled guest instance | Slot index |
| 11 Upload | `crates/gpu/src/context.rs:1863` | Texture kept with the buffer | Buffer address |
| 12 Conversion | `crates/gpu/src/yuv.rs:80`, `:147` | Staging buffer | Byte size |
| 13 Encoder | `crates/export/src/encode.rs:170` | Y, U and V slices | Output frame index |
| 14 File | `crates/export/src/out.rs:26` | Created at the final path | Path |
| 15 Finish | `render_queue.rs:876`, `:945` | Status, then post-render action | Queue item id |

Notes. One pair of caches serves every item and every output module of the run (step 3). Batch n is encoded while batch
n+1 renders (`encode.rs:409`). The texture pool is at `plugins-effectcraft/crates/gpu/src/context.rs:221` and staging
buffers are reused by size (`:712`). The step 8 key is `layer_key`
(`plugins-effectcraft/crates/render/src/cache.rs:795`), then the clip key and the content key
(`plugins-effectcraft/crates/render/src/layers.rs:414`). It hashes the effect group's text and values and has no build,
no outcome and no registry state. A failure at step 10 returns the input (`plugin.rs:728`); the error is stored per
manifest id (`:727`).

A movie layer differs at steps 8 and 11. Its processed layer is not kept (`cache.rs:851`). The decoded picture comes
from the media pool (`plugins-effectcraft/crates/media/src/pool.rs:1502`). The pool key (`pool.rs:45`) is path, nominal
frame index, interpretation, matte, size, rows and an 8-bit flag. The picture is uploaded through a cache keyed by the
decoded image's address and the colour conversion (`context.rs:1808`). The CPU plug-in step then costs a download and an
upload (`plugins-effectcraft/crates/gpu/src/effects.rs:212`).

### 2b. Image sequence with Skip Existing
Steps 1 to 3 and 6 to 11 are the same. The differences:

- The frame list is filtered first. A frame whose file exists is not rendered
  (`plugins-effectcraft/crates/export/src/lib.rs:388`). "Exists" is `Path::exists`
  (`plugins-effectcraft/crates/export/src/out.rs:33`), or with storage overflow a file of the same *name* in any
  overflow folder (`plugins-effectcraft/crates/export/src/pipeline.rs:1036`).
- A rendered frame comes back as a float image (`pipeline.rs:845`, `:952`), is encoded in memory, then written with
  `File::create` at its final name (`lib.rs:393` to `:399`). Each file is visible at once. There is no manifest, no set
  commit and no temporary name.
- The file system is therefore a cache whose key is the path with the frame number in it. It is the only store in either
  trace that survives a restart.

### 2c. What each store would serve after a disable, revoke, replacement or failure

| Store | Serves an earlier result? |
|---|---|
| Run layer cache (step 8) | **Yes.** A still layer runs the plug-in once for the whole movie |
| Uploaded layer texture (step 11) | Yes. It follows the cached buffer |
| Batch of rendered frames (step 4) | Yes, up to one batch. Nothing is rechecked before encoding |
| Plane bytes (step 5) | Yes. Length is the only test |
| Existing sequence file (2b) | **Yes, of any age.** A zero-length file from a crash counts |
| Composition proxy | Yes, where Proxy Use allows it. A baked movie stands in for the comp |
| Media pool, picture cache | Source pictures only. Subject to D13e instead |
| Texture pool, staging buffers | Only after a device fault. The guard is one health check |
| Session layer cache, disk cache | **No.** The queue's caches have no disk behind them |
| Global registry (step 9) | The reverse problem: not in the snapshot, so it can change mid-movie |

A failed run stores the pass-through buffer under the same key as a good one, so "serves an earlier result" includes
"serves the layer without the effect". The health check is at `plugins-effectcraft/crates/gpu/src/lib.rs:431`. The proxy
read is at `plugins-effectcraft/crates/render/src/pipeline.rs:1012`.

## 3. Stale-result injection, boundary by boundary
Two facts make every sequence below work. A plug-in failure is a pass-through
(`plugins-effectcraft/crates/effects/src/plugin.rs:728`). An unresolved id is dropped from the stack
(`plugins-effectcraft/crates/render/src/pipeline.rs:914`). Neither changes a cache key. No command clears a cache when a
plug-in loads, a package installs or a helper stops: `effect.plugins.load` ends at
`plugins-effectcraft/crates/engine/src/cmd/effect.rs:72` without touching one.

### 3.1 GPU texture reuse in the viewer
1. Put a helper effect on a text layer with no animation. View it with the GPU on.
2. The helper crashes while frame 10 renders. The input is returned and kept under the layer key. Its texture is
   uploaded once and reused (`plugins-effectcraft/crates/gpu/src/context.rs:1863`).
3. The helper restarts. The layer is static, so every later frame has the same key. The text shows without the effect
   until the layer is edited. Whole frames also sit in the frame cache as GPU textures.

In the other order (good result cached, helper then stops) cached frames keep the effect and new ones lose it. **Stopped
by:** P1 (no pass-through result to store) and P2 (identity in the key). The recheck on a whole-frame texture hit is P5;
on resident textures it is P6. P3 opens the viewer before P6, so P3 must pin the CPU route for affected comps or it
depends on a later patch.

### 3.2 Disk frame cache
1. Install build 1 of a plug-in. Open a project and scrub. Frames that cost more to render than to read back go to disk
   (`plugins-effectcraft/crates/ui-egui/src/frames.rs:2195`).
2. Quit. Replace the file with build 2 under the same id. Start again and open the unchanged project.
3. The worker asks the disk first (`frames.rs:2156`). The key is the renderer version string, the project content,
   frame, scale and options (`plugins-effectcraft/crates/render/src/disk_cache.rs:2090`, `:2145`). The entry check
   compares footage file stamps only. Build 1's frames are shown as current.

**Stopped by:** P2, if the record's digest reaches the content key, plus a hit-time authority check in P5. Two insertion
paths are named by no patch: section 3.8, items 1 and 2.

### 3.3 Expression sampling of a post-effect layer
1. Layer B's position reads `sampleImage` of layer A after effects. A has a helper effect.
2. Render one frame. The worker thread keeps A's buffer under the key in section 1, item 1.
3. The helper fails, or a missing plug-in is loaded. The project did not change, so the address, the time and the layer
   hash are the same. That thread keeps answering from the old buffer. A thread without the entry renders A again and
   gets the other answer. B's position depends on which thread drew the frame.

Separately, when the sampled render gives nothing, the answer is transparent black
(`plugins-effectcraft/crates/expr/src/sample.rs:128`). That moves B as if it were a fresh value. **Stopped by:** P4 (it
names `expr/src/{sample,host}.rs`) with P1's typed result. Clearing the cache on revoke cannot work, because the caches
belong to pool threads. The generation has to be in the key.

### 3.4 Derived edits
- **Auto-trace through a proxy.** Layer P is a precomp. Its inner comp has a plug-in effect and an enabled proxy.
  Auto-trace builds a renderer with default options (`plugins-effectcraft/crates/engine/src/cmd/autotrace.rs:110`).
  Default Proxy Use follows each item's switch (`plugins-effectcraft/crates/project/src/render_queue.rs:46`), so the
  trace reads the baked movie (`plugins-effectcraft/crates/render/src/pipeline.rs:1012`). The plug-in is never asked.
  The masks are written in one edit (`autotrace.rs:130`).
- **Auto-trace without a proxy.** The inner plug-in fails, the contours come from the picture without it and the edit is
  committed. A frame with no source gives an empty contour list (`autotrace.rs:119`), not an error.
- **Tracking and scene detection** read through the session layer cache, which is disk-backed
  (`plugins-effectcraft/crates/engine/src/cmd/scene_detect.rs:31`).
- **Proxy bake.** Create Proxy queues an item with a Set Proxy action
  (`plugins-effectcraft/crates/engine/src/cmd/proxy.rs:199`). Edit the comp while it renders. The action attaches the
  file to the live comp with no comparison to the snapshot
  (`plugins-effectcraft/crates/engine/src/render_queue.rs:953`).

**Stopped by:** P5 for the edit and the attachment race; both are in its check. The proxy *read* side is not listed
(3.8, item 3).

### 3.5 Thumbnails and snapshots
- **Thumbnail.** The key is the comp content key, time, two preferences, size and a reload counter
  (`plugins-effectcraft/crates/engine/src/session/render.rs:162`). A thumbnail drawn while the plug-in was failing or
  not yet loaded stays until the comp is edited.
- **Snapshot.** Take Snapshot stores image, comp, time, scale and encoding
  (`plugins-effectcraft/crates/engine/src/cmd/viewer_cmds.rs:169`). Show Snapshot puts it in the viewer with no mark.
  The capture reads the disk-backed layer cache, so it can be stale when it is taken.
- **Template poster.** A default session renders it (`plugins-effectcraft/crates/engine/src/home/templates.rs:499`).
  With the kit a default session has no kit port, so the poster must be left out, as the chapter says.

**Stopped by:** P5 (R1, R3, R16). P1 names `session/render.rs`. P5's module list omits `engine/src/home`.

### 3.6 Render queue item made from a frozen snapshot
1. Queue one composition with two output modules. Start the render.
2. Module 1 renders. The layer buffers stay in the run's caches.
3. The helper stops, or the user loads a plug-in that was missing. Module 2 and every later item are served from the run
   caches where the key matches, and from the changed registry where it does not. One file has the effect and the other
   does not, or one movie changes part way through. Both items finish as Done and their post-render actions run.

On the web the item goes to a worker as project JSON (`plugins-effectcraft/crates/engine/src/render_queue.rs:756`). The
worker's registry is empty, so every plug-in effect is dropped. **Stopped by:** P5 with P1. Add "between two output
modules" to the chapter's failure fixture.

### 3.7 Encoder hand-off
1. 8 bpc project, H.264, RGB, no crop or resize, GPU on. This selects the direct plane route
   (`plugins-effectcraft/crates/export/src/encode.rs:394`).
2. The plug-in step fails on frame k. The planes are the right length, so they pass
   (`plugins-effectcraft/crates/export/src/pipeline.rs:911`) and are encoded.
3. Or revoke after a batch has rendered and before it encodes. The batch is encoded and muxed. The file has been at its
   final path since it was created (`plugins-effectcraft/crates/export/src/out.rs:26`).

**Stopped by:** P5 (refuse the direct branch, stage the output) and P6 (bind the receipt to the planes).

### 3.8 Paths the chapter's inventory does not list
1. **Idle-time second disk writer.** `persist_missing` copies frames from memory to disk later, from the UI idle path
   (`plugins-effectcraft/crates/ui-egui/src/frames.rs:1388`, called at
   `plugins-effectcraft/crates/ui-egui/src/app/prefetch.rs:620`). It tests file completeness, the reload generation and
   cost. R5 anchors the worker's insertion only. A frame rendered before a revoke can be written after it.
2. **Disk re-key without a render.** `carry_disk` links kept frames to a comp's new content key when an edit is judged
   not to touch them (`frames.rs:1480`). A pin upgrade or a migration is an edit. The dirty-span rule must treat it as
   touching every frame of the placement.
3. **Composition proxy, read side.** R11 covers making and attaching a proxy. Nothing covers reading one
   (`plugins-effectcraft/crates/render/src/pipeline.rs:1012`, `:1094`). Every consumer with default options reads it,
   including expressions (`plugins-effectcraft/crates/expr/src/sample.rs:90`) and the source-scope tools. A proxy has no
   label and no provenance.
4. **Control-channel writers.** `render.frame` renders and writes a PNG or returns it inline
   (`plugins-effectcraft/crates/ui-egui/src/control.rs:855`, through `session/render.rs:189`). `ui.screenshot` writes
   whatever the viewer shows, a stale stand-in included (`control.rs:341`). Neither is R10. P5 names no module for
   either.
5. **Offloaded queue render and worker jobs.** `render_queue.rs:751` to `:765` and
   `plugins-effectcraft/crates/engine/src/background/offload.rs:66`. R6 is the frame reply only.
6. **Disk-backed layer cache behind the one-shot writers** (section 1, item 2). R5 treats the layer cache as a viewer
   matter.
7. **Run caches shared across output modules** (`render_queue.rs:435`). Inside R12, but not named as a cache.

Checked and found covered: scene detection (R8's tracking anchor), warp and mask tracking (R9 class), the Cryptomatte
probe memo (R9), the unregistered library preview (L1), the older-revision stand-in shown while an edit renders
(`frames.rs:1193`, R4), and the command-line tool (benchmarks only, no writer of its own).

## 4. The two failing verdicts
### 4a. A2-O1, peer stage fidelity: confirmed, with two additions
What the code returns, per source choice. Sources: `plugins-effectcraft/crates/effects/src/plugin.rs:668` to `:675`,
`plugins-effectcraft/crates/effects/src/lib.rs:664`, and `plugins-effectcraft/crates/render/src/fx_host.rs:70`, `:89`,
`:170`.

| Choice | Current time | Other time, peer layer | Other time, own layer |
|---|---|---|---|
| 0 Source | Raw source | Source **with masks** | Raw source |
| 1 Masks | Source with masks | Source with masks | **Raw source, masks lost** |
| 2 Effects and Masks | Content after effects | Content after effects | Nothing |

- The collapse is real. Line `:673` maps choices 0 and 1 to one boolean. A peer's masked-out pixel is visible at the
  current time under Source and gone at any other time.
- *Addition 1.* It also runs the other way. On the effect's own layer, Masks at another time returns the raw source, so
  a masked-out pixel reappears.
- A read that keeps masks at another time already exists (`fx_host.rs:187`). The bridge never calls it. No raw-source
  read at another time exists for a peer.
- Geometry: `pixels` takes bounds from the stored current context (`fx_host.rs:23`) although the buffer was rendered at
  the shifted time (`:175`). Confirmed.
- *Addition 2.* Reachability, as in section 1, item 3: helper effects only.

**Clock, worked at 50% stretch.** Layer time is `(comp − start) × 100 / stretch`
(`plugins-effectcraft/crates/project/src/layer.rs:715`). At 50% the layer clock runs twice as fast as the comp. Take a
25 fps comp, effect layer start 0, comp time 2.00 s, so layer time 4.00 s. The frame rate given to the plug-in is the
comp's (`plugin.rs:690`), so "one frame back" is layer time 3.96 s.

| Read at layer time 3.96 s | Comp time used | Comp frame |
|---|---|---|
| Correct, by `Layer::comp_time` (`layer.rs:722`) | 0 + 3.96 × 50 / 100 = **1.98 s** | 49.5 |
| Own layer, `input_at` (`fx_host.rs:117`) | 1.98 s | 49.5 |
| Peer, `layer_input` (`plugin.rs:674`) | 2.00 + (3.96 − 4.00) = **1.96 s** | 49.0 |

The peer read is 0.02 s early. That is half a comp frame, and a different picture from the own-layer read made for the
same layer time. The error is `delta × (1 − stretch / 100)`. Five frames back (3.80 s) should be 1.90 s and is 1.80 s,
2.5 comp frames off. At the chapter's 200% the same one-frame request should be 1.92 s and is 1.96 s. A reversed layer
reads the wrong way in time, since a negative stretch is kept (`plugins-effectcraft/crates/project/src/limits.rs:46`). A
start offset alone does no harm: it cancels.

**What the proposed fixture misses.** It stretches two instances of a nested comp. The fault is in the stretch of the
layer that *carries the effect*. If only the peers are stretched and the effect sits on a 100% layer, the delta is equal
on both clocks and the old code passes. The fixture must stretch the effect-bearing layer, give the peer a different
stretch, read at a non-zero offset, and include a reversed layer.

### 4b. D13e, decoded identity: confirmed
Identity available at each hop for one movie picture:

| Hop | Where | Identity that exists there |
|---|---|---|
| Renderer | `crates/render/src/pipeline.rs:1198` | Item, proxy or original, source time |
| Pool lookup | `crates/media/src/pool.rs:1384` to `:1397` | **Nominal** frame index; a media time |
| Container | `crates/media/src/craft_source.rs:1971` | Sample index and presentation time |
| Decoder cache | `crates/media/src/craft_source.rs:2501` | Emitted time per picture |
| Decoder return | `crates/media/src/craft_source.rs:2056` | The frame alone |
| Conversion | `crates/media/src/pool.rs:1876` to `:1899` | Width, height, pixels |
| Pool store | `crates/media/src/pool.rs:1502` | The nominal key and a file list |
| GPU picture | `crates/gpu/src/context.rs:1808` | Image address and conversion |
| Planes | `crates/export/src/pipeline.rs:911` | Byte length |
| Encoder | `crates/export/src/encode.rs:400` | Output frame index |

- The media time is the nominal frame's start plus a quarter frame at the native rate (`pool.rs:1393`).
- The container result stays in local variables. The decoder cache keeps the emitted time beside each picture; a missing
  one becomes 0 (`craft_source.rs:2512`).
- **Identity is lost at the decoder return.** Whether the frame was the exact picture or the fallback is not returned.
- **Earlier picture than requested: yes.** With no picture at exactly the target time, the code takes the latest one at
  or before it. Failing that it takes the first one it has, which may be later (`:2060` to `:2066`). The wait loop stops
  when any picture at or after the target exists (`:2030`), so a decoder that stamps its output differently from the
  container reaches the fallback.
- **Conversion drops identity: yes.** The frame is built with its time (`craft_source.rs:2573`). The converted image has
  three fields (`plugins-effectcraft/crates/raster/src/lib.rs:78`).
- **The hand-off validates size only: yes** (`pipeline.rs:911`).

**Worked example**, with the chapter's labels at 0, 30, 75, 100 and 155 ms and a 25 fps interpretation:

- Request at 80 ms: frame index 2, media time 80 + 10 = 90 ms, sample 75. Intended.
- Request at 79 ms: frame index 1, media time 40 + 10 = 50 ms, sample **30**. An exact read at 79 ms is 75. The alias
  happens before the container is asked, as the chapter says.
- Request at 80 ms where the decoder stamps the 75 picture 0: no exact match, so the fallback returns the latest picture
  at or before 75, which is 30. The pool stores it under index 2. Every later reader of that frame gets the wrong
  picture, in the viewer and in the queue, because the pool is shared.

One addition for P4. The decoder, the frame type and the container index live in the shared library (imported at
`craft_source.rs:36` to `:49`). The receipt needs a library change and a pin move before the EffectCraft patch can land.
The chapter says "extend the shared media API", but P4 lists no such dependency.

## 5. Patch sequence
Each entry gives the module gaps (with anything needed from a later patch), the cheapest wrong implementation its check
would pass, and a tighter check. Paths in this section are relative to `plugins-effectcraft/`.

**P1 · typed demands, results and refusal.**
- *Gaps.* `crates/effects/src/{lib,plugin}.rs` (the render function type is infallible, `lib.rs:677`),
  `crates/render/src/accel.rs` (the target trait, `:394`) and `crates/gpu/src/effects.rs`. "Keep all unqualified plug-in
  sinks closed here" needs the sinks, which are P5's modules: the renderer returns an image, not a result, at 26
  construction sites.
- *Cheapest wrong.* The reducer records the right diagnostic per group while the failed group still passes its input
  through and the frame is cached and shown. The check looks only at the two diagnostics.
- *Tighter.* After A fails: the viewer does not show the frame as current, the layer cache has no entry for the key,
  Save Frame writes no file, and a `sampleImage` reader gets an error, not zero.

**P2 · reader and history before durable writer.**
- *Gaps.* The memory frame identity (`crates/ui-egui/src/frames.rs:629`) and the dirty-span carry (3.8, item 2). The
  schema check is in the shared library (`crates/project/src/item.rs:373`), so a library change comes first.
- *Cheapest wrong.* An optional field with a default round-trips through every listed step. A prior build drops it on
  save unless the schema number moves. If the comp's pixel form leaves it out, no cache key sees a pin upgrade.
- *Tighter.* After a pin upgrade, and again after undo, the layer key, both content keys, the thumbnail key and the
  sample key change and change back. Add paste into a second project and a template pack round trip. Grants are not in
  the project, so their generation must enter each key from outside.

**P3 · private preview through the real stack.**
- *Gaps.* The viewer may choose the GPU, and a GPU frame has no CPU pixels to check or store
  (`crates/ui-egui/src/frames.rs:724`). That is P6.
- *Cheapest wrong.* Flush the frame and layer caches once on revoke. The foreground viewer passes. Disk entries return
  after a restart, a job in flight inserts after the flush (`frames.rs:2252`), and side panes, thumbnails and the
  snapshot keep theirs.
- *Tighter.* Revoke, restart, reopen: no effect from disk. Revoke with a job in flight. Revoke, wait for idle, confirm
  `persist_missing` wrote nothing. Add the id-collision fixture of 5.9.

**P4 · temporal and decoder receipt.**
- *Gaps.* `crates/render/src/layers.rs` (content key, `:414`) and the shared library (4b).
- *Cheapest wrong.* Receipt: label the frame with the *requested* sample time. Stages: fix the three-way choice and keep
  the layer-clock delta. The chapter's decoder test catches the first. Its stage fixture does not catch the second (4a).
- *Tighter.* The 4a fixture change, and force the fallback at `craft_source.rs:2060` directly.

**P5 · close all sinks.**
- *Gaps.* `crates/engine/src/home` (R16), `crates/engine/src/session/render.rs`, `crates/ui-egui/src/control.rs`,
  `crates/ui-egui/src/app/prefetch.rs`, the panel files behind R1, R2 and R4, and `crates/render/src/disk_cache.rs`.
- *Cheapest wrong.* One authority check when the queue starts. For Skip Existing, accept any file newer than the
  project.
- *Tighter.* A stale frame file *newer* than the snapshot, a zero-length one, and one of the same name in an overflow
  folder. Revoke between two output modules. A proxy read by an expression after its comp changed.

**P6 · GPU and direct writer.**
- *Gaps.* `crates/gpu/src/upload.rs` (picture cache) and `crates/render/src/accel.rs`.
- *Cheapest wrong.* Build the plane's receipt from width, height and frame index when the bytes return. That hashes the
  request. A digest of the bytes read back is not enough either: the previous frame's planes are valid bytes of the
  right size.
- *Tighter.* Swap two frames' planes inside one batch (`encode.rs:409`), and hand frame k−1's staging contents to frame
  k. Both must be refused.

**P7 · editor extensions.**
- *Gaps.* None in the list. Undo is refused while a script render host is active
  (`crates/engine/src/session/edit.rs:165`); the kit needs the same rule stated.
- *Cheapest wrong.* Apply the accepted proposal to the current project by layer position. It passes when nothing changes
  between capture and acceptance. The named gaps are listed but are not in the check.
- *Tighter.* Between capture and accept: an unrelated edit, an undo, and a delete or reorder of the target. Acceptance
  refuses or follows the stable id. Exactly one history entry results.

**P8 · cutover and cleanup.**
- *Gaps.* The by-id lookups outside L1 to L6: `crates/render/src/cache.rs:830`, `crates/gpu/src/walk.rs:358`,
  `crates/render/src/pipeline.rs:1735` and `crates/ui-egui/src/panels/effect_controls/panel.rs:229`.
- *Cheapest wrong.* Delete the registry. Old groups become unknown ids, the stack drops them, and exports succeed
  without the effect. "Open/save with legacy unavailable groups" passes. This is the weakest check in the sequence: it
  makes today's quiet failure the permanent state.
- *Tighter.* Export, Save Frame and `sampleImage` on a project with an enabled legacy group must stop and name the
  group. The same project with warm disk frames from the previous build must not show them.

### 5.9 Is one production cutover safe?
No, for two reasons.

1. **Across the cutover, through the disk.** Opening an old project in the new build does not change it, so its content
   key is the same. The renderer version string is the only other input
   (`plugins-effectcraft/crates/render/src/disk_cache.rs:2047`, `:2075`, `:2091`). Frames and layer buffers that the
   legacy plug-in drew are valid entries. They are shown as current while the placement is reported unavailable. P8 must
   change that string or purge the cache. No patch says so.
2. **Before the cutover, by id.** From P3 to P7 the legacy registry still loads at start
   (`plugins-effectcraft/apps/effectcraft/src/main.rs:583`) and is consulted by id with no project argument
   (`plugins-effectcraft/crates/effects/src/lib.rs:806`). Suppose a kit placement keeps the legacy match id on its
   effect group, as a port that keeps its name would. The stack then resolves the legacy spec for the same group the kit
   step is planned for. The temporal classification, the margin lookup and the warning sign answer for the legacy
   plug-in too. The kit record needs its own group kind, or an id space the legacy loader refuses, from P2.

## 6. Plug-in capability that is really native-only
- **Peer layer reads.** D03's X1 binds a two-input effect through "the existing `layer_input`". At this pin that exists
  for helper effects only (section 1, item 3). For a sandboxed guest it is a new host feature, not a reuse. Section 3
  should say so.
- **Arbitrary-time reads of the own layer.** A WebAssembly guest is handed exactly the previous and next time, chosen by
  the host (`plugins-effectcraft/crates/plugin/src/wasm.rs:309`, `:343`). The step is one comp-frame duration on the
  layer clock: half a comp frame at 50% stretch, two at 200%. Parameter history, key times and source range are
  helper-only as well.
- **Script panels and start-up scripts (L6).** These are the editor's own scripting feature, not part of the plug-in
  path. Removing restored panels and automatic scripts at P8 removes a native feature. That is an owner decision and
  should not ride on a plug-in cleanup.
- **GPU effects.** Correctly not credited. Plug-in specs are always CPU
  (`plugins-effectcraft/crates/effects/src/plugin.rs:522`).

## 7. Verdict per chapter section
Each line gives the verdict, then the smallest deciding test.

1. **Present path and removal order: revise.** New build, old project with an enabled legacy group and warm disk frames
   from the old build. The viewer shows unavailable and Save Frame refuses.
2. **Pixel consumers: revise.** Revoke, leave the app idle, restart. No disk entry was written after the revoke (3.8,
   item 1). Add rows for 3.8, items 1 to 6.
3. **A2-O1: accept the verdict, revise the fixture.** Effect-bearing layer at 50%, peer at 100%, read one frame back.
   The peer read and the own read resolve to the same comp time, 1.98 s.
4. **D13e: accept.** Force the fallback at `craft_source.rs:2060` with the 30 picture for a 75 request. A strict read
   refuses before conversion.
5. **Failure: revise.** One item, two output modules, revoke between them. Module 2 fails and no second file is visible.
6. **Durable placement: revise.** A kit placement whose group keeps a registered legacy id. Exactly one system renders
   it, and the previous build refuses to open the saved file.
7. **GPU entry and accounting: blocked** on D13b and D13f evidence. The numbers are right, but no route claim can be
   tested until the runner and lowering measurements exist.
8. **Ordered patches: revise.** Run P8's check on a build that only deletes the registry. It must fail.
9. **Capability gaps: revise.** Add a row for the cache carry-over at cutover (5.9, item 1) and one for the proxy read
   side.

## Method and limits
- Not opened: the frame-rate rounding function and the frame type's fields, which live in the shared library. The worked
  examples assume a request maps to the frame whose start is at or before it.
- Helper effects start only when the user opts in at launch (`plugins-effectcraft/apps/effectcraft/src/main.rs:365`).
  The sequences in section 3 that name a helper apply to WebAssembly plug-ins wherever the trigger is a failed run or a
  late load.
- I did not test whether the comp's pixel form would include a new field on an effect group. Section 5 flags it under P2
  as a risk, not a finding.
