# R19c · Review of the placement record, revision 2

> **Integrator note (Fable, 15 December 2026).** Task R19c (Opus 5.5 Medium, Archbox), returned 07:59 UTC. Whole-
> chapter review of [D19 revision 2](D19-placement-record-r2.md). Six of twelve break attempts succeed: undo restores
> the id counter, so duplicate, undo, duplicate reuses a placement id in all three editors; pasted lanes are retimed
> while private per-frame state is not. Verdict: accept five parts, revise four, block section 5. Checked on receipt:
> no private paths, line lengths, links. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R19c · EffectCraft (EC) 212e73e0a0af, FilmCraft (FC) 9a5b06ca4b9f, PhotoCraft (PC)
f488dbacd4bb, plugins-home design/three-editor/medium-ed2af48 (D19 r1, R19, D04, D22), w4 drafts as supplied
(D19-placement-record-r2, D27, R27, R19b, R35, R08b, D38, D25), craft-libs pins 842aedc3b7fd, 9ed0b22e4e41 and
a7dccb62a088 read offline. Opus Medium independent review; source reading only. Nothing was built or run. Every
number below is a count, arithmetic or a line label; no estimates are made.

Inputs confirmed before reading: all three app HEADs match the brief and their working trees are clean (count 0
changed paths each); the design branch resolves to ed2af48d7617.

Verdict in one line: the native-lanes-plus-stub direction holds, and revision 2 names nearly every copy route in
source. It still has one internal contradiction (marks "outside history" versus allocators that undo rewinds), one
unruled data class (time-bearing private state under retime), two unmapped seams (Restore as Copy record owners,
PSD export) and more grammar than the first target plugins need.

## 1. Break attempts (count 12, four per editor)

"Caught" means the chapter's text, applied as written, refuses or repairs the outcome before a visible result.
"Partly" means a rule exists but leaves a stated hole. "Missed" means no rule in r2 covers it.

### EC-1 · Paste Effects onto a stretched layer (R35 breaker 1)
Sequence: place a Craft effect with keys and a private state whose bytes hold per-frame tracker samples; Copy; select
a layer with stretch 50 % (label); Paste.
Trace: `effect.copy` clones groups and retimes to comp time (plugins-effectcraft/crates/engine/src/cmd/effect.rs:1076,
:1084); `paste` clones again (:1142), retimes by `100.0 / l.stretch` (:1144), then `reassign_uids` (:1158), which
renumbers the group and every child without returning a map (plugins-effectcraft/crates/project/src/props.rs:589).
After: lanes hold correctly retimed keys under fresh child UIDs; the group UID (= placement ID per §3 EC) is fresh;
StubV1 pin is identical; `opaque_state` is byte-identical and still describes the source layer's time base;
`Slot.refs` entries of kind `Target::Param(placement: <old UID>)` still name the source placement.
Agreement: identity ok, pin ok, private state disagrees with lanes (time base) and Param refs alias the source.
Rule: §3 EC bullet 3 requires an old → new UID map from props.rs:589, which catches the Param alias. Nothing in §2 or
§3 forbids time-bearing bytes in `opaque_state` or ties State to a clock; "Treat retiming as a lane edit" (§2) covers
lanes only. **Partly caught; the state-under-retime case is missed.** Revision 2 covers R35's identity concern by
construction (no host IDs in state, §2 paragraph 3) but not R35's "retimes" half.

### EC-2 · Duplicate Effect, Undo, Duplicate again (also applies to FC and PC)
Sequence: Duplicate Effect (new placement UID u); a background analysis installs a Record owned by Placement(u);
Undo; Duplicate Effect again.
Trace: `duplicate` allocates from `proj.next_id` and writes `next + 1` back (effect.rs:939, :943). Undo replaces the
whole `Project`, including `next_id` (plugins-effectcraft/crates/engine/src/session/edit.rs:164, :171). The second
duplicate therefore receives the same u in the same incarnation (arithmetic: same `next_id`, same increments).
After: lanes and stub of the second copy are correct; the Record store, which §5 keeps "outside whole-document history
swaps", still holds the first copy's record for Placement(u); `Slot.records` of the new copy is empty but a reader
resolving Target::Record by owner, or an occurrence cache keyed by placement ID, can match the stale entry.
Agreement: identity collides with a dead incarnation of itself; pin agrees; private derived state disagrees.
Rule: §3 says "EC and FC placement_high is a projection of the existing allocator" while §5 says "Never rewind marks".
The allocator is inside the undo snapshot, so these two sentences contradict each other. FC has the same shape
(plugins-filmcraft/crates/project/src/lib.rs:181 allocator; plugins-filmcraft/crates/engine/src/lib.rs:1560, :1562
swaps the project). PC is R08b §6's finding: DocM marks are in every snapshot. **Missed** (rule stated, mechanism
contradicts it). This is R08b's undo defect generalised to all three editors.

### EC-3 · Background autosave, then crash recovery
Sequence: autosave fires while a Craft group holds a value that fails to serialise (e.g. a non-finite held constant
reaching serde through a bug); app crashes; relaunch offers recovery.
Trace: background autosave spawns `PendingWrite` with `project.to_json_compact()`
(plugins-effectcraft/crates/engine/src/settings/session_settings.rs:385, :386; foreground :395). That function is
`serde_json::to_string(self).unwrap_or_default()` (plugins-effectcraft/crates/project/src/item.rs:390): on error it
writes an empty string, skipping `check_schema` and `file_check`, which only the save path runs (item.rs:372).
After: the newest ring slot is empty; recovery picks the latest slot by time; stub, lanes and state are all absent.
Rule: §3 EC bullet 2 says "Replace empty-on-error at item.rs:385". Line 385 is `to_json` (pretty), not the compact
function autosave uses at :389–:391. The intent catches it; the citation points at the wrong function and the
chapter's §9 gate does not list "autosave serialisation failure" as a fixture. **Partly caught.**

### EC-4 · Pre-compose with a peer layer left behind
Sequence: layer A carries a Craft effect whose peer input is layer B (native `Value::Layer` lane) and whose Slot holds
a `Target::Node(Composition(c1), Layer(B))`; select only A; Layer ▸ Pre-compose (move).
Trace: plugins-effectcraft/crates/engine/src/cmd/layer/timing.rs:236 moves A into a new comp; the native Layer lane
keeps B's id, now resolving in the wrong comp or nowhere; the Slot target keeps scope c1.
After: lane and Slot both name B, but in different scopes from the placement's new home; pin and state unchanged.
Rule: §3 EC bullet 4 lists timing.rs:236 and "Recheck links inside and outside each moved set"; §3 walker says missing
peers become Unbound or the operation stops. **Caught** (on paper), provided the walker treats re-scoping as a copy
boundary. R27's condition on Layer lanes is honoured by row 26 (§1).

### FC-1 · Restore as Copy of a cut that owns a source transcript record (R35 breaker 2)
Sequence: a cut has a Craft effect whose analysis is a Record owned by `Source(Item(seq))`; save several revisions;
Restore as Copy of an older revision.
Trace: `restore_copy` (plugins-filmcraft/crates/format/src/project_folder/recovery.rs:189) deserialises the item
through the typed `ProjectItem` (:205), takes `first = max(live next_id, historical next_id)` (:209), renumbers via
`recovered_item` (:210, :317), and copies only `SIDECARS = transcripts, source_graphics, narrations` (:15, :215) to
the new item id.
After: lanes are copied in the typed hop with fresh ClipIds; Slot placement IDs are fresh only if `reassign_ids`
learns the Craft variant (§3 FC bullet 2 asks for that). Root records keyed `Source(Item(seq))` are not in SIDECARS,
so the copy has no owner entry; `record_high` is not in the max at :209, so a record ID can repeat the live one.
Agreement: identity ok if reassign is extended; pin ok; private derived state is lost or aliased.
Rule: §3 FC bullet 5 lists recovery.rs:189 and :317 generically; §3 says "Raise checked marks past all retained,
imported and restored IDs". Neither names the sidecar list nor the historical Root marks. **Partly caught.** R35's
"typed hop drops ignorable fields" concern is answered by r2 (payload is Bytes, Slot is typed and known).

### FC-2 · Paste Attributes onto three clips
Sequence: clip with a Craft effect; Copy; select three clips; Paste Attributes with effects ticked.
Trace: plugins-filmcraft/crates/engine/src/clip_ops/edit_menu.rs:314 and :319 push `e.clone()` per target, with
`retime_effect` per clip and no id allocation.
After: four occurrences (count) share one `Slot.craft_plugin.id`; lanes retimed per clip; state not retimed.
Rule: §3 FC bullet 4 names edit_menu.rs:316 "clones each effect per target" and §3 requires fresh IDs for every
independent insertion. **Caught for identity**, missed for time-bearing state (same hole as EC-1).

### FC-3 · Nest with "video only", sound stays behind
Sequence: select a linked V+A pair, both with Craft effects; Nest with sound left behind.
Trace: plugins-filmcraft/crates/engine/src/commands.rs:5127 edit; :5130 allocates fresh ClipIds for the audio copies
that stay; their `EffectInstance` clones carry no occurrence id today
(plugins-filmcraft/crates/project/src/effect.rs:130).
After: moved video keeps placement IDs (correct, "Move keeps identity"); staying audio copies would share placement
IDs with the nested originals unless allocation is added.
Rule: §3 FC bullet 4 names :5130 ("Nest may leave sound behind and copy it"). **Caught.**

### FC-4 · Export hand-off to XML / OTIO, and an old FC opening the folder
Sequence: export the sequence to FCPXML/OTIO; separately open the saved folder with the pinned old build.
Trace: interchange at plugins-filmcraft/crates/interchange/src/lib.rs:582; old folder reader refuses any layout other
than 1 or 2 (plugins-filmcraft/crates/format/src/project_folder/mod.rs:123–:125); flat files refuse a schema newer
than the old `SCHEMA_VERSION` (fcproj-format lib.rs:133–:135 at 9ed0b22e4e41).
After: export must project, bake or refuse; the old reader refuses loudly.
Rule: §3 FC bullet 5 requires explicit projection, bake or preflight refusal. **Caught** for the editor that knows
the variant. No target plugin has a qualified projection, so the practical outcome is refusal; the chapter should say
that is the v1 behaviour, not an open option.

### PC-1 · Duplicate Layer and Copy Smart Filter (R35 breaker 3)
Sequence: smart object with a Craft filter; Layer ▸ Duplicate; then drag the filter with Alt onto another smart object.
Trace: `Layer::duplicate` clones and `reassign_ids` touches only `id`, `psd_id` and children
(plugins-photocraft/crates/doc/src/lib.rs:893–:906); `transfer_filters` with `copy=true` extends the destination with
clones (plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:353).
After: both routes leave two filters with the same placement ID in one document; lanes (checked JSON params) are
equal copies; pin equal; state equal (intended).
Rule: §3 PC bullets 4 and 5 route all nine `duplicate` callers and the transfer through destination allocation.
**Caught**, but only if the allocation lives in a function every route must call; r2 lists call sites rather than
making the unallocated clone unrepresentable (see required change 2).

### PC-2 · Duplicate Layer ▸ New Document (R08b defect 1)
Trace: plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:649 duplicates, then :682 `add_document` with
no edit commit, so R08b's commit-time allocation never ran and a zero id survived.
After under r2: allocation moves to the copy (§3 PC bullet 4 lists :649); the new document is a "standalone extracted
document" with a fresh namespace and marks derived from the exported set (§3 paragraph 4).
Rule: **Covered by r2**, provided Root is created at `add_document`. The chapter does not say who writes Root for a
document born without an edit; state it.

### PC-3 · Convert to Layers on a smart object whose child has a Craft filter (R08b defect 2)
Trace: plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:304 gives fresh `LayerId`s only on
collision; child placement IDs are scoped to the child document.
After without r2: two live occurrences in the parent can share a placement ID.
Rule: §3 PC bullet 6 imports "the full closure before taking layers or fixing collisions at unpack.rs:50 and :305"
and treats embedded import as its own namespace. **Covered by r2.**

### PC-4 · PSD export hand-off
Sequence: File ▸ Export ▸ PSD of a document with a Craft smart filter.
Trace: `filter_fx` drops every filter without a PSD mapping and only pushes a warning
(plugins-photocraft/crates/io/src/smart_map/export.rs:364, :369); pixel source for the layer is the smart object's
cache or unfiltered plane (R19b Q3, not traced to the end).
After: the PSD has no record of the placement; pixels may or may not include the effect.
Rule: r2's §8 row "B4 Q3 · A · Warning only" is the only mention. No body rule says whether the written pixels must
be the filtered result, whether a warning is enough, or whether export must refuse. **Missed.**

### Summary of attempts
Succeeded or partly succeeded (count 6): EC-1 (state retime), EC-2 (mark rewind, all editors), EC-3 (wrong
citation, no fixture), FC-1 (records and record_high), FC-2 (state retime), PC-4 (PSD). R35's three breakers: EC
identity and FC/PC identity covered; EC/FC retime of state and FC record owners not. R08b's two id defects: covered.

## 2. Disposition sample (count 30: rows 1, 4, …, 88 of §8)

| Row | Input | Vote | Reflected in text? |
|---|---|---|---|
| 1 | R19 D1 | A | Yes, §4 rings and path constructor. |
| 4 | R19 D4 | C | Yes, §3 PC: >10,000,000 forces remap, smaller IDs repeat. |
| 7 | R19 D7 | A | Yes, §3 EC scope and §3 PC "absent target stays missing". |
| 10 | R19 D10 | A | Yes, §1 gain example; bulk only on managed destination. |
| 13 | R19 D13 | C | Yes, §6 GRAY8 128/255. |
| 16 | B1 FC replace | A | Yes, §4 commands.rs:6128. |
| 19 | B1 FC undo | A | Yes, §4 "history … pin exact members". |
| 22 | B1 EC pending | A | **Miss.** No mention of `PendingWrite` binding; §3 cites session_settings.rs:369 only. |
| 25 | B1 PC temps | A | Yes, §4 PC ":626". |
| 28 | B3 duplicates | C | Yes, §3 A8-O1. |
| 31 | B4 Q3 | A | **Miss.** No body rule for PSD export (see PC-4). |
| 34 | B5 EC | C | Yes, §3 EC override map and essential.rs:847. |
| 37 | B6 A | C | Yes, §4 constructor and PC services.rs:237. |
| 40 | B6 D | R | **Miss (rationale).** §4 cited, but §4 has no save-first discussion. |
| 43 | B8 owner | A | Yes, §2 limits and §3 scopes. |
| 46 | B8 transfer | A | Yes, §9 PC "selection ramp". |
| 49 | B9 correction 7 | A | Not checkable; meta-statement with no text to reflect. |
| 52 | B10 residual | O | **Miss.** §9 FC fixture lacks "pack, retain … sole page". |
| 55 | D27 D19.2 | A | Yes, §1 row 26 and §3 EC. |
| 58 | D27 D19.5 | C | Yes, §1 PC exception and A8-O1. |
| 61 | D27 D19.8 | C | Yes, §3 duplicate on load. |
| 64 | D27 D19.11 | C | Partly; §5 says table, §9 request 3 still prefers attachment if cheaper. |
| 67 | D27 D04.3 | A | Yes, §2 publication check. |
| 70 | R22 recovery | A | Yes, §5 snapshot joins. |
| 73 | R22 transfer | A | Yes, §3 walker. |
| 76 | R22 deletion | A | Yes, §5 removal paragraph. |
| 79 | R22 camera | O | Owner named in table only; not in §9 gate list. |
| 82 | D34 F2 | C | Yes, §4 F2. |
| 85 | D08 O2 | R | Yes, §4 PC as footage. |
| 88 | A6-O1 | O | Yes, §4 F1 and §9 request 1. |

Misses (count 4): rows 22, 31, 40, 52. Weak (count 2): rows 64, 79. Arithmetic: 4 / 30 sampled rows miss.

## 3. A8-O1 · the transient alias

- **PC: constructible.** `transfer_filters` with `copy=false` runs inside one `edit_job`: clones are appended to the
  destination (filters.rs:353), the destination is refreshed (:357) and only then is the source removed (:362, :368).
  During :357 two occurrences in one document carry one placement ID. Any per-placement cache, state lookup or guest
  call during refresh sees two owners. `from == to` is refused (:318), so the alias always spans two layers. With
  `copy=true` the alias is not transient; it persists unless allocation is added. If refresh fails, the `?` at :357
  aborts the edit, so the alias never commits, but guest calls inside the refresh already happened.
- **EC: not constructible in the document.** Reorder removes then inserts (effect.rs:918–:928); Duplicate and Paste
  renumber before insertion (:939, :1158). The effect clipboard (`effect_clipboard`, effect.rs:1105) holds groups with
  source UIDs, but the clipboard is never evaluated. Residual: expressions resolved against clipboard content do not
  run. Not an alias.
- **FC: not constructible as a transient; persistent instead.** `move_items` clones the item into a working copy of
  the sequence and replaces it (plugins-filmcraft/crates/edit/src/lib.rs:614) with no evaluation between; Paste
  Attributes (FC-2) and Nest (FC-3) create persistent duplicates, not transient ones.
- Result: A8-O1 is real in PC only. The fix r2 proposes ("Build final topology before refresh") is right. Make it a
  rule for every editor: no evaluation may observe a document revision that fails the placement-uniqueness check.
  Then the objection closes by construction rather than by a per-route test.

## 4. Old readers (builds that have never heard of the stub)

- **EC (craft-libs 842aedc3b7fd, `SCHEMA_VERSION = 2`, ecproj-format lib.rs:66).** Load: `from_json_repaired`
  parses typed JSON first (item.rs:398, :399); `GroupKind` is internally tagged with no fallback
  (props.rs:170, :171), so an unknown `Craft` variant fails the parse before `check_schema` (lib.rs:82) runs. Loud
  refusal, worded as corruption rather than "too new". A schema-3 file with no remaining Craft group parses and then
  fails `check_schema`. Save: never reached. **No silent loss on load or save.** Risk outside the file: old autosave
  rotation on colliding stems, which §4 isolates.
- **FC (craft-libs 9ed0b22e4e41).** Load: flat `check_supported` refuses newer schema (fcproj-format lib.rs:133–:135);
  folder `check_manifest` refuses layout 3 (project_folder/mod.rs:123–:125). Save: an already-open old writer
  can write straight through (commands.rs:5833, autosave.rs:1351), which §4 admits. **No silent loss from a cold open;
  silent loss possible only from a concurrently open old writer**, as r2 states.
- **PC (craft-libs a7dccb62a088).** Load: `migrate` refuses a version newer than target (pcraft-format migrate.rs:25).
  Save: not reached. As footage: EC's old rendition reader refuses newer envelopes; FC's
  (craft-libs doc/src/pcraft.rs at 9ed0b22e4e41, `renditions`) reads a newer envelope and picks `full_composite` or
  `composite`; FC's still decoder then requires a full composite
  (plugins-filmcraft/crates/media/src/still/pcraft.rs:17, :18). With F1 omitting both, old FC refuses loudly. **No
  silent loss**, provided F1 holds; if a new PC emits `full_composite` with stale pixels, old FC shows them silently.
- Old autosave sweeps (EC autosave.rs:100, :192; FC autosave.rs:706, :773; PC autosave.rs:580) can delete new files
  only if names or roots collide; §4's disjoint roots answer this. Not verified by any run.

## 5. Simplicity

Target plugins named across D38 and D27 are a gain/blur class (static scalars, keys), a tracker or transcript class
(D22 records) and a PC static filter. Against that set:

Could be removed or deferred, with the workflow that proves it safe:
- **Canonical payload rules for StubV1 bytes (§2 paragraph 3: hex binary64, byte-sorted keys, base64 outer payload).**
  D38 H39 cuts them: lanes are native, the stub is opaque bytes the host only stores. Proof workflow: EC-1, FC-1 and
  PC-1 copy fixtures compare stub bytes raw; nothing re-encodes them. Keep canonical form only for `held` constants.
- **`held` and `Constant` (§2).** Only needed for a missing native kind with a codec (rows 9b, 16, 17). No first
  target plugin needs a Vec3, gradient or curve. Proof: the gain example (§1) and PC static gain place with zero held
  entries. Defer with the rows.
- **`Root.provenance` and `Adoption` (§2, §5).** Only PC pixel adoption (§6) uses them. Defer until a content-aware
  plugin is a target. Proof: the gain and tracker fixtures never write provenance.
- **Footage receipt F2 (§4).** Until a PC Craft filter is a target for EC/FC footage, F1 (omit composites) alone
  protects downstream readers. Proof: FC-4's old-reader refusal path.
- **Cross-editor static projection (§3 paragraph 4) and portable presets.** No target needs them in v1; refuse.
- **`extensions` map in StubV1.** An unknown-ignorable map with no target user and a 64 × 256 KiB budget; drop until
  a profile needs it. Proof: §2 already says unknown extensions carry no edges.

Must stay: the four-field frame, `EntryPin` with digest, `entry_state_version`, `semantic_profile` and `lanes`
profiles, `retired`, `State = Inline | Detached`, `seed`, `display`, typed `Slot.refs`, the one-walker copy rule,
carrier floors and disjoint recovery roots, the Record table (FC-1 shows a source-owned record has no other home).

## 6. Verdicts

| Section | Verdict | Exact change or what is missing |
|---|---|---|
| §1 Decision | Accept | Lanes in all three editors; row 26 exception is correct. |
| §2 Grammar | Revise | State must be clock-free or declare a KeyClock and be retimed with lanes; drop canonical rules for opaque stub bytes; defer `held`, `extensions`, `provenance`. |
| §2 Limits | Accept | Arithmetic checked: 16 MiB × 4/3 rounded up to 4-byte groups = 22,369,624 B. |
| §3 Ownership | Revise | Replace "placement_high is a projection of the existing allocator" with a session-side monotone allocator per incarnation, written as max on save; one `place_copy` constructor all routes call. |
| §3 EC | Revise | Cite item.rs:389–:391 (compact) as well as :385. |
| §3 FC | Revise | Restore as Copy and rescue must carry Root records owned by the copied item and include `record_high` in the max at recovery.rs:209. |
| §3 PC | Revise | State who creates Root at `add_document`; add PSD export rule (refuse or bake with filtered pixels). |
| §4 Mixed versions | Accept | Old-reader traces in §4 above agree; add an autosave serialise-failure fixture. |
| §5 Derived and undo | Block | Missing: a mark store that undo cannot rewind, consistent with §3; without it EC-2 reuses IDs. |
| §6 Upgrade | Accept | |
| §7 Suite boundary | Accept | |
| §8 Dispositions | Revise | Fix rows 22, 31, 40, 52 (body text or vote). |
| §9 Gate | Revise | See below. |

**Is the withheld durable-write gate the right gate?** Yes in kind: nothing that survives a restart before the
grammar and walkers are frozen and an installed reader reproduces the owner walk. It is too wide in scope: it bundles
recovery-root isolation, PC footage, adoption and shared-result tests into one gate, so the gain example waits on
content-aware and footage work. Split it: gate 1 = stub plus lanes plus disjoint recovery roots plus copy walkers,
proved with the gain example in all three editors and the six break cases above; gate 2 = records and detached state;
gate 3 = footage and adoption. The gate also lacks a uniqueness check at evaluation time, which is what would close
A8-O1 and EC-2 mechanically instead of by route lists.

## 7. Three required changes

1. **One monotone allocator per incarnation, outside undo, for placement and record IDs in all three editors.**
   Replace §3's "projection of the existing allocator" and §3 PC's "Persist Root in DocM" marks with a session-side
   counter written as max on save and raised on load, so undo (EC edit.rs:171, FC lib.rs:1562, PC history snapshot)
   cannot rewind it. Proof: EC-2 fixture, duplicate → install record → undo → duplicate, new ID differs.
2. **Make uniqueness a type and an evaluation precondition, not a call-site list.** Placement clones only through
   one `place_copy(map)` that returns a fresh ID or the same ID for a move; the editor checks placement-ID
   uniqueness on every revision before any evaluation, refresh or commit. Proof: PC transfer with copy=false and
   copy=true, FC Paste Attributes onto three clips, PC Convert to Layers; each must show distinct IDs or refusal and
   zero guest calls on an aliased revision (count 0).
3. **Rule time-bearing private state and close the two unmapped seams.** State is clock-free unless it declares a
   KeyClock, in which case retime moves it with the lanes or the paste refuses (EC Paste Effects, FC Paste
   Attributes); FC Restore as Copy carries the copied item's Root records and record_high; PC PSD export refuses or
   writes filtered pixels with a stated rule. Proof: EC-1, FC-1 and PC-4 fixtures.
