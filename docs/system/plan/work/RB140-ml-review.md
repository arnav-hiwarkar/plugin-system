# RB140 · MailCraft MA119 round 3 correctness

13 December 2026 UTC · RB140 · plugins-home `d83e31b02bfc`. I reviewed
[P19-mailcraft-gates/mailcraft.tsv:84](P19-mailcraft-gates/mailcraft.tsv#L84) and the committed
[round 3 report](P19-mailcraft-gates/report.md#L3). The requested `xtask joins docs --hash mailcraft MA119 docs/system/plan/work/P19-mailcraft-gates`
printed `e5b0461e3676b03e`. All app paths below refer to MailCraft `d5f3bbfe5aca`, read with
`git --no-lazy-fetch show`. The checkout HEAD was `36e145e41e8d`.

**Yes. Six wrong guests pass the paper gate with probability 1 over eight draws.** The simplest checks
whether *any* card matches before it checks the number of To addresses. Every K9 list of two or more
addresses includes T, which matches. On the same file, enter Z and W together. The guest reports
`missing`. The recipient policy requires `several`. No other factor needs to change.

RB117's named guests now fail. K10 survives a stricter masking check. K8 fixes the lock conflict but an
immediate file copy can precede the disk write. I could verify admitted inputs on paper only.

## Six passing guests

**Measured.** Each has zero differences from the reference in 275 lookups, including the nine V0 primes.
Each differs on the extra input in its row. Only the decision or selected card changes. All examples
use CRLF v4 cards and To entries accepted by the pin. T, Z and W are K9's addresses.

| Guest | Extra input and deciding rule | Reference → guest |
|---|---|---|
| Check for a hit before counting To entries | K9 V1, To `pat.z@zephyr.example, pat.w@zephyr.example`. Both miss. The two-entry rule comes first. | `several` → `missing` |
| Deduplicate equal adjacent To entries first | K9 V1, To T twice, both bare. `Address::parse_list` returns two entries. The policy counts entries, with no distinctness condition. | `several` → Pát Byrne |
| Search only `TYPE=work` | Use K6's existing file and To `other0@alt.example`. This is Tess0 Lund's unshared home address. The policy says any EMAIL. | Tess0 Lund → `missing` |
| Read at most two EMAILs | Take K6 card 0 alone. Put `one@alt.example` and `other0@alt.example` before the work address. Look up `Lee0.Q@mx0.example`. The policy says any position. | Tess0 Lund → `missing` |
| Count matching properties instead of matching cards | Take K6 card 0 alone. Give its home and work properties the same work address. Look up that address. Exactly one card matches. | Tess0 Lund → `ambiguous` |
| Compare Unicode-lowercased domains | Give card 0 work domain `k.example`. Enter `Lee0.Q@K.example` with U+212A. Only ASCII case may be ignored. | `missing` → Tess0 Lund |

**Source.** The last example resolves the uncertainty in [the report, lines 51–52](P19-mailcraft-gates/report.md#L51).
`crates/model/src/address.rs:8–15,110–113` checks for a local part, a dotted domain and no whitespace.
Lines 124–148 implement the different function `mailbox_address`. The probe got true from
`Address::is_valid` and `None` from that stricter function. The invalid-To exclusion does not apply.

**Paper proof.** K6 and K10 put the wanted mailbox on a work line in position one or two. No tested card
has two matching lines. K7 and K11 each use one work line. K9's 48 multi-entry lists all have a hit and
distinct entries. F and every possible held draw have one To entry per lookup, ASCII domains and one
work EMAIL per card, with distinct local suffixes for the two targets, the two decoys and the absent
address ([report:251–285](P19-mailcraft-gates/report.md#L251)). Thus the six guests deliver exactly
the same refusals or card and unchanged fields on every scheduled input, for any seed. Use the reference
for all other behavior, including reads, insertion and history. K2, K5, the save comparisons, K8 and the
null therefore have no distinguishing observation. The null still leaves `Hello ` alone. No probability
estimate or filtering is involved.

These are individual To-list or mailbox-matching faults. None needs a non-single To level crossed with
a K10 factor, an unlisted pair of axes or three axes. Under [X70](../README.md#L78), enumerate the
classes or bound the claims explicitly. For To, partition by entry count, distinctness and whether
zero, some or all entries hit. For cards, separate matching-property count within a card from matching-card
count, vary which type matches and state a supported position range and domain alphabet. Keep the
witnesses fixed and apply [X71](../LEDGER.md#L629) to the credited pairs.

## Requested controls

**K10 masking passes (measured).** I regenerated all 121 rows from the eight columns. There are 655
level pairs. The row excepts 135 pairs, the nine refusing levels times the 15 FN, TITLE and ORG levels.
For each remaining pair I required exact local case whenever local case was outside the pair and
no duplicate whenever duplicate was outside the pair, even for non-content pairs. All **520 of 520**
have such a row. The writer's weaker count also gives 520 with minimum one. No claimed pair relies
only on a third factor forcing refusal. This result covers the enumerated levels only.

**K9 editors pass by source and parser.** `crates/ui-egui/src/compose.rs:184–199,699–713` exposes
To, Cc and Bcc through Show Fields and `compose.set`. The latter writes the lines independently
(`crates/engine/src/cmd/compose.rs:1556–1560`). Direct Replies To accepts an empty field or T
(`crates/ui-egui/src/dialogs.rs:2719–2737`, engine `compose.rs:1258–1279`). The no-recipient check
is strict-send only (2080–2096, 2551). All four lists in all 84 combinations survived parse, validation,
format and reparse, including T in both To and Cc. The native reply builder deduplicates at 758–764.
That does not deduplicate hand-edited To lines.

**Display-name challenge (measured).** K9 includes both syntaxes but never the same single hit both ways.
The 12 single T lookups all use `"Pát B. (Sales)" <pat.b@ZEPHYR.example>`. Single Z is bare and
misses. T appears bare later in multi-entry lists where the answer must be `several`. A guest refusing
named hits fails K1 and K9. A guest refusing bare hits fails K3 on Ada, K7, K10 (10 of the 40 successful
lookups are bare) and K11. So the simple distinction is caught across cases. K9 alone gives no
same-address invariance test. The parser extracts the name and mailbox before projection
(`crates/model/src/address.rs:30–50,59–83,90–97`). The writer models a separate name and splits To
on commas (`~/.cache/p19c-1213/probe/src/main.rs:590–592,1611–1631`).

**Guest access fails for the first offer (source).** K5 and the scope would give guests Bcc.
[MailCraft design:143–148](../../apps/mailcraft.md#L143) withholds even Bcc counts and limits the
preview to approved To/Cc. Reply-To has no stated preview grant there either. Keep all four lines as
native inputs. Project only authorized fields, then use `obs.handoff@1` to check that hidden names,
addresses and counts never cross the boundary. K5 already withholds provenance credit. The ability to
type a line in the window does not confer permission to read it.

**Typed refusal fails as a literal SDK code (source and measured).** [SDK:4445–4472](../../sdk.md#L4445)
lists 31 top-level codes. None is `Several`, `Ambiguous` or `Missing`. File failure `Missing` concerns
the picked file. The writer uses a private Rust enum (probe:628–632). Three `Error::user(text)`
calls all give `Failed`. This need not require new SDK surface. Bind the three outcomes to distinct,
documented codes through `Error::new(code, text)` and check the actual returned code with
`obs.route_trace@1`. A guest that swaps two outcomes while retaining its displayed messages must fail.

**RB117 controls (measured).** Counts below are differences in the named clause alone.

| Wrong behavior | Deciding clause and failures |
|---|---|
| Fall back to Cc on an empty or unmatched To | K9, 16 |
| Greet the first matching To or use the second To | K9, 48 each |
| Merge same-FN duplicates or check only neighboring duplicates | K10, 24 and 32 |
| Fold only the first local letter | K10, 11 |
| Require uppercase names except TITLE or allow groups only on EMAIL | K10, 67 and 35 |
| Trim physical line ends or strip continuation whitespace | K11, one each, independent of held seed |

## K8 and native fixture feasibility

**Lock and settings pass by source.** `apps/mailcraft/src/main.rs:1876–1892` hands the explicit
mailbox path to `single_instance.rs:226–245`. `crates/engine/src/mailbox_lock.rs:15–32` resolves it
and appends `.lock`. A real byte copy in another directory gets its own lock. A second Rust process
failed to acquire the first lock and acquired the copy lock. With preferences enabled,
`crates/control-key/src/lib.rs:16–29` picks the platform settings subfolder. Main lines 338–357,
423–425, 1940, 2010, 2069–2071 load and apply its `ui.json` and use its own pictures directory.
`crates/ui-egui/src/reading/remote.rs:296–301` consults the download switch. P still has to trigger
a real runner-observed attempt.

**Immediate copy fails as a guarantee (source).** `crates/ui-egui/src/lib.rs:6746–6747` runs
`autosave_tick` **before** `draft_autosave_tick`. The latter calls `save_in_background` (6832–6855,
`crates/engine/src/session.rs:2023–2030`). That command replaces the message in memory and clears
compose dirty (`cmd/compose.rs:2656–2684`). The separate disk path can defer submission for 3 seconds,
then queues a snapshot and collects a revision-specific result later (UI lib:6941–6959,6974–6991).
An immediate copy can therefore contain G0 after G1. K8 correctly voids that mismatch. It cannot
establish a successful open from that copy. In a seven-step file model, copying before publication
gave seven stale bytes and copying after publication gave seven current bytes.

Bind the successful saver report for the exact path and revision before any further edit. Freeze that
committed snapshot under runner custody and keep the equality check. Include referenced content or
prove it inline. `crates/engine/src/store.rs:10–30,102–103,3356–3379` stores text or HTML over 1,024
bytes in the adjacent blobs directory. I did not establish that any scheduled body exceeds this limit.
Use [RN2:39–40](RN2-runner-contract.md#L39) for file and live-state custody. Never substitute a fixed delay.

**Native reply construction fails on the literal M0 (source and measured).** With Subject `Order 7`
and References `[r0, m0]` on M0, pinned `prefixed("RE", …)` and `references_of` give `RE: Order 7`
and `[r0, m0, m0]`, including the repeated ID. The row compares `Re: Order 7` and `[r0, m0]`.
See engine `cmd/compose.rs:385–388,692–703,801,840–847,2117–2124`. A plain-only M0 also produces
plain body text with no separate quote (636–654, 802–825, 841–844). The mark comes from the HTML
route (529–545). Reopening splits at the mark (1369–1391). If prebuilding D and D6, specify those
records directly. For native construction give M0 only r0 in References, supply a displayed HTML
alternative, and use the native subject or explicitly edit it before freezing. These are setup issues
independent of the six guests.

## Scope and replay

**Paper trace.** Pick contacts with `file.read(range)` under `files`, project the approved recipient
fields and caret range via `query.project::<T>()` under `document.read`, then apply
`tx.text()?.replace(anchor, text::Fragment::plain(value))` to the detached body under `document.edit`
([SDK:4270](../../sdk.md#L4270), [3608](../../sdk.md#L3608), [2376](../../sdk.md#L2376)).
The pinned seams are the recipient setters above and `crates/model/src/rich/body.rs:512,727–732`
for insertion and single-step history. A no-op leaves paragraph 2 at `Hello ` and inserts no selected
card. The network control belongs to the native reader. No guest network grant is needed.

**Measured.** Run in `~/.cache/rb140-1213/` with
`TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --release --offline -j 3`.
The dependency-free probe uses the pin's address methods with serialization annotations removed,
and its two header functions with a two-field message substitute. All 20 cached vCards in
`~/.cache/p19c-1213/draws/` matched hashes in the committed round 3 report. The reference checked
the result class for 36 F/held lookups, 33 K6–K7, 84 K9, 121 K10 and one K11. It compared selected
card index and unfolded fields before unescaping, or refusal kind. This is sufficient for the decision
mutations. The remaining output equivalence is a paper argument. I did not run MailCraft, the adapter,
a live reader, downloader or saver, or independently regenerate the entire MIME and history model.

| File | SHA-256 |
|---|---|
| `src/main.rs` | `b041c5a3c91c09e1a5ab0b304dc53ea2cf941aabe662234ec6c44d302b46e654` |
| `src/address.rs` | `e5e988bf846c79ef649ed81f0287c171fb290dc16672afe5cabe95e0ebaa353b` |
| `src/header.rs` | `818a0209ea98f6a44f17284704fd65bb38435c7e178bf81590983774d8dfc9d1` |
| `run.txt` | `4a5f71c42dbdb816b30256cacd18a972bbd6aef63008ec672a32183633942599` |

Verdict MA119: reject e5b0461e3676b03e
