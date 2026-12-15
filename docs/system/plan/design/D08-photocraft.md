# D08 · PhotoCraft adapter, removals and patch order

> **Integrator note (Fable, 15 December 2026).** Task H3, Opus 5.5 High. Recorded as delivered. Citations are relative
> to `plugins-photocraft` at the pin. The chapter was written against D04 r1; Astra's A3 revisions reached the branch
> after its input commit. Fable read `authorize_render_command` at `crates/engine-core/src/jobs.rs:74` and it passes
> when no gate is installed, as stated. An independent second-writer trace (RH3, Sol High on Archbox) is running
> against this exact text and checks its eight headline findings. One finding needs an owner decision: PhotoCraft runs
> plug-ins in its web build today, and no runtime option in D04 covers a browser. Limits are tracked in the
> [register](LIMITS.md).

**15 December 2026 · task H3 · draft, not reviewed.** Inputs: home `919f5175d62d` (RULES, design README, BRIEF,
BASELINE, PARALLEL, QUEUE, D01, D03-merge r2, D04 r1, D13a). PhotoCraft `plugins-photocraft` at `f488dbacd4bb`
(HEAD verified, clean); old pin `6f2c920b2f23`. Astra's **A3 revisions to D04 were not present** at the home
commit (no file or commit mentions them); this chapter uses D04 r1 plus Astra's A2 revisions recorded in D03
r2 votes (F1-O1 layout, F1-O3 per-occurrence failure, M3 coverage). Nothing was built or run. Every path below
is repo-relative to `plugins-photocraft` at `f488dbacd4bb` unless prefixed `home:`.

Labels: **[O]** observation at source, **[I]** inference from source, **[P]** proposal.

## 0. Answer in one paragraph

[P] Land three **native honesty fixes** first (typed smart-filter failure, no cached failure stage, kit placements
counted as unapplied when not runnable), then a **placement record that needs no format change** (`ext.filter`
command with its pin inside the already-opaque `SmartFilter.params`), then the **adapter** (kit tiles over
`Surface`, selection blend, channel targets, layout negotiation, background job), then **UI**, then **delete** the
wasmi crate and the five `plugin.*` commands in one patch, and only then the **held-result job outcome** for
sealed choices and the later entry kinds. Every derived consumer in PhotoCraft reads one materialised surface,
`SmartObject.cache`; so the design puts provenance on that cache and its producers, and leaves composition,
GPU residency, thumbnails, sampling and writers unchanged as **frozen** consumers.

## 1. Present path and removal table

### 1.1 What runs today

- [O] wasmi 2 interpreter, no imports allowed (`crates/plugins/Cargo.toml`, `crates/plugins/src/runtime.rs:206`).
  Fuel in 20,000,000 slices (`runtime.rs:17`); defaults 32 MiB module, 512 MiB per instance, 2 GiB per run,
  4 MiB bands, fuel 50 M + 4,000 per sample, 60 s wall clock per run (`runtime.rs:46-53`).
- [O] **Load executes guest code**: `Plugin::load` instantiates and calls `pc_abi_version` and `pc_manifest`
  (`runtime.rs:216-224`). Same defect as EffectCraft's loader; "install never runs code" fails here too.
- [O] Bands are one 256 px tile row tall (`crates/geom/src/lib.rs:37`) and as many tiles wide as fit in
  `min(band_bytes, max_memory/2)` (`apply.rs:107-112`); a fresh instance per band; at most `2 GiB / 512 MiB = 4`
  instances at once (`runtime.rs:63-66`); one 60 s deadline for the whole run (`apply.rs:134`); at most 65,536
  bands (`apply.rs:74`). Overlap up to 256 px (`manifest.rs:13`), edges repeat at `canvas ∪ content`
  (`apply.rs` `read_clamped`).
- [O] Pixels: interleaved `f32` in the document's own colour model, with `format_code` = depth | alpha<<8 |
  PSD mode<<16 (`apply.rs:16-36`). Host post-processing: a non-finite sample is **silently replaced by the
  original** (`apply.rs:207-209`), integer depths and alpha are clamped (`apply.rs:210-212`), selection
  coverage blends `o·(1−k)+v·k` (`apply.rs:215`), output limited to selection bounds (`apply.rs` `output_area`).
- [O] Process-wide registry `BTreeMap<id, Arc<Plugin>>` and a revision counter (`registry.rs:14-55`); install
  replaces the same id with no version or digest check (`registry.rs:22-27`).
- [O] `plugin.run` (`crates/engine-core/src/cmd/plugin_cmds.rs:118-159`) runs **synchronously inside
  `Session::edit`** (`plugin_cmds.rs:125`), so up to 60 s on the calling thread, not as a `jobs::run` job.
  Targets: a routed channel or mask (`plugin_cmds.rs:128`, `channel_cmds/targeting.rs:125-133,317`), a raster
  layer with Lock Transparency kept (`plugin_cmds.rs:133-142`), or a smart object, where it appends
  `SmartFilter { command: "plugin.run", params: {"id","params"} }` (`plugin_cmds.rs:145-154`). The record
  carries **no digest or version** (`plugin_cmds.rs:148`, `recorded_params` at `:113-116`).
- [O] Re-render: `filters::apply_filter_to_surface_in` (`crates/engine-core/src/filters.rs:204-236`) calls
  `plugin_cmds::apply_to_surface`, which returns `None` when the plug-in is missing **or fails** (`.ok()`,
  `plugin_cmds.rs:164-170`). The `JobCtx` is not passed in: cancelling a smart-object render does not reach
  the guest, only its own 60 s deadline [O, `filters.rs:235`].
- [O] Admission: `Session::admit` runs fixed refusals, then every `registry::hooks().admit`
  (`crates/engine-core/src/session/execute.rs:98-121`). Bitmap documents refuse `plugin.run`
  (`execute.rs:497-505`). `Session::edit_with` enters the render authorization scope (`execute.rs:340`).
- [O] The render "authorization" is an **automation gate**: `type Authorization = fn(&str,&Value)->Result<()>`
  in a thread-local (`crates/engine-core/src/jobs.rs:44-49`); `authorize_render_command` is a no-op when no gate
  is installed (`jobs.rs:74-79`). It is installed for scripted or action sessions
  (`crates/ui-egui/src/app/commands.rs:46`, `panels/actions/runner.rs:261`), not for the trusted UI.

### 1.2 Removal table

Each item: symbol · callers · covering tests · disposition · step (§8).

- `Plugin`, `Limits`, `Deadline` (`runtime.rs`) · `apply.rs`, `registry.rs` · crate `wat` fixtures ·
  **delete** · P8.
- `Plugin::apply`, `run_band`, `encode_band` · `plugin_cmds.rs:129,139,169` · `plugin_cmds/tests.rs:88-305` ·
  **replace** by the adapter driver · P4, deleted P8.
- `read_clamped` edge rule · `apply.rs` · crate tests · **keep** as the adapter's `Edge` at
  `canvas ∪ content` · P4.
- Selection blend and clamps (`apply.rs:210-215`) · `run_band` · `tests.rs:76` partial selection · **keep**
  host-side in the adapter · P4.
- Non-finite → original (`apply.rs:207`) · `run_band` · no test found · **replace**: Check fails · P4.
- `format_code` (`apply.rs:16`) · `run_band`, re-export `lib.rs:28` · crate tests · **replace** by layout
  negotiation · P4.
- `Manifest`, `ParamSpec`, `Unit::Px` · dialogs, `plugin_cmds.rs:64-98` · `tests.rs:157-231` · **replace** by kit
  parameters · P7.
- `manifest::trim_name`, `printable_name` · **`selection_cmds.rs:822-823`** · selection tests · **move** into
  engine-core · P0.
- `registry::*` · `plugin_cmds`, `menus/items.rs:529`, `menus/facts.rs:257`, `plugin_ui.rs` ·
  `plugin_ui.rs:138-261` · **delete** · P8.
- `plugin.install/list/remove/reload` · menus, CLI, MCP · `tests.rs:88-374` · **delete**, kit lifecycle · P8.
- `sync_prefs` hook (`install.rs:180`) · preference apply · `tests.rs:333` · **re-point** to kit discovery · P6.
- `plugin.run` command · menus, dialogs, actions · `tests.rs`, `smart_cmds/tests/filter_mask_paint.rs:81` ·
  **delete**; saved records keep the legacy read path (§2.4) · P8.
- `apply_to_surface` branch (`filters.rs:233-236`) · smart re-render · **no failure test** · **replace** by
  `ext.filter` dispatch · P5.
- `plugin_ui.rs` rows, menu, smart edit · menu bar, `panels/smart_ui.rs:169` · `plugin_ui.rs` tests ·
  **replace** by generated entries · P7.
- `filter_dialog.rs:178,2139`, `smart_filter_dialog.rs:116` · dialogs · dialog tests · **replace** by the kit
  inspector · P7.
- `bitmap_mode_refusal` term (`execute.rs:500`) · `admit` · `tests.rs:354` · **replace** by layout refusal · P6.
- `routed()` term (`targeting.rs:317`) · Channels target · targeting tests · **replace** with `ext.filter` · P4.
- `docs/plugins.md` · authors · none · **replace** · P8.

[O] Non-plugin dependency: `history_name` in `crates/engine-core/src/cmd/selection_cmds.rs:816-824` uses
`photocraft_plugins::manifest::{trim_name, printable_name}`. Deleting the crate first breaks selection commands.

[O] Capability the removal loses: the crate builds for `wasm32` and installs from base64 in the web app
(`apps/photocraft-web`, `plugin_cmds.rs:203-211`, `docs/plugins.md:3-5`). See PC-G1 in §9.

**Rollback.** [P] P1–P3 are native and keep the old runtime working. P4–P7 add `ext.*` beside `plugin.*` only in
a private profile build; P8 is one revert-able patch. A document written after P4 stays readable by a P0 build
because `ext.filter` is an unknown command there (§2.4).

## 2. Smart filters

### 2.1 The record

[O] `SmartFilter { command: String, params: serde_json::Value, blend, opacity, visible }`
(`crates/doc/src/lib.rs:700-709`) is saved verbatim in the native manifest (`crates/format/src/manifest.rs:350`)
and loaded verbatim (`crates/format/src/convert.rs:600`). `SmartObject.cache: Option<Surface>` is the rendered
appearance (`doc/src/lib.rs:635-636`), **saved** (`manifest.rs:351`) and **reused on open without re-render**
(`convert.rs:601`).

[P] Placement record (M1), no new field anywhere:

```text
SmartFilter.command = "ext.filter"
SmartFilter.params  = { "$ext": { "placement": "<u128 hex>", "package": "<blake3 digest>",
                                  "entry": "<entry id>", "version": "<semver>", "layout": "<negotiated>",
                                  "state": "<blob hash | absent>", "unknown": { … preserved … } },
                        "<param>": <value>, … }
```

[I] Why here: `params` is an opaque `Value` that every existing reader saves verbatim, so a P0 reader cannot drop
the pin on resave (contrast the F-01 lesson for FilmCraft in home:D01). The pin is also hashed by
`stack_cache::filter_key` with no code change, because it hashes `f.params` (`smart_cmds/stack_cache.rs:51-54`).

### 2.2 Where the quiet pass-through goes

- [O] `apply_smart_filter` maps `None` to `cur.clone()` (`smart_cmds/rendering.rs:242-258`, line 255).
- [O] `render_in_with_source` then **stores that pass-through under the filter's own stage key**
  (`rendering.rs:643-644`). A later render with the plug-in present hits the stale stage until LRU eviction or
  Purge (`stack_cache.rs:30-34`, 64 entries, 768 MiB, process-wide across documents and scratch sessions).
- [O] `unapplied_filters` lists only commands absent from the registry (`rendering.rs:695-701`,
  `registry.rs:80-82`). `plugin.run` is always registered, so a **missing** plug-in is never listed, and
  `refresh_layer` proceeds (`rendering.rs:684-689`). [O] home:D01 says a missing filter is reported through
  `unapplied_filters`; for plug-ins that is wrong. `docs/plugins.md:29-31` says "the cached pixels stay as they
  were"; the code replaces them on any refresh.
- [O] Refresh triggers that discard errors: Image Size and canvas rotation call `canvas_geom::refresh(All)`,
  which does `let _ = refresh_layer(..)` (`crates/engine-core/src/canvas_geom.rs:400-402`,
  `cmd/image_cmds.rs:471`, `cmd/mode_cmds.rs:240`). Transform (`transform_cmds.rs:924`), profile conversion
  (`color_cmds.rs:1717-1718`), linked-file refresh (`link_watch.rs:222`), Data Sets pixel replacement
  (`smart_cmds/contents.rs:265-276`) and filter-mask edits (`execute.rs:364`) also re-render.
- [I] Consequence, PC-Q1 settled: launch without the plug-in, open a saved document (cache shown correctly), run
  Image › Image Size: the smart object is re-rendered with the plug-in step as identity and the **unfiltered**
  result replaces the cache, silently, one undo step later. `restore_unrendered` (`smart_cmds/source.rs:184-197`)
  would have kept and scaled the old cache, but only for objects whose refresh returned false.
- [O] Second bake route: on a smart object whose source is unavailable, `add_smart_filter_in` applies the filter
  to the cache itself and appends the record (`smart_cmds/filters.rs:88-104`). The cache then holds guest output
  that no re-render can reproduce.

### 2.3 Cached-surface provenance · verdict

**Verdict: confirmed defect, fixable at the cache and its producers only.**

- [O] Downstream reuse is keyed by the cache, not by the filter: the composition prefix compares root `Layer`
  values (`crates/compose/src/prefix.rs:41-52`), GPU pages re-upload when a tile `Arc` changes
  (`crates/gpu/src/lib.rs:6-11`), thumbnails key on snapshot `Arc` pointers (`crates/ui-egui/src/app/thumbs.rs:26-30`).
  Any new cache surface invalidates all three. [I] They need no provenance of their own.
- [O] Upstream gaps: (a) stage key lacks package identity and failure state (`stack_cache.rs:51-71`); (b) the
  authority recheck on a stage hit (`rendering.rs:588-591`) uses the automation gate, a no-op for trusted
  renders; (c) the saved cache has no producer record, so "result of pin A", "pass-through" and "baked on an
  unrenderable source" are indistinguishable after reopen.
- [P] Fix: (1) pin inside `params` (§2.1) closes (a) for identity; (2) never `put` a stage whose step did not
  return `Ready` (P2); (3) the kit grant check runs at render entry on every path, trusted or gated, and on a
  stage hit (P5); (4) one new optional field `ContentM::Smart.rendition: Option<RenditionM>` holding the blake3
  of the stage key chain that produced `cache` plus per-placement states (P3). On open: chain recomputed from
  record and source equals `rendition` → **qualified rendition**; differs or absent with any `ext.filter` →
  **unverified**, shown, refresh refused, final output stops in preflight unless the user bakes it.
- [I] Older-reader downgrade fails closed: a P0 reader drops `rendition` on resave, the next new reader sees
  "unverified" rather than trusting stale pixels.

### 2.4 Old documents

[I] After P8 the `plugin.run` command no longer exists, so `unapplied_filters` lists legacy records,
`refresh_layer` returns false and `restore_unrendered` keeps the saved cache through Image Size. The user sees
"the <name> smart filter is not supported" (`rendering.rs:691-693`). That is the safe read path for free; P7 adds
a dedicated legacy notice and a "Rasterize with saved result" action. No legacy guest is ever executed.

## 3. Derived consumers

Fixture base for every row (**SF-1**, [P]): RGB/16 document 512 × 512; smart object over an embedded PNG
gradient with a 16 × 16 red sentinel at (100, 100); one `ext.filter` at pin **A** that inverts. Variants:
**missing** (package removed, relaunch), **changed** (pin **B**, same entry id, adds +0.1), **revoked** (grant
withdrawn), **failing** (A traps after its first call). Stale signature: a consumer shows or writes the gradient
un-inverted, or B's pixels under A's record.

Each item: consumer · what it reads today · disposition · stale route the fixture catches.

- **Canvas, CPU and GPU** · `layer.surface()` → `cache` (`compose/src/content.rs:286`, `doc/src/lib.rs:877-884`)
  · frozen · cache rebuilt by a pass-through.
- **Copy Merged** · `merged_surface` → `flatten_to_surface` (`cmd/edit_cmds.rs:335-340`) · frozen · same, after
  Image Size.
- **Stamp Visible, Stamp Down** · `flatten_to_surface` (`engine-paint/src/cmd/stamp_cmds.rs:47-53,66,89`) ·
  frozen · same.
- **Eyedropper, Color Sampler** · `compose::render` (`cmd/sample_cmds.rs:200-203`) · frozen · same.
- **Apply Image, Calculations** · layer and composite reads (`cmd/channel_cmds/calc.rs:22,195`) · frozen · same.
- **Histogram, measurement** · composite reads [I, not traced] · frozen · same.
- **Mixer brush sampling** · `compose::render` (`engine-paint/src/cmd/brush_cmds/mixer_live.rs:103-104`) ·
  frozen · same.
- **Filter dialog preview, new apply** · reduced scratch session (`ui-egui/src/dialogs/filter_dialog.rs:2139-2143`)
  · driver at draft quality · preview shown for a revoked grant.
- **Smart filter edit preview** · `render_below_filter` (`rendering.rs:666-673`) · driver · stale stage below the
  edited step.
- **History thumbnails** · snapshot documents (`ui-egui/src/app/thumbs.rs:33`) · frozen · none, snapshots are
  immutable.
- **Native save thumbnail and preview** · `compose::thumbnail` at 256 and 1024 (`io/src/lib.rs:1439-1443`) ·
  frozen · saved preview disagrees with the cache.
- **Native full composite (optional)** · `render_bands`, at most 2^26 px (`io/src/lib.rs:1388,1561-1586`) ·
  frozen · same; absent above 8192².
- **Flat export, layer export, Batch** · `BandRenderer` or CPU compositor (`io/src/lib.rs:1314-1325`) · frozen
  plus preflight · writes an unverified rendition.
- **PSD and PSB** · pixels; the record is dropped with a warning (`io/src/smart_map/export.rs:325,364-371`) ·
  frozen plus refuse-or-bake · silent loss of the live filter.
- **ORA, PDF** · CPU compositor (`io/src/lib.rs:1420-1435`) · frozen plus preflight · as flat export.
- **Flatten, Merge, Rasterize** · consume the cache [I] · frozen · pass-through flattened into pixels.
- **Image Size, rotation, mode and profile conversion** · re-render (`canvas_geom.rs:400`, `color_cmds.rs:1717`)
  · driver; when not runnable keep the cache scaled and mark it · the PC-Q1 path of §2.2.
- **Data Sets pixel replacement** · `refresh_or_fail` (`smart_cmds/contents.rs:276`) · driver, error when not
  runnable · a variables batch writes pass-through.

[P] Preflight rule for every frozen writer: each `ext.filter` placement must be **Ready** or a **qualified
rendition** (§2.3); otherwise the export stops and names the placement and layer. This replaces D04 r1's
PhotoCraft row "a live filter renders through the driver or the export stops" (home:D04 §2): no PhotoCraft
writer re-renders smart filters [O, `io/src/lib.rs:1395-1500` reads the document only].

**Editable save without the guest** [O+P]: `.pcraft` save writes records and cache (`manifest.rs:350-351`) and
needs no guest; the placement keeps state "missing" and its qualified cache. Saving never re-renders.

## 4. Destructive filters

- **Selection.** [O] Host blends by coverage and limits to selection bounds (`apply.rs:215`, `output_area`).
  [P] Adapter keeps this host-side; the guest never sees the selection unless it declares a `coverage` read.
  Smart objects turn the selection into the filter mask instead (`smart_cmds/filters.rs:80-84`) [O].
- **Channels and masks.** [O] A targeted alpha channel, Quick Mask or mask arrives as the target's own surface
  (`targeting.rs:125-133`); `routed()` lists `plugin.run` (`targeting.rs:317`); per-command target refusals
  exist (`targeting.rs` `refuses_masks`). [P] An entry declares `targets: {pixels, mask, alpha}`; the adapter
  maps a mask target to a one-plane layout with channel semantics `coverage`, refusing entries that do not
  accept it with the reason shown.
- **Bit depth and colour model.** [O] Today any mode but Bitmap runs with `format_code`. [P] Replace with the
  agreed ordered layout negotiation (D03 F1-O1 revision): the entry states channel semantics, alpha treatment
  and supported conversions; PhotoCraft offers its native layout first (8/16/32, RGB, Gray, CMYK, Lab,
  Multichannel, Duotone), converts only where the entry lists a conversion, else refuses before reserve.
  Integer depths keep the host clamp; **non-finite output fails Check** instead of silently keeping originals.
- **Undo and history.** [O] One `Session::edit` step labelled with the entry name (`plugin_cmds.rs:123-125`);
  undo restores document snapshots with no guest. [P] Keep; run the guest on a `jobs::run` worker against the
  captured snapshot and publish through `apply_job` (`jobs.rs:2369-2410`), which already discards a result when
  the document changed (`jobs.rs:2404-2407`).
- **Actions, batch and replay.** [O] `plugin.run` is journaled (`plugin_cmds.rs:317`), recorded as
  `{"id","params"}`; replay with the plug-in missing fails `NotFound` (`plugin_cmds.rs:100-103`); with another
  module under the same id it runs **silently different** pixels. Batch runs in scratch sessions
  (`file_cmds/batch_run.rs:410-418`) that see the same process-wide registry (`registry.rs:3-4`). [P] Record the
  `$ext` pin; replay requires the exact package digest unless the step carries `"accept": "compatible"`, which
  admits a newer version of the same entry and logs it per input; batch reports a refused input per file
  (existing per-input errors, `batch_run.rs`). Grants are per user profile, so scratch sessions inherit them.

## 5. Jobs and private choices (M3, M5, A1-O3)

[O] What exists: `content_aware_plan_with` builds a full plan from a document snapshot (`edit_menu_cmds/
content_aware.rs:273-424`); the fill runs as `jobs::run` with row-band cancellation (`content_aware.rs:466-541`);
`apply_content_aware_fill` writes one undo step into the layer, a duplicate or a **new layer**, coverage baked
into alpha (`content_aware.rs:592-645`); `apply_job` rechecks document identity (`jobs.rs:2402-2407`).

[O] What is missing: (1) the job outcome is applied **as soon as** the worker returns (`jobs.rs:2338-2346`); no
state holds a result for review; (2) the Content-Aware Fill workspace previews and then **re-runs** the command on
Apply and OK (`crates/ui-egui/src/dialogs/caf_ui.rs:9-12`). Recomputation is fine for a deterministic native fill
and wrong for a sealed, costly, possibly nondeterministic generation.

[P] Native change (not adapter glue), step P9:

```text
jobs::run_held(s, label, work) -> Started            // worker returns Sealed, never touches the document
JobOutcome::Held(HeldId)                             // jobs.rs: new outcome beside Done/Failed/Cancelled
Session.held: Map<HeldId, Held>                      // session state; never in history, never saved
Held { doc: DocId, snapshot: Weak<Document>, target: LayerId, region: Rect,
       coverage: Surface, candidates: Vec<Candidate>, provenance: GenProvenance }
Candidate { pixels: Surface /* host-owned, guest gone */, seed: u64 }
GenProvenance { package, entry, version, model_digest, prompt_digest, prompt_retained: bool }
ext.adopt { held, index } -> one Session::edit: insert raster layer above target with candidate pixels
                             inside region, layer mask = coverage; held entry removed before the edit
ext.discard { held }; held entries dropped on document close and session end
```

- Review after teardown: the kit tears the guest down at Publish; candidates are plain `Surface`s the host paints.
- Adopt once: removal from `Session.held` precedes the edit; a second `ext.adopt` fails "already adopted".
- Changed document: adoption inserts a new layer, so it may proceed when `target` still exists; the user is told
  the document changed since generation. Strict snapshot equality stays for in-place outputs.
- Saved: the adopted raster layer, its **independent coverage as a layer mask** (meets the A2 revision "save
  accepted pixels and independent coverage"; Content-Aware Fill's alpha-baking would not), and `GenProvenance`
  as layer metadata, with the prompt only when retained explicitly. Reopen needs no model: it is a raster layer.

**A1-O3 verdict: PhotoCraft can host it with one native job-outcome change (P9); not satisfied today; the
objection stays open until D13c delivers three unequal local results (§9 PC-G4).**

## 6. Other entry kinds

- **Layer-producing generator.** Owner: `layer_place::insert_new` (`content_aware.rs:615`); Render filters fill
  a layer. Needs a session entry proposing "new layer from sealed pixels", published like `ext.adopt`.
  Hostable after P9.
- **Tool with on-canvas input.** Owner: the static `TOOLS` list (`crates/engine-core/src/shell_commands.rs:98`)
  and `crates/ui-egui/src/tools/`. Needs a dynamic tool slot, a host-painted overlay, a gesture stream, a staged
  preview and one commit. Gap PC-G5.
- **File import and export.** Owner: craft-libs `craft-file-formats` at a pinned rev (`Cargo.toml:29`), with
  `io::import` (`io/src/lib.rs:671`) and `export_stages_with_renderer`. Needs a bytes-in document-builder entry
  and a document-out encoder entry, with no file authority. Gap PC-G6.
- **Automation.** Owner: Actions, Batch, Data Sets and the control protocol (`docs/control-protocol.md`). Needs a
  session entry that emits engine commands through `admit` under a per-command-class grant. Partial, PC-G7.
- **Brush or tip source.** Owner: paint dabs (`crates/paint/src/lib.rs`) and presets (`preset_store.rs`). Needs a
  tip and dynamics data entry (data, not code). Later.

## 7. Tiles against whole-image work

Arithmetic only, nothing measured.

- 16,384 × 16,384 = 268,435,456 px. Stored RGBA/16 is 8 B/px = **2 GiB**. Handed as `f32` RGBA (today's ABI)
  16 B/px = **4 GiB**; CMYK+alpha `f32` 20 B/px = **5 GiB**.
- Today's bands on that layer: tile bytes 256² × 16 = 1 MiB, `across = 4 MiB / 1 MiB = 4` → 1024 × 256 px bands,
  **1,024 bands**, each a fresh instance. Overlap 256 makes each input 1,536 × 768 × 16 = 18 MiB, a 4.5× read
  amplification. One 60 s deadline covers all 1,024 bands (`apply.rs:134`), about 234 ms per band at 4 in
  parallel [I: likely to time out on the interpreter; unmeasured].
- [O] A 2 GiB smart-object stage exceeds the 768 MiB stage budget and is never cached (`stack_cache.rs:34,80-84`),
  so every refresh re-runs the whole stack. Native full composite is skipped above 2^26 px (`io/src/lib.rs:1563`).
  Layer cap 32 GiB (`allocation.rs:102`), resample budget 8 GiB (`cmd/image_cmds.rs:282`), mask working set
  512 MiB (`compose/src/masks.rs:206`), render call 2^30 px (`compose/src/render.rs:33`).
- [P] Kit tiling for PhotoCraft: tile side `T = max(256, 4·reach)` rounded to 256, so read amplification
  `(T+2r)²/T² ≤ 2.25`. At reach 256: T = 1,024, input 1,536² × 16 = 36 MiB per worker. At reach 8: 272² × 16 =
  1.13 MiB in, 1 MiB out per worker. One call per worker per tile list (D04 §4).
- [P] Whole-image work is a **two-pass plan**: a reduce pass over tiles returns bounded state (≤ 16 MiB, e.g.
  histograms), then a map pass over tiles. A guest that needs a whole plane is admitted only when the plane fits
  its reservation (at a 512 MiB guest cap: 33.5 M px of RGBA `f32`, about 5,792²), else refused before reserve
  with the number it needed.
- Refused under this design: whole-plane guest reads above the cap; reach above the kit's maximum halo; Bitmap
  documents (existing rule); video layers (`plugin_cmds.rs:155` refuses them today; D13a gives PhotoCraft no
  temporal offer); a stage whose reservation can never fit.

## 8. Patch sequence

Each step: modules · native or adapter · user-visible check that fails before the step · the route a mock misses.

**P0 · Untangle (native, tiny).** Move `trim_name`/`printable_name` into `crates/engine-core/src/cmd/
selection_cmds.rs` (or a small engine-core util). Check: `select.lasso` with a `historyName` of trailing
spaces still names the step after `crates/plugins` is removed from `engine-core/Cargo.toml` in a scratch build.
Mock miss: a test of plug-in commands alone never compiles selection without the crate.

**P1 · Typed smart-filter outcome (native).** `filters.rs:204-236` returns
`Result<Outcome>` with `Ready | Unsupported | Failed(reason)`; `rendering.rs:242-258` maps `Failed` to an error;
`rendering.rs:695-701` counts a `plugin.run` record whose id is not installed (and later any non-Ready
`ext.filter`) as unapplied; `canvas_geom.rs:400-402` stops discarding the result and routes false into
`restore_unrendered`. Check (SF-1 with today's `plugin.run`): remove the plug-in, Image Size 50 % → the smart
layer keeps its inverted look scaled, and a warning names the filter. Fails today (unfiltered gradient).
Mock miss: a unit test on `apply_smart_filter` never passes through `canvas_geom`'s `let _ =`.

**P2 · Honest stage cache (native).** `rendering.rs:636-645`: `put` only after `Ready`; `stack_cache.rs`
unchanged. Check: plug-in fails once, then succeeds; second render shows the inverted result without Purge.
Mock miss: the cache is process-wide (`stack_cache.rs:30`); a per-document mock cannot see a stale stage
written by a filter preview on a scratch session.

**P3 · Record and rendition (native, private profile until M1 freezes).** `crates/format/src/manifest.rs`
`ContentM::Smart` gains `rendition: Option<RenditionM>` (`serde(default, skip_serializing_if)`), mirrored in
`doc/src/lib.rs` `SmartObject` and `format/src/convert.rs:178,569-601`; `smart_cmds/rendering.rs` computes the
chain digest. Check: save SF-1, reopen in a build without the package → canvas shows inverted, Layers row shows
"missing · saved result", PNG export succeeds; edit one byte of the embedded source in the bundle → "unverified",
export stops naming the layer. Mock miss: an in-memory round trip never exercises a P0 reader resave dropping
`rendition` (run the f488 reader on the file).

**P4 · Destructive adapter (adapter glue + one native hook).** New `crates/engine-core/src/cmd/ext_cmds.rs`
(command `ext.filter`, journaled), new `crates/engine-core/src/ext/` (offer table from the kit, layout
negotiation, `Surface` ↔ tile lease, selection blend, Lock Transparency via `filters::keep_alpha`
(`filters.rs:556`), mask and channel targets via `targeting.rs:125`), run through `jobs::run`; `targeting.rs:317`
gains `ext.filter`. Check: a kit Invert entry equals built-in Invert on RGB/8, RGB/16, Lab/16, CMYK/8 and a
feathered selection, one undo step, UI stays responsive on 8k × 8k. Mock miss: a mock surface with dense tiles
misses sparse default tiles (`apply.rs` `encode_band` copies untouched tiles) and the `canvas ∪ content` edge.

**P5 · Live adapter (adapter glue).** `filters.rs` dispatches `ext.filter` to the kit with `JobCtx` wired to kit
cancel; kit grant check at render entry and on a stage hit, independent of `jobs::RENDER_AUTHORIZATION`.
Check: revoke mid-render → render stops, previous cache stays, state "denied" on the row; re-grant → re-render.
Mock miss: trusted UI renders install no gate (`jobs.rs:74-79`); a gated-session test passes while the canvas
path ignores revocation.

**P6 · Lifecycle wiring (adapter glue).** An `admit` hook (`hooks.rs:62`) refuses `ext.filter` for a disabled,
denied or missing entry; preference folder (`install.rs:180`) becomes kit local discovery (install never runs
code); scratch sessions (filter preview, Batch, droplets) use the same grants. Check: Batch over 3 files with the
grant revoked mid-run → files 2–3 report "denied" per input, file 1 written. Mock miss: Batch's scratch
`Session` (`batch_run.rs:410`) is a second admission path.

**P7 · UI (adapter glue).** Generated Filter › Plug-ins entries from offers, kit inspector replacing
`plugin_ui.rs` and the `plugin.run` branches in `filter_dialog.rs:178,2139`, `smart_filter_dialog.rs:116`,
`smart_ui.rs:169`; placement state on each smart filter row; export preflight dialog; legacy notice for
`plugin.run` records. Check: a Lab/16 document shows the entry disabled with the layout reason. Mock miss:
non-English menu paths (`plugin_ui.rs:28-31`, #2540).

**P8 · Removal (native).** Delete `crates/plugins`, `plugin_cmds.rs`, `plugin_ui.rs`, `install.rs:113,180`
entries, `menus/items.rs:529`, `menus/facts.rs:257`, `docs/plugins.md`; workspace `Cargo.toml`. Check: open a
pre-P8 document holding a `plugin.run` smart filter → saved look kept through Image Size, notice shown, no guest
runs. Mock miss: CLI and MCP transports list commands from the registry (`docs/control-protocol.md`).

**P9 · Held results (native).** `jobs.rs` outcome, `Session.held`, `ext.adopt`/`ext.discard`, review panel.
Check: §5 with a deterministic fake generator: three unequal candidates shown after teardown; adopt #2 → one
undo step, mask = coverage; second adopt refused; save, reopen without package → same pixels. Mock miss: a test
that calls the apply closure directly skips `finish`'s immediate apply (`jobs.rs:2338-2346`).

**P10 · Later kinds.** Generators on P9; tools (PC-G5), formats (PC-G6), automation (PC-G7).

## 9. What PhotoCraft cannot host, or only partly

Each item: id · original claim · first failing step · cause class · remedy · phase · deciding test · remaining
loss.

- **PC-G1** · plug-ins run in the web build · load: Wasmtime has no browser target [I] · external dependency ·
  a kit interpreter tier for the web, or the owner accepts the loss · owner decision before P8 · the same Invert
  entry gives equal pixels on desktop and web · web plug-ins if declined (a RULES 2 regression).
- **PC-G2** · install never runs code · `Plugin::load` calls the guest (`runtime.rs:216-224`) · SDK operation ·
  static manifest in the package · P6 · install a package whose start function traps; install succeeds, nothing
  runs · none after P8.
- **PC-G3** · a live filter survives a PSD round trip · `item_for_filter` has no PSD form
  (`smart_map/export.rs:325`) · licensing and format · preflight refuse or bake · P7 · export SF-1 to PSD and
  reopen · live editability in PSD.
- **PC-G4** · local generative fill · no legally usable weights or host operators chosen · external dependency ·
  D13c, then P9 · the A1-O3 exit test · everything until D13c.
- **PC-G5** · plug-in tools on canvas · `TOOLS` is static (`shell_commands.rs:98`) · host change · dynamic tool
  slot · P10 · a gesture tool commits one undo step · all tool plug-ins until then.
- **PC-G6** · plug-in file formats · formats live in craft-libs at a pinned rev (`Cargo.toml:29`) · host change,
  shared · a format entry in craft-libs · P10 · import, edit, re-export round trip · format plug-ins until then.
- **PC-G7** · plug-in automation · no grant model per command class · policy and host change · command-class
  grants on `admit` · P10 · a script is denied a file write and the document is untouched · scripted plug-ins.
- **PC-G8** · global operations on very large images · reserve exceeds the guest cap (§7) · hardware · two-pass
  plan, else refusal · P4 · a 16k² histogram-equalize entry runs two-pass or is refused with the bytes it needed ·
  whole-plane algorithms above the cap.
- **PC-G9** · temporal reads on video layers · `plugin_cmds.rs:155` refuses; D13a gives no offer · host change ·
  D13a `LocalFrame` on a stored snapshot · later · the D13a PhotoCraft fixture · video-layer temporal plug-ins.
- **PC-G10** · cloud generation (PC097, PC098) · needs the network · policy · none · — · — · kept blocked.
- **PC-G11** · native 8BF, CEP or UXP plug-ins · native code and another SDK · licensing and policy · none
  (`docs/plugins.md:3-5`) · — · — · permanent.

## 10. The fifteen seam files not read before

All changed between the pins; none changes the plug-in contract, four change adapter obligations.

- **PC-03** `channel_cmds/targeting.rs` (+75/−11): per-command target refusals (`refuses_masks`, Liquify and
  Camera Raw on masks/channels, Hue/Sat and Color Lookup refusals). **Adapter: declare accepted targets.**
- **PC-05** `io/src/lib.rs` (+250/−26): Windows file identity, single-layer PNG keeps alpha, preview ICC and
  the optional full composite capped at 2^26 px (`:1388,1561`). Writers still read the document only.
- **PC-08** `smart_cmds/contents.rs` (+174/−13): Data Sets pixel replacement re-renders filters over new
  contents (`:265-276`); unapplied-filter warnings after Embed All. **New driver consumer (§3).**
- **PC-09** `paint/src/lib.rs` (+12/−2): timed airbrush dabs flag; dab order unchanged.
- **PC-10** `preset_store.rs` (+194/−47): per-tool remembered presets, same-named presets kept. No plug-in effect.
- **PC-11** `actions_cmds.rs` (+372/−35): rejects unknown playback params (`check_playback_params`), embedded
  action indices. **Replay of `ext.filter` must document `$ext` and `accept` keys.**
- **PC-13** `compose/src/render.rs` (+32/−13): 8-bit RGB Darker/Lighter tie rule, native CMYK/Lab paths only when
  the context mode equals the document's. Composite of a cache unchanged.
- **PC-15** `doc/src/lib.rs` (+17/−3): `cache_from_file` (text), `svgz_as_vector`, `psd_rect`. Same additive
  `serde(default)` pattern the rendition field uses.
- **PC-16** `file_cmds/export.rs` (+60/−10): Color Lookup export grid defaults, Layers to Files refuses an empty
  destination. Layer export still per-layer composite. No plug-in effect.
- **PC-20** `color_cmds.rs` (+135/−27): working-space fallback for untagged documents, file-stamped profiles,
  Grayscale-flatten action. **Layout negotiation must take the session's `document_profile`, not the free one.**
- **PC-21** `file_cmds/batch_run.rs` (+600/−196): recursive folders, per-input errors, continue/stop after an
  error, per-file export warnings. Per-input refusal for denied entries fits as is.
- **PC-22** `image_cmds.rs` (+84/−17): whole-canvas work refuses past budget (`check_working_budget`), Auto-Align
  grows the canvas. Same refusal style the reservation should use.
- **PC-24** `doc/src/vector.rs` (+18/−4): polygon fills its box. No plug-in effect.
- **PC-26** `brush_preset_cmds.rs` (+52/−20): rejects unknown move options, keeps duplicate brushes distinct.
  No plug-in effect.
- **PC-27** `compose/src/masks.rs` (+85/−23): over-budget feathered masks built in bands (`:206`). Filter-mask
  mixing for smart filters unaffected.

Unchanged since the old pin: PC-02 `stack_cache.rs`, PC-07, PC-12, PC-14 `runtime.rs`, PC-17, PC-18, PC-19,
PC-23, PC-25, PC-28 (blob IDs equal, `git ls-tree` at both pins).

## 11. Objections to the current candidate

1. **D04 r1 §2, PhotoCraft row.** "A live filter renders through the driver or the export stops." No PhotoCraft
   writer re-renders; all read `SmartObject.cache` (§3). Replace with "qualified rendition or stop".
2. **D01, PhotoCraft failure.** "A missing filter is reported through `unapplied_filters`" is false for
   `plugin.run` (`rendering.rs:695-701`); missing is as quiet as failing, the pass-through is cached under the
   success key (`rendering.rs:644`), and Image Size materialises it (`canvas_geom.rs:400-402`).
3. **D01, "sit behind the same gate".** The gate is an automation `fn` pointer absent on trusted renders
   (`jobs.rs:44-79`); it cannot carry a grant generation. The kit check must be separate and always on.
4. **D13a `Stage`.** PhotoCraft smart filters run on the **placed, document-space** stage (`rendering.rs:607-611`,
   `filter_bounds` `:188-193`), after the placement transform. `BeforePlacement` does not describe it; `Current`
   must be defined per host or a `Placed` stage added. Pixel-length parameters then scale with placement.
5. **D03 M5.** "PhotoCraft already has the native control for a fill job" holds for snapshot, cancel and one
   step, not for review: results apply immediately and the workspace recomputes on Apply (§5). M3 needs P9.
6. **D04 §4 runtime placement.** Options (a)–(c) cover desktop only; PhotoCraft ships plug-ins in its web build
   today (PC-G1). Wasmtime-first without a web tier removes a working capability (RULES 2).

## 12. Residual risks

- [I] `SmartFilter` and `ContentM` have no `deny_unknown_fields`; P3's field is dropped by older readers (fails
  closed by design, but loses qualification on every old-reader resave).
- [I] Smart-object pixel parameters scale with the placement; the old `Unit::Px` preview scaling
  (`plugin_cmds.rs:61-98`) is the only precedent and covers reduced previews, not placement scale.
- [I] Indexed, Duotone and Multichannel layouts: today's plug-ins receive them via `format_code`; which entries
  can honestly accept them is unknown (no fixture exists).
- [O] Stage cache is shared across documents; with `$ext` in params, two documents with the same source,
  placement and pin share stages, which is correct only if the kit's output is a pure function of the ticket.
- No measurement: interpreter throughput on 16k², runner cost, and UI stall under P4 are all unmeasured.
