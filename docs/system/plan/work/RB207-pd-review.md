# RB207 · PDFCraft PD034 round 6

13 December 2026, 22:58–23:03 UTC · PG1/PD-R1 · correctness review · [candidate line 33](P18-pdfcraft-gates/pdfcraft.tsv#L33) · hash `64d995b7e7aac41d`. I printed the hash with `tools/xtask/target/debug/xtask joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates`.

**Reject.** Round 6 closes RB179's finding. Replacing the list, putting the comment first and ignoring an indirect `/Annots` now fail C1a or C1b with probability 0. The `file.revert` text is corrected. The hard counterexample passes, but it sits inside the declared residual "lists of more than one existing entry". One wrong host still passes with probability 1, and nothing in the row declares it:

- **A host that sorts the page's `/Annots` into reading order (top to bottom).** In C1a and C1b the existing link L is at `/Rect [72 600 144 620]`, above the new comment at `[54 72 144 92]`. A host that sorts the list by descending top edge writes `[L new]` in both cases. That is the right answer, reached by the wrong rule. It writes `[new L]` whenever the existing link lies below the new comment. That input still has one existing `/Link`, unencrypted, direct or indirect, so it is in the credited scope. No residual names where the existing entry sits. Measured with the list model below.

The fix is one fixture, and it also turns the hard counterexample into a credited fail. See "Fix".

## Scope and method

Sources, read with `git --no-lazy-fetch show`:

- PDFCraft `80acbd07015b`: `crates/annot/src/lookup.rs:70–157` (`annots`, `change_annots`, `set_annots`), `crates/annot/src/create.rs:505–525` (`add_annotation` tail), `crates/engine/src/commands.rs:200–210,500–510`, `crates/engine/src/session/save.rs:135–172` (`revert`), `crates/automation/src/conventions.rs:1–40` (`no_tool_for`, `command_run`), `crates/engine/src/edit.rs:560–580`.
- craft-libs `9888a585552d`, using `git ls-tree` in `../main/craft-libs` and blobs from the Cargo git database: `crates/pdf/src/cos/document/objects.rs` (blob `12bc69f1`, verified with `git hash-object`) lines 967–982 (`add`, `allocate_num`), and `open.rs` (blob `03c427f8`) lines 193–198.
- Row PD034 at the hash above. The working-tree `report.md` "Round 6" section, `RB179-pd-review.md`, the ledger X71 row, and the Round 5 X71 table in `report.md`. I read no writer scratch directory.

**Probe** (measured): `~/.cache/rb207-1213/src/main.rs`, SHA-256 `42b9182320b7720e75cc5baba77bcc562b838f5617577c1e8ad13fb35c81e1fc`. `Cargo.toml` SHA-256 `20020e4c32e53b9e741d2cc88785b96ce54e2ec8bb3896e2d7eefff3c9b38e75`. stdout `out.txt` SHA-256 `7c25beffbd85c5a1d3694f12b160cd0d3be94b07d33b6424626005f4ad4215a6`. rustc 1.99.1, `cargo run --offline -j 3`, with TMPDIR and target inside `~/.cache/rb207-1213/`. It has no dependencies and no comments.

The probe extends P18f's list model. It adds a written-object set, so Rows can be checked. Rows passes only when the set equals `{page 1, new}` (C1a) or `{A, new}` (C1b). `/Info` and the appearance are the same for every host, so they are left out. The other checks:

- Lists: the effective list after the save equals the input's entries plus `new`, in that order.
- Graph(L): L keeps its number and content.
- The C1b page clause: page 1 keeps its reference to A and has no direct array.

The model numbers are page 1 = 6, L = 8, A = 9, new = 10.

Fixtures:

- C1, C1a and C1b as in the row.
- FixBelowA and FixBelowB: C1a and C1b with L's top edge at 60 pt, below the new comment.
- TwoEntries: page 1 with the direct list `[L, L2]`, L2's top edge at 300 pt.

| Host | Round 6 (C1, C1a, C1b) | + L below new | + two entries |
|---|---|---|---|
| Pin (append; write into A when indirect) | pass | pass | pass |
| BeforeLast (hard counterexample) | **pass** | **pass** | fail TwoEntries Lists |
| RowOrder (sort by descending top edge) | **pass** | fail FixBelowA Lists | **pass** |
| RenumberL (L redefined under a new number) | fail C1a Lists | fail C1a Lists | fail C1a Lists |
| EditL (L rewritten without `/P`, or with keys reordered) | fail C1a Rows | fail C1a Rows | fail C1a Rows |
| ArrayPlusDirectCopy (A written, plus a direct copy on page 1) | fail C1b Rows | fail C1b Rows | fail C1b Rows |
| ArrayPlusPageRewrite (A written, page 1 rewritten unchanged) | fail C1b Rows | fail C1b Rows | fail C1b Rows |
| NewArrayObject (new array object A′, page points to it) | fail C1 Rows | fail C1 Rows | fail C1 Rows |

Each fixture list is run in order, and the first failing check is named. The stdout prints every state.

## Findings by question

### 1. L rewritten, `/P` dropped or keys reordered (C1a, C1b)

All three fail.

- **Renumbered L.** It fails Lists, which requires "the input's entries by the same references".
- **`/P` dropped, keys reordered, or same content written again.** Increment makes P a byte prefix, so L's input bytes can never change in place. Any change to L has to add a row for L's number in the new section. Rows compares "the full row set" against the bound objects: in C1a the changed page, `/Info`, the new comment and its appearance; in C1b A in place of the page. An extra L row fails Rows, whether or not the new L means the same thing.

So "L is not redefined" is decided by Rows on the object row. It is neither a byte comparison nor a semantic one. Graph's "unchanged" is never reached, and the row's wording "its bytes are unchanged (Graph)" is true because of Increment. Rows decides first (probe: EditL fails C1a Rows).

### 2. Redundant direct copy on page 1 in C1b

Both forms fail.

- **A written correctly, plus a direct copy on page 1.** It fails Rows, because page 1 is redefined, and it fails the explicit C1b clause "does not redefine page 1, whose /Annots stays the reference to A".
- **Page 1 rewritten unchanged.** It also fails Rows (ArrayPlusPageRewrite).

Both are caught at the object level.

**Wording nit.** The row says copying the list into a direct `[L new]` "fails C1b Rows and Graph". Graph's exception reads "a page whose direct /Annots changed differs only in /Annots". A page whose `/Annots` changed from a reference to a direct array differs only in `/Annots`, so Graph may not fail it. Rows and the C1b clause decide. "fails C1b Rows" alone would be exact.

### 3. New residuals

Each residual is honest against the pin's logic:

- **Shared arrays.** `set_annots` writes into the referenced array object whenever it is an array (`lookup.rs:142–146`), so every page that shares it changes too. A copy-on-write host would differ only there. Declaring shared arrays is honest.
- **Inline, null and dangling entries.** `annots` copies every entry, inline dictionaries included (`lookup.rs:77–84`). `drop_apple_markup` touches inline dictionaries (`:104–117`). Wrong hosts that mishandle these differ only on such inputs.
- **Longer lists.** The append at `create.rs:520–524` does not depend on length. A host that depends on position (the hard counterexample) differs only from two entries up.
- **Encrypted or object-stream inputs.** The list logic does not depend on encryption. The writer side is already covered by C5, C6 and C11.

None is wider than the pin forces, with one exception: "lists of more than one existing entry" is broad. It gives up the whole class of position-dependent insertion, which one two-entry fixture would credit (see Fix).

Two smaller gaps, neither decisive:

- An indirect `/Annots` that points to something other than an array (null, a free object or a dictionary) takes the direct branch at `lookup.rs:147–153`. "null or dangling entries" names entries, not the `/Annots` value itself.
- "object-stream inputs" should probably read "xref-stream or object-stream inputs". C2s and C11 put the pages in an object stream, but no case there has an existing list.

### 4. `file.revert` and X71

This is consistent with X71, on my reading. X71 asks for "every applicable history operation the pinned host exposes as one command" and says to "Name unavailable operations uncredited and withdraw the closure claim for any affected class".

- `file.revert` is a one-command, multi-step return to the saved state (`commands.rs:205`, enabled with Undo at `:506`; `save.rs:139–170`).
- The runner reaches native commands through `command_run`, and `command_run` answers "has no headless tool" for it (`conventions.rs:13–16,28–29`). So the runner cannot issue it.
- The row names it uncredited, places it first among the history residuals, and limits credit to "the single-step commands exposed by the pin, and only the listed grouped save checkpoints". That is the withdrawal X71 asks for.

If the gate owner reads "exposes" as the GUI rather than the runner, X71 would require issuing it, and the row would need a runner GUI path. That path is not verified, the same limit RB179 stated. The ledger X71 row still lists PDFCraft as single-step only, following X71r. That is a ledger error, not a row error.

**RB179 closed?** Yes, for everything RB179 named:

- `[new]` fails C1a and C1b Lists.
- Prepending fails Lists.
- Ignoring an indirect list fails C1b Lists.
- The false sentence about multi-step history is removed.

### Hard counterexample

Appending correctly to one entry but inserting before the last entry of a longer list passes with probability 1. No case adds a comment to a page that already lists two or more entries:

- C1a and C1b list one entry.
- C2's second placement goes to page 0, which is empty.
- C12o, C6, C11 and H add only to empty pages.
- Redo restores a snapshot; it does not append again.

The host is inside the declared residual "lists of more than one existing entry", so it is not a finding against the row. The probe confirms it passes Round 6 and fails a two-entry fixture.

### New finding: reading-order sort

RowOrder passes C1, C1a, C1b, every held draw (no existing lists) and every null, so it passes with probability 1. It fails as soon as the single existing `/Link` lies below the new comment.

The row declares no residual for that. "Existing annotations other than one /Link" covers subtype and count, not geometry. The pass needs no second axis: the new comment's position is fixed in C1a and C1b, and only L's position is never varied. So X70 (enumerate each fault axis or declare it uncredited) is not met, and the general X71 pairs sentence does not apply.

Why the class is plausible: `/Annots` order is tab order when no structure overrides it. The pin itself has a manual tab-order edit, `MoveInTabOrder` (`crates/engine/src/edit.rs:571–575`). I did not check whether it reorders `/Annots`.

## Fix

Either fix closes the finding. The first also credits the hard counterexample.

1. **Recommended: add C1c.** Page 1 has the direct list `[L1 L2]`. L1 is L at `/Rect [72 600 144 620]`. L2 is a second `/Link` with the same keys at `/Rect [400 52 470 62]`, below the new comment's `[54 72 144 92]`. Expect `[L1 L2 new]`. BeforeLast gives `[L1 new L2]` and RowOrder gives `[L1 new L2]`, so both fail Lists. Narrow the residual to "lists of more than two existing entries", and declare positions beyond these two uncredited.
2. **Minimal.** Move C1b's L below the new comment, at `/Rect [72 52 144 62]`. RowOrder then fails C1b Lists (probe: "C1b with L below only"). Alternatively, declare "the position of existing entries relative to the new comment" uncredited.

## Feasibility and other checks

- **C1a's free number.** The pin numbers new objects from `max(highest+1, /Size)` (`open.rs:198`) and skips numbers already present (`objects.rs:976–982`). The report's table says the second number is "unused (free)". If the runner writes it as a free row and `/Size` covers it, the new comment gets a number above it, and "does not contain A's number" holds. If a fixture writer leaves the number out, with `/Size` one lower, the pin gives that number to the new comment. The reference then fails its own clause, which voids the gate (X70 (6)); it does not let a wrong host through. The row should say "a free row, with /Size covering it".
- **Earlier cases.** The amended Lists, Graph and Rows clauses reduce to their Round 5 text when the input has no `/Annots`, and every earlier case has none (paper, checked against the row text).
- **Seed.** Generator, admission and draws are unchanged from Round 5. RB179 and RB180 replayed all eight. I did not replay them (limit).

## Limits

- No PDFCraft build, runner, guest or PDF bytes. All findings rest on source reading and the list model.
- I did not confirm that the runner cannot drive GUI-only commands beyond `command_run`.
- The RowOrder host is a model. I did not build it against the pin.
- I did not recompute the draws or the `((B2-0.5)-B0)-0.5` figure.

Verdict PD034: reject 64d995b7e7aac41d
