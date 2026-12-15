# R19 · Independent review of D19 at 7c1762d

> **Integrator note (Fable, 15 December 2026).** Task PS1, Opus 5.5 High, last written 07:01 UTC. An independent
> review of D19; nothing was run. It rules that D19 section 4 blocks any durable write. The integrator read one cited
> passage and confirms it: FilmCraft's autosave rotation deletes the oldest files by listed name without reading them
> (`crates/format/src/autosave.rs` near 144 to 155 at `9a5b06ca4b9f`), so an older build can delete a newer build's
> autosaves. Astra answers each defect in task A6. Task PS2 is a second, independent reading of the same code, and
> task D27 weighs where values should live.

15 December 2026 · task PS1 · plugins-home `7c1762d`, file `docs/system/plan/design/D19-placement-record.md`.
Pins: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, craft-libs `51a9d4eea55d`;
format crates read at each app's locked craft-libs revision (below); old kit `7c9c70be34e1`. Independent review,
not a lead position. Read-only source reading; no build, run or measurement. Every number below is recomputed
from the pinned inputs or labelled an estimate.

## 0. Verdicts

| D19 section | Verdict | Deciding test (smallest) |
|---|---|---|
| 1 Writers | **revise** | Inventory gains the unmodelled paths of §2 here, each with a gate |
| 2 Durable owner | **revise** | Limit vectors in §5; PC remap-on-load fixture T4 |
| 3 Pin | **accept** | One citation checked; no defect found |
| 4 Read, save, recover | **revise**; blocks durable writes | T1: pinned old FC rotates away 20 new autosaves |
| 5 Transfer, adoption | **revise** | T4, T5, T6: wrong peer, duplicate owner, subset leak |
| 6 SDK, alternative | **revise**; reason half-sound | T7: checkpoint bytes per tick with one large frame |
| 7 Fixtures, freeze | **revise** | Tightened fixtures in §6; freeze changes in §8 |

The cheapest plausible wrong result: an implementation that passes all three of D19's negative fixtures and every
proposed prior-reader gate (schema 23, folder layout 3, EC schema 3, PC manifest 2), and still loses an
artist's placements, because an **unmodified shipped** FilmCraft or EffectCraft deletes or overwrites the newer
build's autosaves by file name, without ever decoding them (D1). Old builds cannot be gated; only where the new
build writes can be chosen. D19 §4 frames the gate as something the older reader does.

## 1. Citations (A4 attack 1)

Format pins were checked in each app's Cargo.lock, not assumed:

| App | Lock line | Format rev | Other format crates locked at the same rev |
|---|---|---|---|
| EC | `plugins-effectcraft/Cargo.lock:1463` | `842aedc3b7fd` | pcraft, vectorcraft |
| FC | `plugins-filmcraft/Cargo.lock:1860` | `9ed0b22e4e41` | ecproj, pcraft, vectorcraft |
| PC | `plugins-photocraft/Cargo.lock:2150` | `a7dccb62a088` | none |

All four format blobs were available locally (`git --no-lazy-fetch`); none was guessed. The requested craft-libs pin
`51a9d4eea55d` is not the revision any app locks; D19 correctly reads the locked ones.

Sampled **88** citations: 16 EC, 30 FC, 16 PC, 6 format-crate, 1 old kit, 19 plugins-home. **No substantive
mismatch** (every cited construct exists and says what D19 says). Seven are line-imprecise and one misattributes
risk:

1. `fcproj-format/src/lib.rs:63` (@9ed0b22e4e41), "header checked before typed decode": the line is `encode`;
   the check is `decode` and `detect_bytes` a few lines below. Line offset.
2. EC `engine/src/cmd/effect.rs:1149`, "paste reassigns UIDs": the line is `sub_mut("effects")`; the reassign is
   at 1158 in the same function. Line offset.
3. FC `format/src/project_folder/recovery.rs:138`, "rescue follows `visit_source_items`": typed decode; the visit
   is at 145. Line offset.
4. PC `format/src/store.rs:319`, "layer decoding rebuilds typed layers": `read_manifest_bytes`;
   `layers_from_json` is at 338. Line offset.
5. FC `project/src/effect.rs:130`, "old builds may drop stabilizer analysis": struct head; the comment is at
   145–148. Line offset.
6. EC `project/src/item.rs:372`: cites `to_file_json_with_view`; the adjacent claim that `from_json_repaired`
   types before checking schema is true but uncited (398–400).
7. FC `checkpoint.rs:104`, "cleanup enumerates checkpoint files": `publish`; the loop is at 105–109. Line offset.
8. FC `checkpoint.rs:104` as a recovery threat: the directory is "this session's alone" (`checkpoint.rs:64`,
   `engine/src/autosave.rs:1257`). **Risk misattributed** (D16).

## 2. A4-O1 · recovery completeness

### 2.1 Every writer, rewriter or pruner found, and whether an older build is stopped

✓ = an older build is stopped before it can touch a new carrier. ✗ = not stopped. Evidence is at the app pins.

**EffectCraft** (paths under `crates/` at `212e73e0a0af`)
- ✓ Save, Save As, XML save: `engine/src/cmd/file.rs:107-126`. Open types first and `GroupKind` has no
  `serde(other)` (`project/src/props.rs:169-171`), so an unknown variant fails.
- **✗ Autosave slot rotation**: `engine/src/settings/autosave.rs:3-6,144-150,192-201` overwrites slots by name.
- Autosave payload: raw `to_json_compact` (`session_settings.rs:386,395`), empty on error
  (`project/src/item.rs:389-391`). D19 already covers it.
- Queue snapshot and offload (`render_queue.rs:756`, `background/offload.rs:755`): in memory, same build.
- ✓ Import project: typed parse, then schema (`item.rs:398-400`).

**FilmCraft** (paths under `crates/` at `9a5b06ca4b9f`)
- ✓ at open, ✗ if already open (D3): Save, Save As, `engine/src/commands.rs:5800-5856`.
- **✗ Autosave ring**: `format/src/autosave.rs:138-155,158-195` deletes the oldest by name; default 20 versions
  (`engine/src/autosave.rs:69`).
- ✗ if already open (D3): autosave "also saves project", `engine/src/autosave.rs:1351-1356`, no on-disk check.
- ✓ Journal and checkpoints, session-private: `engine/src/autosave.rs:1253-1275`, `format/.../checkpoint.rs:80-117`.
- **✗ Recovery root scan**: `engine/src/autosave.rs:704-718` removes stale directories without `snapshot.fcproj`.
- ✗ Discard candidate, user-confirmed and unlabelled: `engine/src/autosave.rs:773-775`, `commands.rs:2128-2150`.
- ✓ Folder save and overlay: layout gate and `deny_unknown_fields` (`project_folder/mod.rs:40-43,122-130`).
- ✓ Retention cleanup: the walk calls `check_manifest` and aborts (`project_folder/retention.rs:242-301`).
- ✓ Rescue and restore copy by layout (`recovery.rs:19-46,164-224`); see the note below.
- ✓ Pack and unpack: decode gate (`project_folder/mod.rs:215-234`).
- ✓ gate, but leaks (D8): selection export, `engine/src/project_tools.rs:851-870`.

**PhotoCraft** (paths under `crates/` at `f488dbacd4bb`)
- ✓ at open (`pcraft-format/src/migrate.rs:25`), ✗ GC if already open (D3): save ZIP and directory,
  `format/src/store.rs:1168,1252`.
- ✓ Recovery store: entries that fail to load stay (`format/src/autosave.rs:491-497`).
- **✗ Orphan sweep**, after 24 h and narrow: `format/src/autosave.rs:564-609`; a newer manifest is "unreadable"
  through `store.rs:324`.
- Precedent: an updated editor already gets its own recovery profile (`format/src/autosave.rs:338-342,477-480`).

**Cross-app** · EC and FC read `.pcraft` as footage through craft-doc at their own pins and refuse a manifest
above 1 (`crates/doc/src/pcraft.rs:136` at `842aedc3b7fd` and `9ed0b22e4e41`); see D12.

Note on restore copy: `recovery.rs:205` types a historical item without decoding that revision's envelope schema.
It is safe against D19's carrier only because the new grammar requires a tag (old `EffectInstance` decode fails);
it would silently drop any same-schema optional field. Keep the tag requirement; do not rely on layout alone.

The three paths D19 names: **verified.** Overlay replaces arrays whose elements lack a numeric top-level `id`
(`overlay.rs:18-20,53-57`). Checkpoint cleanup enumerates without decoding (`checkpoint.rs:105-109`), but only in its
own session directory. Historical rescue follows `visit_source_items` (`recovery.rs:145`). **The fourth path is
autosave rotation in EC and FC**, with FC's Recovery root scan and PC's orphan sweep as siblings.

### D1 · Old builds rotate away new-build autosaves (A4-O1 counter-sequence)

- **Section, claim.** §4: "A build below the native carrier floor must refuse … every … autosave replacement and
  recovery cleanup for that carrier."
- **Evidence.** FC `format/src/autosave.rs:144-155` deletes the oldest `<stem>-<stamp>-<unix>.fcproj` files beyond
  `max`, matched by name only (`:121-134`), after every write (`:194`). EC `engine/src/settings/autosave.rs:144-150`
  picks the slot after the newest file on disk and overwrites `<name> auto-save N.ecproj`; `:199-201` deletes slots
  above max. Neither reads the file it deletes.
- **Counter-sequence (FC).** (1) Cut.fcproj saved by old FC (schema 22). (2) Artist opens it in new FC, adds a
  Craft transition, edits for over 100 minutes without Save. Defaults: autosave every 5 minutes, 20 versions,
  `save_current_project = false` (`engine/src/autosave.rs:64-75`). Auto-Save/ fills with 20 schema-23 copies.
  (3) New FC crashes; a colleague, a second machine or D19's own rollback (§7: "Rollback keeps the newer reader
  available") opens Cut.fcproj, still schema 22, in old FC. (4) Each old autosave deletes one schema-23 file; after
  20 ticks (100 minutes) none remain. No decode, no gate. EC is the same with slots.
- **Artist impact.** The only copies of unsaved plugin work disappear while the artist works normally elsewhere.
- **Cause class.** Host change (where the new build writes). Old builds cannot be changed.
- **Smallest fix.** New builds write autosaves of any document whose carrier is above the old floor under names or
  folders that old matchers reject: FC extension `.fcproj23` or `Auto-Save 23/`; EC `auto-save N.ecproj3`. PC
  already isolates an "updated editor's private profile" (`format/src/autosave.rs:477-480`); follow it.
- **Deciding test T1.** Write 20 new-carrier autosaves; open the schema-22 project in the pinned old FC; run 20
  autosave ticks; assert all 20 files remain byte-identical. Same for EC with 20 slots. Today both fail.

### D2 · Recovery sweeps delete new recovery layouts

- **Claim.** §1 H2: "a separately gated checkpoint index and recovery directory."
- **Evidence.** FC `engine/src/autosave.rs:706-718`: every stale directory under `<data>/Recovery` without a
  `snapshot.fcproj` file is removed with `remove_dir_all`. PC `format/src/autosave.rs:594-609`: a sidecarless
  `<key>.pcraft` whose manifest is unreadable (a newer manifest fails `read_manifest_with` at `store.rs:324`) is
  removed once untouched for 24 h (`:568`).
- **Impact.** A newer build's crash recovery vanishes the next time an older build launches (FC) or a day later (PC,
  only after a crash between bundle commit and sidecar).
- **Cause class.** Host change. **Fix.** FC: new recovery layout in a sibling root (`Recovery-2/`), never under
  `Recovery/`; or keep `snapshot.fcproj` with a header the old loader refuses. PC: write new-manifest recovery only
  to the updated-editor profile. Old builds' "Discard" (FC `commands.rs:2128-2150`) cannot label a newer candidate;
  the separate root avoids showing it at all.
- **T2.** Leave a new-layout session directory, launch pinned old FC; assert the directory survives. PC: age a
  sidecarless manifest-2 bundle 25 h, construct the old `RecoveryStore`; assert it survives.

### D3 · Already-open documents are overwritten by old processes

- **Claim.** §4 commit protocol: "Switch under the expected old head … Refuse before switch on missing backup."
- **Evidence.** That protocol binds only new writers. FC Save writes without reading what is on disk
  (`commands.rs:5823-5833`); FC autosave with "also save" does the same (`engine/src/autosave.rs:1351-1356`). PC
  `save_dir` lists objects, writes its manifest and garbage-collects every unreferenced object
  (`store.rs:1248-1251,1395-1420`) without reading the existing manifest version. EC detects external edits through
  its stamp baseline (`cmd/file.rs:117-126`), which is only partial protection.
- **Sequence.** Old PC has `Plate.pcraft/` (directory) open. New PC on the same machine or share opens it, adds a
  Craft filter with a blob, saves manifest 2. Old PC saves: manifest 1 replaces manifest 2, and GC deletes the
  blob pages and the frame's objects.
- **Cause class.** Host change plus policy. **Fix.** New writers stamp an exclusive "newer writer" lock file that
  old save paths already honour (PC `save.lock`, `store.rs:1250-1251`, serializes only); otherwise state
  concurrent mixed-version editing as unsupported and test the refusal in the new build on reopen.
- **T3.** Two processes, old PC then new PC, as above; assert the blob page set after the old save. Today: deleted.

### D16 · Checkpoint cleanup risk misattributed (minor)

`CheckpointStore::write` deletes other `checkpoint-*.bin` only in the session's own directory
(`checkpoint.rs:64,105-109`; created at `engine/src/autosave.rs:1257`). The cross-build risk is the Recovery root
scan (D2). Fix: retarget D19's H2 sentence; keep the gate.

## 3. A4-O3 · transferable ownership

Pre-condition: persistence keeps native IDs **inside the payload**. `PlacementV1.refs: Map<RefId, SavedRef>` with
`SavedRef::Node { id: StoredNodeKey }` (D19 §2 type notation; `docs/system/persistence.md:118-125,176,297`), and
`StoredKey.id` sits inside the payload too. A remap must decode and rewrite payload bytes, so a build that knows
the carrier but not the record version cannot remap. D19 §2 also says "No hidden remappable identities in private
bytes"; the payload is not private, but it is opaque to the format library ("The frame stays opaque").

### D4 · PhotoCraft renumbers a whole document on load: wrong peer by coincident integer

- **Evidence.** PC IDs come from one process-wide counter starting at 1 (`doc/src/lib.rs:57-61`). On load, if the
  stored maximum is more than 10,000,000 above the process counter, every layer and contents ID is replaced with
  a fresh one (`format/src/convert.rs:670-690,438-442,820-829`). Native references follow only through an explicit
  list: layer comps (`:477`), slices (`:743-752`), variables (`:754-762`), colour indices (`:805`). The variables
  comment cites #4969: a stale target once drove an unrelated layer.
- **Counter-sequence.** Document has Matte (id 1500), Photo (id 1501, smart object with a Craft filter whose
  `refs.matte = Node{1500}`), and one layer pasted from a long session with id 10,050,000. Open it in a fresh
  process whose counter is near 1,400: 10,050,000 − 1,400 > 10,000,000, so the whole document remaps. Layers and
  contents IDs take 1,400, 1,401, …; some layer around the hundredth allocation becomes 1500. The payload still
  says 1500. The filter now reads
  an unrelated layer, silently, and the next save persists it.
- **Impact.** A displacement or matte silently reads the wrong layer. It looks like a plugin bug, not a load bug.
- **Cause class.** Host change plus SDK operation (where native targets live).
- **Smallest fix.** Move native targets out of the payload: `Slot.ports` already holds `Binding::Ref(RefId)`;
  store `RefId → StoredNodeKey` in the host-owned slot, which the native remap walk already reaches. Then the
  payload holds logical IDs only, and remap never needs the record version. Add slot refs to PC's `id_map` pass;
  map a dangling one to a non-colliding placeholder exactly as #4969 does.
- **T4.** Fixture with max id = probe + 10,000,001 forcing remap, ≥ 120 layers, a Craft ref to layer N; reopen;
  assert the ref follows Matte or becomes Unbound, never another layer. Repeat with an unknown record version.

### D5 · PhotoCraft Duplicate Layer clones the placement ID; D19's own rule then strands the document

- **Evidence.** `Layer::duplicate` refreshes only layer IDs (`doc/src/lib.rs:893-906`); filters are cloned. Nine
  production callers: `edit_cmds.rs:773,936`, `edit_menu_cmds/content_aware.rs:620`, `frame_cmds.rs:555`,
  `layer_copy_cmds.rs:452,649`, `ops.rs:227`, `smart_cmds/placing.rs:428`, `vector_clipboard.rs:220`.
  D19 §4: "duplicate owner … blocks editable load."
- **Sequence.** Smart object with a Craft filter → Duplicate Layer → edit the copy's filter → save → reopen.
  If the edit looks up by placement id, it may land on the original. Either way, after the save the reopen finds a
  duplicate owner and refuses editable open.
- **Impact.** The most common keystroke (Cmd+J) produces a document that cannot be edited again.
- **Cause class.** Host change. **Fix.** One choke point: allocate fresh placement and key IDs inside
  `Layer::reassign_ids` (`doc/src/lib.rs:898-906`), and state in D19 that "New Smart Object via Copy"
  (`placing.rs:428`) and Duplicate both pass through it. Change the load rule for duplicate owners from "block" to
  "open read-only with a reviewed repair that re-allocates the later owner in native owner-path order".
- **T5.** For each of the nine callers, run it on a layer with a Craft filter and assert distinct placement IDs.

### D6 · PhotoCraft has no document allocator for D19 to reuse

- **Claim.** §2: "Persist allocator high-water marks … in the Project or DocM root, using existing checked counters."
- **Evidence.** PC's counter is process-global (`doc/src/lib.rs:57-61,82-86`); load reserves only layer and contents
  IDs (`convert.rs:674-690`). If placement IDs come from that counter and are not added to `max_ids`, a fresh
  placement ID can equal a loaded one. EC and FC do have document counters (`next_id`; EC `item.rs:330-341`).
- **Fix.** PC gets a persisted per-document placement and key counter in `DocM`, included in `max_ids`.
  **Test.** Load a document whose placement IDs exceed every layer ID, add a placement, assert no collision.

### D7 · Ref scope is undefined; native remaps keep dangling IDs

- **Evidence.** EC Duplicate Composition remaps layer pickers, parents and track mattes through an explicit map;
  a matte not found keeps its old ID (`engine/src/cmd/project_items.rs:240-271`, `:269`). EC layer IDs are
  project-unique (`project/src/item.rs:330-341`), so today a stale ID resolves to nothing inside the copy. FC
  `Sequence::reassign_ids` leaves "ids that belong to nothing in this sequence" unchanged
  (`project/src/sequence.rs:300-302`); FC restore places the copy beside the live cut (`recovery.rs:187-224`). FC
  native lookups are per sequence (`sequence.rs:343`).
- **Sequence.** EC: a placement on layer A refs peer B; Duplicate Composition; if D19's list of EC traversals
  (§1 H1, which omits `project.duplicate` and Precompose) misses the payload ref and Node refs resolve per document,
  the copy's effect reads the original composition's B. FC: restore copy of a cut whose placement refs clip 57;
  the live cut still has clip 57; a document-scoped resolver binds the copy to the live clip.
- **Fix.** State the scope: a Node ref resolves only within its owner's composition or sequence (EC, FC) or
  document (PC), exactly like native pickers; add `project.duplicate`, Precompose and Duplicate Sequence to the EC
  and FC traversal lists. **Test.** Duplicate, edit the original's B, assert the copy's output is unchanged.

### D8 · Selection export clones then prunes: unrelated private data travels

- **Evidence.** `project_subset` starts from `p.clone()` and prunes only items, bins, transcripts, narrations,
  source graphics and search bins (`engine/src/project_tools.rs:840-848`). Anything D19 adds at Project level (the
  managed-asset `Member` table of §4, allocator marks, `LastIssue` diagnostics with `NativePath`) travels whole.
- **Impact.** Exporting one sequence for a client ships manifests and digests of every other placement's private
  analysis and diagnostics naming unrelated work.
- **Fix.** Build the subset from an allowlist (empty Project plus the closure), and filter every Project-level
  placement table by the closure. **T6.** Export one sequence from a project with a second sequence whose
  placement has a private page and a diagnostic; grep the output for that page digest and path: absent.

Blob pages left behind: D19's H2 fixture already covers a matte "referenced only by one placement"; `closure`
follows only clip items, subclip parents, script takes, multicam and merged sources (`project_tools.rs:808-823`),
so it misses refs, masks and pages until extended. That is D19's stated work; no separate defect.

## 4. Inline ownership versus a document-level table (§6)

The stated reason is half sound. Inline ownership does make native clone paths carry the frame for free, so a
missing join cannot happen. It converts that failure into a duplicated identity (D5) that D19's load rule makes
fatal, and it still needs the same complete clone-path list. It is not a free win.

### D11 · Where inline loses: whole-record rewrite on every journal tick (estimate from source)

- **Evidence.** FC checkpoints re-append every changed item whole (`checkpoint.rs:218-223`); a sequence item holds
  all its tracks, clips and effects, so one inline 64 MiB frame (89,478,488 bytes base64) is rewritten on any edit
  in that sequence. The journal is due within 5 s of a change (`engine/src/autosave.rs:72,1161-1168`). A file is
  compacted once `end > 2 × live + 256 KiB` (`checkpoint.rs:193`). Flat projects re-encode the whole project per
  tick (`engine/src/autosave.rs:1271-1275`).
- **Estimate.** Writes ≥ 85.3 MiB per tick per maximum frame while editing, about 17 MiB/s at one tick per 5 s;
  a third maximum frame makes checkpoints fail the 256 MiB check (`checkpoint.rs:237`) and crash recovery stops.
- **Smallest fix (hybrid).** Keep ownership inline (id, bypass, record_version, pin, slot, payload digest and
  length) and store any payload above a small inline cap (proposal: 1 MiB) as a content-addressed native object,
  reused across history and checkpoints. Ownership travels with the owner; size does not.
- **T7.** One sequence, one 64 MiB frame, 20 trim edits: count checkpoint bytes written. Inline: ≥ 1.7 GiB;
  hybrid: kilobytes per tick.

## 5. Limits arithmetic (§2), recomputed

Base64 length is 4·⌈n/3⌉. Canonical `StoredKey` sizes were computed from D19's grammar (byte-sorted keys, all
fields present, decimal-string IDs, 16-hex-digit binary64, `null` for absent options), with a short time
`{"den":"24000","num":"1001"}`.

| Quantity | Value |
|---|---|
| 64 MiB payload in base64 | 89,478,488 B = 85.333 MiB |
| Three such payloads | 268,435,464 B = 256 MiB **+ 8 bytes** |
| Maximum frames in a 256 MiB FC file or PC manifest | **2** (and then ≈ 85 MiB left for everything else) |
| One key, no eases, 1-digit id | 272 B (plus a comma) |
| One scalar key, one ease each side | 396 B |
| One 2-D spatial key, one ease each side | 547 B |
| Keys in 64 MiB at 272 / 396 / 547 B | 246,723 / 169,466 / 122,685 |
| 262,144 keys (per-track limit) | 68.0 / 99.0 / 136.8 MiB decoded |
| 1,048,576 keys (per-placement limit) | 272 / 396 / 547 MiB decoded |
| 4 GiB blob vs default 1 GiB distinct-page quota | 4,096 pages needed, 1,024 allowed |
| 4 GiB blob vs PC ZIP container (`store.rs:41`) | 4,294,967,296 > u32::MAX 4,294,967,295 |
| UHD RGBA16F fallback rendition | 63.28 MiB; with an f16 coverage plane 79.10 MiB |
| DCI 4K RGBA16F rendition | 67.50 MiB |

### D9 · Limits that cannot all hold at once

1. **Keys versus frame size.** Even the smallest legal key needs 272 B, so 262,144 keys in one lane need 68 MiB
   and 1,048,576 keys need 272 MiB; both exceed the 64 MiB frame. Both key limits are unreachable. Fix: state
   keys ≤ 131,072 per placement (fits at 396 B ≈ 49.5 MiB) or derive key limits from the byte limit.
2. **Three frames.** D19's "three 64 MiB payloads … over 256 MiB" is true by 8 bytes only; the binding fact is
   that **two** maximum frames already leave ≈ 85 MiB for the rest of an FC project, and PC's manifest has the same
   256 MiB ceiling (craft-libs `a7dccb62a088` `crates/pcraft-format/src/limits.rs:50`). Fix: per-document
   inline budget (with D11's hybrid, inline frames stay small).
3. **Per-blob 4 GiB versus 1 GiB distinct-page quota.** Reachable only with ≥ 75 % duplicate pages. On PC ZIP a
   4 GiB blob cannot be stored at all (non-ZIP64 total). Fix: per-blob ≤ quota, ≤ container room.
4. **Fallback renditions versus self-contained flat frames.** §4 allows only self-contained flat frames on EC and
   flat FC until a managed bundle qualifies. An inline UHD half-float rendition with coverage (79.1 MiB) or any
   DCI 4K half-float rendition (67.5 MiB) cannot fit a 64 MiB frame. Fix: say fallback renditions above HD half-float
   need managed storage, and EC (flat only) gets no stored fallback until then.

### D10 · The author example cannot be saved on two editors' default routes

§2's author example uses a named blob; §4 refuses bulk-dependent edits on flat EC and flat FC "before commit".
EC has only a flat project file; FC defaults to flat `.fcproj`. So the headline example works only in PC and
in FC folder projects. **Fix:** say so in §2 and §7, and order the managed-bundle work before any SDK guide uses
blobs. **Test:** run the author example on flat EC; assert the refusal names the route, not a generic failure.

### D12 · Cross-app readers (missing from D19)

EC and FC read PhotoCraft documents as footage through craft-doc at their own pins (`pcraft-pixels` feature;
craft-libs `842aedc3b7fd` and `9ed0b22e4e41` `crates/doc/src/pcraft.rs:136` refuses manifest > 1), using the
composite or a smart object's rendered cache (`crates/doc/src/pcraft_pixels.rs:130`). Bumping PC to manifest 2
makes every such placed PC document go offline in today's EC and FC; newer readers would deliver the very cache D19
§1 says "supplies no placement identity or delivery proof". FC likewise locks ecproj-format. **Fix:** decide now
whether the bump is conditional (only when a carrier exists) and add a footage-reader policy row per app.
**Test:** PC document with one Craft filter, placed in pinned EC and FC; record offline or stale-cache output.

## 6. The three negative fixtures (§7)

**H1, ordinal association.**
- *Cheapest wrong pass.* Join placements by `(package_id, entry_id, package_digest)`. D19 gives the two uses
  **distinct digests**, so a content join never swaps the sentinels. Also, paste copies `frame.id` verbatim,
  which equality of "raw frame tuples" rewards.
- *Tighten.* Use the **same** exact package build for both uses, with distinct private sentinels. Assert a
  pasted frame's id differs from its source and exceeds the saved high-water mark. Add Duplicate Composition and
  Precompose to the sequence (D7).

**H2, missing edge.**
- *Cheapest wrong pass.* A closure that ships every page any placement in the project references: the
  "unrelated page elsewhere" is unreferenced, so it is absent anyway. A prior-reader check limited to "folder and
  checkpoint edits" passes while old autosave rotation deletes the files (D1).
- *Tighten.* Make the unrelated page belong to a placement in an unselected sequence and grep the output for its
  digest. Give the live cut a clip with the same id as the historical peer; assert the restored copy binds its
  own. Add T1 and T2 (old-build autosave and Recovery scans) and T6 (project-level tables filtered).

**H3, convincing cache.**
- *Cheapest wrong pass.* Identity = (layer id, filter index): Duplicate gives a fresh layer id, so "two distinct
  filter identities" passes while a reorder breaks identity. Uniform coverage 0.5 never exercises pixels outside
  the authorized support.
- *Tighten.* Reorder filters in one copy and assert identity follows the filter. Force PC whole-document remap
  (T4). Use a coverage ramp including 0 and 1. Specify mask depth, density 1 and feather 0 (D13).

## 7. PhotoCraft adoption arithmetic (§5)

**Source.** The new-layer path multiplies straight alpha by coverage and writes only cells with coverage > 0
(`engine-core/src/cmd/edit_menu_cmds/content_aware.rs:564-567,605-610`); colour stays straight. The compositor
multiplies layer alpha by opacity × mask value; the stored buffer stays straight alpha
(`compose/src/composite.rs:452-466`). Mask value is `1 − density·(1 − v)`; disabled reads 1
(`doc/src/lib.rs:267-272`). So 0.8 × 0.5 = 0.4 and the double bake 0.8 × 0.5 × 0.5 = 0.2 are correct in the model.

**Quantisation, recomputed.**

| Document | Layer alpha 0.8 | Mask 0.5 | Result | Double bake |
|---|---|---|---|---|
| 8-bit, GRAY8 mask | 204/255 = 0.8 | 128/255 = 0.50196 | 102.4 → 102/255 = 0.4 | 51.2 → 51/255 = 0.2 |
| 16-bit, GRAY8 mask | 52,428/65,535 | 0.50196 | 0.40157 = 26,317 (0.4 is 26,214) | 0.20157 |
| 16-bit, 16-bit mask | 52,428/65,535 | 32,768/65,535 | 0.400006 | 0.200006 |
| 32-bit float, F32 mask | f32 0.8 | 0.5 | f32 0.4 exactly | f32 0.2 |

### D13 · Mask depth makes the fixture wrong at 16 bit

`LayerMask::reveal_all` is GRAY8 regardless of document depth (`doc/src/lib.rs:260-262`); some paths convert with
`mask_at_depth(…, doc.depth)` (`engine-core/src/cmd/layer_params.rs:80`, `layer_menu_cmds.rs:228`), others do not
(`color_cmds.rs:2255`, `extra_cmds.rs:479`, `smart_cmds/filters.rs:57`). With an 8-bit mask in a 16-bit document,
a correct implementation misses 0.4 by 103 sixteen-bit steps and fails "within depth quantization".
**Fix:** require the adoption mask at document depth via `mask_at_depth`, density 1, feather 0, and state the
tolerance as one step of the mask depth. Not checked: the selection surface's own depth (coverage may already be
8-bit before it reaches the mask); a second reviewer should read it.

## 8. Freeze list (§7)

**Need not freeze yet.**
- *Diagnostic semantics* (`LastIssue`): kept beside saved status, outside authored bytes; losing or reshaping it
  loses no work. Freeze only "diagnostics are discardable and never authoritative".
- *Fallback eligibility*: blocked on D20 (A4-O2). Freeze the stored rendition's shape and digest, not the policy.
- *Upgrade authorization* and *closure walk*: procedures and algorithms, not bytes. Freeze their fixtures.
- *Limits*: freeze reader ceilings only; writers can start lower (D9 shows several limits must change anyway).

**Missing, and expensive to change later.**
1. Where new builds write autosave, recovery and checkpoint files (D1, D2): names and roots old matchers reject.
2. Whether a carrier version bump is conditional on a placement existing; it decides every downgrade and the
   cross-app footage readers (D12).
3. Ref scope and where native targets live: host-owned `Slot` versus payload (D4, D7). Moving them later
   changes every payload record.
4. Per-editor ID allocator and its reserve walk (D6; PC `convert.rs:674-690`, EC `item.rs:330-341`).
5. Inline cap and detached-payload object shape (D11): changes every native carrier if decided late.
6. Duplicate-owner load policy: block versus quarantined repair (D5).
7. Concurrent mixed-version policy and the lock old builds already honour (D3).

## 9. Defect register

| # | Section | Cause class | Severity |
|---|---|---|---|
| D1 | 4 | host change | high: silent loss of unsaved work |
| D2 | 1, 4 | host change | high (FC), low (PC) |
| D3 | 4 | host change, policy | medium |
| D4 | 2, 5 | host change, SDK operation | high: wrong peer, silent |
| D5 | 4, 5 | host change | high: document locked |
| D6 | 2 | host change | medium |
| D7 | 2, 5 | missing information | medium |
| D8 | 5 | host change | medium: privacy |
| D9 | 2 | missing information | medium |
| D10 | 2, 4 | policy | medium: SDK promise |
| D11 | 6 | host change | medium: cost |
| D12 | 1, 4 | external dependency (craft-doc) | medium |
| D13 | 5, 7 | missing information | low |
| D16 | 1 | missing information | low |

## 10. What this review could not check

- Runtime: none of the counter-sequences was executed (no builds allowed). T1–T7 are the proofs.
- EC crash sentinel (`session.lock`, `engine/src/settings/autosave.rs:7-10`): whether an old build clears a newer
  build's sentinel on a failed open was not traced.
- PC selection surface depth, and PC PSD export of smart filters (`io/src/puppet_map.rs`, camera raw map):
  interchange loss on PSD round trip was not traced.
- FC clipboard paste and Import Project remaps were not read; only restore copy and Duplicate Sequence paths.
- The plugins-home chapters cited by D19 were checked for location only, not reviewed.
