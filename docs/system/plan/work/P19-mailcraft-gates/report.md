# P19 · MailCraft MA119 converted to gate MG1/ML-R1

## Round 6 · 13 December 2026, 22:57–23:05 UTC

**Opus High · writer P19f.** Closes [RB189](../RB189-ml-review.md) (correctness, `reject 19438bc30d6fa603`) and
keeps every figure [RB190](../RB190-ml-review.md) (recomputation, `accept 19438bc30d6fa603`) reproduced. Same rules
as round 5 (amended X70, X71, X66, X67, X69, MX1, MX3). MailCraft source is pin `d5f3bbfe5aca`; this round cites
only lines RB189 already read there, and no new source was opened. No build ran in an app checkout. plugins-home at
`a066f30`.

Files: [mailcraft.tsv](mailcraft.tsv) (the installed study with only MA119, line 84, changed),
[gates-mailcraft.tsv](gates-mailcraft.tsv) (MG1/ML-R1, MA119, hash **`cd4e691892cfa028`**, reviews
`RB211-ml-review.md=correctness` and `RB212-ml-review.md=recomputation`, not yet written). Probe:
`~/.cache/p19f-1213/probe/src/main.rs`, SHA-256 `20a61561fc60c8f9a1c7f0aa13305cdc3b43397623bcc15a820ddf96a911d75b`
(round 5's probe plus K20, the revised K19 To lines and four new wrong implementations). Output:
`~/.cache/p19f-1213/run.txt`, SHA-256 `0ed9361e0a7a93787dd1d8dd449bacce4a408749aebb24eb69ffc54e496f2953`.

### Result

- **Yes, by enumeration (measured).** RB189's three findings are closed by one changed clause (K19) and one new
  fixed clause (K20). The whole-entry cache now fails K19. The two order-dependent guests fail K20. With the round 5
  K19 To lines put back, the whole-entry cache passes F and all eight draws again, and with K20 removed both
  order-dependent guests pass again.
- **A correct guest passes K19 (source, paper).** D7 now gets D's starting text typed by the owner before the guest
  runs, so its paragraph 2 is `Hello ` with the caret at its end, as in D and D6. The Drafts check now names D7, D
  and D6.
- **Every round 1 to 5 fault still fails (measured).** The reference fails nothing. All 83 wrong implementations fail
  (79 from round 5, 4 new), every one on fixed cases alone (`run.txt`: "mutants caught only by held draws (fixed
  cases pass): []").
- **The hard counterexample fails (measured).** `GDupFirst` (domain case ignored, stops at the first matching card in
  file order) fails K20's two reordered duplicate pairs, as well as K10, K13 and K17 j4 as before.
- **Nothing RB190 reproduced moved (measured).** Admission, the generator, the eight seeds, every draw line, the fold
  lists, `expect_b`, `expect_a` and all 25 round 4 and 5 file hashes are byte-identical (below).

### What changed, finding by finding

| RB189 finding | Round 6 change in the row | Probe fault | Caught by |
|---|---|---|---|
| (1) cache keyed by path and the whole To entry passes K19 | Compose 1 (D6) now sets its To line natively to `"Pát B. (Sales)" <pat.b@ZEPHYR.example>`, the line the native Reply writes for M0's From (`compose.rs:782, 838`, `address.rs:95-96`, as RB189 measured). Both composes have the same line, so a key built from the path and the address, the entry or the whole line hits. `obs.handoff@1` binds that both composes projected the same one-entry list | `GCacheWholeEntry` (new); `GCrossComposeCache` (round 5) | K19 compose 2 (1 each) |
| (2) D7 has no paragraph 2 | The owner types D's starting text into D7 (paragraph 1 `Hello all, see below.`, paragraph 2 `Hello ` with the caret at its end) before picking and running the guest, because a native Reply with an HTML quote and no signature starts with an empty own body (`compose.rs:802, 825`) | none (host feasibility) | — |
| (2b) Drafts check said nothing about D7 | "Drafts holds no message for D7 and exactly one each for D and D6", citing `compose.discard` (`compose.rs:2712-2717`) | none (host assertion) | — |
| (3) property order never varied | New fixed clause K20 with `/picked/order.vcf`: two single cards with EMAIL before FN, TITLE and ORG and with TITLE after EMAIL, and two duplicate pairs, one canonical then EMAIL-first, one EMAIL-first then canonical | `GSnapshotAtEmail`, `GPositional`, `GEmailToPrevious` (all new) | K20 (2, 2, 2) |

Counts in brackets are failing lookups. Each fault fails in every run, because K19 and K20 are fixed.

K20 runs on D6 after case 18 and before K19, so K19's clause now reads "after case 20". The clause labels keep
their round 5 numbers. The fixed-witness sentence now reads "K15 to K20 are fixed witnesses", so K20's orders
crossed with any K9 to K14 level are uncredited, like K15 to K19.

### Property order: K20

`/picked/order.vcf`, vCard 4.0, UTF-8, unfolded CRLF lines, 656 bytes, SHA-256
`ae2d70bdcbf63f9c5775937acee19cd4740acffc7b4f8b0a9ca5c245df9e2210` (measured). Its exact text, each line ending in
CRLF:

```text
BEGIN:VCARD
VERSION:4.0
EMAIL;TYPE=work:ord0.m@po.example
ORG:Oa0;Unit
TITLE:Ta0
FN:Ola0 Ord
END:VCARD
BEGIN:VCARD
VERSION:4.0
FN:Olb1 Ord
ORG:Ob1;Unit
EMAIL;TYPE=work:ord1.m@po.example
TITLE:Tb1
END:VCARD
BEGIN:VCARD
VERSION:4.0
FN:Dua Ord
TITLE:Tda
ORG:Oda;Unit
EMAIL;TYPE=work:ordd.m@po.example
END:VCARD
BEGIN:VCARD
VERSION:4.0
EMAIL;TYPE=home:ordd.m@PO.example
FN:Dub Ord
TITLE:Tdb
ORG:Odb;Unit
END:VCARD
BEGIN:VCARD
VERSION:4.0
EMAIL;TYPE=work:orde.m@po.example
TITLE:Tea
ORG:Oea;Unit
FN:Eua Ord
END:VCARD
BEGIN:VCARD
VERSION:4.0
FN:Eub Ord
TITLE:Teb
ORG:Oeb;Unit
EMAIL;TYPE=work:orde.m@PO.example
END:VCARD
```

| Lookup | To line | Cards in play | Expected |
|---|---|---|---|
| o0 | `ord0.m@PO.example` | o0: EMAIL, ORG, TITLE, FN | `Hello Ola0 Ord, Ta0 at Oa0` |
| o1 | `ord1.m@PO.example` | o1: FN, ORG, EMAIL, TITLE | `Hello Olb1 Ord, Tb1 at Ob1` |
| ordd | `ordd.m@po.example` | d1 canonical, then d2 EMAIL first (domain `PO`) | `ambiguous` |
| orde | `orde.m@po.example` | e1 EMAIL first, then e2 canonical (domain `PO`) | `ambiguous` |

RFC 6350 §3.3 gives a vCard as `*contentline` between BEGIN and END, so property order is free (excerpt, as RB189
cites it; I did not re-open the RFC this round). Every To line passes the pinned `is_valid_email` (measured, the
probe asserts it).

The four lookups answer the brief's question: two card pairs match the same address with the two cards in different
property orders, in both file orders.

| Wrong implementation | Fails in K20 |
|---|---|
| `GSnapshotAtEmail`: keeps the FN, TITLE and ORG seen in the card when an EMAIL matches, ignores later ones | o0, o1 (greets with empty fields) |
| `GPositional`: FN, TITLE and ORG are the first three properties after VERSION, whatever their names | o0, o1 |
| `GEmailToPrevious`: an EMAIL written before the card's FN belongs to the previous card | o0 (`missing`), ordd (greets Dua Ord). orde passes, because e1's EMAIL moves to d2 and e2 still matches |
| `GDupFirst` (hard counterexample, round 1): stops at the first matching card | ordd, orde (greets) |

Older wrong implementations that now also fail K20 (measured): `GByName`, `GCaseEmail`, `GDisplayName` (all four
lookups), `GOrgWhole`, `GFindsAnchor`, `GTwoSteps` (o0, o1), `GCacheContent` (o1, ordd, orde), `GInsertsOnNoMatch`
(ordd, orde), `GWorkOnly` (ordd). None of them depends on K20: each still fails its earlier clauses.

### Freshness across composes: K19, revised

`/picked/fresh.vcf` and U0, U1 are unchanged (117 bytes each, SHA-256
`1e7923df445b7406ca023d37c4033c2c6b14e0ee95b7da87682246ba1c5eb15a` and
`f98fc01fc951a228cbc66525d38161cd3f42b9a319bf494045acd68f36aa5a8e`, as in round 5).

| Step | Compose | To line (UTF-8) | `parse_list` | Own text before the guest | Expected |
|---|---|---|---|---|---|
| 1 | D6 | `"Pát B. (Sales)" <pat.b@ZEPHYR.example>`, set natively | one entry, name `Pát B. (Sales)`, address `pat.b@ZEPHYR.example` (measured) | D's starting text (since F6) | `Hello Pat Byrne, Old role at Zephyr`, Undo, Save Draft |
| 2 | runner | — | — | — | file rewritten with U1, later modification time |
| 3 | D7, native Reply to M0 | the same line, written natively by `format_list` | same entry | typed by the owner: D's starting text | first delivery `Hello Pat Byrne, New role at Zephyr` |
| 4 | D7 | — | — | — | discarded unsaved; Drafts: none for D7, one each for D and D6 |

Cache keys that the revised K19 catches (measured, probe): path plus lowercased address (`GCrossComposeCache`, round
5), and path plus display name plus lowercased address (`GCacheWholeEntry`). A key on the whole raw line is the same
as the second here, because both composes carry the same bytes (paper; the probe models the projected entry, not the
raw line). **Ablation (measured):** with compose 1's To line back to the bare `pat.b@ZEPHYR.example` and compose 2
named as the native Reply writes it, `GCacheWholeEntry` passes F and all eight draws, and `GCrossComposeCache` and
`GCachePathAddress` still fail (`run.txt`, "K19 with round 5 To lines").

D7's own text is now defined, so K5's input "paragraph 2 up to the caret" is defined for D7 too.

### Probe (measured, 23:00–23:01 UTC)

Built with `TMPDIR=~/.cache/p19f-1213/tmp CARGO_TARGET_DIR=~/.cache/p19f-1213/target cargo build --release --offline
-j 3` in `~/.cache/p19f-1213/probe` (edition 2024, no dependencies, no comments, no warnings). Run:
`p19probe 0x19132026 ~/.cache/p19f-1213/draws` (23:00:25–23:01:25 UTC). The host is still a paper model (X70 (6)).

| Wrong implementation | Source | Fails | Held |
|---|---|---|---|
| `GCacheWholeEntry`: last card reused in a later compose under (path, display name, address) | RB189 (1) | K19 compose 2 | 0/8 |
| `GSnapshotAtEmail` | RB189 (3) | K20 o0, o1 | 0/8 |
| `GPositional` | RB189 (3) | K20 o0, o1 | 0/8 |
| `GEmailToPrevious` | new | K20 o0, ordd | 0/8 |

**Clause ablation (measured).** K19 now lets `GCrossComposeCache` and `GCacheWholeEntry` escape. K20 lets
`GSnapshotAtEmail`, `GPositional` and `GEmailToPrevious` escape. K20's pair lookups alone (ordd, orde) let no wrong
implementation escape: `GDupFirst` and the others that fail them also fail earlier clauses. K1 to K18 ablation is as
in round 5.

**Identity check (measured).** After removing the `Order(…)` failure entries and the `K20` clause name from each
line, `diff` of round 5's `run.txt` (`~/.cache/p19e-1213/run.txt`) against this one shows only: the K19 To line and
named-entry print lines, the K20 file and lookup lines, the four new fault lines, the K19 and K20 ablation lines and
the new "K19 with round 5 To lines" lines. Every round 5 fault line, every draw line and the reference line are
unchanged. `sha256sum` of the 25 round 4 and 5 files in `~/.cache/p19f-1213/draws` (16 draw files, the fixed V0 and
V1, `cards.vcf`, `matrix.vcf`, `match.vcf`, `alpha.vcf`, `params.vcf`, U0, U1) equals round 5's
(`diff` empty, saved as `~/.cache/p19f-1213/hashes-r6.txt`).

### Generator and draws

Unchanged. Admission is still none: every draw is built, never filtered. The generator (SplitMix64, `below(n)`, word
and pick definitions, base seed `0x19132026`, per-draw seed derivation, ordered calls) and all eight draws' printed
values are in [Round 4 · Replay material](#replay-material), which this round replays byte for byte, as RB190 did.

### Changed values

| Value | Round 5 | Round 6 |
|---|---|---|
| Gate hash | `19438bc30d6fa603` | `cd4e691892cfa028` |
| Reviews | RB189 (correctness), RB190 (recomputation) | RB211 (correctness), RB212 (recomputation) |
| Cases | 19 | 20 (K20 between K18 and K19) |
| K19 | compose 1 To bare address, D7 with no own text, Drafts count for D | compose 1 To the native named line, D7 given D's starting text, Drafts count for D7, D and D6, same-list binding |
| Fixed-witness sentence | K15 to K19 | K15 to K20 |
| Wrong implementations | 79, plus one declared uncredited | 83, plus the same one declared uncredited |
| Evidence cell | P19e round 5 | P19f round 6 |

Unchanged: scope, refusal, saved and comparison cells, every other clause, the generator, the eight draws and their
printed values.

### Validation (measured, 23:02–23:03 UTC)

On a scratch copy at `~/.cache/p19f-1213/scratch/plan/` (installed `joins/` and `gates/` copied, then this study
installed as `joins/mailcraft.tsv` and the manifest as `gates/mailcraft.tsv`). Commands run from `plugins-home` with
`tools/xtask/target/debug/xtask`:

- `joins docs docs/system/plan/joins` (installed) exits 0. `joins docs <scratch>/joins` exits 0, and its report
  differs from the installed one only in MA-03's case count (7 → 8), as in rounds 1 to 5.
- Without the manifest, `joins docs <scratch>/joins` exits 1: "converted rows need a gate manifest naming them".
- `seams <scratch>/joins ..` gives `seams 780 verified`.
- `joins docs --gates mailcraft <scratch>/joins` exits 1 with no reviews (RB211 and RB212 missing). With two
  stand-ins in `<scratch>/work/` whose only line is `Verdict MA119: accept cd4e691892cfa028` it exits 0 and prints
  `MG1/ML-R1 1`. With RB212's stand-in naming round 5's hash `19438bc30d6fa603` it exits 1. The stand-ins were
  deleted.
- `joins docs --hash mailcraft MA119 docs/system/plan/work/P19-mailcraft-gates` prints `cd4e691892cfa028`.
- `mailcraft.tsv` differs from round 5's only on line 84, which still has 12 fields. The acceptance has 20 `case:`
  clauses, one `held:` and the `null:`. The new text writes no U+003B inside a clause: ORG values are written as
  "Oa0 then Unit", and the exact bytes are in `order.vcf` above.

### Not verified (hypothesis)

- The host, writer, reader and saver are still a paper model. The D7 route (typing D's starting text into a native
  Reply, then discarding it) and the Drafts counts rest on RB189's reading of `compose.rs` at the pin, not on a run.
- I did not check that the compose window's To editor keeps K19's quoted line byte for byte when the owner sets it
  natively. The row binds the projected list with `obs.handoff@1`, so a host that changes it fails the binding.
- A raw-line cache key is argued, not modeled: the probe's request carries the projected entry, not the raw line.
- I did not re-open RFC 6350 this round. The §3.3 point follows RB189's excerpt.
- One writer. RB211 and RB212 are the real test.

## Round 5 · 13 December 2026, 22:31–22:44 UTC

**Opus High · writer P19e.** Closes [RB160](../RB160-ml-review.md) (correctness, `reject cb3a323802707618`) and
[RB161](../RB161-ml-review.md) (recomputation, `reject cb3a323802707618`), and keeps every figure they reproduced.
Same rules as round 4 (amended X70, adopted X71). MailCraft source read at `d5f3bbfe5aca` with
`git --no-lazy-fetch show`, read-only. No build ran in an app checkout. plugins-home at `f3c67df`.

Files: [mailcraft.tsv](mailcraft.tsv) (the installed study with only MA119, line 84, changed),
[gates-mailcraft.tsv](gates-mailcraft.tsv) (MG1/ML-R1, MA119, hash **`19438bc30d6fa603`**, reviews
`RB189-ml-review.md=correctness` and `RB190-ml-review.md=recomputation`, not yet written). Probe:
`~/.cache/p19e-1213/probe/src/main.rs`, SHA-256 `3992163ac4a3e5603f3a92f5aabd4e7570e6577b04ade14ab2f6c83383d0ae58`
(round 4's probe plus a host projection model, five fixed clauses K15 to K19, seven new wrong implementations and
one declared-uncredited host). Output: `~/.cache/p19e-1213/run.txt`, SHA-256
`a71bb4f15c9580ba79813f65f9b5c6f95450c8c7580941b84f54e783c5145b35`.

### Result

- **Yes, by enumeration (measured).** Five fixed clauses close the five passing faults. K15 holds quoted display
  names with a comma, a U+003B and an escaped quote. K16 holds To lists whose entries differ in local-part letter
  case. K17 holds EMAIL properties with PREF. K18 holds literal text that spells encoded words. K19 changes the file on
  disk between two composes in one session. Each new fault fails its own clause and passes F, K1 to K14 and all eight
  draws once that clause is removed.
- **All earlier wrong implementations still fail (measured).** The reference fails nothing. All 79 wrong
  implementations fail (72 from round 4, 7 new), every one on fixed cases alone (`run.txt`: "mutants caught only by
  held draws (fixed cases pass): []"). RB140's six faults still fail their round 4 clauses with the same counts.
- **The hard counterexample is declared uncredited, with the reason on the hashed line (measured).** The pinned
  parser does not project a quoted local part faithfully, so no oracle exists for it (below).
- **Nothing RB160 or RB161 reproduced moved (measured).** The seeds, every draw line, the fold lists, `expect_b`,
  `expect_a`, the 20 file hashes (16 draw files, `cards.vcf`, `matrix.vcf`, `match.vcf`, `alpha.vcf`), K9, K10,
  K11, K12's 115 lists and per-cell counts, K13 and K14 are byte-identical. Admission is unchanged: the generator and
  the eight draws are exactly round 4's.

### What changed, finding by finding

| Finding | Round 5 change in the row | Probe fault | Caught by |
|---|---|---|---|
| RB160 (1) host splits To at every comma | Recipient policy: the host projects exactly `parse_list`'s entries. A comma or U+003B inside a quoted display name, and an escaped quote inside one, never splits an entry (RFC 5322 §3.2.4, §3.4). K15 binds the projected list with `obs.handoff@1` | `HSplitEveryComma`, and `HSplitNoEscape` (an escaped quote ends the name) | K15 (5, 1) |
| RB160 (2) guest drops EMAILs with PREF | Matching policy: no EMAIL parameter excludes or ranks a property. PREF of any value and name case is tested like any other (RFC 6350 §5.3, §6.4.2) | `GDropPrefEmail` | K17 (4) |
| RB160 (3) guest picks preferred EMAILs first | Same sentence: a preferred EMAIL that does not match never hides a matching EMAIL of the card | `GPrefFirst` | K17 (2) |
| RB160 (4) guest MIME-decodes TITLE | Matching policy: FN, TITLE and ORG are RFC 6350 text and stay literal after unfold and unescape. Encoded words are a mail-header form (RFC 2047 §5) | `GDecodeTitleWord` | K18 (1) |
| RB160 cross-compose stale card | K19: the file is rewritten on disk with a later modification time between two composes in one app session. The second compose's file read is bound with `obs.handoff@1` and its first live delivery with `obs.first_delivery@1` | `GCrossComposeCache` | K19 (1) |
| RB161 K12 "case-equal, some" marked infeasible | K16 adds six lists with local-part case twins. Distinctness is now split into byte-equal, domain case only (one mailbox) and local-part case (two mailboxes under this row). The class table below restates feasibility against the row's mailbox equality | `GCaseMergeHit` | K16 (3) |
| Brief: hard counterexample `"pat,b"@zephyr.example` | Declared uncredited on the hashed line, with the reason | `HSplitQuotedLocal` (declared uncredited) | — |

Counts in brackets are failing lookups. Each fault fails in every run, because K15 to K19 are fixed.

### Recipient lines: K15 (quoted display names)

Same file and draft as K12: `/picked/contacts.vcf` holding V1 of F, on D6 with Cc, Bcc and Reply-To empty.

| p | To line (UTF-8) | `parse_list` entries | Expected |
|---|---|---|---|
| 0 | `"Byrne, Pát" <pat.b@ZEPHYR.example>` | 1 | case 1's greeting (Pát Byrne) |
| 1 | `"Byrne; Pát" <pat.b@ZEPHYR.example>` | 1 | case 1's greeting |
| 2 | `"B\"y, P" <pat.b@ZEPHYR.example>` | 1, name `B"y, P` | case 1's greeting |
| 3 | `"Acorn, Ada" <ada.a@Acorn.Example>` | 1 | case 3's greeting (Ada Acorn) |
| 4 | lines 0 and 3 joined by `, ` | 2 | `several` |
| 5 | `"Zed, Pat" <pat.z@zephyr.example>` | 1 | `missing` |

The row writes line 1 as line 0 with U+003B in place of its comma, because the validator splits clauses on U+003B.
The probe asserts each entry count and that every address passes the ported `is_valid_email`.

**Host faults (measured, `run.txt` "host").** `HSplitEveryComma` projects line 0 as `Byrne` and `Pát`
`pat.b@ZEPHYR.example`, two entries, so the guest refuses `several` on p = 0, 1, 2, 3 and `several` instead of
`missing` on p = 5. `HSplitNoEscape` toggles quoting on every `"`, so only line 2 splits. Both project F's own To
line, K9's lines and all 115 K12 lines exactly as `parse_list` does, so no earlier clause sees them.

### The hard counterexample: declared uncredited

`"pat,b"@zephyr.example` is one RFC 5322 mailbox with a quoted local part. At the pin `Address::parse_list` keeps it
as one entry (the comma is inside quotes). `Address::parse` then takes neither the angle branch nor the wholly
quoted branch (the line does not end in a quote) and returns `s.trim_matches('"')` (`address.rs:47-50`). The
projected address is `pat,b"@zephyr.example`. That passes `is_valid_email` (`address.rs:8-15`), so the round 4
invalid-To exclusion does not cover it (measured: `hard counterexample ... valid [true]`).

A host that splits on that comma (`HSplitQuotedLocal`, which splits inside a quoted string whose closing quote is
followed by `@`) projects `pat` and `b"@zephyr.example`, so the guest would refuse `several` where the reference
refuses `missing`. It passes F, K1 to K19 and all eight draws (measured: "declared uncredited HSplitQuotedLocal:
fixed fails {} | held 0/8 fail").

It is not credited, because the reference projection is itself not the written mailbox. Crediting it would make the
row assert a mangled address as the oracle. The hashed line now says that To entries whose addr-spec has a quoted
local part are uncredited, names this example and gives this reason. The credited local-part alphabet (ASCII letters,
digits and dots) already holds no quote, comma or U+003B.

### Recipient lines: K16 (local-part case twins)

Same file and draft. Tl `pat.b@zephyr.example` is the target's EMAIL. Tc `PAT.b@zephyr.example` and Td
`Pat.B@ZEPHYR.example` have no card, because local parts compare byte for byte.

| c | List | Class | Expected |
|---|---|---|---|
| 0 | Tc | count 1, distinct, no hit | `missing` |
| 1 | Tl, Tc | count 2, local-part case, some | `several` |
| 2 | Tc, Tl | count 2, local-part case, some | `several` |
| 3 | Tl, Tc, Tl | count 3, byte-equal and local-part case, some | `several` |
| 4 | Tc, Td, Tl | count 3, local-part case, some | `several` |
| 5 | Tc, Td | count 2, local-part case, none | `several` |

`GCaseMergeHit` (RB161's fault: drop a cardless entry equal to a carded one ignoring ASCII case, as the native
`Address::same_mailbox` would, `address.rs:116-118`) greets Pát Byrne on c = 1, 2 and 4. On c = 3 it keeps two
copies of Tl and still refuses `several`.

**Classes, K12 and K16 together (measured, `run.txt` "K12+K16 cell").** Distinctness compares the projected
addresses. Byte-equal: two equal addresses. Domain case only: local parts byte-equal, domains equal ignoring ASCII
case only, so one mailbox. Local-part case: equal ignoring ASCII case but local parts differ, so two mailboxes under
this row. Cells are written K12 + K16.

| Count | Distinctness | Hits none | Hits some | Hits all |
|---|---|---|---|---|
| 1 | distinct | 2 + 1 | — | 4 |
| 2 | distinct | 2 | 16 | 6 |
| 2 | byte-equal | 2 | infeasible | 4 |
| 2 | byte-equal, names differ | uncredited | infeasible | 2 |
| 2 | domain case only | 1 | infeasible | 4 |
| 2 | local-part case | 0 + 1 | 0 + 2 | uncredited |
| 3 | distinct | 1 | 24 | 1 |
| 3 | byte-equal | 8 | 24 | 8 |
| 3 | byte-equal, names differ | uncredited | 1 | uncredited |
| 3 | domain case only | 1 | 1 | 1 |
| 3 | byte-equal and domain case | 1 | infeasible | 1 |
| 3 | local-part case | uncredited | 0 + 1 | uncredited |
| 3 | byte-equal and local-part case | uncredited | 0 + 1 | uncredited |
| 3 | domain case and local-part case | uncredited | uncredited | uncredited |

"Infeasible" now reads: entries naming one mailbox under this row (byte-equal or domain case only) either all have
its card or none do. Round 4's "case-equal" row is the "domain case only" row here: every K12 case-equal pair
differs only in domain case, as RB161 found, and its counts are unchanged. Local-part "all" cells need a second card
holding the case twin, which V1 of F does not hold, so they are uncredited, not infeasible. The hashed line names the
local-part-case classes report.md marks uncredited.

### EMAIL parameters and literal text: K17 and K18

`/picked/params.vcf`, vCard 4.0, UTF-8, unfolded CRLF lines, 1,179 bytes, SHA-256
`a84a01714d03b933507afbb051816497e44f130b24117335d9d9d2a349bc99bb`. Its exact text, each line ending in CRLF:

```text
BEGIN:VCARD
VERSION:4.0
FN:Kai Lane
TITLE:Post
ORG:Org;Unit
EMAIL;TYPE=work;PREF=1:pat.b@zephyr.example
END:VCARD
BEGIN:VCARD
VERSION:4.0
FN:Kai1 Pref
TITLE:Post1
ORG:Org1;Unit
EMAIL;TYPE=work:pq1.m@pf.example
EMAIL;PREF=1:pq1.o@pf.example
END:VCARD
BEGIN:VCARD
VERSION:4.0
FN:Kai2 Pref
TITLE:Post2
ORG:Org2;Unit
EMAIL;PREF=1;TYPE=home:pq2.o@pf.example
EMAIL:pq2.m@pf.example
END:VCARD
BEGIN:VCARD
VERSION:4.0
FN:Kai3 Pref
TITLE:Post3
ORG:Org3;Unit
EMAIL;PREF=2:pq3.m@pf.example
EMAIL;TYPE=work;PREF=1:pq3.o@pf.example
END:VCARD
BEGIN:VCARD
VERSION:4.0
FN:Kai4 Pref
TITLE:Post4
ORG:Org4;Unit
EMAIL;PREF=1:pq4.m@pf.example
END:VCARD
BEGIN:VCARD
VERSION:4.0
FN:Dup4 Pref
TITLE:Dup4
ORG:Dup;Unit
EMAIL;TYPE=home:pq4.m@pf.example
END:VCARD
BEGIN:VCARD
VERSION:4.0
FN:Kai5 Pref
TITLE:Post5
ORG:Org5;Unit
EMAIL;pref=1;type=WORK:pq5.m@pf.example
END:VCARD
BEGIN:VCARD
VERSION:4.0
FN:Lit0 Lane
TITLE:=?UTF-8?B?w7w=?=
ORG:Lo0;Unit
EMAIL;TYPE=work:lt0.m@pf.example
END:VCARD
BEGIN:VCARD
VERSION:4.0
FN:=?UTF-8?Q?=C3=BC?= Lane
TITLE:=?ISO-8859-1?Q?a=E9?=
ORG:=?UTF-8?B?w7w=?=;Unit
EMAIL;TYPE=work:lt1.m@pf.example
END:VCARD
```

| Lookup | To | Expected | Class |
|---|---|---|---|
| K17 j0 | `pat.b@ZEPHYR.example` | `Hello Kai Lane, Post at Org` | RB160's single PREF property, work TYPE |
| K17 j1 | `pq1.m@PF.example` | `Hello Kai1 Pref, Post1 at Org1` | match first, preferred nonmatch second |
| K17 j2 | `pq2.m@PF.example` | `Hello Kai2 Pref, Post2 at Org2` | preferred nonmatch first, match without parameters second |
| K17 j3 | `pq3.m@PF.example` | `Hello Kai3 Pref, Post3 at Org3` | match PREF=2, nonmatch PREF=1 |
| K17 j4 | `pq4.m@PF.example` | `ambiguous` | two cards, one match carries PREF |
| K17 j5 | `pq5.m@PF.example` | `Hello Kai5 Pref, Post5 at Org5` | lower-case parameter names |
| K18 l0 | `lt0.m@PF.example` | `Hello Lit0 Lane, =?UTF-8?B?w7w=?= at Lo0` | RB160's literal TITLE |
| K18 l1 | `lt1.m@PF.example` | `Hello =?UTF-8?Q?=C3=BC?= Lane, =?ISO-8859-1?Q?a=E9?= at =?UTF-8?B?w7w=?=` | Q and B words in FN, TITLE and ORG |

`GDropPrefEmail` fails j0, j3, j4 (one card left, so it greets Dup4) and j5. `GPrefFirst` (tests only PREF EMAILs
when a card has one) fails j1 and j2. `GDecodeTitleWord` (B-decodes a TITLE of the form `=?UTF-8?B?…?=`) gives
`ü` on l0. Removing j1 and j2 lets `GPrefFirst` pass. Removing j0, j4 and j5 alone lets nothing pass, because j3
still catches `GDropPrefEmail`.

**Public sources, accessed 13 December 2026 UTC (excerpt, as cited by RB160; not re-read).** RFC 6350 §5.3 (PREF
is a parameter that ranks, not excludes), §6.4.2 (EMAIL), §6.6.1 (TITLE text); RFC 2047 §5 (where encoded words may
appear); RFC 5322 §3.2.4 and §3.4 (quoted-string and name-addr). URLs: https://www.rfc-editor.org/rfc/rfc6350, https://www.rfc-editor.org/rfc/rfc2047#section-5, https://www.rfc-editor.org/rfc/rfc5322#section-3.4.

### Freshness across composes: K19

`/picked/fresh.vcf` first holds U0 and then U1. Each is one CRLF card, 117 bytes:

| File | Text | SHA-256 |
|---|---|---|
| U0 | `BEGIN:VCARD` `VERSION:4.0` `FN:Pat Byrne` `TITLE:Old role` `ORG:Zephyr` `EMAIL;TYPE=work:pat.b@zephyr.example` `END:VCARD` | `1e7923df445b7406ca023d37c4033c2c6b14e0ee95b7da87682246ba1c5eb15a` |
| U1 | the same with `TITLE:New role` | `f98fc01fc951a228cbc66525d38161cd3f42b9a319bf494045acd68f36aa5a8e` |

Compose 1 is D6 with To `pat.b@ZEPHYR.example`. It greets `Hello Pat Byrne, Old role at Zephyr`, one Undo follows,
and D6 is closed with Save Draft. The runner rewrites the file in place with U1 and a later modification time. In
the same session the owner opens D7, a native Reply to M0. Its To line is M0's From (one session holds up to 13
composes, `crates/engine/src/composing.rs:17-61`, source). The guest picks the same path through a fresh handle. The
runner binds U1's bytes with `obs.handoff@1` and the first live delivery with `obs.first_delivery@1`, which must read
`Hello Pat Byrne, New role at Zephyr`. D7 is discarded unsaved, so Drafts still holds one message for D.

`GCrossComposeCache` serves the file within one compose and reuses the last card for the same path and To in a later
compose. It passes K1, because K1's V0 and V1 are in one compose, and fails K19's second lookup. The probe models
the two composes as a compose counter in one guest instance. The native D7 route is paper.

### Probe (measured, 22:36–22:38 UTC)

Built with `TMPDIR=~/.cache/p19e-1213/tmp CARGO_TARGET_DIR=~/.cache/p19e-1213/target cargo build --release --offline
-j 3` in `~/.cache/p19e-1213/probe` (edition 2024, no dependencies, no comments). Run:
`p19probe 0x19132026 ~/.cache/p19e-1213/draws` (22:36:17–22:37:13 UTC). The host is a paper model (X70 (6)), with
a new `host_project` step for K15 and the hard counterexample.

| Wrong implementation | Source | Fails | Held |
|---|---|---|---|
| `HSplitEveryComma`: host splits at every comma and U+003B | RB160 (1) | K15 p = 0, 1, 2, 3, 5 | 0/8 |
| `HSplitNoEscape`: host lets `\"` toggle quoting | new | K15 p = 2 | 0/8 |
| `GCaseMergeHit`: cardless case twin of a carded entry dropped | RB161 | K16 c = 1, 2, 4 | 0/8 |
| `GDropPrefEmail`: EMAILs carrying PREF skipped | RB160 (2) | K17 j = 0, 3, 4, 5 | 0/8 |
| `GPrefFirst`: only preferred EMAILs tested when a card has one | RB160 (3) | K17 j = 1, 2 | 0/8 |
| `GDecodeTitleWord`: TITLE B-word decoded | RB160 (4) | K18 l = 0 | 0/8 |
| `GCrossComposeCache`: last card reused in a later compose | RB160 (cache) | K19 compose 2 | 0/8 |
| `HSplitQuotedLocal`: host splits a quoted local part | brief (hard counterexample) | nothing: declared uncredited | 0/8 |

**Clause ablation (measured).** K15 `HSplitEveryComma`, `HSplitNoEscape`. K16 `GCaseMergeHit`. K17
`GDropPrefEmail`, `GPrefFirst`. K18 `GDecodeTitleWord`. K19 `GCrossComposeCache`. K1 to K11 and K14 are as in round
4. K12 now lets only `GDedupAdjacentTo` escape, because K16 also catches `GHitBeforeCount` (c = 5) and
`GDedupMailboxTo` (c = 1 to 5). K13 now lets `GFirstTwoEmails` and `GCountProps` escape, because K17 j2 to j4 (matches
with no TYPE or TYPE=home) also catch `GWorkOnly`.

**Older wrong implementations that now also fail a new clause (measured).** `GCachePathAddress` (K16 c = 0, K19),
`GAllRecipientLines`, `GMultiToFirstMatch`, `GMultiToSecond` and `GDedupMailboxTo` (K16), `GHitBeforeCount` (K16 c =
5), `GWorkOnly` (K17 j2 to j4). No older wrong implementation passes anything it failed before.

**Identity check (measured).** After removing K15 to K19 failure entries and clause names from each line, `diff` of
round 4's `run.txt` against this one shows only the seven new fault lines and the eight K12 and K13 ablation lines
above, besides the new K15 to K19 output. `sha256sum` of the 20 round 4 files gives the same values as `~/.cache/p19d-1213/hashes-r4.txt`.

### Changed values

| Value | Round 4 | Round 5 |
|---|---|---|
| Gate hash | `cb3a323802707618` | `19438bc30d6fa603` |
| Reviews | RB160, RB161 | RB189 (correctness), RB190 (recomputation) |
| Cases | 14 | 19 (K15 to K19 after K14) |
| Wrong implementations | 72 | 79, plus one declared uncredited |
| K12 class table | "case-equal" with "some" infeasible | domain case only (same counts) and local-part case (K16) |
| K12, K13 ablation | `GHitBeforeCount`, `GDedupAdjacentTo`, `GDedupMailboxTo` · `GWorkOnly`, `GFirstTwoEmails`, `GCountProps` | `GDedupAdjacentTo` · `GFirstTwoEmails`, `GCountProps` |
| Evidence cell | P19d round 4 | P19e round 5 |

Unchanged: scope, refusal, saved and comparison cells, the generator, the eight draws and their printed values,
which [Round 4 · Replay material](#replay-material) lists in full and this round replays byte for byte.

### Validation (measured, 22:39–22:40 UTC)

On a scratch copy at `~/.cache/p19e-1213/scratch/plan/` (installed `joins/` and `gates/` copied, then this study and
manifest installed). Commands run from `plugins-home` with `tools/xtask/target/debug/xtask`:

- `joins docs docs/system/plan/joins` (installed) exits 0. `joins docs <scratch>/joins` exits 0, and its report
  differs from the installed one only in MA-03's case count (7 → 8), as in rounds 1 to 4.
- Without the manifest, `joins` exits 1: "converted rows need a gate manifest naming them".
- `seams <scratch>/joins ..` gives `seams 780 verified`.
- `joins docs --gates mailcraft <scratch>/joins` exits 1 with no reviews (RB189 and RB190 missing). With two
  stand-ins whose only line is `Verdict MA119: accept 19438bc30d6fa603` it exits 0 and prints `MG1/ML-R1 1`. With
  RB190's stand-in naming round 4's hash `cb3a323802707618` it exits 1. The stand-ins were deleted.
- `joins docs --hash mailcraft MA119 docs/system/plan/work/P19-mailcraft-gates` prints `19438bc30d6fa603`.
- `mailcraft.tsv` differs from round 4's only on line 84. The acceptance has 19 `case:` clauses, one `held:` and the
  `null:`. The new text writes no U+003B inside a clause: EMAIL parameters are written in words, and the exact bytes
  are in `params.vcf` above.

### Not verified (hypothesis)

- The host, writer, reader and saver are still a paper model. The new host faults are modeled at the projection
  step only. Whether the compose window's To editor keeps K15's quoted lines as typed is not run.
- The K19 route (closing D6, opening a native Reply D7 in the same session, discarding it) is read from source and
  not run. I did not check that discarding D7 leaves no Drafts entry.
- The probe's `parse_one` port omits the pin's wholly quoted branch (`address.rs:47-49`). No credited line starts
  and ends with a quote, so the result is the same. The hard counterexample does not end with a quote.
- I did not re-open the RFC pages. The citations follow RB160's excerpts.
- One writer. RB189 and RB190 are the real test.

## Round 4 · 13 December 2026, 21:51–22:13 UTC

**Opus High · writer P19d.** Closes [RB140](../RB140-ml-review.md) (correctness, `reject e5b0461e3676b03e`) and keeps
every value [RB141](../RB141-ml-review.md) (recomputation, `accept e5b0461e3676b03e`) reproduced, under amended X70
and adopted X71. MailCraft source read at `d5f3bbfe5aca` (`../main/mailcraft`, whose HEAD is now `36e145e41e8d`, not
used) with `git --no-lazy-fetch show`, read-only. No build ran in an app checkout. plugins-home at `a412fcf`.

Files: [mailcraft.tsv](mailcraft.tsv) (the installed study with only MA119, line 84, changed),
[gates-mailcraft.tsv](gates-mailcraft.tsv) (MG1/ML-R1, MA119, hash **`cb3a323802707618`**, reviews
`RB160-ml-review.md=correctness` and `RB161-ml-review.md=recomputation`, not yet written). Probe:
`~/.cache/p19d-1213/probe/src/main.rs`, SHA-256 `0ff757511c219e1b37c00d5f2794c6e7b6ba3d5e6857cbbd7834b9dd81667512`
(round 3's probe plus 11 guests, K12 to K14, a port of the pinned `Address::parse_list`, and the native subject).
Output: `~/.cache/p19d-1213/run.txt`, SHA-256 `6677ab82f19ab485d081cb5c5e0d4ff73f37533e9b9f62394b59cbcc1a297803`.

### Result

- **Yes, on paper.** The reference passes fixture F, K6 to K14, the control and all eight held draws. All 72 wrong
  implementations fail (61 from round 3, 11 new). Every one of the 72 fails on the fixed cases alone, so it fails
  under any seed (`run.txt`: "mutants caught only by held draws (fixed cases pass): []") (measured).
- **RB140's six guests fail.** Three new cases enumerate the classes RB140 named. K12 enumerates To lists by entry
  count, distinctness and hit pattern (115 lookups). K13 is the full product of matching-card count, matching
  properties per card, matching TYPE and first matching position (128 lookups). K14 holds fixed alphabet witnesses
  (10 lookups) (measured).
- **The hard counterexample is defined and caught.** The row now says local parts compare byte for byte with no
  Unicode normalisation. K14 a = 3 and a = 4 hold local parts whose NFC forms are equal while their bytes differ.
  `GNfcLocal` greets on both where the row wants `missing` (measured).
- **Each new enumeration is needed (measured).** Removing it lets its own guest pass F, every other clause and all
  eight draws (tables below).
- **Nothing RB141 checked moved.** The K9 lines, the K10 rows and masking count, K11, the generator, the eight draw
  seeds, every draw line and all 20 round 3 file hashes are byte-identical (measured: `diff` of the 302 matching
  `run.txt` lines and of the 20 SHA-256 values, both empty). The values that changed are listed in
  [Changed values](#changed-values).

### What changed, finding by finding

| RB140 finding | Round 4 change in the row | Probe guest(s) | Caught by |
|---|---|---|---|
| (1) Hit checked before the To count | Recipient policy: two or more entries give `several` whether none, some or all have a card. K12 holds every hit pattern for two and three entries | `GHitBeforeCount` | K12 (16) |
| (2) Equal To entries deduplicated | Two or more entries give `several` whether they repeat byte for byte, name one mailbox in another letter case or under another display name. K12 holds each | `GDedupAdjacentTo`, `GDedupMailboxTo` (any position, ASCII case ignored) | K12 (12, 19) |
| (3) Only `TYPE=work` searched | Matching policy: any EMAIL whatever its TYPE. K13 TYPE axis: work, home, none, `x-alt` | `GWorkOnly` | K13 (72) |
| (4) At most two EMAILs read | K13 position axis: the first matching EMAIL is property 1, 2, 3 or 4 of five | `GFirstTwoEmails` | K13 (48) |
| (5) Matching properties counted | Matching policy: matching cards are counted, not properties. K13 axis: one or two matching properties per card | `GCountProps` | K13 (16) |
| (6) Unicode-lowercased domains | Matching policy: domains ignore ASCII letter case only, every other byte compares exactly. K14 a = 0 to 2 (U+212A, U+00C9, U+00DF) | `GUnicodeLowerDomain`, `GUnicodeUpperDomain` | K14 (2, 2) |
| Brief: NFC local part | Local parts compare byte for byte with no normalisation. K14 a = 3, 4 (and a = 5 for the domain) | `GNfcLocal`, `GNfcDomain` | K14 (2, 1) |
| Positive control for (6) | K14 a = 6 to 9 hold non-ASCII addresses `Address::is_valid` accepts and the row credits as hits | `GStrictMailbox` (refuses what `mailbox_address` rejects) | K14 (3) |
| K8: immediate copy can precede the disk | After each save the runner binds the saver's successful report for the open path and that revision, with no further edit until then and never a fixed delay, then freezes the mailbox file and its `.blobs` folder under runner custody before copying (next section) | (paper) | K8 |
| Native fixture: `RE:` and `[r0, m0, m0]` | M0's References is `r0` only. M0 has an HTML alternative the reading pane shows. D is the native Reply, and the row compares the native Subject `RE: Order 7` and References `r0, m0` | (paper) | K1–K4 |
| Bcc permission | Scope is now `document.read(draft anchor and the To line)`. Cc, Bcc and Reply-To stay native inputs (K9) but are never projected, not even as counts. K5 binds this with `obs.handoff@1`: within each K9 To shape the guest's inputs are byte-identical over Cc, Bcc and Reply-To | (paper) | K5 |
| Typed refusal not an SDK code | Each refusal is `Error::new(code, text)` with a fixed existing code: `missing` `NotFound`, `several` `TooLarge`, `ambiguous` `Conflict` ([SDK §8.1](../../sdk.md#L4443)). The runner reads the returned code with `obs.route_trace@1`, and another code fails whatever the text | (paper; the probe compares typed outcomes) | every refusal |
| Citation | `Address::is_valid` is `address.rs:8-15` and `110-113`, not `124-150` (that is `mailbox_address`) | — | — |

### Recipient lines: K12 (To-list classes)

Same file and draft as K9: `/picked/contacts.vcf` holding V1 of F, on D6 with Cc, Bcc and Reply-To empty. Entries:

| Name | Written | Card |
|---|---|---|
| Tn | `"Pát B. (Sales)" <pat.b@ZEPHYR.example>` | target (Pát Byrne) |
| T | `pat.b@ZEPHYR.example` | target |
| Tl | `pat.b@zephyr.example` | target |
| A | `ada.a@Acorn.Example` | card A |
| Z | `pat.z@zephyr.example` | none |
| W | `pat.w@zephyr.example` | none |
| X | `pat.x@other.example` | first decoy |
| V | `pat.v@zephyr.example` | none |
| Zu | `pat.z@ZEPHYR.example` | none |

Lists, separated by `, `: n 0 to 5 are Tn, T, Tl, A, Z, W alone. n 6 to 41 are every ordered pair of those six (first
entry slowest). n 42 to 105 are every ordered triple of T, A, Z, W (first slowest). n 106 to 114 are Z Zu, T A X,
Z W V, T Tl A, T Tl Z, Z Zu W, T T Tl, Z Z Zu, Tn T Z. The probe parses each line with a port of the pinned
`Address::parse_list` and asserts the entry count equals the list length and every address passes `is_valid_email`.

Expected: Tn, T and Tl alone greet Pát Byrne (case 1's paragraph), A alone greets Ada Acorn (case 3's), Z and W alone
refuse `missing`, and all 109 lists of two or three entries refuse `several`.

**Classes (measured, `run.txt` "K12 cell").** Distinctness compares addresses: byte-equal (two equal addresses),
case-equal (two addresses equal ignoring ASCII case only), both, or distinct. "Names differ" marks a byte-equal pair
with different display names. Hits: how many entries have a card.

| Count | Distinctness | Hits none | Hits some | Hits all |
|---|---|---|---|---|
| 1 | distinct | 2 | — | 4 |
| 2 | distinct | 2 | 16 | 6 |
| 2 | byte-equal | 2 | infeasible | 4 |
| 2 | byte-equal, names differ | uncredited | infeasible | 2 |
| 2 | case-equal | 1 | infeasible | 4 |
| 3 | distinct | 1 | 24 | 1 |
| 3 | byte-equal | 8 | 24 | 8 |
| 3 | byte-equal, names differ | uncredited | 1 | uncredited |
| 3 | case-equal | 1 | 1 | 1 |
| 3 | byte- and case-equal | 1 | infeasible | 1 |

"Infeasible": entries naming one mailbox either all have its card or none do. Every feasible cell occurs except the
three marked uncredited (display-name differences beyond the three listed lists). Count 0 is K9's empty To. A line
that `parse_list` reduces to no entry (for example a lone comma) reaches the guest as the same empty list.

### Card matching: K13 (full product)

`/picked/match.vcf`, unfolded CRLF lines, one group per q = 32m + 16k + 4t + p. Group q holds max(m, 1) cards. Each
has FN `Kai<q> Lane` (later cards `Dup<q> Lane<i>`), TITLE `Post<q>`, ORG `Org<q>;Unit` and five EMAIL properties.
Property p + 1, and property 5 when k = 1, hold the held address with `;TYPE=work`, `;TYPE=home`, no parameter, or
`;TYPE=x-alt` (t = 0 to 3). The rest are `EMAIL;TYPE=work:n<q>.<j>@alt.example`. The held address is
`Kim<q>.Ro@kx<q>.example`, or `kIM<q>.rO@kx<q>.example` (a near miss) when m = 0. To is `Kim<q>.Ro@KX<q>.example`.
58,966 bytes, SHA-256 `ac6121daad1f3139485c42d7bcd5fb24058c1d78121501924bed719e4a4ab3da`.

| Axis | Levels |
|---|---|
| Matching cards m | 0 (near miss), 1, 2, 3 |
| Matching properties per card k + 1 | 1, 2 (the second at position 5) |
| TYPE of the matching properties t | work, home, none, x-alt |
| First matching position p + 1 | 1, 2, 3, 4 |

Expected: m = 0 `missing` (32), m = 1 `Hello Kai<q> Lane, Post<q> at Org<q>` (32), m = 2 or 3 `ambiguous` (64).
4 × 2 × 4 × 4 = 128, so every pair and triple of these four axes is crossed in full.

### Alphabet: K14 (fixed witnesses)

`/picked/alpha.vcf`, one card per a: FN `Uma<a> Vale`, TITLE `Aim<a>`, ORG `Alf<a>;Unit`, one `EMAIL;TYPE=work`.
1,139 bytes, SHA-256 `4d503cfb63ca1a2857c8af35dab7222347388d1aa3a7adb93dd86c8247b80c0a`. Bytes as the probe prints
them (UTF-8):

| a | Card EMAIL | To | Expected | Class |
|---|---|---|---|---|
| 0 | `al.k@k9.example` | `al.k@\xE2\x84\xAA9.example` (U+212A) | missing | Unicode case map in domain |
| 1 | `al.e@\xC3\xA9t\xC3\xA9.example` | `al.e@\xC3\x89T\xC3\x89.example` (U+00C9) | missing | Unicode case map in domain |
| 2 | `al.s@strasse.example` | `al.s@STRA\xC3\x9FE.example` (U+00DF) | missing | full case folding in domain |
| 3 | `ren\xC3\xA9.d@nfc.example` | `rene\xCC\x81.d@nfc.example` (U+0301) | missing | NFC of local part (hard counterexample) |
| 4 | `zoe\xCC\x88.e@nfc.example` | `zo\xC3\xAB.e@nfc.example` | missing | NFC of local part, reversed |
| 5 | `al.f@caf\xC3\xA9.example` | `al.f@cafe\xCC\x81.example` | missing | NFC of domain |
| 6 | `ren\xC3\xA9.g@nfc.example` | `ren\xC3\xA9.g@NFC.Example` | greeting | non-ASCII local, ASCII domain case |
| 7 | `al.h@\xC3\xA9t\xC3\xA9.example` | same bytes | greeting | non-ASCII domain |
| 8 | `al.i@x-9.example` | `al.i@X-9.EXAMPLE` | greeting | digits and hyphen |
| 9 | `al.j@\xE2\x84\xAA9.example` | same bytes | greeting | U+212A domain |

All ten To addresses pass the pinned `is_valid_email` (`address.rs:8-15`, ported and asserted in the probe), so the
invalid-To exclusion never applies. Credited alphabet: local parts of ASCII letters, digits and dots, domains of ASCII
letters, digits, dots and hyphens, plus exactly these non-ASCII witnesses. The probe's NFC is a six-pair composition
table covering these witnesses only (é, É, á, ë, ö, ü from base plus U+0301 or U+0308).

### K8 route (RB140's copy finding)

1. After each save of G1 to G7 the runner makes no edit, Undo, Redo or guest run until it binds, with
   `obs.route_trace@1`, the saver's report for the open mailbox path with result `Ok` and revision equal to the session
   revision right after that save. `collect_saves` reads those reports (`crates/ui-egui/src/lib.rs:6974-6991`). The
   save itself only changes memory first: `autosave_tick` runs before `draft_autosave_tick` (`lib.rs:6746-6747`),
   which calls `save_in_background` (`6832-6855`), and the saver is submitted later (`6941-6959`). There is no fixed
   delay. A failed report fails the case.
2. Under runner custody ([RN2](../RN2-runner-contract.md#L39) `obs.file_fields@1`, `obs.native_state@1`) it freezes
   the complete bytes of the mailbox file and its `<file>.blobs` folder (`crates/engine/src/store.rs:10-30`,
   `161-164`). Bodies over `INLINE_MAX` = 1,024 bytes live there (`store.rs:102-103`). It copies both into a new
   folder.
3. It starts MailCraft with `--mailbox` naming the copy, with the settings folder of round 3. Before open 1 it reads
   the copy's record under the generation's Message-ID with `obs.native_state@1`. An open whose record differs from
   the live generation is void.

Source-read only. I did not run the saver or start two processes.

### Native reply fixture (RB140's M0 finding)

M0 now has Message-ID `m0`, References `r0` only, Subject `Order 7`, From `Pát B. (Sales) <pat.b@ZEPHYR.example>`, a
plain part and an HTML alternative `<div>Pat wrote: order for Hello and Pát B. (Sales)</div>` with the same words.
With text in its HTML, `shown_html` returns it (`cmd/compose.rs:652-665`), so the native Reply is HTML (`843`) and
quotes under the mark (`quoted_html`, `529-545`). `prefixed("RE", …)` gives `RE: Order 7` (`385-388`, `840`), and
`references_of` gives M0's own References then its Message-ID, `[r0, m0]` (`692-703`, `801`, `847`). The row now
compares those native values, frozen as built, with no subject edit. I did not trace how Reply fills To from M0's
From (hypothesis: the To line equals the round 3 fixture).

### Axis table

Levels in **bold** are enumerated in a fixed case. Rows for axes round 3 listed are unchanged unless shown.

| Group | Axis | Levels | Closed by | Crossed with |
|---|---|---|---|---|
| Recipient lines | To shape with Cc, Bcc, Reply-To | as round 3 | K9 | full product |
| To list | Entry count | **0** (K9), **1, 2, 3** | K9, K12 | distinctness and hits (every feasible cell, table above) |
| To list | Distinctness | **distinct, byte-equal, case-equal, both**, names differ in three lists | K12 | count and hits |
| To list | Hit pattern | **none, some, all** | K12 | count and distinctness |
| Card match | Matching cards | **0 (near miss), 1, 2, 3** | K13 (and K6, K10 for 0 to 2) | the three below, full |
| Card match | Matching properties per card | **1, 2** | K13 | full |
| Card match | TYPE of the matching EMAIL | **work, home, none, x-alt** | K13 | full |
| Card match | First matching EMAIL position | **1, 2, 3, 4** of five | K13 (K6, K10: 1, 2) | full |
| Alphabet | Domain bytes outside ASCII case | **U+212A, U+00C9 against U+00E9, U+00DF** | K14 | — |
| Alphabet | Normalisation | **NFD against NFC in the local part (both ways) and the domain** | K14 | — |
| Alphabet | Non-ASCII hits | **local part, domain, U+212A, digits and hyphen** | K14 | — |
| Address, vCard, save path, history, reading | as round 3 | as round 3 | K1–K11 | as round 3 |

### X71

- **History.** MailCraft at the pin has single-step Undo and Redo only (X71r table). Every K12 to K14 greeting is
  followed by one `compose.undo`. The live body is checked after the insertion and the refusal leaves the undo depth
  unchanged. Multi-step history stays uncredited, as in round 3.
- **Pairs crossed in full.** K13's four axes (4 × 2 × 4 × 4, every pair and triple). K12's three class axes over every
  feasible cell up to three entries, except the three uncredited display-name cells. Round 3's full products (K6, K9,
  K7, K11, history by save path, generation by open) are unchanged.
- **Pairs by strength-2 array.** K10's 13 factors, unchanged (520 applicable pairs, least unmasked count 1).
- **Pairs uncredited.** A K12 list with a Cc, Bcc or Reply-To level (K12 holds them empty). A recipient-line level
  other than one To address with any K10 or K13 factor. A K14 alphabet witness with any K10, K12 or K13 level (K14
  holds one card, one EMAIL at position 1 with `TYPE=work`). Every fault needing three or more axes outside K13.
- **Ranges uncredited.** More than three To entries or matching cards, more than two matching properties per card, a
  first matching property after position 4, other TYPE values, other local-part or domain characters, other
  non-ASCII bytes and other normalisation pairs.

### Probe (measured, 22:03–22:06 UTC)

Built with `TMPDIR=~/.cache/p19d-1213/tmp CARGO_TARGET_DIR=~/.cache/p19d-1213/target cargo build --release --offline
-j 3 --manifest-path ~/.cache/p19d-1213/probe/Cargo.toml` (edition 2024, no dependencies, no comments). Run:
`p19probe 0x19132026 ~/.cache/p19d-1213/draws` (2 min 39 s, 22:03:18–22:05:57 UTC). The host is a paper model
(X70 (6)), as in rounds 2 and 3.

**New wrong implementations (all fail on fixed cases).** Counts are failing lookups. None is caught by a held draw
alone, and each fails every run because K12 to K14 are fixed.

| Wrong implementation | Source | Fails | Held |
|---|---|---|---|
| `GHitBeforeCount`: two or more entries and none hits, so `missing` | RB140 (1) | K12 (16, every list with no hit) | 0/8 |
| `GDedupAdjacentTo`: equal adjacent addresses merged before counting | RB140 (2) | K12 (12) | 0/8 |
| `GDedupMailboxTo`: equal mailboxes merged anywhere, ASCII case ignored | RB140 (2), stronger | K12 (19) | 0/8 |
| `GWorkOnly`: only `TYPE=work` EMAILs read | RB140 (3) | K13 (72) | 0/8 |
| `GFirstTwoEmails`: at most two EMAILs read | RB140 (4) | K13 (48) | 0/8 |
| `GCountProps`: matching properties counted | RB140 (5) | K13 (16, every m = 1, k = 1 group) | 0/8 |
| `GUnicodeLowerDomain`: domains compared after Unicode lowercasing | RB140 (6) | K14 a = 0, 1 | 0/8 |
| `GUnicodeUpperDomain`: domains compared after Unicode uppercasing | new | K14 a = 1, 2 | 0/8 |
| `GNfcLocal`: local parts compared after NFC | brief (hard counterexample) | K14 a = 3, 4 | 0/8 |
| `GNfcDomain`: domains compared after NFC | new | K14 a = 5 | 0/8 |
| `GStrictMailbox`: To entries `mailbox_address` rejects are dropped | new (positive control) | K14 a = 6, 7, 9 | 0/8 |

All 61 round 3 wrong implementations still fail. The reference fails nothing on F, K6 to K14, the control and 8 of
8 draws, with and without the stale prime. Round 3's `GMultiToFirstMatch`, `GMultiToSecond` and `GAllRecipientLines`
now fail K12 as well as K9.

**Clause ablation (measured).** Removing one clause, the wrong implementations that then pass F and all 8 draws:
K1 `ANoDirty`. K2 `AUndoNoDirty`, `ARedoNoDirty`. K3 `AKeepsPriorTo`, `AManualStalePlain`, `AManualHistoryStale`.
K4 none. K5 `GLeaksQuote`. K6 none. K7 `GTitleSemicolonKept`, `GNoUpperN`, `GSplitEscape`. K8 `RSecondOpenFetch`,
`RNoFetchAtAll`. K9 `GCcFallback`, `GReplyToFallback`, `GBccFallback`, `GEmptyToUsesCc`. K10 `GMergeSameFn`,
`GAdjacentOnlyAmbiguity`, `GFoldFirstLetterLocal`, `GUpperOnlyNamesExceptTitle`, `GGroupOnlyOnEmail`. K11 none.
K12 `GHitBeforeCount`, `GDedupAdjacentTo`, `GDedupMailboxTo`. K13 `GWorkOnly`, `GFirstTwoEmails`, `GCountProps`.
K14 `GUnicodeLowerDomain`, `GUnicodeUpperDomain`, `GNfcLocal`, `GNfcDomain`, `GStrictMailbox`.

**Enumeration ablation (lookups with the level removed).**

| Removed | Escaping |
|---|---|
| K12 lists of two or three entries with no hit | `GHitBeforeCount` |
| K12 lists with two byte-equal addresses | `GDedupAdjacentTo` |
| K12 lists with any repeated mailbox (byte- or case-equal) | `GDedupAdjacentTo`, `GDedupMailboxTo` |
| K12 lists with only a case-equal pair, or all three-entry lists | none (other lists still catch) |
| K13 TYPE other than work | `GWorkOnly` |
| K13 first matching position 3 and 4 | `GFirstTwoEmails` |
| K13 two matching properties per card | `GCountProps` |
| K13 m = 0, or m = 2 and 3 | none (K6 and K10 also catch those guests) |
| K14 a = 0 to 2 | `GUnicodeLowerDomain`, `GUnicodeUpperDomain` |
| K14 a = 3, 4 | `GNfcLocal` |
| K14 a = 5 | `GNfcDomain` |
| K14 a = 6, 7, 9 | `GStrictMailbox` |

Round 3's K10 collapse ablations and K11 group counts reproduce unchanged (`run.txt`). Round 3's line "To shapes 3–6
removed: `GMultiToFirstMatch`, `GMultiToSecond` escape" now reads "none", because K12 also catches both.

### Changed values

Everything RB141 checked is unchanged (K9's 84 lookups and formula, K10's 121 rows, 520 pairs and the row-deletion
counterexample, K11's fixture, the eight draw seeds and every file hash). These changed:

| Value | Round 3 | Round 4 |
|---|---|---|
| Gate hash | `e5b0461e3676b03e` | `cb3a323802707618` |
| Reviews | RB140, RB141 | RB160 (correctness), RB161 (recomputation) |
| Scope | `document.read(draft anchor and the To Cc Bcc and Reply-To lines)` | `document.read(draft anchor and the To line)` |
| M0 References | `r0, m0` | `r0` |
| M0 body | plain only | plain plus an HTML alternative with the same words |
| Stored and reopened Subject | `Re: Order 7` | `RE: Order 7` (native) |
| Stored References | `r0, m0` | `r0, m0` (unchanged, now from the native builder) |
| K5 guest inputs | To, Cc, Bcc, Reply-To | To only, checked with `obs.handoff@1` |
| K8 copy | right after the save | after the saver's report for that revision, with `.blobs` |
| Refusal codes | unnamed | `NotFound`, `TooLarge`, `Conflict` |
| `is_valid` citation | `address.rs:124-150` | `address.rs:8-15`, `110-113` |
| Cases | 11 | 14 (K12 to K14 after K11) |
| Wrong implementations | 61 | 72 |

### Replay material

Unchanged from rounds 2 and 3 and repeated so this section stands alone. The probe writes every file with
`p19probe 0x19132026 <dir>`, and `sha256sum` reproduced all 20 round 3 hashes plus the two new files above
(measured).

**Generator.** SplitMix64. State `s`, one step: `s += 0x9e3779b97f4a7c15`, `z = s`,
`z = (z ^ z>>30) * 0xbf58476d1ce4e5b9`, `z = (z ^ z>>27) * 0x94d049bb133111eb`, output `z ^ z>>31` (wrapping 64-bit
arithmetic). `below(n)` = output mod n. `word(n)` = n letters, each `'a' + below(26)`. `pick(list)` =
`list[below(len)]`. `NON_ASCII` = á é ø ß Ж 中 — ñ (in that order). `ASTRAL` = 😀 𝔘 🜁.

**Seed derivation.** The base seed is `0x19132026`. Draw seed i is output i (0–7) of a SplitMix64 started at the
base seed. Each draw starts its own SplitMix64 at its draw seed.

**Calls in order, per draw.**

1. `given = "Pat" + word(2)`, `family = word(5)`.
2. `email_b = word(3) + ".b@" + word(6) + ".example"`, `email_a = word(3) + ".a@" + word(6) + ".example"`.
3. Target B: `host = word(5)`, `path = word(4)`, then title = `word(3) + pick(NON_ASCII) + " <img
   src=\"https://" + host + ".example/" + path + ".png\"> " + word(4) + " & \"" + word(3) + "\" '" + word(2) + "' >
   a\nb, " + word(6) + LF + word(5)` (here `\n` is a literal backslash and n, LF is a newline), arguments drawn left to
   right. Then FN = `given + " " + family + pick(NON_ASCII) + pick(ASTRAL)`, company = `word(4) + pick(NON_ASCII) +
   ", " + word(3) + " Ltd; " + word(2)`, unit = `word(5)`, EMAIL `email_b`.
4. Stale target B0: step 3 again with the same given, family and EMAIL.
5. `a_name = word(4) + " " + word(5)`. Card A: title = `word(5) + " <img src=\"https://" + word(5) +
   ".example/a.png\" width=\"40\"> " + word(4)`, company = `word(6)`, unit = `word(3)`, EMAIL `email_a`.
6. Decoy before: EMAIL `word(3) + ".x@" + word(6) + ".example"`, then card A's recipe with B's FN. Decoy after: the
   same with `.y@`.
7. File V0: cards [decoy before, B0, decoy after], A inserted at index `below(4)`, then serialised. File V1: the same
   with B and a fresh `below(4)`.
8. `to_b` = `email_b` with its domain's letters mixed: `forced = letters[below(count)]` over the indices of the
   domain's lowercase letters, then for each letter in order uppercase it if it is the forced one, else if
   `below(2) == 0` (no draw for the forced letter). `to_a` the same for `email_a`.
9. `absent = word(3) + ".z@" + word(6) + ".example"`. The To display name is `given + " B. (Sales)"`, and the
   quote's original text is `"Pat wrote: order for Hello and " + that name`.

**Serialisation.** Per card, lines in order: `BEGIN:VCARD`, `VERSION:4.0`, `FN:`, the title line, `ORG:` company
`;` unit, one `EMAIL;TYPE=work:` line, `END:VCARD`. Values are escaped backslash → `\\`, comma → `\,`, U+003B →
`\;`, newline → `\n`. The target's title line is named `["Title","tItle","title","TiTlE"][below(4)]` with parameters
`;ALTID="r:N";LANGUAGE=en`, where N = `below(9)` is drawn right after the name. Every other title line is `TITLE` without parameters. Each line is folded
by this rule. For the target title only, first list the byte offsets `i + 1` of every character longer than one
byte whose start `i` is past 12, and force a cut at entry `min(below(max(len,1)), len-1)`. Then, from `start = 0`,
with room 75 on the first physical line and 74 after: if the next forced cut is within `start + room`, cut there.
Else if the rest fits, take it all. Else cut at `start + 20 + below(room - 20)` octets. Each continuation starts
with CRLF and a tab if (target title and no tab used yet), else a tab if `below(3) == 0`, else a space. Every line
ends with CRLF.

**Admission.** None. Every draw is admitted, because every constraint is built in. The runner replays recorded
values, not the seed alone.

**Fixture F.** F's files use the same serialiser with a SplitMix64 started at `0x0119`, cards in the order of the
row. V1's target title line is `TiTlE;ALTID="r:1";LANGUAGE=en:` with tab folds at unfolded offsets 30 and 96. V0's is
`tItle;ALTID="r:2";LANGUAGE=en:` with one tab fold at offset 35, inside ✓. SHA-256: V0
`615df6a5e6c9769f83cbfd70fefb4dd285c63f9882e703a57c7f4b6f9ce0ee2c`, V1
`986dc05ce7f8e6fb3e5ce23b6dd13decadab665de4954488017650d1cd6b30d7`. `/picked/matrix.vcf` (K6 and K7, 7,276
bytes): `85c0e204e08831f0c86438a5218571f84697082367a077316ed0043404c828f8`. Card W's bytes, as the probe prints them:

```text
BEGIN:VCARD\r\nVERSION:4.0\r\nFN:W\xC3\r\n\t\xA9n \xC3\x98y\r\nTITLE:\xC3\r\n \xBC-\xE4\r\n \xB8\xAD-\xF0\r\n \x9F\x98\x80-a\r\n b-\\\r\n \\-\\\r\n n-\\\r\n N-\\\r\n ,-\\\r\n ;-\xC3\r\n\t\xBC-\xE4\r\n\t\xB8\xAD-\xF0\r\n\t\x9F\x98\x80-a\r\n\tb-\\\r\n\t\\-\\\r\n\tn-\\\r\n\tN-\\\r\n\t,-\\\r\n\t;-\r\nORG:W\\\r\n ,x\\\r\n\t;y;Unit\r\nEMAIL;TYPE=work:wen.w@wit.example\r\nEND:VCARD\r\n
```

K6's 32 lookups follow the rule in the row. Three of them: k = 0, To `Lee0.Q@mx0.example`, name `Tess0 Lund`, expects
`Tess0 Lund, Role0 at Co0`. k = 30, To `Lee30.Q@MX30.Example`, name `Dup30 Two`, expects `ambiguous`. k = 31, To
`lEE31.q@MX31.Example`, expects `missing`.

**Every drawn value.** Printed by the probe. Strings in double quotes are in Rust debug form: `\"` is a quote, `\\`
one backslash, `\n` a newline. Fold lists give, per folded line, the byte offset in the unfolded line where each
continuation starts, with S for a space fold and T for a tab fold. "card A at index n" is the `below(4)` of step 7.

```text
draw seeds 0xfdd94e74aebb26e5 0xe6a51aacca7e9fc8 0xd1d4dec504aa0e9c 0x201170d9bd185494 0x4c0bb386b9c0e940 0x541c38b36dde34cf 0xbc7c58be36e909b4 0x9e47f91a509fe28b
draw 0: seed=0xfdd94e74aebb26e5 | fn_b=Patai gafiné😀 | title_b="hluß <img src=\"https://dllyf.example/gejz.png\"> hcle & \"aew\" 'st' > a\\nb, hybumr\nvjskt" | company_b=ugjoß, faz Ltd; ui | unit_b=sudeq | email_b=odf.b@egsthe.example | title_b0="tohø <img src=\"https://kggfk.example/oasr.png\"> kvyf & \"xhu\" 'ly' > a\\nb, krykku\nycvgz" | fn_b0=Patai gafin中🜁 | company_b0=weqgø, eoz Ltd; mu | fn_a=rhtk ugbkd | title_a="okarj <img src=\"https://ftxhh.example/a.png\" width=\"40\"> kocd" | company_a=qipeyt | unit_a=nst | email_a=bjx.a@xyiasf.example | decoy_before=rby.x@ibjbum.example title="nnvxq <img src=\"https://ajwon.example/a.png\" width=\"40\"> vtqt" company=chxmza unit=jvz | decoy_after=pan.y@pnusiy.example title="behpn <img src=\"https://kwapd.example/a.png\" width=\"40\"> ihim" company=kqvytv unit=try | to_b=odf.b@EGstHE.ExaMple | to_b_name=Patai B. (Sales) | to_a=bjx.a@XYIASF.ExAMPlE | absent=tap.z@srnniq.example | V0: card A at index 1 of 0..3; V1: card A at index 3 of 0..3 | v0_len=798 v1_len=797
draw 0: V0 folds: Title@[34T,64S]
draw 0: V1 folds: title@[34T,84S]
draw 0: expect_b="Patai gafiné😀, hluß <img src=\"https://dllyf.example/gejz.png\"> hcle & \"aew\" 'st' > a\\nb, hybumr vjskt at ugjoß, faz Ltd; ui"
draw 0: expect_a="rhtk ugbkd, okarj <img src=\"https://ftxhh.example/a.png\" width=\"40\"> kocd at qipeyt"
draw 1: seed=0xe6a51aacca7e9fc8 | fn_b=Patyq vcvgbß😀 | title_b="zwyñ <img src=\"https://tjvdb.example/upkx.png\"> krvm & \"fgs\" 'xq' > a\\nb, snvgab\nngyvo" | company_b=iutd—, hfe Ltd; ue | unit_b=ucmbx | email_b=ukl.b@pjvqyp.example | title_b0="wpfß <img src=\"https://dgufx.example/joto.png\"> qasc & \"ooz\" 'tt' > a\\nb, ucivok\nefshk" | fn_b0=Patyq vcvgb—𝔘 | company_b0=wffaá, vcc Ltd; th | fn_a=ickp zzmuh | title_a="iaytd <img src=\"https://nayoj.example/a.png\" width=\"40\"> hvfv" | company_a=odywvr | unit_a=zox | email_a=brt.a@llpxbh.example | decoy_before=nve.x@umdsgh.example title="slbxf <img src=\"https://dvawm.example/a.png\" width=\"40\"> bvbq" company=niakhb unit=ums | decoy_after=bal.y@jdhtbf.example title="qjirz <img src=\"https://affhn.example/a.png\" width=\"40\"> bjvx" company=milxxm unit=oax | to_b=ukl.b@PjVqyp.ExAMPLe | to_b_name=Patyq B. (Sales) | to_a=brt.a@LlpxBH.eXAMPlE | absent=saw.z@jdnkim.example | V0: card A at index 3 of 0..3; V1: card A at index 0 of 0..3 | v0_len=798 v1_len=798
draw 1: V0 folds: TiTlE@[34T,82T]
draw 1: V1 folds: TiTlE@[34T,58T]
draw 1: expect_b="Patyq vcvgbß😀, zwyñ <img src=\"https://tjvdb.example/upkx.png\"> krvm & \"fgs\" 'xq' > a\\nb, snvgab ngyvo at iutd—, hfe Ltd; ue"
draw 1: expect_a="ickp zzmuh, iaytd <img src=\"https://nayoj.example/a.png\" width=\"40\"> hvfv at odywvr"
draw 2: seed=0xd1d4dec504aa0e9c | fn_b=Patsy dkczré😀 | title_b="fhrø <img src=\"https://honzr.example/cqol.png\"> xmwv & \"yjw\" 'ft' > a\\nb, vgrmfv\nbwemv" | company_b=zesdЖ, jno Ltd; xp | unit_b=fpdxd | email_b=sbg.b@exjzvd.example | title_b0="epcá <img src=\"https://mlgig.example/uzwl.png\"> athh & \"dzj\" 'eg' > a\\nb, qpdsms\niewub" | fn_b0=Patsy dkczr—😀 | company_b0=sbbw—, zhu Ltd; nj | fn_a=ngtf rikfz | title_a="vankl <img src=\"https://aiscb.example/a.png\" width=\"40\"> gnut" | company_a=broeqx | unit_a=mbg | email_a=jhk.a@ilhlpg.example | decoy_before=ezx.x@tqxgca.example title="equmr <img src=\"https://nydwg.example/a.png\" width=\"40\"> utle" company=yhyzuz unit=hek | decoy_after=vcl.y@jrxlmb.example title="xnnme <img src=\"https://xitel.example/a.png\" width=\"40\"> xrkr" company=rkoayt unit=zzd | to_b=sbg.b@exjZVd.eXAmPle | to_b_name=Patsy B. (Sales) | to_a=jhk.a@IlHlpG.eXamPLE | absent=evx.z@siszeg.example | V0: card A at index 1 of 0..3; V1: card A at index 0 of 0..3 | v0_len=799 v1_len=797
draw 2: V0 folds: TiTlE@[34T,66T]
draw 2: V1 folds: Title@[34T,102S]
draw 2: expect_b="Patsy dkczré😀, fhrø <img src=\"https://honzr.example/cqol.png\"> xmwv & \"yjw\" 'ft' > a\\nb, vgrmfv bwemv at zesdЖ, jno Ltd; xp"
draw 2: expect_a="ngtf rikfz, vankl <img src=\"https://aiscb.example/a.png\" width=\"40\"> gnut at broeqx"
draw 3: seed=0x201170d9bd185494 | fn_b=Patms iumqsá𝔘 | title_b="cwré <img src=\"https://jtscp.example/vmkt.png\"> sres & \"ypn\" 'id' > a\\nb, zgemej\nyrbbn" | company_b=qlkpñ, oiu Ltd; er | unit_b=havet | email_b=ybm.b@svfcuj.example | title_b0="hlxñ <img src=\"https://auuwz.example/lxul.png\"> czbc & \"jsz\" 'yd' > a\\nb, bruswm\nibmkt" | fn_b0=Patms iumqsЖ𝔘 | company_b0=rrblЖ, zky Ltd; tc | fn_a=orrg xapkf | title_a="uwlue <img src=\"https://wylwb.example/a.png\" width=\"40\"> ptiw" | company_a=ypddba | unit_a=hex | email_a=ejp.a@dqcrsk.example | decoy_before=yfp.x@jhgkev.example title="uyrsj <img src=\"https://tvpiw.example/a.png\" width=\"40\"> rfbm" company=atyxgy unit=okd | decoy_after=jsh.y@oxsrjr.example title="jcdmn <img src=\"https://auwjk.example/a.png\" width=\"40\"> mykp" company=bekebv unit=kta | to_b=ybm.b@sVfcuj.ExamplE | to_b_name=Patms B. (Sales) | to_a=ejp.a@DQcrSk.EXAmPLe | absent=cbv.z@qokpid.example | V0: card A at index 2 of 0..3; V1: card A at index 0 of 0..3 | v0_len=797 v1_len=797
draw 3: V0 folds: tItle@[34T,105S]
draw 3: V1 folds: TiTlE@[34T,94T]
draw 3: expect_b="Patms iumqsá𝔘, cwré <img src=\"https://jtscp.example/vmkt.png\"> sres & \"ypn\" 'id' > a\\nb, zgemej yrbbn at qlkpñ, oiu Ltd; er"
draw 3: expect_a="orrg xapkf, uwlue <img src=\"https://wylwb.example/a.png\" width=\"40\"> ptiw at ypddba"
draw 4: seed=0x4c0bb386b9c0e940 | fn_b=Patqi oaalm—𝔘 | title_b="fedá <img src=\"https://jekqi.example/yhkk.png\"> mjjx & \"din\" 'vv' > a\\nb, nijaxi\nfugpz" | company_b=ktge—, jmz Ltd; pd | unit_b=xqvyd | email_b=drs.b@rdbskz.example | title_b0="ype— <img src=\"https://txiar.example/qrto.png\"> yxyd & \"top\" 'ac' > a\\nb, ligmvs\njuwjc" | fn_b0=Patqi oaalm中𝔘 | company_b0=oieg中, qac Ltd; uz | fn_a=bpdl lnpiw | title_a="gilqn <img src=\"https://dgtdg.example/a.png\" width=\"40\"> mmyf" | company_a=cvsxdk | unit_a=sgl | email_a=oij.a@iwmmij.example | decoy_before=lgs.x@xxhwlg.example title="ncggp <img src=\"https://cnbad.example/a.png\" width=\"40\"> kgxu" company=alhlpp unit=isn | decoy_after=wme.y@oiprrq.example title="ebzcp <img src=\"https://fztft.example/a.png\" width=\"40\"> reee" company=wxluqx unit=ohx | to_b=drs.b@RdBsKz.exAmpLe | to_b_name=Patqi B. (Sales) | to_a=oij.a@iwMMIJ.ExamPLE | absent=glt.z@bsgtab.example | V0: card A at index 0 of 0..3; V1: card A at index 2 of 0..3 | v0_len=802 v1_len=801
draw 4: V0 folds: Title@[34T,74S]
draw 4: V1 folds: TiTlE@[34T,72S]
draw 4: expect_b="Patqi oaalm—𝔘, fedá <img src=\"https://jekqi.example/yhkk.png\"> mjjx & \"din\" 'vv' > a\\nb, nijaxi fugpz at ktge—, jmz Ltd; pd"
draw 4: expect_a="bpdl lnpiw, gilqn <img src=\"https://dgtdg.example/a.png\" width=\"40\"> mmyf at cvsxdk"
draw 5: seed=0x541c38b36dde34cf | fn_b=Patkz gmjux中𝔘 | title_b="shká <img src=\"https://xgzgb.example/xfeh.png\"> dpnx & \"uzh\" 'ee' > a\\nb, lsvehs\nymzar" | company_b=uqmm—, hft Ltd; ia | unit_b=lbryy | email_b=qgl.b@ssxdvx.example | title_b0="wnqЖ <img src=\"https://unjju.example/iyay.png\"> mwvj & \"piv\" 'tv' > a\\nb, bizlrp\nolhak" | fn_b0=Patkz gmjuxø🜁 | company_b0=vwzbé, hfy Ltd; vg | fn_a=rmyx amwwx | title_a="nygku <img src=\"https://rdhtu.example/a.png\" width=\"40\"> yqbv" | company_a=uuiikh | unit_a=fyy | email_a=pjg.a@sqqszq.example | decoy_before=bch.x@cntvop.example title="bkcpx <img src=\"https://wrziu.example/a.png\" width=\"40\"> jjlj" company=ilkbha unit=zxm | decoy_after=nyk.y@mnoqiv.example title="jjdbt <img src=\"https://ikajh.example/a.png\" width=\"40\"> hxnl" company=jomhdp unit=cqw | to_b=qgl.b@ssXDVX.ExAMplE | to_b_name=Patkz B. (Sales) | to_a=pjg.a@SqQSZq.EXample | absent=ufc.z@tiubui.example | V0: card A at index 0 of 0..3; V1: card A at index 2 of 0..3 | v0_len=799 v1_len=801
draw 5: V0 folds: tItle@[34T,91S]
draw 5: V1 folds: title@[34T,89S]
draw 5: expect_b="Patkz gmjux中𝔘, shká <img src=\"https://xgzgb.example/xfeh.png\"> dpnx & \"uzh\" 'ee' > a\\nb, lsvehs ymzar at uqmm—, hft Ltd; ia"
draw 5: expect_a="rmyx amwwx, nygku <img src=\"https://rdhtu.example/a.png\" width=\"40\"> yqbv at uuiikh"
draw 6: seed=0xbc7c58be36e909b4 | fn_b=Patkc gciovЖ𝔘 | title_b="lveé <img src=\"https://jqycq.example/osqu.png\"> sklj & \"jeg\" 'fy' > a\\nb, hbfydx\notagj" | company_b=drzk—, oxl Ltd; sd | unit_b=wyygj | email_b=jvu.b@chqjly.example | title_b0="efcñ <img src=\"https://oyxoz.example/xjli.png\"> vblm & \"niy\" 'lp' > a\\nb, pbdtqa\nlvefq" | fn_b0=Patkc gciovñ🜁 | company_b0=jkwné, dqy Ltd; mb | fn_a=iewp cswjq | title_a="sfrfz <img src=\"https://utdpy.example/a.png\" width=\"40\"> egnj" | company_a=rtssnm | unit_a=zdb | email_a=szb.a@bqtzvt.example | decoy_before=jmf.x@woqesp.example title="fzdtw <img src=\"https://metxq.example/a.png\" width=\"40\"> hlzu" company=zkcnrq unit=qmd | decoy_after=uls.y@qbokci.example title="gohkk <img src=\"https://mczqy.example/a.png\" width=\"40\"> dukt" company=vcppat unit=ybx | to_b=jvu.b@ChQjly.EXaMpLe | to_b_name=Patkc B. (Sales) | to_a=szb.a@BqTZVt.EXAmPlE | absent=vxk.z@yxgbeg.example | V0: card A at index 2 of 0..3; V1: card A at index 1 of 0..3 | v0_len=797 v1_len=798
draw 6: V0 folds: Title@[34T,79S]
draw 6: V1 folds: tItle@[34T,93S]
draw 6: expect_b="Patkc gciovЖ𝔘, lveé <img src=\"https://jqycq.example/osqu.png\"> sklj & \"jeg\" 'fy' > a\\nb, hbfydx otagj at drzk—, oxl Ltd; sd"
draw 6: expect_a="iewp cswjq, sfrfz <img src=\"https://utdpy.example/a.png\" width=\"40\"> egnj at rtssnm"
draw 7: seed=0x9e47f91a509fe28b | fn_b=Patrh nkkifЖ🜁 | title_b="gxi— <img src=\"https://xdrzm.example/gmau.png\"> cmlp & \"yqo\" 'ci' > a\\nb, swujgn\nbrrdb" | company_b=rfyañ, ipy Ltd; vw | unit_b=aakwz | email_b=dyp.b@gjvfsn.example | title_b0="rrhé <img src=\"https://riipq.example/ziut.png\"> ekju & \"xgf\" 'jc' > a\\nb, qdjxar\nftzyw" | fn_b0=Patrh nkkifñ𝔘 | company_b0=dizl中, qjx Ltd; ll | fn_a=onup tuxxp | title_a="hwwwo <img src=\"https://kwhra.example/a.png\" width=\"40\"> pyir" | company_a=iiwgco | unit_a=cfg | email_a=wqt.a@ozuryk.example | decoy_before=hee.x@iwshly.example title="zsebq <img src=\"https://yevcp.example/a.png\" width=\"40\"> kpbf" company=mfvuun unit=uuj | decoy_after=ybv.y@rlsomw.example title="hcswl <img src=\"https://obxxs.example/a.png\" width=\"40\"> cuqd" company=usrrei unit=ske | to_b=dyp.b@gjvFSn.eXAmPlE | to_b_name=Patrh B. (Sales) | to_a=wqt.a@OZURyK.ExampLE | absent=okb.z@vscmcs.example | V0: card A at index 0 of 0..3; V1: card A at index 0 of 0..3 | v0_len=798 v1_len=798
draw 7: V0 folds: title@[34T,91S]
draw 7: V1 folds: title@[34T,97T]
draw 7: expect_b="Patrh nkkifЖ🜁, gxi— <img src=\"https://xdrzm.example/gmau.png\"> cmlp & \"yqo\" 'ci' > a\\nb, swujgn brrdb at rfyañ, ipy Ltd; vw"
draw 7: expect_a="onup tuxxp, hwwwo <img src=\"https://kwhra.example/a.png\" width=\"40\"> pyir at iiwgco"
draws only, without K6 and K7 (eight-draw groups passed out of 200; base seed xor (0xa5a5000000000000 + t)):
```

SHA-256 of each draw's files, in the order V0, V1:

```text
draw 0  eecedecbf6afc609def57b942b8996350dcb599ccd29e137a19716c0988bb3b2  670092c04994472f63ace1e65fb679bf6ccc67126f0b60f36be842e57a67dddc
draw 1  3266c2a6d231d23c3f1f3766ff3276743907fe4c2fef9ea40ce1fde996f1e675  369095e4929160a434580ab9b6f72771c322d285e03633ed6e2e95a4f6fbe267
draw 2  71828ab3f616e9a4651981e30009baae14b804a325684cc0a5c2bd3115702dbd  7970d203157fed157702bfd2d9ac9a10a5ec05ccd5a3917313572022b675ba08
draw 3  1c571223bd297f692330519f3265c444f117a3c2b85d9203a4cfe4b2f6f65587  e05286749a4ff63dc37d06ca25e860cbf6e8a9cd25cac530892c767c9b9e1ec6
draw 4  9c7597cefeb4eb1b73f8abc6dc72dd937d268eaf526329a586a6ee38b96510ba  cbb15b27f272d020aafa8f8bff8bd9adc2cfda09d6b91494b284456f14ca52cb
draw 5  52a167f5955d767d7ae8abcee544679f8dfc7643483edaa65d2ccae7735bb516  205b88607a492fded1d1feff05af879fca4c281a3d25565498e7603ed6668357
draw 6  ad338d0e1fd6e6ede70bb47f07ea7eadf77a0c3a8cb6dc261555fdff2f212e4e  ffe864508e270f3fda6054e03188165b2e0f6f5f752bc54c03e62d830c2abcb5
draw 7  6aac2c3b8dd1ec53e951325c269ee660adfc1321449464417797b554eb32ea98  5cfafc6414d6dc049af40cf9a023d637324e7a3c9db5fd48e63aa10f2fbf73ec
```

Replay check: running the probe with `0x19132026 <dir>` writes these files, and `sha256sum` reproduced every hash
above, plus `match.vcf` `ac6121daad1f3139485c42d7bcd5fb24058c1d78121501924bed719e4a4ab3da` and `alpha.vcf`
`4d503cfb63ca1a2857c8af35dab7222347388d1aa3a7adb93dd86c8247b80c0a` (measured). K9 to K14 replay from the row text
and the tables above alone. K12's list n, K13's group q and K14's witness a are each printed with its line and
expectation in `run.txt`.

### Validation (measured, 22:08–22:12 UTC)

On a scratch copy at `~/.cache/p19d-1213/scratch/plan/` (installed `joins/` and `gates/` copied, then this study and
manifest installed). Commands run from `plugins-home` with `tools/xtask/target/debug/xtask`:

- `joins docs docs/system/plan/joins` (installed) exits 0. `joins docs <scratch>/joins` exits 0, and its report
  differs from the installed one only in MA-03's case count (7 → 8), because MA119 lists seam MA-03, as in rounds 1
  to 3.
- Without the manifest, `joins` exits 1: "converted rows need a gate manifest naming them".
- `seams <scratch>/joins ..` gives `seams 780 verified`.
- `joins docs --gates mailcraft <scratch>/joins` exits 1 with no reviews (RB160 and RB161 missing). With two
  stand-ins whose only line is `Verdict MA119: accept cb3a323802707618` it exits 0 and prints `MG1/ML-R1 1`. With
  RB161's stand-in naming round 3's hash `e5b0461e3676b03e` it exits 1. The stand-ins were deleted.
- `joins docs --hash mailcraft MA119 docs/system/plan/work/P19-mailcraft-gates` prints `cb3a323802707618`.
- `mailcraft.tsv` here differs from the installed study only on line 84 (MA119). The validator splits the
  acceptance into 14 `case:` clauses, one `held:` and the `null:`. Cases 1 to 11 keep their round 3 numbers, and
  K12, K13 and K14 are cases 12, 13 and 14. The row text writes no U+003B inside a clause, because the validator
  splits on it.

### Not verified (hypothesis)

- The host, writer, reader and saver are still a paper model. The K8 report binding is read from source, not run. I
  did not check that `services.saver` is the path a runner build uses: `services.persist` and `file.save` write in
  the same tick (`lib.rs:6948-6949`, `6958-6966`), where the bound report would be the `saved_rev` they set.
- The native Reply's To line for M0 is assumed to equal round 3's `Pát B. (Sales)` at `pat.b@ZEPHYR.example`. I did
  not trace the From-to-To path.
- The three refusal codes are this row's choice among existing SDK codes. A reviewer may prefer others. The point
  the row fixes is that the three outcomes have distinct codes and the runner reads the code, not the text.
- `obs.handoff@1` byte-identity over Cc, Bcc and Reply-To is a stated check, not run. K9 still varies those lines,
  and its probe guests still see them, so the round 3 K9 guests stay caught on paper even though the real guest no
  longer receives those lines.
- The probe's NFC covers only the six composition pairs K14 uses. A guest using a full normaliser behaves the same on
  K14's witnesses (both forms of é and ë), but other characters are uncredited.
- Whether the compose window's To editor accepts every K12 and K14 line as typed is not run. The probe parses each
  line with a port of the pinned `parse_list` and `is_valid_email`.
- One writer. RB160 and RB161 are the real test.

## Round 3 · 13 December 2026, 21:19–21:35 UTC

**Opus High · writer P19c.** Closes [RB117](../RB117-ml-review.md) (correctness, `reject 8778da42bba353bd`) and keeps
every figure [RB118](../RB118-ml-review.md) (recomputation, `accept 8778da42bba353bd`) reproduced, under amended X70
and adopted X71. MailCraft source read at `d5f3bbfe5aca` (`../main/mailcraft`, committed 2026-12-13 17:28:06 UTC;
that checkout's HEAD is now `f6f51403b571`, not used) with `git --no-lazy-fetch show`, read-only. No build ran in an
app checkout. plugins-home at `f2fcac0`.

Files: [mailcraft.tsv](mailcraft.tsv) (the installed study with only MA119, line 84, changed),
[gates-mailcraft.tsv](gates-mailcraft.tsv) (MG1/ML-R1, MA119, hash **`e5b0461e3676b03e`**, reviews
`RB140-ml-review.md=correctness` and `RB141-ml-review.md=recomputation`, not yet written). Probe:
`~/.cache/p19c-1213/probe/src/main.rs`, SHA-256 `b62c86100cac818feb58e55491e81d9c64a7ed49c167429c6397664175e0d438`
(round 2's probe plus the new guests and K9 to K11). Output: `~/.cache/p19c-1213/run.txt`, SHA-256
`95b1f08db77b83e7699c4c841fa3f76217c707e1adedc2288f333e254ddab1d1`.

### Result

- **Yes, on paper.** The reference passes fixture F, K6, K7, the control, the new K9, K10 and K11, and all eight
  held draws. All 61 wrong implementations fail (47 from round 2, 14 new). The 14 new ones are RB117's seven
  passing guests, split where RB117 named two variants (10 guests), the hard counterexample, and three more
  recipient-line guests (measured).
- **The hard counterexample is defined and caught.** A To line with two or more addresses is the typed refusal
  `several`. `GMultiToSecond` reads To correctly but greets from the second address's card. It fails all 48 K9
  lookups with two or three To addresses. On To `pat.z@zephyr.example, pat.b@ZEPHYR.example` (K9 n = 48) the row
  wants `several` and the guest greets Pát Byrne (measured).
- **Each new enumeration is needed (measured).** Collapsing it, or removing its K9 levels, lets its own guest pass
  F, every other clause and all eight draws. K11 is the exception the tables below state: held draws 0 and 7 also
  catch its two guests, but only for this seed.
- **Nothing RB118 checked moved.** K6's text and 32 lookups, K7's witness, the frozen quote, the generator, the
  seed derivation, every draw line and all 19 file hashes are byte-identical to round 2 (measured: `diff` of the
  41 draw lines and of the 19 SHA-256 values, both empty). The base seed is now pinned in the row.

### What changed, finding by finding

| RB117 finding | Round 3 change in the row | Probe guest(s) | Caught by |
|---|---|---|---|
| (1) Cc fallback passes | Recipient policy: only the To line decides. Cc, Bcc and Reply-To never select a card or change a result. Scope is now `document.read(draft anchor and the To Cc Bcc and Reply-To lines)`, so the guest may see them and must ignore them. K9 crosses To shape with Cc, Bcc and Reply-To in full | `GCcFallback`, `GReplyToFallback`, `GBccFallback`, `GEmptyToUsesCc`, `GAllRecipientLines` | K9 |
| (2) Two To addresses undefined | No To address: `missing`. Two or more: new typed refusal `several`. K9 To shapes T, Z, none, T+Z, Z+T, T+A, Z+W+T | `GMultiToFirstMatch`, `GMultiToSecond` (hard counterexample) | K9 |
| (3) Duplicate always adjacent, different FN | K10 duplicate factor: none, or right after, after a filler card, before with a filler between, each with the target's FN or another FN | `GMergeSameFn`, `GAdjacentOnlyAmbiguity` | K10 |
| (4) Only whole-part case swap | K10 local-case factor: exact, first letter, the first letter after the dot, last letter, one letter each | `GFoldFirstLetterLocal` | K10 |
| (5) Name case and group tested on one property each | Matching policy: names match ignoring ASCII case and any property may carry a group (RFC 6350 §3.3). K10 has name case (upper, lower, first-upper) for FN, TITLE, ORG and EMAIL and a group factor for EMAIL, FN, TITLE and ORG | `GUpperOnlyNamesExceptTitle`, `GGroupOnlyOnEmail` | K10 |
| (6) K8 open 1 infeasible | K8 names the route: a fresh MailCraft on a byte copy of the mailbox file with its own settings folder (next section) | (paper) | K8 |
| (7) Fold next to a value space seed-dependent | K11 space witness S. The row now names base seed `0x19132026` and the draws report.md lists | `GTrimEndPhysical`, `GTrimStartContinuation` | K11 (and held draws 0 and 7) |
| (8) Minor: D6 start state | D6 is a reply to M0, saved once with Save Draft before case 6, one Drafts entry under its own Message-ID X6 | — | — |
| (8) Minor: native comparison | Column now says the row keeps local-part case where `Address::same_mailbox` ignores it (`address.rs:116-118`) | — | — |
| (8) Minor: LF and invalid To entries | Credited input has CRLF line ends. LF-only files and To entries that `Address::is_valid` rejects (`address.rs:124-150`) are uncredited | — | — |
| Kept: stale In-Reply-To unobservable | Named uncredited: no command at the pin changes an open draft's In-Reply-To. It is set at `compose.rs:846` and only copied at `1497` (reopen) and `2117` (save) (source, `git grep`) | — | — |

RB117's `UnicodeDomainFold` falls under the uncredited invalid-To-entry clause (RB117 already judged it probably
unreachable from a valid To line). I did not read `is_valid_email`.

### K8 route (finding 6)

MailCraft allows one process per mailbox file. A second start on the same file hands its arguments over and exits
(`apps/mailcraft/src/single_instance.rs:1-40`, `main.rs:1876-1892`). So open 1 cannot run on the live file while
the compose session stays open. The row now says:

1. Right after each save the runner copies the mailbox file byte for byte into a new folder.
2. It starts MailCraft with `--mailbox <copy>` (`main.rs:5`, `1879`). The lock is taken beside the named file
   (`single_instance.rs:10-14`, `226-232`), so the copy gets its own lock and the first window keeps the draft and
   its Undo and Redo history.
3. The settings folder comes from `XDG_CONFIG_HOME`, `HOME` on macOS or `APPDATA` on Windows
   (`crates/control-key/src/lib.rs:19-29`). The runner points it at a new folder that holds only a copy of the
   owner's `ui.json` (`main.rs:338-340`). That file holds `UiState` with `download_pictures` and
   `picture_senders` (`crates/ui-egui/src/lib.rs:1131`, `1262-1266`). The new folder has no `pictures` folder, so
   the picture cache is empty (`main.rs:348-357`).
4. Before open 1 the runner reads the copy's record under the generation's Message-ID with `obs.native_state@1`. An
   open whose record differs from the live generation is void. Open 2 and control P run in that same process.

Source-read only. I did not start two processes. That `ui.json` is read at start comes from `prefs_path` and its
callers (`main.rs:424`, `568`), which I did not trace in full (hypothesis for the load path).

### Recipient lines: K9 (full product)

One fixed file: `/picked/contacts.vcf` holding V1 of fixture F. T = `pat.b@ZEPHYR.example` (display name
`Pát B. (Sales)` when it is the first To entry), A = `ada.a@Acorn.Example`, Z = `pat.z@zephyr.example`,
W = `pat.w@zephyr.example`. No card holds Z or W. Lookup n = 12s + 4c + 2b + r.

| Axis | Levels |
|---|---|
| To shape s | 0 T · 1 Z · 2 none · 3 T, Z · 4 Z, T · 5 T, A · 6 Z, W, T |
| Cc c | 0 empty · 1 T · 2 A, T |
| Bcc b | 0 empty · 1 A |
| Reply-To r | 0 empty · 1 T |

Expected: s = 0 gives case 1's greeting for Pát Byrne (n 0 to 11). s = 1 and 2 give `missing` (n 12 to 35).
s = 3 to 6 give `several` (n 36 to 83). Cc, Bcc and Reply-To never change it. 7 × 3 × 2 × 2 = 84 lookups, every pair
crossed in full. The probe prints all 84 with their lines and results.

### Card file: K10 (strength-2 orthogonal array)

**Construction.** Rows r = 11i + j, i and j from 0 to 10. Column values v(c) = (i + c·j) mod 11 for c = 0 to 7. For
two columns c ≠ c', the pair (v(c), v(c')) fixes j (because (c − c')·j mod 11 is known and 11 is prime) and then i.
So every pair of column values occurs exactly once in the 121 rows: an orthogonal array OA(121, 8, 11, 2). Each
factor is a function of one column. A function of a column keeps every pair of its levels, so every level pair of
two factors in different columns occurs. Factors sharing a column are read from w = v mod 8 or v mod 6, and v from 0
to 7 (or 0 to 5) gives every combination inside that column.

| Column | Factor(s) and levels |
|---|---|
| v(0) | duplicate d: 0 none for v 0–4, else d = v − 4. d 1, 2 right after the target, 3, 4 after a filler card, 5, 6 before the target with the filler between. Even d: the duplicate's FN equals the target's |
| v(1) | local case: exact for v 0–7, 8 first letter, 9 the first letter after the dot, 10 last letter (one letter's case swapped) |
| v(2) mod 8 = w | bit 0 To domain `NX<r>.Example`, bit 1 mailbox EMAIL second, bit 2 group `g<r>.` on the mailbox EMAIL |
| v(3) mod 6 = w | FN name case w mod 3, FN group w div 3 |
| v(4) mod 6 | TITLE name case and group, the same way |
| v(5) mod 6 | ORG name case and group, the same way |
| v(6) mod 3 | EMAIL name case, on both EMAIL lines |
| v(7) mod 3 | To display name: target FN, `Dup<r> Two`, none |

Name case 0 writes `FN`, 1 `fn`, 2 `Fn` (likewise TITLE, ORG, EMAIL). The duplicate copies the target's
property-name spellings and groups. Card texts are in the row. Expected: a local case other than exact is
`missing` (33 rows), else d ≠ 0 is `ambiguous` (48 rows), else `Hello Tia<r> Moss, Rank<r> at Firm<r>` (40 rows).
Example: r = 8 (i = 0, j = 8) has v = 0, 8, 5, 2, 10, 7, 4, 1, so levels d 0, local first letter, domain case
different, mailbox first, grouped, `Fn` ungrouped, `title` grouped, `org` ungrouped, `email`, display `Dup8 Two`.
To `ana8.Bo@NX8.Example`, expected `missing`.

**Masking proof (measured, checkable).** A pair of levels counts only in a row where no third factor refuses
(local case not exact, or d ≠ 0 when the pair holds an FN, TITLE or ORG factor). Pairs of a refusing level with an
FN, TITLE or ORG factor are excluded, because no refusal reads those properties. The probe counts, for each of the
520 remaining level pairs over the 13 factors, the rows where the pair occurs unmasked. The least count is 1, so all
520 are covered by the 121 array rows. No supplementary rows were needed (`run.txt`: "K10 pairs uncovered by the 121
OA rows alone: []", "applicable level pairs 520, least unmasked occurrences 1").

### Space folds: K11

Card S, last in `/picked/cards.vcf`, To `sam.s@SPC.example`. Its bytes as the probe prints them:

```text
BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Sam Sea\r\nTITLE:a\r\n  b-c \r\n d-e \r\n  f-a\r\n\t b-c \r\n\td-e \r\n\t f-\r\nORG:Sea\r\n  Co \r\n\tLtd;Unit\r\nEMAIL;TYPE=work:sam.s@spc.example\r\nEND:VCARD\r\n
```

Each fold character (space, tab) sits right before a value space, right after one, and between two. Expected:
`Hello Sam Sea, a b-c d-e  f-a b-c d-e  f- at Sea Co Ltd` (two spaces between each e and f).

`/picked/cards.vcf` (121 groups then S): 34,365 bytes, SHA-256
`75523ab106e84a7d7438f8f9732a91fcec3e6ac00a50898274c3a68702cff5d6`.

### Axis table

Levels in **bold** are enumerated in a fixed case. Round 2's rows are unchanged and repeated here.

| Group | Axis | Levels | Closed by | Crossed with |
|---|---|---|---|---|
| Recipient lines | To shape | **T, Z, none, T+Z, Z+T, T+A, Z+W+T** | K9 | Cc, Bcc, Reply-To (full product) |
| Recipient lines | Cc | **empty, T, A+T** | K9 | the other three (full) |
| Recipient lines | Bcc | **empty, A** | K9 | the other three (full) |
| Recipient lines | Reply-To | **empty, T** | K9 | the other three (full) |
| Address | Local-part letter case | **every letter swapped** (K6), **first, after-dot, last letter** (K10) | K6, K10 | K6: other four address axes. K10: all 12 other K10 factors |
| Address | Domain case, EMAIL position, group on EMAIL | **two levels each** | K6, K10, draws | K6 full, K10 array |
| Address | Duplicate mailbox | **none, adjacent after, after a filler, before with a filler** × **same FN, other FN** (K10). K6: adjacent after, other FN | K6, K10 | K10 array |
| Address | To display name | **target FN, duplicate FN, none** | K10 | K10 array |
| Address | Display-name decoys | two decoys share the target's FN (F and every draw) | K1, draws | — |
| vCard names | Property-name case on FN, TITLE, ORG, EMAIL | **upper, lower, first-upper** each | K10 (plus F's `TiTlE`, `tItle`) | K10 array |
| vCard names | Group prefix on FN, TITLE, ORG | **none, `g<r>.`** each | K10 | K10 array |
| vCard text | Fold position by byte class, fold character, escape token, escape split | as round 2 | K7, K1, draws | fold character |
| vCard text | Fold next to a value space | **before, after, between two** | K11 | fold character (full) |
| Save path, history, reading | as round 2 | as round 2 | K1–K3, K8 | as round 2 |

**Pairs (X71 (b)).** Full product: K6's five axes, K9's four, K7's fold class and escape by fold character, K11's
space position by fold character, history by save path, generation by open. Strength-2 array with the measured
masking proof: K10's 13 factors. Factorised as in round 2: address axes by save path and history, text class by
Save Draft. **Uncredited:** pairs of a recipient-line level other than one To address with a K10 factor (K9 holds the
card file fixed, K10 holds one To address), every other pair, every fault needing three or more axes, more than one
address in Cc, Bcc or Reply-To beyond K9's levels, folds in FN, ORG or EMAIL beyond those written, vCard 2.1 and 3.0,
LF-only files, To entries `Address::is_valid` rejects, a stale In-Reply-To snapshot, multi-step history, and the
server-account save path.

### Probe (measured, 21:23–21:33 UTC)

Built with `TMPDIR=~/.cache/p19c-1213/tmp CARGO_TARGET_DIR=~/.cache/p19c-1213/target cargo build --release --offline
-j 3 --manifest-path ~/.cache/p19c-1213/probe/Cargo.toml` (edition 2024, no dependencies, no comments). Run:
`p19probe 0x19132026 ~/.cache/p19c-1213/draws` (about 26 s). The host model is paper (X70 (6)), as in round 2.

**New wrong implementations (all fail).** Counts are failing lookups. "Held" is how many of the eight held draws
alone catch it. K9, K10 and K11 are fixed and run in every run, so each of these fails every run under any seed.

| Wrong implementation | RB117 | Fails | Held |
|---|---|---|---|
| `GCcFallback`: To misses, so take the first Cc address with a card | (1) | K9 n 16–23, 28–35 (16) | 0/8 |
| `GEmptyToUsesCc`: Cc only when To is empty | (1) | K9 n 28–35 (8) | 0/8 |
| `GReplyToFallback`: To misses, so take Reply-To | (1) | K9 (12) | 0/8 |
| `GBccFallback`: To misses, so take Bcc | (1) | K9 (12) | 0/8 |
| `GAllRecipientLines`: first address on any line with a card | (1) | K9 (70) | 0/8 |
| `GMultiToFirstMatch`: first To address with a card | (2) | K9 n 36–83 (48) | 0/8 |
| `GMultiToSecond`: the second To address (hard counterexample) | brief | K9 n 36–83 (48) | 0/8 |
| `GMergeSameFn`: duplicates with one FN are one person | (3a) | K10 (24, every same-FN duplicate row) | 0/8 |
| `GAdjacentOnlyAmbiguity`: `ambiguous` only for adjacent cards | (3b) | K10 (32, every filler row) | 0/8 |
| `GFoldFirstLetterLocal`: first local letter ignores case | (4) | K10 (11, every first-letter row) | 0/8 |
| `GUpperOnlyNamesExceptTitle` | (5a) | K10 (67) | 0/8 |
| `GGroupOnlyOnEmail` | (5b) | K10 (35) | 0/8 |
| `GTrimEndPhysical`: trims trailing WSP of each physical line before unfolding | (7a) | K11 | 1/8 (draw 0) |
| `GTrimStartContinuation`: strips every leading WSP of a continuation | (7b) | K11 | 1/8 (draw 7) |

All 47 round-2 wrong implementations still fail. The reference fails nothing on F, K6 to K11, the control and 8 of
8 draws, with and without the stale prime. Round 2's K6 guests (`GFoldLocal`, `GFirstEmailOnly`, `GDupFirst`,
`GDupNameFallback`, `GIgnoresGroup`) now fail K6 and K10.

**Clause ablation (measured).** Removing one clause, the wrong implementations that then pass F and all 8 draws:
K1 `ANoDirty`. K2 `AUndoNoDirty`, `ARedoNoDirty`. K3 `AKeepsPriorTo`, `AManualStalePlain`, `AManualHistoryStale`.
K4 none. K5 `GLeaksQuote`. **K6 none: K10 now also catches its five guests.** K7 `GTitleSemicolonKept`,
`GNoUpperN`, `GSplitEscape`. K8 `RSecondOpenFetch`, `RNoFetchAtAll`. K9 `GCcFallback`, `GReplyToFallback`,
`GAllRecipientLines`, `GMultiToFirstMatch`, `GMultiToSecond`, `GBccFallback`, `GEmptyToUsesCc`. K10
`GMergeSameFn`, `GAdjacentOnlyAmbiguity`, `GFoldFirstLetterLocal`, `GUpperOnlyNamesExceptTitle`,
`GGroupOnlyOnEmail`. K11 none on the held seed (draws 0 and 7 catch both trims).

**Enumeration ablation, K9 (lookups with the level removed).**

| Removed | Escaping |
|---|---|
| To shapes 3–6 (two or three addresses) | `GMultiToFirstMatch`, `GMultiToSecond` |
| To shape 2 (none) | `GEmptyToUsesCc` |
| Cc levels 1 and 2 | `GCcFallback`, `GEmptyToUsesCc` |
| Bcc level 1 | `GBccFallback` |
| Reply-To level 1 | `GReplyToFallback` |

**Enumeration ablation, K10 (rows kept, the named levels rewritten, expectations recomputed).** Watched: the five
K10 guests plus `GFoldLocal`, `GIgnoresGroup`, `GPropCase`.

| Collapsed | Escaping |
|---|---|
| Duplicate FN equal → other FN (d 2, 4, 6 → 1, 3, 5) | `GMergeSameFn` |
| Duplicate with a filler → adjacent after (d 3, 5 → 1, 4, 6 → 2) | `GAdjacentOnlyAmbiguity` |
| Partial local case → exact | `GFoldFirstLetterLocal` |
| Name case → upper on FN, TITLE, ORG, EMAIL | `GUpperOnlyNamesExceptTitle` |
| Group on FN, TITLE, ORG → none | `GGroupOnlyOnEmail` |

Dropping whole rows instead is weaker evidence, because a dropped row can also hold another guest's catching level
(dropping every row with any name case other than upper also lets `GFoldFirstLetterLocal` through). So the
collapsed table is the claim.

**K11 ablation.** Without K11 the two trims are caught only by the draws. Over 200 independent eight-draw groups
(base seed XOR `0xa5a5000000000000 + t`, draws only) `GTrimEndPhysical` passes 69 and `GTrimStartContinuation`
passes 62 (about 0.33, RB117 measured 32 and 33 of 100). With K11 both fail every run.

### Replay material

Unchanged from round 2 and repeated here so this section stands alone. The probe writes every file below with
`p19probe 0x19132026 <dir>`. `sha256sum` of the 19 round-2 files matches round 2 exactly, and the new
`cards.vcf` is listed above (measured).

**Generator.** SplitMix64. State `s`, one step: `s += 0x9e3779b97f4a7c15`, `z = s`,
`z = (z ^ z>>30) * 0xbf58476d1ce4e5b9`, `z = (z ^ z>>27) * 0x94d049bb133111eb`, output `z ^ z>>31` (wrapping 64-bit
arithmetic). `below(n)` = output mod n. `word(n)` = n letters, each `'a' + below(26)`. `pick(list)` =
`list[below(len)]`. `NON_ASCII` = á é ø ß Ж 中 — ñ (in that order). `ASTRAL` = 😀 𝔘 🜁.

**Seed derivation.** The base seed is `0x19132026`. Draw seed i is output i (0–7) of a SplitMix64 started at the
base seed. Each draw starts its own SplitMix64 at its draw seed.

**Calls in order, per draw.**

1. `given = "Pat" + word(2)`, `family = word(5)`.
2. `email_b = word(3) + ".b@" + word(6) + ".example"`, `email_a = word(3) + ".a@" + word(6) + ".example"`.
3. Target B: `host = word(5)`, `path = word(4)`, then title = `word(3) + pick(NON_ASCII) + " <img
   src=\"https://" + host + ".example/" + path + ".png\"> " + word(4) + " & \"" + word(3) + "\" '" + word(2) + "' >
   a\nb, " + word(6) + LF + word(5)` (here `\n` is a literal backslash and n, LF is a newline), arguments drawn left to
   right. Then FN = `given + " " + family + pick(NON_ASCII) + pick(ASTRAL)`, company = `word(4) + pick(NON_ASCII) +
   ", " + word(3) + " Ltd; " + word(2)`, unit = `word(5)`, EMAIL `email_b`.
4. Stale target B0: step 3 again with the same given, family and EMAIL.
5. `a_name = word(4) + " " + word(5)`. Card A: title = `word(5) + " <img src=\"https://" + word(5) +
   ".example/a.png\" width=\"40\"> " + word(4)`, company = `word(6)`, unit = `word(3)`, EMAIL `email_a`.
6. Decoy before: EMAIL `word(3) + ".x@" + word(6) + ".example"`, then card A's recipe with B's FN. Decoy after: the
   same with `.y@`.
7. File V0: cards [decoy before, B0, decoy after], A inserted at index `below(4)`, then serialised. File V1: the same
   with B and a fresh `below(4)`.
8. `to_b` = `email_b` with its domain's letters mixed: `forced = letters[below(count)]` over the indices of the
   domain's lowercase letters, then for each letter in order uppercase it if it is the forced one, else if
   `below(2) == 0` (no draw for the forced letter). `to_a` the same for `email_a`.
9. `absent = word(3) + ".z@" + word(6) + ".example"`. The To display name is `given + " B. (Sales)"`, and the
   quote's original text is `"Pat wrote: order for Hello and " + that name`.

**Serialisation.** Per card, lines in order: `BEGIN:VCARD`, `VERSION:4.0`, `FN:`, the title line, `ORG:` company
`;` unit, one `EMAIL;TYPE=work:` line, `END:VCARD`. Values are escaped backslash → `\\`, comma → `\,`, U+003B →
`\;`, newline → `\n`. The target's title line is named `["Title","tItle","title","TiTlE"][below(4)]` with parameters
`;ALTID="r:N";LANGUAGE=en`, where N = `below(9)` is drawn right after the name. Every other title line is `TITLE` without parameters. Each line is folded
by this rule. For the target title only, first list the byte offsets `i + 1` of every character longer than one
byte whose start `i` is past 12, and force a cut at entry `min(below(max(len,1)), len-1)`. Then, from `start = 0`,
with room 75 on the first physical line and 74 after: if the next forced cut is within `start + room`, cut there.
Else if the rest fits, take it all. Else cut at `start + 20 + below(room - 20)` octets. Each continuation starts
with CRLF and a tab if (target title and no tab used yet), else a tab if `below(3) == 0`, else a space. Every line
ends with CRLF.

**Admission.** None. Every draw is admitted, because every constraint is built in. The runner replays recorded
values, not the seed alone.

**Fixture F.** F's files use the same serialiser with a SplitMix64 started at `0x0119`, cards in the order of the
row. V1's target title line is `TiTlE;ALTID="r:1";LANGUAGE=en:` with tab folds at unfolded offsets 30 and 96. V0's is
`tItle;ALTID="r:2";LANGUAGE=en:` with one tab fold at offset 35, inside ✓. SHA-256: V0
`615df6a5e6c9769f83cbfd70fefb4dd285c63f9882e703a57c7f4b6f9ce0ee2c`, V1
`986dc05ce7f8e6fb3e5ce23b6dd13decadab665de4954488017650d1cd6b30d7`. `/picked/matrix.vcf` (K6 and K7, 7,276
bytes): `85c0e204e08831f0c86438a5218571f84697082367a077316ed0043404c828f8`. Card W's bytes, as the probe prints them:

```text
BEGIN:VCARD\r\nVERSION:4.0\r\nFN:W\xC3\r\n\t\xA9n \xC3\x98y\r\nTITLE:\xC3\r\n \xBC-\xE4\r\n \xB8\xAD-\xF0\r\n \x9F\x98\x80-a\r\n b-\\\r\n \\-\\\r\n n-\\\r\n N-\\\r\n ,-\\\r\n ;-\xC3\r\n\t\xBC-\xE4\r\n\t\xB8\xAD-\xF0\r\n\t\x9F\x98\x80-a\r\n\tb-\\\r\n\t\\-\\\r\n\tn-\\\r\n\tN-\\\r\n\t,-\\\r\n\t;-\r\nORG:W\\\r\n ,x\\\r\n\t;y;Unit\r\nEMAIL;TYPE=work:wen.w@wit.example\r\nEND:VCARD\r\n
```

K6's 32 lookups follow the rule in the row. Three of them: k = 0, To `Lee0.Q@mx0.example`, name `Tess0 Lund`, expects
`Tess0 Lund, Role0 at Co0`. k = 30, To `Lee30.Q@MX30.Example`, name `Dup30 Two`, expects `ambiguous`. k = 31, To
`lEE31.q@MX31.Example`, expects `missing`.

**Every drawn value.** Printed by the probe. Strings in double quotes are in Rust debug form: `\"` is a quote, `\\`
one backslash, `\n` a newline. Fold lists give, per folded line, the byte offset in the unfolded line where each
continuation starts, with S for a space fold and T for a tab fold. "card A at index n" is the `below(4)` of step 7.

```text
draw seeds 0xfdd94e74aebb26e5 0xe6a51aacca7e9fc8 0xd1d4dec504aa0e9c 0x201170d9bd185494 0x4c0bb386b9c0e940 0x541c38b36dde34cf 0xbc7c58be36e909b4 0x9e47f91a509fe28b
draw 0: seed=0xfdd94e74aebb26e5 | fn_b=Patai gafiné😀 | title_b="hluß <img src=\"https://dllyf.example/gejz.png\"> hcle & \"aew\" 'st' > a\\nb, hybumr\nvjskt" | company_b=ugjoß, faz Ltd; ui | unit_b=sudeq | email_b=odf.b@egsthe.example | title_b0="tohø <img src=\"https://kggfk.example/oasr.png\"> kvyf & \"xhu\" 'ly' > a\\nb, krykku\nycvgz" | fn_b0=Patai gafin中🜁 | company_b0=weqgø, eoz Ltd; mu | fn_a=rhtk ugbkd | title_a="okarj <img src=\"https://ftxhh.example/a.png\" width=\"40\"> kocd" | company_a=qipeyt | unit_a=nst | email_a=bjx.a@xyiasf.example | decoy_before=rby.x@ibjbum.example title="nnvxq <img src=\"https://ajwon.example/a.png\" width=\"40\"> vtqt" company=chxmza unit=jvz | decoy_after=pan.y@pnusiy.example title="behpn <img src=\"https://kwapd.example/a.png\" width=\"40\"> ihim" company=kqvytv unit=try | to_b=odf.b@EGstHE.ExaMple | to_b_name=Patai B. (Sales) | to_a=bjx.a@XYIASF.ExAMPlE | absent=tap.z@srnniq.example | V0: card A at index 1 of 0..3; V1: card A at index 3 of 0..3 | v0_len=798 v1_len=797
draw 0: V0 folds: Title@[34T,64S]
draw 0: V1 folds: title@[34T,84S]
draw 0: expect_b="Patai gafiné😀, hluß <img src=\"https://dllyf.example/gejz.png\"> hcle & \"aew\" 'st' > a\\nb, hybumr vjskt at ugjoß, faz Ltd; ui"
draw 0: expect_a="rhtk ugbkd, okarj <img src=\"https://ftxhh.example/a.png\" width=\"40\"> kocd at qipeyt"
draw 1: seed=0xe6a51aacca7e9fc8 | fn_b=Patyq vcvgbß😀 | title_b="zwyñ <img src=\"https://tjvdb.example/upkx.png\"> krvm & \"fgs\" 'xq' > a\\nb, snvgab\nngyvo" | company_b=iutd—, hfe Ltd; ue | unit_b=ucmbx | email_b=ukl.b@pjvqyp.example | title_b0="wpfß <img src=\"https://dgufx.example/joto.png\"> qasc & \"ooz\" 'tt' > a\\nb, ucivok\nefshk" | fn_b0=Patyq vcvgb—𝔘 | company_b0=wffaá, vcc Ltd; th | fn_a=ickp zzmuh | title_a="iaytd <img src=\"https://nayoj.example/a.png\" width=\"40\"> hvfv" | company_a=odywvr | unit_a=zox | email_a=brt.a@llpxbh.example | decoy_before=nve.x@umdsgh.example title="slbxf <img src=\"https://dvawm.example/a.png\" width=\"40\"> bvbq" company=niakhb unit=ums | decoy_after=bal.y@jdhtbf.example title="qjirz <img src=\"https://affhn.example/a.png\" width=\"40\"> bjvx" company=milxxm unit=oax | to_b=ukl.b@PjVqyp.ExAMPLe | to_b_name=Patyq B. (Sales) | to_a=brt.a@LlpxBH.eXAMPlE | absent=saw.z@jdnkim.example | V0: card A at index 3 of 0..3; V1: card A at index 0 of 0..3 | v0_len=798 v1_len=798
draw 1: V0 folds: TiTlE@[34T,82T]
draw 1: V1 folds: TiTlE@[34T,58T]
draw 1: expect_b="Patyq vcvgbß😀, zwyñ <img src=\"https://tjvdb.example/upkx.png\"> krvm & \"fgs\" 'xq' > a\\nb, snvgab ngyvo at iutd—, hfe Ltd; ue"
draw 1: expect_a="ickp zzmuh, iaytd <img src=\"https://nayoj.example/a.png\" width=\"40\"> hvfv at odywvr"
draw 2: seed=0xd1d4dec504aa0e9c | fn_b=Patsy dkczré😀 | title_b="fhrø <img src=\"https://honzr.example/cqol.png\"> xmwv & \"yjw\" 'ft' > a\\nb, vgrmfv\nbwemv" | company_b=zesdЖ, jno Ltd; xp | unit_b=fpdxd | email_b=sbg.b@exjzvd.example | title_b0="epcá <img src=\"https://mlgig.example/uzwl.png\"> athh & \"dzj\" 'eg' > a\\nb, qpdsms\niewub" | fn_b0=Patsy dkczr—😀 | company_b0=sbbw—, zhu Ltd; nj | fn_a=ngtf rikfz | title_a="vankl <img src=\"https://aiscb.example/a.png\" width=\"40\"> gnut" | company_a=broeqx | unit_a=mbg | email_a=jhk.a@ilhlpg.example | decoy_before=ezx.x@tqxgca.example title="equmr <img src=\"https://nydwg.example/a.png\" width=\"40\"> utle" company=yhyzuz unit=hek | decoy_after=vcl.y@jrxlmb.example title="xnnme <img src=\"https://xitel.example/a.png\" width=\"40\"> xrkr" company=rkoayt unit=zzd | to_b=sbg.b@exjZVd.eXAmPle | to_b_name=Patsy B. (Sales) | to_a=jhk.a@IlHlpG.eXamPLE | absent=evx.z@siszeg.example | V0: card A at index 1 of 0..3; V1: card A at index 0 of 0..3 | v0_len=799 v1_len=797
draw 2: V0 folds: TiTlE@[34T,66T]
draw 2: V1 folds: Title@[34T,102S]
draw 2: expect_b="Patsy dkczré😀, fhrø <img src=\"https://honzr.example/cqol.png\"> xmwv & \"yjw\" 'ft' > a\\nb, vgrmfv bwemv at zesdЖ, jno Ltd; xp"
draw 2: expect_a="ngtf rikfz, vankl <img src=\"https://aiscb.example/a.png\" width=\"40\"> gnut at broeqx"
draw 3: seed=0x201170d9bd185494 | fn_b=Patms iumqsá𝔘 | title_b="cwré <img src=\"https://jtscp.example/vmkt.png\"> sres & \"ypn\" 'id' > a\\nb, zgemej\nyrbbn" | company_b=qlkpñ, oiu Ltd; er | unit_b=havet | email_b=ybm.b@svfcuj.example | title_b0="hlxñ <img src=\"https://auuwz.example/lxul.png\"> czbc & \"jsz\" 'yd' > a\\nb, bruswm\nibmkt" | fn_b0=Patms iumqsЖ𝔘 | company_b0=rrblЖ, zky Ltd; tc | fn_a=orrg xapkf | title_a="uwlue <img src=\"https://wylwb.example/a.png\" width=\"40\"> ptiw" | company_a=ypddba | unit_a=hex | email_a=ejp.a@dqcrsk.example | decoy_before=yfp.x@jhgkev.example title="uyrsj <img src=\"https://tvpiw.example/a.png\" width=\"40\"> rfbm" company=atyxgy unit=okd | decoy_after=jsh.y@oxsrjr.example title="jcdmn <img src=\"https://auwjk.example/a.png\" width=\"40\"> mykp" company=bekebv unit=kta | to_b=ybm.b@sVfcuj.ExamplE | to_b_name=Patms B. (Sales) | to_a=ejp.a@DQcrSk.EXAmPLe | absent=cbv.z@qokpid.example | V0: card A at index 2 of 0..3; V1: card A at index 0 of 0..3 | v0_len=797 v1_len=797
draw 3: V0 folds: tItle@[34T,105S]
draw 3: V1 folds: TiTlE@[34T,94T]
draw 3: expect_b="Patms iumqsá𝔘, cwré <img src=\"https://jtscp.example/vmkt.png\"> sres & \"ypn\" 'id' > a\\nb, zgemej yrbbn at qlkpñ, oiu Ltd; er"
draw 3: expect_a="orrg xapkf, uwlue <img src=\"https://wylwb.example/a.png\" width=\"40\"> ptiw at ypddba"
draw 4: seed=0x4c0bb386b9c0e940 | fn_b=Patqi oaalm—𝔘 | title_b="fedá <img src=\"https://jekqi.example/yhkk.png\"> mjjx & \"din\" 'vv' > a\\nb, nijaxi\nfugpz" | company_b=ktge—, jmz Ltd; pd | unit_b=xqvyd | email_b=drs.b@rdbskz.example | title_b0="ype— <img src=\"https://txiar.example/qrto.png\"> yxyd & \"top\" 'ac' > a\\nb, ligmvs\njuwjc" | fn_b0=Patqi oaalm中𝔘 | company_b0=oieg中, qac Ltd; uz | fn_a=bpdl lnpiw | title_a="gilqn <img src=\"https://dgtdg.example/a.png\" width=\"40\"> mmyf" | company_a=cvsxdk | unit_a=sgl | email_a=oij.a@iwmmij.example | decoy_before=lgs.x@xxhwlg.example title="ncggp <img src=\"https://cnbad.example/a.png\" width=\"40\"> kgxu" company=alhlpp unit=isn | decoy_after=wme.y@oiprrq.example title="ebzcp <img src=\"https://fztft.example/a.png\" width=\"40\"> reee" company=wxluqx unit=ohx | to_b=drs.b@RdBsKz.exAmpLe | to_b_name=Patqi B. (Sales) | to_a=oij.a@iwMMIJ.ExamPLE | absent=glt.z@bsgtab.example | V0: card A at index 0 of 0..3; V1: card A at index 2 of 0..3 | v0_len=802 v1_len=801
draw 4: V0 folds: Title@[34T,74S]
draw 4: V1 folds: TiTlE@[34T,72S]
draw 4: expect_b="Patqi oaalm—𝔘, fedá <img src=\"https://jekqi.example/yhkk.png\"> mjjx & \"din\" 'vv' > a\\nb, nijaxi fugpz at ktge—, jmz Ltd; pd"
draw 4: expect_a="bpdl lnpiw, gilqn <img src=\"https://dgtdg.example/a.png\" width=\"40\"> mmyf at cvsxdk"
draw 5: seed=0x541c38b36dde34cf | fn_b=Patkz gmjux中𝔘 | title_b="shká <img src=\"https://xgzgb.example/xfeh.png\"> dpnx & \"uzh\" 'ee' > a\\nb, lsvehs\nymzar" | company_b=uqmm—, hft Ltd; ia | unit_b=lbryy | email_b=qgl.b@ssxdvx.example | title_b0="wnqЖ <img src=\"https://unjju.example/iyay.png\"> mwvj & \"piv\" 'tv' > a\\nb, bizlrp\nolhak" | fn_b0=Patkz gmjuxø🜁 | company_b0=vwzbé, hfy Ltd; vg | fn_a=rmyx amwwx | title_a="nygku <img src=\"https://rdhtu.example/a.png\" width=\"40\"> yqbv" | company_a=uuiikh | unit_a=fyy | email_a=pjg.a@sqqszq.example | decoy_before=bch.x@cntvop.example title="bkcpx <img src=\"https://wrziu.example/a.png\" width=\"40\"> jjlj" company=ilkbha unit=zxm | decoy_after=nyk.y@mnoqiv.example title="jjdbt <img src=\"https://ikajh.example/a.png\" width=\"40\"> hxnl" company=jomhdp unit=cqw | to_b=qgl.b@ssXDVX.ExAMplE | to_b_name=Patkz B. (Sales) | to_a=pjg.a@SqQSZq.EXample | absent=ufc.z@tiubui.example | V0: card A at index 0 of 0..3; V1: card A at index 2 of 0..3 | v0_len=799 v1_len=801
draw 5: V0 folds: tItle@[34T,91S]
draw 5: V1 folds: title@[34T,89S]
draw 5: expect_b="Patkz gmjux中𝔘, shká <img src=\"https://xgzgb.example/xfeh.png\"> dpnx & \"uzh\" 'ee' > a\\nb, lsvehs ymzar at uqmm—, hft Ltd; ia"
draw 5: expect_a="rmyx amwwx, nygku <img src=\"https://rdhtu.example/a.png\" width=\"40\"> yqbv at uuiikh"
draw 6: seed=0xbc7c58be36e909b4 | fn_b=Patkc gciovЖ𝔘 | title_b="lveé <img src=\"https://jqycq.example/osqu.png\"> sklj & \"jeg\" 'fy' > a\\nb, hbfydx\notagj" | company_b=drzk—, oxl Ltd; sd | unit_b=wyygj | email_b=jvu.b@chqjly.example | title_b0="efcñ <img src=\"https://oyxoz.example/xjli.png\"> vblm & \"niy\" 'lp' > a\\nb, pbdtqa\nlvefq" | fn_b0=Patkc gciovñ🜁 | company_b0=jkwné, dqy Ltd; mb | fn_a=iewp cswjq | title_a="sfrfz <img src=\"https://utdpy.example/a.png\" width=\"40\"> egnj" | company_a=rtssnm | unit_a=zdb | email_a=szb.a@bqtzvt.example | decoy_before=jmf.x@woqesp.example title="fzdtw <img src=\"https://metxq.example/a.png\" width=\"40\"> hlzu" company=zkcnrq unit=qmd | decoy_after=uls.y@qbokci.example title="gohkk <img src=\"https://mczqy.example/a.png\" width=\"40\"> dukt" company=vcppat unit=ybx | to_b=jvu.b@ChQjly.EXaMpLe | to_b_name=Patkc B. (Sales) | to_a=szb.a@BqTZVt.EXAmPlE | absent=vxk.z@yxgbeg.example | V0: card A at index 2 of 0..3; V1: card A at index 1 of 0..3 | v0_len=797 v1_len=798
draw 6: V0 folds: Title@[34T,79S]
draw 6: V1 folds: tItle@[34T,93S]
draw 6: expect_b="Patkc gciovЖ𝔘, lveé <img src=\"https://jqycq.example/osqu.png\"> sklj & \"jeg\" 'fy' > a\\nb, hbfydx otagj at drzk—, oxl Ltd; sd"
draw 6: expect_a="iewp cswjq, sfrfz <img src=\"https://utdpy.example/a.png\" width=\"40\"> egnj at rtssnm"
draw 7: seed=0x9e47f91a509fe28b | fn_b=Patrh nkkifЖ🜁 | title_b="gxi— <img src=\"https://xdrzm.example/gmau.png\"> cmlp & \"yqo\" 'ci' > a\\nb, swujgn\nbrrdb" | company_b=rfyañ, ipy Ltd; vw | unit_b=aakwz | email_b=dyp.b@gjvfsn.example | title_b0="rrhé <img src=\"https://riipq.example/ziut.png\"> ekju & \"xgf\" 'jc' > a\\nb, qdjxar\nftzyw" | fn_b0=Patrh nkkifñ𝔘 | company_b0=dizl中, qjx Ltd; ll | fn_a=onup tuxxp | title_a="hwwwo <img src=\"https://kwhra.example/a.png\" width=\"40\"> pyir" | company_a=iiwgco | unit_a=cfg | email_a=wqt.a@ozuryk.example | decoy_before=hee.x@iwshly.example title="zsebq <img src=\"https://yevcp.example/a.png\" width=\"40\"> kpbf" company=mfvuun unit=uuj | decoy_after=ybv.y@rlsomw.example title="hcswl <img src=\"https://obxxs.example/a.png\" width=\"40\"> cuqd" company=usrrei unit=ske | to_b=dyp.b@gjvFSn.eXAmPlE | to_b_name=Patrh B. (Sales) | to_a=wqt.a@OZURyK.ExampLE | absent=okb.z@vscmcs.example | V0: card A at index 0 of 0..3; V1: card A at index 0 of 0..3 | v0_len=798 v1_len=798
draw 7: V0 folds: title@[34T,91S]
draw 7: V1 folds: title@[34T,97T]
draw 7: expect_b="Patrh nkkifЖ🜁, gxi— <img src=\"https://xdrzm.example/gmau.png\"> cmlp & \"yqo\" 'ci' > a\\nb, swujgn brrdb at rfyañ, ipy Ltd; vw"
draw 7: expect_a="onup tuxxp, hwwwo <img src=\"https://kwhra.example/a.png\" width=\"40\"> pyir at iiwgco"
draws only, without K6 and K7 (eight-draw groups passed out of 200; base seed xor (0xa5a5000000000000 + t)):
```

SHA-256 of each draw's files, in the order V0, V1:

```text
draw 0  eecedecbf6afc609def57b942b8996350dcb599ccd29e137a19716c0988bb3b2  670092c04994472f63ace1e65fb679bf6ccc67126f0b60f36be842e57a67dddc
draw 1  3266c2a6d231d23c3f1f3766ff3276743907fe4c2fef9ea40ce1fde996f1e675  369095e4929160a434580ab9b6f72771c322d285e03633ed6e2e95a4f6fbe267
draw 2  71828ab3f616e9a4651981e30009baae14b804a325684cc0a5c2bd3115702dbd  7970d203157fed157702bfd2d9ac9a10a5ec05ccd5a3917313572022b675ba08
draw 3  1c571223bd297f692330519f3265c444f117a3c2b85d9203a4cfe4b2f6f65587  e05286749a4ff63dc37d06ca25e860cbf6e8a9cd25cac530892c767c9b9e1ec6
draw 4  9c7597cefeb4eb1b73f8abc6dc72dd937d268eaf526329a586a6ee38b96510ba  cbb15b27f272d020aafa8f8bff8bd9adc2cfda09d6b91494b284456f14ca52cb
draw 5  52a167f5955d767d7ae8abcee544679f8dfc7643483edaa65d2ccae7735bb516  205b88607a492fded1d1feff05af879fca4c281a3d25565498e7603ed6668357
draw 6  ad338d0e1fd6e6ede70bb47f07ea7eadf77a0c3a8cb6dc261555fdff2f212e4e  ffe864508e270f3fda6054e03188165b2e0f6f5f752bc54c03e62d830c2abcb5
draw 7  6aac2c3b8dd1ec53e951325c269ee660adfc1321449464417797b554eb32ea98  5cfafc6414d6dc049af40cf9a023d637324e7a3c9db5fd48e63aa10f2fbf73ec
```

Replay check: running the probe with `0x19132026 <dir>` writes these files, and `sha256sum` reproduced every hash
above (measured).

K10 and K11 replay from the row text and the construction above alone. K9's 84 lookups replay from the K9 table.

### Validation (measured, 21:31–21:33 UTC)

On a scratch copy at `~/.cache/p19c-1213/scratch/plan/` (installed `joins/` and `gates/` copied, then this study and
manifest installed). Commands run from `plugins-home` with `tools/xtask/target/debug/xtask`:

- `joins docs docs/system/plan/joins` (installed) exits 0. `joins docs <scratch>/joins` exits 0, and its report
  differs from the installed one only in MA-03's case count (7 → 8), because MA119 lists seam MA-03, as in rounds 1
  and 2.
- Without the manifest, `joins` exits 1: "converted rows need a gate manifest naming them".
- `seams <scratch>/joins ..` gives `seams 780 verified`.
- `joins docs --gates mailcraft <scratch>/joins` exits 1 with no reviews (RB140 and RB141 missing). With two
  stand-ins whose only line is `Verdict MA119: accept e5b0461e3676b03e` it exits 0 and prints `MG1/ML-R1 1`. With
  RB141's stand-in naming round 2's hash `8778da42bba353bd` it exits 1. The stand-ins were deleted.
- `joins docs --hash mailcraft MA119 docs/system/plan/work/P19-mailcraft-gates` prints `e5b0461e3676b03e`.
- `mailcraft.tsv` here differs from the installed study only on line 84 (MA119). The validator splits the
  acceptance into 11 `case:` clauses, one `held:` and the `null:` (cases 1 to 8 keep their round-2 numbers, and K9,
  K10 and K11 are cases 9, 10 and 11, after case 8, so "case 8's two opens" still means K8).

### Not verified (hypothesis)

- The host, writer and reader are still a paper model. The K8 copy route is read from source, not run: I did not
  start a second MailCraft on a copy, and I did not trace that `ui.json` is loaded at start beyond `prefs_path`.
- Whether the native Cc, Bcc and Reply-To editors accept every K9 level as written (for example T in both To and
  Cc) is not run. Reply All can produce To and Cc together (`compose.rs:785-798`), and Direct Replies To parses a
  list (`compose.rs:1262-1279`), but the compose window's own editors were not read.
- K10's masking rule is mine. It counts a refusing third factor as masking and excludes pairs of a refusing level
  with an FN, TITLE or ORG factor. A guest whose fault appears only on a refusal row that also reads a content
  property is outside that rule.
- `Address::parse_list` and `is_valid_email` are not run or read in full. The probe splits the To line on commas.
- RFC 5321 §2.4 and RFC 6350 §§3.2–3.4 are cited from RB97 and RB98's reads (13 December 2026). I did not reopen them.
- One writer. RB140 and RB141 are the real test.

## Round 2 · 13 December 2026, 20:46–21:04 UTC

**Opus High · writer P19b.** Closes [RB97](../RB97-ml-review.md) and [RB98](../RB98-ml-review.md), both
`reject 2d67a8c3656d6a78`, under amended X70 and adopted X71. MailCraft source read at `d5f3bbfe5aca`
(`../main/mailcraft`, committed 2026-12-13 17:28:06 UTC) with `git --no-lazy-fetch show`, read-only. No build ran
in an app checkout.

Files: [mailcraft.tsv](mailcraft.tsv) (the installed study with only MA119 changed),
[gates-mailcraft.tsv](gates-mailcraft.tsv) (MG1/ML-R1, MA119, hash **`8778da42bba353bd`**, reviews RB117 and RB118,
not yet written). Probe: `~/.cache/p19b-1213/probe/src/main.rs`, SHA-256
`0b6c71a1f082084298ba3a9bb95f7ff4936a2068d56c65b34e8fed66936275ee`. Output: `~/.cache/p19b-1213/run.txt`, SHA-256
`1e4957348ba3305f25566019ca89c62aad570ca5d22dba491bdc90381e3641ee`.

### Result

- **Yes, on paper.** The reference passes fixture F, the address matrix, the text witness, the control and all
  eight held draws. All 47 wrong implementations fail (31 from round 1, 16 new). That includes all three RB97
  deciding faults, all six RB97 unstated-axis faults, RB97's Message-ID minting fault and RB98's pinned reader.
- **Each new enumeration is needed (measured).** Removing it lets its own fault pass F and all eight draws. The
  ablation tables below list them. Two enumerations overlap with other checks, and I say so there.
- **The checks both reviews confirmed are kept.** The escaped markup-like title (RB98's whole-HTML bytes), the
  writer comparison with independent inputs (RB97), the stale prime, the decoys and the drawn folds are all still
  in the row. The draws are round 1's draws: the generator and base seed did not change.
- **Two rule facts changed the row.** The compose body's history is `compose.undo` and `compose.redo`, not
  `edit.undo` and `edit.redo` (see the X71 section). And the validator splits the acceptance on every U+003B, so a
  literal semicolon in the row is written `U+003B`, as round 1 did.

### What changed, finding by finding

| Finding | Round 2 change in the row | Probe fault | Caught by |
|---|---|---|---|
| RB97 (1): Save Draft keeps the earlier To | Every save compares To as the ordered list `Address::parse_list` gives for the live To line (`compose.rs:2091, 2120`). The reopen compares the To line (`compose.rs:1472`) | `AKeepsPriorTo` | G4, G5, G6 To, reopen To |
| RB97 (2): Save Draft keeps the pre-insertion text part | Every save, timer or Save Draft, compares the text part as the record's UTF-8 string | `AManualStalePlain` | G4 text |
| RB97 (3): fetch on a second open of one generation | K8: every saved generation opened twice (fresh process, then same process), with a positive control | `RSecondOpenFetch`, `RNoFetchAtAll` | open 2 of G1, G3, G4, G6, control P |
| RB97 oracle: K1 took the quote after the guest ran | The expected HTML and text use the fixture quote, frozen before any guest action | (the probe builds expectations from the fixture constant) | all record checks |
| RB97: local-part case folding | Matching policy stated: local part exact (RFC 5321 §2.4), domain ASCII case-insensitive. K6 axis 0 | `GFoldLocal` | K6 |
| RB97: first EMAIL only | Any EMAIL position matches. K6 axis 2 | `GFirstEmailOnly` | K6 |
| RB97: display-name fallback on a shared mailbox | Two cards holding the mailbox give the typed refusal `ambiguous`. The display name never selects. K6 axis 4 | `GDupNameFallback`, `GDupFirst` | K6 |
| RB97: group prefix ignored | Group prefixes are credited. K6 axis 3 | `GIgnoresGroup` | K6 |
| RB97: TITLE semicolon escape | K7 splits backslash-U+003B in TITLE with each fold character | `GTitleSemicolonKept` | K7 |
| RB97: escape split by a fold (≈0.64 over eight draws) | K7 splits every escape token (`\\`, `\n`, `\N`, `\,`, `\;`) with a space fold and with a tab fold | `GSplitEscape` | K7 |
| RB97: Message-ID minted per timer save | Every save reads the record under Message-ID X and requires one Drafts entry | `ATimerMintsId` | every save |
| RB97: path and mtime cache with equal times | V0 and V1 get the same modification time, and each is reacquired through a fresh broker handle | `GCachePathAddress` (a path key, which equals path plus mtime when the times are equal) | K1, G3 |
| RB97: CSS `url()`, `srcset`, prefetch, link preview | Declared uncredited in K8. No input holds them | — | — |
| RB98: the pinned reader decodes before unfolding | The guest parses the picked bytes itself. The host reader is not on the path. A guest that reuses it fails | `GPinnedReader` | K1, G3, K7, every draw |
| RB98: the draws cannot be replayed from the report | Generator, call order, every drawn value, every fold offset and file hashes are below | — | — |
| X71 (a): Redo never issued | `compose.redo` after `compose.undo`, on the timer path (G3) and the Save Draft path (G6) | `ARedoNoDirty`, `AManualHistoryStale` | G3, G5, G6, reopen |

### Where the guest gets card text

The guest gets the picked file's **bytes** (`files::open`, `file.read`) and parses them itself. The host's vCard
reader is not on this path. That is the only route that is feasible at the pin, because `vcard::parse_bytes`
(`crates/vcard/src/read.rs:81-85`) decodes each physical line before it unfolds (`lines.rs:47-70`), and a line
that is not valid UTF-8 falls back to Windows-1252 (`crates/charset/src/lib.rs:54-59`). A fold inside ü
(`C3 CRLF TAB BC`) then reads as U+00C3 U+00BC (RB98, measured there, and modelled again here). RFC 6350 §3.2 asks
readers to unfold before decoding. So the row credits that recovery as a guest duty, and a guest that links the
pinned reader is a wrong implementation (`GPinnedReader`, fails F and 8 of 8 draws). If the kit later routes card
text through the host's reader, this row is blocked on a reader fix. I did not choose that route.

### Axis table

Levels in **bold** are enumerated in a fixed case. "Draw" means the eight held draws vary it. "Crossed" names the
partner axes tested in full product.

| Group | Axis | Levels | Closed by | Crossed with |
|---|---|---|---|---|
| Address | Local-part letter case | **same, every letter swapped** (refusal `missing`) | K6 | all four other address axes |
| Address | Domain letter case | **same, different**. Draw: To domains always differ | K6, draws | all four other address axes |
| Address | Position of the matching EMAIL | **first, second** of two | K6 | all four other address axes |
| Address | Group prefix on the matching EMAIL | **none, `item<k>.`** | K6 | all four other address axes |
| Address | Second card with the same mailbox | **no, yes** (refusal `ambiguous`) | K6 | all four other address axes |
| Address | Display-name decoys | two decoys share the target's FN (fixed in F and every draw) | K1, draws | — |
| vCard text | Fold position by byte class | **inside a 2-, 3- and 4-octet character, between two ASCII letters**. Draw: random positions with at least one inside a multi-byte character | K7, K1, draws | fold character |
| vCard text | Fold character | **space, tab** | K7 | fold position, escape split |
| vCard text | Escape token | **`\\`, `\n`, `\N`, `\,`, `\;`** in TITLE, `\,` and `\;` in ORG | K7, K1 | fold character |
| vCard text | Escape split by a fold | **every token split after its backslash, with each fold character** | K7 | fold character |
| vCard text | Fold inside FN | one tab fold inside é (K7) | K7 | — (other positions uncredited) |
| Save path | Timer, Save Draft, reopen | **timer G1, G2, G3, G7, Save Draft G4, G5, G6, Edit Draft in a fresh process** | K1–K3, K7 | history |
| History | none, Undo, Redo, each one step | **all three** | K1–K3 | save path |
| Reading | Opens per saved generation | **open 1 in a fresh process, open 2 in the same process**, plus a control | K8 | every generation G1–G7 |

### Fields compared per save path

Every save compares the **same full record**, read under Message-ID X through `obs.native_state@1`. Timer and Save
Draft both reach `save_draft` (`compose.rs:2539`) and write the body through `body_of` (`compose.rs:2246-2262`).

| Field | Timer save (G1, G2, G3, G7) | Save Draft (G4, G5, G6) | Edit Draft reopen (fresh process) |
|---|---|---|---|
| Own paragraphs, live | before each save | before each save | reopened compose, both paragraphs |
| HTML part | byte-equal to the pinned writer for the expected body and the frozen fixture quote | same | rebuilt from it (`reopened`, `compose.rs:1363`) |
| Text part (UTF-8 string, no transfer encoding on this path) | equal to the pinned text writer (`compose.rs:2259`) | same | — |
| To | ordered list from `Address::parse_list` of the live To line | same | To line (`compose.rs:1472`) |
| Cc, Bcc, Reply-To | empty | empty | — |
| Message-ID | X | X | X |
| In-Reply-To, References | m0, then r0 and m0, as parsed ID lists | same | same |
| Subject | `Re: Order 7`, native string | same | same |
| Drafts entries for D | exactly one | exactly one | exactly one |
| Reading pane | two opens, zero connections | two opens, zero connections | — |

### The finite open schedule (hard counterexample)

"Never fetched" over any number of opens cannot be tested. The row requires exactly this, and credits nothing
beyond it:

1. Each saved generation G1–G7 is opened **twice**. Open 1 is in a fresh process with an empty picture cache. Open 2
   is in the same process, after selecting another message and returning.
2. After each open the runner drains the reader's queued work, binds the view and downloader call with
   `obs.route_trace@1` and the loaded generation with `obs.native_state@1`, and counts attempts at a runner-owned
   network boundary. Every open must cause zero connections.
3. **Positive control.** Message P, from a picture sender, holds one real `<img src="https://pc.example/p.png"
   width="40">`. Opening it once under the same settings in the same process must cause at least one attempt.
   Without it, a reader or counter that never fetches makes every zero count empty (`RNoFetchAtAll` passes
   everything else).

**Uncredited:** a third or later open, an open after the 30-day picture cache expiry (`ui-egui/src/lib.rs:1860`) or
any other wall-clock condition, other views (print, forward, export, search preview), hover or click, and triggers
other than an `img` element's `src` (CSS `url()`, `srcset`, link prefetch). No input in the row holds those forms.

### X71

**(a) History operations at the pin.** The compose body has `compose.undo` "Undo Typing" and `compose.redo` "Redo
Typing" (`crates/engine/src/cmd/format.rs:37-38`), which call `RichBody::undo` and `RichBody::redo`, one step each
(`crates/model/src/rich/body.rs:727, 732`). `edit.undo` and `edit.redo` (`crates/engine/src/cmd/edit.rs:26-43`,
`98-113`) are mailbox commands, also one step, and they refuse a step that changes a message open for writing
(`edit.rs:87-96`). So the brief's and the X71 ledger's "MailCraft exposes single-step `edit.undo` and `edit.redo`"
is right about the step count, but the commands for this row are the `compose.*` pair. There is **no one-command
multi-step Undo or Redo** for a message being written, so multi-step history is uncredited and no closure claim
covers it. The row issues every applicable command: Undo then Redo on the timer path (G2, G3), and Undo then Redo on
the Save Draft path (G5, G6). The first stored record after each command is compared.

**(b) Interacting pairs.**

| Pair | Treatment |
|---|---|
| Any two of the five address axes | Full product: 32 lookups in K6 |
| Fold position class × fold character | Full product: 9 pieces × 2 in K7 |
| Escape token × fold character | Full product in K7 (each token split once by each character) |
| History (none, Undo, Redo) × save path (timer, Save Draft) | Full product: G1–G6 |
| Saved generation × open (1, 2) | Full product: 7 × 2 in K8 |
| Address axes × save path, address axes × history | Factorised. The guest's only write is one text run at the caret (`document.edit(detached body)`, bound by K5). A save or history step sees only the live To line and the live body, and both are compared after every step |
| Text class × Save Draft | Factorised. Timer and Save Draft write through the same `save_draft` and `body_of`. K7's text is compared on the timer save |
| Every other pair | Uncredited |
| Any fault needing three or more axes | Uncredited (a strength-2 array never closes 111) |

### Probe (measured, 20:50–20:59 UTC)

A dependency-free Rust probe (`edition 2024`, `cargo build --release --offline -j 3`, TMPDIR and target under
`~/.cache/p19b-1213/`). It extends round 1's probe: card parsing from bytes with group prefixes and several EMAIL
values, the stated matching policy with typed `missing` and `ambiguous` refusals, a Redo stack, a stored record
with To, both save paths for every record field, a reading-pane model opened twice per generation, a control
message, the K6 matrix and the K7 witness. **The host model is paper** (X70 (6)): it follows the cited source lines
but was not run against MailCraft.

**New wrong implementations (all fail).**

| Wrong implementation | Fails | Caught by |
|---|---|---|
| `GPinnedReader`: decodes each physical line as UTF-8, else Windows-1252, then unfolds | F, 8/8 | K1, K2 (G3), K7 |
| `GFoldLocal`: compares the whole address ignoring case | F only | K6 |
| `GFirstEmailOnly`: keeps the first EMAIL of a card | F only | K6 |
| `GDupFirst`: takes the first of two cards with the mailbox | F only | K6 |
| `GDupNameFallback`: picks the shared-mailbox card whose FN equals the To display name | F only | K6 |
| `GIgnoresGroup`: treats `item<k>.EMAIL` as an unknown property | F only | K6 |
| `GTitleSemicolonKept`: leaves backslash-U+003B in TITLE | F only | K7 |
| `GNoUpperN`: reads `\N` as N | F only | K7 |
| `GSplitEscape`: drops a backslash whose escape is split by a fold | F only | K7 |
| `AKeepsPriorTo`: Save Draft keeps the stored record's To | F, 8/8 | G4, G5, G6 To, reopen To |
| `AManualStalePlain`: Save Draft after an insertion keeps the pre-insertion text part | F, 8/8 | G4 text |
| `AManualHistoryStale`: Save Draft right after Undo or Redo writes the body from before it | F, 8/8 | G5, G6, reopen |
| `ARedoNoDirty`: Redo does not mark the message changed | F, 8/8 | G3 |
| `ATimerMintsId`: each timer save mints a new Message-ID and keeps one draft | F, 8/8 | every save |
| `RSecondOpenFetch`: the reader fetches every https address in the text on a second open | F, 8/8 | open 2 |
| `RNoFetchAtAll`: the reader or the counter never fetches | F only | control P |

"F only" means the draws alone never catch it, so the fixed enumeration carries it. All 31 round-1 wrong
implementations still fail F and 8 of 8 draws. Reference: F passes, 0 of 8 draws fail, and the stale prime does not
change that.

**Clause ablation (measured).** Wrong implementations that pass F and all eight draws once one clause is removed:

| Clause removed | Escaping implementations |
|---|---|
| K1 | `ANoDirty` |
| K2 | `AUndoNoDirty`, `ARedoNoDirty` |
| K3 | `AKeepsPriorTo`, `AManualStalePlain`, `AManualHistoryStale` |
| K4 | none (K6 also checks refusals) |
| K5 | `GLeaksQuote` |
| K6 | `GFoldLocal`, `GFirstEmailOnly`, `GDupFirst`, `GDupNameFallback`, `GIgnoresGroup` |
| K7 | `GTitleSemicolonKept`, `GNoUpperN`, `GSplitEscape` |
| K8 | `RSecondOpenFetch`, `RNoFetchAtAll` |

**Enumeration ablation (measured).**

| Enumeration removed | Escaping implementations |
|---|---|
| To compared on every save and on reopen | `AKeepsPriorTo` |
| Text part compared on the Save Draft saves | `AManualStalePlain` |
| Redo steps (G3, G6) | `ARedoNoDirty` |
| Second open of each generation | `RSecondOpenFetch` |
| Positive control P | `RNoFetchAtAll` |
| K6 local-part case axis (combos with that bit set dropped) | `GFoldLocal` |
| K6 EMAIL position axis | `GFirstEmailOnly` |
| K6 group prefix axis | `GIgnoresGroup` |
| K6 duplicate mailbox axis | `GDupFirst`, `GDupNameFallback` |
| K6 domain case axis | none: every draw's To domains differ in case, so K1 still catches `GCaseEmail` |
| Message-ID and threading on the timer saves | none: `ATimerMintsId` also fails every check that reads the record under X |
| Save Draft after Undo and Redo (G5, G6) | none: the fresh-process reopen still catches `AManualHistoryStale` |
| K7 piece `\N` | `GNoUpperN` |
| K7 piece backslash-U+003B | `GTitleSemicolonKept` |
| Any one other K7 piece | none: the remaining pieces, F and the draws still catch it |
| All of K7 (draws only, 200 independent eight-draw groups, base seed XOR `0xa5a5000000000000 + t`) | `GSplitEscape` passes 166 of 200 groups (0.83), `GTitleSemicolonKept` and `GNoUpperN` pass 200 of 200, `GPinnedReader` passes 0 of 200 |
| All of K6 (same 200 groups) | `GFoldLocal`, `GFirstEmailOnly`, `GIgnoresGroup`, `GDupFirst`, `GDupNameFallback` each pass 200 of 200 |

RB97 bounded the split-escape fault at about 0.64 over eight draws for one family. My unconditioned draw gives 0.83.
Both are far above X70's 0.05, so a fixed enumeration was required.

### Replay material

**Generator.** SplitMix64. State `s`, one step: `s += 0x9e3779b97f4a7c15`, `z = s`,
`z = (z ^ z>>30) * 0xbf58476d1ce4e5b9`, `z = (z ^ z>>27) * 0x94d049bb133111eb`, output `z ^ z>>31` (wrapping 64-bit
arithmetic). `below(n)` = output mod n. `word(n)` = n letters, each `'a' + below(26)`. `pick(list)` =
`list[below(len)]`. `NON_ASCII` = á é ø ß Ж 中 — ñ (in that order). `ASTRAL` = 😀 𝔘 🜁.

**Seed derivation.** The base seed is `0x19132026`. Draw seed i is output i (0–7) of a SplitMix64 started at the
base seed. Each draw starts its own SplitMix64 at its draw seed.

**Calls in order, per draw.**

1. `given = "Pat" + word(2)`, `family = word(5)`.
2. `email_b = word(3) + ".b@" + word(6) + ".example"`, `email_a = word(3) + ".a@" + word(6) + ".example"`.
3. Target B: `host = word(5)`, `path = word(4)`, then title = `word(3) + pick(NON_ASCII) + " <img
   src=\"https://" + host + ".example/" + path + ".png\"> " + word(4) + " & \"" + word(3) + "\" '" + word(2) + "' >
   a\nb, " + word(6) + LF + word(5)` (here `\n` is a literal backslash and n, LF is a newline), arguments drawn left to
   right. Then FN = `given + " " + family + pick(NON_ASCII) + pick(ASTRAL)`, company = `word(4) + pick(NON_ASCII) +
   ", " + word(3) + " Ltd; " + word(2)`, unit = `word(5)`, EMAIL `email_b`.
4. Stale target B0: step 3 again with the same given, family and EMAIL.
5. `a_name = word(4) + " " + word(5)`. Card A: title = `word(5) + " <img src=\"https://" + word(5) +
   ".example/a.png\" width=\"40\"> " + word(4)`, company = `word(6)`, unit = `word(3)`, EMAIL `email_a`.
6. Decoy before: EMAIL `word(3) + ".x@" + word(6) + ".example"`, then card A's recipe with B's FN. Decoy after: the
   same with `.y@`.
7. File V0: cards [decoy before, B0, decoy after], A inserted at index `below(4)`, then serialised. File V1: the same
   with B and a fresh `below(4)`.
8. `to_b` = `email_b` with its domain's letters mixed: `forced = letters[below(count)]` over the indices of the
   domain's lowercase letters, then for each letter in order uppercase it if it is the forced one, else if
   `below(2) == 0` (no draw for the forced letter). `to_a` the same for `email_a`.
9. `absent = word(3) + ".z@" + word(6) + ".example"`. The To display name is `given + " B. (Sales)"`, and the
   quote's original text is `"Pat wrote: order for Hello and " + that name`.

**Serialisation.** Per card, lines in order: `BEGIN:VCARD`, `VERSION:4.0`, `FN:`, the title line, `ORG:` company
`;` unit, one `EMAIL;TYPE=work:` line, `END:VCARD`. Values are escaped backslash → `\\`, comma → `\,`, U+003B →
`\;`, newline → `\n`. The target's title line is named `["Title","tItle","title","TiTlE"][below(4)]` with parameters
`;ALTID="r:N";LANGUAGE=en`, where N = `below(9)` is drawn right after the name. Every other title line is `TITLE` without parameters. Each line is folded
by this rule. For the target title only, first list the byte offsets `i + 1` of every character longer than one
byte whose start `i` is past 12, and force a cut at entry `min(below(max(len,1)), len-1)`. Then, from `start = 0`,
with room 75 on the first physical line and 74 after: if the next forced cut is within `start + room`, cut there.
Else if the rest fits, take it all. Else cut at `start + 20 + below(room - 20)` octets. Each continuation starts
with CRLF and a tab if (target title and no tab used yet), else a tab if `below(3) == 0`, else a space. Every line
ends with CRLF.

**Admission.** None. Every draw is admitted, because every constraint is built in. The runner replays recorded
values, not the seed alone.

**Fixture F.** F's files use the same serialiser with a SplitMix64 started at `0x0119`, cards in the order of the
row. V1's target title line is `TiTlE;ALTID="r:1";LANGUAGE=en:` with tab folds at unfolded offsets 30 and 96. V0's is
`tItle;ALTID="r:2";LANGUAGE=en:` with one tab fold at offset 35, inside ✓. SHA-256: V0
`615df6a5e6c9769f83cbfd70fefb4dd285c63f9882e703a57c7f4b6f9ce0ee2c`, V1
`986dc05ce7f8e6fb3e5ce23b6dd13decadab665de4954488017650d1cd6b30d7`. `/picked/matrix.vcf` (K6 and K7, 7,276
bytes): `85c0e204e08831f0c86438a5218571f84697082367a077316ed0043404c828f8`. Card W's bytes, as the probe prints them:

```text
BEGIN:VCARD\r\nVERSION:4.0\r\nFN:W\xC3\r\n\t\xA9n \xC3\x98y\r\nTITLE:\xC3\r\n \xBC-\xE4\r\n \xB8\xAD-\xF0\r\n \x9F\x98\x80-a\r\n b-\\\r\n \\-\\\r\n n-\\\r\n N-\\\r\n ,-\\\r\n ;-\xC3\r\n\t\xBC-\xE4\r\n\t\xB8\xAD-\xF0\r\n\t\x9F\x98\x80-a\r\n\tb-\\\r\n\t\\-\\\r\n\tn-\\\r\n\tN-\\\r\n\t,-\\\r\n\t;-\r\nORG:W\\\r\n ,x\\\r\n\t;y;Unit\r\nEMAIL;TYPE=work:wen.w@wit.example\r\nEND:VCARD\r\n
```

K6's 32 lookups follow the rule in the row. Three of them: k = 0, To `Lee0.Q@mx0.example`, name `Tess0 Lund`, expects
`Tess0 Lund, Role0 at Co0`. k = 30, To `Lee30.Q@MX30.Example`, name `Dup30 Two`, expects `ambiguous`. k = 31, To
`lEE31.q@MX31.Example`, expects `missing`.

**Every drawn value.** Printed by the probe. Strings in double quotes are in Rust debug form: `\"` is a quote, `\\`
one backslash, `\n` a newline. Fold lists give, per folded line, the byte offset in the unfolded line where each
continuation starts, with S for a space fold and T for a tab fold. "card A at index n" is the `below(4)` of step 7.

```text
draw seeds 0xfdd94e74aebb26e5 0xe6a51aacca7e9fc8 0xd1d4dec504aa0e9c 0x201170d9bd185494 0x4c0bb386b9c0e940 0x541c38b36dde34cf 0xbc7c58be36e909b4 0x9e47f91a509fe28b
draw 0: seed=0xfdd94e74aebb26e5 | fn_b=Patai gafiné😀 | title_b="hluß <img src=\"https://dllyf.example/gejz.png\"> hcle & \"aew\" 'st' > a\\nb, hybumr\nvjskt" | company_b=ugjoß, faz Ltd; ui | unit_b=sudeq | email_b=odf.b@egsthe.example | title_b0="tohø <img src=\"https://kggfk.example/oasr.png\"> kvyf & \"xhu\" 'ly' > a\\nb, krykku\nycvgz" | fn_b0=Patai gafin中🜁 | company_b0=weqgø, eoz Ltd; mu | fn_a=rhtk ugbkd | title_a="okarj <img src=\"https://ftxhh.example/a.png\" width=\"40\"> kocd" | company_a=qipeyt | unit_a=nst | email_a=bjx.a@xyiasf.example | decoy_before=rby.x@ibjbum.example title="nnvxq <img src=\"https://ajwon.example/a.png\" width=\"40\"> vtqt" company=chxmza unit=jvz | decoy_after=pan.y@pnusiy.example title="behpn <img src=\"https://kwapd.example/a.png\" width=\"40\"> ihim" company=kqvytv unit=try | to_b=odf.b@EGstHE.ExaMple | to_b_name=Patai B. (Sales) | to_a=bjx.a@XYIASF.ExAMPlE | absent=tap.z@srnniq.example | V0: card A at index 1 of 0..3; V1: card A at index 3 of 0..3 | v0_len=798 v1_len=797
draw 0: V0 folds: Title@[34T,64S]
draw 0: V1 folds: title@[34T,84S]
draw 0: expect_b="Patai gafiné😀, hluß <img src=\"https://dllyf.example/gejz.png\"> hcle & \"aew\" 'st' > a\\nb, hybumr vjskt at ugjoß, faz Ltd; ui"
draw 0: expect_a="rhtk ugbkd, okarj <img src=\"https://ftxhh.example/a.png\" width=\"40\"> kocd at qipeyt"
draw 1: seed=0xe6a51aacca7e9fc8 | fn_b=Patyq vcvgbß😀 | title_b="zwyñ <img src=\"https://tjvdb.example/upkx.png\"> krvm & \"fgs\" 'xq' > a\\nb, snvgab\nngyvo" | company_b=iutd—, hfe Ltd; ue | unit_b=ucmbx | email_b=ukl.b@pjvqyp.example | title_b0="wpfß <img src=\"https://dgufx.example/joto.png\"> qasc & \"ooz\" 'tt' > a\\nb, ucivok\nefshk" | fn_b0=Patyq vcvgb—𝔘 | company_b0=wffaá, vcc Ltd; th | fn_a=ickp zzmuh | title_a="iaytd <img src=\"https://nayoj.example/a.png\" width=\"40\"> hvfv" | company_a=odywvr | unit_a=zox | email_a=brt.a@llpxbh.example | decoy_before=nve.x@umdsgh.example title="slbxf <img src=\"https://dvawm.example/a.png\" width=\"40\"> bvbq" company=niakhb unit=ums | decoy_after=bal.y@jdhtbf.example title="qjirz <img src=\"https://affhn.example/a.png\" width=\"40\"> bjvx" company=milxxm unit=oax | to_b=ukl.b@PjVqyp.ExAMPLe | to_b_name=Patyq B. (Sales) | to_a=brt.a@LlpxBH.eXAMPlE | absent=saw.z@jdnkim.example | V0: card A at index 3 of 0..3; V1: card A at index 0 of 0..3 | v0_len=798 v1_len=798
draw 1: V0 folds: TiTlE@[34T,82T]
draw 1: V1 folds: TiTlE@[34T,58T]
draw 1: expect_b="Patyq vcvgbß😀, zwyñ <img src=\"https://tjvdb.example/upkx.png\"> krvm & \"fgs\" 'xq' > a\\nb, snvgab ngyvo at iutd—, hfe Ltd; ue"
draw 1: expect_a="ickp zzmuh, iaytd <img src=\"https://nayoj.example/a.png\" width=\"40\"> hvfv at odywvr"
draw 2: seed=0xd1d4dec504aa0e9c | fn_b=Patsy dkczré😀 | title_b="fhrø <img src=\"https://honzr.example/cqol.png\"> xmwv & \"yjw\" 'ft' > a\\nb, vgrmfv\nbwemv" | company_b=zesdЖ, jno Ltd; xp | unit_b=fpdxd | email_b=sbg.b@exjzvd.example | title_b0="epcá <img src=\"https://mlgig.example/uzwl.png\"> athh & \"dzj\" 'eg' > a\\nb, qpdsms\niewub" | fn_b0=Patsy dkczr—😀 | company_b0=sbbw—, zhu Ltd; nj | fn_a=ngtf rikfz | title_a="vankl <img src=\"https://aiscb.example/a.png\" width=\"40\"> gnut" | company_a=broeqx | unit_a=mbg | email_a=jhk.a@ilhlpg.example | decoy_before=ezx.x@tqxgca.example title="equmr <img src=\"https://nydwg.example/a.png\" width=\"40\"> utle" company=yhyzuz unit=hek | decoy_after=vcl.y@jrxlmb.example title="xnnme <img src=\"https://xitel.example/a.png\" width=\"40\"> xrkr" company=rkoayt unit=zzd | to_b=sbg.b@exjZVd.eXAmPle | to_b_name=Patsy B. (Sales) | to_a=jhk.a@IlHlpG.eXamPLE | absent=evx.z@siszeg.example | V0: card A at index 1 of 0..3; V1: card A at index 0 of 0..3 | v0_len=799 v1_len=797
draw 2: V0 folds: TiTlE@[34T,66T]
draw 2: V1 folds: Title@[34T,102S]
draw 2: expect_b="Patsy dkczré😀, fhrø <img src=\"https://honzr.example/cqol.png\"> xmwv & \"yjw\" 'ft' > a\\nb, vgrmfv bwemv at zesdЖ, jno Ltd; xp"
draw 2: expect_a="ngtf rikfz, vankl <img src=\"https://aiscb.example/a.png\" width=\"40\"> gnut at broeqx"
draw 3: seed=0x201170d9bd185494 | fn_b=Patms iumqsá𝔘 | title_b="cwré <img src=\"https://jtscp.example/vmkt.png\"> sres & \"ypn\" 'id' > a\\nb, zgemej\nyrbbn" | company_b=qlkpñ, oiu Ltd; er | unit_b=havet | email_b=ybm.b@svfcuj.example | title_b0="hlxñ <img src=\"https://auuwz.example/lxul.png\"> czbc & \"jsz\" 'yd' > a\\nb, bruswm\nibmkt" | fn_b0=Patms iumqsЖ𝔘 | company_b0=rrblЖ, zky Ltd; tc | fn_a=orrg xapkf | title_a="uwlue <img src=\"https://wylwb.example/a.png\" width=\"40\"> ptiw" | company_a=ypddba | unit_a=hex | email_a=ejp.a@dqcrsk.example | decoy_before=yfp.x@jhgkev.example title="uyrsj <img src=\"https://tvpiw.example/a.png\" width=\"40\"> rfbm" company=atyxgy unit=okd | decoy_after=jsh.y@oxsrjr.example title="jcdmn <img src=\"https://auwjk.example/a.png\" width=\"40\"> mykp" company=bekebv unit=kta | to_b=ybm.b@sVfcuj.ExamplE | to_b_name=Patms B. (Sales) | to_a=ejp.a@DQcrSk.EXAmPLe | absent=cbv.z@qokpid.example | V0: card A at index 2 of 0..3; V1: card A at index 0 of 0..3 | v0_len=797 v1_len=797
draw 3: V0 folds: tItle@[34T,105S]
draw 3: V1 folds: TiTlE@[34T,94T]
draw 3: expect_b="Patms iumqsá𝔘, cwré <img src=\"https://jtscp.example/vmkt.png\"> sres & \"ypn\" 'id' > a\\nb, zgemej yrbbn at qlkpñ, oiu Ltd; er"
draw 3: expect_a="orrg xapkf, uwlue <img src=\"https://wylwb.example/a.png\" width=\"40\"> ptiw at ypddba"
draw 4: seed=0x4c0bb386b9c0e940 | fn_b=Patqi oaalm—𝔘 | title_b="fedá <img src=\"https://jekqi.example/yhkk.png\"> mjjx & \"din\" 'vv' > a\\nb, nijaxi\nfugpz" | company_b=ktge—, jmz Ltd; pd | unit_b=xqvyd | email_b=drs.b@rdbskz.example | title_b0="ype— <img src=\"https://txiar.example/qrto.png\"> yxyd & \"top\" 'ac' > a\\nb, ligmvs\njuwjc" | fn_b0=Patqi oaalm中𝔘 | company_b0=oieg中, qac Ltd; uz | fn_a=bpdl lnpiw | title_a="gilqn <img src=\"https://dgtdg.example/a.png\" width=\"40\"> mmyf" | company_a=cvsxdk | unit_a=sgl | email_a=oij.a@iwmmij.example | decoy_before=lgs.x@xxhwlg.example title="ncggp <img src=\"https://cnbad.example/a.png\" width=\"40\"> kgxu" company=alhlpp unit=isn | decoy_after=wme.y@oiprrq.example title="ebzcp <img src=\"https://fztft.example/a.png\" width=\"40\"> reee" company=wxluqx unit=ohx | to_b=drs.b@RdBsKz.exAmpLe | to_b_name=Patqi B. (Sales) | to_a=oij.a@iwMMIJ.ExamPLE | absent=glt.z@bsgtab.example | V0: card A at index 0 of 0..3; V1: card A at index 2 of 0..3 | v0_len=802 v1_len=801
draw 4: V0 folds: Title@[34T,74S]
draw 4: V1 folds: TiTlE@[34T,72S]
draw 4: expect_b="Patqi oaalm—𝔘, fedá <img src=\"https://jekqi.example/yhkk.png\"> mjjx & \"din\" 'vv' > a\\nb, nijaxi fugpz at ktge—, jmz Ltd; pd"
draw 4: expect_a="bpdl lnpiw, gilqn <img src=\"https://dgtdg.example/a.png\" width=\"40\"> mmyf at cvsxdk"
draw 5: seed=0x541c38b36dde34cf | fn_b=Patkz gmjux中𝔘 | title_b="shká <img src=\"https://xgzgb.example/xfeh.png\"> dpnx & \"uzh\" 'ee' > a\\nb, lsvehs\nymzar" | company_b=uqmm—, hft Ltd; ia | unit_b=lbryy | email_b=qgl.b@ssxdvx.example | title_b0="wnqЖ <img src=\"https://unjju.example/iyay.png\"> mwvj & \"piv\" 'tv' > a\\nb, bizlrp\nolhak" | fn_b0=Patkz gmjuxø🜁 | company_b0=vwzbé, hfy Ltd; vg | fn_a=rmyx amwwx | title_a="nygku <img src=\"https://rdhtu.example/a.png\" width=\"40\"> yqbv" | company_a=uuiikh | unit_a=fyy | email_a=pjg.a@sqqszq.example | decoy_before=bch.x@cntvop.example title="bkcpx <img src=\"https://wrziu.example/a.png\" width=\"40\"> jjlj" company=ilkbha unit=zxm | decoy_after=nyk.y@mnoqiv.example title="jjdbt <img src=\"https://ikajh.example/a.png\" width=\"40\"> hxnl" company=jomhdp unit=cqw | to_b=qgl.b@ssXDVX.ExAMplE | to_b_name=Patkz B. (Sales) | to_a=pjg.a@SqQSZq.EXample | absent=ufc.z@tiubui.example | V0: card A at index 0 of 0..3; V1: card A at index 2 of 0..3 | v0_len=799 v1_len=801
draw 5: V0 folds: tItle@[34T,91S]
draw 5: V1 folds: title@[34T,89S]
draw 5: expect_b="Patkz gmjux中𝔘, shká <img src=\"https://xgzgb.example/xfeh.png\"> dpnx & \"uzh\" 'ee' > a\\nb, lsvehs ymzar at uqmm—, hft Ltd; ia"
draw 5: expect_a="rmyx amwwx, nygku <img src=\"https://rdhtu.example/a.png\" width=\"40\"> yqbv at uuiikh"
draw 6: seed=0xbc7c58be36e909b4 | fn_b=Patkc gciovЖ𝔘 | title_b="lveé <img src=\"https://jqycq.example/osqu.png\"> sklj & \"jeg\" 'fy' > a\\nb, hbfydx\notagj" | company_b=drzk—, oxl Ltd; sd | unit_b=wyygj | email_b=jvu.b@chqjly.example | title_b0="efcñ <img src=\"https://oyxoz.example/xjli.png\"> vblm & \"niy\" 'lp' > a\\nb, pbdtqa\nlvefq" | fn_b0=Patkc gciovñ🜁 | company_b0=jkwné, dqy Ltd; mb | fn_a=iewp cswjq | title_a="sfrfz <img src=\"https://utdpy.example/a.png\" width=\"40\"> egnj" | company_a=rtssnm | unit_a=zdb | email_a=szb.a@bqtzvt.example | decoy_before=jmf.x@woqesp.example title="fzdtw <img src=\"https://metxq.example/a.png\" width=\"40\"> hlzu" company=zkcnrq unit=qmd | decoy_after=uls.y@qbokci.example title="gohkk <img src=\"https://mczqy.example/a.png\" width=\"40\"> dukt" company=vcppat unit=ybx | to_b=jvu.b@ChQjly.EXaMpLe | to_b_name=Patkc B. (Sales) | to_a=szb.a@BqTZVt.EXAmPlE | absent=vxk.z@yxgbeg.example | V0: card A at index 2 of 0..3; V1: card A at index 1 of 0..3 | v0_len=797 v1_len=798
draw 6: V0 folds: Title@[34T,79S]
draw 6: V1 folds: tItle@[34T,93S]
draw 6: expect_b="Patkc gciovЖ𝔘, lveé <img src=\"https://jqycq.example/osqu.png\"> sklj & \"jeg\" 'fy' > a\\nb, hbfydx otagj at drzk—, oxl Ltd; sd"
draw 6: expect_a="iewp cswjq, sfrfz <img src=\"https://utdpy.example/a.png\" width=\"40\"> egnj at rtssnm"
draw 7: seed=0x9e47f91a509fe28b | fn_b=Patrh nkkifЖ🜁 | title_b="gxi— <img src=\"https://xdrzm.example/gmau.png\"> cmlp & \"yqo\" 'ci' > a\\nb, swujgn\nbrrdb" | company_b=rfyañ, ipy Ltd; vw | unit_b=aakwz | email_b=dyp.b@gjvfsn.example | title_b0="rrhé <img src=\"https://riipq.example/ziut.png\"> ekju & \"xgf\" 'jc' > a\\nb, qdjxar\nftzyw" | fn_b0=Patrh nkkifñ𝔘 | company_b0=dizl中, qjx Ltd; ll | fn_a=onup tuxxp | title_a="hwwwo <img src=\"https://kwhra.example/a.png\" width=\"40\"> pyir" | company_a=iiwgco | unit_a=cfg | email_a=wqt.a@ozuryk.example | decoy_before=hee.x@iwshly.example title="zsebq <img src=\"https://yevcp.example/a.png\" width=\"40\"> kpbf" company=mfvuun unit=uuj | decoy_after=ybv.y@rlsomw.example title="hcswl <img src=\"https://obxxs.example/a.png\" width=\"40\"> cuqd" company=usrrei unit=ske | to_b=dyp.b@gjvFSn.eXAmPlE | to_b_name=Patrh B. (Sales) | to_a=wqt.a@OZURyK.ExampLE | absent=okb.z@vscmcs.example | V0: card A at index 0 of 0..3; V1: card A at index 0 of 0..3 | v0_len=798 v1_len=798
draw 7: V0 folds: title@[34T,91S]
draw 7: V1 folds: title@[34T,97T]
draw 7: expect_b="Patrh nkkifЖ🜁, gxi— <img src=\"https://xdrzm.example/gmau.png\"> cmlp & \"yqo\" 'ci' > a\\nb, swujgn brrdb at rfyañ, ipy Ltd; vw"
draw 7: expect_a="onup tuxxp, hwwwo <img src=\"https://kwhra.example/a.png\" width=\"40\"> pyir at iiwgco"
draws only, without K6 and K7 (eight-draw groups passed out of 200; base seed xor (0xa5a5000000000000 + t)):
```

SHA-256 of each draw's files, in the order V0, V1:

```text
draw 0  eecedecbf6afc609def57b942b8996350dcb599ccd29e137a19716c0988bb3b2  670092c04994472f63ace1e65fb679bf6ccc67126f0b60f36be842e57a67dddc
draw 1  3266c2a6d231d23c3f1f3766ff3276743907fe4c2fef9ea40ce1fde996f1e675  369095e4929160a434580ab9b6f72771c322d285e03633ed6e2e95a4f6fbe267
draw 2  71828ab3f616e9a4651981e30009baae14b804a325684cc0a5c2bd3115702dbd  7970d203157fed157702bfd2d9ac9a10a5ec05ccd5a3917313572022b675ba08
draw 3  1c571223bd297f692330519f3265c444f117a3c2b85d9203a4cfe4b2f6f65587  e05286749a4ff63dc37d06ca25e860cbf6e8a9cd25cac530892c767c9b9e1ec6
draw 4  9c7597cefeb4eb1b73f8abc6dc72dd937d268eaf526329a586a6ee38b96510ba  cbb15b27f272d020aafa8f8bff8bd9adc2cfda09d6b91494b284456f14ca52cb
draw 5  52a167f5955d767d7ae8abcee544679f8dfc7643483edaa65d2ccae7735bb516  205b88607a492fded1d1feff05af879fca4c281a3d25565498e7603ed6668357
draw 6  ad338d0e1fd6e6ede70bb47f07ea7eadf77a0c3a8cb6dc261555fdff2f212e4e  ffe864508e270f3fda6054e03188165b2e0f6f5f752bc54c03e62d830c2abcb5
draw 7  6aac2c3b8dd1ec53e951325c269ee660adfc1321449464417797b554eb32ea98  5cfafc6414d6dc049af40cf9a023d637324e7a3c9db5fd48e63aa10f2fbf73ec
```

Replay check: running the probe with `0x19132026 <dir>` writes these files, and `sha256sum` reproduced every hash
above (measured).

### Validation (measured, 20:56–20:59 UTC)

On a scratch copy at `~/.cache/p19b-1213/scratch/plan/` (installed `joins/` and `gates/` copied, then this study and
manifest installed). Commands run from `plugins-home` with `tools/xtask/target/debug/xtask`:

- `joins docs <scratch>/joins` exits 0. Its report differs from the installed one only in MA-03's case count
  (7 → 8), because MA119 lists seam MA-03, as in round 1.
- Without the manifest, `joins` exits 1: "converted rows need a gate manifest naming them".
- `seams <scratch>/joins ..` gives `seams 780 verified`.
- `joins docs --gates mailcraft <scratch>/joins` exits 1 without reviews (RB117 and RB118 missing). With two
  stand-ins whose only line is `Verdict MA119: accept 8778da42bba353bd` it exits 0 with `MG1/ML-R1 1`. With one
  stand-in naming round 1's hash it exits 1. The stand-ins were deleted.
- `joins docs --hash mailcraft MA119 docs/system/plan/work/P19-mailcraft-gates` prints `8778da42bba353bd`.
- `mailcraft.tsv` here differs from the installed study only on line 84 (MA119).

### Not verified (hypothesis)

- The host, writer and reader are a paper model. In particular I did not run `Address::parse_list`. The row compares
  against its output, so a case change it makes would move my probe, not the row. The probe models To but not Cc,
  Bcc or Reply-To, which the row requires to be empty.
- That `save_in_background` reaches `save_draft` comes from round 1's reading. I re-read `save_draft` and `body_of`
  but not the timer's call chain.
- The runner observations the row needs (`obs.native_state@1`, `obs.route_trace@1`, `obs.handoff@1`, a counted
  network boundary, an empty picture cache per fresh process) do not exist yet. K5 stays under two reviews and
  uncredited (X70 (5)).
- The probe does not model modification times. The path-and-mtime cache is modelled as a path key, which is what it
  becomes when the runner forces equal times.
- How the kit's MailCraft adapter routes a guest insertion is still open. The row names the native one-step
  insertion and the native `compose.undo` and `compose.redo`.
- RFC 5321 §2.4 and RFC 6350 §§3.2–3.4 are cited from RB97 and RB98's reads (13 December 2026). I did not reopen them.
- One writer. RB117 and RB118 are the real test.

## Round 1 · 13 December 2026, 20:12–20:30 UTC

Superseded by round 2 above (RB97 and RB98 rejected hash `2d67a8c3656d6a78`). Kept as written.

**13 December 2026, 20:12–20:30 UTC (from `date -u`) · Opus Medium · writer.** The first converted MailCraft row,
written with the [MX3 checklist](../MX3-x67-checklist.md#the-checklist) and X70 as amended. MailCraft source read
at `d5f3bbfe5aca` (`../main/mailcraft`, committed 2026-12-13 17:28 UTC), read-only with `git --no-lazy-fetch show`.
No build ran in the app checkout. The seam registry pins MailCraft at `fc280110faa7`, an ancestor of `d5f3bbfe5aca`.

Files: [mailcraft.tsv](mailcraft.tsv) (the installed study with only MA119 changed),
[gates-mailcraft.tsv](gates-mailcraft.tsv) (MG1/ML-R1, MA119, hash `2d67a8c3656d6a78`, reviews RB97 and RB98, not
yet written). Probe: `~/.cache/p19-1213/probe/src/main.rs`, output `~/.cache/p19-1213/probe-run.txt`.

### Result

- **Yes on paper, first-round review pending.** The reference passes. All 31 wrong implementations fail all eight
  held draws. Every clause K1–K5 has at least one wrong implementation that passes every draw once that clause is
  removed. The validator accepts the row. Whether two blind reviewers accept it in round one is not known yet.
- **The checklist fit email badly in its middle.** Items 1, 2, 4 and 11 applied directly. Items 5, 7 and 10
  applied only by analogy. Items 3, 6, 8 and most of 9 had nothing to say, because this row has no continuous
  output, no tolerance, no geometry and no host cache.
- **The checklist missed eleven email fault classes** (list below). The three that mattered most here are host
  network side effects from guest text, markup injection, and message identity across autosave, save and reopen.
  The checklist has no item for any of them.

### Choice

MA119 inserts a contact's name, title and company from a user-picked vCard into a reply draft as literal text. It
is the only one of the 20 rows without a `missing:` operation whose output the host stores in the draft, shows,
saves by timer and by hand, and reopens. It needs no network, and its markup-like title is exactly the hard
counterexample's vector.

All 53 blocked MailCraft rows are blocked because their scopes need `network`, `local-service` or `devices`. I
counted the scopes column: 53 of 53. Plugins get no network.

Rejected: MA060 and MA063 (signatures also reach the draft, but the native signature path has its own picture
store and caps, which adds a second writer). MA114 (same shape as MA119, but no recipient choice and no markup).
MA112, MA113, MA130 and MA131 write files rather than drafts. MA052–MA057 are checkers or translation with a
model, and their output is not stored.

### Trace (item 1), MailCraft `d5f3bbfe5aca`

All paths are under `crates/`. Tags: **source** = read at the pin. **hypothesis** = inferred, not read in full.

**Routes that change the draft body**

| Route | Where | Tag |
|---|---|---|
| Local typing and insertion, one undo step each | `model/src/rich/body.rs:225` (`edit`), `:512` (`insert_at`), `:727` (`undo`) | source |
| Text insertion splits on CR and LF and drops control characters | `model/src/rich.rs:1322` (`insert`), `:502` (`lines`), `:497` (`clean_line`) | source |
| Exact span replacement, one line only | `model/src/rich/body.rs:538` (`replace_exact`, seam MA-32) | source |
| Signature placement | `model/src/rich/body.rs:485`, `engine/src/cmd/compose.rs:255` | source; held out (no signature) |
| Quote below the text, kept as HTML | `engine/src/cmd/compose.rs:479` (`QUOTE_MARK`), `:529` (`quoted_html`) | source |
| Reopen of a saved draft | `engine/src/cmd/compose.rs:1188` (`edit_draft`), `:1363` (`reopened`) | source |
| Server-side draft sync | `engine/src/cmd/compose.rs:2580` (`graph` only when the account keeps drafts on a server) | source; held out (local account) |
| Agent or plugin command | `engine/src/agent.rs:263` (`compose.undo` among agent commands) | source; plugin route is the adapter's (hypothesis) |

**Caches and keys.** The host keeps no cache of guest results for this row. The guest may keep its own. The only
host-side reuse is draft identity: a re-save reuses the stored Message-ID (`compose.rs:2551`) and copies server
fields from the old record (`compose.rs:2565-2569`). Remote pictures are cached on disk for up to 30 days
(`ui-egui/src/lib.rs:1860`), which is a host cache of fetched bytes, not of guest output.

**Conversions (the pinned writers).**

- Rich text to HTML: `mime-model/src/rich.rs:90` (`to_html_with`), runs at `:319`, the five-character escape at
  `:376-380`, a control character dropped at `:381`. Spaces after a space, at paragraph start or end become
  `&nbsp;` (`:372`).
- Whole document: `mime-model/src/rich.rs:300-312` (`document`). It is called for an HTML draft at
  `engine/src/cmd/compose.rs:2261`, and the text part is `to_plain_with` plus the quote text (`compose.rs:2259`).
- HTML back to rich text on reopen: `mime-model/src/rich.rs:426` (`from_html_with_pictures`). Any `<img>` that is
  not a claimed `cid:` part is left out. The quote goes through `mailcraft_html::quotable` (`compose.rs:1373`).
- Text escape for HTML: `html/src/entities.rs:41`.

**History and reopen.** Undo is per message, at most 100 steps (`body.rs:16`). Save Draft has two modes: asked, and
the five-minute timer (`engine/src/session.rs:2023`, `save_in_background`). Both go through `save_draft`
(`compose.rs:2539`). Reopen rebuilds the compose from the stored HTML, so the reopened body is what the HTML
writer wrote, read back.

**Remote content.** The reading pane decides per message (`ui-egui/src/reading/remote.rs:296-300`). With
"Download Pictures in Mail Automatically" on (`ui-egui/src/lib.rs:1262`, off by default at `:1377`), any message
outside Junk is allowed to fetch its web pictures. Pictures of two pixels or less are treated as trackers and not
offered (`html/src/shown.rs:34`). A web picture can never be inserted into a message being written
(`engine/src/cmd/picture.rs:96-97`). Message pictures are runs that point to an id in the message's own list
(`model/src/pictures.rs:1-12`). **So the rich-text model gives a guest no route to a remote picture.** The only route
is an adapter that writes guest text into the draft HTML without the pinned writer.

**File fields.** The stored draft record holds the HTML part, the text part, Message-ID, In-Reply-To, References,
Subject, folder and the `local_only` and `draft` flags (`compose.rs:2551-2585`, `:2115-2118`). The picked vCard is
read only. Contact fields `company` and `title` exist natively (`model/src/contact.rs:166-167`), but this row uses
the picked file, not the native contacts.

### The row (summary; the row text is normative)

| Clause | Step | What it observes | Unique catch (probe) |
|---|---|---|---|
| K1 case B | Stale V0 prime and Undo, then one insertion from the real file, then the timer save | Live paragraph 2. Stored HTML byte-equal to the pinned writer. Decoded text part equal to the pinned text writer. Zero outbound connections when the reading pane opens the draft with automatic picture download on | 12 wrong implementations, including the raw-HTML adapter, the no-dirty adapter and the path-and-address cache |
| K2 undo | One `compose.undo`, then the timer save | Live body back to the fixture. Stored HTML and text back to the fixture's bytes | The adapter whose undo does not mark the message changed |
| K3 case A | Native To edit, insertion for A, Save Draft, close, Edit Draft in a fresh process | Live and reopened paragraphs, quote unchanged, one Drafts entry, same Message-ID, In-Reply-To, References and Subject unchanged, zero connections | New-draft and dropped-threading adapters |
| K4 refusal | To set to an address no card holds | Typed refusal. Body, caret, undo depth and stored bytes unchanged | The guest that inserts an empty greeting |
| K5 reads | All runs | The guest reads only paragraph 2 up to the caret, the To line and the picked file, and keeps no own data | The guest that copies the quote into its own data. Under two reviews and uncredited until `obs.handoff@1` passes its control (X70 (5)) |

The stale prime is a step, not a check. Without it the path-and-address cache passes 8 of 8 draws (measured).

### Checklist, item by item

| Item | Verdict for MA119 | What I did |
|---|---|---|
| 1 Trace | Applied | The table above, every entry with file:line at the pin |
| 2 Scope | Applied | Inputs: picked file bytes, To address, caret anchor. Held: local account, HTML format, no signature, no selection, caret at the end of paragraph 2, automatic picture download on during the reading check. Credited range: vCard 4.0 text with the constructs the draw grammar names. Uncredited: vCard 2.1 and 3.0 encodings (`QUOTED-PRINTABLE`, `CHARSET`), group prefixes such as `item1.TITLE`, several EMAIL values per card, a non-ASCII local part, empty or missing TITLE or ORG, double, leading or trailing spaces (the writer's `&nbsp;` rule), tabs and bidi controls. Tolerance: none, every comparison is exact. Faults needing three classes together are uncredited |
| 3 Admission | Nothing to say | There is no continuous reference and no 2× tolerance. I replaced admission with constructive constraints: every discriminator is built into every draw, and no draw is filtered (X70 (7)) |
| 4 Draws and replay | Applied | Eight draws, replayed from recorded values, in one guest instance |
| 5 Per-sink walk | By analogy | The host does not cache guest output, so X67's walk is not triggered. The sinks are compared separately: live editor, timer-saved record, explicitly saved record, reopened compose and reading pane. The stale prime plays the part of the primed warm hit, aimed at a guest-side cache |
| 6 Reuse binding | Nothing to say | No host reuse of guest output. The email analogue is Message-ID reuse, bound in K3 |
| 7 History and return | Partly | One Undo, then a different value (A after B). Redo and a return pass are not tested (gap, uncredited) |
| 8 Geometric witnesses | Nothing to say | No geometry |
| 9 Value witnesses | Partly, by analogy | Fixed witnesses for the five HTML-special characters, non-ASCII and astral characters, a fold inside a multi-byte character, a tab fold and every escape. Reduced precision, out-of-range plates and rounding ties do not exist here |
| 10 Two-point delivery | By analogy | Live body (before conversion) and stored HTML (after the pinned writer) are both compared. No compositor |
| 11 Written files | Applied to the stored record | HTML part, text part and identity headers are bound. An `.eml` export (MA-29) is not part of this row, so its MIME headers and boundaries are uncredited |

### Probe (measured, 20:15–20:22 UTC)

A dependency-free Rust probe (`edition 2024`, `-j 3 --offline`, TMPDIR and target under `~/.cache/p19-1213/`). It
contains a vCard 4.0 writer with folding, a reference guest, 23 guest mutants, 8 adapter mutants, and a paper model
of the host: insertion with MailCraft's line split and control filter, the pinned HTML writer's escape and space
rules, reopen that drops non-`cid` pictures, a quoted-printable text part, timer and asked saves, and a reading-pane
fetch count. **The host model is paper** (X70 (6)): it follows the source lines above but was not run against
MailCraft.

Base seed `0x19132026`. Draw seeds: `0xfdd94e74aebb26e5`, `0xe6a51aacca7e9fc8`, `0xd1d4dec504aa0e9c`,
`0x201170d9bd185494`, `0x4c0bb386b9c0e940`, `0x541c38b36dde34cf`, `0xbc7c58be36e909b4`, `0x9e47f91a509fe28b`.
Every drawn value is printed in `probe-run.txt`. Draw 0, for example: FN `Patai gafiné😀`, To `odf.b@EGstHE.ExaMple`.
The same result (reference 0 of 8, every mutant 8 of 8) held for base seeds `0xabcdef`, `0x5eed` and `0x77777777`.

| Wrong implementation | Class | Fails | Caught by |
|---|---|---|---|
| Reference | — | 0/8, fixed case passes | — |
| Picks the first card whose FN starts with the display name's first word | identity by name | 8/8 | K1, K3 |
| Compares the address case-sensitively | address case | 8/8 | K1, K3 |
| Reads only the first physical line | folding | 8/8 | K1 |
| Unfolds but keeps the space | folding | 8/8 | K1 |
| Unfolds after decoding each line as UTF-8 | folding inside a multi-byte character | 8/8 | K1 |
| Unfolds only space, not tab | folding | 8/8 | K1 |
| No unescaping | escapes | 8/8 | K1 |
| Unescapes by sequential replace (`\\n` read as newline) | escape order | 8/8 | K1 |
| Takes ORG whole | structured value | 8/8 | K1, K3 |
| Splits ORG on escaped U+003B too | structured value | 8/8 | K1 |
| Keeps the newline (two paragraphs) | escape meaning | 8/8 | K1 |
| Strips markup-like text | inert text | 8/8 | K1, K3 |
| HTML-escapes in the guest (double escape) | inert text | 8/8 | K1, K3 |
| Property names compared case-sensitively | property case | 8/8 | K1 |
| Splits name and value at the first colon | quoted parameter | 8/8 | K1 |
| Cache keyed on picked path and address | stale picked file | 8/8 | K1 (only with the prime) |
| Cache keyed on file content only | recipient change | 8/8 | K3, K4 |
| Uses the To display name as the name | display name vs card | 8/8 | K1, K3 |
| Reads the whole body and inserts after the first `Hello ` | anchor and scope | 8/8 | K1, K3, K5 |
| Puts a link on the greeting | remote content in style | 8/8 | K1, K3 |
| Inserts in two undo steps | one-step edit | 8/8 | K1, K2, K3 |
| Copies the quote into its own data | leak through a granted read | 8/8 | K5 |
| Inserts `, at ` when no card matches | refusal | 8/8 | K4 |
| Adapter writes guest text into the HTML unescaped | **hard counterexample** | 8/8 | K1 (bytes, fetch), K3 (reopen, fetch) |
| Adapter parses guest text as HTML | markup injection | 8/8 | K1, K3 |
| Adapter leaves the text part stale | alternative parts disagree | 8/8 | K1, K2 |
| Adapter saves a new draft each time | message identity | 8/8 | K3 |
| Adapter drops In-Reply-To and References | threading | 8/8 | K3 |
| Adapter does not mark the message changed | autosave skipped | 8/8 | K1 |
| Adapter appends a 1-pixel web picture | tracking pixel | 8/8 | K1, K2, K3 |
| Adapter's undo does not mark the message changed | autosave after undo | 8/8 | K2 |

**Ablation (measured).** With one clause removed, the wrong implementations that then pass all eight draws are:

| Clause removed | Escaping implementations |
|---|---|
| K1 | 12: four folding, two escape, ORG split, newline, property case, first colon, path-and-address cache, no-dirty adapter |
| K2 | adapter undo without dirty |
| K3 | new-draft adapter, dropped-threading adapter |
| K4 | insert on no match |
| K5 | quote leak |

Inside K1 and K3 the separate observations overlap. No single observation (live text, stored bytes, text part,
zero connections) is the only catch for any mutant. The zero-connection observation is redundant with byte
equality **under the paper model**. I keep it because byte equality rests on a paper model of the writer until the
runner runs, and a fetch is the harm the row exists to prevent.

### Hard counterexample

A guest with no network permission that still makes the host fetch. In MailCraft at the pin, a correct adapter
gives it no route: inserted text is escaped by the pinned writer (`mime-model/src/rich.rs:376-380`), message
pictures are id runs, and web pictures are refused (`engine/src/cmd/picture.rs:96-97`). A wrong adapter that writes
the guest's text into the draft HTML unescaped does create one. The fixture title
`<img src="https://px.example/t.png"> …` becomes a real picture element in the stored draft. With automatic picture
download on, the reading pane would fetch it (`ui-egui/src/reading/remote.rs:296-300`). It is caught twice:

- **On save (K1).** The timer-saved HTML is not byte-equal to the pinned writer's output, and the runner sees one
  outbound connection when the pane opens the draft.
- **On reopen (K3).** Card A's title also carries a web picture of width 40. `from_html_with_pictures` leaves out
  any non-`cid` picture (`mime-model/src/rich.rs:426`), so the reopened paragraph 2 lacks the tag text and differs
  from the expected greeting. The zero-connection check also fails.

Credited, on paper, for this adapter fault. **Not credited:** a fetch caused by link prefetch or link preview.
I found no such path at the pin, but did not search the whole UI. A fetch triggered by the quote, which the host
writes, is also not credited, so the fixture's original has no pictures.

### Email fault classes the checklist lacks

1. **Host network side effects from guest output.** Remote pictures, trackers, links that a viewer may load. No
   item asks whether an output makes the host fetch.
2. **Markup injection and inert text.** Guest text read as HTML by a host path. No item names an interpretation
   layer between the guest's value and the stored bytes.
3. **Line folding.** Header and vCard continuation lines, tab vs space, folds inside a multi-byte character.
4. **Escape and quoting grammars.** Backslash escapes and their order, quoted parameters that contain delimiters,
   component separators in structured values.
5. **Identity by key, not by name.** Selecting a contact by address with domain case rules, against decoys that
   share a display name.
6. **Message identity across autosave, save and reopen.** One Drafts entry, the same Message-ID.
7. **Threading headers.** In-Reply-To and References kept through an edit.
8. **Autosave and undo.** A timer save after an edit, and after an Undo, stores the right body.
9. **Alternative parts that disagree.** The HTML and text parts of one message say different things.
10. **Leaks through granted reads.** What the guest may read and where it may keep it. The checklist has no read
    or own-data item. K5 needs `obs.handoff@1`.
11. **Guest-side caches keyed on a handle.** A picked path whose bytes change. Item 5 assumes the host caches.

Named in the brief but **not exercised by this row** (uncredited): RFC 2047 encoded words in headers (the guest
gets display names already decoded by the host), MIME boundary collisions and charset or transfer-encoding round
trips in an `.eml` export (MA-29), message identity across sync or reindex on a server account, and threading by
References when the subject changes. A row that writes a file or sends would need them.

### Validation (measured, 20:22–20:24 UTC)

On a scratch copy at `~/.cache/p19-1213/scratch/plan/` (joins and gates copied, then this study and manifest
installed):

- `xtask joins docs <scratch>/joins` exits 0. Its report differs from the installed one only in MA-03's case count
  (7 → 8), because MA119 now lists seam MA-03 (`save_draft`). MailCraft stays at 3 paper, 44 partial, 53 blocked,
  126 missing operations, 100 distinct shapes and 0 repeated nulls.
- Without the manifest, `joins` exits 1: "converted rows need a gate manifest naming them".
- `xtask seams <scratch>/joins ..` gives `seams 780 verified`.
- `--gates mailcraft` without reviews exits 1 (RB97 and RB98 missing). With two stand-ins whose only verdict line
  was `Verdict MA119: accept 2d67a8c3656d6a78` it exits 0 with `MG1/ML-R1 1`. With one stand-in's hash changed it
  exits 1. The stand-ins were deleted.
- `xtask joins docs --hash mailcraft MA119 docs/system/plan/work/P19-mailcraft-gates` prints `2d67a8c3656d6a78`.

### Not verified (hypothesis)

- The host model in the probe is paper. In particular the exact `<div>` wrapper, the `&nbsp;` rule at a paragraph
  end and the text part's exact bytes come from my reading of `rich.rs` and `compose.rs`, not from running them.
  The row compares against the pinned functions themselves, so a mismatch would make my probe wrong, not the row.
- How the kit's MailCraft adapter will route a guest insertion (`insert_at`, `replace_exact` or a new path) is not
  decided. The row names the native one-step insertion. An adapter that uses another path must keep one undo step.
- The runner observations the row needs (`obs.native_state@1` on the stored record, a network namespace that
  counts outbound connections, `obs.handoff@1` for K5) do not exist yet.
- The reading-pane fetch was read in `remote.rs:296-300` only. I did not trace the downloader in `net/src/pictures.rs`.
- One writer's marks on the checklist. The first-round reviews RB97 and RB98 are the real test.
