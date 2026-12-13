# Limits

12 December 2026 · Part of the plugin system design, under [the spine](00-spine.md) · Decided by D56 in
[decisions.md](decisions.md)

This is the only place a numeric limit is defined. Every other chapter cites a limit by its name and may print the
value beside it. Where they differ, this file wins. The kit must mirror the table in `craft-plugin-wire`
constants and test agreement.

No build, test or measurement stands behind these numbers yet. They are design defaults. The roadmap's proof set
replaces any of them with a measured value.

## 1. Rules

1. **A limit is a name, a default and a ceiling.** The default applies when nobody asks for more. The ceiling is how far
   the named party may raise it. Nobody raises a framing limit.
2. **Admission is relative to the machine.** Memory is a share of RAM, device memory a share of the adapter's budget,
   disk a share of free space. A laptop and a workstation get different answers from the same table.
3. **Show the user the numbers.** The authorized host can say "Needs 396 MiB, 210 MiB free in the plugin pool"
   and offer an action. Keep that record private. Guest replies, portable errors and developer streams get
   the code, applicable public limit name and caller-known request size only. Never include aggregate usage,
   shared free space or another consumer's identity. Apply [D158](permissions.md#package-resources-settings-and-store)
   before formatting. Privately retained details still follow the diagnostic rules.
4. **Scale comes from mechanism, not from a bigger number.** Paged reads, list edits, tiles, units with checkpoints,
   range reads and streamed writers remove the need for most caps. A cap stays only where it bounds one indivisible
   step.
5. **Who may raise.** Each row controls who can change it. An author declaration requests capacity up to
   the ceiling. Show the size for user approval of resource increases. Apply any narrower app or user budget
   and check actual capacity again. Only the specified offline allowances can extend work or elapsed time.
   An approval never lifts a fixed bound.
6. **Owner calls.** O references mark [proposed product defaults](decisions.md#left-for-the-owner).
   The mark grants no authority.

## 2. Framing

Fixed. Part of the wire format.

| Name | Value |
|---|---|
| `wire.frame` | 256 KiB per complete API control frame including its own header, padding and any log. Bound [native transport](native.md#control) separately |
| `wire.depth` | 32 levels of nesting |
| `wire.spans` | 64 spans per message |
| `wire.descriptor` | 1 MiB for the build-time descriptor |
| `wire.key` | 128 bytes per settings or store key |

## 3. One call, by shape

`work` measures guest CPU time using [engine §10.2](engine.md#102-the-budget-of-a-call) and
the qualified backend's accounting rule. `elapsed` runs from admission to validated reply.
Exclude only authorized app-pump queue and user waits. Compute queueing, staging, pending media
and device waits after admission consume elapsed time. A Processor makes no host calls.

| Shape | `call.memory` default | `call.work` / `call.elapsed` | `call.output` | `call.host_calls` |
|---|---:|---|---|---:|
| Processor, preview | 128 MiB | 100 ms / 250 ms | `span.bytes` per output span | 0 |
| Processor, offline | 128 MiB | 5 s / 15 s | `span.bytes` per output span | 0 |
| Processor, live audio | fixed at arm | `audio.stop` CPU bound, `audio.deadline` advisory | the block | 0 |
| Command | 128 MiB | 1 s / 5 s | 8 MiB of draft | 128 |
| Provider | 128 MiB | 1 s / 5 s | 8 MiB | 64 |
| Provider, per keystroke | 128 MiB | 20 ms / 50 ms | 256 KiB | 16 |
| View, Tool | 64 MiB | 100 ms / 500 ms | 2 MiB | 64 |
| Job, one unit | 256 MiB | 30 s / 60 s | 64 MiB a chunk | 256 |
| Hook, notify | 32 MiB | 50 ms / 250 ms | 256 KiB | 16 |
| Hook, check | 32 MiB | 250 ms each (`hook.check.each`), 2 s for all checks of one event (`hook.check.total`) | 256 KiB | 16 |

For ordinary calls reserve the full `reply_max` plus all output span capacities with checked
arithmetic. Count an in-place span once. Compare that sum with the shape's `call.output`.
For preview and offline Processors derive the allowance from the admitted capacities and
`reply_max` after checking each span against `span.bytes` and narrower kind bounds.
For a Job apply the check per chunk. Enforce `wire.frame` on the reply itself. A whole-frame
declaration cannot raise a record-list limit. Control, all simultaneous spans, heap and
scratch must fit together. Check cumulative draft limits separately, including inline values
sent to the host before the final reply.

Count one `call.host_calls` unit per independent read in a [read batch](engine.md#93-batching),
including refusals. The crossing itself costs no additional unit.

A check has a wall deadline. Start `hook.check.total` when the host opens the check event
and `hook.check.each` when it dispatches that check, before mailbox admission. Use the
earliest of those deadlines and the enclosing action deadline. Include all waits through
validation. At expiry close delivery and apply the moment's missing-result policy, even
if no guest ran. Never extend an outer deadline by pausing `call.elapsed`.

An Element charges its Processor part and its View part to the placement, each at its own row. An Asset runs no code.

For offline Processors and Job units only, **Larger offline** lets the user double the table
defaults for `call.work` and `call.elapsed` once per entry. Compute each value from its original
row on every admission. Take the smaller of that selected value and any applicable slot or
user cap. Slot overrides are absolute ceilings. They can permit a larger choice up to this
maximum but never select it. An absent override adds no restriction. Respect earlier
enclosing deadlines. Keep `job.elapsed`, memory, output, calls, preview and live limits unchanged.

For example, a slot capping offline work at 8 s allows 5 s by default and 8 s with the choice.
A 4 s cap stays 4 s either way. Outside live audio, three consecutive attributable budget
overruns pause the entry (`call.overruns` = 3).

## 4. Memory

| Name | Default | Ceiling and who | O |
|---|---|---|---|
| `memory.declared` | the shape's `call.memory` | Author declares `memory_max`: up to 4 GiB for Processors, Jobs and audio (the limit of 32-bit Wasm); 512 MiB for Commands and Providers; 256 MiB for Views and Tools; Hooks fixed | O8 |
| `memory.pool` | one quarter of RAM, at least 1 GiB, at most 16 GiB, for all plugin memory in one app | User may lower it. Charge each allocated or reserved instance and its staged copies through disposal. Bound pooling slots by qualified worker concurrency and memory, not tile, time or channel count. Retire idle instances before refusal | O8 |
| `memory.pool.web` | 1 GiB | Kit ceiling. The host may lower it. Reserve each instance maximum and simultaneous staging, stream and retirement charges before use (D160) |  |
| `span.bytes` | 64 MiB per span | Author declares whole-frame spans up to 1 GiB, admitted against the pool | O8 |
| `helper.memory` | 512 MiB per native helper | Author declares more; admitted against `memory.pool`. The helper is a 64-bit process | O14 |
| `helper.threads` | 1 worker | Author declares up to half the cores, at most 8. All workers share the helper’s one admitted scope (D117) | O14 |
| `helper.count` | One per package per live document, plus one documentless app-session slot per package | Fixed. Include launch and retirement. See [native §4](native.md#authority-and-placement) |  |
| `helper.failures` | 2 failed helper processes outside live audio per variant per app session quarantine that variant | Fixed |  |
| `helper.retry` | 1 automatic retry of an idempotent preview call, after confirmed exit and disposal inside the remaining budget | Fixed |  |

## 5. Device (GPU)

| Name | Default | Ceiling and who | O |
|---|---|---|---|
| `device.step.alloc` | 256 MiB of new allocations per placement step or session inference request | Author declares up to 2 GiB, admitted against half the adapter's memory budget | O8 |
| `device.array` | 64 MiB per storage array | Author declares up to 1 GiB | O8 |
| `device.texels` | 268,435,456 input texel visits per placement step | Fixed across tiles and submissions, including repeated taps |  |
| `device.instances` | 1,048,576 instances per draw step | Fixed |  |
| `device.triangles` | 4,194,304 triangles per draw step | Fixed |  |
| `device.readback` | 64 KiB for a small GPU result fed back into planning | Fixed. Budget bulk physical crossings separately under D38 |  |

For these aggregate checks one placement step is one evaluation of its requested outputs
at one sample, including probes, passes, repeats, nested work and tile overlap. Charge shared
work once within that evaluation. A retained allocation still counts toward peak usage.
Reusing the same backing after its last reader retires avoids a new allocation. Freeing and
allocating again consumes the step allowance again. Smaller textures can meet edge or peak
limits. They cannot reset a cumulative limit. Apply lower adapter limits independently.

## 6. Time and history

| Name | Value |
|---|---|
| `temporal.samples` | 32 frames per request |
| `temporal.window` | ±10 s around the request time for those samples |
| `temporal.anchors` | 4 frames per step anywhere in the clip, beside the samples |
| `temporal.atlas` | 32 times of one layer in one `LayerAtlas` |
| `feedback.history` | 8 previous outputs |
| `probe.rounds` | 2 probe rounds per plan |
| `replay.interactive` | Up to 32 recent steps subject to admission |
| `replay.offline` | Up to 4,096 recent steps subject to admission. Older checkpoints may use `store.index`. Neither count limits seek distance |

## 7. Jobs

| Name | Value | O |
|---|---|---|
| `job.unit` | the Job row of section 3, per unit |  |
| `job.cursor` | 1 MiB checkpoint cursor |  |
| `job.elapsed` | 10 minutes of wall time per admitted unit, including all waits, from segment start or successful checkpoint through the next checkpoint or final return. Apply `call.elapsed` separately. Paused time between segments is outside a unit | O6 |
| `job.calls` | none in total; `call.host_calls` per unit | O6 |
| `job.concurrent` | 2 running Jobs per installation; more wait in the queue |  |
| `job.parked` | a parked user action expires after 5 minutes |  |

## 8. Document reads and edits

| Name | Value |
|---|---|
| `query.page.handles` | 512 handle-bearing rows per page, including nodes and key targets |
| `query.page.rows` | 4,096 rows or 1 MiB per page of a projection read (plain values, no handles) |
| `query.collect_all` | 4,096 rows; past that, page |
| `handles.live` | 65,536 live handles per session; a page lease releases its handles when the next page is fetched |
| `draft.steps` | 1,000 steps; a list edit is one step |
| `draft.bytes` | 8 MiB of inline values in a Command, View or Tool draft; 64 MiB in one Job unit. Raster and blob content is by reference and not counted |
| `fix.edits` | 32 steps per alternative; a list edit is one step |
| `fix.findings` | 128 findings per page |
| `prompt.keywords` | 8 keyword options on a question |
| `query.batch` | 64 independent reads per crossing, subject to `wire.batch` and remaining `call.host_calls` |
| `watch.pending` / `watch.hops` | 256 undelivered changes per watch, then one "resync" notice; 4 hops of derived change |
| `fix.alternatives` | 8 alternatives per finding |
| `clipboard.text` | 1 MiB of plain text per gesture |
| `vector.segments` | 1,000,000 segments of output; an author declares up to 16,000,000. Count each instanced source once |
| `vector.instances` | One `span.bytes` output span of 56-byte records per evaluation, at most 1,198,372 records at 64 MiB. No whole-frame override. Slots may lower this and must publish their maximum expanded segment visits per result |

## 9. Plugin data

| Name | Default | Ceiling and who | O |
|---|---|---|---|
| `placement.value` | 16 MiB typed value per placement (D32) | Fixed |  |
| `placement.records` | 16,384 placement records per document, or per item in a catalogue | Fixed |  |
| `blob.page` | 1 MiB | Fixed |  |
| `blob.bytes` | 4 GiB per stored blob, subject to [write admission](persistence.md#named-placement-blobs) | Fixed |  |
| `data.document` | 1 GiB of blobs per package per document | User raises when prompted | O8 |
| `settings.value` / `settings.entry` / `settings.install` | 1 MiB / 8 MiB and 1,024 keys / 32 MiB | Fixed |  |
| `bag.value` / `bag.package` | 64 KiB / 8 MiB | Fixed |  |
| `store.cache` | 1 GiB per package, never more than 5 % of free disk; the host may evict it at any time | User may lower it | O8 |
| `store.index` | 256 MiB per package per library or project | User raises when prompted; the manifest states the expected size | O8 |

## 10. Files

| Name | Value | O |
|---|---|---|
| `file.read` | by range through the handle, 4 MiB per read; no size cap on the file | O9 |
| `file.snapshot` | 512 MiB for an explicit stable copy |  |
| `folder.page` | 1,000 entries per listing page; no total cap |  |
| `folder.depth` | 32 levels |  |
| `output.file` | no cap; streamed by the host | O9 |
| `output.review` | the review states the file count and estimated bytes; it lists the first 100 names and a pattern for the rest | O9 |
| `disk.reserve` | the host refuses a write that would leave less than 5 GiB or 5 % free, whichever is smaller |  |
| `transfer.value` | 64 MiB, consumed once; larger hand-offs are files moved by the host |  |
| `package.member` | 256 MiB per file in a package |  |
| `model.pack` | 4 GiB each for the complete archive and the sum of expanded files including `model.json`. Every ZIP size and offset must fit its non-sentinel field ([engine §3.1](engine.md#31-archive-layout)) | O11 |

## 11. Inference

| Name | Value | O |
|---|---|---|
| `nn.profile` | `craft-nn-1`, defined in compute.md |  |
| `nn.graph` | Serialized graph strictly below 2 GiB ([protobuf encoding](https://protobuf.dev/programming-guides/proto-limits/)). External bytes count separately within the same pack |  |
| `nn.nodes` | 16,384 compute nodes per graph after portable conversion, before scheduling ([compute §9](compute.md#inference-service), D123) |  |
| `nn.tensor` | 1 GiB per tensor, admitted against `memory.pool` or the device budget, never under `device.array`; require proven slicing or refuse oversized attention | O8 |
| `nn.weights` | Decoded constant bytes per graph before and after folding, each ≤ `package.member` embedded or `model.pack` separate. Count aliases once per backing allocation | O11 |
| `nn.time` | the calling shape's `call.elapsed`; no deadline reset per node or tile. Explicitly launch a separately bound Job for longer work |  |

## 12. Audio

Decided by D85, D86, D109, D110 and D120–121. [engine.md](engine.md) holds the one definition of live-audio timing.

| Name | Value | O |
|---|---|---|
| `audio.deadline` | advisory wall-clock threshold equal to the device period of the placement’s path. A host that splits a block does not shorten it |  |
| `audio.stop` | stop at or above the longer of 2 device periods and 20 ms of the call's own thread time, even at return. Count a trap |  |
| `audio.traps` | 1 trap bypasses the placement; 3 in a session turn the plugin off |  |
| `audio.meter` | peak and p99 of summed elapsed calls per placement per device cycle divided by that cycle’s period. Mark overload above 1. Lateness alone never bypasses | O18 |
| `audio.events` | 4,096 events in each direction per graph block per placement, shared across spans |  |
| `audio.quantum` | 16 samples between control knots anchored to the ramp start, with exact endpoint and per-sample interpolation |  |
| `audio.agreement` | engines agree within −120 dBFS on test content that includes a decaying feedback tail; the same engine gives bit-identical finite samples |  |
| `audio.resident` | a live instance's committed memory and its armed preload pages are touched before arm and kept resident |  |
| `stream.pool` | sample pages live in a host pool beside `memory.pool`: one quarter of RAM by default; the user raises it when prompted, and the two pools together never pass three quarters of RAM. On the web it counts inside `memory.pool.web` | O8 |
| `stream.slots` | 1,024 declared regions summed over all sets and 1,024 simultaneous cursors per placement |  |
| `stream.preload` | 8,192 frames of each region held in memory by default; an author declares up to 65,536 |  |
| `stream.page` | 4,096 frames per stream page |  |
| `stream.fill` | 1 MiB of scheduled source intervals and whole random pages per graph block per placement, shared across spans |  |
| `stream.requests` | 64 starts, seeks, stops and new page requests combined per graph block per placement |  |

On web use the smaller of the tested runtime ceiling, the entry cap and available pool reservation.
A desktop `memory.declared` value alone cannot qualify an instance.

## 13. Later phases

The network, local-service and device brokers are refused in the core. Their limits are set when the owner opens the
phase (D67, O12): per grant, declared by the package and shown at consent, with streamed bodies. The earlier figures
(256 KiB out, 2 MiB in, 15 s, 10 requests a minute) are withdrawn.

## 14. Saved records

What one placement record and one document may hold. [persistence.md](persistence.md) says what each field is.

| Name | Value |
|---|---|
| `id.name` | 1 to 64 bytes for an entry, parameter or blob name |
| `package.id` | 3 to 128 bytes |
| `package.version` | 128 bytes |
| `placement.native_key` | 128 bytes per key in the app's native format |
| `placement.frame` | 64 MiB decoded per placement record, blobs not counted |
| `placement.state` | 1 MiB of opaque state |
| `placement.author.records` | 4,096 keys per widget including retained deletions. The entire encoded map, metadata and fallback must also fit `placement.frame` |
| `placement.author.bytes` | 64 KiB decoded per author value. An event must fit its draft and a render must admit all live inputs together |
| `placement.params` | 512 parameter ids, active and retired |
| `placement.track.keys` | 262,144 keys per parameter track |
| `placement.keys` | 1,048,576 keys per placement |
| `placement.refs` | 512 typed references |
| `placement.extensions` / `placement.extension.bytes` | 64 entries / 256 KiB each |
| `placement.display.name` | 256 bytes of UTF-8 |
| `placement.display.icon` | 64 × 64 pixels, RGBA8 |
| `placement.param.text` / `placement.fallback.text` | 64 KiB of UTF-8 each |
| `bag.keys` | 128 keys per namespace and owner |
| `bag.artifact.bytes` / `bag.artifact.keys` | 32 MiB / 65,536 entries per document |
| `store.index.user` | 256 MiB per package per app profile; raised like `store.index` |
| `preset.amount` | a factor from 0 to 2 |
| `migration.memory` / `migration.fuel` / `migration.elapsed` | 64 MiB / 10 million units / 1 s per [private conversion](engine.md#pure-migration), at most one call per changed channel per placement |

## 15. Packages, tools and text

| Name | Value |
|---|---|
| `describe.elapsed` / `describe.memory` | 1 s / 64 MiB for the build-time descriptor call |
| `text.description` | 400 Unicode scalar values |
| `package.icon` | 256 KiB |
| `package.categories` | 4 |
| `log.rate` | 200 lines a second per entry; the rest are counted and dropped |
| `panic.message` | 1 KiB |
| `dev.native_wait` | 60 s for a developer to attach to a native helper |
| `shader.workgroup` | 256 invocations per compute workgroup |
| `cancel.latency` | 100 ms cooperative return target after cancellation. Close publication immediately. Account teardown separately. |
| `adapter.lines` | 2,500 handwritten non-test lines in an app adapter, counted as the spine section 10 defines |
| `consent.reason` | 240 Unicode scalar values for the reason an entry gives for a permission |
| `command.depth` | 4 nested command calls |
| `activity.age` / `activity.records` | the activity log keeps 30 days and 1,000 records per entry |

## 16. Plans, probes and shaders

| Name | Value |
|---|---|
| `plan.graph` | 64 inputs, 512 nodes, 2,048 edges and 8 streams per plan reply |
| `plan.needs` | 256 transitive needs, depth 8 across peer and time dependencies |
| `plan.repeat` | 1 to 64 iterations per node |
| `plan.steps` | 1,024 expanded logical steps before tiling |
| `probe.batch` | 8 queries and 64 KiB of answers per round, 8 host nodes per probe graph |
| `probe.histogram` | 1,024 bins |
| `probe.thumbnail` | 64 × 64 px |
| `outputs.count` | 16 named outputs per plan |
| `nest.depth` | 4 levels of nested entries |
| `mesh.uv` | 8 UV sets per mesh |
| `mesh.vertices` | 16,000,000 vertices per mesh |
| `snap.items` | 4,096 snap candidates per query |
| `decorations.item` | 4 decorations per item |
| `timer.min` | 1 s shortest period of a `hook.timer` |
| `player.reply` | AniCraft Test Movie uses at most 256 actions per list. Share one Hook notify work, elapsed and reply byte allowance across all continuations of one start, step or input. Zero host calls. |
| `player.preview` | FigCraft inline preview admits up to 256 actions per trigger including both conditional arms, one conditional level, 1,000 history entries and 8 MiB total for mutable state including staged changes and history. Charge the immutable snapshot separately to the app pool. Stop before overflow. |
| `player.step` | Retain AniCraft's native ceilings per operation including 256 input events, 1,000 frame entries, 10,000 actions and 256 sound starts. Refuse before truncation. See [host sources](apps/anicraft.md#test-movie). |
| `compute.agreement` | CPU and GPU results agree within a maximum normalised error of 0.001 and an RMS of 0.0001 |
| `shader.module` | 256 KiB per member, 64 functions, call depth 32, 32,768 IR expressions, 64 KiB private storage per invocation |
| `shader.bindings` | 8 sampled textures including tables, 8 samplers, 4 write targets, 16 KiB of uniforms, 4 author storage buffers |
| `shader.passes` | 16 custom shader nodes per plan |
| `shader.loops` | 4,096 loop body entries per invocation; 65,536 in the extended profile an app may offer |
| `shader.work` | 65,536 weighted operations per invocation; 1,048,576 in the extended profile |
| `shader.dispatch` | `shader.workgroup` invocations per group, 65,535 groups per axis, 16,384 submissions per step |
| `shader.draw` | 8 vertex attributes and 64 million covered sample visits per submission |
| `shader.edge` | 8,192 px per physical texture edge; 16,384 px on a device that passed qualification |
| `shader.inflight` | 2 outstanding plugin submissions per device |
| `shader.asset` | 64 parameter fields and 512 px of symmetric reach for an `asset.shader` |

Two families are defined in [compute.md](compute.md) and nowhere else, because they are part of the kernel library's
contract and not resource limits: `kernel.*` (the parameter domain of each host kernel, section 4) and `bench.*` (the
performance targets, section 14). Other chapters cite them by name the same way.

## 17. Views, canvas and parameters

Fixed by the host. [ui.md](ui.md) says what each bounds.

| Name | Value |
|---|---|
| `ui.queue` | 256 records or 256 KiB of queued input per mount |
| `ui.queue.terminal` | 16 of those records reserved for terminal events |
| `ui.gestures` | 16 active gestures per mount |
| `ui.timer` | 100 ms shortest period of a view timer |
| `ui.live.rate` | 30 Hz for `.live()` updates and live `interact@1` marks |
| `ui.tap.rate` | 30 Hz highest frame-tap rate |
| `ui.memo` | 16 KiB of presentation state per mount |
| `ui.frame.share` | 4 ms of UI-thread service per frame for all mounts across windows and layout reruns, shared fairly by package |
| `ui.pump` | 2 ms default slice per app frame for queued operations, further bounded by the app. Charge mount work against both this slice and `ui.frame.share` |
| `ui.first_reply` | 250 ms before showing a loading indicator. Added panels use a skeleton. Keep the built-in body live while a replacement loads |
| `ui.activation` | 2 s from a user activation to opening a dialog or page |
| `ui.reply` | 50,000 live nodes, depth 64, 20,000 patch operations per reply |
| `ui.strings` | 64 KiB per string, 4 MiB per mount |
| `ui.list.inline` | 1,024 rows in an inline `List` |
| `ui.list.page` | 128 rows per view page; 4 pages per reply |
| `ui.row.nodes` | 16 nodes and 4 KiB per row template |
| `ui.menu` | depth 4; 256 items per menu |
| `ui.drag.own` | 64 KiB per package-private drag payload |
| `ui.icon` | 16 KiB per package SVG icon |
| `ui.form.fields` | 256 fields in a generated form |
| `ui.toasts` | 3 notifications a minute per entry |
| `ui.popover.size`, `ui.hud.size`, `ui.status.width`, `ui.card.size` | 480 × 640 lp; 320 × 160 lp; 320 lp; 360 × 200 lp |
| `ui.badges.shown`, `ui.quick.shown` | 2 badges per item; 3 quick actions |
| `ui.preview.full`, `ui.preview.thumbs`, `ui.preview.thumb` | 4 full-scale previews and 64 thumbnails per mount; 256 lp longest thumbnail side |
| `canvas.verbs` | 20,000 verbs per path |
| `canvas.dashes`, `canvas.stops` | 16 dash entries; 16 gradient stops |
| `canvas.mesh` | 65,536 vertices per mesh |
| `canvas.uses` | 10,000 symbol instances per mount |
| `canvas.mount` | 50,000 items, 400,000 path verbs, 20,000 hit regions, 5,000 semantic nodes, 32 layers, 8 group and 4 clip levels per mount |
| `canvas.images` | 64 MiB of images per mount; 8 MiB uploaded per turn |
| `canvas.shader` | 64 uniform slots and 4 textures per shader canvas |
| `tool.ticks` | 60 Hz highest rest-tick rate |
| `param.list` | 256 stops, knots, steps or list items |
| `param.string` | 64 KiB per `String` parameter |
| `param.custom` | 256 KiB per `Custom<T>` value |

## 18. Engine, packages and modules

[engine.md](engine.md) says what each bounds. "Framing" rows are part of the wire format.

| Name | Value | What it bounds | Who may change it |
|---|---|---|---|
| `wire.host_spans` | 8 spans | One host call | Nobody: framing |
| `wire.batch` | 64 items | One batch host call | Nobody: framing |
| `wire.log` | 4 KiB | The log tail of one reply | Nobody: framing |
| `wire.error` | 1,024 bytes a message, 8 fields | One error or panic record | Nobody: framing |
| `wire.string` | 4,096 bytes | A string field with no declared maximum | Nobody: framing |
| `package.archive` | 512 MiB | A package archive, and its unpacked total | Nobody |
| `package.members` | 4,096 members | One archive | Nobody |
| `package.manifest` | 1 MiB | `plugin.json` or `model.json` | Nobody |
| `package.module` | 64 MiB | The Wasm module | Nobody |
| `package.shaders` | 256 shader members, each subject to `shader.module` | Shaders in one package | Nobody |
| `package.path` | 240 bytes, 8 levels, 64 bytes a segment | A member path | Nobody |
| `module.initial` | 64 MiB | Initial linear memory | Nobody |
| `module.tables` | 4 tables of 65,536 elements | Function tables | Nobody |
| `module.functions` | 100,000 | Functions in a module | Nobody |
| `module.data` | 1,024 | Data segments in a module | Nobody |
| `module.custom` | 4 MiB | Custom sections other than the three known ones | Nobody |
| `module.stack` | 256 KiB | Native stack for guest code (P§1.3) | Nobody |
| `session.record` | 64 KiB per record and 1 MiB of retained records per active package installation | Encoded transient records and aggregate retained bytes. Also charge the app pool. | Nobody |
| `session.mailbox` | 256 messages or 4 MiB | Queued messages of one session actor | Nobody |
| `session.stalled` | 5 s | Age of the oldest queued message before "not responding" | App may lower |
| `call.queue_wait` | 2 s | A host call's wait for the app pump before `Busy` | App may lower |
| `compute.age` | 500 ms | Ready wait per priority promotion, repeated until Interactive. Preserve accrued wait across admission retries | App may lower |
| `call.cancel_grace` | 500 ms | Outer escalation bound for a call still outstanding after immediate cancellation. Reap native helpers or report a stalled domain. | Nobody |
| `call.traps` | 3 within 60 s, or 8 in one session | Traps, panics, bad outputs and protocol faults before an entry is suspended | App may lower |
| `epoch.tick` | 1 ms target | Cadence of the desktop interruption clock during active guest calls. Scheduling and unwind delay are measured separately. | Nobody |
| `job.lanes` | 4 per app | Job lane threads | App may lower |
| `log.journal` | 512 lines, 64 KiB, 4 KiB a line | The journal of one entry | Nobody |

## 19. What changed from revision 1

| Was | Now | Decision |
|---|---|---|
| 4,096 host calls and 10 minutes per Job | per-unit budgets, checkpoints, no total | D58 |
| 128 or 512 rows a page | `query.page.rows` for projections, `query.page.handles` for handles | D57 |
| 16 MiB placement data, rewritten whole | the same value plus paged blobs | D59 |
| Instance 128 MiB; pool min(1 GiB, RAM ÷ 8) | shape-specific `memory.declared`, bounded `memory.pool` and `memory.pool.web` | D62 |
| Picked file 512 MiB, copied and hashed | range reads or an explicit `file.snapshot` | D63 |
| 100 files, 2 GiB a file, 10 GiB a batch | streamed, reviewed by count and bytes | D63 |
| Folder listing 1,000 entries, depth 8 | paged, depth 32 | D63 |
| Cache 64 MiB an entry; no durable store | cache 1 GiB evictable; index store 256 MiB and up | D65 |
| Eleven operators, 128 MiB weights | profile `craft-nn-1`, model packs to 4 GiB | D66 |
| Temporal 64 in one chapter, 32 in two | 32, plus anchors and a layer atlas | D82 |
| Audio: 25 % rule, three suspend thresholds | `audio.deadline`, deliver only into an open slot, `audio.meter` and `audio.stop` | D85, D109 |
| Helper: one CPU, 512 MiB | declared threads and memory, admitted | D86 |
| Hook checks 2 s in one chapter, 250 ms in two | 250 ms each, 2 s for one event | D99 |
