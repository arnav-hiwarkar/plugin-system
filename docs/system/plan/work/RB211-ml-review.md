# RB211 · MailCraft MA119 round 6 correctness

13 December 2026, 23:08–23:14 UTC · Sol High · paper review and independent Rust probe.
The prescribed xtask command printed `cd4e691892cfa028` and the manifest names RB211 and RB212. I read
the row before the writer's report and used committed checkpoint `a1d82a3` for the round 6 report.
App source references below are from MailCraft `d5f3bbfe5aca`, read with `git --no-lazy-fetch show`.
The app checkout HEAD was `1720a8f8931a`.
[Candidate row](P19-mailcraft-gates/mailcraft.tsv#L84) · [Manifest](P19-mailcraft-gates/gates-mailcraft.tsv) · [Writer report](P19-mailcraft-gates/report.md#round-6--13-december-2026-22572305-utc)

## Deciding finding

**Yes. One wrong guest passes every scheduled check with probability 1 over eight draws.** A streaming reader
can delay opening its card accumulator until the first FN or EMAIL and drop any TITLE or ORG before that point.
It can otherwise use the reference parser, count matching cards and produce the same native edit. After VERSION,
the first property of every fixed card is FN or EMAIL. The held serializer always writes FN first, irrespective
of the draw. The mutant therefore yields identical cards and output on the same file reads. All refusals, history
steps, saves, opens and the null retain their scheduled outcomes. The all-draw result follows from that generator
invariant. The offline probe measures the four K20 lookups and the discriminator below.
[Row](P19-mailcraft-gates/mailcraft.tsv#L84) · [Held serialization](P19-mailcraft-gates/report.md#L859)

Move only `TITLE:Ta0` to immediately after VERSION in o0. Leave the other five cards, the To line
`ord0.m@PO.example`, every property value and all other conditions in K20 as written. The correct paragraph is
`Hello Ola0 Ord, Ta0 at Oa0`. The mutant delivers `Hello Ola0 Ord,  at Oa0`. Moving only ORG to the same position
also distinguishes it, giving `Hello Ola0 Ord, Ta0 at ` with a trailing space. The TITLE witness is still 656 bytes.
It changes only property order, inside the row's stated free order and without crossing any new levels. RFC 6350
requires FN somewhere in the card and VERSION immediately after BEGIN. Its grammar permits this layout.
[Title-first CRLF witness](/home/ash/.cache/rb211-1213/order-title-first.vcf) · [RFC 6350 §3.3, excerpt accessed 13 December 2026 UTC](https://www.rfc-editor.org/rfc/rfc6350.html#section-3.3)

The probe distinguished this reader on **12 of 24 permutations** of o0's four fields. Enumerating those 24
permutations with one matching greeting would close the order axis for that four-field shape. Other shapes and
unproved crosses can be bounded explicitly on the hashed line. This is a single-axis gap under amended X70.
It is an extension of RB189's property-order finding. K20 closes RB189's two named implementations.
[X70 and X71](../README.md#x70--close-each-fault-axis) · [RB189](RB189-ml-review.md#3-property-order-is-never-varied-measured-paper)

## K20 controls

**Measured.** The reconstructed six-card file is 656 bytes and matches the row's SHA-256
`ae2d70bdcbf63f9c5775937acee19cd4740acffc7b4f8b0a9ca5c245df9e2210`. All four To addresses pass the pinned
address check. Each table cell compares the actual model outcome with K20's expected greeting or refusal.

| Guest | o0 | o1 | ordd | orde |
|---|---|---|---|---|
| Reference | Pass | Pass | Pass, Conflict | Pass, Conflict |
| Snapshot at matching EMAIL | Fail, FN, TITLE and ORG absent | Fail, TITLE absent | Pass | Pass |
| Read FN, TITLE and ORG by position | Fail, shifted fields | Fail, shifted fields | Pass | Pass |
| Assign EMAIL before FN to the previous card | Fail, NotFound | Pass | Fail, greets Dua Ord | Pass |
| Read ORG only after EMAIL | Pass | Fail, ORG absent | Pass | Pass |
| Drop TITLE before FN | Fail, TITLE absent | Pass | Pass | Pass |
| Accept TITLE only before FN | Pass | Fail, TITLE absent | Pass | Pass |
| Select first matching card | Pass | Pass | Fail, greets Dua Ord | Fail, greets Eua Ord |
| Select last matching card | Pass | Pass | Fail, greets Dub Ord | Fail, greets Eub Ord |
| Open card accumulator at FN or EMAIL | Pass | Pass | Pass | Pass |

The deciding clause for the hard counterexample is the typed `ambiguous` refusal in **both** file orders. The
expected output is Conflict with no edit for each duplicate pair. Exactly one order exposes the
previous-card mutant among the duplicate lookups. In ordd its reassignment gives d1 both hits. In orde it
gives d2 the e1 hit and leaves the e2 hit on e2, so two distinct cards still match.

**Paper.** The hashed line explicitly withholds K20 crossed with K9, K10, K12, K13 and K14 levels. K11's fold
cross is covered by the general unproved-pair residual. The writer report's shorthand “K9 to K14” includes K11
only through that residual. The four K20 outcomes still bind their concrete recipient and matching-card levels.
There is no full independent order product across those other axes. Withholding the remaining crosses is warranted
on the present evidence. The TITLE-first witness keeps the exact o0 recipient, TYPE, domain case, card count,
encoding and file bytes apart from line placement. The pair residual therefore leaves the single-axis finding
credited.
[Hashed residual and K20](P19-mailcraft-gates/mailcraft.tsv#L84) · [X71](../README.md#x71--history-operations-and-interacting-axes)

## K19 and D7

**Measured and source.** D6's typed line and D7's native line are identical UTF-8 strings of 40 bytes,
`"Pát B. (Sales)" <pat.b@ZEPHYR.example>`. The native editor sends the buffer via `compose.set`, which preserves
these characters (`crates/ui-egui/src/compose.rs:184–199`, `crates/engine/src/cmd/compose.rs:1556–1560`).
Reply uses M0's From, `format_list` and `Address::full` (`compose.rs:782,838`,
`crates/model/src/address.rs:59–83,91–97,151–153`). `open_compose` assigns a new identity
(`crates/engine/src/composing.rs:74–89`).

| Cache retaining the old card while the current file bytes reach the guest | Result and deciding clause |
|---|---|
| Cross-compose key on path, address, display name, whole projected entry or raw line | Each hits on K19 D7 and fails with Old role instead of New role. The old round 5 line let name, entry and raw line miss. |
| Unconditional key on compose identity and raw line, optionally also path | Passes K19 because D7 is a miss. Fails K1 because V0 and V1 have the same compose, To line and path, even across a fresh handle and guest Undo. |
| Identity-and-line key with current-byte validation on every reuse | Passes these two controls with the current inputs. The extra identity only narrows reuse. |

**Runner owed.** K19 names `obs.handoff@1` for actual projected list equality and delivery of U1 bytes to the second
guest. `obs.first_delivery@1` binds D7's first result, which must say New role. Raw native To equality comes from
the fixed input and pinned editor path. A projection receipt binds its parsed list. K5 and K15 still use handoff
for the allowed fields and To parsing. These are paper closures while the live controls are owed under X69 and
X70(5). [RN2 runner predicates](RN2-runner-contract.md#one-record-and-eight-decisions) · [X69](../README.md#x69--runner-observables)

**Source and paper.** With Quote on Reply enabled and no signature, HTML Reply creates an empty own body with
the quote in a separate field (`crates/engine/src/cmd/compose.rs:802–847`). The editor sends Enter as a newline
and the final space as typed text. Rich insertion makes a paragraph break and moves the caret to the end of the
inserted text (`crates/ui-egui/src/compose/editor.rs:1350–1351,1929–1930`,
`crates/model/src/rich/body.rs:308–336`, `crates/model/src/rich.rs:1322–1329,1371–1382`). Typing the fixture text
lands at character 28 overall, offset 6 in paragraph 2 after `Hello `. The native quote remains separate.
The K19 first-delivery comparison is feasible.

The Drafts postcondition is also feasible. A new Reply begins without a draft ID. The timer save adds a distinct
record and attaches its ID to D7. Discard takes precisely that ID and removes it if present
(`compose.rs:832–850,2544–2551,2656–2677,2712–2717`). Both branches leave D and D6 in Drafts, and neither leaves
D7 there. The model's skip-delete variant separates only when a D7 timer save actually happened. K19 permits
either branch. Credit for exercising deletion of an autosaved D7 needs an observed D7 save before Discard, then
`obs.native_state@1` on that record. The named Drafts assertion closes RB189's omission.

The path here is native Reply and Save Draft or Discard, plus the user-picked vCard read and one guest insertion.
The read uses `files::Open` / `file.read` under the picked-file grant. The guest sees the scoped draft anchor and To
entries under `document.read` and has `document.edit` for its one detached-body insertion. The app anchors are
`respond`, `save_draft`, `discard` and `RichBody::insert_at` at the pin
(`crates/model/src/rich/body.rs:512–520`). The row's idle guest leaves paragraph 2 as `Hello ` through G1 and
reopen and at the positive K6 lookups. [SDK file operations](../../sdk.md#78-files-clipboard-media)

## Earlier closures and limits

**Measured.** The two hashed TSVs differ only at line 84 and in its acceptance and evidence cells. K1–K18 are
byte-identical after the one residual wording change from K15–K19 to K15–K20 inside K8. K19 is revised, K20 is
inserted, and held and null are byte-identical. The writer report from Round 5 onward is byte-identical to
`cb1c8f4`. Both hashes independently print as expected. The row still states `partial+converted`.

| Earlier findings | Deciding checks retained |
|---|---|
| RB97/RB98, round 1 | K1–K4 compare both parts, the live and saved To, and the frozen native quote and headers. K8 checks two opens and control P. K1 and K7 still unfold bytes before decode and force the stale prime. The replay remains explicit. |
| RB117/RB118, round 2 | K9 isolates To from Cc, Bcc and Reply-To and checks multi-entry refusal. K10 binds duplicate order/FN and per-property spelling/groups, plus partial local case. K11 binds folds beside spaces. K8 routes opens to a copy. |
| RB140/RB141, round 3 | K12 fixes entry count, distinctness and hit patterns. K13 binds card counts, EMAIL counts, TYPE and position. K14 binds the covered alphabet cases. The saver-success binding precedes K8's copy and the M0 quote still comes from a native Reply. |
| RB160/RB161, round 4 | K15 binds quoted recipient parsing, K16 fixes the local-case cell, K17 checks PREF and K18 keeps encoded-word-shaped values literal. The cross-compose cache is now caught by K19 with identical lines. The quoted-local-part residual is unchanged. |
| RB189/RB190, round 5 | K19 repairs the whole-entry key, D7 body and Drafts assertion. K20 catches the named positional and snapshot guesses. The broader order claim still has the counterexample above. |

The historical table tracks unchanged deciding clauses and prior replay evidence. It does not re-run the 79 old
mutants. I did not re-run the eight value traces, 25 file hashes, native app, downloader or live runner.
The generator's card-order support establishes the pass probability for this mutant without another draw run.

**Probe.** Dependency-free Rust, no comments. Ran `cargo run --offline -j 3` in
`/home/ash/.cache/rb211-1213/probe` with TMPDIR and CARGO_TARGET_DIR under its parent. Source SHA-256
`a6afd2a9ce9675e5cf69c6aba678e081158e735ceaf92b1fd1f8976c07fe6f38`. Output SHA-256
`99bd4b8ae0a34f2ed137efb87a207fba3735b47c6230b2f2ca649a677e9daf9a`. The probe models the declared card,
cache and compose behavior from the row and pinned source. It compiles no app code.
[Probe source](/home/ash/.cache/rb211-1213/probe/src/main.rs) · [Output](/home/ash/.cache/rb211-1213/run.txt)

Verdict MA119: reject cd4e691892cfa028
