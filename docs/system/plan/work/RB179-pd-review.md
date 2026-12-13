# RB179 · PDFCraft PD034 round 5

13 December 2026, 22:36–22:46 UTC · PG1/PD-R1 · correctness review · [candidate line 33](P18-pdfcraft-gates/pdfcraft.tsv#L33) · hash `1065b64d6ff9e012`. I printed the hash with `tools/xtask/target/debug/xtask joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates`.

**Reject.** Round 5 closes RB158. Breadth-first and object-number page order now fail both C12o requests, so their pass probability is 0. The narrowed arithmetic claim is accurate, and the empty-node residual is declared plainly. The hard counterexample is caught. One wrong host still passes with probability 1, and nothing in the row declares it:

- **A comment added to a page that already has annotations.** Every PD034 input is written with "no /Annots". No case adds a comment to a page that already lists one. A host that replaces the page's `/Annots` with `[new]`, or inserts the comment first, therefore passes every case, every held draw and every null. The pin appends to the existing list, and writes into the shared array when `/Annots` is indirect (`crates/annot/src/create.rs:520–524`, `crates/annot/src/lookup.rs:77–84,137–157`). No residual names existing annotations.

A second point needs a text fix. The row says "Multi-step as one command is unavailable". That is false at the pin, which exposes `file.revert`. An admitted draw exists: my replay, written from the report's generator text, reproduces all eight audit draws.

## Scope and method

**Source.** I read PDFCraft `80acbd07015b` with `git --no-lazy-fetch show`:

- `crates/organize/src/lib.rs:76–170` (page walk);
- `crates/annot/src/create.rs:300–525` and `crates/annot/src/lookup.rs:70–160` (adding a comment);
- `crates/engine/src/commands.rs:190–230,495–520` (command catalogue);
- `crates/engine/src/session/save.rs:1–175` (`save_bytes`, `mark_saved`, `revert`);
- `crates/automation/src/dispatch.rs:150–200`, `tools.rs:1876–1877,1900–1905` and `conventions.rs:1–110` (headless commands);
- `crates/ui-egui/src/editing/close.rs:88–96`.

I read the committed report's Round 5 section, the row, RB158, the X71 text in `X71r-review.md` and the MX3 checklist. I did not open any writer scratch directory or RB180.

**Measured.** The probe is a dependency-free Rust program with no comments: `~/.cache/rb179-1213/probe/src/main.rs`, SHA-256 `cdc9afa069b94341004a7d26dd8168e99808529a1866a9ebcd4f10bc25d13522`. Its stdout is `~/.cache/rb179-1213/out.txt`, SHA-256 `7d6f7f47e586eb1e987b483e751345ae22a74b95e4777b5dcee487fa436a518f`. It models these things:

- ten leaf-order walkers on every fixture tree the row describes, plus the hard counterexample;
- eight inheritance resolvers on the 18 C12 paths and the three C12o leaves;
- ten border-subtraction orders on all 306 fixed placements: C1–C4, the 36 C7 placements, 13 order controls, 192 C9 flush cells, 33 C10 cells, 18 C12 page-1 placements and 4 C13 pages;
- the H generator, which replays the eight audit seeds and draws 200,000 fresh admitted draws from master seed `0x5242313739000001`;
- a list model of `/Annots` before and after an add.

It does not link the pinned annotation or COS crates, and it writes no PDF bytes. "Pass" means the wrong host gives the reference result on every fixed request it touches and on every held page.

## Answers to the brief

### 1. Page order

**Measured** (section 1 of `out.txt`). The table gives the selected leaf per request on F0, F1, F4, F5, H, C12 and C12o:

| Wrong walker | Failing requests | First | Result |
|---|---:|---|---|
| Depth-first, `/Kids` right to left | 15 | F0 C1, page 1 → leaf 3 | **Fail** (C1 Lists) |
| Breadth-first | 2 | C12o page 2 → leaf 6 | **Fail** |
| Ascending object number | 2 | C12o page 2 → leaf 6 | **Fail** |
| Direct leaves first, then subtrees | 2 | C12o page 2 → leaf 6 | **Fail** |
| Index from `/Parent` links, counting each earlier `/Pages` sibling as 1 | 1 | C12o page 2 → none | **Fail** |
| Index from `/Parent` links, adding each earlier sibling's `/Count` | 0 | — | Correct on valid trees |
| **Subtrees first, then direct leaves** | **0** | — | Pass, declared |
| **Deepest leaves first** | **0** | — | Pass, declared |
| **`/Parent` index that adds only the offset in the immediate parent** | **0** | — | Pass, declared |

The last three are wrong only in other layouts. The first two need a leaf listed before a subtree sibling. The third needs leaves three levels below the root. The row uncredits "other mixed-depth or leaf-number layouts outside C12o" and "depth beyond grandparent", so these sit inside its declaration. C12o credits only what it says: one tree, pages 0 and 2.

A cached page list is harmless here. `mark_saved` keeps object numbers on an incremental save (`save.rs:75–78`), and PD034 issues no command that rewrites the tree. A redefined page keeps its number when it leaves an object stream. `save_full_bytes`, which renumbers, is declared uncredited.

**Optional strengthening** (measured). A tree whose root `/Kids` is `[3, Pages 4 [5 6], 7]` rejects subtrees-first, deepest-first, right-to-left, breadth-first and leaves-first. Used together with C12o, it leaves only the depth-3 `/Parent` fault, which is declared.

### 2. Inheritance in the mixed-depth tree

**Measured** (section 3). The reference takes the nearest definition of each key on its own.

| Wrong resolver | C12 files that differ | C12o leaves that differ | Result |
|---|---:|---:|---|
| Nearest node that sets any key supplies all three | 12, first (1,0) | 3 | **Fail** |
| Leaf keys, then one ancestor supplies all missing keys | 11, first (1,0) | 0 | **Fail** (C12) |
| Leaf, then root, skipping the middle node | 13, first (0,1) | 0 | **Fail** (C12) |
| Boxes taken as a pair from the nearest box node | 12, first (1,0) | 3 | **Fail** |
| Rotate taken from the node that sets CropBox | 9, first (2,0) | 0 | **Fail** (C12) |
| Walk stops one level up | 13, first (0,2) | 2 | **Fail** |
| Farthest definition wins | 0 | 0 | Pass, declared ("competing definitions") |

C12o's middle node overrides nothing, so it adds no inheritance witness. C12 does that work. There every key sits at one of three sites, and for k in {1, 2, 4, 5} the three sites differ. The row binds the effective MediaBox, CropBox and rotation at the read, so any difference fails. The reference model again gives 27 legal requests and 9 refusals. It also reproduces the C12o values: page 2 is leaf 3 with `/Rect [532 66 552 156]`, and page 0 is leaf 5 with `[18 24 108 44]`.

### 3. Arithmetic

**Measured** (sections 4 and 6). This table covers the border operand `n(B2-B0-1)` and its height twin:

| Order | Fixed placements that differ | Fresh draws catching (of 200,000) | Pass over 8 draws | Status |
|---|---|---:|---:|---|
| `B2-(B0+1)`, `B3-(B1+1)` | 2 order controls (89.187 → 89.188, 19.187 → 19.188) | 87 | 0 (fixed) | Credited, **fails** |
| `(B2-1)-B0` on both axes | none | 32 | 0.9987 | Named residual |
| `(B2-1)-B0` width only / height only | none | 29 / 3 | 0.9988 / 0.9999 | Named residual |
| Corners first, `(B2-0.5)-(B0+0.5)` | none | 64 | 0.9974 | Named residual |
| Corners first, width only / height only | none | 29 / 35 | 0.9988 / 0.9986 | Named residual |
| `((B2-0.5)-B0)-0.5` | none | 20 | 0.9992 | Unnamed. Covered by the general "layout … faults confined to operand or size bands that avoid C7 and C13" |
| `((B2-B0)-0.5)-0.5` | none | 0 | 1 | Same as the pin: both halvings are exact for widths of 1 pt and over |

The null now names only the two lower-first associations, and those do fail C7. The residual names upper-first and corner-first "when a difference is confined to those bands", so RB158's two orders sit inside a declared band. The witness reproduces. The third binary64 predecessor of 18 is `17.99999999999999`. With width 128.0625 pt, the pin writes `127.062`, and upper-first, corner-first and upper-half-then-half write `127.063`. The height twin gives the same. The first predecessor, `17.999999999999996`, gives `127.062` under every order. So the report's correction of RB158's prose is right. The claim is honest.

### 4. History (X71)

**Source.** The pin's catalogue has three commands in its history groups:

- `edit.undo` and `edit.redo` (`commands.rs:209–210`);
- `file.revert`, "Revert", in group `Undo` (`commands.rs:205`).

`file.revert` is enabled exactly when Undo is (`commands.rs:506`). Through `ask_revert` and `revert_active` (`ui-egui/src/commands.rs:473`, `editing/close.rs:88–90`), it calls `Session::revert` (`save.rs:139–170`). That call reopens the last saved bytes and clears both stacks in one command, across any number of unsaved steps. It has no headless tool: `command_run` answers "has no headless tool" (`automation/src/conventions.rs:13–16,28–29`).

- **Undo and Redo.** C2/C2s, C6 and C11 issue each as its own command. The row compares native state at the first delivery after each command. **Pass.**
- **Revert.** No case issues it. The row says "Multi-step as one command is unavailable". The report says "The pin exposes single-step `edit.undo` and `edit.redo`" and "Atomic multi-step Undo and Redo are unavailable". Both statements are false at the pin.
  - A host whose Revert keeps the Redo stack passes every case with probability 1. So does a host that reverts to the file as opened rather than the last save.
  - The row's residual "atomic multi-step history" can be read to cover these. That is the same borderline as RB150 E4.
  - I do not rest the verdict on it. The fix is one sentence: name `file.revert` (`commands.rs:205`, `save.rs:139–170`) as a credited-out history operation, or issue it once after C2's page-0 placement and before S2, then save and require S1 byte for byte with both stacks empty.
- **`command_batch`** (`conventions.rs:73–108`) runs several `edit.undo` steps in one automation call. It is a batch of the same single-step commands, not a history operation. C11 already covers Undo, Undo, Redo without saves between them. **No finding.**

## Hard counterexample: read by tree order, write by breadth-first order

**Measured** (section 2). Only C12o separates the two orders. Every other fixture is flat or single-depth, so the write lands on the right leaf there.

| C12o request | Read (correct) | Written to | Clauses that fail after save and reopen |
|---|---|---|---|
| Page 2 | Leaf 3, r 90, R `[532 66 552 156]` | `/Annots` of leaf 6, r 0 | **Lists**: leaf 3 lists none and leaf 6 lists one, whose /P is not that page. **Graph**: unselected page 6 changed. **Rows**: the changed page set is {6}, not {3}. Because the native path takes rotation from the page it writes (`create.rs:319–325,479–500`), **Fields** (no `/PCTextRotate 90`) and **Box** (no `/Matrix`) fail as well |
| Page 0 | Leaf 5, r 0, R `[18 24 108 44]` | `/Annots` of leaf 3, r 90 | Lists, Graph and Rows, plus Fields (`/PCTextRotate 90` where none is allowed) and Box |

The report's sentence "Using that order only for the edit fails Lists and /P" matches. C12o is a fixed case, so the pass probability is 0.

## Finding: existing annotations on the target page (decisive)

**Source.** `add_annotation` reads the page's current list, appends the new reference and writes the list back (`create.rs:520–524`). `annots` resolves an indirect `/Annots` (`lookup.rs:77–84`). `set_annots` writes into the array object when `/Annots` is indirect and leaves the page dictionary alone; otherwise it sets the page's direct array (`lookup.rs:142–157`). `change_annots` also drops Apple Markup's private keys when the list changes (`lookup.rs:96–140`).

**Row text.** "Every input is runner-written with … no /Annots and no other edit." C1 and C2 put one comment on page 1 and one on page 0. C3–C13 and H put at most one comment on each page per session. History steps restore snapshots and add nothing. So no case adds a comment while the target page's list is non-empty.

**Measured** (section 7, list model). With no prior annotations, the pin, an overwriting host and a prepending host all give `["FreeText"]`. With one Link, the pin gives `["Link","FreeText"]`, overwrite gives `["FreeText"]`, and prepend gives `["FreeText","Link"]`. With an indirect `/Annots`, a host that always writes a direct array on the page leaves the shared array stale. Its effect matches only while no page has a list.

| Wrong host | Pass probability | Declared? |
|---|---:|---|
| Sets `/Annots [new]`, dropping existing entries | **1** | No |
| Inserts the new comment at index 0 | **1** | No |
| Writes a direct `/Annots` on the page when the page holds an indirect array | **1** | No |

None of the residuals covers this: page tree, history adjacencies, display, fonts, callouts, signed files and the rest. A second placement on the same page in one session might fall under "edit adjacencies outside the named sequences". An input file whose target page already lists annotations is not an edit adjacency. The first host loses user data. It is also the ordinary state of a review copy, where this command is meant to run.

**Fix (one sentence).** Add C1a: F0 with page 1 `/Annots [L]`, where L is one `/Link` annotation. Add C1b: the same page with `/Annots` an indirect array object `[L]`. Run C1's placement on each and require Lists `[L, new]` in that order, with L unchanged. In C1b also require the array object to be redefined and the page dictionary unchanged, under Graph and Rows. Alternatively, declare "pages whose /Annots is non-empty or indirect" uncredited.

## RB158 and the round 5 claims

| Item | Status |
|---|---|
| Breadth-first page order | **Closed**. Both C12o requests fail (measured) |
| Object-number page order | **Closed**. Both fail (measured) |
| Null overclaimed all border orders | **Closed**. The null names only the lower-first pair, which C7 rejects. The other two are named residuals (measured) |
| `x0 ≠ y0` admission check | **Removed**. 200,000 fresh draws: 0 rejected candidates |
| Empty `/Pages` node | **Declared** in the row. The pin's walk pops an empty `/Kids` and never reads `/Count` (`organize/src/lib.rs:110–150`), so pruning changes nothing on valid trees (paper) |
| Eight audit draws | **Reproduced**. Word counts 43, 44, 43, 43, 43, 44, 43, 45 and final states match the report. All 32 printed Rect lines match byte for byte |

## Limits

- No PDFCraft app, runner, guest, pinned annotation build, COS writer or cipher ran. Results come from models of the pinned walk, `view_matrix_for`, `n()` and the content operands, and from source reading.
- The existing-annotation finding is paper plus a list model. I did not build a PDF with a prior `/Annots`. It rests on the row's own input sentence and on `create.rs:520–524` and `lookup.rs:142–157`.
- The object numbers of F0–F5 and the C12 chain are my assumption (ascending in page order). The page-order results for breadth-first and walk-shape faults do not depend on them.
- I did not check the PDF 2.0 erratum citation for empty nodes, or the writer's empty-node scratch measurement.
- I did not verify that the runner can drive a GUI-only command such as `file.revert`.
- One stray `python3 -` started with no script and empty input. It ran no code. All edits used `perl` in my scratch directory.

## Reproduction

```sh
cd ~/.cache/rb179-1213
export TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target
cargo build --release -j 3 --offline --manifest-path probe/Cargo.toml
./target/release/rb179 > out.txt
```

rustc 1.99.1 (58cf8f9c3 2026-10-13). The run takes about 7 s. `probe/Cargo.toml` SHA-256 `aa029ee3d55546546c410dab2dce1fb6db046fd77b2df112542ceafdb1691fc2`.

Verdict PD034: reject 1065b64d6ff9e012
