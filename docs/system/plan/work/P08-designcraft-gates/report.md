# P08 · DesignCraft acceptance for DoubledWords

**Verdict (a), on paper. Convert DC063 for TX-R1.** X66 carries over if the
whole finding list is joined to a second oracle for the whole threaded layout.
The finding oracle cannot distinguish correct text from stale composition. A
fresh reference composition of an independently edited model supplies the
missing observation. The layout lesson applies to this test without changing
the X66 template.

`xtask products docs --sample` lists 100 DesignCraft rows, including DC063.
The study describes a scoped find and replace panel. The existing join already
asks for a cross-frame find, an exact replacement and stale-scope refusal.
The reviewed deletion behind that workflow fits TX-R1. DC065 stops at
previewing a match. DC098 starts with an external reviewer's supplied edit.
The checker has to both find its own occurrence and propose its exact fix.
The submitted study changes only DC063. It covers the one reviewed deletion
and its DesignCraft side of pair acceptance. General Find/Change remains open.
[Source study](../../../../redesign/apps/designcraft.tsv#L64) · [Installed row](../../joins/designcraft.tsv#L45) · [Roadmap](../../../roadmap.md#the-text-pair) · [X66](../../README.md#L52)

## Source to output

**Public, 2026-12-13 UTC.** Adobe's Exchange URL for DC063 returned only a
JavaScript shell. The named product's exact behavior and availability remain
unverified. Adobe's Find/Change instructions show scoped search, finding the
next match and replacing that match. The spelling instructions show finding
repeated words in a selection or a threaded story and deciding individual
corrections. The frame manual shows
one story continuing across linked frames and an overset indicator when the
story has run out of frames. These are native workflow references. The
DoubledWords predicate and the trusted proposal come from the kit example.
Access was to the relevant text excerpts in each manual and the full
one-line Exchange reader response. [DC063 Exchange listing](https://exchange.adobe.com/apps/cc/534dbaf4) · [Find/Change](https://helpx.adobe.com/indesign/desktop/language-and-proofing/glyphs-characters-and-expressions/find-and-replace-with-text-patterns-grep.html) · [Spelling](https://helpx.adobe.com/indesign/desktop/language-and-proofing/spell-check/check-spelling.html) · [Threading and overset](https://helpx.adobe.com/indesign/desktop/add-and-manage-text/add-and-import-text/thread-text-frames.html) · [SDK example](../../../sdk-examples.md#f-doubled-words-a-textchecker-with-a-fix)

Native seams below are **source**, all at `plugins-designcraft@3352c3c78dcb`.
The adapter, SDK calls and the observations through them are **paper**.

| Workflow and SDK operation | Pinned seam and permission family | Output to observe |
|---|---|---|
| Find the repeat in selected text and reveal a hit across frames. `text.checker`, `text.selection@1`, `para.anchor`. | DC-01/06/09/31. `Story` in `crates/doc/src/story.rs:143–162` owns bytes, runs, ordered frames and a compose revision. `validated_story_of` in `crates/engine/src/cmd/text/caret.rs:65` validates the target. The scoped native comparison is `find` and `find_next` in `crates/engine/src/cmd/find.rs:636,840–878`. `document.read` for selected text and admitted roles. | One projection of the admitted story interval through two or more frames. Both pieces of a cross-frame highlight resolve to one logical finding. A frame edge never creates a paragraph flag or a gap. A blank reply leaves no package findings or targets to reveal. |
| Review a deletion and Accept it with tracking on. `Propose<text::ReplaceRange>`, `cx.fix`, `text::Fragment`. | DC-02/03/04/05/08. `delete_selection` in `crates/engine/src/cmd/text/edit.rs:297–321` routes body-text deletion to `mark_deleted_reporting` in `crates/engine/src/cmd/changes.rs:11–31`. `changes.list` at 125–138 reports run spans. `check_editable` in `crates/engine/src/cmd/thread.rs:59–64` is a frame and layer check. `Story::replace` is a raw mutator. Its `story.replaceRange` caller at `crates/engine/src/cmd/text.rs:163–196` physically replaces bytes. Use the tracking-aware primitive in the private draft. `document.read` and `document.propose`. | One private diff. One exact native deletion on approval. No direct guest edit. Before publication, recheck the whole affected thread and its write eligibility, including locked ancestors. Different styles on the removed bytes show which overlap won. |
| Observe line flow and overset. `textlayoutread` is the scoped read shape under `document.read`. The verifier probes native output with host authority. The checker itself receives selected text only. | DC-06/07. `Line`, `FrameText`, `ComposedStory` in `crates/compose/src/lib.rs:229–241,289–308,344–351`. Cold entry `compose_story` at 1606. Reuse route `compose_traced` at 3877–3890 and `Cache::get` in `crates/compose/src/cache.rs:262–267`. `story.get` in `crates/engine/src/cmd/text.rs:200–212` reports aggregate line count, overset byte and scalar count using that cache. | Observe the actual warm layout consumed by each normal route. Compare every frame and ordered line plus overset to the cold control. A correct total line count can coexist with stale last-frame contents. |
| Abort a returned error before publication, then exercise history. These are host actions with guest permission `none`. | DC-02/03/07. `Session::edit` assigns document and selection at `crates/engine/src/lib.rs:1151–1182`. The error branch at 883–889 calls `record_undo_step`. Success reflow, history and journal run at 910–932. `push_undo` at 1198–1202 consumes redo. `guarded` in `crates/engine/src/guard.rs:180–198,253–266` passes through returned errors and restores selected state on panic. `edit.undo` and `edit.redo` in `crates/engine/src/cmd/edit.rs:276–319` restore document and selection. | Keep the draft detached until composition and validation succeed. Compare single-step live history on success. On the injected returned error, require the whole pre-action state and existing redo to survive, even at observer and writer boundaries. |
| Save and open the native result in fresh processes with the provider absent. Host actions with guest permission `none`. | DC-11. `file_save` in `crates/engine/src/cmd/file/save.rs:19–76`, `file_open` and `read_document` in `crates/engine/src/cmd/file/open.rs:72–86,121–125`, and `write`/`load` in `crates/format/src/lib.rs:36–60,88–110`. The writer compacts assets and rebuilds a typed archive. | Independently parse the closed `.designcraft` archive, then compare the actual reopened native model, marks and composed thread with the retained artifact. No provider dispatch, mark, proposal or live authority is restored. |

**Source gaps.** `ChangeMark` in `crates/doc/src/attrs/enums.rs:89–97` stores
only a mark kind. `changes.list` emits one row per native run, without
an author or group ID. The L2 route must retain one logical native
author-attributed group across dissimilar runs, as required by the text
contract. It cannot claim that the mark union alone proves the group.
`smart_reflow` in `crates/engine/src/lib.rs:1031–1119` is a void success pass.
It handles the primary story's automatic page creation/removal and ignores
one autoflow result at line 1094. It is a seam to extract, so a returned
mid-reflow failure requires an adapter hook and a fallible private composition
path. The pin has no such proof. Desktop IME enters through `ime_event` in
`crates/ui-egui/src/canvas/ime.rs:57`. The headless `ime` path is in
`crates/mcp/src/headless.rs:228–251`. Both are inputs to a future shared
composition guard. [Text contract](../../../document-api.md#75-text) · [Tracked change contract](../../../document-api.md#deciding-tracked-changes) · [DesignCraft obligations](../../../apps/designcraft.md#7-required-changes-to-the-app)

## Acceptance contract

**Paper.** Use P07's projection, finding and review oracles and boundary
receipts for the common behavior. Keep the canonical tuple exactly as P07
defines it, including the rule, evidence range, absence of related ranges,
and one empty-fragment replacement. Use its per-byte style and tracked-range
comparison for native adoption. The frozen P07 source is
`plugins-home@a5b1559a0157:docs/system/plan/work/P07-wordcraft-gates/report.md`,
SHA-256 `508a7ca202ac7f88099689d7fd558816d33502b75f70fc0becc21a63825287ad`.
The following requirements add the DesignCraft layout and the RB11/RB12
discriminators. [P07 oracle](../P07-wordcraft-gates/report.md#independent-oracle-paper) · [P07 receipts](../P07-wordcraft-gates/report.md#boundary-receipts) · [RB11](../RB11-p07-review.md) · [RB12](../RB12-p07-review.md)

**Projection and authority.** A selected story interval may include two frames
with a split between parts of one finding. Obtain scope from the selection
and permitted structure, with zero context. Map native byte ranges to one
logical paragraph exactly once. Check exact guest bytes, flags, legal local
offsets and evidence maps before checking marks and edits. Grant the checker
only the selected bytes and proposal authority. Try direct edit under the
same grant and require `Denied` with the live state unchanged. In the layout
witness the selection ends before overset, so it has a false right flag. Test the
true whole-paragraph flags on separate, fully visible paragraphs. Source
offsets, overset text and the withheld twin contents stay with the verifier.
A viewport cut with a missing neighbor may have one or both flags clear.
An atomic field or omitted range creates a barrier. Test projected structure
and marks for both hidden twins, and retire a pending review if only its first
word becomes protected. [Text projection](../../../document-api.md#75-text)

**Layout reference.** Before dispatch, assemble two immutable native models
in the harness from the fixture source. Keep the first as the original. In the
second, apply just the oracle deletion to the native per-byte mark map and add
the one native logical change with the fixture author. Preserve original bytes,
all other formatting, references and IDs. The harness constructs this model
directly without running the candidate edit, its adapter or any guest code.
Freeze a known-good reference composer build and run full `compose_story` on
each independent model in an isolated process with cold font resolution and no
incremental composition trace. Compose all frames from the story start. For
this restricted plate the independent cell-width oracle below also checks
painted word placement and overset. Validate the cold control against that
arithmetic before invoking the system under test. The cold reference shares
native shaping and line-break semantics. It independently tests whether the
host composes the right version at the right boundary. It does not certify
the compositor for typography beyond these fixtures.

Freeze exact font bytes and face indices (see witness), face mapping and
shaper/composer versions. Require exact faces with no ambient substitute.
Freeze locale, script, bidi policy and paragraph direction, feature flags,
axes, sizes, line-break mode, kerning, leading, hyphenation, grid, geometry,
measurement and baseline origin. Manual frames keep fixed positions and
sizes. Disable automatic page growth, auto-size, columns balancing, wrap,
optical alignment, justification, line and paragraph keep rules for the
witness. Preserve tracking. Compare the actual native composed object used
by each route while the original cached layout is warm. Capture it before
querying a helper that could force a fresh compose. Do the same through Undo,
Redo and reopen. Require the expected layout revision for that actual
committed snapshot. Canonicalize process-local IDs to fixture keys. Compare
thread order and page/frame keys, frame box, native frame byte coverage and
all ordered lines by column, source range, visible clusters with original byte
locations, and owner-local baseline endpoints. Use integer micro-points
(round once to the nearest 0.000001 pt) in the frozen numeric profile. Compare
the overset flag, first unplaced admitted source byte, and exact unplaced
suffix in the trusted observer. Also compare last-frame visible line contents
independently of the overset field. Require the native overset indicator
and Review navigation to agree with the observed layout. Positive controls
change the last frame and overset. One clears the overset. One shifts its
first byte while leaving a tail. A test that only reads `story.get` or
recomposes the adopted model itself as the observed result can miss stale
presentation. [Layout read contract](../../../document-api.md#75-text)

**Adopt, history and failure.** Inspect the private draft after recording the
native mark and the candidate selection and before publication. The live
document, selection, history, revision, dirty/save state, layout and
publication records still match the baseline. Normal Accept marks exactly
the selected overlap as one native deletion by the fixture's host user and
places the caret at the start of the deletion, with the applicable native
frame and affinity. Compare the underlying bytes plus the exact native
author, range and group from the model and review data. Distinguish a
display overlay from saved native state. Native Undo restores the pre-accept
document, selection and layout. One Redo restores the adopted counterparts.
Live revisions and layout generations follow the host's normal Undo/Redo
advances. Old acceptance identities stay retired. Immediately after native
typing in a separate paragraph, accept a current review. One Undo leaves the
typed character in place. The second Undo removes it. Two Redos restore both
actions. Barriers establish the action order, with no wait for a coalescing
timer.

Run a separate failure branch from a baseline with a nonempty, distinguishable
redo entry. Create the entry by making then undoing a known native edit in a
non-target story. Observe its snapshot and selection before the test. In the
attempt under test, record that the actual draft-native change has written the
proposed tracked range and moved the candidate selection. Stop the regular
reflow path after at least an earlier frame is computed but before the final
frame and overset result are available. Inject a unique typed returned error
there. Bind those milestones to the same attempt with barriers. Require the
injected error at native Accept and compare to the state immediately before
the attempt. The equality includes every story, track group, thread/page,
selection and affinity, undo and redo entries and their order, dirty/save and
committed layout state, pending IME and its native history join, scheduled
autosave, committed observer events and document command journal. Observe
attempt-time publication as well as settled state. Drain known queues at driver
barriers. Require zero provisional edit events, journal entries or writer
requests. A diagnostic error receipt is expected. Verify redo by playing the
original sentinel forward on a separate observation branch. Retry from a
fresh current review with injection disabled and require the normal success.
Show the production review dispatcher and checks are otherwise the same.
A typed early refusal alone cannot pass the fault case.

**Persist.** Save to a closed native `.designcraft` ZIP. Freeze the schema and
save options. Use the same native filename in independent roots to avoid a
title-only diff. Include an opaque v6 record and a referenced embedded asset
on a different page. Compare retained entries by name and exact uncompressed
bytes. Require the other parts to equal the independently edited native
control after decoding, with only documented save stamps normalized. The
ordinary native writer renders page 1 for its preview at a 320 px long edge
(`crates/engine/src/cmd/file/bytes.rs:75–88,115`). Freeze those settings and
require the same preview entry and pixels when the reference renders it.
Decode the actual closed file with an
independent reader. Require the underlying native text bytes, tracked group,
logical deletion and its author in the file. End the process that performed the
edit. Open those exact bytes in a fresh desktop process and a fresh headless
process with the package uninstalled and no recovery entry. Check the same
tracked state, final reading stream, line layout and overset. Observe zero
guest dispatches and no findings, reviews or reusable approvals. A reopening
test based on an old tab, a history object, or only the final visible text
could accept an untracked save.

**Receipts and routes.** Apply P07's boundary receipts to each credited
installed desktop and headless route. Before drawing, freeze kit and
package/module digests, hosts, drivers and driver hook, the oracle and
constraints, exact fonts and shipping authorization policy. Record Rust
`char::UNICODE_VERSION` for the guest and oracle and require agreement.
Distinguish the **attempt** from its check request, lazy-resolution request
and acceptance identities. An independent verifier captures the exact bytes
at each actual dispatch, reply, displayed diff, draft and adopted native
snapshot, normal layout consumer, writer input, closed file and reopen read
as applicable. It recomputes SHA-256 and matches digests, receipts and
canonical contents to the same route, target and attempt. Require every
applicable stage exactly once per call or native action, with explicit
absences for refusals. Reject omitted, duplicate or unmatched records.
Failure receipts bind the actual injected stage and both compared state
snapshots. Hash equality for identical content cannot detect identical
bytes relabelled before the independent capture. Compare attempt identity
at live admission even when all content and authority are equal. A guest
may memoize the semantic result if it reconstructs current request-bound
evidence and fixes. A second frozen lazy test subject uses the same rule
with a lazy replacement key. Only its `resolve` exercises pending lazy
fixes. Keep its digests and receipts separate from unchanged DoubledWords.
The row binds the exact UTF-8 bytes from the `## Acceptance contract`
heading through the byte before `## Validation` in this report.
[Adapter request lifetime](../../../adapter.md#510-per-keystroke-providers)

## Held draw and feasibility seed

**Paper.** For qualification, draw only after freezing the subjects above.
Record the seed, expanded fixture, private source maps and action order.
Independently permute paragraph order and race branches, select different
three-letter prefixes and tail words, offsets (1–12 ASCII bytes before the
supplementary scalar and before the decomposed prefix), distinct style
canaries, target tab, and which overlap goes first. Keep the structural
constraints below in every draw. Start branches from the prescribed
baselines and keep their explicit positive controls. Use the same
fixture keys and source bytes in both editors for the common tests. Keep
native line coordinates and process-local handles local to each editor.

**Explicit witness seed `P08-1213-oak-ash-07`.** The tables below are the
expanded seed record. Use the listed order on desktop and reverse
independent branch order on headless. The reviewer must make a fresh draw
for qualification. Use mono JetBrains Mono Regular at 10 pt, face index 0,
from the pinned `assets/fonts/JetBrainsMono-Regular.ttf`, SHA-256
`2e6fd0d7e91550b3ed2b735d4312474362c4716edc4fc0577a0f61ed782d5aed1`.
Witness aux faces are Noto Sans Hebrew Regular and Noto Color Emoji, both at
index 0, with observed file digests
`0cdefaf8efd47045f6820928eba84db5bed7557539328952b5f828315485e02ee`
and `15671215ab769fdc7162a045d56fd7d7e477c51b04e6b3c761d914d8fdd6cc44`.
They qualify fixture construction only after native face resolution matches.
The layout witness uses only the pinned mono face. At 10 pt all used Latin
lowercase letters and space have 6 pt advance. Fixed first baseline 10 pt,
explicit leading 14 pt, zero insets, 18 pt frame height. Use left alignment,
greedy single-line breaking with unscaled spaces and no kerning or ligatures.
One line fits: its baseline plus 3 pt descent is below 18 pt and the next
baseline would be at 24 pt. Put F1, F2 and F3 on page keys P1, P2 and P3 with
top left at (36,36) pt on each page. Their widths are 75, 51 and 51 pt.
Use style color IDs red, green and blue for the three repeat words, with
two distinct colors for the intervening spaces. They leave advances equal.
The footer in a different story is retained and has a pre-existing revision.
Capture the linked page and frame records unchanged. Keep both layout
controls on each draw. In varied draws with a different number of prefix
words, F1's width is 6 pt times its required cell count including one
trailing space, plus 3 pt. F2 and F3 retain 51 pt widths. Wrap and
overset properties are admission checks against the frozen reference.

| Witness | Required exact outcome or constraint |
|---|---|
| Main story `oak ash the the the elm fir yew`. Select bytes [0,27) in frames F1–F3. Use overlap 1 then 2, on separate copies. | `(a,b,c)` = (8,11,15), (12,15,19). Overlap 1 crosses the F1/F2 boundary. Before, visible words by frame are `oak ash the / the the / elm fir`. Overset starts at source byte 28, suffix `yew`. After either choice the words are `oak ash the / the elm / fir yew` and overset is empty. The tracked byte interval distinguishes the two identical final reading streams. The old F3 has `elm fir` and lacks `yew`, even if the other frames were refreshed. |
| Same plate with ` dog` added after `yew`. | The first overset byte moves from 28 to 32, suffix `yew dog` to `dog`. The post-edit F3 must still draw `fir yew`. An implementation blindly clearing overset on success fails. |
| Change `the` at [8,11) to `one` with the same-length, unequal-folded token. | In a driver-owned clone, substitute evidence at the same live document/target, public revision, story cache counter, generations, layout stamp, selected byte span and deletion bytes. Observe those equalities in the actual admission states. The old [11,15) review gets `StaleRevision` and zero further changes. The fresh list has only (12,15,19). Its review applies once. The frozen driver hook injects the snapshot into the actual admission path. A shipping-equivalent replay with the hook absent remains open at the pin. |
| Whole and clipped `the the` from `the theater` and `breathe the`. Bare `the the` and interior ` the the ` with both flags clear. Repeat both under a grant withholding paragraph structure. | Whole produces (0,3,7), left-only, right-only and neither bare variants are empty, and (1,4,8) survives with both flags clear. Include a second unadmitted story `skip skip`; no window, mark or fix may name it. The first two positive calls to the same instance have different canonical tuples. |
| `retina 🙂 Ink ink`, `xy e\u{0301} café café`, `été été`, and LTR `id ` / RTL `שלום שלום` / LTR ` go`. | Full tuples at (12,15,19), (7,12,18), (0,5,11) and (3,11,20). Give the two RTL words different fill and accept this hit in a separate clone. Verify exact logical deletion [11,20) and group; visual order can delete the wrong styled copy while keeping the same visible word. |
| `is is the the` and `10 10 ink ink`. Separate paragraphs `x x id id`, `é é id id`, `the, the, id id`, `Été été id id`, `cafe\u{0301} cafe\u{0301} id id`, and `α\u{0345} α\u{0345}`. | Whole-list comparison. The two-letter and numeric positives catch three-scalar and alphabetic-only gates. Both one-scalar repeats are empty for their token. A byte-length test flags `é é`. Punctuation, non-ASCII case-fold and normalization shortcuts add hits. U+0345 is alphanumeric under the frozen tables, so the last paragraph has (0,4,9). |
| For each separator tab, two U+0020, U+00A0 and U+2009, use `the<separator>the id id`. Also use `red  red x\tthe the\u{a0}x ink ink\u{3000}x`. | A negative between equal eligible tokens plus a valid finding after it. The final paragraph includes positives immediately after a tab and immediately before U+00A0 and U+3000. ASCII-only whitespace tokenization fails. In the pure scan, also use all 24 non-U+0020 whitespace scalars from Unicode 17.0.0 as interior separators and as outer boundaries. Native typed paragraph breaks stay outside single-piece host fixtures. |
| Two twins of `go go the <omitted>the end`, with hidden native conditional spans `HID` and `private17` (`Document::conditions_hide`, `crates/doc/src/lib.rs:262`). Protect only the first word on another valid review. In `is is the the ink ink`, inject one protected native custom text variable between `the ` and `the` (`var_char`, `crates/doc/src/vars.rs:8–15`). | Both visible pieces and roles are equal across twins, with (0,2,5) on the left only. Concatenation would falsely add (6,9,13). Send no hidden span length or original offsets in guest data. With the atomic field, keep `is is` and `ink ink`, lose the middle repeat and expire its review. Compare exact post-setup state on stale review. On a separate copy lock just F3 before dispatch, admit the positive evidence and require `Locked` at the expanded-effect gate with no changes. The unlocked copy still adopts once. |
| `red red red red red red`, then pages containing 129 and 130 copies of `été`, single U+0020 between copies, no extra whitespace. | A normal list of 5 findings. All 128 findings on the 773-byte page (last triple (762,767,773)). On the 779-byte page require `TooLarge` and zero partial marks/fixes. Non-finding budgets are nonbinding. Layout these controls in separate fully visible paragraphs with no page subdivision of the admitted provider response. |
| Start each refusal branch with a valid current positive. Native edit a disjoint footer, switch to an identical tab, select away and back, revoke and restore read, and change protection in separate clones. On each selection and grant branch, hold an eager check, then independently hold a lazy fix resolve from the frozen lazy subject. | Original evidence receives `StaleRevision` or `StaleAnchor` at admission as appropriate, or an already retired route yields the recorded typed refusal with no stale display. Retired input never yields a result, Review diff or edit. Compare the state after the setup action, then project and review afresh. This slice uses exact revision admission even for a disjoint native edit. |
| Refresh A then B on one instance with the same document, revision, selection, scope, grant generations, flags, bytes and result. Retire A, deliver its authentic reply and receipt at B's live admit point while B is pending, and then release B. Repeat the challenge at the adoption boundary with A's retired approval and B's current review. | Different request identities, actual live refusal of A and no mark, diff or native change on A. Only the genuine current B succeeds. Also substitute an authentic foreign-scope receipt with identical guest bytes. Check receipt fields and native matches separately. A same-bytes, same-scope cache guard cannot pass both substitutions. |
| Pending replacement preedit `zen zen` intersects the reviewed target. Cancel and commit on separate copies, and invoke the real IME gate on an otherwise-current attempt. | Deferral, zero exposed preedit bytes, typed `Busy` at the otherwise-current gate, intact IME/typing history and no premature publication. Retired attempts stay inert on cancel and commit. After native commit, check newly admitted bytes against the oracle and require a new review. A case already stale for another reason cannot claim this observation. |
| In a different paragraph type `z` and immediately review the current layout target. In the fail branch edit the foil footer to `redo-mark`, Undo that edit, select the thread and review again. Start the failure when the draft mark and caret changed and F1 has composed, before F3 finishes. Use one independent fresh positive retry. | Two independently reversible actions in the typing branch. In the failure branch, native selection before the attempt is a range with distinct anchor and focus and redo contains the foil document. On injected error the live comparison is exact, including the ability to replay the original foil redo. Reflow-only caches and partial annotations cannot survive. |

**Measured witness scope.** The scratch model reads the exact native font
metrics, then derives line word order and overset without native code. The
space advance and three width/height calculations show that the layout
constraints can coexist with the exact scan ranges. The rest of the seed
uses independent copies with the shared document and authority fixtures.
The adapter, authored group, fault hook and actual frozen cold-control
render on an installed host remain pending. Until those exist, exact native
frame ranges, baseline and shaping equality are test requirements rather
than measured outcomes. If the cold native control disagrees with the witness,
identify the first discrepancy before testing the candidate. Do not use the
candidate to supply its own expected result.

## Fixed cases, nulls and open gates

| Clause | Wrong implementation rejected | Do-nothing outcome |
|---|---|---|
| F1. Cross-frame find and positive adoption, both overlaps, fresh reopen. | Frame-splitting dispatch misses the first finding. After a correct edit, keeping just F3 from before changes its painted word sequence and leaves the wrong overset. A run-only overlay or untracked save fails the independent native archive read. | null: no finding, no marked deletion, F3 shows `elm fir` and `yew` stays overset. |
| F2. Returned fault, redo witness and clean retry. | A host that only restores text leaves the new selection or consumes the redo entry. A host that briefly publishes then compensates fails the event/journal observation. | null: no bound returned failure after a private draft change and no accepted fix on retry. Unchanged state alone cannot pass. |
| F3. Changed source evidence and retired same-scope delivery. | A guard compares only the story revision or deletion bytes. An authentic retired reply can also pass hash and scope checks without an active-request check. | null: no current mark, trusted diff or one applied deletion in the live control. |
| Held. Full seeded route comparison. | Adds detection for projection leaks, malformed or truncated tuples, obsolete lazy fixes, visual-order RTL edits, joined typing, dropped saved parts and a falsely cleared residual overset. | null: positive findings, review and newly saved redline are absent, and the committed thread and native file are still pre-edit. |

| Proposed gate | Coverage and open work |
|---|---|
| `TP-DC/TX-R1` | The selected cross-frame checker, private adoption, whole-thread compose and overset, fault atomicity, native history and provider-absent reopen. Open L0 Preserve, Trust and local install, v5/v6 retention and old-reader refusal, recovery paths, L1 frozen effect through screen/still/PDF, L2 tracked author/group and fallible composition, then real driver and independent-reader evidence. Fixed-frame compose has no pagination churn. Automatic primary-story page creation/removal needs its own proof. |
| `TP-PAIR-DC/TX-R1` | This row binds the DesignCraft half on UI and headless, with independent grants, exact same checker and kit digests and shared canonical text keys with P07. Both installed runs, lazy test subject, V1/V2 runner, and pair-level replay remain open. Do not count a moved cell projection on this body-story fixture. A supported moved-cell replay needs its own trace, or record `missing:designcraft-moved-cell-projection` at the offer. No credit for common EffectCraft provider, WordCraft, arbitrary regex sessions, grammar quality, catalogue merge, reporting or guest network. |

## Validation

**Measured, 2026-12-13 17:06 UTC.** Both required validator commands exited
0 against `~/.cache/p08-1213/`. `--gates designcraft` reported 100 rows,
98 partial (including this conversion), 2 blocked and 0 repeated nulls.
It found one binding for each of the two labels. `--hash designcraft DC063`
returned FNV-1a 64 `2189aa47b0cc9a6c`. The other 99 join rows are
byte-identical to the installed input. The manifest and study here are the
proposed versions. [Study copy](designcraft.tsv#L45) · [Gate manifest](gates-designcraft.tsv)

**Measured, scratch Rust 1.99.1 with Unicode 17.0.0.** The independent font
inspection found 1,000 units per em, 600 units of advance for the used ASCII
letters and space, and a 300-unit `hhea` descent. The arithmetic model
confirmed both accepted overlaps on each of the two layout plates. The old
F3 line and first overset byte differ independently from the reference in
all four comparisons. The fixture range checks included the 128 and 129
finding inputs and all 24 non-U+0020 whitespace scalars. This ran without
building DesignCraft. Actual native layout, attributed tracked adoption,
mid-reflow rollback and provider-absent reopen require the live adapter and
drivers. The Exchange listing's named feature behavior remains unverified.
