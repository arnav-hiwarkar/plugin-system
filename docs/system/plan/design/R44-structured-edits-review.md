# R44 · Review of structured edits

> **Integrator note (Fable, 15 December 2026).** Task R44, file written 08:26 UTC. Review of
> [D44](D44-structured-edits.md): the job section is blocked; a whole-document base rejects long jobs; 13 of 19
> claimed rows survive. Answered by [revision 2](D44-structured-edits-r2.md). **Delivered, not accepted.** Findings
> are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R44 · pins plugins-effectcraft 212e73e0a0af, plugins-filmcraft 9a5b06ca4b9f,
plugins-photocraft f488dbacd4bb, plugins-craft-libs 51a9d4eea55d (wordcraft 26fd9123a6e3 as cited by D44),
design ed2af48 `cases.tsv`. Opus Medium independent review; source reading only. Pins confirmed by command;
all four worktrees clean. Nothing was built or run. All quantities below are counts unless marked estimate.

## 1 · Source references

D44 holds 64 path:line citations, 57 distinct; the claim of 57 holds. Distinct references were numbered in
order of first appearance and every even-numbered one opened (28 references).

|#|Reference|Result|
|---:|---|---|
|2|plugins-effectcraft/crates/engine/src/session/edit.rs:12|exact, `pub fn edit`|
|4|plugins-effectcraft/crates/engine/src/session/edit.rs:164|exact, `pub fn undo`|
|6|plugins-effectcraft/crates/engine/src/cmd/effect.rs:939|exact, `reassign_uids`; counter written at :943|
|8|plugins-effectcraft/crates/engine/src/cmd/batch.rs:102|exact, atomic restore of project|
|10|plugins-effectcraft/crates/engine/src/cmd/batch.rs:86|exact, `execute_checked`|
|12|plugins-filmcraft/crates/engine/src/lib.rs:1098|exact, `pub fn execute`|
|14|plugins-filmcraft/crates/engine/src/lib.rs:1333|moved: comment line; history push is at :1335|
|16|plugins-filmcraft/crates/engine/src/lib.rs:1560|exact, `restore_history_step`|
|18|plugins-filmcraft/crates/engine/src/commands.rs:1569|exact, `edit_group("Place Clips"`|
|20|plugins-filmcraft/crates/engine/src/lib.rs:1409|exact, `one_undo_step` (keeps prefix on failure)|
|22|plugins-filmcraft/crates/engine/src/lib.rs:1441|exact, `fn checkpoint`|
|24|plugins-photocraft/crates/engine-core/src/registry.rs:16|exact, `pub struct CommandSpec`|
|26|plugins-photocraft/crates/engine-core/src/session/execute.rs:366|exact, scratch-health check|
|28|plugins-photocraft/crates/ops/src/lib.rs:412|exact, `History::undo`; active-job gate is elsewhere (see §2)|
|30|plugins-photocraft/crates/doc/src/lib.rs:57|exact, process `NEXT_ID`|
|32|plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:938|exact, playback `s.execute`|
|34|plugins-photocraft/crates/engine-core/src/action_history.rs:144|exact, `fn consolidate`|
|36|wordcraft/crates/engine/src/session/run.rs:164|exact, `before_doc` snapshot when `spec.mutates`|
|38|plugins-filmcraft/crates/project/src/find/markers.rs:56|moved: enum head; "media time" is at :59|
|40|plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:525|exact, encode call|
|42|plugins-filmcraft/crates/engine/src/commands.rs:2530|exact, `clip.rename`|
|44|plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/structure.rs:124|exact, `rename_layer`|
|46|plugins-effectcraft/crates/engine/src/cmd/layer.rs:145|exact, `layer.setParent`|
|48|plugins-filmcraft/crates/engine/src/commands.rs:3268|exact, `markers.add`|
|50|plugins-filmcraft/crates/engine/src/commands.rs:4272|exact, `effects.setKeyframe`|
|52|plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:353|exact, smart-filter move|
|54|plugins-filmcraft/crates/engine/src/lib.rs:1322|exact, `edit_with_display_flag`|
|56|plugins-photocraft/crates/engine-core/src/jobs.rs:2401|moved: match arm; `Weak::ptr_eq` check at :2404|

Tally: 25 exact, 3 moved by 2 or 3 lines, 0 wrong.

**"FilmCraft already has grouped rollback": confirmed.** `Session::edit_group`
(plugins-filmcraft/crates/engine/src/lib.rs:1374) checkpoints project, state, undo length and redo (:1441),
folds the steps into one labelled step on success, and calls `roll_back` (:1447) on `Err` or panic.
D44 is right to correct GAP1 rank 1 ("FC engine needs grouped rollback"). Two facts D44 omits:
`roll_back` ends in `self.bump()` (:1456), so a refused group still advances the revision; and
`note_transcript_changes` and `fix_media_after_history_change` run inside the group and on rollback, so
observations are not withdrawn. EC has the same shape: `engine.batch` atomic mode
(plugins-effectcraft/crates/engine/src/cmd/batch.rs:66) restores state and then calls `s.bump()` (:108).

## 2 · Apply, undo, grouping and revision per editor

|Editor|Apply|Undo|One step with mid-failure rollback|What "revision" is|
|---|---|---|---|---|
|EC|`Session::edit` → `edit_inner` clones project and state, runs the closure, syncs derived data, skips no-op content, records history, bumps (plugins-effectcraft/crates/engine/src/session/edit.rs:52, :85, :117)|Snapshot swap, refused while a script render host is active (edit.rs:164)|Yes: `engine.batch` atomic (batch.rs:66, :98–:110). Rollback bumps the revision (:108)|`Session.revision: u64` per session (plugins-effectcraft/crates/engine/src/lib.rs:109). Bumped by edits, undo, rollback and by non-user writes into the project: render-queue status (plugins-effectcraft/crates/engine/src/render_queue.rs:732, :898), native tracking (analysis/tracking.rs:361), footage availability (footage/availability.rs:276). Selection-only changes do not bump (edit.rs:85). Separate `ime_revision` (lib.rs:118). Incarnation: `project_closed` token renewed in `replace_project` (session/edit.rs:221)|
|FC|`Session::edit` → `edit_with_display_flag` clones, refuses self-nesting, drops orphan transitions, pushes history, bumps (plugins-filmcraft/crates/engine/src/lib.rs:1318, :1322, :1335)|`restore_history_step` swaps snapshot, reconciles media (lib.rs:1560)|Yes: `edit_group` (lib.rs:1374), `one_undo_step_or_none` (:1429). `one_undo_step` keeps the prefix (:1409)|`Session.revision: u64` (lib.rs:629), bumped by edits, undo, rollback and `bump_view` for proxy toggles (:1064). `render_revision` subtracts display-only changes. Incarnation: `project_instance` (:627) and `document_epoch` (:636). Playhead moves do not bump but can change selection (`set_playhead`, :1716–:1721)|
|PC|`Session::edit` → `edit_with` clones `Document`, runs closure, checks scratch health, installs (plugins-photocraft/crates/engine-core/src/session/execute.rs:315, :334, :366)|`undo_step` refused during an active job; carries current visibility into the restored state when visibility is not undoable (plugins-photocraft/crates/engine-core/src/session/history.rs:22–:25, :59, :185)|No general group. `Session::rollback` takes back one compound step (history.rs:134). Action playback stops on failure with the prefix applied (actions_cmds.rs:938), then folds history (action_history.rs:144)|`DocState.revision: u64` per document (plugins-photocraft/crates/engine-core/src/doc_state.rs:37). Bumped by edits, undo, and also layer-selection changes (:455) and view changes such as channel eyes (:464). Incarnation: `DocId` from the process counter (plugins-photocraft/crates/doc/src/lib.rs:57)|

**Is "base revision" native?** Each editor has a monotone `u64` revision and an incarnation token, so a
whole-document revision exists everywhere. They do not mean the same thing. PC's revision includes
selection and view changes. EC's revision includes render, tracking and footage-availability writes the user
never made. FC's excludes selection. No editor has a per-scope revision, and EC and FC have no selection
generation. D44 line 68 requires "selection, protection, tracking, IME and input generations". For EC and FC
those are new native concepts. A content-only revision that ignores host bookkeeping is new in all three.

## 3 · Ten attempts on atomicity and consistency

Judged by what D44 states (apply steps 1–5, lines 78–98; identity, lines 106–121; jobs, lines 288–292).

|#|Attempt|Result|Basis and gap|
|---:|---|---|---|
|1|User edits while plugin drafts|refused whole|Step 4 recheck; "even an unrelated edit" (line 11). Correct, but see §4 for the cost|
|2|Two plugins publish on one revision|first applied whole, second refused whole|Serialized commit path; fixture B. Sound|
|3|Op valid alone, invalid after an earlier op in the ticket|refused whole|Step 3 validates the final candidate and rejects overlapping writes and delete/use conflicts. Gap: D44 says operations are "ordered" (line 71) but resolves every anchor against the base (step 2). Is a later op applied to the base or to the candidate? The draft does not say. A chain such as "create group, then move layer into it" depends on the answer|
|4|Anchor deleted, recreated with same id|refused whole|Revision advanced. EC and FC ids rewind on undo today (project `next_id`), so the guard is the revision, not the id. Line 92 says "compare immutable roots **or** validated versions". EC and FC undo restores the identical `Arc` snapshot, so root identity alone passes an edit-then-undo sequence that fixture B says must conflict. Require the revision counter|
|5|Undo plugin step after later user edits|applied whole (as a reversal)|Linear history: the user's later steps undo first. The step is nonmerging. PC exception: with "visibility changes undoable" off, undo carries current visibility forward (history.rs:59, :185). A PC023-style step that hides the source then undoes **partially**: layers removed, source left hidden, unless the adapter records the step's visibility. Line 102 says to reject such a profile, but no fixture checks it|
|6|Redo after plugin uninstalled|applied whole|Line 101: redo restores the accepted result without the guest. Gap: placement or record references to the removed package come back with no renderer. D44 does not say what they show|
|7|Ticket creating 100,000 keys|refused whole (Limit) or applied whole: undecidable|"Bounded" and "reserve undo retention" with no number for any profile. EC `edit_inner` clones the whole project once per step, so one step is cheap, but nothing states whether 100,000 is under the limit. A fixture cannot be written|
|8|Publication during playback or export|playback: applied whole. EC export: refused whole|EC render-queue status writes bump the revision (render_queue.rs:898), so any ticket captured before a status change conflicts. FC with selection-follows-playhead changes selection on every frame (lib.rs:1720). A selection-bound FC ticket captured before playback always conflicts|
|9|Background-job ticket after close and reopen|refused whole|Incarnation in the base (line 68, line 121). Native tokens exist in all three (EC `project_closed`, FC `project_instance`, PC `DocId`). Sound if the adapter binds them|
|10|Permission revoked between validation and publication|refused whole (Denied)|Step 4 serializes with revoke and rechecks policy. Revoke after the swap reports completed. Sound|

**Ends partial:** attempt 5 on PC with the visibility preference off. Two more paths can leave partial
effects. A refused Change implemented through the native group paths bumps the revision (EC batch.rs:108,
FC lib.rs:1456). That contradicts step 5 ("revision … untouched") and makes other pending tickets conflict.
D44 steers FC to the private path but leaves the EC path unstated. Separately, PC118 over files: "No undo
across files or documents" (line 339) means a W13 run can finish some files before a later file fails.
The draft refuses only a *promised* all-files result.

## 4 · "No automatic remapping" under a long job

Scenario: a tracker writes 500 keys after a 2-minute job while the user keeps working. Line 11 refuses on
"any revision mismatch, even an unrelated edit or undo". Line 291 says "Recompute only on explicit rerun".
Line 98 says "Never auto-retry".

- **EC:** one content edit, undo, render-queue status change or footage-availability update in 120 s
  rejects the edit. If the user keeps working at all, it is rejected every time.
- **PC:** clicking another layer or toggling a channel eye also bumps the revision (doc_state.rs:455, :464).
  Even a user who only browses the layers panel gets a rejection.
- **FC:** any edit, undo or proxy toggle rejects. Selection-bound tickets also fail during playback with
  selection-follows-playhead on.

In normal use the whole edit is rejected **nearly every time** (estimate). It succeeds only if the user
stops working for the job's length. The user sees two minutes of progress, then a Conflict result and an
offer to run again. The rerun fails the same way. That is a livelock. Its only escape is the "lock editor
for job lifetime" behaviour that fixture G names as the wrong implementation. D38 makes this
central: a Job "ends in a Change" (D38-simple-base.md line 208).

**Narrower base offered?** No. The anchor model (lines 73–76) already records expected values, neighbour
witnesses and exact ticks. That is enough to detect a real conflict at scope level. Line 11 and the D04
amendment ("Any revision mismatch is Conflict", line 383) override it. FC already compares per-sequence
`Arc` identity (lib.rs:1308), so a per-scope check is feasible natively. EC and PC need a per-object or
per-lane generation.

## 5 · Operation lists and row recount

**Rule (R44).** Take XAE, XPR and XPS rows with status `gap` or `routed-native-change`, assigned to GAP1
rank 1 by GAP1 "Recount rules". Reproduced: EC 24 (19 + 5), FC 16, PC 35 = 75, matching D44. Drop rows
whose needs contain a GAP1 deferral token (GAP1 "narrower planning estimate" word list). Count a row
only if every document change its check names is an offered D44 verb × target for that editor.

|Step|EC|FC|PC|Total|
|---|---:|---:|---:|---:|
|Rank-1 rows|24|16|35|75|
|After deferral screen|8|10|35|53|
|Covered by the offered verbs × targets|5|1|17|23|
|D44's 19 claimed rows that survive|4|0|9|13|

- EC covered: T-AE-068, T-AE-022, AE057 T+C, AE058 C. AE100 C is read-only and needs no operation. AE066 C
  needs persistent tags, which D44 calls separate.
- FC covered: PR012 C only (set keys; also needs the gesture package). D44's FC 4 all fail. PR010 T+C
  carries `markers`, a GAP1 deferral token, and D44 does not argue the lift. PR001 T+C needs "recipe
  composition", which is **not one of the 8 verbs** (line 162).
- PC covered 17: the 9 D44 claims plus T-PS-010, T-PS-018, T-PS-020, T-PS-021, PC012 T, PC060 T+C and
  PC029 C. These use the same layer, pixel-payload, adjustment and mask offers. PC060 has the same
  recomposition shape as the credited PC023, but D44 leaves it out without a reason.
- PC118 T+C is rank 4 (route contains W13), not structured edits, and also relies on no verb.

**Are 8, 8 and 7 enough for 19?** No. They support 13 of the 19 claimed rows. The other 6 rows rest on a
missing verb (PR001, PC118: 4 rows) or an unargued deferral lift (PR010: 2 rows). The same vocabulary
supports 10 rows D44 does not claim (23 − 13).

**Three missing operations that block the most screened rank-1 rows:**

1. PC channel create/set (alpha and spot channels): 6 rows (T-PS-004, T-PS-005, T-PS-011, PC116 T+C,
   PC054 C).
2. PC layer clipping relation set: 3 rows (PC059 T+C, PC057 C).
3. A tie at 2 rows each: FC clip-source replace keeping identity and offsets (PR004 T+C), and PC
   guides/artboards as document settings (PC103 T+C).

File inputs for bracket merges block 4 rows (PC038 T+C, PC055 T+C). That is an input grant, not an
operation.

## 6 · Simplicity

D44 gives no author-facing code. It gives only `Edit<Clips>`, `selection().all::<Clip>()` and a manifest
form (lines 153–158). The smallest plugin that adds one marker or one layer must handle these concepts:

1. entry command
2. `document.read` grant with kind, scope and fields
3. `document.edit` grant with kind, scope, fields and verbs
4. scope kind (selection, named or document)
5. read projection and typed handle
6. parent gap or insertion witness
7. local name for the creation
8. typed `create` builder
9. clock or tick for a marker, under the admitted clock profile
10. returning the Change
11. the 10-way outcome (success plus 9 refusals, line 96)

That makes 11 concepts (count). Code length is an estimate of 12 to 15 lines; D44 states none.

**Could the ticket be invisible?** Yes. Base, scope and principal are already host-owned (line 62). The SDK
can make the builder *be* the Change. `fn run(edit: Edit<Markers>) -> Result<()>` with
`edit.add_marker(at, name)` would do it. The host would derive the gap from the bound handle and the grant
from typed use (line 158). Refusals would show in host UI, so the author sees only `Ok` or one `Refused`.
That leaves 5 concepts (entry, typed edit handle, read, one builder call, return). D44 points this way
but does not state the author surface. The D04 amendment exposes all four fields as contract text.

## 7 · Verdicts

|Section|Verdict|Exact change or what is missing|
|---|---|---|
|Decision for revision 3|revise|Replace "Refuse the entire Change on any revision mismatch, even an unrelated edit or undo" with "Refuse the entire Change when any anchored witness, the scope projection, the incarnation or an authority generation changed; the document revision is a fast path only"|
|Native facts|accept with corrections|Fix 3 moved lines. Add that EC `engine.batch` also has grouped rollback, that both native rollbacks bump the revision, and the per-editor meaning of revision in §2|
|One ticket and one apply rule|revise|State whether ordered ops apply to the candidate or the base. Change "immutable roots or validated versions" to "and". Forbid native rollback paths that bump on refusal. Give a numeric limit per profile|
|Identity across history|accept|—|
|Reading and approval|accept|—|
|Vocabulary and limits|revise|Add a recipe or compose verb, or drop the 4 rows that use it. Record PC channel and clipping-relation targets as offered or as blocked|
|Row accounting|revise|Restate as 13 (EC 4, FC 0, PC 9) under the GAP1 screen, or argue the PR010 lift and the verb. Explain why the 10 covered, unclaimed rows are excluded|
|Three case walks|accept AE063 and PC023; revise PR010|PR010 relies on lifting the `markers` deferral|
|Jobs, strokes and recorded actions|block|Missing a way for a long job to land while the user works (§4). Partial W13 results across files are unstated|
|Native sequence|accept|—|
|Proposed fixtures|revise|Add: a job lands under unrelated edits; a refusal leaves the revision unchanged on EC; PC undo with the visibility preference off; a limit boundary at a stated key count; edit then undo conflicts with root-identity comparison disabled|
|Exact amendments|revise|D04: replace "Any revision mismatch is Conflict" as in the first row. D18 text stands|

**Three required changes**

1. **Scope-level freshness.** Conflict only when an anchored witness, the scope projection digest, the
   incarnation or an authority generation changed. Keep the whole-document revision as a fast path only.
   Add a fixture where a 500-key tracker lands while the user edits an unrelated layer, and conflicts when
   the user edits the tracked lane. Without this change, jobs and long tools almost never publish.
2. **Accounting matches the vocabulary.** Either add a compose (recipe) verb and argue the PR010 marker
   lift, or restate the estimate as 13 (EC 4, FC 0, PC 9). Move PC118 to package 4. List PC channels and
   the clipping relation (9 rows) as blocked or offered.
3. **A testable apply rule.**
   - Define in-ticket ordering semantics.
   - Compare a revision counter, not root identity alone.
   - Forbid refusal paths that bump the revision (EC batch.rs:108, FC lib.rs:1456).
   - Set a numeric expansion and key cap per profile.
   - Require a PC adapter that records visibility in the plugin step, and add the matching fixture.
