# RB133 · PDFCraft PD034 round 3

13 December 2026, 21:35–21:48 UTC · PG1/PD-R1 · correctness review · [candidate line 33](P18-pdfcraft-gates/pdfcraft.tsv#L33) · hash `f1642bc79376635d`. I reproduced the hash with `tools/xtask/target/debug/xtask joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates`.

**Reject.** RB113's four passing faults now fail fixed witnesses. Its C7 control failure is fixed, and RB114's Ty wording is resolved. The hard counterexample (mixed xref orders) is caught. Two new kinds of wrong host still pass:

1. **Inherited page attributes (pass probability 1).** A host whose PD-16 read takes `/Rotate` and `/CropBox` only from the leaf page dictionary passes every case, every held draw and every null. Every fixture page carries both keys itself. The pinned app inherits them from `/Pages` ancestors. No clause of the row declares this uncredited. Ignoring `/Rotate` normalisation (−90, 450) also passes with probability 1.
2. **Layout size held as binary32 (pass probability about 0.17).** A host that parses the stored DA size correctly but keeps it as `f32` for the baseline passes every fixed case. Each admitted held draw catches it with probability 0.198, so it passes eight draws with probability about 0.17. Three f64 order-of-operations variants pass with probability 0.968–0.997. Each escapes the Tm y tie closure that C7 claims.

An admitted draw exists: my independent replay reproduces all eight audit draws.

## Scope and method

**Source.** App paths are PDFCraft `80acbd07015bf99c396e170c260bbf323f1605fe`, `crates/`, read with `git --no-lazy-fetch show`. I did not open the writer's probe or replay source. I read only the committed report (Round 3), RB113 and RB114.

**Measured.** I wrote a dependency-free Rust probe, `~/.cache/rb133-1213/probe/src/main.rs` (SHA-256 `3f79340f65fb79304f8be19267167cd5d496295e120d49f792f46b6ca414f135`). Its output is `~/.cache/rb133-1213/out.txt` (SHA-256 `c368dab7753a9dc27d9163ee1467b924626bcf324fea3192ec3467026da29de0`). It models PD034's stated geometry, the pinned `n()` (`annot/src/modify.rs:41–45`), the C(B,T,p) operand formulas, the H generator and admission, and an abstract history and free-row model of C11. It does not link the pinned annotation or COS crates. Pass means the faulty host or guest gives the reference result on every fixed case it touches and on every page of a held draw.

**Measured, replay.** My replay is written from the report's generator text only. It reproduces all 40 printed draw lines byte for byte, including rejection counts 3, 12, 11, 4, 26, 69, 1 and 11. It also reproduces all eight raw W/H lists. For probabilities I drew 3,000 further admitted draws from fresh seeds (master SplitMix64 state `0x5242313300000001`). A live gate uses fresh seeds too.

## The four requested wrong implementations

### 1. Fractional dimensions: all closed

**Measured.** C8/C9 has 576 cells: 192 flush and 384 overruns. For each rotation, 6 cells on the right edge and 6 on the top edge have a fractional displayed dimension on that axis and a 1/16 pt overrun. So every edge whose bound uses a dimension has a fractional witness. The left and bottom bounds use no dimension.

| Guest fault | Result | Deciding cell |
|---|---|---|
| `ceil(dw)` in the x upper test only | **Fail** | rot 90, crop [0 0 540 696.5], offset (606.5625,24), right, e = 1/16: proposes |
| `ceil(dh)` in the y upper test only | **Fail** | rot 0, crop [0 0 540 696.5], offset (18,676.5625), top, e = 1/16 |
| `floor(dw)` or `floor(dh)` in one test | **Fail** | same crops, flush offsets (606.5,24) and (18,676.5): refuses a legal box |
| round half away (dw) or half even (dh) | **Fail** | same cells |
| `ceil` of the upper user corner only | **Fail** | rot 90, (606.5625,24) |
| `floor` of the lower user corner only | **Fail** | rot 0, crop [36.0625 48.25 576.0625 744.25], (18,676.0625) |
| `ceil(dw)` only at 90° and 270° | **Fail** | rot 90, (606.5625,24) |
| dw rounded up to a 1/4 pt grid | Pass, **declared** | All fixed fractions are 0 or 1/2. "Arbitrary crop fractions at edges outside the fixed set" are uncredited. H never places a box near an edge (0/3,000 draws catch it) |
| dims from binary32 crop corners | Pass, **declared** | This is a guest tolerance below 1/16 pt |

### 2. Coordinate magnitude: closed inside the credited domain

**Measured.** C10 has 33 cells. All 32 endpoint cells put both signed outer endpoints into /Rect bit for bit, and the guest accepts each one. The last /Rect is [1000 24 1090 44]. The largest fixed coordinate magnitude is 14399.999999999998. The largest in 3,000 random held draws is 746.94, so H adds nothing here.

| Host fault on /Rect | Result | Witness |
|---|---|---|
| clamp to ±1,024 or ±2,047 | **Fail** | C10 [−2048 −2048 −1958 −2028] |
| clamp to ±2,048, ±4,096, ±8,192, ±14,000, ±14,399, or one binary64 step below next_down(14400) | **Fail** | C10 [−14399.999999999998 …] |
| wrap by 2T above T = 2,048, 8,192 or 14,399.5 | **Fail** | same |
| binary32 above 2,048 or 8,192 | **Fail** | same |
| three decimals above 2,048 or 10,000 | **Fail** | same |
| clamp at next_down(14400) itself | Pass, equivalent | changes no value in the credited domain |
| binary32 at or above 2^24 | Pass, **declared** | outside the credited domain |

### 3. Free-list generations: closed. The hard counterexample is caught

**Measured, abstract model.** C11 crosses 3 handlers × 2 latest kinds × 2 ancestries × 3 sequences. That is 36 sessions with 144 saves, matching the row. In every session, the full sequence frees two pairs at S5 and restores two at S6. The partial branch frees one pair at its third save with one Redo still available. Each (ancestry order × sequence) cell has these checkpoints in both kinds under all three handlers.

| Host fault | Result | Sessions that catch it |
|---|---|---|
| generation 0 when an encrypted save frees two or more pairs | **Fail** | 8 (RC4 and AES × both kinds × both ancestries, full sequence) |
| generation 0 for freed objects while a Redo remains | **Fail** | 36 |
| generation 0 for freed objects at a save right after Redo | **Fail** | 12 (every partial branch) |
| bad free rows when P's chain has a stream section followed by a table section | **Fail** | 9 (table-latest, mixed ancestry: 3 handlers × 3 sequences) |
| bad free rows when the chain has a table followed by a stream | **Fail** | 9 (stream-latest, mixed ancestry) |
| bad free rows only when P's last two sections are stream then table | Pass, **equivalent** | This trigger holds only at a session's first save. In every sequence the first save is an addition, with no freed objects. With the row's operations, T contains every object live in the input. So no reachable output differs. |
| same fault, also writing a wrong object-0 table row | **Fail** | 9 (the first save of each stream-then-table session; Rows binds every free row) |
| three-axis variant (generation 0, encrypted, stream, mixed) | **Fail** | 6 (the full product holds) |
| bad rows when one pair is freed at a save after a Redo save | Pass, **declared** | No sequence has this adjacency. Edit adjacencies outside the named sequences are uncredited. |

**Hard counterexample.** Consider a host that writes correct free rows except when an xref stream section precedes a table section. It is caught in all 9 table-latest mixed-ancestry sessions, at every Undo save (S2 of the single-pair sequence, S3 and S5 of the full one, the partial save). This matches the report's ablation (stream to table, 0/8 after removal). The narrower reading, where only the immediately preceding pair of sections matters, changes no free row in scope. Its only reachable effect is the object-0 row, which Rows catches.

**Paper.** One more equivalence. Every object freed in scope has saved generation 0, so a host that writes a constant generation 1 instead of "saved generation plus one" is output-equivalent here. New objects always take never-used numbers (row: "at or above P's /Size"). This is consistent with the row and needs no change.

### 4. Tie classes: the DA and stored-size faults are closed. The layout path is not

**Measured.** At the emitted operand, the 36 C7 placements reach all six classes (T1, T3, D1, U1, D3, U3) for the requested size at DA and for each of the ten layout operands. Parsed Tf reaches none of the six. C1, C2 page 0, C3 at 90°, 180° and 270°, and C4 produce the row's /Rect values and content operands exactly. C4 gives 54.562 72.75 89 19 54.062 72.25 90 20 57.062 78.45. C7 S.U1 gives DA 10.063 and Tm y 31.943. S.D3 gives 10.187 and 31.832. X.T3 gives 18.688, 18.188 and 21.188. The X.U1 border x is 18.563.

| Host fault | Fixed witness | Audit draws catching | Random draws catching | Pass probability over 8 |
|---|---|---:|---:|---:|
| layout uses the requested s | C7 S.U1 | 0/8 | 0/3,000 | 0 |
| DA ties rounded up | C7 S.T1 | 0/8 | 0/3,000 | 0 |
| DA ties rounded down | C7 S.T3 | 0/8 | 0/3,000 | 0 |
| content ties rounded up | C4 | 0/8 | 14/3,000 | 0 |
| baseline from the printed DA digits in exact decimal arithmetic, rounded half even | C7 Y.T3 | 1/8 | 195/3,000 | 0 |
| Tm y as `(B3 − p·0.9) − 3` | C7 Y.T1 | 0/8 | 1/3,000 | 0 |
| **stored size parsed, then held as binary32 for layout** | **none** | **2/8** | **594/3,000** | **0.171** |
| **Tm y with `p·9/10`** | **none** | 0/8 | 12/3,000 | **0.968** |
| **Tm y as `B3 − (3 + p·0.9)`** | **none** | 0/8 | 1/3,000 | **0.997** |
| **width operands as `B2 − (B0 + 1)` and `B3 − (B1 + 1)`** | **none** | 0/8 | 1/3,000 | **0.997** |

**Measured witnesses.**

- The binary32 host fails audit draw 2, page rot 180, s = 9.39, B3 = 38.30250000000001. The exact Tm y is 26.85150000000000858…: the pin writes 26.852, the fault writes 26.851.
- The binary32 host also fails audit draw 3, rot 180, s = 9.49. The pin writes 15.695, the fault writes 15.696.
- The `p·9/10` host fails seed `0xb97bd9df20bc1891`, rot 270, s = 8.79. The pin writes 27.975, the fault writes 27.976.

**Paper.** C7 claims all six tie classes at each of the ten varying operands. These faults differ from the pin exactly at Tm y ties. C7 cannot see them because its Ty witnesses use p = 10 (exact in binary32), and 10·0.9 rounds to exactly 9. Its S witnesses move p but leave Tm y about 0.0002 pt from a tie. The row requires "f64 operations in the order written". A host that keeps the stored font size in binary32 is a common choice. The pin computes the baseline in f64 as `rect[3] - pad - size * reach(&lines)[0]` (`annot/src/appearance.rs:1580`).

**Fix (one sentence).** Add fixed C7 cases where Tm y is a near-tie computed from a non-dyadic stored size. Audit draw 2's page is one: B3 = 38.30250000000001 with s = 9.39 gives the exact operand 26.8515000000000086. Add its D and U neighbours and an equivalent case for each subtraction in the width operands. Or declare order-of-operation and binary32-size variants uncredited.

## New finding: inherited and unnormalised page attributes

**Source.** The pin resolves inheritable `Resources`, `MediaBox`, `CropBox` and `Rotate` from `/Pages` ancestors (`model/src/lib.rs:14,229–244`). It clips CropBox to MediaBox and falls back to the media box when the crop is missing (`lib.rs:58–66,78–82`). It normalises `/Rotate` with `rem_euclid(360)` (`lib.rs:86–89`). PD-16 `page_boxes` walks the same inherited dictionaries (`organize/src/boxes.rs:77–89`). The native FreeText path takes the inherited rotation for `/PCTextRotate` (`annot/src/create.rs:493`).

**Paper and measured.** Every PD034 fixture page carries its own `/CropBox` and `/Rotate`. Every `/Rotate` is 0, 90, 180 or 270. Every crop lies inside its media box (row C1–C10 and H; report Round 3 byte receipts: "the table fixture writes the pages individually"). I checked the H construction and the C8/C9 crops for all 12,608 generated pages. So these hosts give the reference result on every case and every draw:

| Wrong host | Reachable witness outside the fixtures | Declared? | Eight-draw pass probability |
|---|---|---|---:|
| PD-16 reads `/Rotate` and `/CropBox` only from the leaf dictionary | `/Rotate 90` on `/Pages`, none on F0 page 1. The pin's R is [532 66 552 156] with `/PCTextRotate 90`. The leaf-only host gives [54 72 144 92] | **No.** No uncredited clause names inheritance or the page tree | **1** |
| `/Rotate` passed through without `rem_euclid` | `/Rotate −90` is 270 in the pin. `view_matrix_for` treats −90 as 0 | **No**, unless the new blanket "other value bands" is read to cover input encodings | **1** |
| CropBox not clipped to MediaBox | CropBox [36 48 700 744] on media [0 0 612 792]: the effective dw is 576. Offset (486.25,24) overruns, but a raw-crop guest proposes | Arguably, through "the BleedBox and other page boxes" | 1 |

**Paper.** The first row decides the verdict. Inheritance is a basic PDF page-tree rule (ISO 32000-2 §7.7.3.4, cited by the pin at `lib.rs:13`). It is neither a value band nor an interaction between the row's named axes. Under amended X70 the row must enumerate it or declare it uncredited.

**Fix (one sentence).** Add one F0 variant with `/Rotate 90` and the CropBox on the `/Pages` node and none on the leaves, plus one page with `/Rotate −90`. Expect C3's 90° and 270° values. Or declare inherited and unnormalised attributes uncredited.

## RB113 and RB114 closure

| Item | Status |
|---|---|
| RB113 ceil(dw)/ceil(dh) guest | **Closed.** Fails C9 (table above) |
| RB113 ±1,024 clamp | **Closed.** Fails C10 at ±2,048 |
| RB113 generation 0, encrypted two-pair Undo | **Closed.** 8 C11 sessions |
| RB113 generation 0, partial Redo | **Closed.** 12 or 36 sessions, depending on the trigger |
| RB113 C7 parsed stored size | **Closed in the row text.** Content now uses `p = parse_f64(n(s))` for Tf and Tm y. My model gives the pinned 31.943 and 31.832 |
| RB113 C2s/C6 xref stream rows | Row text now derives rows from snapshots. I did **not** verify the report's object-number table against the pinned COS writer. That needs the linked crate (RB134 recomputation) |
| RB114 Ty wording | **Resolved.** v is an input to h, so B3 = v + 12 and Tm y = v + 12 − 3 − 9 = v exactly (every step stays exact in [64,128)). The classes are taken at the emitted operand, and all six are reached |

## Other remarks

- **Source.** The new clause "Uncredited are other value bands and interactions except those named and justified in the Round 3 report" was not in round 2. Read literally, it exempts any value-dependent fault, including RB113's ±1,024 clamp. That would make the reviewer's question undecidable. I did not let it cover a fault at an axis the row claims to close (the T axis) or a structural input axis (inheritance). Name the bands instead.
- **Paper.** F0, F1, F4 and F5 do not state a MediaBox. C8/C9 expectations assume that every crop up to [36.0625 48.25 576.5625 744.75] stays inside the media box. State F4's MediaBox so that clipping (`lib.rs:58–61`) cannot change the effective crop.
- **Measured.** No catalogue participates in admission. My admission reads only reference values. The extra rejection test against the shortest decimal never fires.

## Limits

- No PDFCraft app, guest, runner, pinned annotation build, COS writer, cipher or renderer ran. The free-row results come from an abstract model of the history and of P's chain kinds. It is not a byte-level writer.
- The binary32 and order-of-operations faults are modelled at the formula level from PD034's C(B,T,p) and the pin's baseline line. I did not rebuild the pinned appearance with them.
- The inheritance witness is source and paper. I did not build an inherited-attribute PDF or run the pin on one.
- Pass probabilities use 3,000 fresh admitted draws and assume independent draws. The binary32 per-draw catch rate is 0.198 ± 0.007 (one standard error), so the eight-draw pass probability lies between 0.16 and 0.18.

## Reproduction

```sh
cd ~/.cache/rb133-1213
export TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target
cargo build --release -j 3 --offline --manifest-path probe/Cargo.toml
./target/release/rb133 <plugins-home>/docs/system/plan/work/P18-pdfcraft-gates/report.md > out.txt
```

rustc 1.99.1 (58cf8f9c3 2026-10-13). Run time 1.5 s. `probe/Cargo.toml` SHA-256 `b66b365057e2226d935eb81fc8b8c15cecc76ca6450fda81274808507531b33f`.

Verdict PD034: reject f1642bc79376635d
