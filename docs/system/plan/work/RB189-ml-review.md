# RB189 · MailCraft MA119 round 5 correctness

13 December 2026, 22:47–23:00 UTC · RB189, Opus High. Reviewed the hashed row
([mailcraft.tsv](P19-mailcraft-gates/mailcraft.tsv), MA119), the manifest
([gates-mailcraft.tsv](P19-mailcraft-gates/gates-mailcraft.tsv)) and the committed report, top section "Round 5"
([report.md](P19-mailcraft-gates/report.md)), at plugins-home `d7aa9a632e1c`. The prescribed
`xtask joins docs --hash mailcraft MA119 docs/system/plan/work/P19-mailcraft-gates` printed `19438bc30d6fa603`.
MailCraft source is pin `d5f3bbfe5aca`, read with `git --no-lazy-fetch show`. No build ran in an app checkout. No
writer scratch was read.

Probe: `~/.cache/rb189-1213/probe/src/main.rs`, SHA-256
`874c49c7ccb199dd0de0958e70f7cd2a865103866ec66b4192e4aa5bb4e79e15`. It has no dependencies and no comments. It was
built with `TMPDIR=~/.cache/rb189-1213/tmp CARGO_TARGET_DIR=~/.cache/rb189-1213/target cargo build --release --offline
-j 3`. Output: `~/.cache/rb189-1213/run.txt`, SHA-256
`1be01c8cd8dea850d295a70a83d929980fb4ab2a034a3b0b716f2adb316d5841`. The probe ports the pinned `is_valid_email`,
`Address::parse`, `parse_list`, `full` and `format_list` (`crates/model/src/address.rs:8-15, 31-83, 91-97, 151-153`).
It also holds a small vCard 4.0 reader (byte unfold, then UTF-8, then name, group, parameters and unescape) and the
row's matching policy as the reference guest. The host model and F's cards are reduced: F's titles are short
stand-ins, not V1's bytes. The probe writes `params.vcf`, U0 and U1 and reproduces the report's hashes for all three
(`a84a0171…`, `1e7923df…`, `f98fc01f…`, measured).

## Answer

**Yes. Three wrong implementations, or groups of them, pass with probability 1.** Two are wrong guests that the row
credits and no case catches. The third is a K19 schedule that a correct guest fails. All eight draws use the same
fixed serialiser and one compose per draw, so none of the three depends on the seed.

| # | Fault | Deciding clause | Status | Tag |
|---|---|---|---|---|
| 1 | A cross-compose cache keyed by the projected To entry (display name and address) | K19 | passes K19, so it passes everything | measured + source |
| 2 | K19 expects D7's paragraph 2 to read `Hello Pat Byrne, …`, but a native Reply D7 starts with no own text | K19 | a correct guest fails, so the case is infeasible as written | source |
| 3 | A guest that depends on property order (snapshot at the matching EMAIL, or positional fields) | none | passes F, K1 to K19 and all draws | measured + paper |

The hard counterexample from the brief is caught. RB160 (1) to (4) and RB161 are closed. RB160's cache finding is
closed only for the variant the writer modeled (finding 1).

## Findings

### 1. K19 misses the most natural cache key (measured, source)

**Inputs.** Compose 1 is D6 with the To line set natively to `pat.b@ZEPHYR.example`, which has no display name.
Compose 2 is D7, a native Reply to M0. Its To line comes from `format_list(&to)` (`cmd/compose.rs:838`) with
`to = [m.from]` (`cmd/compose.rs:782`). M0's From is name `Pát B. (Sales)` and address `pat.b@ZEPHYR.example`.
`Address::full` quotes a name that has parentheses (`address.rs:95-96`). So D7's To line is
`"Pát B. (Sales)" <pat.b@ZEPHYR.example>`, and its projected entry is `{name: "Pát B. (Sales)", email:
"pat.b@ZEPHYR.example"}` (measured: `run.txt` "D7 native To line").

**Fault.** The guest serves the current file within one compose. In a later compose it reuses the last card it
stored under the key (picked path, projected To entry). The native `Address` derives `Eq` and `Hash` over both name
and email (`address.rs:18-23`), so keying by the entry is the obvious choice. Compose 1 stores the key
(fresh.vcf, "", pat.b@ZEPHYR.example). Compose 2 looks up (fresh.vcf, "Pát B. (Sales)", pat.b@ZEPHYR.example), misses,
reads U1 and greets `Pat Byrne, New role at Zephyr`. That is K19's expected text (measured: "cache keyed by (path,
projected entry name+address) … PASSES K19"). The writer's `GCrossComposeCache`, keyed by path and address only,
fails as reported (measured).

**Nothing else catches it.** K19 is the only clause with two composes. K1 changes the file within one compose. Each
draw draws its own addresses (report.md "Calls in order", steps 2 and 8). The case 3 reopen changes the To line to
another address. So the fault passes F, K1 to K19 and all eight draws: probability 1.

**Fix.** Use the same To line in both composes. Either set compose 1's To line to D7's native line
`"Pát B. (Sales)" <pat.b@ZEPHYR.example>`, or have the owner set D7's To line natively to `pat.b@ZEPHYR.example`
before the guest runs. With either change, both cache keys fail (measured: "compose2 if compose1 used D7's To
line … fails" for both keys).

### 2. K19's D7 has no paragraph 2 (source; infeasible as written)

The row's guest writes after the caret. It does not write `Hello`. Case 1 turns paragraph 2 `Hello ` into `Hello Pát
Byrne, …`, and the null says a do-nothing guest leaves `Hello` and one space. D6 is given "draft D's starting text,
caret and quote". D7 is not. It is "a native Reply to M0", and the row gives it no typed text. At the pin, a Reply to
an HTML message with Quote on Reply on (the default) and no signature starts with an empty own body:
`let body = if quoting && quote.is_none() { … } else { String::new() }` (`cmd/compose.rs:802, 825`). The quote is
carried apart from the body (`cmd/compose.rs:806-823`). So D7's own text is one empty paragraph with the caret in it.
A correct guest's first delivery is paragraph 1 `Pat Byrne, New role at Zephyr`. That does not equal "D7's live
paragraph 2 reads Hello Pat Byrne, New role at Zephyr", so the reference fails K19. K5's input, "paragraph 2 up to
the caret", is also undefined for D7.

**Fix.** Before the guest runs, the owner types D's starting text into D7 (paragraph 1 `Hello all, see below.`,
paragraph 2 `Hello ` with the caret at its end), as D6 does. The report flags this route as not run ("Not verified").

**Drafts check (source; feasible).** At the pin, `compose.discard` removes the compose's draft whatever saved it
(`cmd/compose.rs:2712-2717`). `compose.close` with `discard` removes a draft that only background saves made
(`cmd/compose.rs:2687-2702`). So discarding D7 leaves no Drafts entry, and a correct host does not fail on this. But
the row only asserts "Drafts still holds exactly one message for D". D was last touched in case 4, so that check says
nothing about D7. A host that keeps D7's background-saved draft after Discard would pass it. This is a native
behaviour, not a guest or host fault, so it is not counted above. Asserting "no Drafts message for D7, and exactly one
each for D and D6" would make the sentence say what the report intends.

### 3. Property order is never varied (measured, paper)

On every card in the row and in the generator, the properties are in this order: FN, TITLE, ORG, then the EMAILs.
That holds for the serialiser that writes F and all draws (report.md "Serialisation": `BEGIN`, `VERSION`, `FN`, title,
`ORG`, `EMAIL`, `END`). It also holds for K6, K7 (the bytes report.md prints), K10, K11, K13, K14, K17, K18 and K19,
as the row lists them. K10 varies property-name case and groups, and K13 varies the position among EMAILs. Nothing
moves FN, TITLE or ORG relative to EMAIL. RFC 6350 does not fix property order (public, RFC 6350 §3.3 grammar: a card
is `*contentline` between BEGIN and END). The row credits "vCard 4.0 in UTF-8 (RFC 6350)". Neither the credited
ranges nor the uncredited list mention property order (checked: no "order", "TEL" or "other property" text in the
acceptance cell).

Two wrong guests (measured on `params.vcf` and the F stand-in; paper for the rest):

- `SnapshotAtEmail`: a streaming reader that keeps the last FN, TITLE and ORG it has seen. When an EMAIL matches, it
  records them for that card. It still scans every card, so it counts matches correctly. It equals the reference on
  all 8 K17 and K18 lookups and on F's T, A and U0 lookups. On `reordered.vcf` (one card: `EMAIL;TYPE=work:pat.b@zephyr.example`,
  `ORG:Org;Unit`, `TITLE:Post`, `FN:Kai Lane`; SHA-256 `76e2bb80f39cad2c9728546873c2bbb24f50934fd565c880e2ca6ff5a8f2b5eb`)
  with To `pat.b@ZEPHYR.example`, it greets `,  at ` where the reference greets `Kai Lane, Post at Org`.
- `Positional`: reads FN, TITLE and ORG as the first three properties after VERSION. It ignores names, so name case
  and group prefixes do not matter to it. It equals the reference on the same fixed lookups. On `reordered.vcf` it
  greets `pat.b@zephyr.example, Org;Unit at Post`.

For every card the row and its draws hold, property order is fixed. On such cards both guests read the same FN,
TITLE and ORG as the reference. So they pass F, K1 to K19 and all eight draws with probability 1 (paper argument from
the row's card lists; measured on the lookups above). Exports that put EMAIL or TEL before ORG and TITLE are common
(hypothesis, not checked against any product).

**Fix.** Either add a fixed witness with the card properties in other orders, or declare non-canonical property order
uncredited. A witness should hold at least EMAIL before FN, TITLE and ORG, and ORG before TITLE, in one card with a
correct greeting, plus a second card whose duplicate EMAIL comes before its FN, for `ambiguous`. A declaration needs
the reason on the hashed line.

## Check-first items

**1. K15 to K19 against their named faults and nearest variants.**

| Variant | Result | Deciding lookups (measured) |
|---|---|---|
| Host splits at every comma and U+003B | fails | K15 p = 0, 1, 2, 3, 5 |
| Host splits only on the last comma (`rsplit_once(',')`, quotes ignored) | fails | K15 p = 0, 2, 3, 5 |
| Host lets `\"` end a quoted name | fails | K15 p = 2 |
| Guest uses PREF on any property (TEL as well as EMAIL): when a card has any PREF property, it tests only properties with PREF | fails | K17 j1, j2 (`missing`). A `TEL;TYPE=work;PREF=1` witness card also gives `missing` (probe), but K17 already decides |
| Guest drops EMAILs with PREF, or tests preferred EMAILs only | fails | as the report states, K17 j0, j3, j4, j5 and j1, j2 (not re-run; the ported reference reproduces all 8 K17 and K18 expected strings) |
| Guest decodes a TITLE encoded word only for the UTF-8 charset, B form | fails | K18 l0 |
| Guest decodes a TITLE encoded word only for the UTF-8 charset, Q form only | passes K17 and K18 (0 of 8 differ) | no K18 TITLE is a UTF-8 Q word. It falls under the hashed residual "encoded-word spellings other than K18's … are uncredited", so it is declared |
| Cross-compose cache keyed by recipient address (and path) | fails | K19 |
| Cross-compose cache keyed by the projected entry | **passes** | finding 1 |

The declared encoded-word residual is wide. K18 covers 4 of the 12 cells of field (FN, TITLE, ORG) × form (B, Q) ×
charset (UTF-8, ISO-8859-1): TITLE-B-UTF-8, TITLE-Q-ISO, FN-Q-UTF-8 and ORG-B-UTF-8. It is on the hashed line, so it
is legal under amended X70 (2). It does not block.

**2. K19 feasibility.** At the pin, discarding D7 leaves no Drafts entry (`cmd/compose.rs:2712-2717`), so that part
does not fail a correct host. But the row asserts the count for D, not D7, and the greeting clause is infeasible
(finding 2).

**3. Quoted-local-part residual.** It is on the hashed line, with the example and the reason. Measured: `parse_list`
gives one entry `pat,b"@zephyr.example`, and `is_valid_email` accepts it. The source walk is right. No angle
brackets, and no wholly quoted form because the line ends in `e`. Then `trim_matches('"')` removes only the leading
quote (`address.rs:36-50`). The report's citation "47-50 strips only the leading quote" slightly mixes the
wholly quoted branch (47-49) with line 50, but the conclusion holds. The residual is no wider than needed. It names
only addr-specs with a quoted local part. Earlier rounds credited none: their local parts are ASCII letters, digits
and dots, plus K14's unquoted non-ASCII ones, and K15's quotes are around display names, not local parts. It
uncredits no address an earlier round credited.

**4. X71 crossing with compose history.** K15 to K19 are not crossed with Undo of a recipient edit or with a draft
reopen. The row covers those pairs only by its general "Every other pair … uncredited" and the K15 to K19
fixed-witness sentence. Under X71, unproved pairs may be declared uncredited, so this does not block. One related
point is measured: the reopen writer `format_list` (`Address::full`, `"; "` joins), read back with `parse_list`,
returns K15's six entry lists unchanged, display names included. So a reopened K15 draft would project the same list.
That would support a factorisation invariant if the writer wants to credit K15 × reopen later. Whether
`compose.undo` steps back To-line edits at the pin was not checked.

## Hard counterexample: case-insensitive whole-address dedup

The host merges To entries whose addresses are equal ignoring ASCII case, so `Pat@zephyr.example` and
`pat@zephyr.example` become one. **Caught (measured).** In the K12 sample, it fails T then Tl (domain case only),
T then T, Tn then T, and Z then Zu. All four refuse `several` in the reference, but this host greets or returns
`missing`. In K16, it fails c = 1 to 5. Local-part case is not left as a declared gap. The row credits local parts
byte for byte ("every letter's case kept"), and K16 binds lists whose entries differ only in local-part case.

## Earlier findings

| Finding | Round 5 | Status |
|---|---|---|
| RB160 (1) To split at every comma | K15 plus `obs.handoff@1` binding | closed (measured) |
| RB160 (2) PREF EMAIL dropped | K17 j0, j3, j4, j5 | closed (reference reproduces K17, report's counts not re-run) |
| RB160 (3) preferred-only | K17 j1, j2 | closed, and the any-property variant also fails (measured) |
| RB160 (4) encoded-word TITLE decoded | K18 l0, l1, plus the residual | closed for the named fault. The Q-only UTF-8 variant is declared |
| RB160 cross-compose cache | K19 | **not closed**: findings 1 and 2 |
| RB161 K12 local-part case-twin cell | K16 and the class table | closed (measured: `GCaseMergeHit`-style host and guest both fail K16) |

## Limits

- The host, reader and saver are paper. I did not run MailCraft. The D7 body and To come from reading `respond` at
  the pin. The Drafts behaviour comes from reading `close` and `discard`.
- I did not re-run the writer's 79 wrong implementations or the eight draws. My F model uses stand-in titles, not
  V1's bytes. Finding 3 rests on the row's and report's card lists, not on a full replay.
- I did not open RFC pages this session. The RFC 6350 order point is from the grammar as I know it (§3.3), so treat
  it as excerpt-level.
- I did not check whether `compose.undo` covers To-line edits.

Verdict MA119: reject 19438bc30d6fa603
