# P07 · WordCraft acceptance for DoubledWords

**Verdict (a), on paper.** WC002 can use the X66 template. Compare the entire
canonical finding list and exact native state transitions for a held-out draw.
For text, the dispatch input includes visible endpoint roles and the review has a
lifetime. Equal text bytes alone cannot establish either property. The scan and
review oracles below cover them with separate observations inside the same
held-out test. No separate text conversion rule is needed.

The [study copy](wordcraft.tsv) converts WC002 to `partial+converted` for TX-R1.
The [manifest](gates-wordcraft.tsv) binds its full line to three proposed gate
labels. The other 99 rows are byte-identical. `xtask products docs --sample`
lists WC002 and omits WC001. WC002-wide retains the sampled chapter case without
gate credit. The narrower slice is the local suggestion, navigation and reviewed
fix behind the original workflow. [Source study, WC001–WC002](../../../../redesign/apps/wordcraft.tsv#L2) · [Roadmap](../../../roadmap.md#the-text-pair) · [X66](../../README.md#L52)

## Source to output

**Public, 2026-12-13 UTC, full article text in both reads.** The All Repeats
manual describes highlighted word and phrase repetitions with alternatives in
review UI. The add-in instructions establish a Word entry point. Edition-specific
report coverage and present Marketplace availability remain unverified. This
study uses the repeat-and-review workflow as its source. The DoubledWords
predicate and deletion come from our SDK example. [All Repeats manual](https://help.prowritingaid.com/article/48-how-to-use-the-repeats-check) · [Word add-in instructions](https://help.prowritingaid.com/article/106-how-do-i-enable-or-disable-the-word-add-in) · [SDK example](../../../sdk-examples.md#f-doubled-words-a-textchecker-with-a-fix)

The native symbols below are **source** at `wordcraft@286aa1442625` unless
another pin is named. The arrows through the adapter and runner are **paper**.

| User action and SDK operation | Pinned seam and permission family | Observable test |
|---|---|---|
| Select a paragraph and jump to a finding. `text.checker`, `text.selection@1`, `para.anchor`. | WC-01, WC-02, WC-06 and WC-07. `Pos` and its nested `Path` in `crates/doc/src/position.rs:12–15,60–64`. `Paragraph::run_ranges` in `crates/doc/src/para.rs:223`. `proof_runs` resolves language and excluded spans in `crates/layout/src/para/proof.rs:13–24`. `para_issues` maps issue bytes back to positions in `crates/engine/src/cmd/review/proofing.rs:43–49`. `SpellingForm` in `crates/ui-egui/src/proofing_pane.rs:22`. `document.read`, selected text and visible paragraph roles. | The guest gets only the expected windows. The Review row and underline target the same oracle range. With an empty guest reply there is no package finding or navigable mark. |
| Open a fix and review the diff. `Propose<text::ReplaceRange>`, `cx.fix` and `text::Fragment`. | WC-03/04/05/14. `delete_selection_effect` checks the selected target and chooses the native tracked route at `crates/engine/src/cmd.rs:172–194`. `track_delete_as` marks exact run spans at lines 304–329. `check_delete` and `check_edit` in `crates/engine/src/cmd/controls.rs:364–406` and `outside_unchanged` in `crates/engine/src/cmd/protect.rs:445` are protection seams. `finish_success` at `crates/engine/src/session/run.rs:414` is a publication seam. `document.read` and `document.propose`. | Opening then dismissing changes only review UI. Native Accept records the exact deletion once. An expired token or attempt to commit from the guest produces zero additional changes. |
| Undo, redo, save, reopen and export the committed result. Host actions with permission family `none` for the guest. | WC-10/11/23/24. `revision_span` in `crates/engine/src/cmd/review/changes.rs:1010`. `checkpoint`, `push_undo`, `undo` and `redo` in `crates/engine/src/session/history.rs:9–29,39–54,233–281`. `save` in `crates/engine/src/cmd/file.rs:391`, `open_bytes` and `write_checked` in `crates/engine/src/io.rs:172,971` and `export_pdf` in `crates/engine/src/io_ext.rs:138–146`. | One Undo and one Redo reproduce the original and adopted states. The reopened artifact contains the native deletion and retained parts while old approvals are inert. An ignored Accept leaves the pre-edit text in the native document and final PDF. |
| Scan the explicitly admitted chapter in WC002-wide. `doc.checker` and `job`. | WC-01/06/07 above are native inputs and UI seams. Native `all_issues` at `crates/engine/src/cmd/review/proofing.rs:105–115` scans body paths and is a control for navigation. `document.read` and `document.propose` for the admitted chapter only. | Two admitted findings, zero events from the unadmitted chapter and no old aggregate after narrowing. An empty reply gives zero chapter-2 findings. |

For a stale review, `Paragraph::rev` is skipped by serialization and equality.
`touch` renews it. Keep it distinct from the live document and review
identities. At the pin `next_document_id` supplies a process-local tab key.
`undo` swaps the native model and calls `note_body_replaced`. The
`ime_text_join_pending` flag and `run_ime` give separate observations for IME.
The pin's `ime_interrupted_body_preedit_drops_queued_replacement_before_mutation`
test checks stale IME events against a replacement body with the same text.
The pinned EffectCraft seam for TP-C is
`plugins-effectcraft@c365cc90aa69:crates/engine/src/cmd/layer.rs:224–232`
(`layer.setText` / `set_text`). Its text-layer command supplies a native
seam for a future L2 provider, with its own coordinate conversion.
[Paragraph counter source](../../../../../../wordcraft/crates/doc/src/para.rs#L28) · [Tab identity](../../../../../../wordcraft/crates/engine/src/session/documents.rs#L19) · [IME history join](../../../../../../wordcraft/crates/engine/src/session/history.rs#L77) · [IME origin](../../../../../../wordcraft/crates/engine/src/session/ime.rs#L73) · [Stale preedit test source](../../../../../../wordcraft/crates/ui-egui/src/keys/tests.rs#L729) · [EffectCraft slot](../../../apps/effectcraft.md#2-kinds-hosted-and-slots)

## Independent oracle (paper)

1. **Projection.** Start from the fixture's original UTF-8 bytes, selected
   intervals, known paragraph ends, protected spans, composing spans and style
   table. The fixture records story and paragraph keys, source ranges, and
   expected legal carets. Form maximal admitted pieces in logical document
   order. Remove hidden or protected bytes and split at each omitted run.
   Derive each endpoint flag from whether that piece contains the real,
   admitted paragraph boundary. Clear it at each cut or gap. Keep original
   bytes. The verifier knows the source-to-piece mapping from construction.
   The guest sees piece-local coordinates. Compare the guest input to this
   projection before inspecting its response. Preedit has no guest bytes.
   Schedule no check on a window intersecting a composing span until native
   commit, and retire pending work on cancellation. The fixtures have no
   computed labels, provider pagination or extra read context. [Text projection and IME rules](../../../document-api.md#75-text)
2. **Findings.** Enumerate U+0020 positions `b` in each admitted piece of
   byte length `n`. Find the maximal adjacent non-whitespace tokens ending
   at `b` and beginning at `b+1`, with endpoints `a` and `c`.
   Reject empty tokens. Whitespace and alphanumeric classes use the frozen
   Rust Unicode tables and their `char::is_whitespace` and
   `char::is_alphanumeric` predicates. Both tokens must use alphanumeric
   scalars only and have at least two scalars. Compare the two byte
   strings after folding ASCII A–Z to a–z. Require `a > 0` or the left
   flag, and `c < n` or the right flag. Each hit has rule `doubled-word`,
   primary evidence `[a,c)`, and one replacement `[b,c)` with the empty
   string. There is no related range. Convert each endpoint to a byte
   offset by counting the original UTF-8 prefix. Compare the entire tuple
   list in logical piece order and increasing `a`, including overlaps,
   rule and replacement. Any extra, absent or duplicated tuple fails.
   Offsets are half-open bytes. All fixture hits have legal endpoints and
   stay under 128 findings. Compare guest ranges locally and resolve their
   real UI and edit targets to fixture occurrence keys using the private
   mapping. For the pair, compare corresponding fixture keys and piece-local
   tuples. [SDK rule](../../../sdk-examples.md#f-doubled-words-a-textchecker-with-a-fix) · [Prior scan controls](../../../research/delivery-review.md#what-the-second-pair-should-report)
3. **Review.** In the reference state, a review is single-use and belongs to
   one document lifetime, one occurrence, the current committed revision,
   the current selection and grant generations, and the exact displayed diff
   and evidence. On loss or change of any dependency, retire the matching
   finding, mark, pending reply and review. For same-counter substitution
   compare the full admitted evidence and roles with the captured request.
   A new protected range retires the old review even when it touches only
   the first word. An intersecting apply at the IME guard yields `Busy`.
   UI invalidation may retire the route sooner. Either way the still-pending
   composition remains intact. After cancellation or commit use a new
   projection and review. Each refusal is checked against the state just after
   the native setup action, including selection, undo and redo stacks,
   pending IME, document, and edit, autosave and observer publication records.
   Dismissal changes only review state. A private draft contains the proposed
   delta while the live snapshot and publication records still equal the
   baseline. [Proposal validation](../../../document-api.md#6-propose-a-fix) · [Trusted review UI](../../../ui.md#146-a-suggestions-side-panel-with-inline-cards) · [Permissions](../../../permissions.md#documentpropose)
4. **Adopt and reopen.** On a valid Accept with tracking on, mark exactly the
   source bytes corresponding to `[b,c)` as one new deletion by the fixture's
   native user. The underlying text bytes persist. Final text is the original
   reading stream with exactly those bytes suppressed. All surviving native
   style, language, direction, protection and existing review properties
   match the fixture. Canonicalize native runs into a per-byte property map
   so equivalent run splits compare equal. Compare the one added revision by
   kind, author and range, and leave existing revision data exact. Expect one
   undo step and select the native deletion start after Accept. Undo restores
   the complete pre-accept snapshot and selection and Redo restores the
   adopted snapshot and selection. Replayed approvals fail after both.
   Read the reopened native ZIP independently and compare its committed
   model and each designated retained part by entry name and exact
   uncompressed bytes. Review UI, old approvals and any guest execution
   are absent when reopened with the package off. For final PDF, export an
   independently assembled reference document with the oracle deletion
   already reflected in its styled final reading stream, using the same
   pinned fonts, layout settings and final-view writer options. Decode both
   outputs with the same frozen decoder and compare page count and complete
   page rasters at 144 dpi. The reviewed PDF and the pre-edit control must
   differ on a target page. This qualifies the data sent through the native writer.
   [Native ZIP and recovery](../../../apps/wordcraft.md#output-and-cache-boundaries) · [Track changes semantics](../../../document-api.md#deciding-tracked-changes)

### Boundary receipts

Freeze the kit, signed package, module, rule version, apps, drivers, oracle,
draw constraints and font and PDF configuration before the reviewer draws the
input. Record the seed if generated, or the reviewer-drawn fixture and action
order if chosen by hand. The fixture includes source bytes, authorized ranges
and flags. Keep these and the expected outputs in the test harness.

A trusted observer captures each dispatch input and output at the guest
boundary. The receipt records an attempt ID, frozen digests, route, document
lifetime, projection and authority identity, and SHA-256 of exact serialized
input and returned reply bytes. Capture the displayed candidate and the actual
native adoption at their respective boundaries. Link each accepted candidate,
adopted native snapshot and writer input and artifact by attempt and SHA-256,
recomputed from the observed bytes by the verifier. Reopen binds the exact
artifact read. Bind stale refusals to the attempted receipt and compare state
before and after. An output with the right range on the wrong attempt or an
unchanged echo of a cached receipt fails. Compare the decoded structures
against the independent oracle separately from hash verification. Raw hashes
with process-local handles are meaningful within one run. Cross-host
comparison uses the canonical keys, ranges and semantics above. [X66 receipt model](../P04-filmcraft-gates/report.md) · [Provider contract](../../../kinds.md#textchecker1)

## Held-out draw (paper)

Use every following control in each draw. Draw the token choices, prefix
lengths, styles, canaries, target tab and order of independent refusal branches
after freeze. Permute the paragraph order and alternate the target overlap on
two fresh baseline copies. Use unique fixture keys and require at least two
positive replies with different canonical tuples on consecutive requests to
the same instance. Keep delayed replies pending with driver barriers. Choose
only legal source boundaries. Reject unsuitable fixtures before invoking the
system under test.

| Required input on every draw | Discriminator and failure |
|---|---|
| Whole paragraph and two identically selected byte slices with opposite false endpoint flags. Choose from `the/theater/breathe`, `red/reddish/bred` or `ink/inky/blink` and include the literal `the` controls. Put real duplicates in a second unadmitted story. | Whole piece gives one finding and either clipped slice gives zero. A substring scan or either always-true boundary flag returns a false positive. Whole-document scans expose the unadmitted hit. |
| At least one hit after a supplementary emoji with a variable 1–12 ASCII-byte lead-in, and a separate hit after a decomposed prefix such as `e\u{0301}` with a separately drawn lead-in. Require distinct positive tuples at both sites. Include a positive exact `été`, `café` or `déjà` repeat, and a Hebrew or Arabic repeat in an explicitly RTL run next to LTR text. Record the original UTF-8 bytes and the source caret locations. | The emoji contributes 4 bytes, 1 scalar and 2 UTF-16 units. The decomposed prefix contributes 3 bytes and 2 scalars or UTF-16 units in the example. The offset mistakes fail at the next finding independently. Non-ASCII positives defeat an ASCII token scanner. Resolve RTL evidence and deletion in logical order to distinguish visual coordinates and swapped anchors. |
| One ASCII case-folded positive and negatives with the same eligible tokens separated by tab, two spaces or U+00A0. Include a punctuation-attached repeat, a one-scalar repeated token, a non-ASCII case mismatch and two identical decomposed accent tokens. Include valid findings beside these negatives in the same dispatch. | A regex that collapses white space, drops punctuation, allows one scalar, lowercases all Unicode or normalizes to NFC produces extra hits in a full-list comparison. |
| One locked, omitted range between two admitted pieces that would make a repeat if concatenated, such as left `the ` and right `the`. Draw two different hidden payloads and lengths for this same outer fixture. Also start a separate branch from a complete valid review and lock only its first word, keeping the deletion bytes intact. | Identical guest-visible structure on the hidden twins and zero bridge findings, while a nearby allowed positive survives. Compare projected bytes, flags and exposed maps. Concatenating pieces or forwarding a hidden byte count fails. The pending review expires after locking the first word even though a delete-only lock check would pass. |
| Put the same eligible ASCII token three times in a mixed-style paragraph after a varying prefix ending in whitespace. Distinguish all three word styles and the two spaces. Use tracking on with no existing insertion on the target. Stage either overlap independently and repeat with the other overlap. In a separate clone change just the first token to a different same-byte-length word. The target, path, public revision, paragraph counter, selection/grant generations, deletion offsets and deletion bytes stay equal. | Both overlaps must appear. The fresh first and second choices each mark a different exact range even if plain output text happens to coincide. One Undo and Redo expose merged history and a save/reopen without the checker exposes overlay-only or unsaved edits. For the injected clone the old first acceptance returns `StaleRevision` and the second hit remains on recheck. A revision-only or delete-slice-only guard wrongly applies the old fix. |
| In independent clones, hold a reply or review across selection away/back, read revoke/restore, tab switch to an identical snapshot with the same local counter and offsets, and an unrelated native revision with equal target bytes. Preserve the old handle and capture end-state equality where intended before replay. Start each branch with a valid review and demonstrate a current positive control before or after it. | Generations and tab lifetime cannot be inferred from the resulting bytes or range. The stale reply never becomes a mark or diff. A current reprojected and reviewed action works. The initial exact-revision WordCraft offer refuses even a disjoint edit. |
| In a distinct branch, place a nonempty replacement preedit inside the old target while leaving committed text unchanged. Use a marked canary in the preedit that would be a new repeat if admitted. Observe one attempted intersecting adoption at the IME guard with the candidate otherwise current, using the same guard as the UI. Exercise cancel and native commit on separate copies. | This forces deferral, filters preedit bytes, checks `Busy` independently of stale revisions and catches consumption of the native undo join. On cancel the old attempt stays retired. On commit check only the newly committed text against the oracle, then require a fresh review for any edit. |

**Hypothesis.** The same-counter replacement and otherwise-current IME guard
check require controlled injection at the adapter/runner boundary. The first
must show equality of the claimed counters and generations in actual observed
snapshots. The second must demonstrate an otherwise valid candidate when the
guard runs. A branch that is already stale does not exercise the guard. Pinning
the injection to the test driver lets the production review path make the
decision. No corresponding WordCraft integration has run.

## Fixed-case nulls and remaining gate work

| Clause | Wrong implementation rejected | Do-nothing outcome |
|---|---|---|
| TP-C fixed projections | ASCII-only substring search with character offsets. The emoji and `été` positives fail, as do both clipped fragments. | Zero package findings on three positive inputs. |
| TP-WC fixed review and save | Always apply the first overlap, flatten the run, or drop the redline on save. Exact span, property map, history or reopen comparison fails. | No private deletion candidate or tracked edit. Undo cannot restore a distinct pre-accept state. |
| Same-counter substitution | Trust the paragraph counter and exact deletion bytes alone. The old `[3,7)` action still appears valid to that guard. | No applied deletion on the surviving fresh `[7,11)` review. |
| TP-PAIR-WC fixed delayed reply | Key the reply to the bytes or current visible selection alone. Regrant or returning to the selection resurrects the stale attempt. | A fresh dispatch supplies no mark or diff and Accept changes no native bytes or tracked state. |
| Held draw | Also rejects replaying the first reply, substituting a digest from another dispatch, approving a composing range, and recreating the same visible text with the wrong styled deletion. | Positive oracle tuples are absent and the committed models and PDFs stay at the pre-accept controls. |
| WC002-wide | Use the wrong chapter or keep an old aggregate after narrowing. | Zero chapter-2 findings. |

`TP` means text pair. `TX-R1` denotes its first narrow review slice. The
suffixes name the roadmap observations that this row can support.

| Roadmap gate | Row coverage and open work |
|---|---|
| `TP-C/TX-R1`, Common provider | Selected text, scoped projection, exact anchors and provider proposals through the proposed EffectCraft L2 slot. Open in-app after F5 with L2 prerequisites, Preserve, Trust, local install and V1/V2 test subject and runner. |
| `TP-WC/TX-R1`, WordCraft | Private review, native adoption, history, reopen and PDF for this deletion. Open on a writable fork with L0, first-code runner, native ZIP, desktop recovery, old-reader refusal and retention checks. The pin's native JSON and DOCX paths establish seams for future tests. |
| DesignCraft | Independent gate with no entry in this manifest. Open L0, v5/v6 retention, L1 screen/still/PDF and the L2 threaded story, composed lines, overset, injected reflow failure and reopen with the provider absent. |
| `TP-PAIR-WC/TX-R1`, WordCraft side of Pair acceptance | These labels cover the WordCraft UI and headless runs. Pair acceptance needs both installed hosts on the exact kit and checker digests, independent grants and the same fixture. Record `missing:wordcraft-moved-cell-projection` explicitly if a selected moved cell cannot be projected and mapped at the first offer. The required draw uses body paragraphs. |
| WC002-wide and other text workflows | Chapter aggregates, grammar quality, mixed-style `text::RewriteRange`, completion, decisions on native tracked moves, catalogue merge Jobs and local inference need independent checks. Hosted services and guest network remain outside this slice. |

## Validation

**Measured, 2026-12-13 UTC.** A standalone scratch Rust scan compared the
separator-enumeration reference against the SDK example's token loop with
anchors represented as byte triples. It passed 802,827 assertions, including
all four endpoint flag pairs across 16 tokens and 7 separators, checks at the
128-finding limit and 8 exact-range controls. This exercised only the
pure scan. The report uses the checked-in example and contract for the proposed
runner.

Both required validator commands exited 0 against `~/.cache/p07-1213/` by
16:52 UTC. `--gates wordcraft` reported 100 study rows and one binding for each
proposed gate. `--hash wordcraft WC002` returned `b27ecd2d47862f9b`
(FNV-1a 64). The kit clean pin
`7c9c70be34e1` has `ext-core` and `ext-store` only. The 11-crate kit at
`68bd8c3e27f5` is archival evidence. The planned dispatch, editor, IME,
history, save and PDF tests await a live kit and installed hosts. [Kit inventory](../W10-base.md)
