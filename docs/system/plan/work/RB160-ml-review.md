# RB160 · MailCraft MA119 round 4 correctness

13 December 2026 UTC · RB160, Sol High. Reviewed the [hashed row](P19-mailcraft-gates/mailcraft.tsv#L84),
[gate manifest](P19-mailcraft-gates/gates-mailcraft.tsv#L2) and [committed writer report](P19-mailcraft-gates/report.md#L3)
at plugins-home 100a98754004. The prescribed xtask printed `cb3a323802707618`. App source references use MailCraft
`d5f3bbfe5aca`, read with `git --no-lazy-fetch show`.

**Yes. A wrong host and wrong guests can pass all eight draws with probability 1.** Four measured faults give
the same projected list or greeting/refusal as the reference on all 528 modeled lookups. Each differs on a
legal input within the row's scope. The held generator cannot emit the triggering display-name punctuation,
EMAIL parameter or TITLE syntax at any seed. The rest of the host and guest can use the reference, so the
history, saved records, reading opens and null also agree. The null leaves paragraph 2 at `Hello `.

## Passing implementations inside the credited scope

| Fault | Extra input | Reference → fault |
|---|---|---|
| Host splits To at every comma before projecting entries | On unchanged F/V1, enter `"Byrne, Pát" <pat.b@ZEPHYR.example>` with the other lines empty. It is one valid entry with the same mailbox. | Pát Byrne greeting → `several` |
| Guest drops EMAIL properties carrying PREF | Use a CRLF UTF-8 vCard 4.0, FN `Kai Lane`, TITLE `Post`, ORG `Org;Unit`, one `EMAIL;TYPE=work;PREF=1:pat.b@zephyr.example`. To is F's bare target. | `Hello Kai Lane, Post at Org` → `missing` |
| Guest chooses preferred EMAILs before testing addresses | Use the same card with `EMAIL;TYPE=work:pat.b@zephyr.example` and `EMAIL;PREF=1:other@zephyr.example`. | Same greeting → `missing` |
| Guest MIME-decodes encoded-word-shaped vCard TITLE text | Use the same card with an ordinary EMAIL and literal `TITLE:=?UTF-8?B?w7w=?=`. | Literal `=?UTF-8?B?w7w=?=` in the greeting → `ü` |

**Source.** The To example preserves every byte of the address and changes only the projected display
name. `crates/model/src/address.rs:30–50,59–83,110–113` parses it as one valid entry. The native test
`lists_split_outside_quotes` already uses this form at `address.rs:188–191`. The row credits
`Address::parse_list`, and none of K12's three display-name residuals concerns a one-entry To line.
K9 and K12 use Pát B. (Sales) for the named F address, K6 and K10 use simple names, and held names are
`Pat` plus letters and ` B. (Sales)`. No comma occurs inside a scheduled display name. Bind the actual
projected list with `obs.handoff@1` on an extra one-entry witness. A false `several` fails the functional
lookup when that input is issued. [K12 inputs](P19-mailcraft-gates/report.md#L54) ·
[RN2 handoff](RN2-runner-contract.md#L34)

**Public excerpts, accessed 13 December 2026 UTC.** PREF is a separate optional EMAIL parameter.
The single-property counterexample keeps the
credited work TYPE, one matching property in position one and one matching card. K13 never writes PREF.
A property preference affects neither card identity nor the promised FN, TITLE and ORG output. When both
the work property and the preferred property hold the same matching address, either choice gives the same
greeting in the probe. One needs the preferred nonmatching control to distinguish choosing a property
first from testing all EMAILs. The listed TYPE exclusions leave a valid PREF on a work EMAIL in scope.
[RFC 6350 §5.3](https://www.rfc-editor.org/rfc/rfc6350#section-5.3) ·
[RFC 6350 §6.4.2](https://www.rfc-editor.org/rfc/rfc6350#section-6.4.2) ·
[K13 constructor](P19-mailcraft-gates/report.md#L99)

**Public excerpts, accessed 13 December 2026 UTC.** Quoted-printable and base64 transfer decoding
of contact text from legacy versions is
outside the UTF-8 vCard 4.0 claim. RFC 2047 encoded words are for mail headers. A vCard 4.0 TITLE
that happens to spell an encoded word is legal plain text. K7 and K11 have no such literal, and
the held titles' template cannot generate one. The row excludes older encodings and specified
folds. Its text oracle still needs to preserve this v4 string. [RFC 6350 §6.6.1](https://www.rfc-editor.org/rfc/rfc6350#section-6.6.1) ·
[RFC 2047 §5](https://www.rfc-editor.org/rfc/rfc2047#section-5)

## Requested controls

**Measured.** All six RB140 guests fail on fixed inputs. Counts are differences inside the deciding
clause. Each fixed discrepancy makes the eight-draw pass probability 0.

| Wrong behavior | Deciding clause | Differences |
|---|---|---:|
| Check for any hit before counting To entries | K12, e.g. Z then W | 16 |
| Deduplicate adjacent byte-equal To entries | K12, e.g. T then T | 12 |
| Read only TYPE=work | K13, e.g. only the home property matches | 72 |
| Search at most the first two EMAILs | K13, e.g. first matching property at position 3 | 48 |
| Count matching properties as cards | K13, one card with two matching properties | 16 |
| Compare Unicode-lowercased domains | K14, a = 0 and 1 | 2 |

- **Duplicate To plus Cc passes and is explicitly uncredited.** With To T twice and Cc A the
  model host wrongly projects one entry and the guest greets Pát. The reference returns `several`.
  K9 has nonempty Cc with no repeated To entry. K12 has repeated To with empty Cc. The hashed
  line expressly excludes K12 lists crossed with Cc, Bcc or Reply-To. The row's guest input has no
  Cc value or count. The measured fault changes host projection. [Hashed row](P19-mailcraft-gates/mailcraft.tsv#L84)
- **Fold domain only passes as the reference.** The row requires ASCII domain case folding and
  exact local-part bytes. A guest that also folds local ASCII case fails 16 K6, 33 K10 and 32
  K13 lookups. One that applies Unicode domain lowercasing fails the two K14 controls above.
- **Decode before unfolding fails.** K7's actual bytes split UTF-8 in FN and in the two-, three-
  and four-octet TITLE characters. They also split text escapes. Unfolding first yields
  `Wén Øy` and `ü-中-😀` in the expected greeting. With a physical-line decoder the byte pair for
  ü gives `Ã¼`. K1 also splits that character in F. The pin's vCard `parse_bytes` calls
  `text_from_bytes` before `parse` (`crates/vcard/src/read.rs:81–85`, `lines.rs:47–70,100–105`).
  The probe exercised the order with a byte fallback model. RFC 6350 requires writers to keep each
  character intact and asks readers to recover improperly split sequences. The row expressly
  includes that recovery. [RFC 6350 §3.2](https://www.rfc-editor.org/rfc/rfc6350#section-3.2)

## History, freshness and admission

**Source.** `compose.undo` and `compose.redo` register no step count at
`crates/engine/src/cmd/format.rs:37–38`. Lines 297–318 delegate to `undo_writing` and
`redo_writing` for a message. They exit on the first applied step
(`crates/engine/src/cmd/compose.rs:1771–1805,1809–1850`). The body moves one text and
selection snapshot between stacks (`crates/model/src/rich/body.rs:738–758`).
`edit.undo` and `edit.redo` are separate one-step mailbox operations
(`crates/engine/src/cmd/edit.rs:26–43,87–113`). There is no multi-step composer command to issue.

**Paper.** K2 calls one Undo and one Redo and compares each live body and its first resulting timer
save (G2 and G3). K3 issues one of each before the first corresponding Save Draft comparison
(G5 and G6). Those are first stored deliveries. A transient first live delivery on K3's manual
route needs `obs.first_delivery@1` and `obs.native_state@1`. K2's additional Undo resets the
fixture and omits a new stored comparison. K7 and the lookup sweeps issue cleanup Undo after
success and no Redo of their own. The pinned snapshot exchange explains text independence on the
native path. There is no separate measured Redo delivery on those inputs. [X71](../LEDGER.md#L660) ·
[RN2 first delivery](RN2-runner-contract.md#L33)

**Measured and paper.** K1 catches a guest that always reuses the original card after the picked
path changes. V0 and V1 have equal mtime, a fresh acquisition, the same recipient and different
greeting text. A two-compose variant escapes. It serves the current file within one compose, then
reuses the last card when the next compose in the same app session asks for the same To at the
same picked path. The fixed and held replacements are within one compose. K3 edits To within the
same compose. K4 reopens with an absent To, and the held runs move from a `.z@` local part to a
`.b@` local part at draw boundaries. K8 opens copies in the reader, without a guest lookup in a
second composer. My file probe rewrote a CRLF v4 card in place and reacquired it. The second
compose should greet `Hello Pat Byrne, New role at Zephyr`, but the cross-compose cache gives
`Hello Pat Byrne, Old role at Zephyr`. Two compose IDs in a session are supported
(`crates/engine/src/composing.rs:16–47,50–61`). I read the blanket exclusion of unproved
pairs as withholding credit for compose identity crossed with changed card bytes. The hashed text
has no specific cross-compose freshness exclusion or witness. A first-delivery comparison on the
second compose, with the fresh bytes bound by `obs.handoff@1`, would decide it.
[Picked-file reacquisition](../../permissions.md#L880)

**Source.** M0's empty Reply-To leaves plain Reply taking its From value with the original name and
case (`crates/engine/src/cmd/compose.rs:755–785,832–847`, `crates/model/src/address.rs:90–97`).
M0's single reference becomes [r0, m0] and `RE: Order 7` is the native subject
(`cmd/compose.rs:385–388,692–703,840–847`). The HTML quote is feasible with Quote on Reply on,
which defaults to true (`cmd/compose.rs:802–825`, `crates/engine/src/session.rs:1196`). K8 now
waits for the path and revision of the successful disk save, freezes the mailbox and blobs, and
voids a mismatched copy. The pinned save report is collected at `crates/ui-egui/src/lib.rs:6974–6991`.
These address RB140's two setup findings on paper. The live downloader control and file custody
remain runner work. [K8 route](P19-mailcraft-gates/report.md#L142)

**Measured and paper.** Admission passes amended X70(7). The committed specification admits each
built draw without a catalogue or candidate query. I independently derived all eight SplitMix64 seeds
and checked every recorded To with the pinned parser and validity predicate. Each V0 and V1 target
supplies a different greeting and each absent address is legal. The report's distinct local
suffixes keep the held targets, decoys and absent addresses apart for every seed. The fixed and drawn
folded bytes are admitted under the row's explicit recovery rule. At least one paper draw exists,
and all eight recorded draws had legal recipient inputs and deciding greetings.
[Generator and admission](P19-mailcraft-gates/report.md#L288) · [Amended X70](../README.md#L79)

**Paper SDK trace.** Pick the local address book with `files::open` and read it with `file.read(range)`
under `files`. The adapter projects the pinned `Address::parse_list` result and draft anchor through
`query.project::<T>()` under `document.read`. It applies the greeting with
`tx.text()?.replace(anchor, text::Fragment::plain(value))` under `document.edit` on the detached
body, with insertion at MailCraft `crates/model/src/rich/body.rs:512`. A no-op leaves the caret's
`Hello ` and the saved text untouched. The reader's control attempt belongs to the native host.
[File read](../../sdk.md#L4270) · [Projection](../../sdk.md#L3608) · [Plain replacement](../../sdk.md#L2376)

## Reproduction and limits

**Measured.** In `~/.cache/rb160-1213/`, ran
`TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --quiet --release --offline -j 3`.
The dependency-free probe uses the pinned address functions with serialization removed, models
card selection and history state, and unfolds actual K7 and K11 witness bytes. The 528 lookups
include 32 from the committed held values and four in F, counting the stale prime in each.
The probe uses decoded card fields for most lookups. Full held file bytes and hashes, the writer's
catalogue of 72, draft HTML and MIME serialization, and live app, guest, saver, downloader and
runner behavior remain unverified. [Probe source](/home/ash/.cache/rb160-1213/src/main.rs) ·
[Address source extract](/home/ash/.cache/rb160-1213/src/address.rs) · [Probe output](/home/ash/.cache/rb160-1213/run.txt)

| Scratch file | SHA-256 |
|---|---|
| `src/main.rs` | `db8307aad6b6c81368d353316737e3fc0c2f59b640f7685ea70d6d35ce2099bf` |
| `src/address.rs` | `364534783bb13ff97366a989379f654e0d40715012d7d78bb5fdd047c1087bb3` |
| `run.txt` | `0e439f3806eb6ba999e16e0f7b5aca43f85a5f1c360ab9d6f162337028974d9b` |

Verdict MA119: reject cb3a323802707618
