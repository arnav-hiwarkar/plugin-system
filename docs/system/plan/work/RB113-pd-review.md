# RB113 · PDFCraft PD034 round 2

13 December 2026 UTC · PG1/PD-R1 · [candidate line 33](P18-pdfcraft-gates/pdfcraft.tsv#L33) · hash `bb6e441fae0a7ecf` reproduced with `tools/xtask/target/debug/xtask joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates`.

**Reject.** The executable paper model admits wrong implementations with probability **1 over eight admitted draws**. One rounds the displayed crop up before deciding whether to propose. Another clips legal coordinates at 1,024 pt. Both leave every exercised request unchanged. The literal gate also has a separate problem. C7 requires two different baseline strings for the same placement. Under the row's own void clause even the correct control cannot qualify. The escape probabilities below concern the supplied model and remain the same if the control is repaired. I make no claim that anyone passed a void gate.

## Scope and method

**Source.** App paths are under PDFCraft `80acbd07015b`, `crates/`. Library paths are under craft-libs `9888a585552d`, `crates/pdf/src/`. I read pinned objects and checked the library blobs against the tree with `git hash-object`. The workspace heads differ from the pins. I recorded initial findings in `~/.cache/rb113-1213/independent.md` before opening the writer's report or probe.

**Paper trace.** Approve a page and place a single-line label. The [command](../../kinds.md#L277) uses `document.read` for PD-16 `page_boxes` at `engine/src/document.rs:786–788` and `rotation` at `model/src/lib.rs:84–89`. Map the corners with `view_matrix_for` at lines 118–126. Under `document.edit`, PD-01 `Session::apply` at `engine/src/session/editing.rs:141–164,197–200` reaches `Edit::AddAnnotation` at `engine/src/edit/run.rs:666–668` and `annot/src/create.rs:518–525`. PD-06 `save_bytes` and `mark_saved` at `engine/src/session/save.rs:14–39,64–95` supply each revision. The do-nothing guest still leaves C1 page 1 empty and fails Lists and Route. A refusal must leave state and bytes unchanged. Use [RN2 lines 34–40](RN2-runner-contract.md#L34) for the actual proposal, native state and frozen destination. No display claim enters the verdict.

## Wrong implementations that pass

**Measured and paper.** Pass means every check succeeded in C1–C8 including C2s and in both H files on all eight draws. Each fault leaves the null controls intact. The support arguments apply to every admitted draw, without conditioning admission on a mutant. See `checked.txt:13–18,28–33` in the scratch directory below.

| Fault | Result and deciding test |
|---|---|
| Guest uses `ceil(dw)` and `ceil(dh)` only in the upper-bound tests | **Pass.** C8 has integral dimensions at every rotation. C4 is interior. H requires all requests to fit, so rounding bounds outward never changes a decision. At rotation 0 use crop [36 48 576.5 744] pt, offset (450.75,24) pt and size (90,20) pt. The right edge is 540.75 pt in a 540.5 pt view. The guest proposes despite a 0.25 pt overrun, four times the credited threshold. Route fails on this extra input even if the host refuses. |
| Host clamps each dictionary rectangle coordinate to ±1,024 pt | **Pass.** Every fixed placement is below that limit. H has upper crop coordinates at most 600 and 760 pt and all boxes fit. On [0 0 1200 1400] pt at offset (1000,24) pt, C1's size gives right edge 1090 pt. The stored 1024 fails Rect. This monotone error is inside the row's stated magnitude below 14,400 pt and needs no interaction. |
| Host writes generation 0 for removed objects when an encrypted save frees two comment pairs | **Pass.** C2 and C2s remove both pairs only without encryption. C6 removes one pair. Repeat C2's two placements with saves under each C6 handler, Undo twice and save. Both fail Rows in the added test. |
| Host writes generation 0 for still-removed objects on saving a partial Redo with another Redo available | **Pass.** From S2 issue Undo, Undo, Redo, save, without intervening saves. Page 1 survives. Page 0's pair must be free at generation 1. The added control passes and the fault fails Rows. C2 saves after both Redos, never at this intermediate point. Treat this as a sequence limit if excluding edit adjacency under X66. The verdict does not depend on it. |
| Host ignores a nonzero crop origin only at 270° | **Fail.** C3, C8 and 8/8 H draws catch it. C3 requires [60 636 80 726] pt. Rect, Box and Content differ. |

**Paper.** [X70 (2), (6), (7)](../README.md#L73) calls for endpoint witnesses and a valid control. Exercise fractional dimensions at the four displayed edges, including the exact boundary and an overrun of at least 1/16 pt, and both signs near the credited coordinate limit. Otherwise narrow the range explicitly. The 14,400 pt bound here is the row's own choice. I did not verify a standards limit.

**Source and measured.** [X71](../LEDGER.md#L585) requires one-command history operations and every claimed pair. I found only single-step Undo and Redo for this edit in `engine/src/commands.rs:209–210`, `automation/src/tools.rs:1876–1877`, `automation/src/dispatch.rs:174–183` and `engine/src/session/editing.rs:455–525`. The batch dispatcher issues separate commands (`automation/src/conventions.rs:73–102`). The loop in `ui-egui/src/editing.rs:640–669` is specific to camera enhancement and turns. No applicable multi-step command is missing. The [claimed A6 × A5 product](P18-pdfcraft-gates/report.md#L73) covers **11 of 15** levels. Five operations run unencrypted and only three run per encrypted handler. Cross both two-step saves with each handler or withdraw that part of the claim. The two-step cases are optional under the command rule. The row expressly credits them.

## Control failures

### C7 compares the wrong font size

**Source and measured.** `annot/src/create.rs:483–490` calls `free_text_da` at `annot/src/modify.rs:1356–1360`, writing `n(s)`. The rich style at lines 50–53 and 75–102 uses the parsed size. `annot/src/appearance.rs:424–450` parses the Tf operand. `annot/src/text_style.rs:33–41,213–222,256–283` reads the same size from DS. The appearance takes that size at `appearance.rs:1469,1571–1583,1603`. The Latin reach is 0.9 at lines 40–42. `fonts/src/shaped_text.rs:316–318,531–535` prints the baseline. In the S group the top is 44 pt. The source therefore gives `n(41 − parse(n(s)) × 0.9)`. The row and P18b `original.rs:656–663,878,1935` use the incoming s directly.

| C7 request in pt | Stored size in pt | Pin calculation, Tm y | Row, Tm y |
|---|---:|---:|---:|
| next above 10.0625 = 10.062500000000002 | 10.063 | 31.943 | 31.944 |
| next below 10.1875 = 10.187499999999998 | 10.187 | 31.832 | 31.831 |

**Fail, Content and pinned rebuild.** Two of 36 placements differ. The other ten operands each reach six classes. Content Tf reaches **zero** of the six after the size is parsed. Exercise the six size cases at DA serialization, then use the parsed style size for layout and Tf. C7 still catches RB95's general ties-down writer and the Tm-only variant. The claim that the pinned content formatter sees all 66 operand/class combinations is false. See `checked.txt:5–11,24`.

### C2s and C6 omit the previous xref stream

**Source and measured model.** `cos/writer.rs:745–749,788–800` gives the new xref stream an in-use row for itself. The reopened index includes it. `cos/document/xref.rs:237–261` filters out free entries and `cos/document/objects.rs:1100–1120` merges the overlay. Undo restores the older graph. `save.rs:30–35` overlays it on the saved file. `objects.rs:1008–1020,1048–1051,985–988` frees **every** missing number at generation plus one. The S2 xref object was absent from the snapshot before the second add. Its old bytes remain in the prefix for the chain.

**Fail, Rows.** P18b writes the self entry at `original.rs:1115–1128` but saves only `self.cur` at line 1140, without adding that object. Keeping it in the snapshot yields free rows **11, 12 and 13**, all generation 1, at C2s S3 in this fixture. Rows expects only 11 and 12. The first encrypted xref-stream Undo has the same mismatch. See `checked.txt:34`. Derive the entire row set by comparing reopened object numbers with the restored snapshot, including previous xref streams on Redo. The extended model's later rewrites of xref objects are unverified. The first Undo alone distinguishes the sets.

**Source.** Region's “every string and stream” also needs the pin's exceptions. The trailer ID is preserved and the new xref stream is written outside object encryption (`cos/writer.rs:210–216,311–339,745–800`, `cos/security.rs:381–385`). P18b already skips those paths at `original.rs:1441–1447,1625–1638,1661–1686`. A literal demand to decrypt the cross-reference stream or apply an object key to the trailer ID conflicts with the control. Keep Identity and parse that section directly.

## Requested pin checks and earlier findings

**Source. C1 passes the questioned key and date checks** with a native clock and no separate border colour. `annot/src/create.rs:147–169,186,319–346,479–525,601–612` writes Type, Subtype, Rect, Contents, P, F, Subj, DA, Q, BS, RC, DS and AP. T requires a nonempty author. The engine supplies NM and, with a date, M and CreationDate (`engine/src/edit/run.rs:364,390–407,666–668`). PCTextRotate is absent at 0. TextBox leaves the popup rectangle unset. No Popup is created. Equal unit opacities omit CA, ca and PCTextOpacity (`annot/src/modify.rs:1507–1519`). No ExtGState is added (`appearance.rs:475–478,644–655`). AP has only N (`annot/src/draw.rs:290–317`). The form has Type, Subtype, FormType 1, BBox, Resources, Filter FlateDecode and Length. Matrix is absent on C1 (`appearance.rs:497–505,1607–1612`, `cos/object.rs:300–303`, `cos/writer.rs:160–166`). ModDate uses UTC `D:YYYYMMDDHHmmSSZ` for an ordinary current date (`session/view.rs:55–62`, `session/save.rs:22`, `cos/writer.rs:803–816,976–982`). Supply a clock if the session lacks one.

**Source and measured.** The original password reaches the editor separately from the renderer's recovered user password (`engine/src/open.rs:125–138,299–321`). Follow `cos/document/open.rs:240–261,376–379`, `crypt.rs:106–126,216–245,350–352`, `session/editing.rs:197–200` and `edit/run.rs:52–83`. C5 permits 12 of 16 cells. Substituting modify differs in four. Owner masking fails too. The role path is source evidence only.

| Requested control | Outcome |
|---|---|
| Skip encryption of strings in the form resources | **Pass, vacuous.** The nested Helv dictionary has only four name values (`appearance.rs:574–582`). There is no PDF string to leave clear. Adding a string changes Keys or Font. The pin walks nested strings at `cos/security.rs:328–364,377–385`. |
| Reuse the original generation-0 object key on Redo | **Pass, correct here.** The restored snapshot is generation 0. Reusing a number in use at a genuinely new generation is never tested. Using generation 1 from the free row **fails** C6 Redo under Fields, Content or Region. Key inputs include the number and generation (`crypt.rs:418–435,443–449`). |
| Reset Rotate, drop CropBox, touch an unselected page, add D, change FormType, add PCFillSign | **Fail** under Graph or Keys. BleedBox is explicitly excluded. |
| Plaintext label between objects, unlisted object, literal encrypted strings, exponent in Rect, omitted free rows | **Fail** under Region, Fields, Rect or Rows. The supplied plaintext example is closed. |
| Free row points to in-use object 1 instead of zero | **Pass in the model.** Offsets covers in-use rows. Rows compares free numbers and generations. C2 mentions zero in its source explanation. Bind it explicitly if required. The pin writes zero at `cos/writer.rs:315–316,751–754` and discards this field on table read at `cos/document/xref.rs:105–123`. I did not rely on this ambiguity for rejection. |

## Ablation and replay

**Measured.** Each of these additional mutations failed in **8/8** runs with exactly one check in the union. [P18b lines 174–179](P18-pdfcraft-gates/report.md#L174) hold for the original catalogue only. Keep all four clauses. These are controls, not four escapes.

| Sole check in the probe | Mutation |
|---|---|
| K4 Offsets | Set the xref stream's own row generation to 1, keep its offset and generation-0 header. Region compares the offset map. |
| K5 Lists | Keep each page list intact but point each comment's P at page 0. Keys still sees a reference. |
| K8 Appearance | Keep the N reference and object number but store an ordinary dictionary there. The verifier stops that branch at `original.rs:1899–1909` before checking form fields or content. This sole failure depends on its control flow. |
| K10 Font | Keep Helv and its dictionary shape but use BaseFont Courier. The program still says Helv. |

Changing the previous appearance's Length by one byte on the save that removes it fails **K1 Increment alone**. Changing an earlier xref stream length also fails Chain. See `checked.txt:3,19–22,35`. The ablation code at `original.rs:2533–2541` filters observed failure sets. It does not rerun a checker with its early exits removed.

**Measured.** RB96's C1–C4 rectangles, rotation matrices, content operands and tie digits reproduce (`fixed.txt`). An independent Rust replay from [the specification and printout](P18-pdfcraft-gates/report.md#L188) matched all 40 lines, including 32 pages and rejection counts **3, 12, 11, 4, 26, 69, 1, 11**. They also match round 1. C7 now catches binary32 Rect as well as H. The unchanged P18b probe reproduced all 62 fault results, both declared residuals and both positive models byte for byte.

**Reproduction.** In `~/.cache/rb113-1213/` export `TMPDIR=$PWD/tmp` and `CARGO_TARGET_DIR=$PWD/target`. I ran these on rustc 1.99.1.

- `cargo run -j 3 --offline --bin baseline` uses the unchanged P18b source, SHA-256 `4f03826a9b8e63d9fdcad9330dfe88d4998bf4995d0eb250c3f3ad9ea889cf81`. Output SHA-256 `b400ca1e02b6f96425cd3a8c16aa6af7992d4514b8975d80023b07f9f5238fb6`.
- `cargo run -j 3 --offline --bin replay` uses `src/bin/replay.rs`, SHA-256 `7be545e76345adf142197dbfa8c0c77b8c4ca1727a4a633552c19c402aabed23`. Compare stdout with report lines 215–254.
- `cargo test -j 3 --offline --bin rb113 -- --test-threads=1 --nocapture` runs two tests in the extended model, `src/main.rs:2640–2823`, SHA-256 `01f06cb6b49d5e7eea5a187c2d13f1d0bd51da3bf69513ced9975fe2ebf53262`. Both passed. I extracted the pin's number formatters, DA writer and parser, point-size parser and permission methods with local carriers.

**Limits.** No live app, guest, runner, full appearance rebuild, real cipher, compressed file or rustc 1.95 run. The source trace and extracted functions establish the control discrepancies on paper. The probe uses structural handler substitutes and omits actual rich-text generation. The independent replay checks the draw and geometry only.

Verdict PD034: reject bb6e441fae0a7ecf
