# RB212 · MailCraft MA119 round 6 · recomputation

Reviewer RB212, 13 December 2026, 23:08–23:13 UTC (`date -u`). Bounded recomputation of writer P19f's round 6
(`P19-mailcraft-gates/report.md`, section "Round 6"). I used only the committed report, the candidate study, the
round 5 study at plugins-home `HEAD` (`3c2672e`) and MailCraft pin `d5f3bbfe5aca`. I read no writer scratch
directory. No build ran in an app checkout.

Probe: `~/.cache/rb212-1213/probe/src/main.rs`, edition 2024, no dependencies, no comments, built with
`TMPDIR=~/.cache/rb212-1213/tmp CARGO_TARGET_DIR=~/.cache/rb212-1213/target cargo build --release --offline -j 3`.
Source SHA-256 `24c0517136872d7fb98ea175c47521bf2d41fa5ee18d34562b1086dd1e73341c`. Output
`~/.cache/rb212-1213/run.txt`, SHA-256 `d81925ae7da9a0b4ab35a47dc0f2243ea24efeb92410a750c71376ce75a85856`. The
probe has its own SHA-256 (checked: `sha256("abc")` gives the standard `ba7816bf…15ad`), SplitMix64, serialiser,
folder, a vCard reader and the K20 guests, all written from the report's text.

## 1. Hash and diff (measured)

| Check | Result |
|---|---|
| `xtask joins docs --hash mailcraft MA119 docs/system/plan/work/P19-mailcraft-gates` | `cd4e691892cfa028`, as stated |
| Candidate against the installed `docs/system/plan/joins/mailcraft.tsv` | `diff` shows one hunk, `84c84`: only the MA119 line |
| Round 5 study (`git show HEAD:…/P19-mailcraft-gates/mailcraft.tsv`) hash | `19438bc30d6fa603`, so `HEAD` holds round 5 |
| Round 5 against round 6, line 84 | 12 fields in both. Only field 10 (acceptance) and field 12 (evidence) differ. Case clauses 19 → 20 |
| Field 10 changes | (a) new K20 clause, "after case 18"; (b) K19 now "after case 20", with the named To line, D7's typed starting text, the same-list `obs.handoff@1` binding and the D7, D, D6 Drafts check; (c) "K15 to K19" → "K15 to K20 are fixed witnesses". Nothing else in field 10 changed |
| Field 12 change | P19e round 5 → P19f round 6, K9 to K19 → K9 to K20, 79 → 83 wrong implementations |

This matches the report's "Changed values" table. Case order in the row: … K18, K20 (after case 18), K19 (after
case 20). Every "after case n" refers to clause Kn, so the order is consistent.

## 2. `/picked/order.vcf` and K20 (measured)

- I rebuilt the file from the report's fenced text with a CRLF after every line: **656 bytes**, SHA-256
  **`ae2d70bdcbf63f9c5775937acee19cd4740acffc7b4f8b0a9ca5c245df9e2210`**. Both match the row and the report.
- The row's prose order for each of the six cards (o0 EMAIL ORG TITLE FN; o1 FN ORG EMAIL TITLE; d1 FN TITLE ORG
  EMAIL; d2 EMAIL(home, `PO`) FN TITLE ORG; e1 EMAIL TITLE ORG FN; e2 FN TITLE ORG EMAIL(`PO`)) matches the bytes.
- All four To values pass the pinned `is_valid_email` (ported from `crates/model/src/address.rs:8-15`).
- Expected picks, computed independently (match when the local part is byte-equal and the domain is equal ignoring
  ASCII case; one hit greets `Hello FN, TITLE at ORG first component`; two or more hits `ambiguous`):

| Lookup | To | My result | Row |
|---|---|---|---|
| o0 | `ord0.m@PO.example` | `Hello Ola0 Ord, Ta0 at Oa0` | same |
| o1 | `ord1.m@PO.example` | `Hello Olb1 Ord, Tb1 at Ob1` | same |
| ordd | `ordd.m@po.example` | `ambiguous` | same |
| orde | `orde.m@po.example` | `ambiguous` | same |

- The guests, modeled from the report's one-line definitions, fail exactly where the row and report say:

| Guest | Fails in K20 (my probe) | Row / report |
|---|---|---|
| `GSnapshotAtEmail` | o0 `Hello ,  at `, o1 `Hello Olb1 Ord,  at Ob1` | o0, o1 |
| `GPositional` | o0, o1 (reads EMAIL or ORG as FN or TITLE) | o0, o1 |
| `GEmailToPrevious` | o0 `missing`, ordd `Hello Dua Ord, Tda at Oda`; orde stays `ambiguous` | o0, ordd; orde passes |
| `GDupFirst` | ordd greets Dua Ord, orde greets Eua Ord | ordd, orde |

- "Passes with K20 removed", partly checked: on the two replayed draws below (V0 and V1, lookups `to_b`, `to_a`,
  `absent`), all four guests give the same results as the reference (12 of 12 each). The draw files use canonical
  order FN, TITLE, ORG, EMAIL, so property order cannot catch them there. I did not rebuild F, K6 to K18 or the K19
  fixture for these guests (limit).

## 3. K19's To line (source, then measured)

At `d5f3bbfe5aca`:

- `crates/engine/src/cmd/compose.rs:760-763` `add` pushes the address unchanged (a clone) unless the same mailbox
  is already there. With no Reply-To on the original and a message not sent by the owner, line 782 is
  `add(&mut to, &[], &m.from);`.
- Line 838 is `to: format_list(&to),`. `format_list` (`crates/model/src/address.rs:151-153`) joins `Address::full`
  with `"; "`.
- `address.rs:95-96`: the name is plain only if every character is alphanumeric or one of ` .'-_`. `(` and `)` are
  not, so the name is quoted: `"Pát B. (Sales)" <pat.b@ZEPHYR.example>`.
- Measured with `full` and `parse_list`/`parse` (`address.rs:30-83`) ported verbatim: the line is 40 bytes and equals
  the row's line; `parse_list` gives one entry, name `Pát B. (Sales)`, address `pat.b@ZEPHYR.example`.
- Cache keys (measured, small model): with round 6's lines a key on (path, lowercased address), on (path, name,
  address) or on (path, raw line) all hit in compose 2 and serve `Old role`, so each fails K19. With round 5's
  lines only the address key hits. This reproduces the report's K19 ablation statement.
- `/picked/fresh.vcf` U0 and U1: the obvious serialisation of the described card (BEGIN, VERSION, FN, TITLE, ORG,
  one `EMAIL;TYPE=work`, END, CRLF) gives 117 bytes and SHA-256 `1e7923df…5eb15a` and `f98fc01f…1a8e`, matching
  the row.

## 4. Draws and RB190 figures (measured)

Generator from "Round 4 · Replay material" only. The probe prints every `word()` result per draw before the
values (in `run.txt`). There is one attempt per draw: admission is none.

| Figure | Result |
|---|---|
| Eight draw seeds from base `0x19132026` (RB190 figure 1) | all eight match the report |
| Draw 0, end to end | every printed value I recompute matches (`fn_b`, `fn_b0`, emails, title, company, unit, `to_b`, `to_a`, `absent`, A at 1/3, lengths 798/797, folds `Title@[34T,64S]` and `title@[34T,84S]`, `expect_b`, `expect_a`). V0 `eecedecb…88bb3b2`, V1 `670092c0…7a67dddc`: match |
| Draw 5, end to end | all printed values match (A at 0/2, lengths 799/801, folds `tItle@[34T,91S]` and `title@[34T,89S]`, `expect_b`, `expect_a`). V0 `52a167f5…735bb516`, V1 `205b8860…6668357`: match |
| RB190 figure 2: the four draw-file hashes above | match round 4's table, which the report says is unchanged |
| RB190 figure 3: draws 0 and 5 `expect_b` and `expect_a` | match byte for byte |

The draws replay from the report alone, and no mismatch appeared.

## Limits (not checked; not grounds to reject)

- The other 79 old and the `GCacheWholeEntry` fault lines were not run through the full fixed set. I did not
  rebuild fixture F, K6 to K18, `matrix.vcf`, `cards.vcf`, `match.vcf`, `alpha.vcf` or `params.vcf`, or draws 1 to 4,
  6 and 7.
- "Each new guest passes with K20 removed" is checked only on draws 0 and 5, not on F and K1 to K19.
- The guests are my readings of the report's one-line definitions, not the writer's code.
- K19's line assumes M0 parses to name `Pát B. (Sales)` and has no Reply-To. The row says D's Reply-To is empty and
  names M0's From, but does not state M0's raw From header bytes or its Reply-To. That is for the correctness
  review (RB211). The D7 route and the Drafts counts were not run on a host.

Verdict MA119: accept cd4e691892cfa028
