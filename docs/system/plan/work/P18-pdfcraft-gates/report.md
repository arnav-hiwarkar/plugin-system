# P18 · PDFCraft PD034 converted with the MX3 checklist

## Round 2 · closing RB95 and RB96 by enumeration

**13 December 2026, 20:37–21:01 UTC · writer P18b (Opus High) · proposal only, not committed.** Only PD034 changed:
[pdfcraft.tsv](pdfcraft.tsv) differs from the installed join in one row (2 diff lines). [gates-pdfcraft.tsv](gates-pdfcraft.tsv)
proposes **PG1/PD-R1** at hash **`bb6e441fae0a7ecf`**, reviews RB113-pd-review.md and RB114-pd-review.md. Pins as in round 1:
PDFCraft `80acbd07015b`, craft-libs `9888a585552d` (blobs `objects.rs` 12bc69f17456, `writer.rs` 8ebe8081d21d, `security.rs`
b8dafa3305e6, `crypt.rs` 3d0ea8d42a0e, `open.rs` 03c427f8b961, each checked with `git hash-object`). Tags as in round 1:
**source**, **measured**, **paper**, **hypothesis**.

### Answer

- **Yes, in the model.** Every RB95 escape is now an enumerated axis or a declared residual, and RB96's replay gap is closed
  by the generator specification and the eight printed draws below. The probe's reference host and a second correct host
  that draws AES IVs at random pass every case and all eight draws. All 26 round 1 wrong hosts and 36 new ones fail all
  eight runs (measured). Removing any one new enumeration lets at least one named wrong host through (measured).
- **RB96's 15 fixed figures are unchanged.** C1, C2's page 0 anchor, C3's three Rect, Matrix and content values and C4's
  Rect and content are the same strings in the row. The eight held draws are byte-identical to round 1's printout
  (`diff` of the draw section: no difference), so RB96's replay of seeds `…00` and `…01` still holds.
- **What it cost.** The row grew from 1 file check with 13 clauses to 18 clauses and 8 fixed cases. The fixed cases add
  16 permission cells, 4 encrypted history runs, 36 tie placements and 32 crop-edge cells. All are deterministic: no new
  random draw.

### What changed in the row

Refusal, saved, comparison, acceptance and evidence. Scopes, seams (PD-01, PD-06, PD-16), compute, UI and status did not.

| Cell | Change |
|---|---|
| Refusal | Names the opening role. An owner has every permission. The guest makes **no proposal** for a box that crosses the displayed crop |
| Saved | Undo frees the comment and its stream with the generation incremented. Redo restores them under the same numbers |
| C1 | States the guest's crop test (`0 <= ox`, `0 <= oy`, `ox+w <= dw`, `oy+h <= dh`), `mark_saved` after each save, the X69 observables (`obs.route_trace@1`, `obs.handoff@1`, `obs.native_state@1`, `obs.file_fields@1`) and clean fixtures (generation 0, no `/Annots`, no other edits). RB95 asked for each |
| C2 | Adds Redo, two Undo in a row and two Redo in a row, each followed by a save (S4–S6), with free rows and restored numbers. C2s repeats C1 and C2 on an xref-stream file with object-stream pages |
| C5 | Was one cell (`/P -64`, user). Now 16: `/P` −64, −36, −32, −4 (bit 4 by bit 6) × user or owner × RC4 or AES |
| C6 | Was one save (`/P -4`). Now add, Undo and Redo saves under RC4 and AES on a table file and an xref-stream file. Strings are hex under encryption, as the pin writes them. Ciphertext is never compared |
| C7 | New. 36 placements put each of the 11 content operands on both tie classes and their binary64 neighbours |
| C8 | New. 4 rotations × 4 displayed sides × flush or 1/16 pt overrun |
| File check | New Rows, Keys, Graph, Region and Route clauses. Rect also binds the raw tokens and states the credited domain. Lists says "at or above P's /Size" (RB95). Offsets checks the generation |
| Uncredited | Every pair of axes not crossed (list in X71 below), deeper history, guest tolerance under 1/16 pt, coordinates outside the domain, AES-256 and 40-bit RC4, the BleedBox |

### RB95 and RB96 findings, one line each

| Finding | Disposition | Measured wrong host that now fails |
|---|---|---|
| RB95 1: `modify()` passes because C5 and C6 flip bits 3–6 together | C5 crosses bit 4 × bit 6 × role × handler (16 cells) | ModifyInsteadOfAnnotate, AnnotateOrModify, AnnotateAndModify (K12, C5 only) |
| RB95 1: owner mask | Owner password `craft-owner` opens every `/P`, including the denied ones | MaskAppliedToOwner (K12, C5 only) |
| RB95 1: guest without a crop check; flush and 1/16 pt overrun per side per rotation | C8, 32 cells. Route clause: proposals counted with `obs.handoff@1` | GuestNoCropCheck, GuestStrictFlush, GuestUnrotatedDims, GuestMediaBox, GuestNoLowerCheck, GuestTolerance (0.1 pt), HostRejectsForGuest (K17, C8 only) |
| RB95 1: bleed limit and unselected pages | BleedBox is uncredited. Unselected pages are bound by Graph | TouchOtherPage (K14, K18) |
| RB95 2: `/Rotate` reset to 0 | Graph: every unfreed object is unchanged except `/Annots` and `/ModDate`, and R is recomputed from the latest page | ResetRotate, DropCropBox (K14) |
| RB95 3: `/D` to another comment's stream, `/FormType 2`, `/PCFillSign true` | Keys: exact key sets and types for the comment, `/BS`, `/AP`, form and resources. No two comments share a `/N` | ForeignDownAppearance, FormType2, PCFillSignTrue, AsKeyAdded, ProcSetAdded (K15) |
| RB95 4: ties rounded down pass C4 (496 of 512 batches) | C7: every operand at both tie classes and the four neighbours | ContentTieDown, TieDownInTm, ContentDoubleRound (K11, C7) |
| RB95 5: plaintext between objects under encryption | Region: the appended bytes are objects with nothing between them, all listed, strings hex, every string and stream decrypts, no label in the bytes | PlainCommentLeak, UnlistedLeakObject (K16) |
| RB95 5: C6 risks rejecting the pin's hex strings | Fields: literal unencrypted, hex encrypted (`security.rs:328-334`, `writer.rs:118-148`, source) | LiteralUnderEncryption fails; the reference writes hex and passes |
| RB95: exponent in Rect only | Rect binds the raw tokens of `write_real` | RectExponent (K6) |
| RB95: narrowing above 2^24 | Declared residual: credited domain is magnitude below 14,400 (the PDF 1.7 page-size limit, paper) | NarrowAbove2p24 **passes**, as declared |
| RB95: deletion-dependent keys | C6 Redo writes objects at generation 0 after the Undo save freed them at generation 1 | KeyUsesXrefGen (C6 Redo saves only) |
| RB95: orphan disposition after Undo | Rows: free rows exactly the removed objects, generation 1 | OrphansOmitted, OrphansInUse, OrphanGen0, StreamFreeRowGen0 (K18) |
| RB95: "above" should be "at or above" P's `/Size`; generation-zero fixtures | Row text changed. Fixtures are generation 0 | (wording) |
| RB96 1: generator and draws not in the report | "Replay material" below: algorithm, constants, seed rule, admission order and all 32 drawn pages | — |
| RB96 2: tie direction unverified on rustc 1.95 | Still unverified. The row is void if the pinned build disagrees with C on C1, C4 or C7 (X70 (6)) | — |
| RB96 3: the extra admission test `n(v) == shortest(v)` | Stated in the admission order below. It cannot fire for values with more than three fractional digits | — |
| RB96 4: binary32 Rect caught only by H | Still true for C1–C6. C7's neighbour placements also catch it (measured: RectF32 fails C7 and H) | RectF32 |

### Axis table (X70) and interacting pairs (X71 (b))

| Axis | Values enumerated | Where |
|---|---|---|
| A1 page rotation | 0, 90, 180, 270 | C1, C3, C8, H |
| A2 cross-reference kind | classic table; xref stream with pages in an object stream | C1/C2 vs C2s, C3, C6, H |
| A3 permission bits | bit 4 × bit 6 (`/P` −64, −36, −32, −4) | C5 |
| A4 password role | user (empty), owner (`craft-owner`) | C5 |
| A5 security handler | none, RC4 128-bit, AES-128 (deterministic and random IV) | C5, C6 |
| A6 history operation | add, Undo, Redo, Undo ×2, Redo ×2, each followed by its first save | C2, C2s, C6 |
| A7 crop edge | left, bottom, right, top × flush or 1/16 pt over | C8 |
| A8 content operand × tie class | 11 operands × {tie with even below, tie with even above, the binary64 value above and below each} | C7 |
| A9 number writer | dictionary `write_real` vs content `n` | every case (Rect and Content clauses) |

**Pairs crossed (products, measured).** A3 × A4 × A5: 4 × 2 × 2 = 16 cells. A1 × A7: 4 × 8 = 32 cells. A1 × A2: every draw
has all four rotations in both kinds. A6 × A2: C2 and C2s. A6 × A5: C6 runs add, Undo, Redo under RC4 and AES. A5 × A2:
C6 on both kinds. A8 is crossed internally (each operand at all six values).

**Pairs not crossed, declared uncredited in the row.** A3/A4 × A1, A2 or A6; A7 × A2 or A6; A8 × A1 (rotated pages),
A2 or A5; A5 × A1; A6 × A1; A6 deeper than two steps, beyond `MAX_UNDO`, or Redo after a new edit. No covering-array
argument is used, so no proof is owed.

### X71 section

**(a) History as an axis.** The pinned host exposes Undo and Redo (`editing.rs:455-530`, source). Undo and Redo swap whole
document graphs, so a multi-step Undo is the same operation applied twice. C2 issues Undo, Redo, two Undo in a row and two
Redo in a row, and compares the first save after each with the file check (source path: `save_bytes` overlays the restored
graph on the last saved file, `save.rs:30-35`). Expected values come from the pin, read but not run:
`overlay_changes_from` (`objects.rs:1008-1065`) frees each number missing from the restored graph at its generation plus
one, and writes a restored number at the generation it has in the restored graph (0 here). `write_incremental` writes a
free row with offset 0 (`writer.rs:304-318,727-738`). `mark_saved` (`save.rs:64-95`) keeps both stacks. Measured: RedoNoop,
RedoReapply, MultiUndoOneStep, RedoOnlyOne and KeyUsesXrefGen each pass every case once the Redo and two-step saves
(E4) are removed. **Closure claim:** for the history class, only the four operations named are credited. Deeper history,
`MAX_UNDO` overflow and Redo after a new edit are uncredited.

**(b) Interacting pairs.** See the pair lists above. The checker does not factorise permission by role (the owner
override is a branch in `Permissions::bit`, `crypt.rs:106-109`), so it is crossed. It does not factorise rotation by edge
(displayed sides swap at 90 and 270), so it is crossed. Every other pair is either crossed or declared uncredited.

**Ablation of the new enumerations (measured).** Each line lists the wrong hosts that escape at least one of the eight
runs once those cases are removed:

- E1 permission product (keeping only round 1's `/P -64` user cell): ModifyInsteadOfAnnotate, AnnotateOrModify,
  AnnotateAndModify, MaskAppliedToOwner.
- E2 rotation × edge × flush or overrun: all seven guest and route faults.
- E3 tie classes and neighbours: ContentTieDown, TieDownInTm, ContentDoubleRound (H alone catches it in 7 of 8 draws).
- E4 Redo and two-step history saves: KeyUsesXrefGen, RedoReapply, RedoNoop, MultiUndoOneStep, RedoOnlyOne.
- E5 history × xref-stream kind: StreamFreeRowGen0.
- E6 encryption × history: KeyUsesXrefGen.

### Hard counterexample: AES with a random IV

**The threat.** A whole-region binding that compares ciphertext would reject a correct host whose AES encryption draws
its IV at random. The pin is deterministic: it derives the IV from the object key, number, generation and plaintext
(`crypt.rs:450-463`, source), but the row must not depend on that choice.

**What the row compares.** Per object in the appended region: the object header `n g obj`, the dictionary and array
syntax, names and numbers byte for byte, and the strings and streams **after decryption** with the key for that object's
own number and generation. Between objects: nothing at all (the pin writes `endobj\n` directly followed by the next
header). After the objects: one cross-reference section, `startxref` and `%%EOF`. Every string must be hex under
encryption and must decrypt with valid padding. Bound strings (`/Contents`, `/Subj`, `/DA`) must decrypt to their text.
The plaintext label must not appear anywhere in the region's raw bytes. Ciphertext bytes and stream lengths are not
compared (AES adds a 16-byte IV and up to 16 padding bytes).

**Measured.** The probe's `RandomIv` host draws a fresh IV for every string and stream. It passes every fixed case and all
eight draws (0/8 runs failed). With a checker that instead requires each ciphertext to equal the pinned deterministic
encryption of its decrypted plaintext, the reference still passes and `RandomIv` fails C6 (K16). The decrypted
comparison still catches every encryption fault: PlainOnEncrypted, LiteralUnderEncryption, KeyUsesXrefGen,
PlainCommentLeak and UnlistedLeakObject (measured, table below).

### Probe (measured)

**Source.** `~/.cache/p18b-1213/probe/src/main.rs`, 2,595 lines of dependency-free Rust with no comments, SHA-256
`4f03826a9b8e63d9fdcad9330dfe88d4998bf4995d0eb250c3f3ad9ea889cf81`, built with
`TMPDIR=~/.cache/p18b-1213/tmp CARGO_TARGET_DIR=~/.cache/p18b-1213/target cargo build --release --offline -j 3` on rustc
1.99.1. Output `~/.cache/p18b-1213/probe-out.txt` (265 lines, SHA-256 `b400ca1e02b6f964…238fb6`). It extends round 1's
model (`19606cc42be694dd`). New parts: generations and free rows; Undo and Redo stacks that swap whole graphs, with the
pin's overlay save; an encrypt dictionary with owner and user roles; two toy handlers (an RC4-like XOR keyed by number and
generation, and an AES-like one with a 16-byte IV and PKCS#7 padding, deterministic or random IV); hex strings; the
guest's crop test; checks K14 Graph, K15 Keys, K16 Region, K17 Route and K18 Rows.

**Results, new wrong hosts** (all 26 round 1 hosts still fail 8/8; their held-alone counts are unchanged, for example
ContentHalfUp 4/8). "Held alone" counts draws that fail without the fixed cases.

| Wrong host | Runs failed | Held alone | Checks |
|---|---:|---:|---|
| ModifyInsteadOfAnnotate, AnnotateOrModify, AnnotateAndModify, MaskAppliedToOwner | 8/8 | 0/8 | K12 (C5) |
| GuestNoCropCheck, GuestStrictFlush, GuestUnrotatedDims, GuestMediaBox, GuestNoLowerCheck, GuestTolerance, HostRejectsForGuest | 8/8 | 0/8 | K17 (C8) |
| ResetRotate | 8/8 | 8/8 | K14 |
| DropCropBox, InfoExtraKey | 8/8 | 8/8 | K14 |
| TouchOtherPage | 8/8 | 0/8 | K14, K18 |
| ForeignDownAppearance, FormType2, PCFillSignTrue, AsKeyAdded, ProcSetAdded | 8/8 | 8/8 | K15 |
| ContentTieDown, TieDownInTm | 8/8 | 0/8 | K11 (C7) |
| ContentDoubleRound | 8/8 | 7/8 | K11 |
| RectExponent | 8/8 | 8/8 | K6 |
| PlainCommentLeak, UnlistedLeakObject | 8/8 | 8/8 | K16 |
| LiteralUnderEncryption | 8/8 | 0/8 | K7, K14, K16 |
| KeyUsesXrefGen | 8/8 | 0/8 | K7, K11, K16, K18 (C6 Redo saves) |
| OrphansOmitted, OrphansInUse, OrphanGen0 | 8/8 | 0/8 | K18 |
| StreamFreeRowGen0 | 8/8 | 0/8 | K18 (xref-stream history only) |
| RedoReapply | 8/8 | 0/8 | K18 |
| RedoNoop | 8/8 | 0/8 | K1, K2, K5, K18 |
| MultiUndoOneStep, RedoOnlyOne | 8/8 | 0/8 | K5, K18 |
| **RandomIv (correct)** | **0/8** | 0/8 | none |
| **NarrowAbove2p24 (declared residual)** | 0/8 | 0/8 | none |
| **GuestTinyTolerance, 0.01 pt (declared residual)** | 0/8 | 0/8 | none |

**Ablation by check (measured).** With one check removed, these pass every run: K1 HeaderRewrite; K2 PrevOffByOne;
K3 TableAfterStream; K6 RectThreeDecimals, RectF32, RectExponent; K7 NoPrintFlag; K9 Turn270As90; K11 ContentShortest,
ContentHalfUp, TfAfterText, StaleAppearance, ContentTieDown, TieDownInTm, ContentDoubleRound; K12 the five permission
faults; K13 RegenerateId; K14 ResetRotate, DropCropBox, InfoExtraKey; K15 the five key faults; K16 PlainCommentLeak,
UnlistedLeakObject; K17 the seven route faults; K18 OrphansOmitted, OrphansInUse, OrphanGen0, StreamFreeRowGen0,
RedoReapply. **Changed from round 1:** K4, K5, K8 and K10 no longer have a fault only they catch, because K14, K15 and K18
overlap them (for example NoAppearance now fails K8 and K15, XrefOffsetShift fails K4, K5, K14, K16 and K18). They stay in
the row as named clauses.

**C7 coverage (measured).** For each of the 11 operands (`re S` x, y, w, h; `re W n` x, y, w, h; `Tf`; `Tm` x, y), the
36 placements produce all six classes: tie with even below (16v ≡ 1 mod 4), tie with even above (16v ≡ 3 mod 4), and the
next binary64 value above and below each. `0.9 × 10 == 9` exactly (measured), so the Ty group's `Tm` y is exact. Examples
(pinned `n`): X at 18.1875 → `18.688 18.188 21.188`; rounding ties down gives `18.687 18.187 21.187`. X just above
18.0625 → `18.563`; rounding through four decimals gives `18.562`. Every placement's operands are in `probe-out.txt`
under "C7 tie grid".

### Replay material (RB96)

**Generator.** splitmix64 on a `u64` state, wrapping arithmetic. `next()`: `state += 0x9E3779B97F4A7C15; z = state;
z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9; z = (z ^ (z >> 27)) * 0x94D049BB133111EB; return z ^ (z >> 31)`.
Draw i (i = 0…7) starts with `state = 0x5018121300000000 + i`. One state serves all candidates of a draw.

- `g4(lo, hi)`: repeat `k = next() % ((hi − lo)·10000 + 1) + lo·10000` (integers) until `k % 10 != 0`; return `k / 10000.0`.
- `grid(8, 12, 0.01)`: `i = next() % 401`; return `(800 + i) / 100.0`.

**Candidate, in this order.** (1) `rots = [0, 90, 180, 270]`; for i = 3, 2, 1: `j = next() % (i + 1)`, swap `rots[i]` and
`rots[j]`. (2) For page i = 0…3 with `/Rotate rots[i]`: `x0 = g4(10,60)`, `y0 = g4(10,60)`, `W = g4(400,540)`,
`H = g4(500,700)`, CropBox `[x0 y0 x0+W y0+H]` (f64 sums); then the label: repeat `v = next() % 99 + 1` until `v != 17` and
`v` is unused in this candidate, text `REVIEW-` + two digits; then `s`: repeat `s = grid(8,12,0.01)` until
`round(100·s) % 5 != 0`; then `ox = g4(5,60)`, `oy = g4(5,60)`, `w = g4(80,140)`, `h = g4(18,40)`.

**Admission, per page in page order; the first failure rejects the candidate and the next candidate continues from the
same state.** (a) reject if `x0 == y0`. (b) with `(dw,dh)` the displayed crop size (sides swapped at 90 and 270), require
`ox + w <= dw`, `oy + h <= dh` and `5.39·s + 6 <= w`. (c) for each coordinate x of R: require at least four fractional
digits in its shortest round-trip decimal, and `(x as f32) as f64 != x`. (d) with B from the Box rule, for each of the ten
values `B0+0.5, B1+0.5, B2−B0−1, B3−B1−1, B0, B1, B2−B0, B3−B1, B0+3, B3−3−s·0.9` (s itself is not tested) whose
shortest decimal has more than three fractional digits: require `n(v)` to differ from `format!("{:.2}", v)` with trailing
zeros and point removed, and (cannot fire, RB96 note 3) from the shortest decimal. Rejections before admission: 3, 12, 11,
4, 26, 69, 1, 11.

**The eight admitted draws** (probe printout, unchanged from round 1; Rect is the reference /Rect in shortest form):

```
seed 0x5018121300000000 rejected-before-admission 3
  rot 180 crop [22.0033 28.1183 526.4454 574.7048] text REVIEW-98 off [40.4486 22.3855] size [134.4738 19.9918] s 9.56 -> Rect [351.5229999999999 532.3275 485.99679999999995 552.3193]
  rot 270 crop [33.1617 46.4109 490.6626 655.1204] text REVIEW-35 off [57.6035 44.5734] size [126.4975 25.8756] s 11.09 -> Rect [77.7351 471.0194 103.61070000000001 597.5169000000001]
  rot  90 crop [36.2949 53.6899 543.5871 656.8248] text REVIEW-51 off [32.2769 48.9641] size [110.0928 18.1877] s 9.46 -> Rect [476.4353 85.9668 494.62299999999993 196.0596]
  rot   0 crop [55.2548 23.3006 487.30809999999997 713.6322] text REVIEW-83 off [18.0373 11.3646] size [124.7254 39.8158] s 9.21 -> Rect [73.2921 34.6652 198.01749999999998 74.48100000000001]
seed 0x5018121300000001 rejected-before-admission 12
  rot 270 crop [14.1406 40.5225 451.2493 554.1573000000001] text REVIEW-27 off [11.0737 24.3961] size [123.3628 31.6462] s 8.63 -> Rect [38.536699999999996 419.72080000000005 70.18289999999999 543.0836]
  rot  90 crop [48.9025 58.0117 486.10889999999995 631.5068] text REVIEW-37 off [10.7032 18.9956] size [107.6265 38.4689] s 11.02 -> Rect [428.64439999999996 68.7149 467.1132999999999 176.3414]
  rot 180 crop [20.1802 15.2664 462.3844 587.5805] text REVIEW-26 off [44.2401 39.4917] size [81.1265 39.4325] s 11.51 -> Rect [337.0178 508.65630000000004 418.14430000000004 548.0888]
  rot   0 crop [51.4492 32.2535 552.3029 671.0784] text REVIEW-92 off [48.5725 56.9221] size [135.6434 30.2784] s 11.38 -> Rect [100.0217 89.1756 235.6651 119.45400000000001]
seed 0x5018121300000002 rejected-before-admission 11
  rot   0 crop [29.9924 15.5402 447.0537 633.3665] text REVIEW-22 off [45.0657 21.9724] size [124.5726 33.0126] s 10.49 -> Rect [75.0581 37.5126 199.6307 70.5252]
  rot  90 crop [45.0598 50.2937 491.5107 552.6723999999999] text REVIEW-64 off [9.5336 7.7668] size [90.5646 37.5264] s 10.03 -> Rect [446.2175 59.8273 483.7439 150.3919]
  rot 270 crop [19.5639 57.3523 547.0626 587.8127000000001] text REVIEW-93 off [9.7361 51.1953] size [97.6128 21.8982] s 9.79 -> Rect [70.7592 480.4638000000001 92.65740000000001 578.0766000000001]
  rot 180 crop [24.0729 28.2145 477.3484 542.5527000000001] text REVIEW-92 off [56.3963 19.7066] size [109.6053 38.3025] s 9.39 -> Rect [311.34680000000003 484.5436000000001 420.95210000000003 522.8461000000001]
seed 0x5018121300000003 rejected-before-admission 4
  rot 180 crop [23.2481 31.7862 557.5675 696.0469] text REVIEW-64 off [51.0811 19.7152] size [89.0252 27.2365] s 9.49 -> Rect [417.46119999999996 649.0952000000001 506.4864 676.3317000000001]
  rot  90 crop [41.3908 14.8058 468.85630000000003 683.9774] text REVIEW-90 off [9.4534 21.3477] size [102.2617 23.8519] s 8.52 -> Rect [423.6567 24.2592 447.50860000000006 126.52090000000001]
  rot   0 crop [23.0515 20.0819 430.435 605.4194] text REVIEW-70 off [27.9508 43.8394] size [139.5942 26.3351] s 9.01 -> Rect [51.002300000000005 63.9213 190.59650000000002 90.2564]
  rot 270 crop [47.8275 21.6585 470.5211 710.2122] text REVIEW-47 off [48.0776 39.4128] size [98.6842 19.9845] s 11.91 -> Rect [87.24029999999999 563.4504000000001 107.2248 662.1346000000001]
seed 0x5018121300000004 rejected-before-admission 26
  rot 180 crop [40.3418 16.9685 458.3494 668.4403] text REVIEW-15 off [17.6606 31.1379] size [115.6375 20.1193] s 10.96 -> Rect [325.05129999999997 617.1831 440.6888 637.3024]
  rot  90 crop [30.1785 52.8167 466.036 578.5971999999999] text REVIEW-90 off [55.6608 17.2535] size [102.1288 30.0061] s 9.47 -> Rect [418.7764 108.47749999999999 448.7825 210.6063]
  rot 270 crop [40.2892 44.8497 512.4396 553.9433] text REVIEW-91 off [20.5972 42.8666] size [138.2227 19.8517] s 9.22 -> Rect [83.1558 395.1234 103.0075 533.3461]
  rot   0 crop [43.7281 23.1574 554.4824 691.8189000000001] text REVIEW-93 off [25.4713 26.4954] size [117.0974 27.5607] s 9.22 -> Rect [69.1994 49.6528 186.29679999999996 77.2135]
seed 0x5018121300000005 rejected-before-admission 69
  rot  90 crop [18.0355 33.3853 443.6889 575.1021000000001] text REVIEW-61 off [41.8574 46.4072] size [134.3848 23.4844] s 11.14 -> Rect [373.79729999999995 75.2427 397.2817 209.62750000000003]
  rot 270 crop [34.0229 51.6171 539.5522 675.4278] text REVIEW-56 off [34.9721 50.9233] size [114.2523 27.5536] s 11.77 -> Rect [84.9462 526.2034000000001 112.4998 640.4557000000001]
  rot 180 crop [45.4327 53.4053 536.4696 591.3761000000001] text REVIEW-87 off [40.3814 6.0963] size [106.2565 37.0571] s 11.78 -> Rect [389.8317 548.2227 496.08820000000003 585.2798]
  rot   0 crop [30.1265 46.1762 471.3278 711.4931] text REVIEW-92 off [28.8508 57.0895] size [138.5053 34.5684] s 8.77 -> Rect [58.9773 103.26570000000001 197.4826 137.8341]
seed 0x5018121300000006 rejected-before-admission 1
  rot 270 crop [32.8662 55.4209 512.606 745.5426] text REVIEW-11 off [32.8415 32.0436] size [130.5765 39.0983] s 9.47 -> Rect [64.90979999999999 582.1246 104.00809999999998 712.7011]
  rot  90 crop [36.8049 49.1059 486.50300000000004 702.2090000000001] text REVIEW-58 off [14.6307 7.6943] size [85.4072 25.2719] s 11.06 -> Rect [453.5368 63.736599999999996 478.80870000000004 149.1438]
  rot 180 crop [22.7116 43.3299 477.9545 605.141] text REVIEW-47 off [26.0572 53.1612] size [95.4249 32.3515] s 11.01 -> Rect [356.4724 519.6283 451.8973 551.9798]
  rot   0 crop [45.1817 10.2184 475.2305 616.8512999999999] text REVIEW-86 off [25.5168 38.7239] size [104.4141 27.9563] s 10.19 -> Rect [70.6985 48.9423 175.11260000000001 76.8986]
seed 0x5018121300000007 rejected-before-admission 11
  rot 270 crop [21.1637 42.2385 518.1469999999999 605.7274] text REVIEW-97 off [58.8179 35.3941] size [110.3666 29.0194] s 9.97 -> Rect [56.5578 436.5429 85.5772 546.9095]
  rot 180 crop [57.5854 17.3348 498.4385 644.279] text REVIEW-83 off [7.8902 41.9893] size [133.3672 25.0863] s 9.67 -> Rect [357.1811 577.2034 490.5483 602.2897]
  rot  90 crop [57.9412 34.7733 513.5834 615.1115] text REVIEW-89 off [28.5569 7.0456] size [107.4221 18.8447] s 9.28 -> Rect [487.69309999999996 63.3302 506.5378 170.7523]
  rot   0 crop [20.1649 17.6385 454.2305 654.8471000000001] text REVIEW-18 off [10.6886 11.4708] size [138.9329 36.7788] s 8.31 -> Rect [30.853499999999997 29.1093 169.7864 65.88810000000001]
```

The fixed cases C5–C8 need no draw: every input and expected value is in the row (C8's 16 flush Rect values are printed
there; C7's values follow from its stated construction and are printed per placement in `probe-out.txt`).

### Validation (measured, 20:55–20:57 UTC)

Scratch copy `~/.cache/p18b-1213/val/plan/` with `joins`, `gates` and this row and manifest installed; xtask at
`tools/xtask/target/debug/xtask`.

- `joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates` prints `bb6e441fae0a7ecf`.
- `joins docs <scratch>/joins` exits 0. Its report differs from the installed one only in seam counts: PD-16 13 → 14,
  PD-26 5 → 4 (as in round 1).
- Renaming `held:` in the scratch row makes `joins` exit 1; restoring it gives exit 0.
- `seams <scratch>/joins ..` reports `seams 780 verified`.
- `--gates pdfcraft` exits 1 without reviews (RB113 and RB114 missing). With two stand-ins holding only
  `Verdict PD034: accept bb6e441fae0a7ecf` it exits 0 and prints `PG1/PD-R1 1`. With one stand-in on the round 1 hash
  `f15b2a6d0148b0a2` it exits 1. The stand-ins were deleted.
- An earlier draft failed `joins` because semicolons inside clauses split them (`joins.rs:359-380` splits on every `;`).
  The row now uses semicolons only between clauses.

### Not verified (hypothesis unless marked)

- **The probe models the pin; nothing pinned ran.** The undo, redo and overlay semantics (free at generation + 1, restore at
  generation 0, same numbers) are read from source, not executed. If the pinned host differs on C2, the row is void
  (X70 (6)) rather than wrong.
- **Real cryptography.** The handlers are stand-ins with the same structure (per-object key from number and generation;
  16-byte IV and block padding for AES). No RC4 or AES code ran. Whether the pin re-keys a restored object correctly after
  a free at generation 1 was not checked.
- **Permission source.** `Permissions::bit` returns true for an owner (`crypt.rs:106-109`, source). Owner authentication
  (`crypt.rs:216-245`) was read; that the engine passes owner permissions to `run.rs:53` was not traced.
- **Exact key sets.** The model does not write `/RC`, `/DS`, `/NM`, `/M` or `/CreationDate`, and its form stream has no
  `/Filter`. The row lists them from `create.rs:147-169,479-500` and `appearance.rs:497-505` (source). Whether
  `add_popup` adds `/Popup` to a text box, and whether `font_resources` adds `/ExtGState` at opacity 1, were not checked;
  either would void the row on C1.
- **Tie direction on rustc 1.95** (RB96 2): still measured only on 1.99.1.
- **`/ModDate` form.** The row requires a PDF date string. The pin's `pdf_date` format was not read.
- **The 14,400 unit domain bound** is the PDF 1.7 page-size limit from memory (paper), not re-read.
- **No runner, guest or PDFCraft session ran.** The X69 observables named in C1 and C8 are paper until the recorder
  passes its control.

---

## Round 1

**13 December 2026, 20:06–20:24 UTC · writer P18 (Opus Medium) · proposal only, not committed.** Only PD034 changed:
[pdfcraft.tsv](pdfcraft.tsv) differs from the installed join in one row (2 diff lines). [gates-pdfcraft.tsv](gates-pdfcraft.tsv)
proposes **PG1/PD-R1** at hash **`f15b2a6d0148b0a2`**, reviews RB95-pd-review.md and RB96-pd-review.md. App source is
PDFCraft `80acbd07015b` (read with `git --no-lazy-fetch show`, never built), and its PDF object layer is craft-libs
`9888a585552d` `crates/pdf/src/cos/` (`craft-pdf` pin, pdfcraft `Cargo.toml:45`). Tags: **source** = read at the pin,
**measured** = probe run, **paper** = reasoning only, **hypothesis** = not checked.

### Answer

- **Yes, on paper and in a model.** The probe's reference host passes the fixed cases and all eight held draws. Each
  of 26 wrong hosts fails all eight runs (measured). Each of the 13 checks has at least one wrong host that only that
  check catches, so removing any one check lets a named fault through (measured). No review round was needed to get
  there, but no review has run yet: RB95 and RB96 decide whether the first round holds.
- **What the checklist did.** Items 1, 2, 4, 6, 7 and 11 applied directly. Items 3, 5, 8, 9 and 10 are written for
  pixel planes and cache walks. For a saved PDF they apply only in a narrowed form, or not at all (table below).
- **What it lacks for PDF.** Nine PDF fault classes have no checklist item (list at the end). The four that changed
  the row were: incremental-revision integrity, appearance stream versus dictionary, the two different number
  writers (dictionary versus content stream), and permission and encryption on save.

### Choice

PD034 is the one row of the 34 without a `missing:` operation whose guest output the host stores in the PDF, draws
into an appearance stream, saves as an incremental revision and reopens, all checkable from the closed file. Its
original intent (a "REVIEW-17" label anchored to two different crop origins) maps onto a native text-box comment
whose position and appearance are deterministic functions of the guest's numbers, so every check can be exact.

**Changed cells.** Scopes, seams (PD-26, the image stamp seam, replaced by PD-16, the effective page boxes the guest
reads), compute (`wasm,host-kernel`: the guest computes the anchor), refusal, saved, comparison, acceptance, status
(`paper+converted`) and evidence. Operations (`command`) and UI did not change.

### Trace (item 1), PDFCraft `80acbd07015b` unless noted

| Entry | file:line | What it says |
|---|---|---|
| Edit route | `crates/engine/src/session/editing.rs:141` `Session::apply` | Checks permission, runs the edit on a copy, keeps an undo snapshot |
| Permission | `crates/engine/src/edit/run.rs:53,76-82` | `Edit::AddAnnotation` needs `p.annotate()`, else `NotPermitted("comments")`. craft-libs `crates/pdf/src/crypt.rs:124-126`: annotate is `/P` bit 6 |
| Native edit | `crates/engine/src/edit/run.rs:666-668` | Calls `pdfcraft_annot::add_annotation` |
| Comment dictionary | `crates/annot/src/create.rs:147-169` (`base_dict`), `319-526` (`add_annotation`) | `/Rect` through `num_array` (`Object::Real`), `/F 4`, `/Subj`, `/P`; text box adds `/DA`, `/Q 0`, `/BS`, `/RC` and `/PCTextRotate` on a turned page (`479-500`) |
| Appearance drawn once | `create.rs:519` `draw_appearance(doc, r)` then `524` `change_annots` | The stored `/AP /N` is built at creation and appended to the page's `/Annots` |
| Appearance program | `crates/annot/src/appearance.rs:1461-1615` (`draw_free_text`), `497-505` (`form`), `crates/fonts/src/shaped_text.rs:297-320` (`show_line`) | Border, clip, `BT`, `/Helv s Tf`, colour, `1 0 0 1 x y Tm (T) Tj`, `ET`. On a turned page the box is `[0 0 dw dh]` and `/Matrix` is `view_matrix_for(turn, rect)` |
| Content number writer | `crates/annot/src/modify.rs:41-45` (`n`) | `format!("{:.3}")`, trailing zeros trimmed, `|v| < 5e-4` written 0. Ties: measured as half-to-even with rustc 1.99.1 (C4) |
| Dictionary number writer | craft-libs `crates/pdf/src/cos/writer.rs:83-103` (`write_real`) | Whole numbers as integers, others as Rust's shortest round-trip decimal |
| Rotation | `crates/model/src/lib.rs:118-127` (`view_matrix_for`) | The four matrices the row uses |
| Display-only appearances (the counterexample) | `crates/engine/src/document.rs:872-900` (`display_bytes`), `crates/annot/src/draw.rs:379-418` | A comment without `/AP /N` gets an appearance drawn **in memory only, never saved**. PDFCraft shows it correctly; the file does not carry it |
| Cache and key | `crates/annot/src/draw.rs:332-366` (`AppearanceCache`) | Key is (object reference, crop). Used only for comments without `/AP /N`. Cleared on annotation edits (`346`) |
| Save route | `crates/engine/src/session/save.rs:14-39` (`save_bytes`) | Returns the saved bytes unchanged when nothing is modified (`18`). After a restored snapshot it overlays changes onto the last saved file (`33`). Otherwise `write_incremental` |
| Increment | craft-libs `writer.rs:279-330` | Original bytes kept; new section in the style of the last one (table or stream); `/Prev`; `ensure_id` keeps a two-string `/ID` (`323`, `822-827`); `/ModDate` stamped into `/Info` (`803-817`); a reconstructed file, changed encryption or redaction forces a full rewrite |
| History | `editing.rs:455` (`undo`), `save.rs:30-35` | Undo restores the snapshot; the next save appends one revision |
| File fields read back on reopen | `/Annots`, `/Subtype`, `/Rect`, `/Contents`, `/DA`, `/Q`, `/BS`, `/PCTextRotate`, `/RC`, `/AP /N` (`appearance.rs:662` reads them to redraw) | All bound by the row |
| `/UserUnit` | `document.rs:795-801` | Read for display sizes only. No page in this row has one (uncredited) |

### Checklist, item by item (MX3)

| Item | Status for PD034 | What the row does |
|---|---|---|
| 1 Trace | **Applied** | Table above. It found the display-only appearance path, the two number writers, the save reuse and the permission bit. Each later clause cites an entry |
| 2 Scope | **Applied** | Credited sink: the closed saved file. Closed list of cached inputs: none credited, with the reason. Uncredited list in the row (display sink, rendering, other readers' redraw from `/DA` or `/RC`, `/NM` `/M` `/T` values, `/UserUnit`, wrapping, non-WinAnsi text, fill, opacity, border shapes, callouts, full save, signed files, user passwords) |
| 3 Admission | **Narrowed** | No reference transition or tolerance exists: every check is exact. Admission keeps only draws where the reference output separates the number writers: four fractional digits in every `/Rect` value, a binary32 change, and a different two- and three-decimal string for every content number with more than three digits. It reads only the reference, never a wrong host (X70 (7)). "Bands" and "padding" do not apply |
| 4 Draws and replay | **Applied** | Eight independent draws, recorded generator, seeds and every value. The probe's witness is below |
| 5 Per-sink walk | **Not applicable as written** | There is no rendered-result reuse on the credited sink. The appearance is drawn once at creation (`create.rs:519`). The display cache is bypassed for comments with `/AP /N`. The one reuse on the save path (`save.rs:18`) is exercised by C2's save after Undo, and returning the old bytes fails the increment check |
| 6 Reuse binding | **Narrowed** | Byte equality of the whole appearance stream and bit equality of `/Rect` replace hashes. The runner reads the closed file itself |
| 7 History and return | **Applied, short form** | C2: add, save, add, save, Undo, save. The third file must be the second plus one revision with the page list restored. No class has a third value to apply after Undo, so the "different value" step does not apply |
| 8 Geometric witnesses | **Replaced** | No plane, no tiles. The PDF analogues are the four rotations (each draw holds all four) and nonzero crop origins on both axes with x0 ≠ y0 |
| 9 Value witnesses | **Applied as tie witness** | C4 forces exact binary ties at three decimals (54.0625, 54.5625, 57.0625) against the pinned `n`. Range endpoints and near-tolerance witnesses do not apply: there is no tolerance |
| 10 Two-point delivery | **Narrowed** | Point 1: the runner's own parse of the closed file. Point 2: the pinned `appearance::build` of the reopened dictionary must give the same bytes. If they disagree on C1 the row is void (X70 (6)). Compositor and presented-frame observables do not apply |
| 11 Written files | **Applied** | Every field the app's reader consumes on reopen is bound, and also the increment structure, which no reader "consumes" as a field but every reader depends on |

X70 (1) geometry and (3) conversions map to the rotation set and the tie witness. X70 (4) cache tiers: the row lists
the one tier found (the display `AppearanceCache`) and leaves it uncredited. X70 (5) provenance: the reopen and
display check is marked as a diagnostic only.

### Hard counterexample

**A host that stores the comment dictionary without `/AP /N`.** PDFCraft draws it correctly, because `display_bytes`
(`document.rs:883-900`) adds a display-only appearance through `with_missing_appearances_cached` (`draw.rs:392-418`).
That appearance is never saved, so a reader that does not redraw FreeText from `/DA` and `/RC` shows nothing.

**Caught on save and reopen by the Appearance check** (held clause, applied to every saved file in every case). The
runner's own parser requires `/AP /N` to be an indirect Form XObject. The Content check then requires its bytes to
equal the pinned program, and the Font check requires a self-contained Helvetica WinAnsi resource. In the probe,
`NoAppearance` fails only K8 (measured), so it is the one clause that catches it. Its near relatives are also caught:

- `StaleAppearance` (the appearance carries another text) fails K11;
- `NoFontResource` (a viewer must substitute) fails K10;
- `MatrixDropped` and `Turn270As90` (a turned page draws sideways in another reader) fail K9.

**Still uncredited.** A reader that ignores a present `/AP` and redraws FreeText from `/DA` and `/RC` can still differ.
The row binds `/RC` and `/DS` to the pinned `rich_text` output but does not credit any other reader's redraw.
Font rasterisation of the standard 14 Helvetica in other readers is also uncredited.

### Probe (measured)

**Source.** `~/.cache/p18-1213/probe/src/main.rs`, 1,491 lines of dependency-free Rust with no comments, SHA-256
`19606cc42be694dd9466b9609bfde3098b404b5cc5c4a0d57cb3e249d5eed829`. It was built with
`TMPDIR=~/.cache/p18-1213/tmp CARGO_TARGET_DIR=~/.cache/p18-1213/target cargo build --release --offline -j 3` on
rustc 1.99.1. Its output is in `~/.cache/p18-1213/probe-out.txt`.

**What it models.** It writes real PDF bytes:

- original files with a classic xref table, or with an xref stream whose pages sit in an object stream;
- a toy standard-security cipher (XOR per object, standing in for RC4 or AES) with `/P`;
- a host session with add, Undo and incremental save, following the pinned writer's rules for reals, `/Prev`,
  section kind, `/ID` and `/ModDate`;
- the pinned text-box appearance program for one line in Helvetica.

The verifier parses the saved bytes on its own: `startxref`, the `/Prev` chain, tables and xref streams, object
streams, literal strings and streams. It then applies checks K1–K13 (K1 increment, K2 chain, K3 kind, K4 offsets,
K5 lists, K6 Rect, K7 fields, K8 appearance, K9 box and matrix, K10 font, K11 content, K12 refusal, K13 identity).
Streams are not Flate-compressed in the model (the pinned `form` uses `Stream::flate`; the runner decodes first).

**Fixed witnesses (measured).**

- C1 content: `54.5 72.5 89 19 re S`, `54 72 90 20 re W n`, `1 0 0 1 57 78.2 Tm (REVIEW-17) Tj`.
- C3 at 90°: `/Rect [532 66 552 156]`, `/BBox [0 0 90 20]`, `/Matrix [0 1 -1 0 552 66]`. At 270°: `[60 636 80 726]`
  with `[0 -1 1 0 60 726]`. At 180°: `[468 700 558 720]` with `[-1 0 0 -1 558 720]`.
- C4 ties: pinned `54.562`, `54.062`, `57.062`. Half-up: `54.563`, `54.063`, `57.063`.

**Held draws (measured).** Seeds `0x5018121300000000` to `…07`. Admission rejected 3, 12, 11, 4, 26, 69, 1 and 11
candidates before each admitted draw. Every drawn value is printed in `probe-out.txt`. For example, draw 0's 180° page
is crop [22.0033 28.1183 526.4454 574.7048], text REVIEW-98, offset (40.4486, 22.3855), size (134.4738, 19.9918),
s 9.56, giving `/Rect [351.5229999999999 532.3275 485.99679999999995 552.3193]`.

**Results.** A run is the fixed cases plus one held draw. "Held alone" is the held clause without the fixed cases.

| Wrong host | Runs failed | Held alone | Checks failed |
|---|---:|---:|---|
| Reference (control) | 0/8 | 0/8 | none |
| NoAppearance (the counterexample) | 8/8 | 8/8 | K8 |
| AbsoluteAnchor (ignores crop origin) | 8/8 | 8/8 | K6, K9, K11 |
| IgnoreRotationAnchor | 8/8 | 8/8 | K6, K9, K11 |
| FullRewrite (instead of increment) | 8/8 | 8/8 | K1, K2, K3 |
| MissingPrev | 8/8 | 8/8 | K2, K5 |
| PrevOffByOne | 8/8 | 8/8 | K2 |
| XrefOffsetShift | 8/8 | 8/8 | K4 |
| TableAfterStream (xref style mix) | 8/8 | 8/8 | K3 |
| HeaderRewrite (edits the original bytes) | 8/8 | 8/8 | K1 |
| ObjStmPageStale (page left in its object stream) | 8/8 | 8/8 | K5 |
| RectThreeDecimals | 8/8 | 8/8 | K6 |
| RectF32 | 8/8 | 8/8 | K6 (held only: the fixed values are exact in binary32) |
| ContentShortest | 8/8 | 8/8 | K11 |
| ContentHalfUp | 8/8 | **4/8** | K11 (C4 catches it in every run) |
| TfAfterText (operator order) | 8/8 | 8/8 | K11 |
| StaleAppearance | 8/8 | 8/8 | K11 |
| NoFontResource | 8/8 | 8/8 | K10 |
| NoPrintFlag | 8/8 | 8/8 | K7 |
| NotInAnnots | 8/8 | 8/8 | K5 |
| AlwaysFirstPage | 8/8 | 8/8 | K5 |
| MatrixDropped | 8/8 | 8/8 | K9 |
| Turn270As90 | 8/8 | 8/8 | K9 |
| IgnorePermissions | 8/8 | 0/8 | K12 (C5) |
| PlainOnEncrypted | 8/8 | 0/8 | K7, K11, K13 (C6) |
| RegenerateId | 8/8 | 8/8 | K13 |
| StaleSaveAfterUndo | 8/8 | 0/8 | K1, K2, K5 (C2) |

**Ablation (measured).** With only one check removed, these wrong hosts pass every run:

- K1: HeaderRewrite. K2: PrevOffByOne. K3: TableAfterStream. K4: XrefOffsetShift.
- K5: NotInAnnots, AlwaysFirstPage, ObjStmPageStale.
- K6: RectThreeDecimals, RectF32. K7: NoPrintFlag. K8: NoAppearance.
- K9: MatrixDropped, Turn270As90. K10: NoFontResource.
- K11: ContentShortest, ContentHalfUp, TfAfterText, StaleAppearance.
- K12: IgnorePermissions. K13: RegenerateId.

The brief's PDF classes map like this:

- incremental update versus full rewrite: FullRewrite, HeaderRewrite;
- object stream and xref consistency: ObjStmPageStale, TableAfterStream, XrefOffsetShift, PrevOffByOne;
- content stream operator order: TfAfterText;
- annotation appearance stream versus dictionary: NoAppearance, StaleAppearance;
- rotation: MatrixDropped, Turn270As90, IgnoreRotationAnchor;
- decimal precision: RectThreeDecimals, RectF32, ContentShortest, ContentHalfUp;
- encryption and permission flags on save: IgnorePermissions, PlainOnEncrypted, RegenerateId.

**Font subsetting and ToUnicode** have no mutant. The row draws standard-14 Helvetica with WinAnsi encoding and
embeds no font, so subsetting and ToUnicode do not arise. Text outside WinAnsi is uncredited. **User unit** has no
mutant either: no page has `/UserUnit`, and the row declares that uncredited.

### Validation (measured, 20:21–20:23 UTC)

All runs used a scratch copy under `~/.cache/p18-1213/val/`, with `docs/system/plan/joins` and `gates` copied, this
row and this manifest installed, and the xtask at `tools/xtask/target/debug/xtask`.

- **`joins docs <scratch>/joins`** exits 0. Its report differs from the installed one only in seam use counts:
  PD-16 goes from 13 to 14 and PD-26 from 5 to 4.
- **Structure check.** Renaming `held:` in the scratch row makes `joins` exit 1. Restoring it gives exit 0.
- **`seams <scratch>/joins ..`** reports `seams 780 verified`.
- **`--gates pdfcraft`** exits 1 without reviews (RB95 and RB96 missing). It exits 0 with two stand-ins whose only
  line is `Verdict PD034: accept f15b2a6d0148b0a2`, and prints `PG1/PD-R1 1`. With one stand-in on a stale hash it
  exits 1. All stand-ins were deleted afterwards.
- **`joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates`** prints `f15b2a6d0148b0a2`.

### PDF fault classes the checklist lacks

1. **Revision integrity.** The original bytes must survive as a prefix, with one new `%%EOF`, the `/Prev` chain,
   offsets that hit `n 0 obj`, and the section kind continued. Item 11 binds fields, not file structure.
2. **Object-stream residence.** An object redefined in an increment must leave its old object stream through a new
   type-1 entry. Otherwise readers keep the old version.
3. **Appearance stream versus dictionary.** A stored appearance must exist, match the dictionary it was drawn from,
   and be self-contained (resources and matrix). A viewer that redraws in memory hides its absence. This is a
   "display-only regeneration" class, close to MX1's "host label is not the operand", but for files.
4. **Two number writers per file.** Dictionary reals (shortest round-trip) and content operands (three decimals,
   ties to even) round differently. A row needs a witness for each, because one writer's witness says nothing about
   the other.
5. **Operator grammar and order in content streams.** `Tf` before text, the clip before `BT`, and `ET` closing. Pixel
   items have no notion of operator order.
6. **Permission bits and encryption on save.** Refusal under `/P`, new strings and streams encrypted under the file
   key, and `/ID[0]` kept because the key depends on it. Item 2's "refusal" is generic.
7. **File identity.** `/Root`, `/Info` and `/ID` must be stable across increments, and an `/Info` must exist so the
   writer only stamps `/ModDate`. A correct host would fail a row whose inputs lack them.
8. **Page rotation as a matrix, not pixels.** The appearance `/Matrix` and the swapped box sides are exact values.
   Item 8's "geometric witnesses" assume planes.
9. **Other readers' redraw policy.** Whether a reader honours `/AP` or redraws from `/DA` and `/RC` cannot be
   observed in the closed file. It needs an explicit uncredited line.

Items 3, 5, 8, 9 and 10 are written for pixel planes and cache walks. For a document format they mostly become
"not applicable" or "narrowed", which a writer must argue each time. A short PDF companion list (classes 1–9 above)
would make that mechanical.

**README recipe (adding an app).** The recipe worked without a new runner observable. The cost was the trace:
about 12 minutes of source reading across two repositories (PDFCraft and the craft-libs PDF layer). Without the
trace, the row would have missed the display-only appearance path, the two number writers and the `/Info` and `/ID`
requirement. The last of these was found only after the first hash, and changed the row once.

### Not verified (hypothesis unless marked)

- **The probe models the pinned code; it does not run it.** The appearance program assumes `AppearanceDrawing::new`
  adds nothing before the border at opacity 1 with no fill, and that `font_resources` writes exactly the four keys
  bound. The row voids itself if the pinned `appearance::build` disagrees on C1, but nobody has run that build.
- **Tie rounding.** Half-to-even was measured with rustc 1.99.1, not with PDFCraft's pinned toolchain.
- **Encryption.** The probe's cipher is a stand-in. A real RC4 or AES increment, and the pinned rule that changed
  encryption forces a full save (`writer.rs:285`), were not exercised. C6 keeps the same encryption, so the
  incremental path applies (source).
- **Undo and dangling objects.** After Undo the probe writes only the page and `/Info`. If the pinned
  `overlay_changes_from` also writes the orphaned comment objects as free entries, K5 still passes, because it
  counts only in-use objects. If it rewrites them in use, K5 would fail a correct host. Not checked.
- **`/RC` and `/DS`.** They are bound to the pinned `rich_text` output but are not in the probe.
- **No runner, guest or PDFCraft session ran.** The guest command, its document.read of crop and rotation, and the
  document.edit proposal are paper. The gate needs the X69 recorder before any credit.
- **Item marks are one writer's reading.** Blind reviews RB95 and RB96 have not been written.
