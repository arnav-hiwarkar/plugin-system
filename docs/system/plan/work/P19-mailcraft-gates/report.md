# P19 · MailCraft MA119 converted to gate MG1/ML-R1

**13 December 2026, 20:12–20:30 UTC (from `date -u`) · Opus Medium · writer.** The first converted MailCraft row,
written with the [MX3 checklist](../MX3-x67-checklist.md#the-checklist) and X70 as amended. MailCraft source read
at `d5f3bbfe5aca` (`../main/mailcraft`, committed 2026-12-13 17:28 UTC), read-only with `git --no-lazy-fetch show`.
No build ran in the app checkout. The seam registry pins MailCraft at `fc280110faa7`, an ancestor of `d5f3bbfe5aca`.

Files: [mailcraft.tsv](mailcraft.tsv) (the installed study with only MA119 changed),
[gates-mailcraft.tsv](gates-mailcraft.tsv) (MG1/ML-R1, MA119, hash `2d67a8c3656d6a78`, reviews RB97 and RB98, not
yet written). Probe: `~/.cache/p19-1213/probe/src/main.rs`, output `~/.cache/p19-1213/probe-run.txt`.

## Result

- **Yes on paper, first-round review pending.** The reference passes. All 31 wrong implementations fail all eight
  held draws. Every clause K1–K5 has at least one wrong implementation that passes every draw once that clause is
  removed. The validator accepts the row. Whether two blind reviewers accept it in round one is not known yet.
- **The checklist fit email badly in its middle.** Items 1, 2, 4 and 11 applied directly. Items 5, 7 and 10
  applied only by analogy. Items 3, 6, 8 and most of 9 had nothing to say, because this row has no continuous
  output, no tolerance, no geometry and no host cache.
- **The checklist missed eleven email fault classes** (list below). The three that mattered most here are host
  network side effects from guest text, markup injection, and message identity across autosave, save and reopen.
  The checklist has no item for any of them.

## Choice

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

## Trace (item 1), MailCraft `d5f3bbfe5aca`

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

## The row (summary; the row text is normative)

| Clause | Step | What it observes | Unique catch (probe) |
|---|---|---|---|
| K1 case B | Stale V0 prime and Undo, then one insertion from the real file, then the timer save | Live paragraph 2. Stored HTML byte-equal to the pinned writer. Decoded text part equal to the pinned text writer. Zero outbound connections when the reading pane opens the draft with automatic picture download on | 12 wrong implementations, including the raw-HTML adapter, the no-dirty adapter and the path-and-address cache |
| K2 undo | One `compose.undo`, then the timer save | Live body back to the fixture. Stored HTML and text back to the fixture's bytes | The adapter whose undo does not mark the message changed |
| K3 case A | Native To edit, insertion for A, Save Draft, close, Edit Draft in a fresh process | Live and reopened paragraphs, quote unchanged, one Drafts entry, same Message-ID, In-Reply-To, References and Subject unchanged, zero connections | New-draft and dropped-threading adapters |
| K4 refusal | To set to an address no card holds | Typed refusal. Body, caret, undo depth and stored bytes unchanged | The guest that inserts an empty greeting |
| K5 reads | All runs | The guest reads only paragraph 2 up to the caret, the To line and the picked file, and keeps no own data | The guest that copies the quote into its own data. Under two reviews and uncredited until `obs.handoff@1` passes its control (X70 (5)) |

The stale prime is a step, not a check. Without it the path-and-address cache passes 8 of 8 draws (measured).

## Checklist, item by item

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

## Probe (measured, 20:15–20:22 UTC)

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

## Hard counterexample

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

## Email fault classes the checklist lacks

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

## Validation (measured, 20:22–20:24 UTC)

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

## Not verified (hypothesis)

- The host model in the probe is paper. In particular the exact `<div>` wrapper, the `&nbsp;` rule at a paragraph
  end and the text part's exact bytes come from my reading of `rich.rs` and `compose.rs`, not from running them.
  The row compares against the pinned functions themselves, so a mismatch would make my probe wrong, not the row.
- How the kit's MailCraft adapter will route a guest insertion (`insert_at`, `replace_exact` or a new path) is not
  decided. The row names the native one-step insertion. An adapter that uses another path must keep one undo step.
- The runner observations the row needs (`obs.native_state@1` on the stored record, a network namespace that
  counts outbound connections, `obs.handoff@1` for K5) do not exist yet.
- The reading-pane fetch was read in `remote.rs:296-300` only. I did not trace the downloader in `net/src/pictures.rs`.
- One writer's marks on the checklist. The first-round reviews RB97 and RB98 are the real test.
