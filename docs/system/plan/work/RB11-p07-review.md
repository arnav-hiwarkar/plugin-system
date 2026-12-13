# RB11 · Blind review of P07 WC002 (text side)

**Reviewer.** RB11, Opus High. **Time.** 16:53 to 17:00 UTC on 2026-12-13 (`date -u`).
**Object.** The WC002 line in [P07 wordcraft.tsv](P07-wordcraft-gates/wordcraft.tsv) (line 2, 5,355 bytes).
FNV-1a 64 over the line without its newline is `b27ecd2d47862f9b`. This matches all three rows of
[gates-wordcraft.tsv](P07-wordcraft-gates/gates-wordcraft.tsv) (measured, scratch probe).
I read the row first, then [report.md](P07-wordcraft-gates/report.md), the X66 status row in
[joins/README.md](../joins/README.md), PR071, `sdk-examples.md` (f), and `document-api.md` §6 and §7.5.
WordCraft source is read at `286aa1442625` with `git --no-lazy-fetch show`.

## Verdict: reject

Several wrong guests pass every case, the held clause and the null. Each needs only an ordinary bug.
The fixed cases and the held draw never include a two-letter repeat, a numeric repeat, a multibyte
one-scalar repeat, or a positive whose outer edge is non-space whitespace (F1 to F3, measured).
On the host side, the hard counterexample is not caught by the row's own reopen clause. At the pin,
WordCraft's `file.open` on a path that is already open returns the in-memory tab (F4). An Accept merged
into a recent typing step is never exercised (F5). Each finding gives a minimal text fix. With F1 to F5
fixed, I expect to accept with nits.

## What holds (measured)

A scratch probe (`~/.cache/rb11-1213/probe.rs`, rustc 1.99.1, `char::UNICODE_VERSION` = 17.0.0, no
dependencies) ports the SDK loop from `sdk-examples.md:441-467` with its endpoint flags. It also
implements the report's separator-enumeration oracle independently.

| Claim in the row or report | Measured |
|---|---|
| “the the”, “🙂 the the”, “été été” whole paragraphs | (0,3,7), (5,8,12), (0,5,11). Correct. |
| “the the” clipped with the left flag only, or the right flag only | Empty in both. Correct. |
| “the the the” | (0,3,7) and (4,7,11). Correct. |
| “one the the” after injection | (4,7,11) only. Old `[3,7)` bytes still read “ the”. Correct. |
| Tab, two spaces, U+00A0, “the — the”, “the, the” | Empty. U+00A0 is `is_whitespace`. Correct. |
| “a a”, “Été été”, decomposed “cafe\u{301}” repeat | Empty. U+0301 is not `is_alphanumeric`. Correct. |
| 🙂 is 4 bytes, 1 scalar, 2 UTF-16 units. `e\u{301}` is 3 bytes, 2 scalars, 2 units | Correct. |
| SDK loop against oracle | Equal on all 31 inputs I tried. |

The row and the SDK rule agree. The oracle statements agree with the frozen predicates on every input I
measured. The failures are in coverage, not in the oracle.

## Findings

### F1 · Guest: no two-scalar or numeric positive (decision-changing)

**Wrong implementation.** The guest requires three or more scalars (`word.chars().count() > 2`), or uses
`char::is_alphabetic` in place of `char::is_alphanumeric`. This is the SDK loop with one predicate changed.
**Slips past.** Every token in the fixed cases and the report's draw lists has at least 3 scalars: `the`,
`theater`, `breathe`, `red`, `ink`, `été`, `café`, `déjà` and the drawn triples. Every positive is
alphabetic. The one-scalar control is a negative. The probe shows both variants equal the oracle on all
20 controls. They differ on “is is”, “to to” and “10 10” (oracle (0,2,5), variant empty), and the
alphabetic variant also misses “2026 2026” (oracle (0,4,9)). Two-letter doubles are the most common
real case.
**Fix (held, add to the draw).** “At least one two-scalar ASCII positive drawn from `is/to/of/in`, and
one all-digit positive of 2 to 4 drawn digits, each beside an allowed three-scalar positive.”

### F2 · Guest: byte length in place of scalar count (decision-changing)

**Wrong implementation.** `word.len() > 1` (UTF-8 bytes) in place of `word.chars().count() > 1`.
**Slips past.** The report requires “a one-scalar repeated token” but does not make it multibyte. A drawer
using the ASCII triples writes “a a”, which this guest passes. The probe flags “é é” as (0,2,5),
“日 日” as (0,3,7) and Hebrew “ו ו” as (0,2,5). The oracle gives none.
**Fix (held).** “The one-scalar negative uses a multibyte alphanumeric scalar (for example `é`, `日`, or a
one-letter Hebrew word inside the RTL run), beside an ASCII one-scalar negative.”

### F3 · Guest: only U+0020 separates tokens (decision-changing, depends on the draw)

**Wrong implementation.** The guest splits on `' '` alone, or on ASCII whitespace, and then applies the
alphanumeric and fold tests. This is a common shortcut.
**Slips past.** The whitespace controls in the row and the report are all negatives *between* the two
tokens. Nothing requires a positive whose outer neighbour is a tab, U+00A0 or U+3000. The phrase
“include valid findings beside these negatives” does not force adjacency. The probe shows this variant
equal to the oracle on every listed control. It misses “x\tthe the” (oracle (2,5,9)),
“the the\u{a0}x” and “the the\u{3000}x” (oracle (0,3,7)).
**Fix (held).** “At least one positive whose left token follows a tab, and one whose right token
precedes U+00A0 or U+3000, in the same paragraph as a whitespace negative.”

### F4 · Host: the reopen clause reads the in-memory tab (the hard counterexample)

**Question asked.** Does the reopen clause catch a host that records the accepted deletion as an
untracked edit and keeps the redline only in its in-memory review model, independently of that model?
**Answer: no, not from the row text.**

- At the pin, `file.open` on a path that is already open activates the existing document and returns
  `"alreadyOpen": true`. It reads no bytes: `crates/engine/src/cmd/file.rs:233-249`, and `find_open` at
  `crates/engine/src/session/documents.rs:670`. The TP-WC case says “save and reopen with the checker
  off”. It names no close, no fresh process and no independent parse. So “Reopen gives … tracked span”
  can be met from memory.
- The final PDF uses the final view, so an untracked deletion and a tracked one render the same.
  “Final PDF matches the independently edited native control” cannot see the difference.
- The in-session clause “a single native deletion … under the host author” catches the exact
  counterexample only if the verifier reads the native revision table. The row does not name the
  observation surface. A review overlay drawn as a strikethrough shows the same mark.
- A stronger variant passes even when the in-session model is read. The native model holds the correct
  tracked deletion, but the adapter's save resolves it, writing the final text. The in-memory reopen shows
  the span, the PDF matches, and the receipt hash binds the wrong bytes faithfully. Only the report's
  oracle step 4 catches it (“Read the reopened native ZIP independently”). The row brings in report.md
  only for “the document and interleavings”. “Matching saved parts” in the held clause has no stated
  reference.
- The save format is not named. `.wcraft` is not in the pin's open list (`crates/engine/src/io.rs:36`:
  docx … json, xml). Report.md lists the native ZIP as open work.

**Fix (TP-WC case and held).** Replace “save and reopen with the checker off” with: “save to `<named
format>`, close the document and end the host process, then reopen the saved bytes in a fresh desktop
process and a fresh headless process with the package uninstalled. Parse the same bytes with the frozen
independent reader => the document part keeps every text byte and carries exactly one new deletion
revision over `[3,7)` or `[7,11)` by the host author. Every other part equals the pre-accept save byte for
byte, except for the documented save stamps.” In the held clause, replace “matching saved parts” with
“saved parts equal to the oracle under the same independent read”.

### F5 · Host: Accept merged into a recent typing step (decision-changing)

**Wrong implementation.** The adoption joins the previous undo step when it is typing, or when the last
keystroke was under one second ago. In WordCraft, a step labelled `Typing` is absorbed into an open
typing group (`crates/engine/src/session/history.rs:9-14`). A host only needs to adopt through that label,
or call `join_next_undo` after recent typing. This breaks `document-api.md` §7.5: “End the typing group
before acceptance.”
**Slips past.** No case types and then accepts and undoes. TP-WC starts from a fixture and dismisses,
which records no history. The injection case and the held unrelated-revision branch accept after a
native edit but check only that the fix applies once, not Undo. “Each distinct approved overlap has one …
Undo” can be met on the clean baselines.
**Fix (add to TP-WC).** “On a fresh copy, type one character in a different paragraph, then select, check
and Accept the current review straight away => one Undo gives exactly the post-typing, pre-accept
snapshot with the typed character present; a second Undo removes the typing; Redo twice restores the
adopted state.” This is a relation between snapshots, not a timing check. A driver acting within
milliseconds also catches the one-second variant.

### F6 · Guest: finding cap and truncation never reached (decision-changing, depends on the draw)

**Wrong implementation.** The guest returns `Ok` with the first *k* findings, for a small *k* (for
example 2 per call), or truncates at 128 without the typed `TooLarge` error (`sdk-examples.md:452-454`).
**Slips past.** The report says “All fixture hits … stay under 128 findings”. Only the overlapping triple
is required to share a paragraph (2 hits). No draw requirement puts 3 or more hits in one dispatch.
**Fix (held).** “One paragraph with at least 5 positives. A separate paragraph with exactly 128 hits
returns all 128. One with 129 returns the typed `TooLarge` refusal, with no mark and no partial list.”

## Nits (accept with these after F1 to F6)

1. **Canonical finding.** In TP-C the row compares only (evidence start, deletion start, shared end).
   Spell out the full tuple in the row: rule `doubled-word`, evidence `[a,c)`, one replacement `[b,c)` with
   the empty fragment, and no related range. Today only the report holds it. A guest that replaces
   `[b,c)` with U+200B passes TP-C. TP-WC then catches it, but only as a mismatch on the native deletion.
2. **Unicode version.** “Frozen Rust Unicode tables” names no version. This rustc 1.99.1 reports Unicode
   17.0.0. Record `char::UNICODE_VERSION` of both the guest build and the oracle build in the freeze, and
   require them to be equal.
3. **Decomposed marks.** U+0301 is not alphanumeric, so the decomposed negative works. But Hebrew points
   (U+05B8) and Arabic harakat (U+064E) are alphanumeric. A pointed Hebrew repeat is a positive: (0,12,25)
   measured. Limit the decomposed negative to marks where `is_alphanumeric` is false, and allow
   pointed RTL text only as a positive.
4. **RTL acceptance.** For “X X” in a pure RTL run, deleting in visual order removes the first word and
   its space. The plain text is the same as the correct result. Give the two RTL tokens distinct styles,
   accept the RTL hit in the held draw, and compare the tracked range. The trusted-diff comparison
   probably catches this already (not verified).
5. **Same-counter injection.** `Paragraph::rev` is skipped by serde and renewed by `touch`
   (`crates/doc/src/para.rs:41-43`). So the injected state needs a driver hook in the installed build.
   Put that hook and its digest in the freeze. Show that the shipping build without the hook makes the
   same decision on the same injected snapshot, or mark that as owed.
6. **Refusal types and state.** The row names the typed refusal only for direct guest edits and for the
   stale injection. Name `Busy` for the IME branch and `StaleRevision` or `StaleAnchor` per held
   challenge. List the state compared after a refusal in the row: document, selection, undo and redo
   stacks, pending IME and its undo join (`ime_text_join_pending`), and publication records. Today that
   list is only in report.md.

## Not verified

- No dispatch, editor, IME, history, save or PDF test was run. There is no live kit or installed host,
  and the EffectCraft L2 slot and the native `.wcraft` ZIP do not exist at their pins.
- I did not check whether WordCraft's selection commands always close an open typing group. F5's fix
  does not depend on it.
- I did not read the public ProWritingAid article. The source citation was out of scope.
- Probe size: 31 inputs, 155 variant comparisons, 14 predicate facts. This is not a property-based
  sweep. The report's 802,827-assertion run covers SDK-against-oracle equality, not these variants.
