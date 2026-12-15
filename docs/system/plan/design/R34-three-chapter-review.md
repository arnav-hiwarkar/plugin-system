# R34 · Review of the footage, PhotoCraft surface and receipts chapters

> **Integrator note (Fable, 15 December 2026).** Task R34, returned by 08:12 UTC. Independent review of
> [D34](D34-cross-editor-footage.md), [D30](D30-photocraft-surface.md) and [D33](D33-receipts-and-long-tail.md). All
> three: revise. A receipt can be valid while the pixels are stale. **Delivered, not accepted.** Findings are tracked
> in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R34 · pins checked by command before reading: plugins-effectcraft `212e73e0a0af`,
plugins-filmcraft `9a5b06ca4b9f`, plugins-photocraft `f488dbacd4bb`; craft-libs `842aedc3b7fd` and `9ed0b22e4e41`
read offline from the plugins-craft-libs mirror; committed design at `design/three-editor/medium-ed2af48`
(D21, D23, D04, cases.tsv). Opus Medium independent review; source reading only. I wrote no part of D34, D30 or
D33. Nothing was built or run. Drafts are cited as `w4/<name>` by section; reviews as R08b, R19c, R38.

Labels: **(count)** counted by me in the cited text or source, **(arith)** arithmetic on printed inputs. There are
no estimates in this review. Every source line quoted below was read at the pin.

## 0. Answer

- **Citations hold.** 45 sampled (count), 44 exact, 1 moved (D34, `content.rs:286`). D30 and D33 are 15 of 15.
- **D34: 3 of 4 break attempts succeed as written** (count). The rule F1 to F3 covers only a `.pcraft` read
  through craft-doc. An EffectCraft render with a missing plugin reaches FilmCraft with no verdict at all. A
  round trip launders an earlier defect through a fresh PhotoCraft receipt. A policy change, or a proxy made
  before it, is never re-judged, because the verdict is computed only at decode. D19 r2 §4 repairs the third
  and settles the manifest-version conflict in D34's favour, with a floor D34 lacks.
- **D30 promises nothing for 3 of the 4 attempts** (count): it has no plugin adjustment-layer kind, no plugin
  tool, and no importer rule. The census is accurate. Its title and the brief call it a plugin surface, so it
  needs to say plainly what it does not offer and what a user gets instead.
- **D33:** V1 and V2 agree with R08b and R38 but do not name all the native skip routes. V3 to V5 are outside
  what those reviews test. Y1 to Y4 still stand, and Y1 and Y4 each need one extra input. **A receipt can be
  valid while the pixels are stale** (§4.3): the Binding has no package identity, and PhotoCraft's stage key
  stores a pass-through under the filter's own key.

## 1. Citations (every nth anchor, 15 per chapter)

Anchors were listed in order of first appearance and deduplicated. I took every 4th of 57 in D34, every 10th
of 151 in D30, and every 3rd of 43 in D33 (counts). In D33 one pick repeated `encode.rs:170`, so I replaced it
with the next new anchor.

### D34 (14 exact, 1 moved)

| D34 line | Anchor | Result |
|---|---|---|
| 6 | `plugins-filmcraft/crates/media/src/still/pcraft.rs:17-20` | Exact: `rendition`, filter `is_full_composite`, message |
| 47 | `plugins-effectcraft/crates/media/src/pcraft.rs:33-41,56-63,106-113` | Exact: `composite`, `probe`, `decode` |
| 59 | `plugins-effectcraft/crates/media/src/pcraft.rs:117-126` | Exact: `outline`, then `pcraft_layer_rgba` |
| 76 | `plugins-filmcraft/crates/media/src/still.rs:253` | Exact: `pub struct StillSource` |
| 91 | `plugins-photocraft/crates/io/src/smart_map/export.rs:325,364-371` | Exact: "no PSD equivalent", `filter_fx` warning |
| 97 | `plugins-effectcraft/crates/interchange/src/export.rs:253-254` | Exact: `filmcraft_interchange::export` |
| 115 | `plugins-photocraft/crates/io/src/lib.rs:1439` | Exact: 256 px thumbnail |
| 123 | `plugins-photocraft/crates/compose/src/content.rs:286` | **Moved.** `:286` calls `surface()` inside `empty_in`, a tile-emptiness test. The composite read is `content.rs:82`, as D33 and R08b cite |
| 146 | `plugins-filmcraft/crates/media/src/still.rs:253-261` | Exact |
| 155 | `plugins-effectcraft/crates/media/src/pool.rs:1793-1822` | Exact: `decode_still` → `layered::decode` at 1822 |
| 182 | `plugins-effectcraft/crates/media/src/pcraft.rs:36` | Exact: decode error mapped |
| 215 | `plugins-photocraft/crates/io/src/lib.rs:1395-1500` | Exact: `export_stages_with_renderer` span |
| 234 | `plugins-effectcraft/crates/engine/src/settings/prefs/sections.rs:175` | Exact: `nonSequence` default |
| 259 | `plugins-effectcraft/crates/media/src/pcraft.rs:38` | Exact: `find(kind == Composite)` |
| 386 | `plugins-filmcraft/crates/media/src/still/pcraft.rs:18` | Exact |

I also checked the library anchors behind the A6-O1 verdict. `craft-libs@842aedc3b7fd crates/doc/src/pcraft.rs:136`
(TooNew) and `:164` (`full_composite.or(composite)`) are exact. So are `craft-libs@9ed0b22e4e41 pcraft.rs:171`
(`read_with_items(.., true)`) and `lib.rs:207-211` (the flag "records the selected source; image bytes ... not
validated"). The lock anchors `Cargo.lock:1431` (EC) and `:1756` (FC) are the `name` lines. D19 r2 cites the
`source` lines two below. Both are correct.

### D30 (15 exact)

| D30 line | Anchor (all `plugins-photocraft/crates/`) | Result |
|---|---|---|
| 81 | `doc/src/video.rs:63` | Exact: `pub struct Timeline` (fps, duration, playhead) |
| 100 | `doc/src/lib.rs:336` | Exact: `expanded: bool` |
| 115 | `doc/src/lib.rs:798` | Exact: `link_group` |
| 134 | `doc/src/advanced.rs:73` | Exact: `AdvancedBlending` |
| 158 | `engine-core/src/cmd/table/image/adjustments.rs:9` | Exact: `ADJ` table |
| 177 | `engine-core/src/cmd/layer_menu_cmds.rs:1298` | Exact: `layer.layerStyle.globalLight` |
| 202 | `engine-core/src/cmd/type_cmds.rs:1253` | Exact: `type.edit` |
| 216 | `doc/src/vector.rs:171` | Exact: `NamedPath` |
| 232 | `engine-core/src/cmd/channel_cmds.rs:195` | Exact: Quick Mask spec |
| 249 | `engine-core/src/cmd/frame_cmds.rs:735` | Exact: `layer.frame.set` |
| 266 | `engine-core/src/cmd/image_cmds.rs:1724` | Exact: `image.imageSize` |
| 288 | `engine-vector/src/cmd/comps_cmds.rs:604` | Exact: `layerComp.new` |
| 301 | `engine-core/src/cmd/video_cmds.rs:931` | Exact: `insertBlankFrame` |
| 320 | `engine-core/src/presets/tools.rs:552` | Exact: `tool.presets.new` |
| 483 | `engine-core/src/registry.rs:16` | Exact: `CommandSpec`, fields as listed |

I rechecked the census arithmetic in D30 §3.15. W 13, C 3, H/P 8, U 10 and H/N 47 sum to 81. The 26 rows that
are "readable but not writable" match the listed ids (all counts). One internal slip: S34 names a `bind_mask`
write, but `bind_mask` is not in the §2 image write list.

### D33 (15 exact)

| D33 line | Anchor | Result |
|---|---|---|
| 61 | `plugins-effectcraft/crates/export/src/encode.rs:170` | Exact: `encode_yuv420`; slices at :172, call at :174 |
| 69 | `plugins-filmcraft/crates/export/src/encoders.rs:555` | Exact: new encoder, `ready: Default::default()` |
| 74 | `plugins-photocraft/crates/io/src/lib.rs:1447` | Exact: full composite |
| 76 | `plugins-photocraft/crates/format/src/store.rs:115` | Exact: encode failure drops the full composite |
| 78 | `plugins-photocraft/crates/doc/src/lib.rs:882` | Exact: `Smart(s) => s.cache` |
| 225 | `plugins-filmcraft/crates/platform/src/videotoolbox_encode.rs:771` | Exact: null frame context |
| 228 | `plugins-filmcraft/crates/platform/src/nvenc/session.rs:633` | Exact: `inputBuffer` |
| 267 | `plugins-filmcraft/crates/export/src/pipeline.rs:314` | Exact: `limit_rgba8` |
| 279 | `plugins-filmcraft/crates/export/src/encoders.rs:462` | Exact: `try_encode` |
| 351 | `plugins-filmcraft/crates/engine/src/commands.rs:3268` | Exact: `markers.add` |
| 459 | `plugins-effectcraft/crates/render/src/pipeline.rs:914` | Exact: `find(effect)` in `filter_map` drops a miss |
| 466 | `plugins-effectcraft/crates/ui-egui/src/frames.rs:1388` | Exact: `persist_missing` |
| 469 | `plugins-effectcraft/crates/ui-egui/src/control.rs:855` | Exact: `render_frame` |
| 470 | `plugins-effectcraft/crates/engine/src/background/offload.rs:66` | Exact: `WorkerJob` |
| 519 | `plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:320` | Exact: Program canvas controls |

## 2. D34 · four break attempts and the manifest question

"Fresh" means the user gets a current picture. "Refusal" means offline, a slate, or an export stop with a
reason. "Stale" means a wrong picture with no mark.

### 2.1 An EffectCraft comp used in FilmCraft, with a plugin whose package is missing on this machine

Trace. There is no live reader (D34 §1.3). EffectCraft renders a file and FilmCraft reads it as media.
- When the package is missing, the effect is dropped from the render list. `effectcraft_effects::find(effect)`
  misses, and `filter_map` removes the group (`plugins-effectcraft/crates/render/src/pipeline.rs:913-914`). An
  imported missing plug-in "renders nothing" by design (`plugins-effectcraft/crates/aep/src/import/placeholder.rs:2`).
- When the package is present but fails, the slot logs a warning and returns `before`
  (`plugins-effectcraft/crates/effects/src/plugin.rs:725-728`).
- The render-queue path guard `refuse_export` checks only paths
  (`plugins-effectcraft/crates/engine/src/output_guard.rs:873`).
- FilmCraft re-reads the file when its size or mtime changes
  (`plugins-filmcraft/crates/engine/src/media_watch.rs:1-5`) and trusts it.

Result: **stale, unmarked.** F1 to F3 do not apply, because the source is not a `.pcraft`. D34 §4 says only "A
render receipt (D21) would be the carrier". No FilmCraft landing point reads that receipt (§6.2 lists only
`still/pcraft.rs` and the export preflight). The same holds for EffectCraft interchange: the timeline names the
original media, and a rendered intermediate is again an ordinary file. **Break succeeds.**

### 2.2 A PhotoCraft document relinked to a newer save while the editor is open

Two readings, both traced.
- **FilmCraft or EffectCraft footage, PhotoCraft saves again.** EffectCraft re-stamps every 2 s or 10 s
  (`plugins-effectcraft/crates/engine/src/footage/footage_reload.rs:413-416`). FilmCraft re-stamps every 60 s.
  When the new file cannot be opened, FilmCraft "lets go of the source opened from the file before, so the item
  shows the slate" (`plugins-filmcraft/crates/engine/src/media_watch.rs:31-33`).
  - Under F1 a save that cannot vouch has no composite, so FilmCraft shows the slate. That is a **refusal**.
  - A vouched save gives a fresh picture after one interval.
  - Inside the interval both editors serve the previous decode, which was current when saved. D34 §5 states
    this latency.
- **PhotoCraft smart object linked to that `.pcraft`.** A linked child changed on disk is not reloaded until
  the user runs Update Modified Content (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:336`,
  `:349`).
  - A parent saved in that window writes its composite from the old child cache, and F2 vouches for it. The
    `document` digest covers the parent JSON only, not the linked file's bytes.
  - D34 §4 says only "the child's receipt, or the parent marks the smart object unverified".
  - F1 does not count nested placements; D19 r2 F1 adds "including nested and baked sources".

Result: footage gives a fresh picture or a refusal. A nested link gives **an old child under a "current"
receipt**. That is native linked-file behaviour, but the receipt should not call it current. **Partly
succeeds.**

### 2.3 A round trip: FilmCraft sends a frame to PhotoCraft and takes the result back

Trace. No "Edit in" exists at the pins (D34 §1.2). The only PhotoCraft hits in FilmCraft are the still reader
(`plugins-filmcraft/crates/media/src/still/pcraft.rs:19`). The real route is:
1. FilmCraft Export Frame writes a still (R38 §3 route 8, `plugins-filmcraft/crates/engine/src/keyboard.rs:624`,
   which is not a sink).
2. PhotoCraft opens it, applies a plugin, and saves `.pcraft` with the full composite on.
3. FilmCraft imports the `.pcraft`.

Suppose leg 1 lost a FilmCraft plugin effect, through the GPU fallback
(`plugins-filmcraft/crates/export/src/pipeline.rs:318-320`) or a skipped effect. PhotoCraft has no way to know.
F1 asks only about PhotoCraft placements, so F2 vouches for the result, and FilmCraft reads it as **current**.
The receipt launders the upstream defect. D33 S11 and Y1 design "Edit in" as a host round trip, but D34 neither
cites nor constrains it. **Break succeeds.** The fix is to carry the source's verdict into the return. Y1 owns
this.

### 2.4 A proxy or cached render of sibling footage, made before the plugin changed

Trace.
- FilmCraft uses a proxy unless it is stale by FileRecord (`plugins-filmcraft/crates/engine/src/media_pool.rs:317-321`).
  A proxy attached by an older build "records nothing it was made from, and is never stale"
  (`plugins-filmcraft/crates/project/src/item.rs:239-243`).
- EffectCraft disk-cache entries are valid while the native stamp is unchanged
  (`plugins-effectcraft/crates/render/src/disk_cache/entry_files.rs:161-168`).
- D34 §6.2 computes the verdict "at decode", and its Current rule includes "no listed package is denied by
  current policy".

Now suppose the package is later denied or replaced, and the `.pcraft` is not resaved:
- The file stamp does not change, so no decode runs.
- The FilmCraft `StillSource` keeps serving, and so do proxies (whose landing D34 never lists), the EffectCraft
  LRU, the layer cache and the disk cache.
- FilmCraft export reads the original only through the cached pool source.

D34 §2.4 (W2-F2) admits that FilmCraft "cannot know" about build B. Result: **stale, unmarked, in viewer and
cache-fed export.** **Break succeeds** against D34 as written. D19 r2 §4 F2 adds "Revalidate on final use even
with unchanged file stamp. Recheck proxies", which closes the export arm but not old-build proxies in the viewer.

### 2.5 Manifest version: D34 F3 against D08 r2

- D08 r2 keeps manifest 1, with `$ext` and an epoch (w4/D08 r2 §"O2 to D19 H3", lines 635-636).
- D34 F3 wants manifest 2 "exactly when a Craft placement exists".
- D19 r2 §4 "PC as footage" chooses manifest 2 "on first need, including a bypassed placement", and votes D08 O2
  **R** and D34 F3 **C**: "Floor persists beyond last placement" (w4/D19 r2 §8).
- R19c accepts D19 r2 §4 and traces old PhotoCraft refusing the newer version
  (`craft-libs@a7dccb62a088 crates/pcraft-format/src/migrate.rs:25`).

So the direction is **resolved in favour of manifest 2**, with an amendment D34 lacks. Two things remain open:
1. D34's word "exactly" implies a return to manifest 1 when the last placement is removed. That reopens the old
   resave chain (§3 C). F3 must read "from the first placement on, never lowered".
2. D08 r2 still prints the manifest-1 plan and its epoch. D19 r2 §8 row "D08r2 / R08b, PX1" asks to drop it, but
   no D08 revision 3 exists. Until it does, two delivered chapters disagree. D34 F3 should also state D19 r2's
   cost: pinned EffectCraft loses whole and layered footage of upgraded files (w4/D19 r2 §4).

### 2.6 Smaller defects in D34

- F2 is computed "with each vouched composite write". The full composite is dropped after an encode error
  (`plugins-photocraft/crates/format/src/store.rs:115-118`), and recovery metadata is injected later. If the
  receipt is computed before these, it names a member that is absent or a document slice that changed. D19 r2 F2
  ("Bind actual final member set", regenerate after `store.rs:705`, `:1221`, `:1266`) is the correct text.
- §3 B classifies a file as unknown only for `plugin.run` and `ext.*`. A raw PSD smart filter that is not
  implemented ("Unknown ids ... leave the pixels alone",
  `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:252-256`) also gives an unrendered
  cache. D19 r2 F1 extends the rule to "legacy unknown commands".

## 3. D30 · four break attempts

D30 is a census of what a guest can read and write (§0). I judge it against that. Its §2 and §5.1 are the only
promises.

| Attempt | What the user gets at the pin (source) | What D30 promises | Gap |
|---|---|---|---|
| Adjustment-layer plugin under a layer mask and clipping group, 16 and 32 bit | No plugin adjustment kind exists. `new_adjustment` types 5 native kinds (D30 §2). `plugin.run` needs a pixel layer or a smart object, else "plug-in filters need a pixel layer" (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:155`). On a smart object it becomes a smart filter (`:145-152`), so it changes only that layer, not the layers below. The plugin gets f32 samples plus a depth code of 8, 16 or 32 (`plugins-photocraft/crates/plugins/src/apply.rs:16-33`, `:179`). A guest cannot set `clipped` (S07, G-C) | Nothing for a plugin adjustment layer. S34 offers the smart filter only | The chapter must say there is no adjustment-layer slot for plugins, and that a smart filter on a clipped smart object is the substitute and is not equivalent. Bit depth is handled, but where output is quantized at 16 bit is not stated |
| Plugin tool stroke interrupted by autosave | No plugin tool family exists. Brushes and tool state are H/N (S77, S81). Autosave clones the committed document (`plugins-photocraft/crates/ui-egui/src/prefs/prefs_ui/save.rs:248-252`), so an uncommitted stroke never reaches the snapshot. A guest Tx is one edit | Nothing for tools. G-N exposes preset selection only | No half stroke can land. The risk is elsewhere: the snapshot carries `SmartObject.cache`, including a pass-through, which D34 §2.1 shows is reused on recovery |
| Plugin filter recorded in an action, replayed on a document of another size and colour mode | `plugin.run` is journaled and so recorded (`plugins-photocraft/crates/engine-core/src/actions_record.rs:268-280`). The step holds the plugin id and parameters (`plugin_cmds.rs:118-122`) with no package pin. On replay: a pixel radius does not scale with size. The mode reaches the guest only as `_image.mode` (`apply.rs:179`), and the manifest declares no supported modes, so CMYK or Lab samples reach a plugin written for RGB. A different build under the same id runs silently (R38 S1) | Nothing. S80 is U and G-G "leave out" concerns guest playback only | **Silent wrong result is possible.** D30 should state that a recorded plugin step must pin the package, declare modes in the manifest, and refuse on mismatch |
| Import plugin for a layered format with layers PhotoCraft cannot represent | A guest builds layers with `new_layer`, `group`, 5 adjustment kinds and masks (§2). It cannot write clipping, Blend If, styles, fill layers, vector masks or text (S07, S14, S25, S26, S18, S36). It also cannot keep raw content: S24 (native PSD keeps unsupported adjustments raw, `plugins-photocraft/crates/doc/src/adjust.rs:379`) is U | §5.1 item 7 notes "A layered PSD would flatten silently" for placing. No importer rule | **The importer either approximates silently or must flatten.** D33 §3 requires "explicit refusal with zero ... partial edits" while blocked. D30 must carry that rule for importers, or offer a kept-raw opaque layer |

Summary: 0 of 4 give a wrong picture through a D30 promise, because D30 promises nothing here (count). 2 of 4
(action replay, importer) give silent loss through the native routes the census describes, and D30 does not
flag them.

## 4. D33 · votes, Y1 to Y4, receipts

### 4.1 Five votes against R08b and R38

| Vote | Consistent? | Evidence |
|---|---|---|
| V1 · D26 | **Yes in intent; incomplete.** "No synthetic pass-through ... or final reuse by cache equality" agrees with R08b item 1 (the stage key is not a proof) and R38 §3 way (a). But "(d) ... only where a saved result exists" trusts the saved result, and R08b and D34 §2.1 show a saved result can itself be a pass-through stored under the filter's stage key (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:254-255`, `:643`; `stack_cache.rs:51-58` hashes no package) | Add "a saved result counts only with its package digest and a non-pass-through stamp" |
| V2 · R06 | **Yes, and it adds a route R38 missed.** V2 cites the registry miss at `plugins-effectcraft/crates/render/src/pipeline.rs:914`, a fourth way-(a) route beside R38's three. V2's seven controls do not cover R38 route 1 (`plugin.rs:728`, error returns `before`) or route 2 (EC disk layer cache) | Add both as controls 8 and 9 |
| V3 · D05a | Not tested by R08b or R38. No conflict | — |
| V4 · R13c | Not tested by R08b or R38. No conflict | — |
| V5 · scout rules | Not tested by R08b or R38. No conflict | — |

### 4.2 Y1 to Y4

All four still stand (count 4). None is made moot by a later review.
- **Y1** (object return) must take D34 and §2.3 above as input. The return path is where an upstream defect is
  laundered.
- **Y2** stands. FilmCraft already refreshes growing files (`plugins-filmcraft/crates/engine/src/media_watch.rs:1-4`),
  so Y2 must start from that watcher, not from FileRef alone.
- **Y3** stands and is unaffected.
- **Y4** should take R38 rows 1 and 2 (probe rounds, `plan` as a pick call) as inputs. D38's removals change
  which sessions need a synchronous return.

A5-O1 and A5-O2, the objections D33 keeps open, also stand. Nothing in R38 or R08b closes either.

### 4.3 A route where a receipt is valid and the pixels are stale

**PhotoCraft flat export after the plugin returns.**
1. Render smart object S with filter `plugin.run{id:X}`. Then remove or disable package X.
2. Image Size or any refresh runs. `apply_to_surface` returns `None`
   (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:162-170`).
3. The stage becomes `cur.clone()` (`rendering.rs:254-255`) and is stored under `filter_key`, which hashes the
   command and params only (`stack_cache.rs:51-58`, at `rendering.rs:643`). It is also written to
   `SmartObject.cache`.
4. Reinstall X (same id, any build). Export flat.

The compositor reads `layer.surface()`, which is the cache (`plugins-photocraft/crates/doc/src/lib.rs:882`).
Every D33 §2 predicate then holds:
- The scheduler's `Binding` binds "node identities and exact operation, parameter bits and region mapping",
  which are unchanged.
- `produced == selected` and the views match.
- Under Bytes, `producerBytes == acceptedBytes`.

The receipt is **valid, and the file lacks the filter while the plugin is installed.**
- D21 §4 "Limits" admits a receipt cannot prove "entitlement to reuse".
- D33's "Check cache hits ... against ... live authority" checks grants, not build or availability.
- "Never derive expected identity from a ready hit" does not apply, because the cache is document state, not a
  ready entry.

Repair: `Binding.recipe` includes each placement's installed package content digest and its availability
outcome (ran, failed, missing). Any native stage produced by a skip is typed and cannot be sealed (R38 change 1).
The same hole exists in EffectCraft through `pipeline.rs:914` and `plugin.rs:728`.

## 5. Simplicity: what can go without losing a case

I searched cases.tsv (300 rows, count) for footage, round trip, proxy, relink, linked, Edit in, PSD, layered,
batch, action, import and export.

**D34.**
- No case reads a `.pcraft` as footage in EffectCraft or FilmCraft. The closest are PR007 (host-only), PR098
  (blocked), PR102 (paper), AE097 (partial) and PC101 (paper), and each uses rendered files or placed images.
- So **F2 in full** (the `placements` and `caches` maps, and member digests for the preview) can be deferred.
  F1 alone (omit both composites unless vouched), plus F3 with the floor, keeps every case's grade. R19c §5
  reached the same conclusion.
- The EffectCraft **layer-footage `caches` map** can go: refuse layer footage of any smart layer that carries a
  plugin filter. No case needs it.

**D30.**
- **§2.3 M1 `set_frame`**: withdraw it and lose nothing. PC075 and PC076 need G-O anyway.
- **G-U (layer styles) and G-V (shape and path writes)**: no walked case is first-blocked by either. Their only
  cases are samples PC014, PC107 and PC112, and PC014 renders its own pixels. Defer both.
- The **"Sample" column** in §5 is [I] from task text. It can be dropped without changing the top four ranks,
  which rest on walked cases. G-B has 5 walked, G-A 2, G-N 1, G-L 1 (counts).

**D33.**
- §3 (34 long-tail rows) states "No change to the 300 cases", so it can move to LIMITS without loss.
- Of the 28 gaps, 17 are G-P and all are owned by Y7 (count). They collapse into one boundary row.
- The **production Lease tier** in §2 can be deferred, and Bytes kept. Baselines in cases.tsv grade capability
  only, so no case loses a grade.
- V3 to V5 do not belong in a receipts chapter.

## 6. Verdicts

### D34

| Section | Verdict | Exact change or what is missing |
|---|---|---|
| §0 Answers | Revise | Say F1–F3 cover `.pcraft` reads only; renders, round trips and proxies are outside |
| §1 Link map | Accept, fix one anchor | `content.rs:286` → `content.rs:82` for the composite read |
| §2 Stored state | Accept | Add native unknown filters (`rendering.rs:252-256`) to the stale list |
| §3 Versions | Revise | Case C: the floor never lowers; cite D19 r2 §4 |
| §4 Reverse links | Revise | EC render → FC: name the missing-package skip (`pipeline.rs:914`) and the carrier, or state it is out of scope |
| §5 Watching | Accept | |
| §6.1 F1–F3 | Revise | F1 "including nested and baked sources and unknown native commands". F2 computed over the final member set after `store.rs:115-118`. F3 "from first placement, never lowered" |
| §6.2 Verdicts | Revise | Re-judge on final use and on a policy change, not only at decode. Add proxy landing at `plugins-filmcraft/crates/engine/src/media_pool.rs:317` |
| §6.4 Wrong implementations | Accept | Add fixture 5: policy denies a package and the file is unchanged; export must refuse |
| §7 Fixtures | Accept | |
| §8 A6-O1 | Accept | |
| §9 Open items | Revise | Add the round trip (§2.3) and the linked-child receipt (§2.2) |

Three required changes:
1. **State the scope and close it.** F1–F3 apply to every cross-editor delivery. A rendered intermediate from
   EffectCraft carries the D21 receipt, and FilmCraft treats a render without one as unknown at export. Fixture:
   §2.1 with the package missing must refuse at FilmCraft export.
2. **Re-judge at use, not at decode.** Every cache, proxy and pool source re-checks the receipt and current policy
   before final use (D19 r2 F2 wording). Fixture: §2.4 with the file unchanged and the package denied must refuse;
   an old-build proxy must show marked.
3. **Adopt D19 r2's F1 to F3 text verbatim and retire the manifest-1 plan in D08.** F3 becomes "first placement
   on, never lowered". F2 is computed on the final member set. Nested children count. Owner: the D08 r3 author.

### D30

| Section | Verdict | Exact change or what is missing |
|---|---|---|
| §0 Answer | Revise | Add one line: no plugin adjustment-layer kind, no plugin tool, no importer rule are offered |
| §1–§2 SDK offer | Revise | Add `bind_mask` to the write list or drop it from S34 |
| §2.3 M1–M4 | Accept | Withdraw M1 now |
| §3 Census | Accept | |
| §4 Demand | Accept | |
| §5 Ranking | Accept with change | Defer G-U, G-V; drop the [I] Sample column from the ranking |
| §5.1 Additions | Revise | G-P: an importer and a place op must refuse or keep raw, never flatten silently |
| §6 Native commands | Accept | |
| §7 Register | Revise | Add recorded `plugin.run` steps to L-015 |

Three required changes:
1. **Say what is not offered.** Add a §2.4 "Not offered" covering a plugin adjustment-layer kind, plugin tools,
   and importers that preserve unrepresentable content. Name the substitute (a smart filter on a smart object)
   and how it differs (it affects only its own layer).
2. **Recorded plugin steps.** A `plugin.run` journal entry records the package content digest. The manifest
   declares supported modes and depths. Replay refuses on a digest or mode mismatch. Fixture: record on RGB/8 at
   512², replay on CMYK/16 at 2048² with another build under the same id; it must refuse with a reason.
3. **An importer rule.** A guest importer either writes every source layer exactly or refuses with zero document
   change. A kept-raw opaque layer (S24 shape) is a typed op if offered. Fixture: a file with a clipped Vibrance
   layer must refuse or round-trip, never flatten.

### D33

| Section | Verdict | Exact change or what is missing |
|---|---|---|
| §1 D23 disposition | Accept | |
| §2 Amendment sheet | Revise | `Binding.recipe` includes the package content digest and availability outcome per placement; native skip paths cannot seal |
| §2 Evidence policy | Revise | Defer the production Lease tier until A5-O1 closes |
| §3 Long tail | Accept, move | To LIMITS; collapse the 17 G-P rows under Y7 |
| §4 V1 | Accept with change | A saved result counts only with its package digest and a non-pass-through stamp |
| §4 V2 | Accept with change | Add `plugin.rs:728` and the EC disk layer cache as controls |
| §4 V3–V5 | Accept | Move out of this chapter |
| §5 Y1–Y4 | Accept with change | Y1 takes D34 and the round trip; Y4 takes R38 rows 1–2 |

Three required changes:
1. **Close the §4.3 route.** Bind the package content digest and the ran, failed or missing outcome per placement
   into the Binding. Make native skips (`plugin_cmds.rs:162-170`, `rendering.rs:254-255`, EC `plugin.rs:728`,
   EC `pipeline.rs:914`, FC `pipeline.rs:319`) typed failures that cannot seal. Fixture: §4.3 steps 1–4 must
   refuse, or re-render on export.
2. **Amend V1 and V2** as in the table.
3. **Split the chapter.** Keep receipts (§1–§2) and Y1–Y4. Move §3 and V3–V5 out. Defer the Lease tier.

## 7. Limits of this review

- I read D34, D30 and D33 in full, and R38 and R19c in full.
- I read R08b §0–§2, D19 r2 §3 PC, §4 and §8, and D08 r2 by search. Of the committed chapters I read D21 §1, §3
  PhotoCraft, §4 and §5, and searched cases.tsv. D04 and D23 were confirmed present and read only where D33 quotes
  them.
- Every break trace is source reading. None ran.
- I did not trace whether disabling a PhotoCraft plugin differs from removing it (D34 §9 item 1).
