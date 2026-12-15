# R19b · Second review of recovery, ids and transfer for the placement record

> **Integrator note (Fable, 15 December 2026).** Task PS2 (Opus 5.5 High, Archbox), written 07:24 UTC. Second review
> of recovery, ids and transfer for [D19](D19-placement-record.md), following [R19](R19-d19-review.md). Checked on
> receipt: no private paths, line lengths, links. Fable read the FilmCraft autosave rotation earlier in this run
> (`plugins-filmcraft/crates/format/src/autosave.rs:144-155`): it deletes by name without reading. Astra answers in
> A8. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task PS2 · pins: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`;
design docs at plugins-home `946c1c9` (D19, D04, D06, D07, D08, LIMITS rows L-002 and L-032); FilmCraft format crate
read at its locked craft-libs `9ed0b22e4e41`, PhotoCraft format limits at `a7dccb62a088`. Independent review, not a lead
position; source reading and arithmetic only. Nothing was built or run. "Arithmetic" marks a number computed from pinned
constants; "estimate" marks a number that depends on an assumption stated beside it.

## 0. Inputs and summary

Inputs matched the brief: the three app HEADs above, clean trees; `946c1c9` resolves; R19 read in full (430 lines).
R19's reasoning was not reused: every claim below comes from the code quoted or cited here. Citation form: inside a
subsection named for one editor, paths drop their `plugins-<app>/` prefix (and `crates/` where shown in the heading);
elsewhere they are `plugins-<app>/<path>:<line>` or the crate path under the app named in the same sentence.

- **1 Old builds delete or overwrite newer autosaves by name** — This review: **Confirmed**, with exact conditions (§1);
  EC adds a sentinel loss. Deciding observation: FC `rotate_keeping` and EC `next_slot` never read the file they remove
  or overwrite.
- **2 PC renumbers a document on load; opaque ids land on the wrong layer** — This review: **True only under a named
  condition** (§2). Deciding observation: Remap needs a stored id more than 10,000,000 above the process counter.
- **3 `Layer::duplicate` clones a placement id; D19 then refuses editable load** — This review: **Confirmed as a design
  consequence** (§3). Deciding observation: `reassign_ids` touches `id`, `psd_id` and children only.

## 1. Defect 1 · every recovery store, its naming and its pruning

### 1.1 FilmCraft (`plugins-filmcraft/crates/...`)

- **Auto-Save ring** — Path and name: `<project dir>/Auto-Save/<stem>-YYYY-MM-DD_HH-MM-SS-<unix>[-collision-N].fcproj`;
  custom scratch folder if set; untitled: `<data dir>/Auto-Save/<project name>` (`engine/src/autosave.rs:1323-1332`).
  Who prunes, and the rule: Every write: `rotate_keeping` keeps the newest `max` by unix time and deletes the rest
  (`format/src/autosave.rs:144-155`, called at `:194`). Default `max_versions: 20`, every 5 min, `save_current_project:
  false` (`engine/src/autosave.rs:66-70`). Can a build that cannot decode it still remove it? **Yes.** Matching is by
  name only (`format/src/autosave.rs:121-134`): prefix `<stem>-`, suffix `.fcproj`, stamp grammar. No byte is read.
- **Replace-project snapshot** — Path and name: Same ring, written when Open/New replaces a dirty project. Who prunes,
  and the rule: `write_auto_save(.., usize::MAX)` then `rotate(&dir, &name, max)` (`engine/src/commands.rs:6128-6131`).
  Can a build that cannot decode it still remove it? **Yes**, same matcher: one more rotation per replacement.
- **Recovery journal** — Path and name: `<data dir>/Recovery/<started>-<pid>[-seq]/snapshot.fcproj` + `session.json` +
  `lock` (`engine/src/autosave.rs:902-914`). Who prunes, and the rule: Launch scan: a session dir whose lock is free and
  that lacks `snapshot.fcproj` is `remove_dir_all` (`:706-718`). Clean close removes its own dir when no snapshot
  (`:1039-1057`). Can a build that cannot decode it still remove it? Only a dir **without** `snapshot.fcproj`. With
  one, the old build lists it; Recover fails on decode; **Discard** (`commands.rs:2128-2150` → `autosave.rs:773-775`)
  deletes it after one user click, unlabelled as newer (`ui-egui/src/panels/recovery.rs:18-28` shows name, age, path
  only).
- **Folder checkpoints** — Path and name: `<session dir>/checkpoint-*.bin`, pointer in `snapshot.fcproj` behind
  `FilmCraft checkpoint 1\n` (`engine/src/autosave.rs:730,766-768`). Who prunes, and the rule: After each publish, other
  checkpoint files of **that session dir** are removed (`format/src/project_folder/checkpoint.rs:105-109`); `clear` on
  clean journal (`:114-117`). Can a build that cannot decode it still remove it? Only inside its own session dir
  (`checkpoint.rs:64`, "this session's alone"). Cross-build exposure is the launch scan and Discard above.
- **Undo snapshots on disk** — Path and name: none found; undo is in memory (`Arc<Project>`,
  `engine/src/autosave.rs:19-21`). Who prunes, and the rule: n/a. Can a build that cannot decode it still remove it?:
  n/a.

Data dir: override, `FILMCRAFT_DATA_DIR`, portable, else per-user (`engine/src/autosave.rs:605-623`). Two stable builds
share it; the Auto-Save ring beside the project is shared by every build and profile that opens that project. The old
schema gate is real: the locked format refuses newer schemas with "saved by a newer version of FilmCraft" (craft-libs
`9ed0b22e4e41` `crates/fcproj-format/src/lib.rs:22,32,134-135`).

### 1.2 EffectCraft (`plugins-effectcraft/crates/...`)

- **Auto-save slots** — Path and name: `<project dir>/EffectCraft Auto-Save/<stem> auto-save N.ecproj`, or a custom
  folder; untitled: `<config dir>/EffectCraft Auto-Save/Untitled Project auto-save N.ecproj`
  (`engine/src/settings/autosave.rs:20,90-117`). Who prunes, and the rule: Slot after the last one this session wrote,
  else after the newest file **by mtime**, wrapping at `max`; the slot is **overwritten**. Slots above `max` are deleted
  after the write (`:144-151,159-201`). Default 5 slots every 20 min (`engine/src/settings/prefs/sections.rs:78-79`).
  Can a non-decoding build remove it? **Yes.** `slot_of` matches the name only (`:100-103`); nothing is read before
  overwrite or delete.
- **Crash sentinel** — Path and name: `<config dir>/session.lock` (`:21`). Who prunes, and the rule: **Every launch**
  reads it and replaces it with this process's record before anything opens (`:240-252`); clean exit removes it
  (`:266-268`, via `ui-egui/src/app.rs:196`). Can a non-decoding build remove it? **Yes** (see §4 Q1).
- **Background write** — Path and name: in-memory `PendingWrite` (`:48-88`). Who prunes, and the rule: same build only.
  Can a non-decoding build remove it? n/a.

Config dir: Nightly private profile root, else `EFFECTCRAFT_CONFIG_DIR`, portable, else per-user
(`host/src/app_dirs.rs:1-14,46-60,77-90`). Stable builds share `session.lock`; Nightly has its own. The project-adjacent
folder is shared by all, because only the automation server overrides it (`automation/src/server.rs:41`).

### 1.3 PhotoCraft (`plugins-photocraft/...`)

- **Recovery entries** — Path and name: `<recovery dir>/<key>.pcraft/` + `<key>.json`; key
  `doc-<nanos>_<pid>_<n>-<docid>`, unique per store (`crates/format/src/autosave.rs:473-490,523-527`); dir
  `%LOCALAPPDATA%`, `$XDG_STATE_HOME`, or app support (`apps/photocraft/src/app_dirs.rs:58-90`). Who prunes, and the
  rule: Entry removed when its document is saved or closed (`autosave.rs:557-561`). Entries that fail to load **stay**
  (`:491-497`; app: `ui-egui/src/prefs/prefs_ui/startup.rs:158-200` reports the error and continues). Can a non-decoding
  build remove it? No, except the sweep below. Keys are per session, so no old build writes a newer build's key.
- **Orphan sweep** — Path and name: same dir, at every `RecoveryStore` construction (`:487`). Who prunes, and the rule:
  Removes `<key>.pcraft` with **no sidecar** and **no readable manifest**, untouched ≥ 24 h (`:568,580-609`); a newer
  manifest is unreadable through the locked `read_manifest_with` (`format/src/store.rs:319-327`). Can a non-decoding
  build remove it? **Yes, narrowly**: only a crash between bundle commit and sidecar publish (`autosave.rs:223-224`)
  leaves a sidecarless bundle.
- **Temp files** — Path and name: `*.pcsave.tmp` of another pid, ≥ 24 h (`:626-635`). Who prunes, and the rule: same
  sweep. Can a non-decoding build remove it? yes, but they are partial writes.

### 1.4 Exact user-visible sequences

**FilmCraft.** (1) `Cut.fcproj` was saved by the old build. (2) New FC opens it, the artist adds a Craft transition and
edits without Save; with defaults the ring fills with new-format copies, 20 in 100 minutes (arithmetic: 20 × 5), and the
journal holds a snapshot. (3) New FC crashes, or the artist rolls the install back. (4) Old FC launches, lists the
journal "FilmCraft quit unexpectedly while “Cut” had unsaved changes"; Recover shows the newer-version error; Discard
deletes it. (5) The artist opens `Cut.fcproj`, which is still old format and opens, and edits. Each 5-minute tick writes
one old copy and `rotate_keeping` deletes the oldest by unix time, which are the new files. After 20 ticks, 100 minutes
(arithmetic), none remain; opening another project while dirty rotates once more. (6) Back in new FC, the plugin work is
gone.

**EffectCraft.** (1) `Intro.ecproj` saved by old EC. (2) New EC adds a Craft effect; five slots fill in 100 minutes
(arithmetic: 5 × 20). (3) Crash. (4) Old stable EC launches: `begin` consumes `session.lock` and offers "Open Auto-Save"
for the newest slot, which fails the schema gate; the marker is now the old build's and is removed on clean exit, so the
next new-EC launch offers nothing. (5) Old EC opens `Intro.ecproj` and edits; its first auto-save picks the slot after
the newest mtime, which is the oldest new slot, and each tick overwrites the next. All five are gone after 100 minutes
(arithmetic). If the old build's `max_versions` is lower, the slots above it are deleted on the first write.

**Conditions (both editors).** (a) The project file on disk is still readable by the old build: the new build never
saved it in the new carrier. If it did, the old build cannot open it and never writes that stem. (b) The same auto-save
folder: project-adjacent, a shared custom/scratch folder, or the untitled fallback (FC `<data dir>/Auto-Save` named by
project name; EC `Untitled Project` in the config dir), where unrelated untitled projects share one stem. (c) The old
build stays dirty long enough: 20 ticks in FC, 5 in EC. A shared network folder makes (b) cross-machine.

**PhotoCraft.** No sequence deletes a newer entry at the pins except a sidecarless newer bundle left untouched for 24 h.
Old PC shows a "Recovering …" error on every launch and keeps the entry.

**Verdict.** Defect 1 is confirmed for FC and EC under (a)–(c). No gate in a new carrier stops it: the old code paths
never decode. R19's FC numbers hold. Its EC test assumes 20 slots; the default is 5 at 20 minutes.

## 2. Defect 2 · PhotoCraft renumbering on load

Source. One process-wide counter for layer, document and contents ids (`crates/doc/src/lib.rs:57-61`, `fresh` at
`:66-93`). Load keeps stored ids by default (`format/src/lib.rs:206` `preserve_ids: true`), first reserving through the
largest stored layer, contents or document id (`format/src/convert.rs:670-690`):

```text
let probe = LayerId::fresh().0;  if max < probe { return true; }
if max - probe > 10_000_000 { return false; }   ensure_ids_above(max); true      (convert.rs:820-829)
```

On `false`, every layer id is `LayerId::fresh()` (`:438-442`) and every contents id fresh (`:444-446`). Only these
follow through `id_map`: layer comp states, dangling ones to a placeholder (`:477`); slices (`:745-752`); variables,
also to a placeholder, cited #4969 (`:754-762`); colour indices (`:805`). Nothing else is rewritten.

Condition. Ordinary use cannot reach it: ids are handed out one at a time and every load moves the counter to the file's
maximum (`doc/src/lib.rs:82-86`). The gap needs a stored id more than 10,000,000 above the loading process's counter: a
hand-edited or damaged manifest, another writer that mints ids differently, or about 10 million allocations in one
document's lineage (estimate: no ordinary editing path allocates near that). When it fires, a raw layer id inside an
opaque payload keeps its old value while layers take fresh, low, consecutive ids. It then names whichever layer drew
that number. R19's 1,500/1,400 example is arithmetically consistent: the 101st allocation after a probe of 1,400 is
1,501, so a document of about 120 layers and contents ids crosses 1,500.

**More common and missed by R19.** Preserved ids are not unique across open documents: document A saved with ids 1..50
loads and moves the counter to 51; document B saved elsewhere with ids 1..50 has `max < probe` and keeps them
(`convert.rs:822-824`). Two open documents then hold the same `LayerId`s. A PhotoCraft node reference is therefore only
meaningful inside its own document, and cross-document paste (`engine-core/src/cmd/layer_copy_cmds.rs:649`, via
`duplicate`) refreshes layer ids but no reference held inside a copied payload.

**Verdict: true only under the named condition**, but D19 must still close it: an opaque id is also stale after
cross-document paste, which needs no rare trigger.

## 3. Defect 3 · duplicate clones the placement id

```text
pub fn duplicate(&self) -> Layer { let mut l = self.clone(); l.reassign_ids(); l }
fn reassign_ids(&mut self) { self.id = LayerId::fresh(); self.psd_id = None; /* children recurse */ }
                                                                          (crates/doc/src/lib.rs:892-906)
```

`SmartObject` owns `smart_filters: Vec<SmartFilter>` and keeps `contents_id` on duplicate (`:624-636`); `SmartFilter`
has no id today (`:702-710`). Production callers of `duplicate`, nine in total, confirmed by grep:
`edit_cmds.rs:773,936`, `ops.rs:227`, `layer_copy_cmds.rs:452,649`, `frame_cmds.rs:555`,
`edit_menu_cmds/content_aware.rs:620`, `smart_cmds/placing.rs:428`, `vector_clipboard.rs:220` (all under
`crates/engine-core/src/cmd/`).

Under D19 H3 the filter vector element becomes `FilterUse::Craft { slot, .. }` holding `StoredPlacement.id`. Cmd+J then
yields two layers whose filters carry the same placement id. The save succeeds; D19 §4 ("duplicate owner … blocks
editable load") refuses the reopen. **Confirmed as a consequence of D19's design**, not a shipped bug. EffectCraft has
the matching choke point already (`PropGroup::reassign_uids`, `crates/project/src/props.rs:589-601`, used by every
subtree copy), and FilmCraft effects have no id today (`crates/project/src/effect.rs:128-150`).

## 4. The five open questions

**Q1 · Does an older EffectCraft clear a newer build's `session.lock`?** Yes, for builds sharing a config dir (two
stable builds; Nightly is separate, `host/src/app_dirs.rs:46-60`). It happens at launch, not on a failed open: `begin`
reads the record, writes its own (`engine/src/settings/autosave.rs:240-252`), and the app removes it on clean exit
(`:266-268`). With `offer_crash_recovery` off it is consumed silently (`engine/src/settings/session_settings.rs:479`).
The newer record parses: `Sentinel` has `serde(default)` and no unknown-field refusal (`:216-228`). The auto-save file
the record names survives until slot rotation (§1.4).

**Q2 · Selection depth and the adoption arithmetic.** Interactive selections are GRAY8: "Selections are GRAY8; other
formats use their first channel, quantized to selection coverage" (`crates/algo/src/selection/inverse.rs:17`; marquee
`selection/marquee.rs:195-202,267-276`). Imported selections may carry another sample type
(`engine-core/src/cmd/channel_cmds/selection.rs:212`). Content-Aware's new layer multiplies alpha by that coverage
(`engine-core/src/cmd/edit_menu_cmds/content_aware.rs:600-610`). Recomputed (arithmetic):

- **8-bit layer, GRAY8 coverage 128** — Computation: 204 × 128 / 255 = 102.4. Stored: 102/255 = 0.4.
- **16-bit layer, GRAY8 coverage** — Computation: 52,428/65,535 × 128/255 = 0.401569. Stored: 26,317 (0.4 is 26,214; off
  by 103 steps).
- **16-bit layer, GRAY8 coverage widened by `mask_at_depth`** — Computation: 128/255 → 32,896/65,535. Stored: still
  26,317.
- **16-bit layer, true 16-bit coverage 32,768** — Computation: 0.8 × 0.500008. Stored: 26,214 = 0.4.

R19's 0.40157 is right. Its fix, a mask at document depth through `mask_at_depth`
(`engine-core/src/cmd/layer_params.rs:86-92`), does not restore 0.4: the coverage is already 8-bit before it reaches the
mask. State the fixture tolerance as one step of the **selection** depth, i.e. expect 0.8 × 128/255 at 16 bit.

**Q3 · Are smart filters lost on PSD export?** A filter is kept only if it maps to a PSD filter, is Camera Raw,
Displace, Gallery, Hue/Saturation, Perspective Warp, Puppet with template, or an imported unsupported one with its raw
descriptor (`crates/io/src/smart_map/export.rs:290-349`). Any other is left out of `filterFX` with a per-layer warning,
"smart filter … was not written to PSD" (`:364-371`). An unchanged imported stack reuses its original descriptor
(`crates/io/src/psd_export.rs:844-851`). A Craft filter would have no mapping and be dropped with that warning, as D08
already records (`D08-photocraft.md` lines 223 and 425 at `946c1c9`). The layer's written pixels come from the smart
object's cache or unfiltered plane (`psd_export.rs:1256-1260`). I did not trace whether that cache includes the dropped
filter.

**Q4 · FilmCraft clipboard paste and Import Project.** Paste (`crates/engine/src/commands.rs:5001-5055`): fresh `ClipId`
(`:5020`), link and group numbers, transitions with `from`/`to` mapped through the new clip ids (`:5035-5044`), sequence
markers (`:5050`). The source `ItemId` stays; **effects and in-clip markers are copied verbatim**. Import Project
(`engine/src/project_import.rs:18-60` → `crates/interchange/src/lib.rs:632-800`) remaps every native id: items, bins,
tracks, clips, link/group, markers, transitions, mixer targets, multicam, merged sources, subclip parents, script takes
and the free-form stack. A missing item reference gets a fresh id rather than keeping the old one (`:713-716`). Inside
effects it rewrites only Lumetri `lib:` LUT text parameters (`:721-735`). That is the precedent: an id inside an
effect's values follows only when the remap names that effect.

**Q5 · Does selection export clone the whole project and prune?** Yes. `project_subset` starts from `p.clone()`, filters
`items`, bins, `transcripts`, `narrations`, `source_graphics` and clears `search_bins`
(`crates/engine/src/project_tools.rs:829-848`). Everything else travels whole, including all LUTs, notes, settings,
custom colours and `next_id`. Ids are preserved. `closure` follows clip items, subclip parents, script takes, multicam
and merged sources (`:808-823`). Any new project-level placement table would leak in full unless added to the prune
list.

## 5. Id spaces

### 5.1 EffectCraft: one project counter (`Project::alloc`, `crates/project/src/item.rs:221`; `fix_next_id` `:330-341`)

- **Item (comp, footage, folder)** — Save/reopen: kept. Duplicate: new id (`engine/src/cmd/project_items.rs:227-275`).
  Paste: n/a. Import / merge: `+ offset` (`project/src/essential.rs:795-799`). Remap site: `offset_ids`.
- **Layer** — Save/reopen: kept. Duplicate: layer: `reid` (`engine/src/cmd/edit.rs:101-106`); comp: map
  (`project_items.rs:240-246`). Paste: copies via `reid`. Import / merge: `+ offset` (`essential.rs:834-845`). Remap
  site: parents, mattes `edit.rs:90-98`; dangling matte keeps old id (`project_items.rs:269`).
- **Layer picker `Value::Layer` (in property values)** — Save/reopen: kept. Duplicate: comp: mapped, dangling → `None`
  (`project_items.rs:250-262`). Paste: effect clipboard clears missing ones (`engine/src/doc_state.rs:202-216`). Import
  / merge: `+ offset` (`essential.rs:865-872`). Remap site: value walk.
- **Property and group UID (effects, masks)** — Save/reopen: kept. Duplicate: `reassign_uids` (`props.rs:589-601`).
  Paste: `reassign_uids` (`engine/src/cmd/effect.rs:1158`). Import / merge: `+ offset` (`essential.rs:847-864`). Remap
  site: single choke point.
- **Uid lists inside `GroupKind` (`Essential.overridden`, `props.rs:198-204`)** — Save/reopen: kept. Duplicate: **not**
  rewritten by `reassign_uids`. Paste: same. Import / merge: offset (`essential.rs:849-852`). Remap site: missing; I did
  not trace whether the overrides survive a duplicate.

Cut extraction: none in EC. **Safe to store:** placement id = the Craft group's UID (D19's "group UID = frame ID"), so
`reassign_uids` and `offset_ids` already reach it. Peer refs as native `Value::Layer` properties in that group (a hidden
property per `Ref` port), because comp duplicate, import offset and effect-clipboard clearing already walk them.
`LaneLink.uid` needs new branches in `reassign_uids`, `max_uid` (`props.rs:602-610`) and `offset_ids`. Nothing in the
payload.

### 5.2 FilmCraft: one project counter (`Project::alloc_id`, `crates/project/src/lib.rs:181-185`; `max_id` `:191-243`)

- **ItemId** — Save/reopen: kept. Duplicate sequence / item: new (`lib.rs:270-276`). Paste: kept (`TrackItem.item`).
  Import Project: remapped; missing → fresh (`interchange/src/lib.rs:713-716`). Cut extraction / restore copy: new
  (`format/src/project_folder/recovery.rs:316-334`). Selection export: kept.
- **TrackId** — Save/reopen: kept. Duplicate sequence / item: `reassign_ids` (`project/src/sequence.rs:264-312`). Paste:
  n/a. Import Project: remapped (`interchange/src/lib.rs:737-745`). Cut extraction / restore copy: `reassign_ids`.
  Selection export: kept.
- **ClipId** — Save/reopen: kept. Duplicate sequence / item: `reassign_ids`; dangling kept (`sequence.rs:300-302`).
  Paste: fresh (`commands.rs:5020`). Import Project: remapped (`interchange/src/lib.rs:752-755`). Cut extraction /
  restore copy: `reassign_ids`. Selection export: kept.
- **TransitionId, MarkerId, link, group** — Save/reopen: kept. Duplicate sequence / item: fresh. Paste: fresh, except
  in-clip markers. Import Project: fresh. Cut extraction / restore copy: fresh. Selection export: kept.
- **Effect, mask** — Save/reopen: **no id** (`effect.rs:128-150`, `mask.rs:378-400`): position in the vector. Duplicate
  sequence / item: copied. Paste: copied. Import Project: copied; Lumetri LUT text only. Cut extraction / restore copy:
  copied. Selection export: kept.

**Safe to store:** placement id from `Project::alloc_id`, added to `max_id`, `visit_ids` (`sequence.rs:320-335`),
`reassign_ids`, `FragmentIds::sequence` and paste. Peer refs as typed `ClipId`/`TrackId`/`ItemId` fields in the
host-owned `EffectUse::Craft` slot, so those four remap sites can name them. Scope a clip ref to its sequence (lookups
are per sequence, `sequence.rs:343`), because `reassign_ids` leaves dangling ids unchanged and restore puts the copy
beside the live cut.

### 5.3 PhotoCraft: one process counter (`crates/doc/src/lib.rs:57-93`)

- **LayerId** — Save/reopen: kept unless remap; not unique across open documents (§2). Duplicate layer: fresh, children
  too (`lib.rs:892-906`). Paste from another document: fresh via `duplicate` (`layer_copy_cmds.rs:649`). Load remap:
  comps, slices, variables, colour indices only (`format/src/convert.rs:477,745-762,805`). Merge: none found.
- **SmartContentsId** — Save/reopen: kept. Duplicate layer: **shared** (ordinary duplicates). Paste from another
  document: per caller; fresh for "New Smart Object via Copy" (`smart_cmds/placing.rs:432`). Load remap: fresh on remap,
  shared groups kept (`convert.rs:444-446`). Merge: n/a.
- **DocId** — Save/reopen: kept. Duplicate layer: n/a. Paste from another document: n/a. Load remap: fresh on remap
  (`convert.rs:763`). Merge: n/a.
- **SmartFilter, mask, channel** — Save/reopen: **no id**: position. Duplicate layer: cloned. Paste from another
  document: cloned. Load remap: n/a. Merge: n/a.

**Safe to store:** a per-document placement counter persisted in `DocM` (R19 D6), not the process counter, with fresh
ids allocated inside `Layer::reassign_ids`. Peer refs as typed `LayerId` fields in the host-owned slot, added to the
loader's `id_map` pass (with #4969's placeholder for dangling ids) and to `reassign_ids` for refs inside a copied group.
Never a raw `LayerId` in the payload.

## 6. Fix space for defect 1

The decisive fact: old matchers are pure functions of the file name (FC `parse_stamp` + prefix/suffix,
`format/src/autosave.rs:96-134`; EC `slot_of`, `settings/autosave.rs:100-103`), and EC's sentinel is one fixed name.

- **A · Separate recovery root or profile** — Old builds at the pins: Moves only config-rooted stores: FC `Recovery/`
  and untitled Auto-Save, EC `session.lock` and untitled fallback, PC recovery dir. **Not** project-adjacent rings (FC
  `auto_save_dir`, EC `folder`). After a new-build crash: New build sees its own; old build sees nothing. After a
  rollback: Old build cannot see or touch them. Cost: Precedent exists: EC Nightly root (`host/src/app_dirs.rs:46-60`),
  PC Nightly with `Recovery` fenced (`apps/photocraft/src/launch_profile.rs:12`), FC data-dir override
  (`engine/src/autosave.rs:588-603`). PC's `RecoveryStore::for_updated_profile` (`format/src/autosave.rs:476-480`, test
  `:752-787`) is **library-only: no app caller** (the app uses `RecoveryStore::new`,
  `apps/photocraft/src/services.rs:237`).
- **B · New names old matchers reject** — Old builds at the pins: FC: any suffix but `.fcproj` or another folder is
  invisible to `list_auto_saves` and `rotate`. EC: any suffix but `.ecproj` is invisible to `slot_of`, so no overwrite
  and no stale delete. A new sentinel name is never read by old `begin`. After a new-build crash: New build recovers by
  its own names; old build shows nothing from it. After a rollback: New files survive indefinitely; old build rotates
  only its own. Cost: Names only; new build lists both conventions in its restore UI (FC `commands.rs:2195`). Testable
  without old builds: vendor the pinned matchers and assert they reject every new name.
- **C · New data only in a sidecar** — Old builds at the pins: Old rotation still deletes or overwrites the main file,
  and the sidecar is orphaned or paired with a stale main file. An old resave of the main file drops the placement.
  After a new-build crash: Recovery needs two files that old builds separate. After a rollback: Mismatched pair. Cost:
  Cheapest bytes, weakest guarantee; reintroduces the lossy-resave path D19 exists to block.
- **D · No auto-save of plugin work until saved in the new carrier** — Old builds at the pins: Old build cannot open the
  new file, so it never writes that stem. After a new-build crash: Unsaved plugin work before the first save is **lost**
  (FC keeps its journal; EC has nothing). After a rollback: Safe. Cost: Changes artist behaviour; still leaks through
  untitled stems and shared custom folders.

**Recommendation.** Use B for the project-adjacent rings in FC and EC, plus a new EC sentinel name. Use A for every
config-rooted store that holds new-format bytes: FC new-layout journals in a sibling root, so old builds neither list
nor Discard them, and PC recovery in a separate dir by wiring `for_updated_profile` or a new root. Then the store is
chosen by the carrier, not by the artist. Make it structural: one constructor computes every recovery path and name from
the carrier version, so new-format bytes cannot reach an old name. Add a golden test that runs the pinned matchers (FC
`parse_stamp` at `9a5b06ca4b9f`, EC `slot_of`/`next_slot` at `212e73e0a0af`) against every name the new build can emit.
D's prompt to save in the new carrier can sit on top as UX, not as the protection.

## 7. Size limits

Recomputed (arithmetic unless marked). MiB = 1,048,576 B.

- **64 MiB frame in base64: 4·⌈67,108,864/3⌉** — Value: 89,478,488 B = 85.33 MiB.
- **Three such frames vs 256 MiB (FC `MAX_PROJECT_BYTES`, `format/src/lib.rs:69`; PC manifest, craft-libs `a7dccb62a088`
  `limits.rs:50`)** — Value: 268,435,464 B: over by 8 B; two frames leave 89,478,480 B.
- **Key bytes that let 262,144 keys fit 64 MiB / 1,048,576 keys fit 64 MiB** — Value: ≤ 256 B / ≤ 64 B per key.
- **Smallest canonical `StoredKey` under D19's grammar (estimate: my spelling of `ParamValue` and `Mode`)** — Value:
  234–269 B; scalar value with `{"den":"24000","num":"1001"}` time: 269 B; scalar with one ease each side: 387 B.
- **4 GiB blob vs 1 GiB distinct-page quota** — Value: 4,096 vs 1,024 pages: needs ≥ 75 % duplicate pages.
- **4 GiB blob vs PC ZIP total (`format/src/store.rs:41`, `u32::MAX`)** — Value: 4,294,967,296 > 4,294,967,295; ZIP also
  caps entries at 65,535.
- **PC per-object `max_blob_bytes` and per-load `max_total_bytes` (`limits.rs:51-52` at `a7dccb62a088`)** — Value: 1 GiB
  and 16 GiB.
- **UHD / DCI RGBA16F rendition** — Value: 63.28 / 67.50 MiB; UHD + f16 coverage 79.10 MiB.
- **EffectCraft project byte ceiling** — Value: none found (searched `engine/src/cmd/file.rs`, `project/src/limits.rs`,
  `host/src/` for `<< 20`, `<< 30`, `MAX_PROJECT`, `MAX_FILE`).

R19's contradictions hold, two of them narrower. (1) The 1,048,576 per-placement key limit is unreachable under any
field-complete JSON encoding. The 262,144 per-track limit is reachable only for value-less or boolean keys under some
spellings, so "both unreachable" (R19 D9.1) is too strong. The fix stands: derive key counts from bytes. (2) Three
frames are over by 8 B, which only matters because two frames already take two thirds of the file. (3) The 4 GiB blob
cannot exist on PC ZIP and exceeds PC's 1 GiB per-object default if stored as one object.

**Proposed consistent set** (every bound below its container, arithmetic):
- Opaque state ≤ 1 MiB decoded (unchanged). Typed analysis ≤ 16 MiB as a detached asset (unchanged).
- Inline frame ≤ 16 MiB decoded (base64 22,369,624 B = 21.33 MiB), counting every encoded subfield.
- Inline frames per document ≤ 64 MiB decoded in total (85.33 MiB base64). That leaves ≥ 170.67 MiB of FC's 256 MiB flat
  file and of PC's 256 MiB manifest for native content. Anything larger goes detached (R19 D11's hybrid), which flat EC
  and FC refuse until a managed bundle qualifies (D19 §4).
- Keys ≤ 32,768 per placement and per lane (32,768 × 512 B = 16 MiB at an assumed 512 B per key with eases, estimate);
  lanes ≤ 512, refs ≤ 512, records ≤ 16,384, depth ≤ 32 (as D19).
- Blob ≤ 1 GiB (1,024 pages of 1 MiB), equal to the default page quota and PC's per-object ceiling. On PC ZIP, also ≤
  the container's remaining room under 4,294,967,295 B and 65,535 entries, checked before commit.
- Inline fallback rendition ≤ the frame cap: HD RGBA8 7.91 MiB fits (1920 × 1080 × 4 B); UHD or DCI half-float
  renditions are detached-only.

## 8. Verdicts on R19's seven section verdicts

- **1 Writers** — R19: revise. This review: **agree, inventory incomplete**. Deciding observation: Add EC sentinel
  consumption at launch, EC stale-slot delete when `max` is lower, FC replace-project rotation
  (`commands.rs:6128-6131`), FC and EC shared untitled stems.
- **2 Durable owner** — R19: revise. This review: **agree**. Deciding observation: PC process-counter ids are
  document-scoped in practice (§2); D9.1 narrower (§7); add PC 1 GiB per-object and ZIP entry caps.
- **3 Pin** — R19: accept. This review: **not reviewed**. Deciding observation: Outside this task; no source read.
- **4 Read, save, recover** — R19: revise, blocks durable writes. This review: **agree**. Deciding observation: §1.4
  sequences with conditions (a)–(c); D2 narrower: at the pin FC keeps `snapshot.fcproj` as the pointer precisely so old
  scans see "unreadable", not "empty" (`engine/src/autosave.rs:15-17`), so the scan threat applies only to a layout
  without it.
- **5 Transfer, adoption** — R19: revise. This review: **agree; D13 narrower**. Deciding observation: Selections are
  GRAY8, so R19's fix (mask at depth) does not reach 0.4; the tolerance must follow selection depth.
- **6 SDK, alternative** — R19: revise. This review: **agree**. Deciding observation: FC checkpoints re-append each
  changed item whole (`format/src/project_folder/checkpoint.rs:212-223`); R19's per-tick figure is an estimate from
  that.
- **7 Fixtures, freeze** — R19: revise. This review: **agree, add three**. Deciding observation: Golden test of pinned
  matchers against new names; sentinel survival across an old-build launch; cross-document PC paste keeping refs.

## 9. What R19 got wrong or overstated

1. "PC already isolates an updated editor's private profile": the format crate has the mode and a test; the shipped app
   never selects it (`apps/photocraft/src/services.rs:237`). The working precedent is the Nightly profile.
2. T1 for EC assumes 20 slots; the default is 5 slots every 20 minutes (`settings/prefs/sections.rs:78-79`). The time to
   destruction is the same, 100 minutes (arithmetic).
3. D13's fix (`mask_at_depth`) cannot pass the fixture: coverage arrives 8-bit (§4 Q2). Its 16-bit-mask row assumes a
   16-bit coverage that interactive selections do not produce.
4. D9.1's "smallest legal key needs 272 B" depends on unstated spellings; under D19's grammar the floor is 234–269 B
   (estimate), so the per-track limit is not strictly unreachable.
5. D2 (FC) as evidenced describes a layout without `snapshot.fcproj`, not the shipped journal (see §8 row 4). The
   shipped exposure is the unlabelled Discard of a newer candidate, which R19 also notes in its D2 fix.
6. D4's trigger is rare (§2); R19 presents it as the main PC id hazard and misses cross-document id reuse.
7. Open items R19 left were answerable from source: EC `session.lock` (Q1), selection depth (Q2), PSD filters (Q3), FC
   paste and Import Project (Q4).

## 10. Not determined

- Whether the PSD layer pixels for a smart object with a dropped filter include that filter's effect
  (`psd_export.rs:1256-1260` chooses between unfiltered plane and cache; the cache's provenance was not traced).
- Whether EC Essential overrides survive a layer duplicate (`reassign_uids` does not rewrite `overridden`;
  `sync_project`, `project/src/essential.rs:653`, may reconcile; not traced).
- R19 D3 (concurrent mixed-version saves), D10, D12 and the FC retention and pack gates were not re-derived here.
- Nothing above was executed; T1-style tests remain the proof.
