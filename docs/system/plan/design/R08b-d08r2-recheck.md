# R08b · Independent recheck of the PhotoCraft chapter (revision 2)

> **Integrator note (Fable, 15 December 2026).** Task R08b (Opus 5.5 High, Archbox), returned 07:48 UTC. Independent
> recheck of [D08 revision 2](D08-photocraft-r2.md). Verdict: not ready as the patch plan; five wrong-picture paths
> with no refusal; the editor's stage key is not a proof. The answer is being designed as one validity rule (task
> ELIG1). Checked on receipt: no private paths, line lengths, links. **Delivered, not accepted.** Findings are tracked
> in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R08b · `plugins-photocraft` `f488dbacd4bb`, `plugins-craft-libs` `51a9d4eea55d`, committed
design docs read at plugins-home `572b6c3` · independent review; source reading only. Nothing was built or run. I did
not write D08 or R08. Labels: **[A]** arithmetic or a count I made, **[E]** estimate. Line numbers are citations.

## 0. Decision

Revision 2 fixes the pass-through storage and names many more routes, but it is not yet a patch plan. Four findings
decide it:

1. **The receipt cannot qualify itself.** It lives in `params`, and `filter_key` hashes all of `params`
   (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:54`). The chapter says the pin enters the
   key "with no change" (D08 r2 line 258). The receipt holds that key. Writing it changes the key, so no saved
   result can ever match. `refs_epoch` (new on every save), `placement` (new on every duplicate) and `last_issue`
   change the key the same way.
2. **Replacing a build under the same id still gives the old build's pixels as current.** The state generation is
   "snapshot pointer plus grant generation" (line 188). It leaves out the package. Nothing says that removing or
   installing a package bumps the grant generation. A Ready state made by build A survives the swap to B, and every
   Q or K route passes it as a fresh evaluation (§3). Lookup recheck (1) also admits a warm in-memory stage under "a
   policy allowing saved content" (line 177). That turns an absent build's stage into a new receipt.
3. **The census misses at least six routes.** Two of them export pixels: the File › Export As dialog and
   Layer › Export As. Convert to Layers bakes the cache or unpacks child placements. Row W29 is wrong: copying one
   smart layer pastes it live, not baked (§4).
4. **The three D documents disagree on who decides eligibility.** Revision 2 builds "common eligibility" from
   PhotoCraft's native stage keys, so it inherits every input those keys miss: resolution, the raster profile, the
   host version, fonts, and the outer cache over a nested or linked child (§5). D04 r2 and the D11 draft forbid
   saved-result export, and r2 allows it.

## 1. Inputs and pins

Confirmed at the start: both HEADs match the brief, the PhotoCraft tree is clean, and the chapter and the related
drafts exist. Every committed doc was read by `git show 572b6c3:` and none from a working tree. The D08 r2 draft has
635 lines [A].

## 2. Citations (task 1)

**Supervisor checks, all confirmed.**

- **`filter_key` has no independent package or registry identity: confirmed.**
  - `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:51-70` hashes the stage below, the
    command, params, blend and opacity, plus a mask for Equalize only (:57-68).
  - `plugin.run` params are only `{"id","params"}`
    (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:146-148`).
  - The registry revision (`plugins-photocraft/crates/plugins/src/registry.rs:15-25`) is read only by menus
    (`plugins-photocraft/crates/ui-egui/src/menus/items.rs:529`).
- **`Layer::surface` reads the smart cache: confirmed.** `plugins-photocraft/crates/doc/src/lib.rs:877-885`
  (line 882), used by `plugins-photocraft/crates/compose/src/content.rs:82-83`.
- **ORA export renders the solo layer: confirmed.** `plugins-photocraft/crates/io/src/ora.rs:590-602` clones the
  layer, clears visibility, opacity, blend, mask and effects, then calls `render_layer`. The merged image is at
  :684-685 and the thumbnail at :686-689.

**Route rows.** I checked every anchor in W01-W47, about 70 file:line anchors [A].
- **M1 · W37** (r2 line 363). `extra_cmds.rs:1079-1080` → the absent-cache test is `:1080`, and the refresh
  whose result is discarded is `:1081`
  (`plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1080-1081`).
- **M2 · W29** (r2 line 356). `edit_cmds.rs:440-441` covers only the pixel half of Copy. The same Copy carries the
  whole layer (`plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:436-439`), and Paste lands it as a live
  smart object (`:719-721`, `paste_layers` `:769-800`). The claim does not match, and neither does the class.
- The other route anchors say what the rows claim.

**Other anchors.** I sampled about 75 of the roughly 170 non-route anchors [A], which is more than a third.
- **M3 · §4** (r2 line 219). "Commit of `Session::edit` after the closure returns
  (`session/execute.rs:359`)" → `:359` is the closure call. The commit, the snapshot swap, is
  `plugins-photocraft/crates/engine-core/src/session/execute.rs:371`.
- **M4 · PC-G13** (r2 line 563). `video.rs:63-65` shows `fps`. The timeline length is `:67`. Per-frame durations
  are not established at the pin.
- Everything else checks: §1.1 runtime, bands and gate; §1.2 naming and the legacy reader; §3 render path;
  §4 counter and id-map passes; §5.2; §8; §9 jobs; §10 caps.

**Arithmetic in the chapter**, rechecked [A]:
- §5.1: 4096² RGBA16 = 128 MiB; 16384² = 2 GiB.
- §10: 1,024 bands, 18 MiB per band, 4.5× amplification, 234 ms per band; a 1,024-pixel tile, 36 + 16 = 52 MiB,
  256 tiles; 8,388,608 px ≈ 2,896².
- §6 counts: R 9 + C 18 + B 15 + 2 + 2 + 1 = 47; Q 18 + K 14 + P 3 + M 4 + N 3 + 5 = 47.
- The 27 ms and 0.43 s figures are [E] at an assumed 5 GB/s.

## 3. The R08 sequence under revision 2 (task 2)

**What the chapter leaves open.**
- (i) Whether installing B under the same id re-pins existing records. D04 r2 pins by package digest (D04 lines 25,
  31: "the same pin"), and D11 K-04 enables by exact digest. So I read the record as staying pinned to A, which
  makes A *missing*.
- (ii) Whether removal or install bumps the grant generation.
- (iii) Whether the "package digest" in the stage key is the record's pin or the installed package.

Each walk below says which reading it takes.

**Setup.**
- Place: guest A runs. Publish writes cache C0 and receipt R0 into the top `ext.filter` params.
- Image Size: `take_caches` (`plugins-photocraft/crates/engine-core/src/cmd/image_cmds.rs:440`, via
  `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:172-182`), then refresh All (`:471`).
  The new canvas changes `placed_key` (`stack_cache.rs:46`), so A runs cold. Stages are stored
  (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:644`), and publish writes C1 and R1.
  The viewer state is Ready at (S1, g).
- Remove A, install B: nothing re-renders. `plugin.install` only registers
  (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:181-200`), and the registry replaces by id
  (`plugins-photocraft/crates/plugins/src/registry.rs:22-27`).

**Walk 1: stages resident, same session.**

Reading g as unchanged, since the chapter is silent. Paths are under `plugins-photocraft/crates/`.
- **Canvas:** C1, which is A's output (`doc/src/lib.rs:882`). The state is Ready, so there is no badge.
- **ORA layer entry:** preflight K sees Ready at (S1, g) and passes it as **fresh**. The entry is a solo render of
  C1 (`io/src/ora.rs:592-602`).
- **ORA merged image and thumbnail:** `flatten` over C1 (`io/src/ora.rs:684-689`). A's pixels, with no
  saved-rendition warning.
- **Save .pcraft:** the record pinned to A, R1 and C1 (`format/src/convert.rs:187-188`). The thumbnail and the
  1024 preview come from C1 (`io/src/lib.rs:1439,1442`), marked qualified.
- **PSD:** K passes. The layer record holds C1 or its unmix (`io/src/psd_export.rs:1256-1260`), and `ext.filter`
  is dropped with a warning (`io/src/smart_map/export.rs:369`).

If removal does bump g, the canvas shows C1 with a badge, Save keeps the record (P) with previews that depend on the
saved-result path, and ORA and PSD take the saved-result path below.

The next refresh at unchanged geometry, for example a filter-mask edit
(`plugins-photocraft/crates/engine-core/src/session/execute.rs:363-364`):
- **As written**, with the receipt inside the key: params now hold R1, so the top `ext.filter` key differs from the
  stored one. The lookup misses, A is absent, P1 gives a typed failure, and nothing is published. Resident behaves
  like purged.
- **As presumably intended**, with the receipt left out of the key and pin A kept: the warm hit on A's stage
  (`rendering.rs:626`) passes recheck (1) whenever "a policy allowing saved content" holds. Publish writes C2 and a
  **new receipt R2 at a new generation**. Build A is gone and no D20 observation was checked, yet its pixels now
  carry a fresh-evaluation receipt.

**Walk 2: stages purged** (Edit › Purge › All clears only the stages, `stack_cache.rs:100-105`; the layer cache and
the session states stay).
- Before any refresh, the outputs are identical to walk 1. Purging changes nothing that a writer reads.
- At the next refresh the lookup misses and A is missing. Nothing is stored or published. Image Size puts back a
  resampled old cache (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:184-197`, called at
  `image_cmds.rs:472`), and its `placed_key` no longer matches. ORA, Save previews and PSD all stop and name the
  layer. **This is correct.**
- After a relaunch the states are gone, since they live in memory only. Every route then takes the saved-result
  path:
  - As written, the receipt never matches, so every saved document refuses. That is a false refusal for
    everyone.
  - As intended, R1 qualifies whenever policy permits, so ORA, PNG and PSD write A's C1 as a saved result.
  - D04 r2 (lines 101, 104-105) and the D11 draft (lines 384-386, 646-647) say this export must stop.

**Where the receipt check runs.** In the new `engine-core/src/ext/preflight.rs` (P5), on each Q or K row, against
the document handed to the encoder or the bake.
- **It compares** (§5.1 lines 266-269): the receipt is present; `source_digest`, `placed_key`, every stage key and
  `mask_digest` match values recomputed from the current record and source; `output_digest` matches the digest of
  `SmartObject.cache`; the plan class is static; the D20 observations can be checked again; policy allows it.
- **It does not compare:**
  - `profile_digest`, `layout` or `made_by`. They are in `RenditionV1`, but not in the predicate.
  - The installed package digest against the pin.
  - Any issuer or local trust. D20 lines 246-248: "self-consistent hashes prove integrity only".
  - The outer cache of a smart object whose child holds the `ext.filter`.

**First route that delivers the old build's pixels as current.** In walk 1, reading g as unchanged, the **first Q
or K output after the swap**, for example ORA (W11). It passes on a fresh Ready state that A produced. Under the
intended key, the next refresh then turns A's warm stage into a fresh receipt. No fixture covers either step: F7
and F8 never replace a build under the same id without a refresh.

## 4. Fifteen routes, traced before reading their class (task 3)

Each row: route · what it does with the cache, with file:line · r2's row · agreement.
Paths are under `plugins-photocraft/crates/`.

1. **Rasterize** · takes `sm.cache`; refreshes only when the cache is absent and drops the result
   (`engine-core/src/cmd/extra_cmds.rs:1080-1093`) · W37 B/K · agrees (anchor M1).
2. **Copy Merged** · keeps an `Arc<Document>` snapshot and flattens it in the job
   (`engine-core/src/cmd/edit_cmds.rs:432,464-467`) · W28 K at copy · agrees. The bake happens later, at the
   job, so D04's recheck at publication applies there.
3. **Flatten** · `flatten_to_surface` of the current document
   (`engine-core/src/cmd/table/model/layer_menu.rs:343-347`) · W36 K · agrees.
4. **File › Export As dialog** · in the UI crate: a scratch `Session::new()`, Convert to sRGB, Image Size (R),
   then Flatten (B), then `services.export` (`ui-egui/src/dialogs/export_dialog.rs:743-767,1462-1471`). The area
   export composites first (`:684-697`) · **no row** · new route, R+B. The flatten happens before the encoder, so a
   check placed there sees no `ext.filter`.
5. **Quick Export** · `web_document`: a scratch session with a mode change and an optional resize
   (`engine-core/src/cmd/web_cmds/optimizer.rs:10-30`), then `flatten`
   (`engine-core/src/cmd/web_cmds/quick.rs:196,223-224`) · W19 C/Q · agrees.
6. **Save for Web preparation** · the same `web_document` with a resize (`optimizer.rs:49`), then `flatten`
   (`engine-core/src/cmd/web_cmds/save_web.rs:279-280`) · W20 R+C/Q · agrees.
7. **Print preparation** · a scratch session (`engine-core/src/cmd/print_cmds.rs:896`), composite (`:922`),
   CMYK flatten (`:931`) · W25 C/Q · agrees.
8. **Batch** · a scratch session per input (`engine-core/src/cmd/file_cmds/batch_run.rs:487-495`); open documents
   are cloned in `prepare` (`:433-444`) and encoded (`:525`) · W13 R+C/Q · agrees. The scratch session's
   `ext_states` start empty, so open documents can pass only through the saved-result path.
9. **Filter dialog preview** · a scratch session on a reduced proxy with scaled parameters
   (`ui-egui/src/dialogs/filter_dialog.rs:2070-2106`). It writes into the process-wide stage cache · **no row**.
   r2 names "preview" as a route class (line 157). It needs a row with M and its own key domain.
10. **Thumbnails** · layer thumbnails by surface generation (`ui-egui/src/panels/layers_tree.rs:1395-1403`);
    history thumbnails by snapshot `Arc` address (`ui-egui/src/app/thumbs.rs:26-36`); `.pcraft` previews
    (`io/src/lib.rs:1439,1442`) · W03, W04, W06 · agrees.
11. **Nested smart object** · the child is flattened from its saved caches (`engine-core/src/cmd/smart_cmds/source.rs`
    via `flattened_source`, D34 lines 78-81). The outer stack renders over that, and the outer has **no receipt** ·
    W41 "nesting path" · **disagrees**. A linked child that changed while the app was closed is not refreshed on
    reopen: the first look only records the stamp (`engine-core/src/link_watch.rs:203-216`). The preflight finds the
    child's current receipt valid and approves an outer cache made from the old child.
12. **Drag or copy to another document** · `copy_to_document` → `duplicate`
    (`engine-core/src/cmd/layer_copy_cmds.rs:452`).
    Cache pixels are converted for profile and depth without a re-render (`:287-296`) and shifted (`:371-383`),
    then land in the destination's edit (`:580`) · **no row**. It fails closed because the receipt breaks, but it
    needs a row. Its sibling, Duplicate Layer › New Document (`:617-682`), never allocates; see §6.
13. **Undo and redo restore** · a whole-document snapshot, no re-evaluation
    (`engine-core/src/session/history.rs:39-74`) · not a W row; F5 · partly agrees. The generation uses the
    snapshot **pointer**. A raw address can be reused after the history is trimmed; `jobs.rs:2404` uses
    `Weak::ptr_eq`, which cannot be reused while held. r2 does not say which.
14. **Autosave** · the `format` crate writes the snapshot on a worker, outside `io::export`
    (`format/src/autosave.rs:125-155`; service at `apps/photocraft/src/services.rs:240-242`) · **no row**. P
    applies. "Save refuses a zero" must not silently drop recovery.
15. **Crash recovery** · `recover` loads through `store::load_manifest` (`format/src/autosave.rs:435-447`) · **no
    row**. It is a load route: receipts must be rechecked there and the high-water rule must run.

**Routes 48 and beyond.**
- **R48 · Layer › Export As** and Quick Export layer PNG: scratch Image Size (R), then a direct
  `photocraft_io::export` (`engine-core/src/cmd/layer_menu_cmds.rs:1187-1216`). This is not W16.
- **R49 · Convert to Layers.** With `retainFilters` it bakes the cache through `baked`
  (`engine-core/src/cmd/smart_cmds/unpack.rs:216-228,284`), which needs K. Without it, the child's layers land
  with their records and caches (`:291-307`).
- **R50 · Paste of a copied smart layer** (W29 corrected): an identity route, record preserved.
- Rows 4, 9, 12 (and Duplicate Layer › New Document), 14 and 15 above.

Disagreements: rows 4, 9, 11, 12, 14 and 15, plus W29 [A].

## 5. Common eligibility against native invalidation (task 4)

*Native* means PhotoCraft's own stage keys and refresh triggers. *Common* means the kit deciding from declared
inputs, as proposed. r2's predicate recomputes PhotoCraft stage keys, so its "common" side is in fact native.

Each input: what the native side detects · what the common side would (r2 proposal) · what neither detects.
Paths are under `plugins-photocraft/crates/engine-core/src/` unless named; `sc` is `cmd/smart_cmds/stack_cache.rs`.
- **Parameters** · native: `filter_key` hashes params (`sc:54`), and the edit command re-renders · common: stage
  keys in the receipt · neither: —.
- **Filter mask** · native: in the key for Equalize only (`sc:57-68`); re-render after a mask edit
  (`session/execute.rs:363-364`) · common: `mask_digest` · neither: —.
- **Source pixels** · native: `placed_key` hashes the bytes (`sc:42`); Replace and Edit Contents re-render
  (`cmd/smart_cmds/contents.rs:275,376`) · common: `source_digest` · neither: the outer cache over a nested child.
- **Linked file** · native: stamp compared within one session only (`link_watch.rs:203-216`) · common:
  `source_digest`, if read at preflight · neither: the outer cache over a linked child.
- **Size** · native: canvas in `placed_key` (`sc:46`); Image Size re-renders (`cmd/image_cmds.rs:471`) · common:
  `placed_key` · neither: —.
- **Resolution** · native: in no key (`sc:40-47`; `cmd/smart_cmds/rendering.rs:597-605`) · common: not in
  `RenditionV1` · **neither, for physical-unit params**.
- **Mode, depth** · native: `PixelFormat` in `placed_key` (`sc:46`) · common: `placed_key` · neither: —.
- **Profile** · native: in `placed_key` for SVG only (`rendering.rs:602-604`) · common: a profile digest in the ext
  domain; `profile_digest` is stored but not compared · **neither, for native stages below the plugin**.
- **Package bytes** · native: none (`sc:51-70`; the revision at `plugins/src/registry.rs:15-25` is unused) ·
  common: pin and package digest in the ext domain · **neither, in the state generation** (r2 line 188).
- **Host version** · native: none; the cache is reused across builds · common: `made_by` stored, not compared ·
  **neither** (D20 lines 171-175 needs pinned native kernels).
- **Fonts** · native: none for smart sources; missing fonts keep turned pixels (`cmd/mode_cmds.rs:238-239`) ·
  common: none · **neither, for nested type**.
- **Guest file reads** · native: no imports at all today (`plugins/src/runtime.rs:208-214`) · common: the D20 trace,
  if declared · neither: n/a in phase 1.
- **Grants** · native: an ambient thread-local gate (`jobs.rs:44-57`) · common: grant generation in the key and the
  state · neither: —.

**Who owns the check, document by document.**
- **D04 r2:** the editor owns the keys and the state, since it "must ... add package and grant generation to its
  cache keys; hold a state per occurrence" (lines 167-169). It owns the publish recheck too (line 31). It says
  nothing about saved-result eligibility, and live filters stop without their guest (lines 101, 104-105).
- **D10:** owns no check. It only meters warm misses and hits (line 37).
- **D11 draft:**
  - The kit driver puts "package digest and enable generation in every cache key" (K-06, lines 96-97).
  - PC-P2 keys PhotoCraft's stage cache itself.
  - P4 freezes the rendition's shape "not its eligibility" (line 393) and stops saved-result export (lines
    384-386).
- **D20:** the host verifier, with issuer provenance for supplied documents (lines 246-265).
- **D08 r2:** the engine preflight, over native keys.

**Where they disagree:**
1. The generation is called grant (D04, D08) or enable (D11).
2. The key content belongs to the editor (D04) or the kit (D11).
3. Saved-result delivery is allowed (D08 O1) or stopped (D04, D11).
4. The manifest stays at 1 (D08 O2) or moves to 2 (D11 P4 lines 395-397; D34 line 26).

**Answer in six lines.** No author writes invalidation code in any of these designs, but nothing yet guarantees the
artist a correct result or a refusal.
- The guarantee can only come from the kit. It must decide, from the declared input set (D19 frame plus D20 trace),
  whether a saved result is still valid, with the host supplying each value.
- Native invalidation decides only when to evaluate again. It must never be the proof.
- r2 makes PhotoCraft's native keys the proof, so it inherits their blind spots: resolution, the raster profile,
  the host version, fonts, nested and linked outer caches, and the package in the state.
- The fix is to make the receipt a kit-defined digest over the declared inputs, with the host resolving each one.

## 6. Stable identity (task 5)

- `reassign_ids` is private and touches only `id`, `psd_id` and the children
  (`plugins-photocraft/crates/doc/src/lib.rs:898-906`). The nine `duplicate` callers are confirmed: the chapter's
  list matches a grep of production code.
- **Duplicate in one document: safe**, as long as the counter is monotonic.
- **Undo and redo of a duplicate: unsafe as specified.** `DocM.ext_high_water` lives in the document, so it is in
  every snapshot (`plugins-photocraft/crates/engine-core/src/session/execute.rs:349-371`; restored by
  `plugins-photocraft/crates/engine-core/src/session/history.rs:39-66`).
  - Undoing a duplicate rolls the counter back, and the next duplicate reuses the same id in the same incarnation.
  - Kit result caches keyed by `(incarnation, placement id)` (r2 line 235) and `ext_states` then serve the undone
    copy's entries.
  - **Fix:** hold the counter on the session side per incarnation, never in snapshots, and write the maximum on
    save.
- **Paste or drag to another document: safe for allocation.** `paste_layers` duplicates
  (`plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:773`) and commits in the destination (`:781`).
  `copy_to_document` lands through the destination's edit
  (`plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:580`).
- **Duplicate Layer › New Document: broken.** It calls `duplicate` (`layer_copy_cmds.rs:649`), then `add_document`
  (`:682`), and never commits an edit. The zero is never allocated, "Save refuses a zero", and autosave hits the
  same wall. "Exactly two places allocate" is false.
- **Convert to Layers: broken.** The child's records keep placement ids scoped to the child. Fresh `LayerId`s are
  given only on a collision (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:303-307`), so two
  live occurrences in one document can share a placement id and therefore an `OccKey`.
  - The commit fills zeros only, and only reloading removes duplicates.
  - One occurrence's Ready state can then pass another occurrence's preflight. That is a wrong picture with no
    refusal.
- **Two documents open: safe** as long as the incarnation is a fresh process-wide number given at admission.
  - It must not be the `DocId`. Loaded documents keep their stored `DocId` unless admission replaces it
    (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:340-345`), so closing and reopening a
    file in one session would reuse cache entries.
- **Required:** allocate at every landing (edit commit, `add_document`, unpack). Check that placement ids are
  unique on every commit, which is a single pass over the layers [A], and give later duplicates fresh ids.

## 7. The cheapest wrong engine check (task 6)

**W1.** For each visible `ext.filter` occurrence, nested ones included: accept if *any* route's state for the
`OccKey` is Ready, ignoring generation and route. Otherwise accept if the receipt matches the recomputed keys and
`output_digest` equals the cache digest.
- It passes F1-F9. F1 and F1b fall to the mask and output digests, F2 and F3 to the nested walk and the receipt,
  F5 to the failed state and policy, F9 to call sites at GIF, sequence, ORA and Batch.
- It still delivers A's pixels in walk 1, and its states collide under the unpack identity bug.
- **Rejecting test T-R:** Ready under A; remove A; install B under the same id with grants unchanged; with no
  refresh, export ORA, PNG and PSD; then refresh at unchanged geometry with the stages resident; export again.
  - Every export must stop, or deliver only as a saved result after the policy decision and with its warning.
  - After the swap the state must not be Ready.
  - A must make zero guest calls after its removal.
  - Repeat with Purge, and with a relaunch.

**W2.** Call the check in `crate::file_cmds::encode` and at the K sites only.
- It passes F4 and F9, but misses the Export As dialog (`ui-egui/src/dialogs/export_dialog.rs:764` flattens
  first), Layer › Export As (`engine-core/src/cmd/layer_menu_cmds.rs:1214`) and Convert to Layers (`unpack.rs:284`).
- **Test:** drive all three on an unverified layer; each must stop before writing.

**W3.** Trust any receipt that is consistent with itself.
- **Test:** rewrite the cache to pass-through in a copy of the bundle, recompute every digest with a script, reopen
  without A, and export. It must stop, because D20 requires an issuer or local trust for supplied documents.

## 8. Ten of the 38 accepted findings (task 7)

Each: the R08 finding · its status in r2 · why.
- **(b) pass-through cached cold, survives reinstall** · **partly fixed** · Ready-only insertion fixes the storage.
  Reinstall under the same id is still open: lookup policy and a generation without the package (§3).
- **(c) Image Size restores, exact turns remap** · fixed in principle · a receipt mismatch makes the cache
  unverified (F1b).
- **(d) ambient gate, no grant** · **restated** · P6 says scratch sessions "take the caller's grants" but names no
  API. The Export As dialog and Layer › Export As build sessions r2 does not list.
- **Writer 1 ORA** · fixed on paper · W11 is K, with every member under one decision.
- **Counterexample A, Data Sets** · fixed on paper · W15 checks each set on the prepared copy; F7 includes it.
- **SF2 nested source** · **partly fixed** · the `OccKey` path exists, but nothing binds the outer cache to the
  child (§4 row 11).
- **SF3 old resave drops the sibling field** · **fixed, with a new defect** · the receipt survives inside params,
  but that breaks its own key (§0.1).
- **SF5 undo and linked refresh** · **partly fixed** · the generation uses a pointer (address reuse), and the
  linked first-look rule is unaddressed.
- **Caches: identities, no Ready after failure** · **restated, with a conflict** · grant generation inside the
  stage key stops any receipt qualifying after a regrant or relaunch.
- **P5: grants, receipts, warm hits escape** · **restated** · recheck (1) still lets a warm hit of an absent build
  through under the saved-content policy.

That is 3 fixed on paper or in principle, 1 fixed with a new defect, 3 partly fixed and 3 restated [A].

## 9. Verdict per section of revision 2

| § | Verdict | Change, or the smallest deciding test |
|---|---|---|
| 0 Answer | Revise | Drop "bundle surgery breaks the digest" (W3); narrow "one check at every route" |
| 1 Present path | Accept | Citations hold |
| 2 Changes from D04 | Revise | Record conflicts: D04 r2 101-105, D11 P4, D34 line 26 |
| 3 Life cycle | Revise | New generation and lookup rule (change 2); say what a C route reads |
| 4 Identity | Revise | Counter outside snapshots, allocation at every landing (change 3) |
| 5.1 Receipt | Revise | Key projection (change 1); compare profile, layout, `made_by`; trust |
| 5.2-5.3 | Accept | Observations confirmed |
| 6 Routes | Revise | Add R48-R50 and §4 rows 4, 9, 12, 14, 15; fix W29, W37; nested receipt |
| 7 Fixtures | Revise | Add T-R, W3 forgery, unpack, New Document save, address reuse |
| 8 Destructive | Accept | Not traced beyond the citations |
| 9 Jobs | Accept | Not traced beyond the citations |
| 10 Tiles | Accept | Arithmetic checked [A] |
| 11 Kinds | Accept | — |
| 12 Patches | Revise | P3, P4 take changes 1 and 3; P5 lists UI and `format` routes |
| 13 Limits | Revise | Add a saved-delivery gap (O1); fix the PC-G13 anchor |
| 14 Response to R08 | Revise | Re-answer (b), (d), SF2, SF5, Caches, P5 (§8) |
| 15 Objections | **Blocked** | O1 needs a D04 r3 owner decision; test T-R plus D20's probe test |

Details for the revise rows:
- **§0:** a receipt recomputed by a script survives bundle surgery (W3). "One engine check ... at every route" holds
  only once §6 adds R48-R50 and the UI-crate routes.
- **§2:** the three conflicts are the manifest version, saved-result delivery, and grant against enable.
- **§3:** generation = (incarnation, monotonic revision, pinned package digest, grant generation). Removal or
  replacement bumps it. A lookup with the pinned package absent is a miss. A C route reads either the publishing
  route's entry or the receipt only, and the chapter must say which.
- **§4:** allocate in `add_document` and in unpack, check uniqueness at commit, and define the incarnation.
- **§5.1:** the projection excludes `placement`, `refs`, `refs_epoch`, `rendition`, `last_issue` and the display
  mirror. Bind the receipt to a local trust or an issuer.
- **§6:** give the outer cache of a nested or linked child a receipt of its own.
- **§7:** also state the expected results for the *changed* variant.
- **§12:** P1+P2's check adds a reinstall at unchanged geometry.
- **§15:** D20's probe test refuses a changed probe picture and accepts an unchanged one.

## 10. Required changes

1. **One key projection.** Make `ext_key(f)` hash only the command, pin, entry, parameter values, opaque-state
   digest, blend and opacity, and use it for both `filter_key` and the receipt. Test: writing a receipt, saving
   twice and duplicating each leave the key unchanged, and the copy still qualifies.
2. **Package identity in state and lookup.** Add the pinned package digest and a revision that is never reused to
   the generation. Removal or replacement invalidates every state. An absent pinned package makes a stage lookup
   miss. Saved results come only through the receipt, with the D20 checks and a trust binding. Test: T-R.
3. **A complete census and identity at every landing.** Add R48-R50 and §4 rows 4, 9, 12, 14 and 15. Put the check
   where the hand-off happens in each crate: the engine encoder, `services.export` in the UI, and `format` autosave
   as P. Keep the counter out of snapshots, allocate at every landing, and check uniqueness at commit. Tests: W2's
   three routes, unpack collision, saving after Duplicate Layer › New Document.

## 11. What remains source reading only

All of it. No fixture ran.
- **Unrun walks:** both walks in §3, the self-reference contradiction (which follows from the text plus
  `stack_cache.rs:54`), the address-reuse risk, and the unpack collision.
- **Unconfirmed estimates:** the digest cost of 0.43 s for 16384² is [E] at an assumed 5 GB/s. At every C-route
  export it is paid per smart object [E].
- **Not traced:** whether `pdf.rs:317` flattens the whole document, and where `psd_export`'s `smart.unfiltered`
  comes from.
