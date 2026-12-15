# R19e · Recheck of the placement record, revision 4

> **Integrator note (Fable, 15 December 2026).** Task R19e, file written 08:36 UTC. Recheck of [D19 revision
> 4](D19-placement-record-r4.md): hold the storage vote; continuity of namespace and proof across an ordinary reopen
> is owed; sections 3 and 5 block. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md);
> dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R19e · pins confirmed by command. plugins-effectcraft `212e73e0a0af`,
plugins-filmcraft `9a5b06ca4b9f`, plugins-photocraft `f488dbacd4bb`, plugins-craft-libs `51a9d4eea55d`.
Sol Medium independent review; source reading and arithmetic only.

Quantities below are counts, including arithmetic inputs and outputs. Dates, source lines, revisions of the
design, section and fixture identifiers, and pins are labels. No builds, fixtures, profiling or delivery ran.

## Writable lineage

For these walks A and B are captured roots, a and b are admissions, and N is the saved namespace.
A local ID means namespace, kind and number. The live lookup must also identify the capture/incarnation
and exact occurrence. This distinction is essential even if the random namespace generator collides.

| Sequence | Steps and identity result under the stated checks | User-visible cost or missing rule |
|---|---|---|
| File-manager copy, open both | Copy bytes with N → admit A as a new fork → admit twin B as another fork → preserve local numbers and rebase each internal closure → issue IDs independently. No duplicate within either document or wrong lookup under capture-scoped resolution. | Both get new addresses. Old tickets and live cache bindings cannot follow. Results may lend under fresh proof and rights. Internal peers remap. Links from elsewhere cannot follow N alone. |
| Save As, keep editing both | Open A → stage fork B → on confirmed success the current writer switches to B → open old A independently as another fork to edit it. No duplicate or wrong lookup if switch is admission-wide. | Save As supplies a branch on disk, not a second live writer. Both existing windows must follow the switch if they are views of A. The draft must say this explicitly. Old jobs retire, queued reads stay pinned, history is rebased, old external addresses do not follow. |
| Restore from backup | Load older A → check original closure, surviving marks and floor → fork → require exclusive destination and expected head or choose a disjoint path. No duplicate or silent retarget in an admitted branch. An old owner absent from backup cannot be recovered by number. | Newer work is absent. Missing required pages or evidence can prevent writable restore. The proposal does not say whether restoring over a newer primary is supported as an explicit replacement distinct from merge. |
| Cloud conflict copy | Provider emits a second file → open each independently → fork each capture → separate destination checks → refuse any union. No duplicate or wrong lookup through these routes. | Users must pick a branch or deliberately copy material. A provider overwrite while the app holds an admission is a separate writer race. The draft gives no concrete ownership/head mechanism for a carrier whose provider can replace it. |
| Read-only, then make editable | Open immutable capture N → request writable admission → validate and fork before issuance → require ownership or a new path. No duplicate through fresh admission and no wrong lookup inside the fork. | Old read-only handles remain on their capture. Document the transition explicitly, including when the button opens Save As or leaves the view read-only. Cross-capture bindings need explicit rebinding. |
| Two windows of one document | Open A as a → attach second view to a → reserve across both views → serialize expected-head commit → losing draft burns its IDs. No duplicate or wrong lookup and no namespace change on view attach. | No fork cost. The other view sees the shared head, and a conflicting draft can fail. Independently opening the same carrier instead gets a fork and needs disjoint ownership to write. |
| Crash recovery beside saved file | Reconcile committed marks and members → admit autosave as untitled fork before creating recovery baseline → admit primary separately → discard dead live tickets. No duplicate or wrong lookup if captures stay separate. | Recovery needs a destination and may have older content or missing pages. The current PC loader reads at plugins-photocraft/crates/ui-egui/src/prefs/prefs_ui/startup.rs:183 and installs with the recovered path at plugins-photocraft/crates/ui-egui/src/prefs/prefs_ui/startup.rs:190. The latter is the admission seam. |
| Paste A → B → A | Capture A → reserve new B IDs before lookup → rewrite complete closure → capture B → reserve new A IDs again. Even pasting its descendant back cannot overwrite an original A ID. No wrong lookup for closed edges. | Copied internal peers survive. Boundary peers require exact authorized occurrences, or visibly broken output/refusal. A round trip must never recover a prior peer by ancestry or ID alone. Copied Results need requalification, and local analysis cache bytes do not travel. |

The duplicate-ID and silent-retarget attempts fail safely under the stated admission and lookup rules. The
user workflow still has gaps in Save As view switching, backup/replica replacement and the promotion UI.
Where required reference or proof outcomes are undefined, the draft supports refusal. It cannot promise a
successful reopen with equivalent behavior.

**Ordinary reopen changes the persisted address.** D19r4 lines 13–27 explicitly fork even on an ordinary
writable reopen, retain local numbers, remap the known local closure (including D46 paths), and persist on
next save or recovery capture. Closing without either write leaves the disk namespace unchanged, so the next
writable admission forks again from the old address. The separate incarnation already retires live tickets.

- Internal peer bindings and Result owner/head references follow the local map in principle. External roots
  stay separate. A local peer remap cannot repair an incoming binding in a different stored capture.
- A live cache lease or job addressed to the old incarnation expires. D40r2 lines 58–75 and 215–218 allow
  reusable sealed evidence to survive a fresh scope when independently rebuilt inputs and grants qualify.
  D19r4 gives no per-field rule for which identity-bearing proof bytes remain stable when a namespace changes.
- Concrete failure to specify: save a Result whose receipt authenticates an owner address containing N.
  Reopen as N′. Rewriting the receipt changes authenticated bytes. Keeping it leaves an old owner in the
  evidence. Rebuilding a manifest and saying “revalidate” cannot decide whether to reuse the old sealed
  evidence through a verified mapping, show historical/unavailable output, or refuse admission. The draft
  does not supply that mapping, a reseal authority, or a class-by-class outcome. Historical page IDs and
  immutable Result revision IDs alone do not resolve it. See D19r3 §6 receipt requirements and D40r2 lines 58–79.
  R46 §One saved binding also needs to distinguish local relative references from explicit external paths.

## Revision and native staging

D19r4 lines 51–57 require a new checked input when content, a joined head or a consumed input changes.
They exclude purely view-only changes via separate D44 witnesses. There is no existing native content-only
counter with those semantics. The 'Required insertion points' table supplies places to validate drafts.
It does not classify existing writers or establish a separate publication counter at any of those sites.

| Editor | Native facts at the pin | Required boundary and effect on the proposed serial |
|---|---|---|
| EC | Selection/state-only closure keeps the project revision at plugins-effectcraft/crates/engine/src/session/edit.rs:85. Queue statuses mutate project entries and bump at plugins-effectcraft/crates/engine/src/render_queue.rs:729 and plugins-effectcraft/crates/engine/src/render_queue.rs:898. Tracker poll writes keyframes and bumps at plugins-effectcraft/crates/engine/src/analysis/tracking.rs:291 and plugins-effectcraft/crates/engine/src/analysis/tracking.rs:355. Availability swaps backed content and bumps at plugins-effectcraft/crates/engine/src/footage/availability.rs:275. | At plugins-effectcraft/crates/engine/src/session/edit.rs:98 publish the new checked head only after private sync. Projected queue status and transport UI stay in session state. Tracker progress stays there too, but actual lane/Result writes and a changed consumed footage backing advance the checked head. Route those external writers through the same publisher. |
| FC | Playhead and follow-selection update session state at plugins-filmcraft/crates/engine/src/lib.rs:1716. Proxy view toggles bump at plugins-filmcraft/crates/engine/src/lib.rs:1064. The render counter subtracts time-display-only revisions at plugins-filmcraft/crates/engine/src/lib.rs:1676. Background mask tracking installs path keys via merged edits at plugins-filmcraft/crates/engine/src/masks.rs:780. | Publish after orphan cleanup at plugins-filmcraft/crates/engine/src/lib.rs:1331 and plugins-filmcraft/crates/engine/src/lib.rs:1364. Keep playhead, selection, display formatting and job progress out of the checked content counter. A proxy switch changing the consumed rendition and tracked mask key writes change the checked input. Render revision subtraction gives no safe content identity. |
| PC | Selection and channel-eye/view updates bump at plugins-photocraft/crates/engine-core/src/doc_state.rs:455 and plugins-photocraft/crates/engine-core/src/doc_state.rs:464. Selection-only undo also bumps at plugins-photocraft/crates/engine-core/src/session/history.rs:45. There is no EC-style render-queue/tracker writer established by these inputs. | Publish checked content at plugins-photocraft/crates/engine-core/src/session/execute.rs:371, with separate selection/view witnesses. UI channel eyes belong to the view. Authored layer visibility and effective mask, Result or backing changes advance the checked input. A selection-only undo leaves that input alone. Clarify D19r4's unqualified “undo, redo.” |

Using the native counters would cause the false conflicts in R44. Private refusal also cannot use native
rollback. EC bumps after restore at plugins-effectcraft/crates/engine/src/cmd/batch.rs:108, FC at
plugins-filmcraft/crates/engine/src/lib.rs:1456, and PC's native history rollback bumps at
plugins-photocraft/crates/engine-core/src/session/history.rs:171. Discard a private draft before public
history, event or cache writes. PC already touches caches and session state before entering the edit closure
at plugins-photocraft/crates/engine-core/src/session/execute.rs:334. A late guard at the final swap is too late.

Even with a new content counter, an unrelated genuine edit, any Result-only publication, or any consumed
input invalidation moves the whole head. D19r4 lines 75–77 and 88–96 expressly reject the stale Change.
A long tracker therefore still conflicts whenever an unrelated edit lands during the job. R44 §4 identifies
this failure. D40r2 lines 72–75 and 257 require unaffected placement scopes to survive unrelated edits.
Putting the global serial outside the digest preserves the possibility of a later semantic hit, but does not
repair the in-flight scope contradiction. A pinned queue read is separate from a live Change. Keep the whole
serial for frozen input identity, and require exact scoped witnesses for Change and affected evaluation
generations. Revalidate the final draft against the current head under the writer guard.

## Validation arithmetic and cadence

Inputs (counts): 5,000 and 50,000 placements, zero records/edges, fixed lanes, 1 visit and 1 expected
hash insertion per placement, 8 key bytes + 1 control byte per slot, no padding. The draft gives 8,192
slots at 5,000 but specifies no capacity rule. For 50,000, using a power-of-two table capped at 7/8
load takes 65,536 slots. Exactly scaling the stated capacity by 10 takes 81,920 slots. Maintaining at
least the original headroom and rounding that scaled capacity up to a power of two takes 131,072 slots.

| Placement count | Visits and inserts per freeze, each | At 2 freezes, each | Reused scratch byte count | Comparisons/s at 60 frames/s and 1 call per placement per frame |
|---:|---:|---:|---:|---:|
| 5,000 | 5,000 | 10,000 | 8,192 × 9 = 73,728 | 300,000 |
| 50,000 | 50,000 | 100,000 | 65,536 × 9 = 589,824 under the 7/8 assumption | 3,000,000 |
| 50,000, scaled alternatives | 50,000 | 100,000 | 81,920 × 9 = 737,280 or 131,072 × 9 = 1,179,648 | 3,000,000 |

Check on admission, before the first derived read of each changed candidate, again before a dependent read
after mutating the checked inputs, and after the last such mutation before publication. EC global light and
Essential sync start at plugins-effectcraft/crates/engine/src/session/edit.rs:61. FC has the sequence
check at plugins-filmcraft/crates/engine/src/lib.rs:1521 and the final swap seams above. PC must gate
in-closure filter refresh and the render at plugins-photocraft/crates/compose/src/render.rs:28.
An overlay-only drag preview uses the existing checked input. A drag with N changed drafts takes at
least N scans, potentially multiple per sample even when history coalesces. A published preview needs a
check even if release is the only undo boundary. Playback over a fixed checked capture takes zero repeat
scans. A tracker publishing new keys during playback can create a changed candidate per poll with new
keys. The per-call comparison tally excludes rights, backing, lanes, graph, proof and page work. No time
or end-to-end memory estimate follows.

## Timed transfer

D19r4 specifies refusal predicates and has an occurrence picker for FC, but it specifies no refusal UI.
Here is the missing outcome contract. In all refusal rows report the affected placement and destination,
including failed lane or port where applicable, preserve source and target, and make any reduced-scope
retry explicit. Bulk/linked-target transfer needs one atomic refusal rule at the command boundary.

| Refused case | What the user should see |
|---|---|
| Nonlinear speed or hold requiring changed lane mapping | Unsupported key mapping for that clip and speed segment. An unchanged media-clock move can still keep its keys. |
| Unsupported reversal | Name the lane and reversed interval. Distinguish eligible EC reversal and unchanged media keys from the refused remap. |
| Ambiguous nested inverse or unqualified instance path | Name the nested occurrence and failed path. Ask for an explicit supported occurrence if available. |
| Unsupported curve/roto lane, missing companion, mask failure or collapsed/out-of-range keys | Identify the lane or mask and failed conversion. Report the full command refused. |
| Unsupported Result projection, uncovered samples or required unverified solve | Identify the track, required support and whether a qualified fresh solve is available. A dropped local analysis cache may rebuild on demand only when it is not required for atomic aligned transfer. |
| Cross-editor live transfer | Report that live timed transfer is unavailable across the named editors. Offer a separately qualified baked delivery only where supplied. |

**Plain copy at a count of 24 frames per second on each clip:** supported authored point lanes can copy
if the clock mapping, companions, masks and required peers all qualify. Equal rate alone gives neither
equal origin and support nor equal source. Shifted origins go through A; computed tracking needs P/equality
or a qualified solve. No computed point/roto schema is verified, so a normal copy with a required computed
track has no guaranteed successful path, even at equal rates. EC and FC native authored-key paths are
cited at plugins-effectcraft/crates/engine/src/cmd/effect.rs:1144 and
plugins-filmcraft/crates/engine/src/clip_ops/common.rs:194. FC's native scaled mapping uses floating
arithmetic and falls back to unscaled offsets for nonpositive span. The proposed rational path must define
its supported equivalence/overflow domain and refusal there. Add a successful same-source equal-rate
authored example and a required computed-track refusal with different sources, in addition to F3.

## Baked PSD

Nearest command is `file.saveACopy` with `layers: false` at
plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:328 and
plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:346. It flattens and calls `save_doc`
at plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:364.
Its current `flattened_checked` bounds the canvas at plugins-photocraft/crates/engine-core/src/cmd/file_cmds.rs:204.
The Rasterize citation at plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1085 reads a Smart
Object cache inside layer rasterization and is correctly excluded.

The proposed verification first checks every contributing occurrence and actual backing under D40.
It builds a clean scratch canvas and independently decodes both the raster layer and merged composite.
Each must exactly match the expected samples after the named lossless RGB encoding, including dimensions,
depth, alpha, profile and allowlisted pixel-only structure. No hidden originals, private payloads, extra
channels, Smart Objects, filter descriptors or links. Guard final rights, base and destination before
publication, leaving the master and existing output untouched on failure. This is an adequate proposed
acceptance check for a pixel-only deliverable. The profile/depth rows still need qualification before enablement.

The file has visibly lost plugin editability when compared with the layered master. A normal hand-authored
PSD with the same raster and metadata can have identical bytes. There is no durable baked-origin marker or
receipt specified for this command. State the distinction in the UI/contract, or require an explicit
versioned provenance receipt bound to actual PSD bytes if a later consumer needs to recognize export origin.

## Added route locators

“Exact” means the cited line is the claimed seam. It does not imply proposed behavior exists. There are
24 table locators and 4 replay locators (counts). All 28 are exact as route/seam references, with 0 moved
and 0 wrong. The Collect Files locator is the comment on the creation block, immediately before the call.

| Route | Opened citations and result |
|---|---|
| EC project template / Essential fragment | Exact. plugins-effectcraft/crates/engine/src/cmd/file.rs:15 entry and plugins-effectcraft/crates/engine/src/cmd/file.rs:23 replacement. plugins-effectcraft/crates/engine/src/cmd/essential.rs:828 export entry. |
| EC Collect Files | Exact. plugins-effectcraft/crates/engine/src/cmd/file_more.rs:480 directory seam (mkdir at plugins-effectcraft/crates/engine/src/cmd/file_more.rs:482), and plugins-effectcraft/crates/engine/src/cmd/file_more.rs:507 project write. The present loop records copy errors and still writes, so use the staged publication proposed in the chapter. |
| EC Save a Copy / XML | Exact. plugins-effectcraft/crates/engine/src/cmd/file_more.rs:117 and plugins-effectcraft/crates/engine/src/cmd/app_more.rs:163 are the separate writers. |
| FC Save a Copy | Exact. plugins-filmcraft/crates/engine/src/commands.rs:2108 dispatches with path switch disabled. |
| FC Simplify Sequence | Exact. plugins-filmcraft/crates/engine/src/sequence_extras.rs:493 opens the clone/prune edit. Native IDs are reassigned at plugins-filmcraft/crates/engine/src/sequence_extras.rs:498. |
| FC Make Subsequence | Exact. plugins-filmcraft/crates/engine/src/sequence_tools.rs:582 slices and plugins-filmcraft/crates/engine/src/sequence_tools.rs:626 clones a qualifying transition. Actual clip allocation is at plugins-filmcraft/crates/engine/src/sequence_tools.rs:606. |
| FC insert/overwrite individual clips | Exact. plugins-filmcraft/crates/engine/src/sequence_tools.rs:683 collects sliced clips and plugins-filmcraft/crates/engine/src/sequence_tools.rs:723 clones a transition. |
| FC templates | Exact. plugins-filmcraft/crates/engine/src/project_tools.rs:694 writes flat bytes, plugins-filmcraft/crates/engine/src/project_tools.rs:724 decodes, and plugins-filmcraft/crates/engine/src/project_tools.rs:732 installs. A self-contained protected capture needs a capable carrier or refusal. Native path rebasing alone supplies no member closure. |
| PC Save a Copy | Exact. plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:328 is the entry. Existing explicit overwrite option requires a protected-copy guard. |
| PC Convert to Smart Object | Exact. plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:315 composes, plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:343 encodes, and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:367 captures grouped children. Single-layer branch routes to the same compositor via plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:230. Cropping/translation after compose creates another candidate before encode. |
| PC already-open batch | Exact. plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:436 copies into scratch and plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:447 dispatches the action. |
| PC layer-tree Alt-copy | Exact. plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/moves.rs:919 copies or consumes. |
| PC artboard add-control duplicate | Exact. plugins-photocraft/crates/engine-core/src/cmd/artboard_cmds.rs:889 copies before insertion and repositioning. |
| Replay entries | Exact. plugins-effectcraft/crates/engine/src/cmd/file_more.rs:655 enters script execution. plugins-photocraft/crates/ui-egui/src/panels/layer_transfer.rs:555 and plugins-photocraft/crates/ui-egui/src/panels/layer_transfer.rs:575 dispatch frame replacement and document copy. plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:938 dispatches action playback. Frame replacement defaults to move and can call Smart conversion at plugins-photocraft/crates/engine-core/src/cmd/frame_cmds.rs:553, so test it before the first child compose as well as at the dispatch seam. |

For the PC Smart Object fixture, failing encode exercises the early exit before native cache insertion
at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:345. Also fail after a successful
encode and child cache stage but before parent publication, then assert no child cache or parent edit
is visible. This distinguishes private staging from merely failing early.

The F11 selection correction is exact. Full declaration wins at plugins-craft-libs/crates/doc/src/pcraft.rs:174
and a missing selected member fails at plugins-craft-libs/crates/doc/src/pcraft.rs:180. EC consumes the
selected composite at plugins-effectcraft/crates/media/src/pcraft.rs:33. FC checks the full flag before
decoding the selected PNG at plugins-filmcraft/crates/media/src/still/pcraft.rs:18. Preserve both the
absent-declaration control and the damaged-full refusal.

## Section verdicts

| Section | Verdict | Required edit or missing evidence |
|---|---|---|
| §1 Native ownership | Accept | Native authored lanes and owner stub fit the stated owner model. |
| §2 Contract and limits | Revise | Add atomic, destination-specific refusal UX, a successful plain-copy profile and an explicit unavailable computed-track profile pending qualification. Specify exact FC rounding and bounds. |
| §3 Identity and landing | Block | Missing durable proof/address behavior through ordinary reopen and a native content/session boundary. Preserve capture-keyed import and mandatory pre-read validation. |
| §4 Publication and recovery | Revise | Define writer claims for alias/provider replacement, Save As view handoff, and read-only promotion. Qualify template carriers and use the recovery install seam. |
| §5 State, Results and history | Block | The join can be staged, but ordinary reopen can strand authenticated Results and unrelated head updates invalidate live work. Define proof reuse/retirement and affected-scope checks with the independent expected-head guard. |
| §6 Footage and export | Revise | Accept the bake verification shape. Define visible delivery status and whether export origin must persist. Keep the positive command gated on qualified profiles and independent read-back. |
| §7 Upgrade | Accept | Retain the D08/D34 amendments before ratification. |
| §8 Dispositions | Revise | Grouped counts reconcile (4 retained + 9 amended + 2 open = 15). Mark the addressed categories as proposals with the remaining gaps in §§2–6. Keep B9 correction 7 unverified. |
| §9 Fixtures and release gates | Revise | Accept as proposed acceptance criteria after adding reopen proof, scoped-job, plain-copy and bake provenance controls. No installed runs or measured cost; all release gates stay closed. |

## Required changes and vote

1. **Define durable continuity.** Preserve the saved namespace on a proven exclusive continuation, or
   specify the complete address and immutable evidence contract for ordinary rekey. Define view-wide Save As,
   read-only promotion and conditional publication under provider replacement. Exercise a signed Result,
   internal peer, external binding and live ticket across a plain save-close-open cycle and a forced twin.
2. **Separate checked snapshots from conflict scope.** Add a native checked-content publisher with a
   per-editor writer classification. Keep selection/view witnesses and affected evaluation generations.
   Allow a long Change to validate its exact scope against the latest head without replaying stale reads.
   Test an unrelated edit, a relevant lane edit, a Result head race, and a failed private draft.
3. **Finish transfer/delivery outcomes.** Pin one supported equal-rate authored copy and the required
   computed-track refusal, with atomic surfaced reasons. Qualify the PSD profile and define whether the
   export promises persistent provenance or only pixel-only structure. Add matching refusal/read-back fixtures.

**Can both leads vote now on lanes plus stub as the storage choice? No.** The reopen/address contract and
the native publication scope affect what the stub can refer to and what saved Results can survive.
