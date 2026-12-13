# RB158 · PDFCraft PD034 round 4

13 December 2026, 22:09–22:22 UTC · PG1/PD-R1 · correctness review · [candidate line 33](P18-pdfcraft-gates/pdfcraft.tsv#L33) · hash `4ac75e7542dab49c`. I printed the hash with `tools/xtask/target/debug/xtask joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates`.

**Reject.** Round 4 closes every RB133 finding. I re-ran each named variant and it fails a fixed case, so its pass probability is 0. Admission now reads only inputs and the reference. The hard counterexample is caught. One new kind of wrong host still passes with probability 1:

- **Page order in the page tree.** A host that lists leaf pages breadth-first, or in object-number order, instead of in `/Kids` depth-first order (the pin's order) resolves every target page correctly in every fixture. C12 is a single chain, and F0, F1 and the held files are flat or a chain. In such trees the leaves all sit at one depth, so breadth-first order equals tree order. The report's builders number the leaves in page order ("leaves 3–6"; C12 "both leaves in F0 page order"), so object order equals tree order too. No uncredited clause names page order, mixed leaf depth or object numbering.

An admitted draw exists. My replay, written from the report's generator text alone, reproduces all eight audit draws.

## Scope and method

**Source.** I read PDFCraft `80acbd07015b` with `git --no-lazy-fetch show`: `crates/model/src/lib.rs` (box, crop, rotation, `view_matrix_for`, page walk), `crates/organize/src/lib.rs:70–180`, `crates/organize/src/boxes.rs:60–95`, `crates/automation/src/json.rs:370–400` and `crates/annot/src/appearance.rs:1536–1590`. I read the committed report's Round 4 section, RB133, RB134, AX1, AX2 and the X70 ledger row. I did not open any writer scratch directory.

**Measured.** I wrote a dependency-free Rust probe with no comments at `~/.cache/rb158-1213/probe/src/main.rs` (SHA-256 `f82d8d415dda79c37ad71e6bd03cb531983fb9e5b62f6ebd75fa5b18678f7b77`). Its stdout is `~/.cache/rb158-1213/out.txt` (SHA-256 `b711fefbfca165d85f2f6d2710df67b524a456c44e39caa33afd8018bdba796e`). A second search program, `~/.cache/rb158-1213/search/search.rs` (SHA-256 `615f9da319165ec3da51cbe67d83b91e1830f2306b114c40e404bb11305bb485`), finds the inset witness below. The probe models:

- PD034's `n()`, the C(B,T,p) operands, and R through `view_matrix_for`;
- the fixed placements of C1–C4, the 36 original C7 placements, the 13 order controls and C13;
- the H generator and admission;
- the 18 C12 trees, with 19 host variants that read the page tree;
- traversal order on the fixture tree shapes.

It does not link the pinned annotation or COS crates. "Pass" means the wrong host or guest gives the reference result on every fixed case it touches and on every page of a held draw. For probabilities I drew 20,000 further admitted draws from master SplitMix64 state `0x5242313538000001`.

## Answers to the brief

### 1. Page tree

**Measured** (C12 model; it compares proposal or refusal, /Rect, native rotation, /BBox and content for each request):

| Wrong host | Failing C12 files | First | Result |
|---|---:|---|---|
| Leaf only, all three keys | 15 (16 with the read binding) | (0,1) | **Fail** |
| Leaf only, CropBox | 12 | (0,1) | **Fail** |
| Leaf only, Rotate | 10 | (0,1) | **Fail** |
| Leaf only, MediaBox | 6 by output, 12 with the read binding | (0,2) | **Fail** |
| Walk stops at parent: CropBox, Rotate, MediaBox | 6, 5, 3 (6 with the read binding) | (0,2) | **Fail** |
| /Rotate not normalised | 6 | (4,0) | **Fail** |
| Signed remainder | 3 | (4,0) | **Fail** |
| 450 becomes 0 | 3 | (5,0) | **Fail** |
| Raw CropBox, no clipping | 9 | (0,0) | **Fail** |
| Inherited Rotate with local CropBox, and the reverse | Covered by the Rotate source × CropBox source pairs (all 9 cells) | — | **Fail** |
| One-step normalisation (`r+360` if negative, `r-360` if ≥ 360) | 0. −450 gives 0 where the pin gives 270 | — | Pass, **declared** ("rotation encodings other than the six C12 integers") |
| /Rotate 720 | Same as 0 under every variant I tried | — | Pass, **declared** |
| Clip only the upper x edge | 0 | — | Pass, **declared** ("clipping on another side") |
| Farthest definition wins | 0 (each key is defined once per path) | — | Pass, **declared** ("competing definitions of the same key") |

These counts match the report's ablation table once the row's direct binding of the observed read is included. The row binds the read MediaBox, so a wrong media read fails there even when no output changes. My reference reproduces every C1 /Rect in the report's C12 table. It also gives 27 legal requests and 9 refusals, and the (1,1) flush `[522 72 612 92]` pt. The nine overflow fixtures cover all four rotations, so the clipped x span is tested both as a displayed width and as a displayed height.

### 2. Arithmetic: the f32 DA size and the order-of-operations variants

**Measured** (fixed-case catches; random catch rate per admitted draw over 20,000 draws):

| Wrong host | Fixed cases that catch it | Random draws catching | Pass over 8 draws |
|---|---|---:|---:|
| p held as binary32, f64 baseline | 6 of 13 order controls, including all three 38.3025… heights (26.852 → 26.851) | 3,470 | **0** |
| p and the baseline both in binary32 arithmetic | 12 of the 36 original C7 placements, 3 order controls | 3,683 | **0** |
| `p*9/10` | Mul9Div10 (32.062 → 32.063) | 89 | **0** |
| `B3-(3+p*0.9)` | SubGroup (32.063 → 32.062) | 24 | **0** |
| `(B3-p*0.9)-3` | 6 of the 36 original C7 placements | 26 | **0** |
| Fused multiply-add `mul_add(-p,0.9,B3-3)` | Mul9Div10 | 164 | **0** |
| `B2-(B0+1)`, `B3-(B1+1)`, or both | InsetWidth, InsetHeight (89.187 → 89.188, 19.187 → 19.188) | 0, 1, 1 | **0** |
| Layout from the requested s | C7 S group | 0 | **0** |
| **`(B2-1)-B0`** | **none** | 0 | 1.0 |
| **`(B3-1)-B1`** | **none** | 1 | 0.9996 |
| **Inset corners first: `(B2-0.5)-(B0+0.5)` and `(B3-0.5)-(B1+0.5)`** | **none** | 0 | 1.0 |

**Paper.** The last three are not decisive. Each differs from the pin only when a rounding step crosses a binade. For `(B2-1)-B0` this happens only when `B2-B0` lies in [128,129) pt and is inexact on a 0° page. For the corner form it also happens when B0 or B2 lies just below a power of two. The row declares "layout or DA faults confined to operand or size bands that avoid C7 and C13" uncredited. C7 uses widths near 90 pt. The C13 0° page has width 124.7254 pt, and its rotated pages have B0 = 0. So these faults sit inside that declared residual. Two text points remain:

- The null sentence "Reordered Tm y and border subtractions fail the C7 order controls" overstates. It is true for `B2-(B0+1)` but false for the other association and for the corner form.
- **Catalogue witness** (measured, `search2.txt`): F5 at 0°, (ox,oy) = (`next_down(18)` = 17.99999999999999, 24) pt, (w,h) = (128.0625, 20) pt, s = 12. The pin writes `re S` width 127.062. Both `(B2-1)-B0` and the corner form write 127.063. A height analogue follows by symmetry (hypothesis: not run).

The pin's operands are `n(rect[2] - rect[0] - bw)` with bw = 1 and `rect[3] - pad - size * reach` with pad = 3 (`appearance.rs:1547–1558,1580`). That matches PD034's stated order.

### 3. The removed admission conditions

**Measured.** Neither removed condition is needed.

- **/Rect in binary32.** Caught by all 13 order controls, 20 of the 36 original C7 placements and all four C13 pages. All 16 C13 coordinates change when narrowed.
- **Content at two decimals.** Caught by all 36 original C7 placements, all 13 order controls, C4 and all four C13 pages. On the C13 0° page all ten operands differ.
- **Three-decimal /Rect writer.** Caught by C4 (54.0625).
- **Four-decimal /Rect writer** (paper). Caught by C13. 351.5229999999999 has a 16-digit shortest decimal, so the double nearest 351.523 is a different value.

The report's exact-coordinate tuple (crop `[10 11 410 511]` pt, four rotations) is indeed f32-exact and unchanged at two places. My probe passes both faults on it, so only the fixed cases catch these faults, and they always run.

**Admission.** In 20,000 fresh draws plus the eight audit draws I found no rejection. The smallest right-hand slack was 204.9 pt, the smallest top slack 303.0 pt and the smallest line slack (`w-5.39*s-6`) 9.42 pt. Every crop coordinate was at most 760 pt. The crop-fit and line checks never bind, so admission is effectively the unconditioned grid. The `x0 ≠ y0` check reads only inputs and consults no catalogue mutant. It probably exists to expose an x/y swap (AX2's "a or c · negligible"; hypothesis). It rejects about 2·10⁻⁶ of pages, so it moves no pass probability by more than about 10⁻⁴. Dropping it, or stating its legality reason, would make X70(7) compliance plain. That is not decisive.

### 4. The blanket clause

The round 3 sentence "other value bands and interactions" is gone. The new residuals are named:

- crop fractions and near-edge displacements outside C8/C9 and C12;
- coordinate windows between the C10 magnitudes;
- operand or size bands that avoid C7 and C13;
- negative-operand ties and joint ties;
- the page-tree list;
- history adjacencies.

The X71 table lists credited pairs, and the row uncredits the rest. A reviewer can check each item. The operand-band item is still broad: it covers every order-of-operations fault that changes output only at isolated ties (item 2). It is checkable, though, and it does not reach structural axes.

## Hard counterexample: inherited /Rotate applied to one side only

**Measured.** In the pin the guest computes /Rect from the PD-16 read. The read's `rotation` comes from page inspection (`json.rs:382–395`). The native FreeText path takes rotation from `pdfcraft_model` (`create.rs:479–500`). They are two separate readers, so a split host is reachable.

| Split host | Failing C12 files | Deciding clause at (0,1) |
|---|---:|---|
| Read uses leaf /Rotate (0), appearance uses the inherited 90 | 10 | Rect: `[54 72 144 92]` against `[532 66 552 156]`. The observed read also binds r = 90 |
| Read uses the inherited 90, appearance uses leaf 0 | 10 | Fields: /PCTextRotate is absent where 90 is required. Box: /BBox equals R and /Matrix is absent, where `[0 0 90 20]` and `[0 1 -1 0 552 66]` are required. Content follows |
| Either side unnormalised (−90 left raw) | 6 | (4,0) to (4,2): the read side fails Rect, the native side fails Fields |

The 10 files are those where Rotate comes from the parent or grandparent and its effective value is not 0. Both directions are compared at /Rotate 90 inherited, as the brief asks.

## New finding: leaf order in the page tree

**Source.** The pin returns leaf pages "in document order": a depth-first walk over `/Kids` (`organize/src/lib.rs:94–160`, and `model/src/lib.rs` `pages` alike). PD-16 indexes `page_boxes` and the inspection list by that position (`json.rs:382–395`).

**Measured** (traversal model):

| Fixture shape | Tree order | Breadth-first | Object order |
|---|---|---|---|
| F0 flat (leaves assumed 3,4) | [3,4] | same | same |
| F1 flat (assumed 3,4,5) | [3,4,5] | same | same |
| C12 chain root → child → two leaves | [4,5] | same | same |
| H flat, leaves 3–6 (report: "catalogue 1, Pages 2, leaves 3–6") | [3,4,5,6] | same | same |
| Proposed: root `/Kids [child[5,6], 3]` | [5,6,3] | [3,5,6] **differs** | [3,5,6] **differs** |

**Paper.** Breadth-first order equals tree order whenever every leaf sits at the same depth. That holds for every tree the row describes. C12 is a single chain, and nothing else states a deeper tree. So a breadth-first host passes every case, every held draw and every null, with probability 1, whatever the object numbering. An object-number host passes whenever leaves are numbered in page order. The report's H builder does that, and the row states no fixture that breaks it. On F0 with the leaf numbers swapped, that host puts C1's comment on page 0 with /Rect `[18 24 108 44]` pt, and Lists fails. Nothing in the row requires such a fixture. I did not see the F0–F6 builders. The object numbering there is a hypothesis; the breadth-first result does not depend on it.

**Not declared.** The page-tree residuals are:

- competing definitions;
- absent keys;
- depth beyond grandparent;
- indirect values;
- per-sibling differences;
- Resources;
- other rotation encodings;
- other crop relations.

None of these covers page order. A tree of root, one child holding two leaves, and a root-level leaf is no deeper than the grandparent. No X71 axis names page order.

**Fix (one sentence).** Add one unencrypted classic-table C12 variant whose root `/Kids` is a child `/Pages` with two leaves followed by a third leaf. Give the third leaf the lowest object number and its own CropBox and `/Rotate 90`. Run C1 on page 2 and on page 0 with the expected Lists and Rect. Or declare page order across mixed-depth trees and object numbering uncredited.

## RB133 and RB134

| RB133 item | Status |
|---|---|
| Leaf-only /Rotate and /CropBox | **Closed** (C12, 10 and 12 files) |
| /Rotate not normalised | **Closed** (6 files) |
| Raw CropBox without clipping | **Closed** (9 files) |
| DA size held as binary32 for layout | **Closed** (the 9.39 pt placements) |
| `p*9/10`, `B3-(3+p*0.9)`, both inset associations | **Closed** (one fixed control each) |
| Blanket "other value bands and interactions" | **Replaced** by named residuals (item 4) |
| F4 MediaBox unstated | **Closed** (`[0 0 612 792]` pt. The largest C9 crop corner, 576.5625 × 744.75 pt, fits) |

**RB134's checks.** The row text keeps all of them:

- C5: 16 cells, 12 accepts and 4 refusals;
- C7: the 36 placements and ties 54.062, 54.562, 57.062, 31.943 and 31.832;
- C8: 32 cells;
- C9: 576 cells, 192 flush and 384 refused;
- C10: 33 cells and `[1000 24 1090 44]`;
- C11: 36 sessions and 144 saves.

I read these in the row but did not recompute them; that is RB159's part. The H draws are regenerated, not kept. My replay reproduces all 32 new page records and all 8 W/H lines byte for byte, each with 0 rejections. The draws use only legal grid inputs.

## Limits

- No PDFCraft app, guest, runner, pinned annotation build, COS writer, cipher or renderer ran. The C12 results come from my model of the pinned walk and of `view_matrix_for`, not from PDF bytes.
- The 15 versus 16 and 6 versus 12 differences from the report come from leaving the read binding out of my output comparison. I explain them on paper above.
- The F0–F6 leaf numbering is a hypothesis.
- The C5, C8–C11 counts were read, not recomputed.
- During the session one stray shell command started `python3 -` with no script. It read nothing, I stopped it, and it ran no code.

## Reproduction

```sh
cd ~/.cache/rb158-1213
export TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target
cargo build --release -j 3 --offline --manifest-path probe/Cargo.toml
./target/release/rb158 > out.txt
rustc --edition=2024 -O -o search/search2 search/search.rs && ./search/search2 > search/search2.txt
```

rustc 1.99.1 (58cf8f9c3 2026-10-13). The probe runs in about 17 s. `probe/Cargo.toml` SHA-256 `c2f034056ce63a68b3b16c414a8b54ba121d75136cc1278e1f34eb0278c6b11f`. `search2.txt` SHA-256 `ab2c6bd4ec6ab7dec33ff66fdf491f7f6b44269d8281ce61e868c265fdfbdf49`. The saved search program uses widths from 127.5 pt. The first search run used widths from 80 pt and found no `(B2-1)-B0` case.

Verdict PD034: reject 4ac75e7542dab49c
