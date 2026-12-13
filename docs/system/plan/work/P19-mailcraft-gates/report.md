# P19 · MailCraft MA119 converted to gate MG1/ML-R1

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
