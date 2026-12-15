# D08 · PhotoCraft host design (revision 2)

> **Integrator note (Fable, 15 December 2026).** Task D08r2 (Opus 5.5 High, Mac), written 07:28 UTC. Revision 2 of
> [D08](D08-photocraft.md) after [R08](R08-d08-review.md): 38 findings accepted, none rebutted; 47 writer routes
> classified; one route untraced. Revision 1 stays in place so that review citations keep resolving. Checked on
> receipt: no private paths, line lengths, links. Independent recheck R08b (Opus High) is running: the same-id
> reinstall after a resize, with the cache resident and purged. Evidence is source reading only. **Delivered, not
> accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D08r2 · PhotoCraft pin `plugins-photocraft` `f488dbacd4bb` (HEAD verified, clean tree) ·
design inputs at plugins-home `946c1c9` (D04 r2, D19, D20, D21, D13c, D15, LIMITS, QUALITY) plus the R08 trace, the
R19 review, the D05a audit and the D23 trace. Draft revision, not reviewed; source reading and arithmetic only.
Nothing was built, run or measured. Labels: **[O]** observed at the pin, **[I]** inference, **[P]** proposal,
**[A]** arithmetic, **[E]** estimate, **[U]** unverified here (cited from another document, not re-read).

## 0. Answer

[P] r1 put provenance on `SmartObject.cache` and called every writer "frozen". Both halves were too narrow. r2:

1. **A receipt bound to the final pixels.** Each smart object whose stack holds an `ext.filter` carries a rendition
   receipt inside the topmost `ext.filter` record. It binds the source digest, placement key, every stage key, the
   filter-mask digest and the **digest of the final mixed cache**. Older readers keep it byte for byte; any path that
   changes the cache without a fresh evaluation (old-reader re-render, exact turn, scaled restore, mask edit, bundle
   surgery) breaks the digest and the appearance becomes *unverified*.
2. **One preflight on the document actually encoded, at every route.** Of the 47 routes in §6 some refresh the stack
   first (Data Sets, Image Processor Fit, resizing web exports), some read the cache, some bake it (rasterize, merge,
   flatten, clipboard, ORA). Each calls one engine preflight on the document it encodes or bakes: **a fresh Ready
   evaluation or a qualified saved result, or the route stops**, naming path and layer. Bake routes also accept an
   explicit user Bake with a recorded bake identity.
3. **Identity that survives renumbering and duplicate.** The stable placement identity lives in the record
   (`$ext.placement`), is allocated from a per-document counter, never from the process-wide layer counter, and is
   re-allocated at one choke point when `Layer::duplicate` copies it. Peer references live in a host-owned slot that
   the loader's existing id-map pass rewrites.
4. **The r2 life cycle.** Inputs are resolved only after the guest declares its reads. Eligibility is rechecked at
   stage lookup, stage insertion, device submission and publication. State is held per occurrence, evaluation
   generation and route, never per command id.

## 1. Present path at the pin, corrected

### 1.1 The old runtime

- [O] wasmi 2, no host imports. The import refusal is at
  `plugins-photocraft/crates/plugins/src/runtime.rs:208-214` and the fuel slice at `:17`. Defaults are 32 MiB module,
  512 MiB per instance, 2 GiB per run, 4 MiB bands, fuel 50 M + 4,000 per sample and a 60 s wall clock
  (`plugins-photocraft/crates/plugins/src/runtime.rs:46-55`). wasmi is an unconditional dependency
  (`plugins-photocraft/crates/plugins/Cargo.toml:21`).
- [O] **Loading runs guest code.** `Plugin::load` instantiates (a start function can run,
  `plugins-photocraft/crates/plugins/src/runtime.rs:268`) and calls `pc_abi_version` and `pc_manifest` (`:218-224`).
  `plugin.install` loads before it registers (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:181-200`).
- [O] Bands are one 256 px tile row tall (`plugins-photocraft/crates/geom/src/lib.rs:37`) and `across` tiles wide,
  clamped to 1-1024 (`plugins-photocraft/crates/plugins/src/apply.rs:107-112`). Each band gets a fresh instance
  (`plugins-photocraft/crates/plugins/src/apply.rs:167-186`). Native runs at most `2 GiB / 512 MiB = 4` instances at
  once; web runs bands one at a time (`plugins-photocraft/crates/plugins/src/apply.rs:145-156`). One deadline covers the
  run (`:134`), at most 65,536 bands (`:74`), overlap at most 256
  (`plugins-photocraft/crates/plugins/src/manifest.rs:13`).
- [O] Host post-processing: a non-finite sample is silently replaced by the original, integer depths and alpha are
  clamped, selection coverage blends `o(1-k)+vk` (`plugins-photocraft/crates/plugins/src/apply.rs:207-215`); output is
  limited to selection bounds (`:79-91`).
- [O] The process-wide registry replaces by id, no digest (`plugins-photocraft/crates/plugins/src/registry.rs:14-27`).
- [O] `plugin.run` runs synchronously inside `Session::edit`
  (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:118-159`). Targets: a routed channel or mask
  (`:128`), a raster layer with Lock Transparency (`:132-142`), or a smart object, where it appends
  `SmartFilter { command: "plugin.run", params: {"id","params"} }` with no digest or version (`:145-154`). A video
  layer **is** accepted: it is a raster layer with `video: Some(..)`
  (`plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:167-168`), so the guest edits the displayed frame.
- [O] Re-render: `apply_filter_to_surface_in` dispatches `plugin.run` without the `JobCtx`
  (`plugins-photocraft/crates/engine-core/src/filters.rs:204-236`); `apply_to_surface` returns `None` on absence **or**
  failure (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:164-170`).
- [O] Bitmap refuses `plugin.run` in `precondition` (`plugins-photocraft/crates/engine-core/src/session/execute.rs:214`,
  rule `:499-509`); `admit` then runs fixed refusals and every hook (`:98-121`).
- [O] The render "authorization" is an optional thread-local function pointer: no gate means success, and an inner
  scope with no gate inherits the ambient one (`plugins-photocraft/crates/engine-core/src/jobs.rs:44-57,74-79`).
  Automation installs it (`plugins-photocraft/crates/ui-egui/src/app/commands.rs:46`,
  `plugins-photocraft/crates/ui-egui/src/panels/actions/runner.rs:255-265`). **New at r2:** web export preparation
  (`plugins-photocraft/crates/engine-core/src/cmd/web_cmds/optimizer.rs:11`), print preparation
  (`plugins-photocraft/crates/engine-core/src/cmd/print_cmds.rs:896`) and the filter dialog preview
  (`plugins-photocraft/crates/ui-egui/src/dialogs/filter_dialog.rs:2085`) start a `Session::new()` with no gate of
  their own; they see one only if it is ambient on the thread. Batch copies the caller's gate
  (`plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:381,434`). None carries a grant generation.

### 1.2 Removal table (corrections only; r1 rows not named here stand)

- `history_name` imports `photocraft_plugins::manifest::{trim_name, printable_name}`
  (`plugins-photocraft/crates/engine-core/src/cmd/selection_cmds.rs:816-824`): move first (P0).
- The legacy reader accepts nested **and** top-level parameters
  (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:43-53`); the legacy read path must keep both.
- `NotFound` reaches callers as `EngineError::Other`
  (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:25-27,100-103`).
- Cargo dependents to remove in P10: `plugins-photocraft/crates/engine-core/Cargo.toml:42` and the plug-in revision
  hashed by menus (`plugins-photocraft/crates/ui-egui/src/menus/items.rs:529`,
  `plugins-photocraft/crates/ui-egui/src/menus/facts.rs:257`), plus `plugin_cmds::specs` in
  `plugins-photocraft/crates/engine-core/src/install.rs:113` and `sync_prefs` at `:180`.
- `plugins-photocraft/docs/plugins.md:29-31` says a missing plug-in leaves "the cached pixels"; code can replace them.

### 1.3 The 24 citation mismatches R08 found, fixed

| # | r1 anchor | Corrected anchor and claim |
|---|---|---|
| 1 | plugins/src/runtime.rs:206 | Engine is built at :206; the import refusal is :208-214 |
| 2 | plugins/src/runtime.rs:46-53 | Defaults :46-55; the wall clock is :54 |
| 3 | ui-egui/src/panels/actions/runner.rs:261 | :255-265 keeps an automation gate for automation-owned actions |
| 4 | engine-core/src/cmd/plugin_cmds.rs:203-211 | Path loaders; the base64 install is :181-189 |
| 5 | engine-core/src/cmd/smart_cmds/stack_cache.rs:30-34 | 768 MiB native; 256 MiB on wasm at :35-36 |
| 6 | engine-core/src/cmd/mode_cmds.rs:240 | Arbitrary rotation; exact turns (:145-156) remap, no refresh |
| 7 | engine-core/src/cmd/color_cmds.rs:1717-1718 | Refreshes only absent caches; :1720-1728 uses the present cache |
| 8 | engine-core/src/cmd/smart_cmds/source.rs:184-197 | Restores any empty slot, false or ignored error alike |
| 9 | compose/src/prefix.rs:41-52 | Fields only; the comparison is at :181-210 |
| 10 | engine-core/src/cmd/smart_cmds/rendering.rs:691-693 | Text only; Embed All shows it (cmd/smart_cmds.rs:186,192) |
| 11 | compose/src/content.rs:286 | Emptiness predicate; the CPU pixel read is :82-85 |
| 12 | engine-core/src/cmd/channel_cmds/calc.rs:22,195 | Declarations; the source read is :45-49 |
| 13 | ui-egui/src/dialogs/filter_dialog.rs:2139-2143 | Plug-in px scaling; the preview scratch session is :2085 |
| 14 | io/src/lib.rs:1314-1325 | Encoder wrapper; isolation is engine-core/src/cmd/file_cmds/export.rs:131-160 |
| 15 | io/src/lib.rs:1395-1500 | Encoder only; Data Sets and Image Processor prepare (may refresh) first |
| 16 | engine-core/src/jobs.rs:2369-2410 | Bound jobs only; committed work on a closed document applies (:2400) |
| 17 | engine-core/src/cmd/plugin_cmds.rs:100-103 | `NotFound` becomes `EngineError::Other` at :25-27 |
| 18 | engine-core/src/cmd/file_cmds/batch_run.rs:410-418 | Open-document runner; scratch sessions at :487-495 |
| 19 | engine-core/src/jobs.rs:2338-2346 | Applied when the receiver polls or waits (:1674, :1720) |
| 20 | engine-core/src/allocation.rs:102 | 32 GiB on 64-bit, 2 GiB on 32-bit |
| 21 | engine-core/src/cmd/image_cmds.rs:282 | 8 GiB on 64-bit, 2 GiB on 32-bit |
| 22 | engine-core/src/cmd/plugin_cmds.rs:155 | Refuses non-pixel layers; video frames are raster and accepted |
| 23 | engine-core/src/cmd/smart_cmds/contents.rs:265-276 | Data Sets; Embed All warnings: cmd/smart_cmds.rs:182-193 |
| 24 | engine-core/src/cmd/smart_cmds/rendering.rs:607-611 | Placement only; filter loop :635-645, mask mix :647-649 |

Paths in the table are under `plugins-photocraft/crates/`. Other r1 errors found here: r1 put the Bitmap refusal inside
`admit` (it is `precondition`, row above); r1 called Rasterize, Copy and ORA frozen (they bake, §6); r1 said
pixel-length parameters scale with placement (they do not, §8).

## 2. Where D04 r2 changed this design

Each row: r2 section here · r1 text · r2 text · why.
- **§3 ticket** · r1: snapshot plus pin, inputs fixed at capture · r2: capture fixes authority, generations,
  occurrence, one consumer and the demand, and resolves no input · D04 r2 capture row; A3-O1.
- **§3 declare** · r1: absent · r2: the guest plan declares every read (stage, edge rule, reach) before any read is
  resolved · D04 r2 declare row.
- **§3 resolve** · r1: stage reuse chosen before the plan · r2: stage reuse and peer reads resolved after declare;
  PhotoCraft admits no probe rounds for delivery · D04 resolve row; D20 (PhotoCraft static only).
- **§3 rechecks** · r1: grant check at render entry and on a hit · r2: lookup, insertion, device submission and
  publication, each against the grant generation · D04 rule 2; L-004.
- **§3 state** · r1: missing plug-in counted per command id · r2: state per occurrence × evaluation generation ×
  route, held per session · D04 placement states.
- **§3 sharing** · r1: process-wide stages "correct if pure" · r2: one execution may serve several tickets, each
  settles separately; the key gains the grant generation · D04 rules 2 and 4.
- **§5 receipt** · r1: sibling `rendition` field holding a stage-chain hash · r2: receipt inside params, bound to
  the mask digest and the final cache digest · R08 SF1, SF3; D20.
- **§5 reuse** · r1: qualified when the chain recomputes · r2: a saved result is reused only when every observation
  was recorded and the plan is static · D20; L-031.
- **§6 writers** · r1: "every writer reads one cache, frozen" · r2: 47 routes, each driver, cache read, bake or
  source scope, under one preflight · D04 positive list; R08 W1, W2, A, B.
- **§6 queued** · r1: not stated · r2: Batch, Image Processor and Data Sets copies are queued snapshots that
  revalidate themselves · D04 rule 3.
- **§6 commit** · r1: an export writes when encoding succeeds · r2: the final commit hands over the whole output set
  (ORA members, sequences, slices) · D04 rule 5; D21.
- **§6 D04 row** · r1: "driver or the export stops" for every writer · r2: "a fresh Ready result or a qualified saved
  result, or the route stops", plus bake routes · L-033; objection O1.
- **§9 jobs** · r1: `Held` entry removed before adoption · r2: tray with its own review generation,
  compare-and-swap adoption and retry after a failed commit · D04 rule 6; D13c §4.4.
- **§10 tiles** · r1: 512 MiB guest cap · r2: 128 MiB Processor default and 64 MiB span; a whole plane only as a
  declared exception · D04 §3.
- **§13 runtime** · r1: Wasmtime first · r2: runner (b) recommended; no option covers the web build · D04 §4; L-024.

## 3. The life cycle inside PhotoCraft [P]

**Routes.** A route is the consumer on the ticket. PhotoCraft routes: `viewer` (canvas composition), `preview`
(filter dialog and smart-filter edit scratch renders), `derive` (an edit that reads the composite), `bake`, one route
per writer in §6, and `scratch:<origin>` for Batch, Image Processor, droplets, web and print preparation.

Each state: PhotoCraft actor and site · what is fixed · fails with. Paths are under
`plugins-photocraft/crates/engine-core/src/` (`cmd/smart_cmds/` for `rendering.rs`).
- **Capture** · UI thread inside `Session::edit` (snapshot at `session/execute.rs:349`) or at job start · pin, grant
  generation, request generation, occurrence path, route, demand · off, denied, not hosted.
- **Declare** · kit runs `plan`, or reads a plan cached by pin, params digest, layout and document incarnation ·
  reads: `below` stage with reach, optional `coverage`, optional static peer refs · bad plan, undeclared read.
- **Resolve** · the smart-stack driver (`rendering.rs:587-649`) · `below` from a stage hit or a fresh native run of the
  filters beneath; peers at their stage · missing input; a probe request is refused.
- **Admit** · kit with PhotoCraft limits · peak bytes against the stage budget, layer cap and resample budget · over
  budget, with the number.
- **Run** · kit worker, `JobCtx` cancellation wired to the kit · a private result · trap, timeout, cancel.
- **Check** · kit · layout, extent, finiteness, every requested tile · invalid output (no silent replacement).
- **Publish** · `refresh_layer_in` (`rendering.rs:703-711`), `refresh_in` (`:719-728`), `apply_job`
  (`jobs.rs:2369`) · recheck, then one cache write with a new receipt, or one undo step · stale, revoked, cancelled.

**The four rechecks.** (1) Lookup: before `stack_cache::get`
(`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:607,626`) the requesting route's eligibility
(grant generation, package present or a policy allowing saved content) is checked, not just the automation gate at
`:590`. (2) Insertion: `stack_cache::put` (`:612,644`) stores only a Ready step whose every predecessor is Ready; a
step after a failure is never stored. (3) Device submission: the kit's submission point for host kernels; PhotoCraft's
smart stack itself is CPU. (4) Publication: before the cache write at `:707` and the content swap at `:726`.

**Stage key.** `filter_key` (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:51-70`)
already hashes `params`, so the pin in `$ext` enters the key. r2 adds an `ext.filter` domain: package digest, entry,
layout, profile digest, quality, opaque-state digest and grant generation, so a re-grant or another profile misses.

**State per occurrence.** `Session.ext_states: Map<OccKey, Map<RouteId, (Generation, State)>>`, memory only.
`OccKey = (DocId incarnation, nesting path, placement id)`; the path lists `(contents_id, placement id)` outer-in.
`Generation` is the snapshot pointer plus the grant generation. States are D04's seven: ready, pending, failed
(reason), missing, off, denied, stale. A route reads its own entry; a viewer `ready` never clears an export `failed`.
The saved diagnostic is D19's `LastIssue` in `$ext.last_issue` (bounded, host codes only).

**Queued snapshots.** Batch with source `open`, Image Processor and Data Sets work on document copies
(`plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:433-447`). Each copy is an immutable queued
snapshot: an edit to the live document does not cancel it; it revalidates its own closure and current authority when
it runs, per input.

## 4. Identity [P]

**Observed hazards.** [O] Layer, document and contents ids share one process-wide counter
(`plugins-photocraft/crates/doc/src/lib.rs:57-61,84-86`). On load, if the stored maximum is more than 10,000,000
above the counter, every layer and contents id is replaced
(`plugins-photocraft/crates/format/src/convert.rs:670-690,820-829`); references follow only through explicit
id-map passes: layer comps (`:477`), slices (`:748`), variables (`:760`), colour samplers (`:805`).
`Layer::duplicate` refreshes the layer id only and clones the smart filters
(`plugins-photocraft/crates/doc/src/lib.rs:893-906`). Nine production callers: `edit_cmds.rs:773,936`,
`layer_copy_cmds.rs:452,649`, `frame_cmds.rs:555`, `vector_clipboard.rs:220`, `ops.rs:227`,
`edit_menu_cmds/content_aware.rs:620`, `smart_cmds/placing.rs:428` (all under
`plugins-photocraft/crates/engine-core/src/cmd/`).

**Where the stable identity lives.** In the record: `SmartFilter.params["$ext"].placement`, a non-zero u64 written as
a decimal string, scoped to the document that holds the smart object. Embedded child documents have their own scope
(D19 H3). It is never a `LayerId` and never comes from `NEXT_ID`.

- **Allocation.** A per-document counter `DocM.ext_high_water` (new optional field, `serde(default)`). On load the
  counter is `max(saved value, every placement id found in this document's records)`, so an older reader that drops
  the field cannot cause reuse. The process-wide counter is not touched.
- **Duplicate.** `Layer::reassign_ids` (`plugins-photocraft/crates/doc/src/lib.rs:898-906`) sets every `ext.filter`
  placement in the subtree to `0` (unallocated). It needs no document access. Exactly two places allocate: the commit
  of `Session::edit` after the closure returns (`plugins-photocraft/crates/engine-core/src/session/execute.rs:359`)
  and `convert::document` on load. Save refuses a zero. All nine callers pass through `reassign_ids`, so no caller
  list must be kept complete. The original keeps its id; the copy gets a fresh one.
- **Duplicates on load** (an older build ran Duplicate Layer): walk owners in native order (bottom to top,
  pre-order). The first keeps the id; later ones get fresh ids, keep their payload bytes and carry
  `LastIssue = identity_repaired`. Editable open is kept. This is an objection to D19 §4 "duplicate owner blocks
  editable load" (O3 below): in PhotoCraft the common keystroke would strand documents (R19 D5).
- **Renumbering.** Placement ids are untouched by layer renumbering. Peer references never sit in the opaque payload:
  `$ext.refs: {ref id: {layer: raw u64}}` is a host slot. `convert::document` rewrites it through `id_map` exactly as
  the slice and variable passes do. A target missing from the map becomes `Unbound` (refuse, ask to rebind), never a
  coincident integer.
- **Older-reader renumbering.** The pinned reader renumbers without knowing `$ext.refs`. Each save draws a fresh
  random 128-bit `DocM.ext_epoch` and copies it into every record's `$ext.refs_epoch`. A reader that finds an
  absent or different epoch treats every ref as `Unbound` until the user confirms or rebinds. This is conservative:
  an old resave that did not renumber also unbinds.
- **Cached surfaces.** `SmartObject.cache` moves with its content; stage keys are content hashes with no `LayerId`;
  receipts bind placement ids and digests. Kit plan and result caches key by `(document incarnation, placement id)`,
  and the incarnation changes at every open. GPU residency keys by layer and cell ([U] D23); a duplicate gets a fresh
  layer id.
- **Phase-1 limit.** Inline opaque state only (≤ 1 MiB decoded, D19): blobs referenced from params would escape an
  older build's clean-up ([U] R19 D3), so blob-bearing placements wait for D19's native carrier.

## 5. Smart filters

### 5.1 Record and receipt [P]

```text
SmartFilter.command = "ext.filter"      // blend, opacity, visible stay native fields
SmartFilter.params  = { "$ext": { "frame": <D19 frame, canonical JSON, base64>, "placement": "<u64>",
                                  "refs": {..}, "refs_epoch": "<u128 hex>", "last_issue": {..}?,
                                  "rendition": RenditionV1? },   // only on the topmost ext.filter
                        "<param>": <value>, .. }                // mirror for display and legacy tools
RenditionV1 { source_digest, placed_key, stages: [stage key per visible enabled filter, native ones included],
              mask_digest: Hash?, profile_digest, layout, output_digest: Hash, plan_class: "static",
              observations: D20 trace digest, made_by: "<host build>" }
```

[O] The record survives older readers: `params` is opaque JSON, cloned on save and load
(`plugins-photocraft/crates/format/src/convert.rs:187-188,600-601`;
`plugins-photocraft/crates/format/src/manifest.rs:350-351`), and the manifest has no `deny_unknown_fields`. The pin
enters `filter_key` with no change. Manifest stays at v1, so the pinned EffectCraft and FilmCraft footage readers
keep opening PhotoCraft files ([U] R19 D12).

**Output digest.** Computed on the job worker when a stack containing `ext.filter` publishes, over the canonical tile
bytes of the final mixed cache. 4096² RGBA16 is 128 MiB [A]; at an assumed 5 GB/s that is about 27 ms [E]; 16384²
is 2 GiB, about 0.43 s [E].

**Qualified saved result.** All of: receipt present; `source_digest`, `placed_key`, every stage key and `mask_digest`
recomputed from the current record and source equal the receipt; `output_digest` equals the cache; plan class static
and every D20 observation re-checkable by the host; current policy permits this package's saved content (D20 policy
row). Anything else is *unverified*: shown with a badge, never delivered.

### 5.2 Where quiet pass-through comes from [O]

- `apply_smart_filter` maps `None` to `cur.clone()`
  (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:242-258`, line 255), and the stack stores it
  under the filter's key (`:644`). Keys exclude package identity
  (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:51-70`); the cache is process-wide, 64
  entries and 768 MiB native (`:30-36`).
- `unapplied_filters` tests command presence (`rendering.rs:695-701`); `plugin.run` is always registered
  (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:309-318`), so a missing plug-in is never listed.
  `refresh_in` has no such guard (`rendering.rs:719-728`).
- Image Size takes every smart cache out first, refreshes, then restores only empty slots
  (`plugins-photocraft/crates/engine-core/src/cmd/image_cmds.rs:440,471-472`;
  `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:172-197`). A cold missing or failed plug-in
  returns a successful pass-through, which fills the slot, and the canvas refresh discards errors
  (`plugins-photocraft/crates/engine-core/src/canvas_geom.rs:393-408`). Arbitrary rotation does the same
  (`plugins-photocraft/crates/engine-core/src/cmd/mode_cmds.rs:240`); exact turns remap the cache
  (`:145-156`). Transform discards the refresh result
  (`plugins-photocraft/crates/engine-core/src/cmd/transform_cmds.rs:922-924`).
- Cache-only add applies the filter to the cache and appends the record
  (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:88-104`): a cache that no re-render produces.

### 5.3 Old documents

After P10 `plugin.run` is unknown, so `unapplied_filters` lists legacy records and `refresh_layer` keeps the cache.
`refresh_in` must gain the same guard (P1), or Replace Contents and Data Sets still pass through. Legacy records are
never executed; a "Bake saved look" action converts one into a native bake (§6 rule B).

## 6. Every route that turns a document into pixels or bytes

**Behaviour.** R = refreshes the stack on the document it encodes (a driver route); C = reads `SmartObject.cache`
as it is; B = bakes the cache into plain pixels or drops the record; S = source scope. **Requirement.** Q = engine
preflight on the exact document handed to the encoder or bake: every visible `ext.filter` occurrence, nested ones
included, is Ready in this evaluation or a qualified saved result, else the route stops naming path and layer, before
the first byte or member. K = Q, or an explicit user Bake that writes a native bake record (pin, receipt digest,
"unverified" flag) on the produced layer. M = marked stale preview allowed. P = preserve record and receipt; omit or
mark unqualified previews. N = no requirement. Paths are under `plugins-photocraft/crates/`; `cmd/` means
`engine-core/src/cmd/`.

**Viewer and history**
- W01 Canvas CPU composition · C · `compose/src/content.rs:82-85`, `doc/src/lib.rs:882` · M (badge on the layer).
- W02 Canvas GPU residency · C · `gpu/src/cells.rs:642-646` (re-uploads on tile change) · M.
- W03 Layers panel thumbnails · C · `ui-egui/src/panels/layers_tree.rs:1395-1403` (surface generation) · M.
- W04 History thumbnails · C (historical snapshots) · `ui-egui/src/app/thumbs.rs:26-36` · M, labelled historical.

**Native document**
- W05 `.pcraft` save, records and cache · C · `format/src/convert.rs:187-188`, `io/src/lib.rs:1437-1458` · P; never
  needs the guest; never re-renders.
- W06 `.pcraft` 256 thumbnail and 1024 preview · C · `io/src/lib.rs:1439,1442` · P (omit or mark, D21).
- W07 `.pcraft` optional full composite (≤ 2^26 px) · C · `io/src/lib.rs:1388,1561-1586` · P.

**Exporters reached through `io::export`** (Save As, Save a Copy: `cmd/file_cmds/save.rs:322-328`)
- W08 Flat raster formats, streamed PNG · C · `io/src/lib.rs:1512`, `io/src/flat.rs:1962,2326` · Q.
- W09 PSD and PSB · C+B · `io/src/lib.rs:1460`, `io/src/psd_export.rs:1254-1261` (cache or unmix);
  `io/src/smart_map/export.rs:325,364-371` drops the filter with a warning · K (the live filter cannot be carried).
- W10 Layered TIFF · C+B · `io/src/lib.rs:1501-1505` · K, as W09.
- W11 OpenRaster · C+B · `io/src/lib.rs:1420`; layer PNGs `io/src/ora.rs:602`, merged `:685`, thumbnail `:689` · K;
  one decision covers every archive member.
- W12 PDF · C · `io/src/lib.rs:1428`, `io/src/pdf.rs:317` · Q.

**Commands that prepare a copy, then encode**
- W13 Batch and droplets · R+C · scratch `cmd/file_cmds/batch_run.rs:487-495`, encode `:525`; actions may resize ·
  Q per input, on the prepared copy.
- W14 Image Processor · R+C+B · `cmd/file_cmds/processing.rs:117`; Fit runs Image Size `:37-49`; mode to RGB `:149`;
  flattens for flat formats `:362` · Q on the prepared copy; the flatten counts as part of the export.
- W15 Export Data Sets as Files · R+C · `cmd/variables_cmds.rs:827-846`; Pixel Replacement `:219,290,308` →
  `cmd/smart_cmds/contents.rs:265-276`; encode `cmd/variables_cmds.rs:1013` · Q per set.
- W16 Layers to Files · C · `cmd/file_cmds/export.rs:24,131-160` · Q per member.
- W17 Artboards to Files · R+C · `cmd/artboard_cmds.rs:1331`, encode `:1388-1389`, web route `:1439,1464` · Q.
- W18 Artboards to PDF · C [I] · `cmd/artboard_cmds.rs:1617` · Q.
- W19 Quick Export · C (R when a profile conversion meets an absent cache) · `cmd/web_cmds/quick.rs:130,196,223-224` ·
  Q.
- W20 Save for Web · R+C · `cmd/web_cmds/save_web.rs:279-280`; resize runs Image Size in a fresh scratch session
  (`cmd/web_cmds/optimizer.rs:11,49`) · Q; the scratch session inherits the caller's grants (P6).
- W21 Share · C · `cmd/web_cmds/share.rs:8,35` · Q.
- W22 Generate Image Assets · R+C · `cmd/web_cmds/assets.rs:246,307,314` · Q per asset.
- W23 Render Video, GIF · C · `cmd/video_cmds.rs:721-744`, flatten `:733` · Q before the first frame.
- W24 Render Video, sequences and layered frames · C · `cmd/video_cmds.rs:758-782`, encode `:777`, matte `:868` · Q
  before the first file; the sequence is one output set.
- W25 Print and Print One Copy · C · `cmd/print_cmds.rs:861`, scratch `:896`, composite `:922`, CMYK flatten `:931` · Q.
- W26 Contact Sheet II · C [I] · `cmd/automate_cmds.rs:1029` (opens inputs into scratch sessions) · Q per input.
- W27 Export Color Lookup Tables · unverified whether smart layers enter the lattice · `cmd/file_cmds/export.rs:576`;
  needs adjustment layers (`cmd/file_cmds.rs:128`) · Q until traced.

**Clipboard and derived edits**
- W28 Copy Merged · C→B · `cmd/edit_cmds.rs:335-340,430-432` · K at copy time.
- W29 Copy of one smart layer (its cache) · C→B · `cmd/edit_cmds.rs:440-441` · K at copy time.
- W30 OS clipboard image mirror · C→B · `ui-egui/src/app/clipboard.rs:115,171` · K (inherits W28-W29's decision).
- W31 New from Clipboard · B · `cmd/edit_cmds.rs:895-916` · N (the decision was made at copy).
- W32 Stamp Visible and Stamp Down · B · `engine-paint/src/cmd/stamp_cmds.rs:47-53` · K.
- W33 Merge Down · B · `cmd/ops.rs:241` · K. W34 Merge Visible · B · `cmd/edit_cmds.rs:969` · K.
- W35 Merge Layers · B · `cmd/layer_multi_cmds/structure.rs:341` · K. W36 Flatten Image · B ·
  `cmd/table/model/layer_menu.rs:343-347` · K.
- W37 Rasterize Smart Object · B · `cmd/extra_cmds.rs:1066-1094`; refreshes only an absent cache, result ignored
  (`:1079-1080`) · K.
- W38 Convert to Profile, rasterize placed · B · `cmd/color_cmds.rs:1694-1726`, call `:1859-1860` · K.
- W39 Flatten for mode or profile conversion · B · `cmd/color_cmds.rs:1735-1739` · K.
- W40 Composite reads for new edits: eyedropper and samplers `cmd/sample_cmds.rs:203`, Apply Image and Calculations
  `cmd/channel_cmds/calc.rs:45-49`, mixer brush `engine-paint/src/cmd/brush_cmds/mixer_live.rs:104`, analysis
  `cmd/analysis_cmds.rs:791,808,834`, selections from the composite `cmd/selection_cmds.rs:85,144,413`, Vibrance
  backdrop `cmd/image_cmds.rs:1424-1434` · C · Q for the derived edit (D04 "driver on live inputs or refuse").

**Smart objects, nesting and refresh on the live document**
- W41 Convert to Smart Object (child composite becomes the outer cache) · C→nested · `cmd/smart_cmds/placing.rs:298-316`
  · the nesting path enters `OccKey`; the child's placements stay live inside the embedded bytes.
- W42 New Smart Object via Copy · identity · `cmd/smart_cmds/placing.rs:424-432` · §4 duplicate rule.
- W43 Edit Contents and Save into shared instances · R · `cmd/smart_cmds/contents.rs:353-376` · per-instance state.
- W44 Linked-file update · R · `engine-core/src/link_watch.rs:219-234` · state, plus re-evaluation on grant change.
- W45 Live-document refresh triggers · R · Image Size `cmd/image_cmds.rs:471`, rotation `cmd/mode_cmds.rs:240`,
  transform `cmd/transform_cmds.rs:924`, filter-mask edit `engine-core/src/session/execute.rs:363-364`
  (via `cmd/smart_cmds/filters.rs:45-46`), add filter `cmd/smart_cmds/filters.rs:85`, Replace Contents
  `cmd/smart_cmds/rendering.rs:719-728` · never publish a non-Ready result (P1).
- W46 Smart Object Export Contents · S · `cmd/smart_cmds/contents.rs:285` (source bytes) · N.
- W47 Package · S · `cmd/print_cmds.rs:1695` (copies linked files) · N.

Out of scope: Camera Raw Save Images (`cmd/file_cmds/raw_save_images.rs:364`, raw inputs only); EffectCraft and
FilmCraft reading the cache as footage ([U] R19 D12), owned by their adapter chapters.

**Counts [A].** 47 rows. Primary behaviour: R 9 (W13-W15, W17, W20, W22, W43-W45); C 18 (W01-W08, W12, W16, W18,
W19, W21, W23-W26, W40); B 15 (W09-W11, W28-W39); nesting or identity 2 (W41, W42); source scope 2 (W46, W47);
unverified 1 (W27). Requirement: Q 18 (W08, W12-W27, W40), K 14, P 3, M 4, N 3 (W31, W46, W47), state or identity 5
(W41-W45).

## 7. Smart-filter fixtures, widened

Base **SF2** [P]: RGB/16, 512 × 512. A smart object over an embedded PNG gradient with a 16 × 16 sentinel at
(100, 100), source (1.0, 0.25, 0.0), so Invert gives (0.0, 0.75, 1.0); placement scale 1.5 with a 7 px offset, so
document space differs from source space. One `ext.filter` at pin A (kit Invert). Variants: *missing* (package
removed, relaunch), *changed* (pin B, same entry id, adds 0.1), *revoked*, *failing* (A traps after the first call).
Every fixture asserts the badge state, the export outcome and the guest-call count.

Each fixture: steps · pass · the cheapest wrong implementation it rejects. Paths are under
`plugins-photocraft/crates/engine-core/src/` (`cmd/smart_cmds/` for `stack_cache.rs`).
- **F1 final mask mix.** Apply; paint black on the left half of the filter mask; save. In a copy of the bundle put
  back the earlier full-filter cache and receipt; reopen *missing*; export PNG · unverified, export stops naming the
  layer · a validator of stage-key chains only, because `filter_key` hashes the mask only for Equalize
  (`stack_cache.rs:57-68`).
- **F1b remapped caches.** A qualified render, then Image › Rotate 90° (an exact turn remaps the cache) and, *missing*,
  Image Size 50 %; export · both unverified; with the package present a fresh render qualifies · a receipt without
  `output_digest`, which lets the remapped cache pass.
- **F2 nested source.** Convert the *missing* layer to a new Smart Object; save; export the parent. Then two instances
  of shared contents: Edit Contents and Save · stops naming outer › child › placement; each instance keeps its own
  state · a scan of top-level `doc.layers` only (the outer stack can be empty).
- **F3 older reader.** Save with a receipt. In the pinned reader: (a) resave untouched, (b) Image Size, (c) Replace
  Contents, (d) Duplicate Layer; reopen each in the new reader; repeat with an embedded and a linked child · (a)
  qualified; (b), (c) unverified; (d) the copy gets a fresh id with a notice · r1's sibling field (lost in (a)) and a
  receipt without the output digest (passes (b) and (c)).
- **F4 clipboard and bake.** Reopen *missing*. Copy Merged → New from Clipboard → export; copy one layer; Rasterize;
  Convert to Profile with rasterize; Merge Down · each stops at the copy or bake unless the user bakes, and a baked
  layer carries the bake record · preflight only inside `save_doc_as`, where the new document has no `ext.filter`.
- **F5 undo.** *missing*: Image Size at a cold stage; Undo; Redo; export. Then *ready*: revoke, Undo to a qualified
  state, export · export stops both times · a "qualified" bit stored in the snapshot or the document.
- **F6 linked refresh.** Linked source, *missing*; change the file; Update Modified Content; reinstall; Update again
  without touching the file · the first update fails and leaves the cache marked; reinstalling re-evaluates and the
  cache qualifies · retrying only on a file-stamp change (`link_watch.rs:209-213` advances the stamp first).
- **F7 cold miss.** *failing* and *missing*, each through Image Size, arbitrary rotation, transform, Data Sets
  replacement, Replace Contents, mask edit and add filter · never a pass-through cache; failed state per route · a
  missing-id check inside Image Size only.
- **F8 barrier.** *ready*; pause between stage lookup and publication; revoke; release · nothing published, the old
  cache marked stale, a trusted warm hit refused · a cancellation flag checked only while the guest runs.
- **F9 writers.** An unverified smart layer above two distinct video frames: Render Video GIF and PNG sequence, ORA,
  Save for Web at 50 %, Batch with an Image Size action · each stops before its first byte or member · a check in
  generic export only, which GIF and the batch copy escape.

## 8. Destructive and document-space filters (kept, corrected)

- **Kept.** Selection blend and Lock Transparency stay host-side
  (`plugins-photocraft/crates/plugins/src/apply.rs:215`, `plugins-photocraft/crates/engine-core/src/filters.rs:556`).
  Channel and mask targets come from `channel_surface_for_filter`
  (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:128`); an entry declares the targets it accepts.
- **Corrected.** Non-finite output fails Check, not the silent replacement at `apply.rs:207-209`. Video frames are
  raster layers, accepted for spatial work; the edit lands in the displayed frame and is stored by `store`
  (`plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:73-93`). Temporal reads stay refused (D13a).
- **Document space.** [O] Smart filters run on the placed stage in document space
  (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:599-612,635-645`), with canvas bounds unless
  the filter works within the object (`:188-193`), then the mask mix (`:647-649`). [P] PhotoCraft offers a `Placed`
  stage to D13a. Pixel-length parameters are document pixels and **do not** scale with the placement (r1 was wrong);
  only reduced previews scale declared px parameters, as the legacy dialog does
  (`plugins-photocraft/crates/ui-egui/src/dialogs/filter_dialog.rs:2139-2143`).
- **Undo and jobs.** The guest runs on `jobs::run` against the captured snapshot. Publication rechecks the D04 list,
  not only pointer identity, because committed work on a closed document and a changed layer selection pass that check
  (`plugins-photocraft/crates/engine-core/src/jobs.rs:2400-2407`). On wasm, jobs run inline
  (`plugins-photocraft/crates/engine-core/src/jobs.rs:787,901-904`).
- **Actions.** A step records `$ext` (pin, placement-free parameters); replay needs the exact digest unless it says
  `"accept": "compatible"`; stored steps are validated themselves, not only via `actions.play`
  (`plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:249`).

## 9. Jobs with private choices (corrected to D13c)

[O] Job results apply on poll or wait (`plugins-photocraft/crates/engine-core/src/jobs.rs:1674,1720,2338-2362`);
Content-Aware Fill previews by plan and re-runs on Apply and OK
(`plugins-photocraft/crates/ui-egui/src/dialogs/caf_ui.rs:9-11`).
[P] r1's `Held` entry is withdrawn (a failed adoption lost it). D13c's tray: `Offered → Adopting → Adopted |
Retired` by compare-and-swap, keyed by document, target layer, snapshot, coverage digest, grant generation and job
id, with its own review generation. A new job outcome makes `finish_job_step` hand the payload to the tray, not
`apply_job`. A failed recheck retires with zero edits; a commit failing after it returns to `Offered`. Adoption is
one `Session::edit`: a raster layer, a separate editable mask and `LayerM.generated`. Web waits for WB1.

## 10. Tiles against whole-image work (corrected)

- [A] 16,384² = 268,435,456 px: RGBA16 2 GiB stored, RGBA f32 4 GiB. Today's bands: 64 × 64 tiles, 4 tiles across,
  1,024 bands, each 18 MiB of input at overlap 256 (4.5× read amplification); 60 s over 1,024 bands at 4 in parallel
  is about 234 ms per band.
- [O] A stage above 768 MiB (256 MiB on wasm) is never cached
  (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:33-36,81-84`). Other host caps: layer
  32 GiB on 64-bit (`plugins-photocraft/crates/engine-core/src/allocation.rs:102`), resample 8 GiB on 64-bit
  (`plugins-photocraft/crates/engine-core/src/cmd/image_cmds.rs:282`), mask working set 512 MiB
  (`plugins-photocraft/crates/compose/src/masks.rs:206`), one render 2^30 px
  (`plugins-photocraft/crates/compose/src/render.rs:35`).
- [P][A] Kit tiles: side `T = max(256, 4·reach)` rounded to 256; amplification `(T+2r)²/T² ≤ 2.25`. At reach 256:
  T = 1,024, input 1,536² × 16 B = 36 MiB, output 16 MiB, 52 MiB per worker, inside D04's 64 MiB span. 256 tiles cover
  16,384².
- [P][A] Whole-plane reads only as a declared exception against the 128 MiB Processor default: 128 MiB / 16 B =
  8,388,608 px of RGBA f32 (about 2,896²). Larger work is a two-pass plan (bounded reduce state ≤ 16 MiB, then map) or
  is refused before reserve with the bytes it needed.

## 11. Tools, panels and other kinds (kept or cut)

**Cut:** r1's tool, panel and dialog designs; D15 owns them (UI-G4, UI-G18). [O] `TOOLS` is a static list
(`plugins-photocraft/crates/engine-core/src/shell_commands.rs:98`). **Kept:** generators after P11; formats need
craft-libs (`plugins-photocraft/Cargo.toml:29`); automation needs command-class grants (L-020, L-025).

## 12. Patch sequence

Each patch: files (under `plugins-photocraft/crates/`) · depends on · failing check · cheapest wrong implementation.
- **P0 Untangle naming.** `engine-core/src/cmd/selection_cmds.rs:816-824` gets its own `trim_name` and
  `printable_name`. · none · Six labels (padded, zero-width tail, control character, U+2028, empty, plain) give the
  same names or refusals; no `photocraft_plugins::manifest` import remains outside `plugin_cmds.rs`. · Special-casing
  one padded label, or copying while keeping the import (rejected by the import scan).
- **P1+P2 Typed outcome and honest stages (one patch, R08).** `engine-core/src/filters.rs:204-236`,
  `cmd/plugin_cmds.rs:164-170` (`Ready | Unsupported | Failed`), `cmd/smart_cmds/rendering.rs:242-258,587-649,
  684-737` (put only Ready steps with Ready predecessors; guard in `refresh_in`), `canvas_geom.rs:393-408`,
  `cmd/transform_cmds.rs:922-924`, `cmd/extra_cmds.rs:1079-1080`. · P0 · F7 with today's `plugin.run`, then fail stage
  one of two, retry with the same keys: one guest call, a Ready hit for stage two. · Disabling stage storage (fails
  the hit count); an Image Size-only check (fails the trap and Data Sets rows).
- **P3 Identity.** `doc/src/lib.rs:893-906` (zero on duplicate), `engine-core/src/session/execute.rs:359`
  (allocate), `format/src/convert.rs:670-690,743-805` (high-water, repair, refs id-map pass, epoch),
  `format/src/manifest.rs` (`DocM.ext_high_water`, `ext_epoch`). Private profile until D19 freezes the frame. · P0 ·
  R19 T4 (forced renumber, 120 layers, ref follows or Unbound), T5 (all nine callers give distinct ids), F3(d). ·
  Identity = (layer id, filter index): rejected by reordering filters in one copy.
- **P4 Receipt and state.** `cmd/smart_cmds/rendering.rs:703-728` (write receipt at publish),
  `cmd/smart_cmds/stack_cache.rs:51-70` (ext domain key), new `engine-core/src/ext/state.rs` (per occurrence and
  route). · P1+P2, P3 · F1, F1b, F3(a-c), F5. · A stage-chain hash (F1) or a stored qualified bit (F5).
- **P5 Preflight on every route, headless.** New `engine-core/src/ext/preflight.rs`; calls from every W row marked
  Q or K. · P4 · F2, F4, F9 driven by commands, no UI. · A call inside `save_doc_as` only.
- **P6 Lifecycle and scratch grants.** Admit hook (`engine-core/src/hooks.rs:62`); kit discovery replaces
  `engine-core/src/install.rs:180`; every scratch session (§1.1, Batch included) takes the caller's grants. · kit C1 ·
  Batch over three identical inputs varying only the grant; re-grant and retry the refused ones. · Hard-refusing
  inputs two and three.
- **P7 Destructive adapter.** New `engine-core/src/cmd/ext_cmds.rs`, `engine-core/src/ext/` (offers, layout, tile
  lease, selection, targets); `cmd/channel_cmds/targeting.rs:317` gains `ext.filter`. · P3, P6 · An asymmetric 3 × 3
  kernel (reach 1) against a reference on a sparse edge, partial selection, mask target, cancel mid-run, real action
  replay; a same-id replacement is refused. · A hard-coded built-in Invert.
- **P8 Live adapter.** `engine-core/src/filters.rs` dispatches `ext.filter` with `JobCtx`; rechecks at lookup,
  insertion, submission and publication. · P4, P6 · F8; revoke after the guest finishes but before publish. · An
  active-only cancellation flag.
- **P9 UI.** Generated entries, inspector, state badges, preflight dialog showing P5's result, legacy notice
  (`ui-egui/src/dialogs/filter_dialog.rs:178,2139`, `ui-egui/src/dialogs/smart_filter_dialog.rs:116`,
  `ui-egui/src/panels/smart_ui.rs:169`, `ui-egui/src/menus/plugin_ui.rs`). · P5, P7, P8 · The same refusal via menu,
  command, ORA and GIF. · A disabled menu row while commands still write.
- **P10 Removal.** `crates/plugins`, `cmd/plugin_cmds.rs`, `ui-egui/src/menus/plugin_ui.rs`, `install.rs:113,180`,
  `menus/items.rs:529`, `menus/facts.rs:257`, `engine-core/Cargo.toml:42`, `docs/plugins.md`. · P9 and a WB1 or owner
  web decision · A legacy record through Image Size, Replace Contents and a mask edit keeps its look and notice; an
  installed legacy action fails with a named error. · A notice plus Image Size only.
- **P11 Tray.** `engine-core/src/jobs.rs` outcome and `finish_job_step`, tray, adopt and discard. · kit
  `JobEnd::Choices`, P6 · Worker done before poll; no history entry until adoption; an injected commit failure
  returns to `Offered`; one commit on retry. · A fake that inserts candidate two at once and makes Adopt a no-op.
- **P12 Later kinds.** Tools (D15), formats (craft-libs), automation (C1). Each names its seam and a
  bytes-to-edit-to-bytes or gesture-to-undo fixture. · P11 for generators · A menu stub.

## 13. What PhotoCraft still cannot host

Each: id · limit · cause · owner · deciding test.
- **PC-G1** Plug-ins in the web build after P10 · external dependency, policy · owner decision 7, design WB1 (L-024)
  · one entry gives equal pixels on desktop and web under equal limits.
- **PC-G2** Install without running code · SDK operation (static manifest) · kit C1 · a package whose start function
  traps installs and nothing runs. Closed after P10.
- **PC-G3** A live filter in PSD, PSB or layered TIFF · licensing and format · PhotoCraft host · export, reopen in a
  PSD reader: K is offered, never silent loss.
- **PC-G4** Local generative fill · external dependency, licensing (L-018) · D13c / J1 · three unequal candidates on a
  named machine.
- **PC-G5** On-canvas plug-in tools · host change, SDK operation (L-034) · D15 / C3 · one gesture, one undo step.
- **PC-G6** Plug-in file formats · host change in craft-libs · craft-libs owner · bytes, edit, bytes round trip.
- **PC-G7** Plug-in automation · policy, host change (L-020, L-025) · C1 · a denied write leaves the document intact.
- **PC-G8** Whole-plane algorithms above the cap · hardware · PQ1 · a 16k² equalize runs two-pass or refuses with
  the number.
- **PC-G9** Temporal reads on video layers · host change · D13a · the D13a PhotoCraft fixture.
- **PC-G10** Cloud generation (PC097, PC098) · policy (L-017) · none · none while the rule stands.
- **PC-G11** Native 8BF, CEP, UXP · licensing, policy · none · permanent.
- **PC-G12** Final delivery from a dynamic or probed plan with the guest gone · SDK operation, host change (L-031) ·
  D20 · a changed probe picture is refused, an unchanged one accepted.
- **PC-G13** `image` family writes for stored data: Blend If (`plugins-photocraft/crates/doc/src/blend_if.rs:13,79`),
  Color Balance, Channel Mixer, Selective Color (`plugins-photocraft/crates/doc/src/adjust.rs:303,320,373`), group
  templates, capture metadata, vector edits, frame durations (`plugins-photocraft/crates/doc/src/video.rs:63-65`)
  (PC005, PC038, PC052-PC053, PC056-PC057, PC080, PC112) · SDK operation plus host exposure · PhotoCraft host with
  the SDK owner · each payload round-trips through save and reopen.
- **PC-G14** Animated smart-filter parameters · host policy (no keys on smart filters, D15 UI-G18) · D15 · offers say
  "constant here".
- **PC-G15** Learned models for upscale, skin and selection (PC002, PC015, PC059) · external dependency · D13c ·
  one admitted model per row against a named reference.
- **PC-G16** Mapping any menu item to a button (PC061) · policy · C1 · only exposed commands are listed.
- **PC-G17** Isolated export of a clipped layer with its base (PC083) · host change · PhotoCraft host · the isolated
  file matches the in-document look. Raw sensor-stage denoise (PC010) · host change · LightCraft and PhotoCraft raw
  owners · denoise before demosaic on a qualified `raw@1` point.
- **PC-G18** Rows that lack information (PC068, PC082, PC084, PC107) · missing information · D05 owners · the D05a
  deciding test of each row.
- **PC-G19** A PhotoCraft file with an `ext.filter` used as footage in EffectCraft or FilmCraft · missing information
  · D19 / PS1 · pinned readers show the cache; the policy row decides offline or stale.

## 14. Response to R08

Accepted 38, rebutted 0. Two r1 findings, (c) and (e), were corrected by R08 and are accepted as corrected.

| R08 finding | Response | Where |
|---|---|---|
| (a) missing plug-in never unapplied | Accepted | §5.2, P1+P2 |
| (b) pass-through cached on a cold stage, survives reinstall | Accepted | §3 insertion rule, F7 |
| (c) partly right: Image Size restores empty slots; exact turns remap | Accepted as corrected | §5.2, F1b |
| (d) gate is ambient or absent; no grant | Accepted; three fresh scratch sessions added | §1.1, P6, P8 |
| (e) partly right: apply on poll/wait; inline jobs; exceptions | Accepted as corrected | §8, §9, P11 |
| (f) load runs guest code | Accepted | §1.1, PC-G2 |
| (g) document-space render; px params do not scale with placement | Accepted; r1 objection 4 withdrawn in part | §8 |
| (h) web build runs plug-ins | Accepted; §13 blocked on WB1 or owner | PC-G1, P10 |
| Writer 1 ORA | Accepted; every member under one decision | W11, F9 |
| Writer 2 Render Video GIF and sequence | Accepted; decided before first frame | W23, W24, F9 |
| Counterexample A Data Sets | Accepted; driver then encode, per set | W15, F7 |
| Counterexample B Image Processor Fit | Accepted; preflight on the prepared copy | W14 |
| SF1 final mask mix outside the chain | Accepted; receipt binds mask and output | §5.1, F1, F1b |
| SF2 nested source conceals placements | Accepted; nesting path in `OccKey` | §3, W41, F2 |
| SF3 old resave drops a sibling field | Accepted; receipt moved into params | §5.1, F3 |
| SF4 clipboard and rasterize erase the placement | Accepted; K at copy and bake | W28-W39, F4 |
| SF5 undo and linked refresh | Accepted; state never in snapshots; grant-change re-evaluation | §3, F5, F6 |
| Caches: distinct identities per profile, quality, grant; no Ready after a failure | Accepted | §3 stage key |
| Journaling can transform params | Accepted; stored steps validated on their own | §8 |
| Legacy reader takes nested and top-level params | Accepted | §1.2 |
| §10 citation checks the wrapper only | Accepted | §8 |
| P0 special-casing passes | Accepted | P0 |
| P1 cover refresh_in, transforms, link; atomic with P2 | Accepted | P1+P2 |
| P2 storage off passes retry | Accepted | P1+P2 |
| P3 needs preflight before UI; source hash passes | Accepted | P4, P5 before P9 |
| P4 needs policy and recording; Invert passes | Accepted | P7 after P6 |
| P5 needs grants and receipts; warm hits escape | Accepted | P8 after P4, P6 |
| P6 scratch sessions need policy | Accepted | P6 |
| P7 UI must show host preflight | Accepted | P9 |
| P8 dependents, legacy routes, web decision | Accepted | P10 |
| P9 failed adoption loses the entry | Accepted | §9, P11 |
| P10 name each seam | Accepted | P12 |
| Verdict table, 13 sections revise, §9 blocked | Accepted: all rewritten; §13 PC-G1 stays blocked | throughout |
| Citation audit, 24 mismatches | Accepted, all fixed | §1.3 |
| Decision: preflight on the encoded document | Accepted | §6 rule Q |
| D04 lines 38-41, 61-67: four dispositions | Accepted | §6 behaviours |
| D03: coverage and failure per occurrence and route | Accepted | §3 state |
| D13a: more cache identity than package and params | Accepted | §3 stage key |

## 15. Objections, risks and requested investigations

- **O1 to D04 r2 §2, PhotoCraft writer row.** Replace "a live filter renders through the driver or the export stops"
  with "a fresh Ready result or a qualified saved result, or the route stops", and add the bake routes.
- **O2 to D19 H3.** Manifest 2 with `FilterUse` makes pinned footage readers refuse PhotoCraft files ([U] R19 D12).
  Phase 1 keeps manifest 1 with the record in params, inline state only.
- **O3 to D19 §4.** Duplicate owners repair deterministically with a notice instead of blocking editable load.
- **Risks.** An older reader can reorder, delete or hide records it does not understand; each breaks the receipt or
  mask digest and fails closed. The epoch rule unbinds peer refs after any older-reader save, renumbered or not.
- **Investigation 1.** Trace W18, W26 and W27 to the line (Artboards to PDF, Contact Sheet, colour lookup lattice).
- **Investigation 2.** Measure output-digest cost and stage-key hashing on 4096² and 16384² against the [E] figures.
- **Investigation 3.** Run R19 T4 and T5 plus F3 against the pinned reader once P3 exists in a private profile.
