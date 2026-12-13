# RB117 · MailCraft MA119 round 2 correctness review

**13 December 2026, 21:03–21:18 UTC** (`date -u`). Reviewer RB117, Opus High. Row hash `8778da42bba353bd`, printed by
`tools/xtask/target/debug/xtask joins docs --hash mailcraft MA119 docs/system/plan/work/P19-mailcraft-gates` at
plugins-home `9734a33`. MailCraft source read at `d5f3bbfe5aca` (committed 2026-12-13 17:28:06 UTC) with
`git --no-lazy-fetch show`, read-only. No build ran in an app checkout.

I wrote my own findings before I read the writer's report or probe:
`~/.cache/rb117-1213/own-findings-before-report.md`. Findings 1, 2, 4, 5 and 6 below come from that list.

## Answer

**Yes.** Seven wrong guests pass every credited clause (K1 to K4, K6 to K8), fixture F and all eight held draws
with probability 1. None of them is in the row's uncredited set. The deciding one is the hard counterexample: a
guest that takes the card of a **Cc** recipient when the To address has no card. The row's text says to refuse that
case, but no clause runs it, and the row does not declare it uncredited. K8's "open 1 in a fresh process" also
cannot run as written while the compose session must stay open, because MailCraft allows one process per mailbox.

RB97's and RB98's findings are closed in the row text. Two details are left: K8's fresh-process open needs a stated
route (finding 6), and the draws are replayable. I rebuilt the eight draw seeds and the first fields of every
draw from the report's generator text alone.

## Findings

Status tags: **measured** (my probe ran it), **source** (read at the pin), **paper** (reasoned from the row text).

### 1. Cc fallback passes everything (deciding)

- **Wrong guest.** If the To address matches no card, the guest looks up the Cc addresses and greets that card.
- **What the row says.** The acceptance uses only "the To address", and no match there gives the typed refusal
  `missing`. The refusal column says the same: "A recipient address no card in the picked file holds". So on paper
  the row **refuses** this case. It does not accept it, and it does not leave it undefined.
- **Why it passes.** Cc, Bcc and Reply-To are empty in F, in F6 and in every draw. The save comparison checks that
  they stay empty. It never fills one. K5 is the only clause that limits what the guest reads ("the To line's
  addresses and display names"). K5 is uncredited until `obs.handoff@1` passes its control. The scope widens the
  read further: `document.read(draft anchor and visible recipient contacts)` covers Cc in plain words.
- **Measured.** `CcFallback` passes all 60 credited lookups: K1, K3 and K4 on F, the 32 K6 lookups, K7, and K1, K3
  and K4 for each of the eight draws. It greets Pát Byrne on X1 (To `pat.z@zephyr.example`, Cc
  `pat.b@ZEPHYR.example`), where the row wants `missing`. Pass probability over the eight held draws: **1**.
- **Not uncredited.** The row's uncredited list names other pairs, three-axis faults, folds in FN, ORG or EMAIL,
  vCard 2.1 and 3.0, and the server-account save path. A Cc axis is not one of the five enumerated address axes, so
  "every other pair" does not cover it. X70 asks to enumerate the axis or declare it. The writer lists "Cc, Bcc and
  Reply-To not modelled" only in the report, and report-only limits do not bind the gate (RB97 said the same).
- **This draft can really have a Cc.** Reply All fills Cc from the original's To and Cc (`crates/engine/src/cmd/compose.rs:785-798`), and
  `build_as` parses all three lines (`compose.rs:2091`). (source)
- **Closure.** Either narrow the scope to `document.read(draft anchor and To line)`, so the host cannot hand over
  Cc, and add a fixture with a Cc that holds a card's address while To misses (expect `missing`, body unchanged). Or
  declare non-empty Cc, Bcc and Reply-To uncredited in the row.

### 2. A To line with two addresses is undefined

- **Wrong guest.** Tries each To address in order and greets the first one that matches.
- **What the row says.** "the To address" is singular. The row does not say which address decides, or whether two
  addresses give a refusal. Reply-to-sender and Reply All both put several addresses on the To line
  (`compose.rs:768-794`). (source)
- **Measured.** `MultiToFirstMatch` passes all 60 credited lookups. On X2 (To `pat.z@…; pat.b@ZEPHYR.example`) it
  greets. My reference, which uses the first address only, refuses `missing`. Both pass the row, so the row cannot
  tell them apart. Probability **1**.
- **Closure.** State the rule (for example: exactly one To address, otherwise a typed refusal) and add one
  fixture with two To addresses, or declare more than one To address uncredited.

### 3. Ambiguity is tested only with an adjacent duplicate that has a different FN

- **Wrong guests.** (a) `MergeSameFn`: when every matching card has the same FN, it treats them as one person and
  greets the first. That is a common contact-merge habit. (b) `AdjacentOnlyAmbiguity`: it reports `ambiguous`
  only when the two matching cards sit next to each other.
- **Why they pass.** In K6, bit 4 always puts the duplicate card right after the target, with FN `Dup<k> Two`. The
  target's FN is `Tess<k> Lund`. F's decoys share the target's FN, but they hold other addresses, so they never
  match. No draw holds a shared mailbox.
- **Measured.** Both pass all 60 credited lookups. On X3 (two cards share FN Pát Byrne and hold `pat.b`) and on
  X4 (duplicate mailbox with card A between), each one greets where the row wants `ambiguous`. Probability **1**.
- **Not covered by the uncredited list.** "Duplicate FN equal" and "duplicate position" are not enumerated axes.
- **Closure.** Give the bit-4 duplicate the target's FN in half the combinations, or add two fixed lookups: one
  with an FN-equal duplicate and one with a card between the two.

### 4. K6's case-swap axis cannot see a partial case fold

- **Wrong guest.** `FoldFirstLetterLocal`: compares the local part ignoring the case of its first letter only.
  The rest is exact, and the domain is compared ignoring ASCII case.
- **Why it passes.** K6 bit 0 swaps **every** letter of `Lee<k>.Q`. Any fold that leaves even one letter strict
  still refuses there, so only a whole-part fold is caught. No other input changes the case of a local part.
- **Measured.** Passes all 60 credited lookups. It greets on X7 (card `Pat.b@zephyr.example`, To
  `pat.b@ZEPHYR.example`), where the policy wants `missing`. Probability **1**. It is less likely to occur than
  findings 1 to 3, but the policy says "local part exactly".
- **Closure.** Add one lookup where exactly one letter differs in case.

### 5. Property-name case and group prefix are credited for one property each

- **Wrong guests.** (a) `UpperOnlyNamesExceptTitle` matches FN, ORG and EMAIL only when they are upper case. It
  matches TITLE in any case. (b) `GroupOnlyOnEmail` strips a group prefix from EMAIL only.
- **Why they pass.** Only the title property name varies in case (F, V0, the draws). Only EMAIL gets a group prefix
  (K6 bit 3). The credited input is any vCard 4.0 in UTF-8. RFC 6350 §3.3 makes every property name case-insensitive
  and allows a group on any property (public, cited by RB97 at the same section, not reopened by me).
- **Measured.** Both pass all 60 credited lookups. (a) refuses `missing` on X8 (`email;type=work:`). (b) loses the
  company on X9 (`item9.ORG:`). Probability **1**.
- **Closure.** Give one fixed card a lower-case `email` and `fn` and a grouped ORG or TITLE. Or narrow "credited
  input" to upper-case names other than TITLE and groups on EMAIL only.

### 6. K8's open 1 in a fresh process cannot run on the live mailbox

- **What the row needs.** Each generation G1 to G6 is opened "open 1 in a fresh process with an empty picture
  cache". Between those generations the same compose session must stay open, because G2, G3, G5 and G6 come from
  `compose.undo` and `compose.redo` on the in-memory body (`body.rs:727, 732`).
- **What the pin allows.** One MailCraft per mailbox file. A second start on the same file hands its arguments to
  the first window and exits (`apps/mailcraft/src/main.rs:11-13, 1876-1892`, `single_instance.rs:1-40`). A restart
  drops the compose history, and draft G1 is overwritten by G2 under the same Message-ID X. (source)
- **Effect.** As written, open 1 of G1 to G5 is not feasible. The row does not name a way around this, such as a
  fresh process on a byte copy of the mailbox file taken right after each save (`--mailbox <copy>`, a separate
  lock). Without one, the fault in brief item 4 escapes in practice, even though the clause credits it.
- **Closure.** Name the snapshot route in K8, or let the runner observable say it. If only a runner observable can
  do this, name it (X69).

### 7. A fold next to a value space is caught only by the held seed

- **Wrong guests.** (a) `TrimEndPhysical` trims trailing spaces and tabs from each physical line before it unfolds
  (a common way to drop a CR). (b) `TrimStartContinuation` strips every leading space or tab of a continuation,
  not exactly one.
- **Held draws.** Both **fail**: (a) on draw 0, whose V1 title fold at offset 84 follows a space, and (b) on
  draw 7. F, K6 and K7 never put a fold next to a value space. K7's nine pieces hold no space.
- **Fresh draws (measured).** On 100 fresh eight-draw groups from the same generator, (a) passes 32 and (b) passes
  33. That is about 0.3, far above 0.05. The same reasoning made the writer add K7 for the split escape (0.83).
- **Why this matters.** The row says "eight draws from the base seed the runner records". If the runner records any
  seed other than `0x19132026`, these faults pass about one time in three. TITLE folds are credited: the row
  declares only folds in FN, ORG or EMAIL uncredited.
- **Closure.** Add a space piece to K7 (fold right before and right after a value space, with each fold
  character), or state that the held draws are exactly the eight in report.md.

### 8. Minor

- **F6 start state.** D6 is "a second local HTML reply draft with draft D's starting text". The row does not say
  whether D6 was saved with Save Draft before K6, what its Message-ID is, or its To line before K6. G7's "record
  comparison for D6" depends on that. A timer save of a draft never saved by hand is stored as autosaved
  (`compose.rs:2544-2547`). The compared fields do not include that flag, so this is a replay gap, not a fault.
- **Host identity vs row policy.** The comparison column says "Native merge of the same contact fields". MailCraft's
  own `Address::same_mailbox` ignores ASCII case in the **whole** address (`crates/model/src/address.rs:116-118`).
  So a guest that follows the host's native rule is `GFoldLocal`, and K6 rejects it. The row states its policy
  plainly, so this is consistent, but the comparison column should not suggest parity with the native rule.
- **LF or mixed line ends and invalid To entries.** All inputs use CRLF. RFC 6350 requires CRLF, so a guest that
  rejects LF-only files is not wrong under "credited input". Saying so in the row costs one phrase. The row also does
  not say what the guest does with a To entry that `Address::is_valid` rejects. A draft saves without the strict
  check (`compose.rs:2080-2091`, `strict` false). A non-ASCII domain is in that set (`address.rs:124-150`), so
  `UnicodeDomainFold` (passes 60 of 60, greets on X10) probably cannot arise from a valid To line. I did not read
  `is_valid_email`.

## Brief checks, one by one

| Check | Result | Deciding clause |
|---|---|---|
| Guest lowercases the whole address | **Fail**, 16 of 32 K6 lookups (every bit-0 case) | K6 |
| Guest selects by display name | **Fail**, 24 K6 lookups | K6 (bit 0 without bit 4, and bit 4) |
| Guest takes an EMAIL with TYPE only at the first position | **Fail**, 8 K6 lookups (bit 2 set, bits 0 and 4 clear) | K6 |
| K6 crosses every pair of the five axes, with the others unmasked | **Yes.** It is the full 2^5 product. For pairs among bits 1 to 3, the unmasking values (bit 0 and bit 4 clear) occur 8 times | K6 |
| Escapes decoded before unfolding | **Fail**, F K1 and K3, K6, K7 and all draws (27 lookups) | K1, K7 |
| Fold right after a backslash mishandled (backslash dropped) | **Fail**, K7 and draw 2 K1 | K7 |
| CRLF vs LF | Every credited input is CRLF. A guest that splits on LF and keeps CR fails 27 lookups. LF-only input is outside credited vCard 4.0 (finding 7) | K1, K7 |
| Fold next to a value space (not in K7's piece list) | `TrimEndPhysical` **fails** held draw 0 (fold at offset 84 right after a space). `TrimStartContinuation` **fails** held draw 7. Fresh eight-draw groups: see below | draws (K1) |
| Host: right body, stale In-Reply-To only after `compose.redo` | Dropped or changed In-Reply-To: **fail** G3 and G6. A stale snapshot gives `m0`, which equals the right value, so it is not a wrong outcome | K2 (G3), K3 (G6) |
| Host: Save Draft after Undo writes a second draft | **Fail** G5 (and G6) | K3 "Drafts holds exactly one" |
| Reader fetches on the first open after a restart, only for timer saves | Credited, not uncredited. **Fail** G1 and G3 open 1, but only if open 1 can run (finding 6) | K8 |
| Hard counterexample: Cc card when To misses | Row text **refuses**. No clause runs it. **Passes** with probability 1 | none (finding 1) |

**Fold-next-to-space faults on fresh draws.** The held draws catch both, so they are closed for the held set. On 100 fresh eight-draw groups, `TrimEndPhysical` passes 32 and `TrimStartContinuation` passes 33 (measured). See finding 7.

## RB97 and RB98

| Finding | Closed? |
|---|---|
| RB97 (1) Save Draft keeps the earlier To | Yes. To is compared on G1 to G7 and on reopen |
| RB97 (2) stale text part on Save Draft | Yes. The text part is compared on every save |
| RB97 (3) second open fetch | Yes in the clause (two opens per generation plus control P). Feasibility gap in finding 6 |
| RB97 oracle (quote taken after the guest) | Yes. The quote is frozen before any guest action |
| RB97 unstated axes (first EMAIL, group, shared mailbox, TITLE `\;`, split escape, Message-ID, mtime cache) | Yes. K6 and K7, every save under X, equal mtimes with fresh handles. Measured for the guest-side ones |
| RB97 CSS `url()`, `srcset`, prefetch | Declared uncredited in K8 |
| RB98 pinned reader decodes before unfolding | Yes. The guest parses bytes. I measured the reference unfolding bytes first on F, K7 and the draws |
| RB98 draws not replayable | Yes. From the report text alone I rebuilt the eight draw seeds and given, family, `email_b` and `email_a` of all eight draws (measured, exact match). All 19 file SHA-256 values match the report |

## Probe

`~/.cache/rb117-1213/probe/src/main.rs`, SHA-256 `03162abf5559f8b6a22da60aec41754e86e1eb53db4d2101f1facf014a464e64`. No dependencies and no comments.
Built with `TMPDIR=~/.cache/rb117-1213/tmp CARGO_TARGET_DIR=~/.cache/rb117-1213/target cargo build --release --offline -j 3`.
Output: `~/.cache/rb117-1213/run1.txt` (SHA-256 `92a287f35f3a63d004f8e90fa83c728fcd51ae76281e23c8fdb22f1559457bd9`) and `run-groups.txt` (SHA-256 `6cda16ceafc011b99873ffa3e7b8b7a59a4debc90d02cb76a20f6231fe1fb155`).

- **Inputs.** The writer's dumped files (`~/.cache/p19b-1213/draws/`), checked against every SHA-256 in report.md.
  The To values and expected greetings come from report.md's printed draw lines.
- **Reference.** My own byte-level unfold (CRLF plus exactly one WSP), then UTF-8, then unescape. Matching follows the
  row's policy. The reference passes **60 of 60** credited lookups and gives every expected greeting in the row and
  report (F, K3, K4, 32 K6, K7, 24 draw lookups).
- **Wrong guests.** 16, one per check above. Eight fail at least one credited lookup. Eight pass all of them (findings 1 to 5 and `UnicodeDomainFold`).
  Counterexamples X1 to X11 lie outside the credited inputs and show what each passing guest gets wrong.
- **Host model.** Six G1 to G6 steps with a stored record (body, In-Reply-To, draft count) and two opens. It is paper,
  as in the writer's probe.
- **Fresh groups.** The writer's binary (`~/.cache/p19b-1213/target/release/p19probe`, same generator) wrote 100
  eight-draw groups at base seed XOR (`0xa5a5000000000000` + t). My parser compared each fold guest with the
  reference on the target card.

## Limits

- I did not run MailCraft. The host, writer and reader are paper, as in the writer's report.
- I did not re-run the writer's 47 wrong implementations or its ablations. I re-checked the guest-side ones with my
  own parser.
- `Address::parse_list` and `is_valid_email` not run or read in full.
- The single-instance reading (finding 6) is from source comments and `main.rs` control flow. I did not start two
  processes.
- RFC 6350 sections are cited from RB97 and RB98's reads (13 December 2026). I did not reopen them.

Verdict MA119: reject 8778da42bba353bd
