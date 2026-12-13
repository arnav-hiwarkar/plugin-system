# RV2 · Revision 2 of the EffectCraft, FilmCraft and AniCraft app plans

Ledger Q22. Run 13 December 2026, 14:04–14:20 UTC (`date -u`), claude-opus-5-5. Paper only: no build, test or app
run. Edited only `apps/effectcraft.md`, `apps/filmcraft.md` and `apps/anicraft.md`, plus this file. Scratch:
`~/.cache/rv2-1213/`. Pins: EffectCraft `c365cc90aa69`, FilmCraft `05825bc05f5a`, AniCraft `3466648aa806` (the
workspace checkout's HEAD on branch `plugin-system`, equal to the plan's pin, 0 commits apart).

The lead installed the A1 joins (`5335e49`) while this pass ran. The FilmCraft and AniCraft plans cite the installed
`plan/joins/{filmcraft,anicraft}.tsv`. Their status counts equal the A1 drafts read first. The working copy of
`plan/joins/filmcraft.tsv` had a 2-line uncommitted change from another agent at 14:16; the eight rows RV2 relies on
read the same in both.

## Decision-changing observation: triggered

| App | Plan claim before RV2 (100 cases) | After RV2 (installed join) | Change in buildable |
|---|---|---|---|
| EffectCraft | 89 attachable (L1 39, L2 49, L3 1), Partial 10, Blocked 1 | 41 buildable, 54 with a stated loss, 5 blocked (`joins/effectcraft.tsv`, F1) | −48 rows, −53.9% |
| FilmCraft | 85 attachable (L1 41, L2 42, L3 2), Partial 15, Blocked 0 | 42 buildable, 44 with a stated loss, 13 blocked, 1 host-only | −43 rows, −50.6% |
| AniCraft | 90 attachable (L1 1, L2 88, L3 1), Partial 9, Blocked 1 | 35 buildable, 63 with a stated loss, 2 blocked | −55 rows, −61.1% |

Caveat for all three: the old count used each app's redesign inventory (EC, FC, AC ids); the joins use the
product studies (AE, PR and the corrected AC set). The lists overlap but are not the same 100. The old count credited
a target level, not a behaviour with a null outcome, and EffectCraft's credited the withheld `scene@1` and
`geometry@1`. The checked product rows move much less: EffectCraft 16 → 16 of 56, FilmCraft 8 → 5 of 30,
AniCraft 5 → 4 of 10.

**Proposed note for plan/README.md (for the lead; RV2 may not edit it).** Under "Per-host changes, order and parallel
work", after the Order bullet: "RV2 recount: the first proof does not change, because the coverage glow is a `paper`
join row in both hosts. What it proves does: EffectCraft's 100-case claim fell from 89 attachable to 41 buildable
with a null outcome, FilmCraft's from 85 to 42 and AniCraft's from 90 to 35. Cite join counts, not adapter levels,
for coverage." RV2 found no reason to reorder: the writer path (N2, gates E0–F5) uses rows that stay buildable, and
the largest EffectCraft loss (scene and geometry inputs, X39) is outside it.

## EffectCraft

### Offers against kinds.md

| Row | Verdict | Reason |
|---|---|---|
| Hosted kinds in §2.1 | Confirmed | Match the EC column of kinds.md §6 and §2.13, including `asset.mesh` and `asset.font` |
| `scene@1` on `raster.effect`, `raster.generator` | **Refused** (was L1) | Withheld, `sdk.md:421`; X39. Moved to "Not offered" with the native sources a later offer would use |
| `geometry@1` on raster and vector kinds | **Refused** (was L1) | Withheld, `sdk.md:420`. Same treatment |
| `view3d@1` on `ui.overlay` | Narrowed | Projection only, no handles or picks (X-103). Other `view3d@1` slots confirmed, including `ui.page` in `workspace` (follow-up from ui.md) |
| The other 18 extension rows | Confirmed | Each is in kinds.md §3.2 with EC as a host and a defined SDK marker |
| Not offered list | Confirmed | Unchanged apart from the two withheld rows |

Hard counterexample check: after RV2 no "Extension offers" row in the three plans names `scene@1`, `geometry@1`,
`reactor@1`, `rays@1` or `scripts@1`.

### Other edits

- §4 plan inputs: "Mask or paths" became a raster `Coverage::Mask` row; "Camera and lights" is refused at binding;
  "Meshes" is the entry's own `asset.mesh` or placement blob (`kinds.md:434`, `sdk.md:939`), no other layer's mesh.
- §8 rows EC004, EC031, EC041, EC042, EC043, EC053, EC054 lose `scene@1` and `geometry@1` and say so. EC004 follows
  a keyed flare centre, not a scene light. EC043 uses alpha or a raster mask, not path order.
- EC059 (X-071, follow-up "own-placement access"): the Job reads the bound clip with `cx.media().frames(&input,
  range)` under `common::OwnFrames` and writes the profile with `tx.set_placement_data` under `common::OwnData`;
  no `media.read`, no other layer.
- §7: two new obligation rows (placement editor; withheld inputs). Three cited carriers corrected (below). X7 stated
  beside the L3 table: S2's desktop L2 is about 2,260 lines against `adapter.lines` (2,500).
- §9: an "Order against the plan" paragraph (N2 gates E0–E8, Base resolved but no kit in the lock, clean kit has
  only `ext-core` and `ext-store`, X46, X7). Package 6 drops `scene@1` and adds a refusal check.
- §10: risk 11, coverage claims.

### Recount

100 cases: as in the table above. Join rows: 41 `paper` (no `missing:`, no withheld extension), 54 `partial`
(45 with a `missing:` operation, 9 conditional: AE013–015, 037, 059, 064, 084, 096, 097), 5 `blocked` (AE083
user programs; AE088, AE089, AE091 network; AE098 guest processes). 74 `missing:` uses in 50 rows. Fourteen rows
need a withheld `scene@1` or `geometry@1` read (AE001, AE002, AE016–AE024, AE026–AE028), 12 of them camera or light.

Checked product rows: no row moved. RV2 mapped each of the 16 buildable rows to the join: 14 are `paper` (P08 AE003,
P10 AE029, P12 AE039, P16 AE009, P19 AE025, P20 AE011, P23 AE008, P24 AE034, P25 AE049; session 5 AE057, 6
AE058, 7 AE060, 12 AE062, 26 AE074). P15 (Keylight comparison) and P22 (Cryptomatte) have no join row; they stay
buildable on `outputs@1` and `IdMatte` (D80) but have no null outcome. Six join rows are `paper` while the product
keeps a stated loss (AE055, AE061, AE063, AE071, AE093, AE095): the join covers one sampled workflow, the product
row the whole product. Under X1's narrow first SDK only P10 and P24 look shippable first (hypothesis).

### CONTRADICTIONS.md rows

| Row | State |
|---|---|
| X-041 (`asset.model` as 3D models) | Already fixed; §2.1 has `asset.model` as weights and `asset.mesh` for 3D. Confirmed |
| X-062 (`ui.page` workspace) | Already fixed. Confirmed |
| X-063 (Sound plan input) | Already fixed by `sound@1`. Confirmed |
| X-071 (own frames, EC059) | Fixed in the EC059 row |
| X-103 (passive overlay) | §5 already correct; `view3d@1` on `ui.overlay` narrowed |

### Follow-ups

Applied: EC059 own-placement access; extension offer list; `asset.mesh` and `asset.font` rows (present); local
`asset.source` at L2 (present); `ui.page` in `workspace` (present); `view3d@1` in pages (present); placement-editor
seam (new §7 row); schema to native carriers, proposed commands, editable queue settings against frozen runs and
per-output receipts (present in §3.2, §3.4, §3.5, confirmed).
Left: none for EffectCraft.

## FilmCraft

### Offers against kinds.md

| Row | Verdict | Reason |
|---|---|---|
| Hosted kinds in §2.1 | Confirmed | Match the FC column of kinds.md §6 and §2.13, including `asset.font`; `asset.mesh` not offered |
| `geometry@1` "Withhold … pending typed inputs" at L1 | **Refused** | A conditional row breaks D95; the extension is withheld (`sdk.md:420`). Moved to "Not offered" |
| "These are targets. Offer only qualified pairs" | Removed | Conditional wording (D95). Replaced by: offered as listed; a slot without a mandatory route on a target is left out of that target's offer file |
| `aux-channels@1`, `scene@1` not offered | Confirmed | kinds.md removed FC (X-052) |
| Image clipboard (follow-up "behind host offer") | Refused, kept | `permissions.md` §`clipboard` and `sdk.md` define plain text only; an image format offer would have no shared contract |
| The other 19 extension rows | Confirmed | FC is a host in kinds.md §3.2 for each |

### Other edits

- §7: X7 stated, about 2,515 lines at desktop L2, 15 over `adapter.lines`; move the "From EffectCraft" helpers into
  the kit or craft-libs before L2, and an adapter over the limit does not land. Two new obligation rows (placement
  editor; withheld inputs). The offer carrier marked "new adapter module, not at the pin"; `F/project_folder` noted
  as a directory.
- §8 rewritten count and FC009 reveal tied to the destination its `Receipt` names.
- §9: "Order against the plan" paragraph for F0–F5 (baked-only MOV can pass while effects are dropped, the FC CLI
  flattens over black and its EXR writer takes byte RGBA, X46, X7).

### Recount

100 cases: 42 `paper`, 44 `partial` (34 with `missing:`, 10 conditional: PR001, 014, 026, 046, 055, 056, 077,
079, 081, 084), 1 host-only (PR007 image clipboard), 13 blocked (PR083, PR087 qualified decoders; PR089–093,
PR095–100 network or cloud, D67). 107 `missing:` uses in 50 rows (`grep -o`, `grep -c`).

Checked product rows: 8 / 20 / 2 → 5 / 23 / 2.

| Row | Old | New | Reason |
|---|---|---|---|
| P05 Looks (FC056) | Buildable | Loss | Same product as EffectCraft P09: D119 excludes a guest tap of a private draft, so no scopes over an unpublished grade (F1 AE032 `missing:draft-statistic`). The FC join row PR035 is `paper` for its sampled workflow only |
| P11 Beauty Box | Buildable | Loss | PR042 `missing:qualified-automatic-skin-estimator` |
| P12 Mercalli (FC047) | Buildable | Loss | PR044 `missing:certified-crop-over-revised-rolling-shutter-coverage` |

Stay buildable on a `paper` row: P02 PR031, P04 PR034, P06 PR041, P08 PR036 (PR037, PR071), P09 PR038. P06 keeps
a different verdict from EffectCraft P13 (EffectCraft's loss is the 8K nine-frame case); flagged, not changed.

### CONTRADICTIONS.md rows

X-027 and X-028 (progress and missing side) already follow the shared rule in §4 "Transition admission": progress
0 on the first frame and never 1 inside the span; a missing side only when declared empty. X-052, X-071 (§4 Job
under `common::OwnFrames`), X-077 (plain-text clipboard only; reveal on a receipt), X-103 (§5) and X-105 (FC088 DSP
inside the instance) were already fixed. Confirmed; no further change.

### Follow-ups

Applied: image clipboard behind a host offer (refused, no shared contract); folder reveal tied to the receipt;
placement-editor seam; extension offer list (present); `asset.font` (present); local `asset.source` at L2
(present). Left: none.

## AniCraft

### Offers against kinds.md

| Row | Verdict | Reason |
|---|---|---|
| Hosted kinds | Confirmed | Match the AC column of kinds.md §6 and §2.13 |
| `asset.font` at L0 | **Offered beyond kinds.md** | kinds.md §2.13 lists no AC host; the follow-up lists AC. Seam: `crates/text/src/lib.rs:466,527` `Fonts`, `families`. kinds.md's `asset.font` host list needs AC |
| `anim@1`, `layers@1`, `temporal@1`, `feedback@1` | Confirmed at L1 | AC is a host in kinds.md §3.2. `layers@1` on `raster.blend` too (a raster kind) |
| `preview@1`, `batch@1` | Confirmed at L2 | All 22 hosts |
| `inference@1` | Confirmed at L2, desktop offer file only | Session calls on `job` and `command`; no plan node (no qualified raster model route). Per-target offer files (D105), so not conditional |
| `show@1` on `element.widget` | Confirmed at L3 | kinds.md "AC where offered"; Test Movie audiences |
| `geometry@1` "Withhold … Preserve core shape inputs" | **Refused** | Conditional row; withheld (`sdk.md:420`) |
| `interact@1` | Not offered | kinds.md lists no AC host; handles are `tool.pointer` (X-103) |

### Other edits

- §2 split into §2.1 Kinds and §2.2 Extension offers, with offer files (D105) and the not-offered list with reasons.
- X-103: §5 and the AC004 row now put editable joints on `tool.pointer`; `ui.overlay` is passive.
- §7: adapter estimate with A1's numbers (shared L3 2,180; unshared L2 2,175 and L3 2,515, over the limit), a new
  "Where the revision 2 obligations land" table of 24 rows.
- §8: rewritten 100-case count, "Checked product rows after revision 2" with before and after, "Recommended
  inventory additions" from GAPS §6.
- §9: ten ordered work packages, each with a proof, and the EffectCraft reuse list.
- §10: risk 7.

### Recount

100 cases over the corrected product set (AC001, AC045–AC095 and AC101–AC152; Flanimate modules folded into AC001;
AC044, AC062, AC087, AC093, AC096–AC100 and AC113 left out): 35 `paper`, 63 `partial` (48 with `missing:`, 15
conditional), 2 blocked (AC115 script execution; AC118 network). 51 `missing:` uses in 50 rows.

Checked product rows: 5 / 5 / 0 → 4 / 6 / 0.

| Row | Old | New | Reason |
|---|---|---|---|
| A3 Shortcuts | Buildable | Loss | AC050 Tween 2 Keys needs `missing:exposure.bake`; no shared chapter or AniCraft §3 defines it |

A1, A5, A6 and A7 stay buildable. A1 rests on AC001, conditional in the join with no missing operation. A6 has no
join row, so no null outcome. AC066 is `paper` in the join while the plan and GAPS treat dialogue mapping as
unconfirmed: RV2 keeps A4 a loss and flags AC066 for the meaning review.

### CONTRADICTIONS.md rows

X-103 (`anicraft.md`:257, editable points on `ui.overlay`): fixed. The "AniCraft §8 against §4; hook state against
player bindings" row is "Not confirmed" by its reviewer; no change.

### Follow-ups

Applied: extension offer list; `asset.font` for AC; local `asset.source` at L2 (present, Library packs). Left: none.

## Falsifiable test: modules and types named as carrying an obligation

Each resolved with `git --no-lazy-fetch show <pin>:<path>` and a grep for the symbol. Line is where the symbol was
found. All pass after three corrections in EffectCraft.

**Corrections made.** `MaskModel` and `ObjectTracker` are at `crates/segment/src/lib.rs:44,108`, not in
`E/analysis/models.rs` (whose type at :51 is `Models`). `StableIds` exists at no pin; the plan now says a new
persisted key generation. `crates/plugin-adapter` exists at no pin; the plans now say a new adapter module. In
FilmCraft, `F/project_folder` is a directory, not a `.rs` file. `crates/ui-egui/src/panels/effect_controls/mod.rs`
does not exist; the FilmCraft row cites `effect_controls.rs`.

EffectCraft at `c365cc90aa69` (P project, E engine, R render, U ui-egui, K keyframe, X export, G gpu, F effects):

| Path:line | Symbol |
|---|---|
| E/cmd/query.rs:164,224 | `layer.tree`, `comp.info` in `specs` |
| P/props.rs:60 | `Property` |
| K/lib.rs:24,44,67 | `Interp`, `Ease`, `Keyframe` |
| E/background/jobs.rs:25,120,326 | `TaskCtl`, `spawn_task`, `collapse_undo` |
| R/reads.rs:18 | `FileStamp` |
| R/memory.rs:3 | `Accountant` |
| E/footage/media_browser.rs:22,150 | `Browser`, `list` |
| E/output_guard.rs:133 | `OutputGuard` |
| R/disk_cache.rs:181 | `DiskIndex` |
| E/analysis/models.rs:51 | `Models` |
| crates/segment/src/lib.rs:44,108 | `MaskModel`, `ObjectTracker` |
| P/settings.rs:275 | `Marker` |
| P/essential.rs:5,31,736 | `EssentialGraphics`, `EgControl`, `with_overrides` |
| P/render_queue.rs:1560 | `RenderQueueItem` |
| E/render_queue.rs:90,110,181,698,854 | `ExportResult`, `Exporter`, `ItemUpdate`, `start_render`, `poll_render` |
| crates/model/src/lib.rs:320,534 | `Mesh`, `Model` |
| R/fx_host.rs:35,100,112 | `comp_scene`, `audio`, `self_at` |
| R/pipeline.rs:1469 | `masked_source` |
| F/lib.rs:741 | `registry` |
| R/cache.rs:778 | `input_key` |
| E/session/edit.rs:52 | `edit_inner` |
| E/session/render.rs:110 | `comp_frame` call |
| E/fonts.rs:3 | `text_families` |
| U/panels/effect_controls/panel.rs:161 | `effect_editor` |
| U/panels/effect_controls/viewer.rs:326 | handle drag `interact` |
| U/panels/viewer/tools.rs:32 | `drag_axes` |
| E/cmd/model3d.rs:426 | `specs` |

Files present without a named symbol: E/cmd/key_transform.rs, E/analysis/job.rs, E/cmd/file.rs, E/system/storage.rs,
E/analysis/frames_key.rs, P/layer.rs, E/cmd/relink.rs, E/footage/footage_reload.rs, E/footage/availability.rs,
crates/expr/src/{lib,rewrite,sample}.rs, U/expression_diagnostics.rs, K/{value,text_doc}.rs, E/cmd/{markers,puppet,
anim_presets,edit,project_items,render_queue,frame_export,time}.rs, X/{pipeline,encode}.rs, P/footage.rs,
U/panels/dialogs.rs, U/frames.rs, R/three_d/{camera,light}.rs, R/masks.rs, crates/raster/src/{lib,channels3d}.rs,
U/panels/viewer_overlays.rs, R/frames.rs, G/{context,effects}.rs, F/util.rs, U/header.rs.

FilmCraft at `05825bc05f5a` (P project, D edit, E engine, F format, R render, G gpu, U ui-egui, X export, M media):

| Path:line | Symbol |
|---|---|
| E/lib.rs:716,830,1283 | `Job`, `pump_jobs`, `edit_group` |
| R/vfx.rs:44,49 | `FxEnv`, `source_frame` |
| P/item.rs:88,112 | `MediaIdentity`, `FileStamp` |
| M/cache.rs:23 | `FrameCache` |
| M/reader.rs:3,315 | `ByteReader`, `read_range` |
| R/lib.rs:792 | `render_clip` |
| E/export_tools.rs:718,798 | `QueueItem`, `pump_queue` |

Files present: E/commands.rs, P/track.rs, E/keyframe_move.rs, D/lib.rs, P/effect.rs, F/project_folder/, E/stabilizer.rs,
E/{relink,slip,trim,media_watch,media_browser,transcript_cache,previews,speech_models,marker_edit,presets,keyboard,
sync,graphics,graphic_templates,paste_media}.rs, P/{keyframe,source}.rs, X/{registry,pipeline,audio_out,mkv_out,
mxf_out,output,run}.rs, M/lib.rs, R/{audio,mask,effects,mixer}.rs, R/vfx/temporal.rs, apps/filmcraft-web/src/host.rs,
U/panels/{export_mode,scopes,monitor,menus,transform_handles,effect_controls}.rs, U/panels/effect_controls/{properties,
values}.rs, U/panels/graphics/overlay.rs, U/frames.rs, U/menus.rs, G/lib.rs, crates/text/src/fonts.rs.

AniCraft at `3466648aa806` (D doc, E engine, R render, `src/` at the root):

| Path:line | Symbol |
|---|---|
| D/lib.rs:568,580,588,1298,1679,2056 | `local_frame`, `Symbol`, `Layer`, `Keyframe`, `Timeline`, `DocumentFile` |
| D/eval.rs:358 | `evaluate_shown` |
| D/easing.rs:151 | `Easing` |
| D/sound.rs:325 | `FrameSound` |
| D/player.rs:179,291 | `PlayerState`, `Event` |
| E/lib.rs:147,819 | `CommandSpec`, `execute_command` |
| E/history.rs:26,130 | `Snapshot`, `History` |
| E/format.rs:27 | `version_for` |
| E/render_service.rs:382,738 | `frame_key`, `RenderService` |
| E/cmds_file.rs:223,374 | `import`, `render_png_noting` |
| E/anim.rs:342 | `export` |
| R/lib.rs:470 | `filtered_runs` |
| E/cmds_audio_keys.rs:740,768 | `lip_sync`, analysis |
| E/cmds_ease.rs:69 | `ease_target` |
| E/cmds_layer.rs:162 | `set_properties` |
| E/cmds_timeline.rs:655 | `move_across_layers` |
| E/cmds_symbol_frames.rs:68 | `frames` |
| E/cmds_bone.rs:547 | `edit_pose` |
| E/publish.rs:428,509 | `Publisher`, `run_all` |
| E/plugin_export.rs:87 | `Job` |
| E/player.rs:251 | `step` |
| crates/text/src/lib.rs:466,527 | `Fonts`, `families` |
| crates/plugins/src/manifest.rs:17 | manifest kinds |
| src/autosave.rs:184 | `write_now` |
| src/frame_picker.rs:74 | `FramePicker` |
| src/stage.rs:1919 | `snap_draw` |
| src/panels.rs:840 | `properties` |
| src/plugins_ui.rs:156 | `control` |
| src/library.rs:458 | `toolbar` |

Files present: src/dialogs.rs, src/plugin_export_ui.rs, crates/audio/src/mix.rs.

## New names, and things other chapters must change

- No new SDK names. New plan wording only: "placement editor" obligation row in all three plans.
- kinds.md §2.13: add AC to the `asset.font` hosts (AniCraft offers it at L0).
- kinds.md §3.2 (unverified that it is needed): `view3d@1` on `ui.overlay` should say projection only, as X-103 requires.
- plan/README.md: the proposed recount note above.
- `app.anicraft` operations the A1 join marks missing (`exposure.selection`, `movie.decode`, `symbol.wrap`,
  `symbol.expand`, `instance.relink`, `exposure.bake` and others): AniCraft §3 should define the ones it wants
  before those rows can move.

## What RV2 could not verify

- Meaning of the join rows: RV2 used statuses and `missing:` tokens, not an independent meaning review (X45). The
  FilmCraft and AniCraft joins have none yet.
- The product-row to join-row mapping is by product name; P15 and P22 (EffectCraft) and A6 (AniCraft) have no
  join row.
- Line numbers cited in the plans beyond those in the tables above were spot-checked (about 30), not all.
- Adapter sizes (X7, A1) are paper arithmetic.
- Line length: my new prose is wrapped at 120 columns; many older lines in all three files exceed it and were left.
