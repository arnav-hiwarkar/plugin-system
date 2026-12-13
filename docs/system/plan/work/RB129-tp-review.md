# RB129 · Text pair round 10 · correctness review

13 December 2026 UTC, 21:28–21:45. I read both rows before their reports. `xtask joins docs --hash` returns
`60f82b9b506a213d` for [WC002](P07-wordcraft-gates/wordcraft.tsv#L2) and `7ff977280db3d6e2` for
[DC063](P08-designcraft-gates/designcraft.tsv#L45). Round 10 was committed at plugins-home `f2fcac0` during the
review. Clause names (C1–C6, E1–E5, Xh, Xw, X, H, R) refer to the hashed lines.

**Reject both rows.** Each row's E3 assigns a fixed refusal code that assumes the host carries the old approval
through the edit with an edit map. The spec makes that map optional for these hosts. A host without one, which
the spec allows, refuses every one of these edits and publishes nothing. It still gets the "wrong" code on 1,783
of the 6,444 E3 scripts, including the required U+0600 control. Every other inherited fault I checked now fails,
and every count I checked reproduces.

## 1 · Hard counterexample: a correct host that fails E3

**Source.** [document-api.md:1629–1631](../../document-api.md#L1629): "Mapping is optional. The first WordCraft
offer requires the exact revision. Where an edit map is offered, …". [adapter.md:1477](../../adapter.md#L1477):
"An edit map can help form a fresh projection, never transfer acceptance." [§6, line 701](../../document-api.md#L701):
"`StaleRevision` for changed evidence and `StaleAnchor` for an unmappable target." Neither row says that its host
offers an edit map.

**The host.** At readmission it reads the approval at its stored byte offsets, because it has no edit map. The
E3 hook forges equal counters and stamps. If a stored endpoint is not a legal cut in the new text, the host
returns `StaleAnchor`. Otherwise it rechecks the evidence bytes and boundary roles and returns `StaleRevision`.
It never dispatches a split range and never publishes. This follows §6 and §7.5 word for word.

**What E3 requires.** E3 requires `StaleRevision` for a changed role when the mapped endpoints are legal. It
requires `StaleAnchor` when any *mapped* endpoint is illegal. It names "U+0600 inserted at 0 … splits at 2 … take
`StaleAnchor`" as a required control.

**Measured** (probe below, Unicode 17.0.0 from the writer's eight UCD files, whose SHA-256 values match the
report's table). The two hosts agree whenever the edit leaves the evidence in place. They disagree on every
script that moves it:

| E3 script group | Scripts | Mapped endpoint illegal | Stored endpoint illegal | Code differs |
| --- | ---: | ---: | ---: | ---: |
| Insert at 0 | 408 | 7 | 0 | **7** (row: `StaleAnchor`; host: `StaleRevision`) |
| Left replacement of S | 2,807 | 49 | 1,818 | **1,769** (row: `StaleRevision`; host: `StaleAnchor`) |
| Left deletion to edge | 7 | 0 | 7 | **7** (row: `StaleRevision`; host: `StaleAnchor`) |
| Insert at 7, right replacement, right deletion | 3,222 | 376 (WC) / 368 (DC) | same | 0 |

The seven insertions at 0 are the seven Prepend representatives: U+0600, U+070F, U+0890, U+0D4E, U+110BD, U+111C2
and U+113D1. For U+0600 the stored range [0,7) reads U+0600 + `the t`. Both of its ends are legal cuts. The
evidence has changed, so the host returns `StaleRevision`. A width-changing left replacement puts the stored
start inside a scalar or past the end of the text. For example, `b` + U+00E9 + `the the` has its stored start at
byte 2, which is inside é. So the host returns `StaleAnchor` where the row requires `StaleRevision`. The
results are the same with the WordCraft joins (`crates/doc/src/cluster.rs:43–61` at `286aa1442625`) and with
plain extended clusters for DesignCraft. The DesignCraft E3 text is identical.

**Minimal text fix (both rows).** Let E3 assert a single refusal code only on the 4,661 scripts whose stored and
mapped endpoints coincide. These include both U+0300 controls and both U+00A0 → U+00DF controls. On the 1,783
scripts that move the evidence, require a refusal under S before publication (`StaleRevision` or `StaleAnchor`),
with no split dispatch and no dispatch at stale offsets. Alternatively, record each route's edit-map offer before
candidate runs and derive the code from it. Under that rule, U+0600 at 0 is `StaleAnchor` only on a mapping route.

## 2 · Earlier passing implementations against round 10

| Implementation (source) | Round 10 result | Deciding clause |
| --- | --- | --- |
| Fresh E3 dispatch that cuts a grapheme (RB103, RB104: 106 cuts) | Fails | E3 classifies endpoints by the native caret map intersected with extended clusters. Unmappable endpoints take `StaleAnchor` and a whole-paragraph refresh. Dispatched cuts are legal by construction on a mapping route. Measured: 424 unmappable (DC) and 432 (WC with joins), as in the report's table. §1 shows that the code depends on mapping. |
| WC inherited paragraph-style noProof memo keyed by style ID (RB103) | Fails | E4 warm ancestor edit: `ProbeParaBase.chr.noProof` true→false and false→true, "Edit and Redo give the opposite state". |
| DC inherited condition list memo keyed by character style ID (RB103) | Fails | DC E4: `ProbeBase.chars.conditions` [Probe]→[] and []→[Probe], with Probe hidden. |
| Correct resolver but multibyte projection ignores inherited exclusion (RB103) | Fails | E4 crosses every single- and two-level copy with `été été` and `a𐐀z a𐐀z`. The interior prefixes, such as [6,8), are checked by bytes. |
| Single-step snapshot passing `edit.undoTo` count 2 (RB103) | Fails | Xh pairs two disjoint targets in one history and compares both scopes at first delivery. Count 2 must give B. The mutant gives P. |
| Restoring only the ID or only the ranges after Undo (RB103) | Fails | Xh retires every live item and approval on history navigation and inspects the live slot before any check. |
| Item switch plus left-role change rebinding the approval (RB103) | Fails | E5 joint arm on `the the x-red red` requires `Conflict` before role revalidation. Native credit waits for `obs.handoff@1`, and the row says so. |
| E2 one-byte carry `len_utf8(c)+u(prev)−u(c)` (RB104) | Fails | E2 `aR aR` with an astral R. Measured: `a𐐀 a𐐀` gives (0,5,11). The mutant deletes [4,10). |
| E3 `is_ascii_whitespace` role guard (RB104) | Fails | Six non-U+0020 origins. The required U+00A0 → U+00DF controls give `StaleRevision` at unchanged offsets. |
| E5 guard skipping the range check on UTF-16 conversion failure (RB104) | Fails | E5 arms on the 19-byte piece; "A conversion failure cannot waive a comparison". |
| Xh on adapter-only classes (RB103, RB104) | Feasible now | WC K/F/V, L2 G/F/V and DC N/K/F/V use their normal inverse with no history claim. |

**Paper.** For the fourth row, the cascade is now crossed with only three named texts. The row credits nothing
beyond them ("Only the three named texts and these placements earn cascade by encoding credit").

## 3 · The narrow grapheme guard

**Measured.** This guard joins a cluster only when the next scalar is in U+0300–U+036F. It fails the required
U+0600 control because it ignores Prepend. It also misjudges 392 further WC scripts (384 DC) once the native
control admits them, for example U+0483, U+0903, U+0E31 or U+200D after `e`.

**No fixture carries a regional-indicator pair, an emoji ZWJ sequence, a Hangul L|V jamo cut or an
Indic_Conjunct_Break conjunct at a dispatched or approved boundary.** A guard that applies only GB9, GB9a and
GB9b misjudges 0 of the 6,444 E3 scripts. E3 varies one scalar next to ASCII or an edge, and every other cut in
both rows is ASCII or falls between letters. C1's Hangul pieces are whole. Such a guard passes both rows. Each
row covers it with its blanket limit: only listed cells are credited, two-scalar identities fall outside E3, and
"No equivalence is assumed for a scalar property absent from E1". This escape is uncredited and does not reject
either row. I suggest stating it by name: "cut legality across RI pairs, GB11 sequences, Hangul jamo and GB9c
conjuncts is uncredited."

## 4 · Native history and X71

Round 10 admits the following to native history.

- **WordCraft:** W, S, N, Hh, G, M, Y, St and A; every warm C6/E4 style, default and override edit; Xw's
  replacements and table-language edit. These run with `edit.undo`, `edit.redo` and `edit.undoTo` counts 1 and 2,
  paired with an unrelated W (or A).
- **EffectCraft L2:** W, S, M and Xw replacements, using both `edit.history` forms, `edit.history.goto` by steps,
  id and index, and a Q′ sibling for W, S and M.
- **DesignCraft:** W, S, Hh, G, M and A; the C6/E4 edits; Xw; and three layout edits. These run Undo, Redo, Undo,
  plus save, edit and `file.revert`.

**Source.** WordCraft `crates/engine/src/session/run.rs:203–216` checkpoints every mutating command. A selection
move closes the typing group (`run.rs:519–522`), so the paired edits form distinct entries.
`edit.undoTo` calls `undo_steps(n)` (`cmd/edit.rs:22–38`).

Every Undo, Redo and one-command multi-step operation named in X71's adopted wording is issued and compared at
first delivery. **Not issued:** WordCraft `file.versions {restore}`. This is "Restore Version"
(`cmd/tools/specs.rs:76–118`). It checkpoints and replaces the whole document while reusing the open document's
id. EffectCraft `file.revert` (`c365cc90aa69` `cmd/file.rs:150–156`) is also not issued, although DC063 treats
the DesignCraft equivalent as applicable. X71 names only Undo and Redo, and both rows credit only the listed
operation cells, so this does not reject either row. The WC report's statement "No exposed navigation command is
left out" (report.md, X71 section) is inaccurate. Name both commands as uncredited, or issue them as DC063 does
with revert. A host that retires approvals on Undo but not on Restore Version passes both rows today.

**Not verified.** I did not check whether DesignCraft's `document.preferences`, `transform.resize` and
`object.textWrap` create undo entries. DC063 withholds credit for "unproved native entries" and keeps the layout
controls unqualified if they fail.

## 5 · Unicode and arithmetic checks

**Measured** with Rust 1.99.1, `char::UNICODE_VERSION` = 17.0.0, all against the UCD files:

| Check | Result |
| --- | --- |
| E1 classes, White_Space classes, line-break White_Space, non-White_Space, non-break | 414, 13, 6, 401, 408 |
| E3 non-break White_Space representatives | U+0009, 0020, 00A0, 1680, 2007, 202F, 3000 |
| White_Space scalars | 25 |
| Alphanumeric representatives, and those with a cluster boundary after `aR` before a space | 129 and 126; the excluded U+0D4E, U+111C2 and U+113D1 are Prepend letters |
| E2 `aR aR`/`aR aR aR` pieces | 6,552, all equal to (p,p+w,p+2w+1) and its shift by w+1 under an independent O |
| E3 scripts, unmappable (DC / WC) | 6,444; 424 / 432 (left 56, right 368 / 376), as in the report's table |
| E3 legal fresh dispatches | All are exactly `the the`, with [(0,3,7)] only after deletion to an edge and [] otherwise |
| Two-gap Xw states | 81 = 9 × 9. The triples (3+m,6+m,10+m) and (12+m+n,15+m+n,19+m+n) follow from the byte layout |

The probe matches Rust's frozen `char::is_whitespace` and `char::is_alphanumeric` wherever the row uses them. I
did not recompute C2, the E1 products or the eight H draws; RB103 and RB104 did so for round 9 and round 10 did
not change them.

**Runner observables.** The row honestly withholds credit pending these observables: E3's live dependency waits
for `obs.handoff@1` and `obs.native_state@1`, R and E5 native credit waits for `obs.handoff@1`, and C4's 129th
stop waits for `obs.guest_work@1`.

**Probe.** `~/.cache/rb129-1213/probe`. Run it with `TMPDIR=$HOME/.cache/rb129-1213/tmp CARGO_TARGET_DIR=$PWD/target
cargo build --release --offline -j 3`, then `./target/release/rb129` (WordCraft joins) or `RB129_DC=1
./target/release/rb129` (DesignCraft). `src/main.rs` SHA-256
`e2589bb3f2ede4027850a3549b8b171bb8a50ae80e2be8b882f1993c507fda3b`. Logs `wc.log` `a7957c49…` and `dc.log`
`17ec7b5e…`.

**Limits.** I did not check whether the pinned editors admit each of the 6,444 setups. The row records refusals
separately. I did not run any app.

Verdict WC002: reject 60f82b9b506a213d
Verdict DC063: reject 7ff977280db3d6e2
