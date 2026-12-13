# W12 · Text and layout host joins

## Method and scope

Joined the 13 December 2026 sample by study and ID, using its workflow and access columns as the case, the API 4 chapters as the proposed contract, and the pinned hosts as the owners of existing behavior. WordCraft and DesignCraft have a source seam on all 200 rows. DeckCraft and PdfCraft are paper studies with source seams on DK101 and PD143 alone, as specified in [proofs.md](../../products/proofs.md). No new public references were needed. Product names and behaviors are inherited from the selected sample.

Evidence labels are `paper` for proposed contracts and fixtures, `source (file:symbol@rev)` for a trace of native behavior, and `hypothesis` for an architectural inference. The source reference in a row is its first seam. The seam list resolves all of the row's source references. `partial` means a native owner is available and the end-to-end plugin route needs work or has a specific loss. `host-only` covers the local native preparation and playback routes. `blocked` means the selected workflow depends on unavailable authority. A `missing:` entry identifies the absent operation at the granularity needed by that case, including features unavailable under the current offer. It can accompany a viable narrower route. The light studies use `paper` even when their proposed fallback is a refusal.

| Host | Checkout | Actual HEAD |
|---|---|---|
| WordCraft | `wordcraft` | `286aa144262585486645b852ae64dd36ece6478b` |
| DesignCraft | `plugins-designcraft` | `3352c3c78dcbc194b4d59640c127bb1270b41b60` |
| DeckCraft | `../main/deckcraft` | `720c81d951b5e74f4c3d547334a27fc89d952405` |
| PdfCraft | `../main/pdfcraft` | `80acbd07015bf99c396e170c260bbf323f1605fe` |

All four heads matched the requested pins. Reads used `git --no-lazy-fetch`. WordCraft is the upstream read-only reference. Validator results cover table integrity and symbol matches. Runtime compatibility, timings, lifecycle behavior and writer preservation remain open.

## WordCraft source trace

| Concern | Native representation and placement of adapter work |
|---|---|
| Stories and paragraphs | `crates/doc/src/lib.rs:Document@286aa1442625` has body blocks, numbered parts, shared styles and numbering. `crates/doc/src/para.rs:Paragraph@286aa1442625` holds UTF-8 text, run byte lengths, paragraph properties, paragraph-mark character properties and inline objects. Tables add path components. `crates/doc/src/position.rs:Pos@286aa1442625` is a `StoryRef`, nested `Path` and byte offset. |
| Run and language evidence | `crates/doc/src/para.rs:run_ranges@286aa1442625` yields raw `CharProps`. `crates/doc/src/resolve.rs:resolve_char_in@286aa1442625` resolves style layers including table context. `crates/layout/src/para/proof.rs:proof_runs@286aa1442625` resolves language and marks hidden, no-proof and link runs. `proof_text` uses equal-byte sentinels for objects and tracked deletions for native proofing. The plugin projection needs separate windows across omissions because the sentinels leak lengths and full-paragraph checks can still have omitted bytes in context. |
| Anchor and revision | `crates/engine/src/doc_state.rs:Selection@286aa1442625` anchors and focuses two `Pos` values. Paragraph `rev` is a process cache token excluded from serialization. The session's `document_id`, `ime_body_epoch` and `rev` have distinct purposes. `crates/engine/src/session/query.rs:touch@286aa1442625` advances the layout/dirty revision with wrapping arithmetic. `crates/engine/src/session/snapshot.rs:restore_rev@286aa1442625` explicitly allows a tentative revision number to recur. Use privately resolved, revision-bound occurrence keys with a separate committed sequence and selection/grant generations. A DOCX bookmark, content-control identity or retained XML fingerprint serves its own feature. An SDK checker anchor expires across edit, undo, replacement and reopen. Persistent paragraph identity for saved placements is a separate host change. |
| Tracked changes and review | `crates/doc/src/review.rs:Revision@286aa1442625` distinguishes Insert, Delete and Format, with author, timestamps and optional coupled move name. Run and mark properties carry insertion/deletion indices and formatting revisions. `crates/engine/src/cmd.rs:new_revision@286aa1442625` can reuse a matching author/time/kind record. `crates/engine/src/cmd/review/changes.rs:revision_span@286aa1442625` locates a span. A revision array index therefore cannot be assumed to be one unique review occurrence. Comments carry their own parts and optional durable OOXML IDs. |
| Protection | `crates/doc/src/document.rs:perm_ranges@286aa1442625` reads permission-marker exceptions as author/group ranges. `crates/doc/src/fields.rs:FieldRange@286aa1442625` pairs field markers and preserves lock information even across paragraphs. `crates/doc/src/control.rs:ContentControl@286aa1442625` has content and control locking. `crates/engine/src/cmd/protect.rs:check_before@286aa1442625` and `outside_unchanged` bracket native protection. `crates/engine/src/cmd/controls.rs:check_delete@286aa1442625` and `check_edit` cover native control restrictions. Proof eligibility must check the full interval and both insertion affinities where relevant. |
| Undo boundary | `crates/engine/src/session/run.rs:finish_success@286aa1442625` settles native changes and no-ops. `crates/engine/src/session/history.rs:push_undo@286aa1442625` records the source document, selection and pending character formatting. `undo` swaps state, advances body identity and touches the revision. `crates/engine/src/session/snapshot.rs:edit_snapshot@286aa1442625` covers specific edit fields and bounded history additions. It excludes view, file and other session state, and restore itself touches the revision. |
| Save | `crates/engine/src/cmd/file.rs:save@286aa1442625` selects format and handles stamps, copy policy and save failures. `crates/engine/src/io.rs:write_checked@286aa1442625` performs a destination conflict check at replacement. `crates/docx/src/lib.rs:write_as@286aa1442625` adapts the model to the shared writer. `Document::passthrough` carries retained package parts and `crates/doc/src/kept.rs:Kept@286aa1442625` carries native round-trip markup. Check edited and untouched paragraphs separately on DOCX reopen and in desktop recovery. |

**Projection and commit (hypothesis).** Queue after the outer native command settles, taking actual committed IME changes from the same boundary. Native `crates/engine/src/cmd/review/proofing.rs:para_issues@286aa1442625` is a precedent for paragraph selection and language spans. Use resolved table context and filter before calling the guest. Mount underlines and review actions through the native proofing surfaces while keeping the accepted range in the host's finding record. An explicit user action sends one checked fix to a new native edit command. Inside a detached candidate, use the native primitives beneath `crates/engine/src/cmd.rs:delete_selection_effect@286aa1442625` and `insert_text`, with validated style evidence and the native tracking mode and author. That insert path can prepare controls, move the caret past a field end, retarget formatting, or split paragraphs. Reuse its native revision bookkeeping with a constrained inline edit primitive. Keep its implicit caret repair, placeholder and paste behavior out of this entry point. Native `replace_all` silently skips certain protected matches and native `replace_found` can inherit the first run's format. Neither behavior fits an already reviewed union. Validate all targets, apply backwards, verify surroundings and affected structure, and swap the single candidate through the history boundary. End typing without consuming an IME join. A doubled-word deletion with tracking on produces one native deletion occurrence. A substitution can produce deletion and insertion records within one undo step.

## DesignCraft source trace

| Concern | Native representation and placement of adapter work |
|---|---|
| Story and formatting | `crates/doc/src/story.rs:Story@3352c3c78dcb` holds one UTF-8 string, `ParaFormat` records at paragraph boundaries, `CharRun` byte lengths and frame IDs. `ParaFormat` has a named style and paragraph/character overrides. `CharFormat` has a character style and local overrides. `Story::para_ranges` and `runs` expose logical ranges. `crates/compose/src/lib.rs:ComposedStory@3352c3c78dcb` maps these into visible frames/lines and overset. Threading changes the display geometry while the same story bytes can remain intact. |
| Anchor and revision | `crates/doc/src/selection.rs:TextSel@3352c3c78dcb` holds story and byte endpoints with optional frame and cell context. A cell or note can hold nested text. `crates/doc/src/xref.rs:TextAnchor@3352c3c78dcb` is a named marker with an ID, and `anchor_pos` and `find_anchor` resolve it. Marker-backed cross-reference identity does not supply a live anchor for arbitrary substrings. `Story::rev` is a serialized wrapping stamp involved in story links. `crates/engine/src/lib.rs:DocState@3352c3c78dcb` has `uid`, `revision`, `saved_revision`, `identity_epoch` and the current interaction. Bind proposals to the document instance, committed generation, logical range and scope. Layout-dependent proof rows also bind composed inputs and page identity. |
| Tracked changes | `crates/doc/src/attrs/enums.rs:ChangeMark@3352c3c78dcb` is native inserted/deleted run metadata. `crates/engine/src/cmd/changes.rs:mark_deleted_reporting@3352c3c78dcb` physically removes previously inserted pieces and marks the other pieces deleted. Single-change review addresses a story and byte start. There is no author-attributed group in this representation. Native tracked insertion/deletion in `crates/engine/src/cmd/text/edit.rs:insert@3352c3c78dcb` and `delete_selection` branches on `cell.is_none()`. Limit the first tracked route to top-level story ranges. |
| Protection and barriers | `crates/engine/src/cmd/thread.rs:check_editable@3352c3c78dcb` checks the frame and layer for lock. `crates/engine/src/cmd/layout/margins.rs:collect_locked_stories@3352c3c78dcb` walks spreads and anchored stories for locked occurrences. Combine occurrence, ancestor, layer and affected-thread restrictions with `Story`'s table/object/anchor markers, text visibility and linked-source policy. `crates/engine/src/cmd/text/caret.rs:validated_story_of@3352c3c78dcb` is a precedent for rejecting malformed explicit IDs. |
| Undo and atomicity | `crates/engine/src/lib.rs:Session::edit@3352c3c78dcb` clones the document and selection and installs only after its closure returns successfully; derived passes can then change more state. `record_undo_step` records one outer native undo entry and skips previews and nested commands. `execute` also runs smart reflow, live-caption refresh, autosize, selection repair and journal updates. A normal returned error can leave undoable changes made earlier. `crates/engine/src/guard.rs:guarded@3352c3c78dcb` restores on panic and forwards ordinary errors. Neither provides the required rollback for multiple live commands followed by a normal validation error. |
| Save | `crates/engine/src/cmd/file/save.rs:file_save@3352c3c78dcb` rehomes links and prepares proxies before writing, then updates the disk stamp, saved revision and saved document. `crates/format/src/lib.rs:write@3352c3c78dcb` compacts a clone, tests document readability and writes the typed archive with assets and proxies. `load` performs ID repair, validates and normalizes story revisions. The v5/v6 retention and older-reader policy in the host plan is pending. A first pure check saves no plugin finding; a native accepted edit still needs an actual writer and recovery proof. |

**Projection and commit (hypothesis).** Take visible selection and composition from the settled engine state after all derived passes. Collect only admitted story ranges. Coalesce overlapping frame intersections into one logical window and map its carets back to native bytes. Reuse the private native selection and cluster behavior in `crates/engine/src/cmd/text/caret.rs:hit_byte_with@3352c3c78dcb` and `next_word`; retain frame geometry separately for overlays. At acceptance use a native detached document and selection. `Story::replace` inherits the start format and `text.insert` can normalize typography, resolve tables and insert breaks. Use checked text pieces with the explicit native format and `crates/doc/src/edit.rs:adjust_text_ranges@3352c3c78dcb` for affected link ranges. If tracking is enabled, use the top-level tracked primitive and retain changed-span geometry. Compose changed stories and dependent wraps on the candidate. Compare thread, overset, locks, page graph and dependent objects with the reviewed plan. Refuse undeclared page creation/removal or expansion of scope, including Smart Text Reflow. Only then publish document, selection, one history record and one coherent journal/event transition. A fault between the first edit and successful composition must leave the original candidate unpublished.

## Pure-call verdict

**D3/D4 hold for the offline paragraph checker on paper.** No selected proofing row requires a live host call, a guest transaction or correctness-critical mutable guest session state for this lane. The boundary is `check(PreparedRules, ParagraphSlice) -> Findings`. Each slice includes admitted text, permitted run/language/role information, opaque anchor, revision and positive boundary flags. Each finding carries a rule ID, severity, message, offsets and bounded data alternatives. Use an eager fix in the first package. If lazy evaluation is added, replay a pure resolver over the same immutable input and prepared-state pin under the original live scope. Let the host assign IDs, receive explicit dictionary learning and rule-dismissal changes in its own preferences, and build a new prepared generation. A memoization cache is optional and scoped. It cannot supply admission or keep an old finding alive. SDK §5.11 currently exposes mutable `TextChecker`, `ProviderCx`, `resolve` and `learn`. W07's type and lifecycle are a proposed first profile. [SDK §5.11](../../sdk.md#511-providers) · [W07 D3–D4](W07-challenge.md#d3-fixes-are-data-not-transaction-closures)

| Cases that appear to require more | Requirement and owner |
|---|---|
| WC003–004, WC006–007, WC009, WC011–014, WC130–131 | Local language packs, rule toggles, writing state and changed windows. Pass settled slices and pin rule generation. Host controls document identity, scheduling, ignored occurrences and acceptance. WC117 also needs WordCraft tracked review in the host; the rewrite remains a data proposal. |
| WC002, WC029, WC031, WC033, WC047, WC053–054, WC098, WC109, WC125, WC128 | Repetition across paragraphs, definitions, cited evidence, existing revisions, layout or long-document jobs are scoped aggregates. Supply a frozen authorized aggregate or separate job projection. Live legal/similarity verification and cloud summaries are unavailable. |
| WC005, WC008, WC010, WC015–017, WC102, WC105, WC127 and DC094–096 | Completion, lexicon and translation workflows have different inputs and resource preparation. Explicitly supplied dictionaries and memory are versioned inputs. A model request, where qualified, belongs to a separate completion/job service. Copyfit requires native composition after candidate changes. |
| WC021–032, WC062–067, WC076, WC106–107, WC115–116, WC119–120, WC124, WC141–142 | Citation and template workflows need source bindings, fields, ID remaps, data records or native numbering and layout. Use typed command or job proposals. Capturing host draft effects is necessary; an unrestricted checker transaction is unnecessary. |
| WC050, WC112, WC117, WC123 and DC097–098, DC102 | Source pins, audiences, review rights and native undo are checked by the host. WC112 specifically needs a compound existing-change decision, new tracked wording and comment. It exceeds `ReplaceRange`. DC102 remote source exclusivity requires an unavailable external lease. |
| DC027–028, DC064, DC067–068, DC072, DC101, DC109–110, DC115–120, DC123 | Iterative private composition and ordered Find/Change observe intermediate candidates. Section-aware folios, glyph coverage, baselines and overset come from native layout. Use host-run recipes or a distinct bound trial/job protocol. The DC116 guest can return links over one frozen snapshot, and the host revalidates current numbering and destinations. |
| Remaining WC/DC rows | Asset/template/library, import/export, page/object or live-link workflows are outside paragraph checking. Their listed grants, native services, previews and receipts belong to those entry kinds or host flows. DC005/DC014 require denied online connections. |

**D9 is a viable scheduling experiment after E3, conditional on both native authoring prerequisites.** No text-model dependency on the FilmCraft writer appeared in either source. E3's execution and isolation proof alone cannot supply a writable WordCraft fork, per-host retention/trust and install gates, private native drafts, current authority, or actual history and output comparisons. DesignCraft's current roadmap also requires its own L1 object proof. Exercise the shared deterministic call early in private adapters if owners authorize the change, while leaving the official Text gate and EffectCraft route in place until the pair meets the acceptance contract or the roadmap is explicitly changed. [Roadmap Text gate](../../roadmap.md#the-text-pair) · [W07 D9](W07-challenge.md#d9-start-the-text-pair-after-e3-not-after-f5)

## Refusal set and test placement

These checks describe proposed host boundaries. The source anchors name the native code to extend.

| Refusal | WordCraft | DesignCraft |
|---|---|---|
| Concurrent insertion | On settled edit or IME commit at `session/run.rs:finish_success`, expire old requests, including an insertion exactly at a range edge or elsewhere in the document. Use `session/history.rs:undo` as a second invalidator. The first offer requires the exact committed revision. | Compare the token with committed `lib.rs:DocState` and `bump_revision` state at delivery and acceptance. Include interaction and story occurrence. Any later rebasing requires validated endpoint affinity and disjoint evidence; the first offer expires the proposal. |
| Changed quoted text | Resolve exact `Pos` and compare native source bytes and the permitted quote/rule context before applying through the engine command. Source identity and hash include occurrence, field status and style roles. Do not search for the same quotation elsewhere. | Resolve the same `StoryId` and exact interval via `text/caret.rs:validated_story_of` and checked byte slicing as in `find.rs:target_text`. Recheck exact bytes, dependent context and locale even when the current display looks the same. For DC116 also invalidate changed composition when the text is unchanged. |
| Mixed-style run | Check `para.rs:run_ranges` and `resolve.rs:resolve_char_in` before calling the edit primitive. A plain nonempty substitution needs one native formatting source. A typed rewrite supplies ordered exact coverage and explicit Keeps. Keep decomposed graphemes whole, including ones crossing native runs. | Check `Story::runs` and paragraph/style definitions before `Story::replace`. Require native format provenance and retain Keep slices verbatim. Validate resulting caret joins. Reject flattening by the first-run format and mixed replacements with incomplete or overlapping slice coverage. |
| Protected range | Before projecting, split at no-proof runs, protected controls/fields, objects, disallowed changes and nonadmitted parts. Before commit use `protect.rs:check_before`, `controls.rs:check_edit`/`check_delete`, the field/permission scans and the final outside-unchanged comparison. Refuse a reviewed batch if any target is denied. | Before projecting, omit hidden, locked, unadmitted and marker-crossing ranges. At acceptance recheck the actual frame/layer and ancestors via `thread.rs:check_editable` and the locked-story traversal in `layout/margins.rs`. Check all effects of candidate reflow, including newly affected locked or denied frames. |
| Stale fix | Check the host-held finding and fix lease when rendering, resolving and accepting in the proofing pane and `Session::run` boundary. Bind rule pin, tab, projection, selection generation, grant, committed revision and active composition. Undo, redo, revoke/restore and selection away/back cannot rearm the same token. | Check the same lease at result delivery and before the `Session::execute` edit entry. Add live interaction, frame occurrence, commit generation and layout dependency checks where relevant. Reuse the `FindContext` precedent for rejecting stale scope; a cached match or unchanged `Story::rev` cannot authorize acceptance. |
| Clipped word at slice boundary | Use the legal cluster stops from `para.rs:prev_boundary`/`next_boundary`, host-visible true paragraph endpoints, and admitted text around the core for word evidence. A selection or omitted span clears endpoint certainty; neither a sentinel nor a space synthesized by the host establishes a word end. | Use `Story::para_ranges`, `text/caret.rs:next_word`/`prev_word` and composed intervals. A frame or viewport cut supplies no paragraph-end evidence. Coalesce across admitted frames, count only the core owner, and withhold ambiguous edge matches if neighbors are excluded. |

### Shared acceptance fixture

Use one checker and one deterministic rules pin for both admitted check calls. Record canonical findings and exact UTF-8 spans; normalize away opaque host-local handles only. Compare `the the` at a true paragraph end with the same byte prefix clipped from `the theater`. Include `été été`, a decomposed accent across a run boundary, RTL, a ZWJ emoji, a tab, whitespace and punctuation. Verify the intended word and its accompanying space are removed. Seed a protected duplicate and a hidden note or hidden layer as scope canaries.

Edit while analysis or resolution is pending. Repeat with only the leading quote changed, a disjoint insertion, undo to identical bytes, grant revocation with restore, and selection away/back. There must be no old result at delivery and zero edits from any old acceptance. During composition require no guest preedit. On successful acceptance verify one undo and redo, native styles on untouched text, persisted change marks in tracking mode and reopen with the checker absent. In DesignCraft check cross-frame line positions and overset. Force a normal error after the first candidate edit and before reflow finishes, then compare native document, selection, undo, redo, event and journal state. In WordCraft compare real DOCX package preservation and final native export. Include same-quality native controls and measure projected bytes, changed paragraphs, provider/host time, typing responsiveness and composition separately. These checks remain proposed.

## Light proof anchors

- **DK101.** `crates/model/src/lib.rs:Slide@720c81d951b5` stores hidden state, public shapes and speaker notes together. `crates/anim/src/show.rs:ShowState@720c81d951b5` stores slide/step and prior visited state. `crates/anim/src/timeline.rs:TriggerPlay@720c81d951b5` carries trigger, step and time. The approved export needs a public-only projection before caching, a distinct visit key, and a staged local writer before cue and narration checks. Native show state is source evidence for these seams.
- **PD143.** `Session::apply` delegates to the native edit path; `Edit::ApplyRedactions` invokes the redaction crate. Its `apply` works on a copy, and `remove_page_annotations` considers covered marks and associated popups. `Proof::passed` requires complete outcomes without survivors or uncovered surfaces in the report. Rotation/crop mapping, exact-byte verification, output release and coverage of image-only targets remain proof obligations. The native proof report itself distinguishes searchable text from text present only as pixels. See PD-01–PD-05.

## Host changes ranked by joined case count

Each row contributes at most once to a seam. Ties use ascending seam ID. Counts indicate breadth within this sample, and the first checker still needs its narrower approval, style and tracking paths.

### WordCraft

| Rank | Seam | Cases | Change |
|---:|---|---:|---|
| 1 | WC-01 | 75 | Issue scoped story/paragraph occurrence anchors over nested text. |
| 2 | WC-03 | 65 | Settle one detached reviewed draft and publish committed-generation notices. |
| 3 | WC-09 | 34 | Bind native fields and update computed results without replacing field structure. |
| 4 | WC-02 | 30 | Map legal caret stops and preserve exact native style provenance. |
| 5 | WC-04 | 30 | Check native document protection against the entire edit effect set. |
| 6 | WC-07 | 24 | Mount revision-bound findings and native approval in Review. |
| 7 | WC-08 | 22 | Bind local citation sources, structured locators and refresh. |
| 8 | WC-24 | 17 | Stage writes and recheck the approved destination at publication. |
| 9 | WC-06 | 16 | Project visible scoped windows with native language and no-proof barriers. |
| 10 | WC-10 | 15 | Round-trip approved native results and retained package parts. |

### DesignCraft

| Rank | Seam | Cases | Change |
|---:|---|---:|---|
| 1 | DC-02 | 79 | Adopt one reviewed native edit with one consistent undo and journal entry. |
| 2 | DC-06 | 53 | Pin composed lines, frames, folios and overset for the admitted layout. |
| 3 | DC-01 | 52 | Project logical thread ranges, paragraph roles and raw style provenance. |
| 4 | DC-03 | 37 | Isolate normal-error and panic rollback before touching live state. |
| 5 | DC-04 | 31 | Derive lock and grant coverage through all occurrences and ancestors. |
| 6 | DC-05 | 25 | Apply checked inline text pieces without flattening mixed runs. |
| 7 | DC-17 | 24 | Remap named styles and preserve their overrides and dependent occurrences. |
| 8 | DC-14 | 22 | Bind final PDF output to reviewed page, tag and profile facts. |
| 9 | DC-07 | 20 | Compose dependent changes and validate overset and page effects in the draft. |
| 10 | DC-13 | 19 | Refresh brokered linked content with scoped version pins and conflict review. |


## Validation

Ran both commands from `plugins-home` using the existing validator binary. Both exited 0. The table reports other studies as pending because the scratch directory contains only W12 joins. The seam validator accepts the two sibling repo paths and checked all 63 symbols at the recorded pins.

```sh
tools/xtask/target/debug/xtask joins docs ~/.cache/craft-plan/W12/joins
tools/xtask/target/debug/xtask seams ~/.cache/craft-plan/W12/joins /home/ash/Projects/artCraft/work/plugin-system
```

```text
study	rows	paper	partial	blocked	host-only	verified	missing_operations
anicraft	pending
cadcraft	pending
craft-anything	pending
deckcraft	100	100	0	0	0	0	7
designcraft	100	0	98	2	0	0	39
effectcraft	pending
figcraft	pending
filmcraft	pending
gridcraft	pending
lightcraft	pending
loopcraft	pending
mailcraft	pending
materialcraft	pending
notecraft	pending
pdfcraft	100	100	0	0	0	0	9
photocraft	pending
solidcraft	pending
solidcraft-fusion	pending
soundcraft	pending
soundcraft-protools	pending
stencilcraft	pending
texturecraft	pending
vectorcraft	pending
wordcraft	100	0	95	0	5	0	20
seam	cases
DC-02	79
WC-01	75
WC-03	65
DC-06	53
DC-01	52
DC-03	37
WC-09	34
DC-04	31
WC-02	30
WC-04	30
DC-05	25
DC-17	24
WC-07	24
DC-14	22
WC-08	22
DC-07	20
DC-13	19
DC-20	17
WC-24	17
DC-16	16
WC-06	16
DC-11	15
DC-18	15
WC-10	15
DC-15	14
WC-15	14
WC-16	14
DC-12	13
DC-10	12
DC-21	12
DC-09	11
WC-05	11
WC-14	11
WC-17	11
WC-21	11
DC-22	7
WC-18	7
DC-24	6
DC-26	6
WC-11	6
WC-23	6
DC-19	5
DC-25	5
DC-27	5
DC-31	5
DC-30	4
WC-12	4
DC-29	3
WC-13	3
WC-19	3
WC-20	3
WC-22	3
DC-23	2
DC-28	2
DC-08	1
DK-01	1
DK-02	1
DK-03	1
PD-01	1
PD-02	1
PD-03	1
PD-04	1
PD-05	1
seams	63	verified
```

An independent readback of the TSVs checked case IDs, per-study status and missing-operation totals, and distinct case counts per seam. It also checked that every source seam is used, each full row names a seam, and the light studies name seams only for DK101 and PD143. No selected workflow has a runtime verification record.

## Uncertainty

- The joins name source owners for proposed operations. A neighboring native route can be present while the exact API 4 capability is absent. Table scopes and acceptance tests describe the scoped offline route. Provider availability, comparable product quality and external-service behavior require separate evidence.
- Start with unambiguous per-revision anchors and top-level text in both hosts. Durable paragraph identity, edit-map rebasing, tracked cell/note edits, negotiated change groups and dependent document edits need dedicated host work. None of those capabilities follows from successful word replacement alone.
- The two largest implementation risks are accidental authority expansion in projection and accidental publication of a partial native edit. Qualification needs the approved runnable pair and exact output inspection. No host was launched and no cargo build ran.
